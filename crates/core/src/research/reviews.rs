//! Human review text and follow-up state; no investment or financial calculation.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Planned,
    Completed,
    Abandoned,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub text: String,
    pub due_ms: i64,
    pub state: State,
    pub outcome: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub title: String,
    pub original_judgment: String,
    pub observed_result: String,
    pub discipline_and_risks: String,
    pub alternative_explanation: String,
    pub data_gaps: String,
    pub actions: Vec<Action>,
    pub revision_reason: String,
}
pub fn validate(body: &Body, prior: Option<&Body>) -> Result<(), String> {
    fn required(s: &str, max: usize) -> bool {
        !s.trim().is_empty() && s.len() <= max
    }
    if !required(&body.title, 480)
        || [
            &body.original_judgment,
            &body.observed_result,
            &body.discipline_and_risks,
            &body.alternative_explanation,
            &body.data_gaps,
            &body.revision_reason,
        ]
        .iter()
        .any(|s| !required(s, 8192))
    {
        return Err("复盘正文与修订原因必填且须在长度范围内".into());
    }
    if body.actions.is_empty()
        || body
            .actions
            .iter()
            .filter(|a| a.state == State::Planned)
            .count()
            > 32
    {
        return Err("须保留行动记录，同时计划中的行动最多32项".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for a in &body.actions {
        if a.id.len() != 32
            || !a.id.bytes().all(|b| b.is_ascii_hexdigit())
            || !ids.insert(&a.id)
            || !required(&a.text, 2048)
            || a.due_ms < 0
            || a.due_ms > 253402300799999
            || a.outcome.len() > 8192
        {
            return Err("行动标识、内容或目标时点无效".into());
        }
        let old = prior.and_then(|p| p.actions.iter().find(|v| v.id == a.id));
        if let Some(old) = old {
            if a.text != old.text || a.due_ms != old.due_ms {
                return Err("原行动内容与目标时点不可改写".into());
            }
            if old.state != State::Planned && a != old {
                return Err("已结束行动不可改写，请追加新的行动".into());
            }
        } else if a.state != State::Planned {
            return Err("新增行动必须为计划状态".into());
        }
        if (a.state == State::Planned && !a.outcome.is_empty())
            || (a.state != State::Planned && !required(&a.outcome, 8192))
        {
            return Err("计划行动不填结果；完成或放弃须说明结果".into());
        }
    }
    if prior.is_some_and(|p| p.actions.iter().any(|a| !ids.contains(&a.id))) {
        return Err("不得删除原行动".into());
    }
    Ok(())
}
