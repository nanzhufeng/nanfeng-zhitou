//! Identity-scoped, append-only handling of actionable business reminders.
//! Each reminder kind is validated against its authoritative frozen fact before
//! entering the shared handling log; handling never mutates the source fact.
use crate::{credentials::{KeyId, KeyRepository}, ledger_workflow::Ledger};
use nanfeng_core::{research::{DecisionStage, reviews::State}, research::bytes_hash};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = include_str!("business_alerts.sql");
// Migration 54's review_id/action_id columns are immutable schema names. New
// alert kinds use a namespaced subject key there; the public read models do not.

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Choice { Acknowledge, Snooze, Close, Reopen }

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Handling {
    pub id: String,
    pub owner: String,
    pub review_id: String,
    pub action_id: String,
    pub choice: Choice,
    pub handled_ms: i64,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DecisionHandling {
    pub id: String,
    pub owner: String,
    pub decision_id: String,
    pub choice: Choice,
    pub handled_ms: i64,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SellHandling {
    pub id: String,
    pub owner: String,
    pub candidate_id: String,
    pub choice: Choice,
    pub handled_ms: i64,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MeetingHandling {
    pub id: String,
    pub owner: String,
    pub plan_id: String,
    pub candidate_id: String,
    pub choice: Choice,
    pub handled_ms: i64,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}

/// Read-only identity-owned cue; the calendar and handling log remain the truth.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MeetingDueCue {
    pub plan_id: String,
    pub candidate_id: String,
    pub index: u32,
    pub due_ms: i64,
    pub cycle_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecisionDueCue {
    pub decision_id: String,
    pub due_ms: i64,
    pub cycle_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReviewDueCue {
    pub review_id: String,
    pub action_id: String,
    pub due_ms: i64,
    pub cycle_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SellDueCue {
    pub plan_id: String,
    pub candidate_id: String,
    pub months: u8,
    pub due_ms: i64,
    pub cycle_id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct FundSettlementHandling {
    pub id: String,
    pub owner: String,
    pub receipt_id: String,
    pub choice: Choice,
    pub handled_ms: i64,
    pub snoozed_until_ms: Option<i64>,
    pub reason: String,
}

fn fund_settlement_handling(entry: Handling) -> Option<FundSettlementHandling> {
    Some(FundSettlementHandling {
        id: entry.id, owner: entry.owner,
        receipt_id: entry.review_id.strip_prefix("fund_settlement:")?.into(),
        choice: entry.choice, handled_ms: entry.handled_ms,
        snoozed_until_ms: entry.snoozed_until_ms, reason: entry.reason,
    })
}

fn meeting_handling(entry: Handling) -> Option<MeetingHandling> {
    Some(MeetingHandling {
        id: entry.id, owner: entry.owner, plan_id: entry.action_id,
        candidate_id: entry.review_id.strip_prefix("meeting:")?.into(),
        choice: entry.choice, handled_ms: entry.handled_ms,
        snoozed_until_ms: entry.snoozed_until_ms, reason: entry.reason,
    })
}

fn sell_handling(entry: Handling) -> Option<SellHandling> {
    Some(SellHandling {
        id: entry.id, owner: entry.owner,
        candidate_id: entry.review_id.strip_prefix("sell:")?.into(),
        choice: entry.choice, handled_ms: entry.handled_ms,
        snoozed_until_ms: entry.snoozed_until_ms, reason: entry.reason,
    })
}

fn decision_handling(entry: Handling) -> Option<DecisionHandling> {
    Some(DecisionHandling {
        id: entry.id, owner: entry.owner,
        decision_id: entry.review_id.strip_prefix("decision:")?.into(),
        choice: entry.choice, handled_ms: entry.handled_ms,
        snoozed_until_ms: entry.snoozed_until_ms, reason: entry.reason,
    })
}

fn validate(entry: &Handling, prior: Option<&Handling>) -> Result<(), String> {
    if entry.review_id.is_empty() || entry.action_id.is_empty()
        || (entry.review_id.starts_with("decision:") &&
            (entry.review_id.len() == "decision:".len() || entry.action_id != "validation"))
        || (entry.review_id.starts_with("sell:") &&
            (entry.review_id.len() == "sell:".len() || entry.action_id != "followup"))
        || (entry.review_id.starts_with("meeting:") &&
            entry.review_id.len() == "meeting:".len())
        || (entry.review_id.starts_with("fund_settlement:") &&
            (entry.review_id.len() == "fund_settlement:".len() || entry.action_id != "cash_reconcile"))
        || !(0..=253402300799999).contains(&entry.handled_ms)
        || entry.reason.len() > 500
        || (entry.choice == Choice::Close && entry.reason.trim().is_empty())
        || (entry.choice == Choice::Snooze && !entry.snoozed_until_ms.is_some_and(|until|
            until > entry.handled_ms && until - entry.handled_ms <= 366 * 86_400_000))
        || (entry.choice != Choice::Snooze && entry.snoozed_until_ms.is_some())
        || (entry.choice == Choice::Reopen) != prior.is_some_and(|p| p.choice == Choice::Close)
        || prior.is_some_and(|p| p.handled_ms > entry.handled_ms)
        || prior.is_some_and(|p| p.choice == entry.choice && entry.choice != Choice::Snooze)
    { return Err("提醒处理状态或时间无效".into()); }
    Ok(())
}

impl<K: KeyRepository> Ledger<K> {
    pub fn sell_due_cues(&mut self, now: i64) -> Result<Vec<SellDueCue>, String> {
        let view = self.sell_followup_view(now)?;
        if view.plans.len() > 512 { return Err("卖后通知读取超过512个计划版本上限；请审阅日志".into()); }
        let handling = self.sell_alert_view()?;
        let mut states = BTreeMap::new();
        for h in &handling { states.insert(&h.candidate_id, h); }
        let mut cues = Vec::new();
        for candidate in &view.candidates {
            let h = states.get(&candidate.id);
            // anchor_active describes the original trade, not reminder eligibility.
            if candidate.status == "due" && candidate.report_id.is_none() && candidate.due.due_ms <= now
                && view.plan_states.iter().any(|s| s.plan_id == candidate.plan_id && s.status == "active")
                && !h.is_some_and(|h| matches!(h.choice, Choice::Acknowledge | Choice::Close)
                    || h.choice == Choice::Snooze && h.snoozed_until_ms.is_some_and(|t| t > now)) {
                cues.push(SellDueCue { plan_id: candidate.plan_id.clone(), candidate_id: candidate.id.clone(),
                    months: candidate.due.months, due_ms: candidate.due.due_ms,
                    cycle_id: h.map_or_else(|| candidate.id.clone(), |h| h.id.clone()) });
            }
        }
        cues.sort_by(|a,b| (a.due_ms, &a.candidate_id).cmp(&(b.due_ms, &b.candidate_id)));
        Ok(cues)
    }

    pub fn review_due_cues(&mut self, now: i64) -> Result<Vec<ReviewDueCue>, String> {
        let view = self.investment_review_view()?;
        if view.history.len() > 512 { return Err("复盘通知读取超过512个版本上限；请审阅日志".into()); }
        let mut latest = BTreeMap::new();
        for review in &view.history {
            if latest.get(&review.root).is_none_or(|prior: &&crate::research::reviews::Frozen| prior.version < review.version) {
                latest.insert(&review.root, review);
            }
        }
        let handling = self.review_alert_view()?;
        let mut states = BTreeMap::new();
        for h in &handling { states.insert((&h.review_id, &h.action_id), h); }
        let mut cues = Vec::new();
        for review in latest.values() {
            for action in &review.draft.body.actions {
                let h = states.get(&(&review.id, &action.id));
                if action.state == State::Planned && action.due_ms <= now
                    && !h.is_some_and(|h| matches!(h.choice, Choice::Acknowledge | Choice::Close)
                        || h.choice == Choice::Snooze && h.snoozed_until_ms.is_some_and(|t| t > now)) {
                    cues.push(ReviewDueCue { review_id: review.id.clone(), action_id: action.id.clone(),
                        due_ms: action.due_ms, cycle_id: h.map_or_else(|| action.id.clone(), |h| h.id.clone()) });
                }
            }
        }
        cues.sort_by(|a,b| (a.due_ms, &a.review_id, &a.action_id).cmp(&(b.due_ms, &b.review_id, &b.action_id)));
        Ok(cues)
    }

    pub fn decision_due_cues(&mut self, now: i64) -> Result<Vec<DecisionDueCue>, String> {
        let history = self.typed_decision_history()?;
        if history.len() > 512 { return Err("决定通知读取超过512个版本上限；请审阅日志".into()); }
        let mut latest = BTreeMap::new();
        for decision in &history {
            if latest.get(&decision.root).is_none_or(|prior: &&crate::research::decisions::Frozen| prior.version < decision.version) {
                latest.insert(&decision.root, decision);
            }
        }
        let handling = self.decision_alert_view()?;
        let mut states = BTreeMap::new();
        for h in &handling { states.insert(&h.decision_id, h); }
        let mut cues = Vec::new();
        for decision in latest.values() {
            let body = &decision.draft.body;
            let h = states.get(&decision.id);
            if matches!(body.stage, DecisionStage::Plan | DecisionStage::Decision)
                && body.validation_ms > 0 && body.validation_ms <= now
                && !h.is_some_and(|h| matches!(h.choice, Choice::Acknowledge | Choice::Close)
                    || h.choice == Choice::Snooze && h.snoozed_until_ms.is_some_and(|t| t > now)) {
                cues.push(DecisionDueCue { decision_id: decision.id.clone(), due_ms: body.validation_ms,
                    cycle_id: h.map_or_else(|| decision.id.clone(), |h| h.id.clone()) });
            }
        }
        cues.sort_by(|a,b| (a.due_ms, &a.decision_id).cmp(&(b.due_ms, &b.decision_id)));
        Ok(cues)
    }

    pub fn meeting_due_cues(&mut self, now: i64) -> Result<Vec<MeetingDueCue>, String> {
        let inventory = self.meeting_view(None, None, now)?;
        let plans: Vec<_> = inventory.plan_states.iter().filter(|s| s.status == "active").collect();
        if plans.len() > 32 { return Err("会议通知读取超过32个活动计划上限；请审阅日历".into()); }
        let handling = self.meeting_alert_view()?;
        let mut latest = BTreeMap::new();
        for h in &handling { latest.insert((&h.plan_id, &h.candidate_id), h); }
        let mut cues = Vec::new();
        let mut inspected = 0;
        for plan in plans {
            let mut start = 0;
            loop {
                let selected = self.meeting_view(Some(&plan.plan_id), Some(start), now)?
                    .selection.ok_or("会议通知日历选择未返回")?;
                if selected.plan_id != plan.plan_id { return Err("会议通知日历身份不匹配".into()); }
                for c in selected.candidates {
                    inspected += 1;
                    if inspected > 512 { return Err("会议通知读取超过512个期间上限；请审阅日历".into()); }
                    let h = latest.get(&(&plan.plan_id, &c.id));
                    if c.status == "due" && c.archive_id.is_none() && c.period.due_ms <= now
                        && !h.is_some_and(|h| matches!(h.choice, Choice::Acknowledge | Choice::Close)
                            || h.choice == Choice::Snooze && h.snoozed_until_ms.is_some_and(|t| t > now)) {
                        let cycle_id = h.map_or_else(|| c.id.clone(), |h| h.id.clone());
                        cues.push(MeetingDueCue { plan_id: plan.plan_id.clone(), candidate_id: c.id,
                            index: c.period.index, due_ms: c.period.due_ms, cycle_id });
                    }
                }
                match selected.next {
                    Some(next) if next < selected.due && next > start => start = next,
                    Some(next) if next < selected.due => return Err("会议通知日历分页未前进".into()),
                    _ => break,
                }
            }
        }
        cues.sort_by(|a,b| (a.due_ms, &a.plan_id, &a.candidate_id).cmp(&(b.due_ms, &b.plan_id, &b.candidate_id)));
        Ok(cues)
    }

    pub fn review_alert_view(&mut self) -> Result<Vec<Handling>, String> {
        Ok(self.alert_handling_history()?.into_iter()
            .filter(|entry| !entry.review_id.contains(':')).collect())
    }

    pub fn decision_alert_view(&mut self) -> Result<Vec<DecisionHandling>, String> {
        Ok(self.alert_handling_history()?.into_iter().filter_map(decision_handling).collect())
    }

    pub fn sell_alert_view(&mut self) -> Result<Vec<SellHandling>, String> {
        Ok(self.alert_handling_history()?.into_iter().filter_map(sell_handling).collect())
    }

    pub fn meeting_alert_view(&mut self) -> Result<Vec<MeetingHandling>, String> {
        Ok(self.alert_handling_history()?.into_iter().filter_map(meeting_handling).collect())
    }

    pub fn fund_settlement_alert_view(&mut self) -> Result<Vec<FundSettlementHandling>, String> {
        Ok(self.alert_handling_history()?.into_iter().filter_map(fund_settlement_handling).collect())
    }

    fn alert_handling_history(&mut self) -> Result<Vec<Handling>, String> {
        let owner = &self.owner;
        let rows: Vec<(String, String, String, String, i64, Vec<u8>, String)> = self.vault.database().read(|cn| {
            cn.prepare("SELECT id,owner,review_id,action_id,handled_ms,fact_json,fact_sha256 FROM business_alert_handling WHERE owner=?1 ORDER BY seq")?
                .query_map([owner], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?.collect()
        }).map_err(|e| e.to_string())?;
        let mut latest: BTreeMap<(String, String), Handling> = BTreeMap::new();
        let mut history = Vec::with_capacity(rows.len());
        for (id, row_owner, review_id, action_id, handled_ms, body, hash) in rows {
            let entry: Handling = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
            if bytes_hash(&body) != hash || entry.id != id || entry.owner != row_owner
                || entry.owner != *owner || entry.review_id != review_id
                || entry.action_id != action_id || entry.handled_ms != handled_ms
                || serde_json::to_vec(&entry).map_err(|e| e.to_string())? != body
            { return Err("提醒处理历史损坏".into()); }
            let key = (review_id, action_id);
            validate(&entry, latest.get(&key))?;
            latest.insert(key, entry.clone());
            history.push(entry);
        }
        Ok(history)
    }

    pub fn handle_review_alert(&mut self, review_id: &str, action_id: &str, choice: Choice,
        snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<Handling, String> {
        self.financial_writable()?;
        // Authoritative source, not a UI-provided title or a notification cache.
        let view = self.investment_review_view()?;
        let review = view.history.iter().find(|item| item.id == review_id)
            .ok_or("精确复盘版本不存在")?;
        if view.history.iter().any(|item| item.root == review.root && item.version > review.version)
            || !review.draft.body.actions.iter().any(|action|
                action.id == action_id && action.state == State::Planned && action.due_ms <= now)
        { return Err("复盘行动不是当前已到期待办".into()); }
        self.append_alert_handling(review_id, action_id, choice, snoozed_until_ms, reason, now)
    }

    pub fn handle_decision_alert(&mut self, decision_id: &str, choice: Choice,
        snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<DecisionHandling, String> {
        self.financial_writable()?;
        let history = self.typed_decision_history()?;
        let decision = history.iter().find(|item| item.id == decision_id)
            .ok_or("精确决定版本不存在")?;
        if history.iter().any(|item| item.root == decision.root && item.version > decision.version)
            || !matches!(decision.draft.body.stage, DecisionStage::Plan | DecisionStage::Decision)
            || decision.draft.body.validation_ms <= 0
            || decision.draft.body.validation_ms > now
        { return Err("计划或决定不是当前已到期验证提醒".into()); }
        decision_handling(self.append_alert_handling(&format!("decision:{decision_id}"), "validation",
            choice, snoozed_until_ms, reason, now)?).ok_or("提醒类型不匹配".into())
    }

    pub fn handle_sell_alert(&mut self, candidate_id: &str, choice: Choice,
        snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<SellHandling, String> {
        self.financial_writable()?;
        let view = self.sell_followup_view(now)?;
        let candidate = view.candidates.iter().find(|item| item.id == candidate_id)
            .ok_or("精确卖后候选不存在")?;
        if candidate.status != "due" || candidate.report_id.is_some()
            || candidate.due.due_ms > now
            || !view.plan_states.iter().any(|state|
                state.plan_id == candidate.plan_id && state.status == "active")
        { return Err("卖后候选不是当前有效的到期提醒".into()); }
        sell_handling(self.append_alert_handling(&format!("sell:{candidate_id}"), "followup",
            choice, snoozed_until_ms, reason, now)?).ok_or("提醒类型不匹配".into())
    }

    pub fn handle_meeting_alert(&mut self, plan_id: &str, candidate_id: &str, index: u32,
        choice: Choice, snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<MeetingHandling, String> {
        self.financial_writable()?;
        let view = self.meeting_view(Some(plan_id), Some(index), now)?;
        let selection = view.selection.as_ref().ok_or("会议计划没有期间候选")?;
        let candidate = selection.candidates.iter().find(|item|
            item.id == candidate_id && item.period.index == index)
            .ok_or("精确会议期间候选不存在")?;
        if selection.plan_id != plan_id || candidate.status != "due"
            || candidate.archive_id.is_some() || candidate.period.due_ms > now
            || !view.plan_states.iter().any(|state|
                state.plan_id == plan_id && state.status == "active")
        { return Err("会议期间不是当前有效的到期提醒".into()); }
        meeting_handling(self.append_alert_handling(&format!("meeting:{candidate_id}"), plan_id,
            choice, snoozed_until_ms, reason, now)?).ok_or("提醒类型不匹配".into())
    }

    pub fn handle_fund_settlement_alert(&mut self, receipt_id: &str, choice: Choice,
        snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<FundSettlementHandling, String> {
        self.financial_writable()?;
        let view = self.fund_settlement_view()?;
        let receipt = view.receipts.iter().find(|row| row.receipt.preview.id == receipt_id)
            .ok_or("精确基金结算回执不存在")?;
        if receipt.cash_status != "cash_revised_or_reversed_review_required" {
            return Err("基金结算现金关联当前有效，无待复核提醒".into());
        }
        fund_settlement_handling(self.append_alert_handling(
            &format!("fund_settlement:{receipt_id}"), "cash_reconcile", choice,
            snoozed_until_ms, reason, now)?).ok_or("提醒类型不匹配".into())
    }

    fn append_alert_handling(&mut self, subject_id: &str, unit_id: &str, choice: Choice,
        snoozed_until_ms: Option<i64>, reason: &str, now: i64) -> Result<Handling, String> {
        let history = self.alert_handling_history()?;
        let prior = history.iter().rev().find(|entry| entry.review_id == subject_id && entry.action_id == unit_id);
        let prior_id = prior.map(|entry| entry.id.clone());
        let entry = Handling {
            id: KeyId::generate().map_err(|e| e.to_string())?.to_string(),
            owner: self.owner.clone(), review_id: subject_id.into(), action_id: unit_id.into(),
            choice, handled_ms: now, snoozed_until_ms, reason: reason.trim().into(),
        };
        validate(&entry, prior)?;
        let body = serde_json::to_vec(&entry).map_err(|e| e.to_string())?;
        self.vault.database().write(|tx| {
            let latest_id: Option<String> = tx.query_row(
                "SELECT id FROM business_alert_handling WHERE owner=?1 AND review_id=?2 AND action_id=?3 ORDER BY seq DESC LIMIT 1",
                params![entry.owner, entry.review_id, entry.action_id], |row| row.get(0)).optional()?;
            if latest_id != prior_id { return Err(rusqlite::Error::InvalidQuery.into()); }
            tx.execute("INSERT INTO business_alert_handling(id,owner,review_id,action_id,handled_ms,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![entry.id, entry.owner, entry.review_id, entry.action_id, now, body, bytes_hash(&body)])?;
            Ok(())
        }).map_err(|e| e.to_string())?;
        Ok(entry)
    }
}
