//! Independent natural-date examples through the public authenticated Ledger seam.
use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
use nanfeng_storage::{
    financial_summary::{FundScopeQuery, Query, ValuationPolicy},
    identity_fund_orders::{Draft, Preview},
    identity_workspace::IdentityCache,
    ledger_workflow::Ledger,
};
use std::sync::Arc;
#[path = "../test-support/identity_fixture.rs"]
mod identity;
use identity::{TestKeys, profile, session};
fn day(s: &str) -> i64 {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp_millis()
}

struct Fixture {
    _root: tempfile::TempDir,
    ledger: Ledger<TestKeys>,
    platform: String,
    cash: String,
    clock: i64,
    rights: std::collections::BTreeMap<String, serde_json::Value>,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let owner = profile("11111111111111111111111111111111");
        let grant = cache
            .save_verified(&owner, "fixture", &session(&owner))
            .unwrap();
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
        let p = ledger
            .preview_mapped(
                nanfeng_storage::ledger_workflow::Input::Account {
                    label: "explicit fund cash".into(),
                    opening: "1000".parse().unwrap(),
                    opening_ms: day("2024-12-31"),
                    evidence: "isolated opening cash".into(),
                },
                day("2026-01-01") + 10,
                Some("CNY".into()),
                None,
            )
            .unwrap();
        let cash = ledger
            .confirm(&p.token, day("2026-01-01") + 11)
            .unwrap()
            .result
            .account
            .id;
        let platform = ledger
            .configure_fund_account(
                FundPlatform::Southern,
                None,
                "series fund".into(),
                true,
                "isolated".into(),
                true,
                day("2026-01-01") + 2,
            )
            .unwrap()
            .id;
        Self {
            _root: root,
            ledger,
            platform,
            cash,
            clock: day("2026-01-20"),
            rights: Default::default(),
        }
    }
    fn nav(&mut self, date: &str, price: &str, id: u32) {
        let group=self.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
        self.ledger.record_fund_nav_observation(&group.account,&nanfeng_core::fund_nav::FundNavObservation {
            id:format!("{id:032x}"),catalog:group.catalog,fund:group.fund,currency:"CNY".into(),
            kind:nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,nav:price.parse().unwrap(),nav_date_ms:Some(day(date)),
            disclosure_date_ms:Some(day(date)+86400000),collected_ms:day(date)+86400001,
            qdii:true,source:format!("independent official {date}"),raw_fingerprint:"d".repeat(64),confidence:"official source".into(),
        }).unwrap();
    }
    fn tick(&mut self) -> i64 {
        self.clock += 1;
        self.clock
    }
    fn statement(&mut self, date: &str, nav: &str, shares: &str, cost: &str) -> String {
        let at = day(date);
        let bytes=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"SERIES001","currency":"CNY","scope":"single_fund_position","shares":shares,"nav":nav,"book_cost":cost,"cost_basis":"remaining_book_cost","as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at+86400000,"status":"confirmed","source":"isolated official confirmation"})).unwrap();
        let now = self.tick();
        let file = self
            .ledger
            .archive_fund(&self.platform, "source.json".into(), bytes, true, now)
            .unwrap();
        assert!(file.issues.is_empty(), "{:?}", file.issues);
        let now = self.tick();
        self.ledger
            .confirm_fund(&file.id, &file.raw_sha256, true, now)
            .unwrap();
        file.id
    }
    fn order(
        &mut self,
        statement: &str,
        kind: FundOrderKind,
        date: &str,
        shares: &str,
        value: &str,
        nav: &str,
    ) -> (String, String, String, String) {
        let at = day(date);
        let now = self.tick();
        let p = self
            .ledger
            .prepare_fund_order(
                Draft {
                    statement_id: statement.into(),
                    kind,
                    currency: "CNY".into(),
                    amount: matches!(
                        kind,
                        FundOrderKind::OpeningPosition
                            | FundOrderKind::Subscribe
                            | FundOrderKind::CashDividend
                            | FundOrderKind::ReinvestDividend
                    )
                    .then(|| value.parse().unwrap()),
                    shares: matches!(kind, FundOrderKind::OpeningPosition | FundOrderKind::Redeem)
                        .then(|| shares.parse().unwrap()),
                    order_ms: at,
                    estimate: None,
                    estimate_ms: None,
                    reason: "independent formal order".into(),
                    distribution_ref: matches!(
                        kind,
                        FundOrderKind::CashDividend | FundOrderKind::ReinvestDividend
                    )
                    .then(|| format!("distribution-{date}")),
                    corrects: None,
                },
                now,
            )
            .unwrap();
        let (order, fingerprint) = match &p {
            Preview::Candidate(p) => (p.order.id.clone(), p.order.source_fingerprint.clone()),
            _ => panic!("{:?}", serde_json::to_value(&p).unwrap()),
        };
        let now = self.tick();
        self.ledger
            .finish_fund_order_preview(&p, true, now)
            .unwrap();
        let now = self.tick();
        let mut wire = serde_json::json!({"order_id":order,"shares":shares,"value":value,"nav":nav,"confirmation_ms":at,"nav_ms":at,"disclosure_ms":at+86400000,"status":"confirmed"});
        if kind == FundOrderKind::CashDividend {
            wire["shares"] = serde_json::Value::Null;
        }
        if let Some(rights) = self.rights.get(date) {
            wire["distribution_ref"] = rights["distribution_ref"].clone();
            wire["distribution_rights"] = rights.clone();
        }
        let file = self
            .ledger
            .archive_fund_confirmation(
                &order,
                "confirmation.json".into(),
                serde_json::to_vec(&wire).unwrap(),
                true,
                now,
            )
            .unwrap();
        assert!(file.issues.is_empty(), "{:?}", file.issues);
        let now = self.tick();
        let p = self
            .ledger
            .prepare_fund_confirmation(&file.id, now)
            .unwrap();
        let now = self.tick();
        self.ledger
            .finish_fund_order_preview(&p, true, now)
            .unwrap();
        (order, fingerprint, file.id, file.raw_sha256)
    }
    fn rights(&mut self, statement: &str, date: &str, gross: &str, fee: &str, tax: &str) {
        let group = self.ledger.fund_portfolio_inventory().unwrap().groups[0]
            .group
            .clone();
        let at = day(date);
        let mut rights = serde_json::json!({"distribution_ref":format!("distribution-{date}"),"currency":"CNY","amount":gross,"effective_ms":at,"fee":fee,"tax":tax,"source":"independent bank distribution and deductions"});
        if fee != "0" {
            rights["fee_effective_ms"] = at.into();
        }
        if tax != "0" {
            rights["tax_effective_ms"] = at.into();
        }
        self.rights.insert(date.into(), rights.clone());
        for key in ["effective_ms", "fee_effective_ms", "tax_effective_ms"] {
            if let Some(at) = rights[key].as_i64() {
                rights[key] = at.to_string().into();
            }
        }
        let document=serde_json::to_vec(&serde_json::json!({"version":1,"account_reference":group.account,"catalog":group.catalog,"fund":group.fund,"rights":rights})).unwrap();
        let original = nanfeng_storage::fund_account_originals::Original {
            id: format!("{:032x}", self.clock),
            scope: self
                .ledger
                .fund_account_original_scope(&self.platform)
                .unwrap(),
            canonical_source: nanfeng_core::research::SourceReference::Archive(
                "independent-distribution.json".into(),
            ),
            published_ms: at + 86400000,
            collected_ms: at + 86400001,
            document_sha256: nanfeng_core::research::bytes_hash(&document),
            document,
            archive_extraction: None,
        };
        let now = self.tick();
        self.ledger
            .archive_fund_account_original(&self.platform, &original, true, now)
            .unwrap();
        let now = self.tick();
        let p = self
            .ledger
            .prepare_fund_distribution_entitlement(
                nanfeng_storage::fund_distribution_entitlements::Draft {
                    statement_id: statement.into(),
                    original_id: original.id,
                    original_sha256: original.document_sha256,
                    reason: "independent actual gross fee and tax".into(),
                },
                now,
            )
            .unwrap();
        let now = self.tick();
        self.ledger
            .confirm_fund_distribution_entitlement(&p, true, now)
            .unwrap();
    }
    fn settle(
        &mut self,
        o: &(String, String, String, String),
        date: &str,
        actual: &str,
        fee: Option<&str>,
    ) {
        let now = self.tick();
        let raw=serde_json::to_vec(&serde_json::json!({"order_id":o.0,"confirmation_id":o.2,"order_source_fingerprint":o.1,"confirmation_evidence_fingerprint":o.3,"currency":"CNY","source":"synthetic bank","source_ref":format!("cash-{}",o.0),"status":"settled","settlement_ms":day(date),"actual_amount":actual,"fee_amount":fee})).unwrap();
        let file = self
            .ledger
            .archive_fund_settlement(&o.0, "cash.json".into(), raw, true, now)
            .unwrap();
        assert!(file.issues.is_empty(), "{:?}", file.issues);
        let now = self.tick();
        let p = self
            .ledger
            .prepare_fund_settlement(
                nanfeng_storage::fund_settlements::Draft {
                    file_id: file.id,
                    cash_account: self.cash.clone(),
                    choice: nanfeng_storage::fund_settlements::Choice::Create {
                        business_order: 1,
                        order_domain: "isolated series bank".into(),
                    },
                    reason: "independent settlement".into(),
                },
                now,
            )
            .unwrap();
        let now = self.tick();
        self.ledger.finish_fund_settlement(&p, true, now).unwrap();
    }
    fn summary(
        &mut self,
        cash: bool,
        to: &str,
    ) -> (nanfeng_storage::financial_summary::Report, String) {
        let groups = self.ledger.fund_portfolio_inventory().unwrap().groups;
        let account = groups[0].group.account.clone();
        let now = self.tick();
        let p = self
            .ledger
            .prepare_fund_portfolio_scope(
                nanfeng_storage::fund_portfolio::Draft {
                    label: "explicit fund scope".into(),
                    cash_accounts: if cash {
                        vec![self.cash.clone()]
                    } else {
                        vec![]
                    },
                    groups: vec![groups[0].group.id.clone()],
                    reason: "explicit fund and cash selection".into(),
                },
                now,
            )
            .unwrap();
        let now = self.tick();
        let scope = self
            .ledger
            .finish_fund_portfolio_scope(&p, true, now)
            .unwrap()
            .unwrap();
        let query = Query {
            currency: "CNY".into(),
            at_ms: day(to) + 86399999,
            known_ms: self.clock + 1,
            market_offset: 480,
            market_max_age: 300000,
            fx_max_age: 300000,
            valuation_policy: ValuationPolicy::FundEntitlementsV4,
            fund_scope: Some(FundScopeQuery {
                id: scope.id,
                nav_max_age_ms: 604800000,
            }),
        };
        (self.ledger.reporting_summary(&query).unwrap(), account)
    }
}
#[test]
fn changing_holdings_and_internal_settlements_preserve_the_explicit_cash_scope() {
    let mut f = Fixture::new();
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2026-01-02",
        "10",
        "100",
        "10",
    );
    let buy = f.order(
        &first,
        FundOrderKind::Subscribe,
        "2026-01-05",
        "10",
        "110",
        "11",
    );
    f.settle(&buy, "2026-01-05", "110", None);
    f.statement("2026-01-05", "11", "20", "210");
    let sell = f.order(
        &first,
        FundOrderKind::Redeem,
        "2026-01-06",
        "5",
        "60.5",
        "12.1",
    );
    f.settle(&sell, "2026-01-06", "60", Some("0.5"));
    f.statement("2026-01-06", "12.1", "15", "157.5");
    let (summary, account) = f.summary(true, "2026-01-06");
    let a = f
        .ledger
        .fund_ledger_account_analysis(&summary, &[account], None, None)
        .unwrap();
    let p = a.performance.unwrap();
    assert_eq!(p.points.len(), 2);
    assert_eq!(p.points[1].net_assets.unwrap().to_string(), "1131.5");
    assert_eq!(
        p.points[1].profit.map(|v| v.to_string()),
        Some("31.5".into()),
        "internal subscription/redemption must never count as external flows or subtract the settlement fee twice"
    );
    assert!(p.points.iter().all(|p| p.external_flows.is_empty()));
    assert!(matches!(
        p.points[1].twr,
        nanfeng_core::strict_returns::StrictTwrStatus::Certified { .. }
    ));
    assert_eq!(a.scope.unwrap().cash_accounts, vec![f.cash]);
    let calendar = a.calendar.unwrap();
    assert_eq!(calendar.days[1].profit.unwrap().to_string(), "21.5");
    for cell in calendar.days.iter().chain(&calendar.months).chain(&calendar.stage) {
        let split=cell.fx_split.as_ref().expect("account/fund capital boundary has an endpoint split");
        assert!(split.issue.is_none(), "{:?}",split.issue);
        assert_eq!(split.fx_change.map(|v|v.to_string()),Some("0".into()));
        assert_eq!(split.native_change_at_closing_rate.map(|v|v.to_string()),Some("0".into()));
    }

    assert_eq!(
        calendar.days[1].contributions[0]
            .profit
            .unwrap()
            .to_string(),
        "21.5"
    );
    assert_eq!(
        calendar.months[0].contributions[0]
            .profit
            .unwrap()
            .to_string(),
        "31.5"
    );
}

#[test]
fn formal_fund_natural_dates_reach_performance_and_calendar_without_writes() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&owner, "fixture", &session(&owner))
        .unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let platform = ledger
        .configure_fund_account(
            FundPlatform::Southern,
            None,
            "series fund".into(),
            true,
            "isolated".into(),
            true,
            day("2026-01-01"),
        )
        .unwrap();
    let mut first = String::new();
    for (date, nav) in [
        ("2026-01-02", "10"),
        ("2026-01-05", "11"),
        ("2026-01-06", "12.1"),
    ] {
        let at = day(date);
        let bytes=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"SERIES001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":nav,"book_cost":"100","cost_basis":"remaining_book_cost","as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at+86400000,"status":"confirmed","source":"isolated official confirmation"})).unwrap();
        let file = ledger
            .archive_fund(
                &platform.id,
                "source.json".into(),
                bytes,
                true,
                at + 86400001,
            )
            .unwrap();
        assert!(file.issues.is_empty(), "{:?}", file.issues);
        ledger
            .confirm_fund(&file.id, &file.raw_sha256, true, at + 86400002)
            .unwrap();
        if first.is_empty() {
            first = file.id;
        }
    }
    let at = day("2026-01-02");
    let p = ledger
        .prepare_fund_order(
            Draft {
                statement_id: first,
                kind: FundOrderKind::OpeningPosition,
                currency: "CNY".into(),
                amount: Some("100".parse().unwrap()),
                shares: Some("10".parse().unwrap()),
                order_ms: at,
                estimate: None,
                estimate_ms: None,
                reason: "reviewed opening".into(),
                distribution_ref: None,
                corrects: None,
            },
            day("2026-01-08"),
        )
        .unwrap();
    let order = match &p {
        Preview::Candidate(p) => p.order.id.clone(),
        _ => panic!(),
    };
    ledger
        .finish_fund_order_preview(&p, true, day("2026-01-08") + 1)
        .unwrap();
    let file=ledger.archive_fund_confirmation(&order,"opening.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"10","value":"100","nav":"10","confirmation_ms":at,"nav_ms":at,"disclosure_ms":at+86400000,"status":"confirmed"})).unwrap(),true,day("2026-01-08")+2).unwrap();
    let p = ledger
        .prepare_fund_confirmation(&file.id, day("2026-01-08") + 3)
        .unwrap();
    ledger
        .finish_fund_order_preview(&p, true, day("2026-01-08") + 4)
        .unwrap();
    let groups = ledger.fund_portfolio_inventory().unwrap().groups;
    let p = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "explicit holdings only".into(),
                cash_accounts: vec![],
                groups: vec![groups[0].group.id.clone()],
                reason: "no cash included".into(),
            },
            day("2026-01-09"),
        )
        .unwrap();
    let scope = ledger
        .finish_fund_portfolio_scope(&p, true, day("2026-01-09") + 1)
        .unwrap()
        .unwrap();
    let query = Query {
        currency: "CNY".into(),
        at_ms: day("2026-01-06") + 86399999,
        known_ms: day("2026-01-10"),
        market_offset: 480,
        market_max_age: 300000,
        fx_max_age: 300000,
        valuation_policy: ValuationPolicy::FundEntitlementsV4,
        fund_scope: Some(FundScopeQuery {
            id: scope.id,
            nav_max_age_ms: 604800000,
        }),
    };
    let summary = ledger.reporting_summary(&query).unwrap();
    let before = serde_json::to_vec(&ledger.fund_order_view(query.known_ms).unwrap()).unwrap();
    let a = ledger
        .fund_ledger_account_analysis(&summary, &[groups[0].group.account.clone()], None, None)
        .unwrap();
    let performance = a
        .performance
        .as_ref()
        .expect("formal fund history must be implemented");
    assert_eq!(performance.points.len(), 2);
    assert_eq!(performance.from_ms, Some(day("2026-01-02")));
    assert_eq!(performance.points[1].at_ms, day("2026-01-06"));
    assert_eq!(performance.points[1].net_assets.unwrap().to_string(), "121");
    assert_eq!(performance.points[1].profit.unwrap().to_string(), "21");
    assert_eq!(
        serde_json::to_value(&performance.points[1].twr).unwrap()["interval"]["lower"],
        "0.21"
    );
    assert_eq!(
        performance.points[1]
            .mwr_period
            .as_ref()
            .unwrap()
            .lower
            .to_string(),
        "0.21"
    );
    let calendar = a.calendar.as_ref().unwrap();
    assert_eq!(calendar.days.len(), 2);
    assert_eq!(calendar.days[0].key, "2026-01-05");
    assert_eq!(calendar.days[0].profit.unwrap().to_string(), "10");
    assert!(
        calendar.days[0].partial,
        "Friday to Monday is an observed interval, never fabricated weekend daily returns"
    );
    assert_eq!(calendar.days[1].profit.unwrap().to_string(), "11");
    assert_eq!(calendar.months[0].profit.unwrap().to_string(), "21");
    assert!(
        a.principal_return.rate.is_none(),
        "opening position cost is not user account principal"
    );
    assert_eq!(
        serde_json::to_vec(&ledger.fund_order_view(query.known_ms).unwrap()).unwrap(),
        before
    );
    assert_eq!(
        serde_json::to_vec(&ledger.reporting_summary(&query).unwrap()).unwrap(),
        serde_json::to_vec(&summary).unwrap()
    );
    let filtered = ledger
        .fund_ledger_account_analysis(
            &summary,
            &[groups[0].group.account.clone()],
            Some("2026-01-06"),
            None,
        )
        .unwrap();
    assert_eq!(
        filtered.performance.unwrap().points[0]
            .profit
            .unwrap()
            .to_string(),
        "11"
    );
}

#[test]
fn cash_and_reinvested_dividends_keep_independent_fee_tax_without_double_deduction() {
    for reinvest in [false, true] {
        let mut f = Fixture::new();
        let first = f.statement("2026-01-02", "10", "10", "100");
        f.order(
            &first,
            FundOrderKind::OpeningPosition,
            "2026-01-02",
            "10",
            "100",
            "10",
        );
        f.rights(&first, "2026-01-05", "20", "1", "3");
        let o = f.order(
            &first,
            if reinvest {
                FundOrderKind::ReinvestDividend
            } else {
                FundOrderKind::CashDividend
            },
            "2026-01-05",
            if reinvest { "2" } else { "0" },
            "16",
            "8",
        );
        if !reinvest {
            f.settle(&o, "2026-01-05", "16", None);
        }
        f.statement(
            "2026-01-05",
            "8",
            if reinvest { "12" } else { "10" },
            if reinvest { "116" } else { "100" },
        );
        f.statement(
            "2026-01-06",
            "9",
            if reinvest { "12" } else { "10" },
            if reinvest { "116" } else { "100" },
        );
        let (summary, account) = f.summary(true, "2026-01-06");
        let a = f
            .ledger
            .fund_ledger_account_analysis(&summary, &[account], None, None)
            .unwrap();
        let p = a.performance.unwrap();
        assert_eq!(p.points[0].profit.unwrap().to_string(), "-4");
        assert_eq!(
            p.points[1].profit.unwrap().to_string(),
            if reinvest { "8" } else { "6" }
        );
        assert_eq!(a.rows[0].fees.map(|v| v.to_string()), Some("-1".into()));
        assert_eq!(a.rows[0].taxes.map(|v| v.to_string()), Some("-3".into()));
        assert_eq!(a.rows[0].dividends.unwrap().to_string(), "16");
        assert_eq!(
            a.rows[0].profit.unwrap().to_string(),
            if reinvest { "8" } else { "6" }
        );
    }
}

#[test]
fn full_redemption_has_a_real_calendar_endpoint_without_a_new_nav_or_position_statement() {
    let mut f = Fixture::new();
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2026-01-02",
        "10",
        "100",
        "10",
    );
    let sell = f.order(
        &first,
        FundOrderKind::Redeem,
        "2026-01-05",
        "10",
        "110",
        "11",
    );
    f.settle(&sell, "2026-01-05", "108", Some("2"));
    let (summary, account) = f.summary(true, "2026-01-06");
    let a = f
        .ledger
        .fund_ledger_account_analysis(&summary, &[account], None, None)
        .unwrap();
    assert!(a.rows[0].closed);
    assert_eq!(a.rows[0].profit.unwrap().to_string(), "8");
    assert_eq!(a.rows[0].realized.unwrap().to_string(), "8");
    assert_eq!(a.rows[0].fees.unwrap().to_string(), "-2");
    let p = a.performance.unwrap();
    assert_eq!(
        p.points.len(),
        1,
        "a zero replayed position needs no new official NAV"
    );
    assert_eq!(p.points[0].at_ms, day("2026-01-05"));
    assert_eq!(p.points[0].profit.unwrap().to_string(), "8");
    assert_eq!(a.calendar.unwrap().days[0].key, "2026-01-05");
    let record = a.rows[0]
        .records
        .iter()
        .find(|r| r["source"]["description"] == "赎回")
        .unwrap();
    assert_eq!(record["source"]["report_date"], "2026-01-05");
    assert_eq!(record["source"]["disclosure_date"], "2026-01-06");
    assert_eq!(record["source"]["collected_date"], "2026-01-20");
}

#[test]
fn offsetting_unclassified_cash_cannot_masquerade_as_no_external_flows() {
    let mut f = Fixture::new();
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2026-01-02",
        "10",
        "100",
        "10",
    );
    f.statement("2026-01-06", "11", "10", "100");
    for (date, amount) in [("2026-01-03", "100"), ("2026-01-05", "-100")] {
        let now = f.tick();
        let p = f
            .ledger
            .preview(
                nanfeng_storage::ledger_workflow::Input::Cash {
                    account: f.cash.clone(),
                    amount: amount.parse().unwrap(),
                    effective_ms: day(date),
                    order: 1,
                    evidence: "unclassified actual cash".into(),
                },
                now,
            )
            .unwrap();
        let now = f.tick();
        f.ledger.confirm(&p.token, now).unwrap();
    }
    let (summary, account) = f.summary(true, "2026-01-06");
    let a = f
        .ledger
        .fund_ledger_account_analysis(&summary, &[account], None, None)
        .unwrap();
    let p = &a.performance.unwrap().points[0];
    assert_eq!(p.net_assets.unwrap().to_string(), "1110");
    assert!(p.profit.is_none());
    assert!(!matches!(
        p.twr,
        nanfeng_core::strict_returns::StrictTwrStatus::Certified { .. }
    ));
    assert!(p.issues.iter().any(|s| s.contains("资金流边界")));
    for cell in a.calendar.unwrap().months {
        assert!(cell.profit.is_none());
        let split=cell.fx_split.expect("unclassified cash must retain an explicit FX split gap");
        assert!(split.issue.is_some());assert!(split.fx_change.is_none());assert!(split.native_change_at_closing_rate.is_none());
    }

}

#[test]
fn holdings_only_uses_settled_external_capital_and_same_nav_boundary_for_twr() {
    let mut f = Fixture::new();
    let first = f.statement("2025-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2025-01-02",
        "10",
        "100",
        "10",
    );
    let buy = f.order(
        &first,
        FundOrderKind::Subscribe,
        "2025-10-02",
        "10",
        "110",
        "11",
    );
    f.settle(&buy, "2025-10-02", "110", Some("0"));
    f.statement("2025-10-02", "11", "20", "210");
    f.statement("2026-01-02", "12.1", "20", "210");
    let (summary, account) = f.summary(false, "2026-01-02");
    let a = f
        .ledger
        .fund_ledger_account_analysis(&summary, &[account], None, None)
        .unwrap();
    let p = a.performance.unwrap();
    assert_eq!(p.points[1].profit.unwrap().to_string(), "32");
    assert_eq!(
        p.points[0].external_flows[0].amount.unwrap().to_string(),
        "110"
    );
    assert_eq!(
        serde_json::to_value(&p.points[1].twr).unwrap()["interval"]["lower"],
        "0.21"
    );
    assert!(
        p.points[1]
            .mwr_period
            .as_ref()
            .unwrap()
            .lower
            .checked_sub_exact("0.21".parse().unwrap())
            .unwrap()
            .is_positive(),
        "late contribution makes money-weighted performance differ from TWR"
    );
}

#[test]
fn a_missing_opening_nav_never_silently_expands_the_requested_return_window() {
    let mut f = Fixture::new();
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2026-01-02",
        "10",
        "100",
        "10",
    );
    f.statement("2026-01-05", "11", "10", "100");
    f.statement("2026-01-06", "12.1", "10", "100");
    let (summary, account) = f.summary(true, "2026-01-06");
    let a = f
        .ledger
        .fund_ledger_account_analysis(&summary, &[account], Some("2026-01-04"), None)
        .unwrap();
    let p = a.performance.unwrap();
    assert_eq!(p.from_ms, Some(day("2026-01-05")));
    assert_eq!(p.points.len(), 1);
    assert_eq!(p.points[0].profit.unwrap().to_string(), "11");
    assert!(a.rows[0].profit.is_none());
    assert!(a.issues.iter().any(|s| s.contains("起点")));
}

#[test]
fn four_fund_benchmarks_use_the_same_verified_natural_dates_and_historical_fx() {
    let mut f = Fixture::new();
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(
        &first,
        FundOrderKind::OpeningPosition,
        "2026-01-02",
        "10",
        "100",
        "10",
    );
    f.statement("2026-01-05", "11", "10", "100");
    f.statement("2026-01-06", "12.1", "10", "100");
    let (summary, account) = f.summary(false, "2026-01-06");
    let mut raw = vec![];
    for id in ["csi300", "sse", "sp500", "ndx", "fx_usdcny"] {
        let body = if id == "csi300" || id == "sse" {
            let symbol = if id == "csi300" {
                "sh000300"
            } else {
                "sh000001"
            };
            serde_json::json!({"code":0,"data":{symbol:{"day":[["2026-01-02","100","100"],["2026-01-05","110","110"],["2026-01-06","121","121"]]}}})
        } else {
            let symbol = if id == "sp500" {
                "^GSPC"
            } else if id == "ndx" {
                "^NDX"
            } else {
                "CNY=X"
            };
            serde_json::json!({"chart":{"result":[{"meta":{"symbol":symbol,"currency":if id=="fx_usdcny"{"CNY"}else{"USD"},"exchangeTimezoneName":if id=="fx_usdcny"{"Europe/London"}else{"America/New_York"},"dataGranularity":"1d"},"timestamp":[day("2026-01-02")/1000+43200,day("2026-01-05")/1000+43200,day("2026-01-06")/1000+43200],"indicators":{"quote":[{"close":if id=="fx_usdcny"{vec![7,7,7]}else{vec![100,110,121]}}]}}]}})
        };
        raw.push(nanfeng_core::account_analysis::benchmarks::RawHistory {
            id: id.into(),
            body: body.to_string(),
            fetched_ms: day("2026-01-20"),
        });
    }
    let a = f
        .ledger
        .fund_ledger_account_analysis_with_benchmarks(
            &summary,
            &[account.clone()],
            None,
            None,
            &raw,
        )
        .unwrap();
    let json = serde_json::to_value(a).unwrap();
    let comparisons = json["benchmarks"]
        .as_array()
        .expect("fund benchmark output must exist");
    assert_eq!(comparisons.len(), 4);
    for b in comparisons {
        assert_eq!(b["currency"], "CNY");
        assert!(b["issue"].is_null(), "{b}");
        assert_eq!(b["points"][1]["at_ms"], day("2026-01-06"));
        assert_eq!(b["points"][1]["twr"]["lower"], "0.21");
        assert_eq!(b["points"][1]["twr_lead_pp"]["lower"], "0");
    }
    let duplicate = vec![raw[0].clone(), raw[0].clone()];
    assert!(
        f.ledger
            .fund_ledger_account_analysis_with_benchmarks(
                &summary,
                &[account],
                None,
                None,
                &duplicate
            )
            .is_err()
    );
}

#[test]
fn independent_official_nav_revalues_history_without_rewriting_frozen_reports() {
    use nanfeng_core::fund_nav::{FundNavKind, FundNavObservation};
    let mut f = Fixture::new();
    f.clock=day("2026-01-03");
    let first = f.statement("2026-01-02", "10", "10", "100");
    f.order(&first, FundOrderKind::OpeningPosition, "2026-01-02", "10", "100", "10");
    f.clock=day("2026-01-20");
    let (summary, account) = f.summary(false, "2026-01-06");
    let frozen = serde_json::to_vec(&summary).unwrap();
    let old_profit = serde_json::to_vec(&f.ledger.fund_performance(&summary).unwrap()).unwrap();
    let group = summary.fund_portfolio.as_ref().unwrap().rows[0].group.clone();
    for (n, date, nav) in [(901, "2026-01-05", "11"), (902, "2026-01-06", "12.1")] {
        let observation = FundNavObservation {
            id: format!("{n:032x}"), catalog: group.catalog.clone(), fund: group.fund.clone(), currency: "CNY".into(),
            kind: FundNavKind::OfficialDisclosed, nav: nav.parse().unwrap(), nav_date_ms: Some(day(date)),
            disclosure_date_ms: Some(day(date)+86400000), collected_ms: day(date)+86400001,
            qdii: true, source: format!("independent official NAV {date}"), raw_fingerprint: "b".repeat(64), confidence: "official source".into(),
        };
        assert!(f.ledger.record_fund_nav_observation("foreign-account", &observation).is_err());
        f.ledger.record_fund_nav_observation(&account, &observation).unwrap();
    }
    let analysis = f.ledger.fund_ledger_account_analysis(&summary, &[account.clone()], None, None).unwrap();
    let bound_source = analysis.nav_source.clone().unwrap();
    let frozen_analysis = serde_json::to_vec(&analysis).unwrap();
    let performance = analysis.performance.as_ref().unwrap();
    assert_eq!(performance.points.len(), 2, "independent NAV dates must enter actual revaluation");
    assert_eq!(performance.points[0].profit.unwrap().to_string(), "10");
    assert_eq!(performance.points[1].profit.unwrap().to_string(), "21");
    assert_eq!(performance.points[1].net_assets.unwrap().to_string(), "121");
    assert_eq!(analysis.rows[0].profit.unwrap().to_string(), "21");
    assert_eq!(analysis.rows[0].quantity.unwrap().to_string(), "10");
    // QDII NAV attribution is independent of disclosure and acquisition cutoff.
    let mut early = summary.query.clone(); early.known_ms = day("2026-01-07")-1;
    let early = f.ledger.reporting_summary(&early).unwrap();
    let early = f.ledger.fund_ledger_account_analysis(&early, &[account.clone()], None, None).unwrap();
    assert_eq!(early.performance.unwrap().points.len(), 1);
    assert_eq!(early.rows[0].value.unwrap().to_string(), "110");
    let mut earlier_at = summary.query.clone(); earlier_at.at_ms = day("2026-01-05")+86399999;
    let earlier_at = f.ledger.reporting_summary(&earlier_at).unwrap();
    let earlier_at = f.ledger.fund_ledger_account_analysis(&earlier_at, &[account.clone()], None, None).unwrap();
    assert_eq!(earlier_at.rows[0].value.unwrap().to_string(), "110");
    let late = FundNavObservation {
        id: format!("{:032x}", 903), catalog: group.catalog.clone(), fund: group.fund.clone(), currency: "CNY".into(),
        kind: FundNavKind::OfficialDisclosed, nav: "99".parse().unwrap(), nav_date_ms: Some(day("2026-01-06")),
        disclosure_date_ms: Some(day("2026-01-21")), collected_ms: day("2026-01-21")+1,
        qdii: true, source: "late conflicting independent source".into(), raw_fingerprint: "c".repeat(64), confidence: "official source".into(),
    };
    f.ledger.record_fund_nav_observation(&account, &late).unwrap();
    let replay = f.ledger.fund_ledger_account_analysis_at_nav_source(&summary, &[account.clone()], None, None, &[], Some(&bound_source)).unwrap();
    assert_eq!(serde_json::to_vec(&replay).unwrap(), frozen_analysis);
    let current = f.ledger.fund_ledger_account_analysis(&summary, &[account.clone()], None, None).unwrap();
    assert_eq!(current.rows[0].value.unwrap().to_string(), "121", "late source may not leak through known cutoff");
    let mut bad_source=bound_source.clone();bad_source.sha256="0".repeat(64);
    assert!(f.ledger.fund_ledger_account_analysis_at_nav_source(&summary, &[account.clone()], None, None, &[], Some(&bad_source)).is_err());
    let mut later=summary.query.clone();later.known_ms=day("2026-01-22");
    let later=f.ledger.reporting_summary(&later).unwrap();
    let later=f.ledger.fund_ledger_account_analysis(&later,&[account],None,None).unwrap();
    assert!(later.rows[0].value.is_none(), "conflicting official NAV must not become an arbitrary price");
    assert_eq!(serde_json::to_vec(&summary).unwrap(), frozen);
    assert_eq!(serde_json::to_vec(&f.ledger.fund_performance(&summary).unwrap()).unwrap(), old_profit);
}

#[test]
fn independent_nav_revalues_changing_shares_and_preserves_actual_cash_owners() {
    let mut f=Fixture::new();
    let first=f.statement("2026-01-02","10","10","100");
    f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
    let buy=f.order(&first,FundOrderKind::Subscribe,"2026-01-05","10","110","11");
    f.settle(&buy,"2026-01-05","110",None);
    let sell=f.order(&first,FundOrderKind::Redeem,"2026-01-06","5","60.5","12.1");
    f.settle(&sell,"2026-01-06","60",Some("0.5"));
    // Neither transaction is followed by another holding statement.
    f.nav("2026-01-05","11",911);f.nav("2026-01-06","12.1",912);
    let (summary,account)=f.summary(true,"2026-01-06");
    let analysis=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();
    let p=analysis.performance.unwrap();assert_eq!(p.points.len(),2);
    assert_eq!(p.points[1].net_assets.unwrap().to_string(),"1131.5");
    assert_eq!(p.points[1].profit.unwrap().to_string(),"31.5");
    assert!(p.points.iter().all(|p|p.external_flows.is_empty()));
    assert_eq!(analysis.rows[0].quantity.unwrap().to_string(),"15");
    assert_eq!(analysis.rows[0].profit.unwrap().to_string(),"31.5");
    assert_eq!(analysis.calendar.unwrap().days[1].contributions[0].profit.unwrap().to_string(),"21.5");
    let earlier=f.ledger.fund_ledger_account_analysis(&summary,&[account],None,Some("2026-01-05")).unwrap();
    assert_eq!(earlier.rows[0].quantity.unwrap().to_string(),"20");
    assert_eq!(earlier.rows[0].records.len(),2,"custom cutoff excludes later redemption records");
}

#[test]
fn formal_principal_uses_confirmed_scope_capital_and_never_position_cost(){
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-05","11",941);f.nav("2026-01-06","12.1",942);
 let now=f.tick();let stock=f.ledger.define_security("LOOK","XNAS","USD","合成底层持仓","independent identity",nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,now).unwrap();
 let group=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();let now=f.tick();
 let p=f.ledger.prepare_fund_overlap_fact(nanfeng_storage::identity_fund_overlap::Draft::Disclosure(nanfeng_storage::identity_fund_overlap::DisclosureDraft{catalog:stock.catalog,fund_catalog:Some(group.catalog),fund:group.fund,as_of_ms:day("2026-01-02"),published_ms:day("2026-01-03"),source:"independent partial fund holdings".into(),record_key:"lookthrough-source".into(),evidence:"explicit 50% disclosed component".into(),coverage:nanfeng_core::fund_overlap::Coverage::Partial,quality:nanfeng_core::fund_overlap::DataQuality::Confirmed,components:vec![nanfeng_core::fund_overlap::FundComponent{instrument:stock.instrument,nav_weight:Some("0.5".parse().unwrap()),nested_fund:None}]}),now).unwrap();let now=f.tick();f.ledger.finish_fund_overlap(&p.token,true,true,now).unwrap();
 let(summary,account)=f.summary(true,"2026-01-06");let scope=summary.fund_portfolio.as_ref().unwrap().scope.id.clone();
 let history=serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-06","opening":"1100","flows":[]})).unwrap();
 f.ledger.record_account_principal(&format!("{:032x}",940),&scope,"CNY",history,"independent opening fund100 plus cash1000; confirmed capital1100",true,f.clock).unwrap();
 let retry=f.ledger.record_account_principal(&format!("{:032x}",940),&scope,"CNY",serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-06","opening":"1100","flows":[]})).unwrap(),"independent opening fund100 plus cash1000; confirmed capital1100",true,f.clock+100).unwrap();assert_eq!(retry.recorded_ms,f.clock,"retry recovers the original receipt rather than creating another capital history");
 // recorded time must be within the query's knowledge cutoff.
 let a=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();
 assert_eq!(a.allocation.as_ref().unwrap().lookthrough[0].components[0].value.unwrap().to_string(),"60.5");
 assert_eq!(a.allocation.as_ref().and_then(|v|v.net_assets).map(|v|v.to_string()),Some("1121".into()));
 assert_eq!(a.principal_return.principal.map(|v|v.to_string()),Some("1100".into()));assert_eq!(a.principal_return.net_profit.map(|v|v.to_string()),Some("21".into()));
 let b=f.ledger.fund_ledger_account_analysis(&summary,&[account],Some("2026-01-06"),Some("2026-01-06")).unwrap();
 assert_eq!(serde_json::to_value(a.principal_return).unwrap(),serde_json::to_value(b.principal_return).unwrap());
 assert_eq!(b.performance.unwrap().points[0].principal_return.as_ref().unwrap().net_profit.unwrap().to_string(),"21");
 let later=serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-06","opening":"1121","flows":[]})).unwrap();
 f.ledger.record_account_principal(&format!("{:032x}",943),&scope,"CNY",later,"later independent correction",true,f.clock+10).unwrap();
 let old=f.ledger.fund_ledger_account_analysis(&summary,&summary.fund_portfolio.as_ref().unwrap().scope.groups.iter().map(|g|g.account.clone()).collect::<Vec<_>>(),None,None).unwrap();assert_eq!(old.principal_return.principal.unwrap().to_string(),"1100","later confirmation cannot leak into old known cutoff");

}

#[test]
fn twenty_independent_official_nav_intervals_reach_real_account_risk_and_index_beta(){
 let mut f=Fixture::new();f.clock=day("2026-02-01");let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let mut quotes=vec![];
 for i in 0..=20 {let date=chrono::DateTime::from_timestamp_millis(day("2026-01-02")+i*86400000).unwrap().format("%Y-%m-%d").to_string();let price=if i%2==0{"10"}else{"12"};quotes.push(serde_json::json!([date,if i%2==0{"100"}else{"120"},if i%2==0{"100"}else{"120"}]));if i>0{f.nav(&date,price,1000+i as u32);}}
 let (summary,account)=f.summary(false,"2026-01-22");let raw=nanfeng_core::account_analysis::benchmarks::RawHistory{id:"csi300".into(),body:serde_json::json!({"code":0,"data":{"sh000300":{"day":quotes}}}).to_string(),fetched_ms:day("2026-02-01")};
 let report=f.ledger.fund_ledger_account_analysis_with_benchmarks(&summary,&[account],None,None,&[raw]).unwrap();let risk=report.risk.unwrap();assert_eq!(risk.samples,20);assert!(risk.volatility.is_some(),"{:?}",risk.issues);assert!(risk.sharpe.is_none());let beta=risk.beta[0].value.as_ref().unwrap();assert!(beta.lower.to_string().parse::<f64>().unwrap()<=1.0);assert!(beta.upper.to_string().parse::<f64>().unwrap()>=1.0);
 let risk=nanfeng_core::account_analysis::risk::with_reference(risk,nanfeng_core::account_analysis::risk::Reference{sampling:None,interval_ms:Some(86400000),per_interval:"0".parse().unwrap(),source:"explicit same-interval zero reference assumption".into()});assert!(risk.sharpe.is_some(),"{:?}",risk.issues);
}

#[test]
fn formal_calendar_keeps_order_dates_channels_and_no_profit_on_order_only_dates() {
    let mut f=Fixture::new();
    let first=f.statement("2026-01-02","10","10","100");
    let (order,_,_,_)=f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
    f.nav("2026-01-05","10",771);
    let (summary,account)=f.summary(false,"2026-01-06");
    let analysis=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();
    let wire=serde_json::to_value(analysis.calendar.unwrap()).unwrap();
    let events=wire["events"].as_array().expect("formal calendar must expose authenticated order events");
    let event=events.iter().find(|e|e["order_id"]==order&&e["date_role"]=="disclosure").expect("disclosure remains its own calendar date");
    assert_eq!(event["at_ms"],day("2026-01-03"));
    assert_eq!(event["account"],account);
    assert_eq!(event["order_date_ms"],day("2026-01-02"));
    assert_eq!(event["nav_date_ms"],day("2026-01-02"));
    assert_eq!(event["lifecycle"],"confirmed");
    assert!(!event["channel"].as_str().unwrap().is_empty());
    assert!(!event["evidence_fingerprint"].as_str().unwrap().is_empty());
    assert!(wire["days"].as_array().unwrap().iter().all(|c|c["key"]!="2026-01-03"),"disclosure must never create zero profit");
    let filtered=f.ledger.fund_ledger_account_analysis(&summary,&[account],Some("2026-01-03"),Some("2026-01-06")).unwrap();
    let w=serde_json::to_value(filtered.calendar.unwrap()).unwrap();
    assert!(w["events"].as_array().unwrap().iter().any(|e|e["order_id"]==order&&e["date_role"]=="disclosure"),"filter each event date, not only latest NAV date");
}

#[test]
fn explicit_fund_calendar_evidence_is_scoped_known_dated_and_never_creates_zero() {
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");
 f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let (summary,account)=f.summary(false,"2026-01-06");
 let group=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.id.clone();
 let record: nanfeng_storage::account_analysis::fund_calendar::Observation=serde_json::from_value(serde_json::json!({"id":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee","account":account,"group_id":group,"date_ms":day("2026-01-03"),"status":"closed","source":"explicit fund holiday notice, not weekend inference","evidence_fingerprint":"e".repeat(64),"published_ms":day("2026-01-03"),"collected_ms":day("2026-01-04")})).unwrap();
 f.ledger.record_fund_calendar_observation(record.clone(),true,f.clock+10).unwrap();
 f.ledger.record_fund_calendar_observation(record.clone(),true,f.clock+11).unwrap();
 assert_eq!(f.ledger.fund_calendar_observation_receipt(&record.id,&record.account,&record.group_id).unwrap().observation,Some(record.clone()));
 assert!(f.ledger.fund_calendar_observation_receipt(&"1".repeat(32),&record.account,&record.group_id).unwrap().observation.is_none());
 assert!(f.ledger.fund_calendar_observation_receipt(&record.id,&"f".repeat(32),&record.group_id).is_err());
 assert!(f.ledger.fund_calendar_observation_receipt(&record.id,&record.account,&"f".repeat(32)).is_err());
 let mut query=summary.query.clone();query.known_ms=f.clock+12;
 let latest=f.ledger.reporting_summary(&query).unwrap();
 let a=f.ledger.fund_ledger_account_analysis(&latest,&[account.clone()],None,None).unwrap();
 let wire=serde_json::to_value(a.calendar.unwrap()).unwrap();
 assert_eq!(wire["day_evidence"].as_array().unwrap().len(),1);
 assert_eq!(wire["day_evidence"][0]["status"],"closed");
 assert!(wire["days"].as_array().unwrap().is_empty());
 let mut bad=record.clone();bad.account="ffffffffffffffffffffffffffffffff".into();
 assert!(f.ledger.record_fund_calendar_observation(bad,true,f.clock+2).is_err());
 let mut bad=record.clone();bad.status=nanfeng_storage::account_analysis::fund_calendar::Status::NotDisclosed;
 assert!(f.ledger.record_fund_calendar_observation(bad,true,f.clock+2).is_err());
 let mut past=summary.clone();past.query.known_ms=summary.query.known_ms;
 // Obtain a genuine summary for the earlier knowledge cutoff rather than editing a receipt.
 let past=f.ledger.reporting_summary(&past.query).unwrap();
 let a=f.ledger.fund_ledger_account_analysis(&past,&[account],None,None).unwrap();
 assert!(serde_json::to_value(a.calendar.unwrap()).unwrap()["day_evidence"].as_array().unwrap().is_empty());
}
#[test]
fn pending_and_terminated_orders_keep_their_actual_calendar_dates_without_positions() {
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");
 f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let now=f.tick();let p=f.ledger.prepare_fund_order(Draft{statement_id:first,kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("50".parse().unwrap()),shares:None,order_ms:day("2026-01-04"),estimate:None,estimate_ms:None,reason:"unconfirmed request only".into(),distribution_ref:None,corrects:None},now).unwrap();
 let order=match &p{Preview::Candidate(p)=>p.order.id.clone(),_=>panic!()};let now=f.tick();f.ledger.finish_fund_order_preview(&p,true,now).unwrap();
 let (before,account)=f.summary(false,"2026-01-05");
 let a=f.ledger.fund_ledger_account_analysis(&before,&[account.clone()],None,None).unwrap();
 let w=serde_json::to_value(a.calendar.unwrap()).unwrap();assert!(w["events"].as_array().unwrap().iter().any(|e|e["order_id"]==order&&e["lifecycle"]=="pending"));
 let now=f.tick();let p=f.ledger.prepare_fund_termination(nanfeng_storage::identity_fund_orders::TerminationDraft{order_id:order.clone(),kind:nanfeng_core::fund_orders::TerminationKind::LocalWithdrawal,reason:"request withdrawn without execution".into(),effective_ms:day("2026-01-06"),source_file:None},now).unwrap();let now=f.tick();f.ledger.finish_fund_order_preview(&p,true,now).unwrap();
 let (after,account)=f.summary(false,"2026-01-06");let a=f.ledger.fund_ledger_account_analysis(&after,&[account],Some("2026-01-06"),None).unwrap();
 assert_eq!(a.rows[0].quantity.unwrap().to_string(),"10");
 let w=serde_json::to_value(a.calendar.unwrap()).unwrap();
 assert!(w["events"].as_array().unwrap().iter().any(|e|e["order_id"]==order&&e["date_role"]=="termination"&&e["at_ms"]==day("2026-01-06")),"termination is a dated order event even outside the order-date window");
}

#[test]
fn formal_allocation_reaches_recursive_disclosures_without_parent_double_counting() {
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-06","12.1",991);
 let now=f.tick();let a=f.ledger.define_security("LEAF-A","XNAS","USD","底层甲","explicit identity",nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,now).unwrap();
 let now=f.tick();let b=f.ledger.define_security("LEAF-B","XNAS","USD","底层乙","explicit identity",nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,now).unwrap();
 let now=f.tick();let child=f.ledger.define_security("CHILD","XNAS","USD","下层基金","explicit identity",nanfeng_core::securities::InstrumentKind::Etf,"America/New_York",1,now).unwrap();
 let g=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
 let component=|instrument:String,weight:&str,nested_fund|nanfeng_core::fund_overlap::FundComponent{instrument,nav_weight:Some(weight.parse().unwrap()),nested_fund};
 let mut root=vec![component(a.instrument.clone(),"0.6",None),component(child.instrument.clone(),"0.4",Some(nanfeng_core::fund_overlap::NestedFundIdentity{catalog:child.catalog.clone(),fund:child.instrument.clone()}))];root.sort_by(|a,b|a.instrument.cmp(&b.instrument));
 let mut leaves=vec![component(a.instrument.clone(),"0.5",None),component(b.instrument.clone(),"0.5",None)];leaves.sort_by(|a,b|a.instrument.cmp(&b.instrument));
 for (fund_catalog,fund,key,components) in [(Some(g.catalog.clone()),g.fund.clone(),"root",root),(None,child.instrument.clone(),"child",leaves)] {
 let now=f.tick();let p=f.ledger.prepare_fund_overlap_fact(nanfeng_storage::identity_fund_overlap::Draft::Disclosure(nanfeng_storage::identity_fund_overlap::DisclosureDraft{catalog:a.catalog.clone(),fund_catalog,fund,as_of_ms:day("2026-01-02"),published_ms:day("2026-01-03"),source:format!("official isolated {key}"),record_key:key.into(),evidence:"separate source holdings".into(),coverage:nanfeng_core::fund_overlap::Coverage::Complete,quality:nanfeng_core::fund_overlap::DataQuality::Confirmed,components}),now).unwrap();let now=f.tick();f.ledger.finish_fund_overlap(&p.token,true,true,now).unwrap();
 }
 let(summary,account)=f.summary(false,"2026-01-06");let report=f.ledger.fund_ledger_account_analysis(&summary,&[account],None,None).unwrap();let config=serde_json::to_value(report.allocation.unwrap()).unwrap();
 assert_eq!(config["net_assets"],"121");
 let underlying=config["lookthrough"][0]["underlying"].as_array().expect("allocation must connect the recursive owner");assert_eq!(underlying.len(),2);
 assert_eq!(underlying.iter().find(|c|c["instrument"]==a.instrument).unwrap()["value"],"96.8");
 assert_eq!(underlying.iter().find(|c|c["instrument"]==b.instrument).unwrap()["value"],"24.2");
 assert_eq!(config["lookthrough"][0]["sources"].as_array().unwrap().len(),2);
}
#[test]
fn late_disclosure_at_the_same_known_millisecond_cannot_enrich_a_frozen_allocation() {
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-06","12.1",993);
 let now=f.tick();let leaf=f.ledger.define_security("SAME_TIME_LEAF","XNAS","USD","独立底层证券","explicit synthetic identity",nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,now).unwrap();
 let(summary,account)=f.summary(false,"2026-01-06");let group=summary.fund_portfolio.as_ref().unwrap().rows[0].group.clone();let old_bytes=serde_json::to_vec(&summary).unwrap();
 let before=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();let before_bytes=serde_json::to_vec(&before).unwrap();assert!(before.allocation.as_ref().unwrap().lookthrough.is_empty());
 let frozen=f.ledger.freeze_summary(&summary.query,&summary.fingerprint,summary.query.known_ms).unwrap();let frozen_bytes=serde_json::to_vec(&frozen).unwrap();
 let now=summary.query.known_ms;let preview=f.ledger.prepare_fund_overlap_fact(nanfeng_storage::identity_fund_overlap::Draft::Disclosure(nanfeng_storage::identity_fund_overlap::DisclosureDraft{catalog:leaf.catalog.clone(),fund_catalog:Some(group.catalog),fund:group.fund,as_of_ms:day("2026-01-02"),published_ms:day("2026-01-03"),source:"independent late same-time disclosure".into(),record_key:"same-millisecond".into(),evidence:"explicit whole fund holding".into(),coverage:nanfeng_core::fund_overlap::Coverage::Complete,quality:nanfeng_core::fund_overlap::DataQuality::Confirmed,components:vec![nanfeng_core::fund_overlap::FundComponent{instrument:leaf.instrument,nav_weight:Some("1".parse().unwrap()),nested_fund:None}]}),now).unwrap();
 f.ledger.finish_fund_overlap(&preview.token,true,true,now).unwrap();
 let old=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();assert!(old.allocation.as_ref().unwrap().lookthrough.is_empty(),"same known_ms is not the frozen disclosure publication prefix");assert_eq!(serde_json::to_vec(&old).unwrap(),before_bytes);
 let fresh=f.ledger.reporting_summary(&summary.query).unwrap();let current=f.ledger.fund_ledger_account_analysis(&fresh,&[account.clone()],None,None).unwrap();let allocation=current.allocation.unwrap();assert_eq!(allocation.lookthrough.len(),1);assert_eq!(allocation.lookthrough[0].underlying[0].value.unwrap().to_string(),"121");assert_eq!(allocation.net_assets.unwrap().to_string(),"121");assert_eq!(serde_json::to_vec(&summary).unwrap(),old_bytes);
 assert_eq!(serde_json::to_vec(&f.ledger.summary_by_id(&frozen.id).unwrap()).unwrap(),frozen_bytes);
 for boundary in [-1,i64::MAX]{let mut invalid=fresh.clone();invalid.cursor.fund_disclosures=Some(boundary);assert!(f.ledger.fund_ledger_account_analysis(&invalid,&[account.clone()],None,None).is_err());}
}
#[test]
fn formal_classification_uses_only_confirmed_scoped_historical_source_and_keeps_conflicts() {
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-06","12.1",992);
 let(summary,account)=f.summary(false,"2026-01-06");let group=summary.fund_portfolio.as_ref().unwrap().rows[0].group.id.clone();
 let source=nanfeng_storage::account_analysis::classification::Observation{id:"dddddddddddddddddddddddddddddddd".into(),account:account.clone(),target:group,kind:"fund".into(),effective_ms:day("2026-01-02"),market:"全球市场".into(),industry:"信息技术".into(),source:"explicit fund classification statement".into(),evidence_fingerprint:"d".repeat(64),published_ms:day("2026-01-03"),collected_ms:day("2026-01-04")};
 assert!(f.ledger.asset_classification_receipt(&source.id,&source.account,&source.target,&source.kind).unwrap().observation.is_none());
 f.ledger.record_asset_classification(source.clone(),true,f.clock).unwrap();
 assert_eq!(f.ledger.asset_classification_receipt(&source.id,&source.account,&source.target,&source.kind).unwrap().observation.as_ref(),Some(&source));
 assert!(f.ledger.asset_classification_receipt(&source.id,"foreign",&source.target,&source.kind).is_err());
 assert!(f.ledger.asset_classification_receipt(&source.id,&source.account,&source.target,"security").is_err());
 assert!(f.ledger.asset_classification_receipt(&source.id,&source.account,"foreign",&source.kind).is_err());

 f.ledger.record_asset_classification(source.clone(),true,f.clock+1).unwrap();
 let old=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();assert!(old.allocation.unwrap().classifications.is_empty(),"a later classification cannot enrich the old immutable financial prefix");
 let mut query=summary.query.clone();query.known_ms=f.clock+1;let summary=f.ledger.reporting_summary(&query).unwrap();
 let report=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();let allocation=report.allocation.unwrap();
 assert_eq!(allocation.dimensions["industry"][0].name,"信息技术");assert_eq!(allocation.dimensions["industry"][0].value.to_string(),"121");assert_eq!(allocation.dimensions["market"][0].name,"全球市场");
 let mut conflict=source.clone();conflict.id="cccccccccccccccccccccccccccccccc".into();conflict.industry="金融".into();f.ledger.record_asset_classification(conflict,true,f.clock).unwrap();
 let summary=f.ledger.reporting_summary(&query).unwrap();
 let report=f.ledger.fund_ledger_account_analysis(&summary,&[account],None,None).unwrap();let allocation=report.allocation.unwrap();assert_eq!(allocation.net_assets.unwrap().to_string(),"121");assert_eq!(allocation.dimensions["industry"][0].name,"未披露");assert!(allocation.issues.iter().any(|i|i.contains("分类来源冲突")));
 let mut bad=source;bad.account="ffffffffffffffffffffffffffffffff".into();assert!(f.ledger.record_asset_classification(bad,true,f.clock).is_err());
}
#[test]
fn explicit_fund_closed_dates_enable_twenty_verified_trading_intervals_without_fake_weekends(){
 let mut f=Fixture::new();f.clock=day("2026-03-01");let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let g=f.ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();let mut cursor=day("2026-01-02");let mut notices=vec![];
 for i in 0..20 {let length=if i%5==4{3}else{1};for j in 1..length {notices.push(nanfeng_storage::account_analysis::fund_calendar::Observation{id:format!("{:032x}",8000+i*3+j),account:g.account.clone(),group_id:g.id.clone(),date_ms:cursor+j*86400000,status:nanfeng_storage::account_analysis::fund_calendar::Status::Closed,source:format!("explicit isolated fund non-valuation date {i}/{j}"),evidence_fingerprint:"e".repeat(64),published_ms:cursor,collected_ms:cursor+1});}cursor+=length*86400000;let date=chrono::DateTime::from_timestamp_millis(cursor).unwrap().format("%Y-%m-%d").to_string();f.nav(&date,if i%2==0{"12"}else{"10"},6000+i as u32);}
 let end=chrono::DateTime::from_timestamp_millis(cursor).unwrap().format("%Y-%m-%d").to_string();let(summary,account)=f.summary(false,&end);
 let old=f.ledger.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();assert!(old.risk.unwrap().volatility.is_none());
 for n in notices {f.ledger.record_fund_calendar_observation(n,true,f.clock).unwrap();}
 let report=f.ledger.fund_ledger_account_analysis(&summary,&[account],None,None).unwrap();let r=report.risk.unwrap();assert_eq!(r.samples,20);assert!(r.volatility.is_some(),"{:?}",r.issues);assert_eq!(r.sampling.as_deref(),Some("trading_sessions"));assert!(r.interval_ms.is_none());assert!(!r.calendar_sources.is_empty());
}
#[test]
fn formal_securities_keep_actual_dated_values_and_closed_positions_at_the_same_source_prefix(){
 use nanfeng_core::{trade_executions::TradeSide,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval}};
 let mut f=Fixture::new();let now=f.tick();let security=f.ledger.define_security("SEC001","XNAS","CNY","正式证券样例","isolated mapping",nanfeng_core::securities::InstrumentKind::Etf,"Etc/UTC",day("2026-01-01"),now).unwrap();
 for (date,side,quantity,price) in [("2026-01-02",TradeSide::Buy,"2","10"),("2026-01-03",TradeSide::Sell,"1","15"),("2026-01-04",TradeSide::Sell,"1","18")] {
 let now=f.tick();let p=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side,quantity:quantity.parse().unwrap(),price:price.parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:day(date)+3600000,settlement_ms:day(date)+3600000,evidence:format!("isolated official trade {date}")},now,None,Some(security.listing.clone())).unwrap();let now=f.tick();f.ledger.confirm(&p.token,now).unwrap();
 }
 for(date,price)in [("2026-01-02","12"),("2026-01-03","16")] {
 let wire=WireObservation::Quote{effective_ms:day(date)+43200000,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily};let now=f.tick();f.ledger.archive_market_file(&security.listing,0,date.into(),SourceContract{name:"isolated dated quote".into(),version:"v1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:Some(50)},serde_json::to_vec(&wire).unwrap(),now).unwrap();
 let now=f.tick();f.ledger.archive_market_file(&security.listing,0,date.into(),SourceContract{name:"isolated explicit session".into(),version:"v1".into(),kind:DataKind::Session,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:None},serde_json::to_vec(&WireObservation::Session{effective_ms:day(date)+43200000,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading}).unwrap(),now).unwrap();
 }
 let query=Query{currency:"CNY".into(),at_ms:day("2026-01-04")+86399999,known_ms:f.clock+1,market_offset:0,market_max_age:43200000,fx_max_age:43200000,valuation_policy:ValuationPolicy::TradeDateV2,fund_scope:None};let summary=f.ledger.reporting_summary(&query).unwrap();let frozen=serde_json::to_vec(&summary).unwrap();
 let report=f.ledger.ledger_security_account_analysis(&summary,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();
 assert_eq!(report.rows[0].category,"ETF");assert_eq!(report.rows[0].rate.map(|v|v.to_string()),Some("0.5".into()));
 assert_eq!(report.performance.points.len(),3);assert_eq!(report.performance.points[0].profit.map(|v|v.to_string()),Some("3".into()));assert_eq!(report.performance.points[2].profit.map(|v|v.to_string()),Some("10".into()));assert_eq!(report.performance.points[2].net_assets.map(|v|v.to_string()),Some("1010".into()));
 assert_eq!(report.calendar.days.iter().map(|c|c.profit.map(|v|v.to_string())).collect::<Vec<_>>(),vec![Some("3".into()),Some("6".into()),Some("1".into())]);assert_eq!(report.calendar.days[2].contributions[0].profit.map(|v|v.to_string()),Some("1".into()));assert_eq!(report.allocation.net_assets.map(|v|v.to_string()),Some("1010".into()));
 assert_eq!(report.history.len(),3);let jan2=&report.history[0].positions[0];assert_eq!(jan2.quantity.unwrap().to_string(),"2");assert_eq!(jan2.value.expect(&format!("dated value unavailable: {:?}/{:?}/{:?}",jan2.issues,jan2.quote_quality,jan2.quote_issues)).to_string(),"24");assert_eq!(jan2.book_cost.unwrap().to_string(),"21");let jan3=&report.history[1].positions[0];assert_eq!(jan3.quantity.unwrap().to_string(),"1");assert_eq!(jan3.value.unwrap().to_string(),"16");assert_eq!(report.rows[0].realized.unwrap().to_string(),"10");assert_eq!(report.rows[0].profit.map(|v|v.to_string()),Some("10".into()),"complete no-extra-cash security net return");assert_eq!(report.rows[0].dividends.map(|v|v.to_string()),Some("0".into()));assert!(report.rows[0].closed);assert_eq!(report.rows[0].value.unwrap().to_string(),"0");
 let earlier=f.ledger.ledger_security_account_analysis(&summary,&[f.cash.clone()],"2026-01-02","2026-01-02").unwrap();assert_eq!(earlier.rows[0].quantity.unwrap().to_string(),"2");assert_eq!(earlier.rows[0].unrealized_change.unwrap().to_string(),"3");assert_eq!(serde_json::to_vec(&f.ledger.reporting_summary(&query).unwrap()).unwrap(),frozen,"analysis cannot mutate frozen financial source");assert!(f.ledger.ledger_security_account_analysis(&summary,&["foreign".into()],"2026-01-02","2026-01-04").is_err());
 // A later unclassified Journal cash cannot enter an earlier frozen source.
 let at=f.tick();let cash=f.ledger.preview(nanfeng_storage::ledger_workflow::Input::Cash{account:f.cash.clone(),amount:"-2".parse().unwrap(),effective_ms:day("2026-01-03")+7200000,order:1,evidence:"isolated unclassified cash; description is not an allocation".into()},at).unwrap();
 let at=f.tick();let cash=f.ledger.confirm(&cash.token,at).unwrap();
 let old=f.ledger.ledger_security_account_analysis(&summary,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();assert_eq!(old.rows[0].profit.map(|v|v.to_string()),Some("10".into()));assert!(old.cash.is_empty());
 let mut later_query=query.clone();later_query.known_ms=f.clock+1;let later=f.ledger.reporting_summary(&later_query).unwrap();
 let unknown=f.ledger.ledger_security_account_analysis(&later,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();assert!(unknown.rows[0].profit.is_none());assert_eq!(unknown.cash.len(),1);assert!(unknown.rows[0].issues.iter().any(|i|i.contains("尚未解释归属")));
 let at=f.tick();let reversal=f.ledger.preview(nanfeng_storage::ledger_workflow::Input::ReverseCash{account:f.cash.clone(),target:cash.result.cash_events.last().unwrap().event.id.clone(),evidence:"isolated reversal of unclassified cash".into()},at).unwrap();let at=f.tick();f.ledger.confirm(&reversal.token,at).unwrap();
 later_query.known_ms=f.clock+1;let reversed=f.ledger.reporting_summary(&later_query).unwrap();let restored=f.ledger.ledger_security_account_analysis(&reversed,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();assert_eq!(restored.rows[0].profit.map(|v|v.to_string()),Some("10".into()));assert!(restored.cash.is_empty());
 // Exact formal security identity, independently sourced classification and old-known isolation.
 let target=restored.rows[0].conid.clone();let observation=nanfeng_storage::account_analysis::classification::Observation{id:"b".repeat(32),account:f.cash.clone(),target:target.clone(),kind:"security".into(),effective_ms:day("2026-01-04"),market:"美国市场".into(),industry:"信息技术".into(),source:"ISOLATED independently supplied security factsheet".into(),evidence_fingerprint:"b".repeat(64),published_ms:day("2026-01-05"),collected_ms:day("2026-01-06")};
 let at=f.tick();f.ledger.record_asset_classification(observation.clone(),true,at).unwrap();
 let old=f.ledger.ledger_security_account_analysis(&reversed,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();assert!(old.allocation.classifications.is_empty());assert_eq!(serde_json::to_value(f.ledger.reporting_summary(&query).unwrap()).unwrap()["total"],serde_json::to_value(&summary).unwrap()["total"]);
 later_query.known_ms=f.clock+1;let classified=f.ledger.reporting_summary(&later_query).unwrap();let classified=f.ledger.ledger_security_account_analysis(&classified,&[f.cash.clone()],"2026-01-02","2026-01-04").unwrap();assert_eq!(classified.allocation.classifications.len(),1);assert_eq!(classified.allocation.entries.iter().find(|e|e.id==target).unwrap().industry.as_deref(),Some("信息技术"));assert_eq!(classified.allocation.net_assets.map(|v|v.to_string()),Some("1010".into()));
 let mut foreign=observation;foreign.id="c".repeat(32);foreign.account="foreign".into();let at=f.tick();assert!(f.ledger.record_asset_classification(foreign,true,at).is_err());


}

#[test]
fn formal_full_allocation_keeps_fund_security_and_actual_cash_without_double_counting(){
 use nanfeng_core::{trade_executions::TradeSide,market_intake::{SourceContract,DataKind,Permission,Coverage,WireObservation},market_prices::{PriceStatus,Interval}};
 let mut f=Fixture::new();let file=f.statement("2026-01-02","10","10","100");f.order(&file,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");f.nav("2026-01-05","11",992);f.nav("2026-01-06","12.1",993);
 let at=f.tick();let security=f.ledger.define_security("MIXED_SEC","XNAS","CNY","混合配置证券","isolated exact security",nanfeng_core::securities::InstrumentKind::Stock,"UTC",day("2026-01-01"),at).unwrap();
 let at=f.tick();let trade=f.ledger.preview_mapped(nanfeng_storage::ledger_workflow::Input::Trade{account:f.cash.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:day("2026-01-05")+3600000,settlement_ms:day("2026-01-05")+3600000,evidence:"isolated security purchase from actual cash".into()},at,None,Some(security.listing.clone())).unwrap();let at=f.tick();f.ledger.confirm(&trade.token,at).unwrap();
 for (date,price) in [("2026-01-05","10"),("2026-01-06","12")] {
 let effective=day(date)+43200000;
 for (kind,observation) in [(DataKind::Quote,WireObservation::Quote{effective_ms:effective,price:Some(price.parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Daily}),(DataKind::Session,WireObservation::Session{effective_ms:effective,status:nanfeng_core::market_sessions::MarketSessionStatus::Trading})]{let at=f.tick();f.ledger.archive_market_file(&security.listing,0,date.into(),SourceContract{name:"isolated same-date mixed allocation".into(),version:"1".into(),kind,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Complete,from_ms:day("2026-01-01"),to_ms:day("2026-01-31"),delay_ms:if kind==DataKind::Quote{Some(50)}else{None}},serde_json::to_vec(&observation).unwrap(),at).unwrap();}}
 let (summary,account)=f.summary(true,"2026-01-06");let mut query=summary.query.clone();query.market_offset=0;query.market_max_age=43200000;let summary=f.ledger.reporting_summary(&query).unwrap();
 let report=f.ledger.fund_ledger_account_analysis(&summary,&[account],None,None).unwrap();assert_eq!(report.performance.as_ref().unwrap().points.last().and_then(|p|p.net_assets).map(|v|v.to_string()),Some("1124".into()),"mixed history must include the same exact full-scope valuation as allocation: {:?}",report.issues);
 assert_eq!(report.performance.as_ref().unwrap().points.last().and_then(|p|p.profit).map(|v|v.to_string()),Some("24".into()));
 assert_eq!(report.calendar.as_ref().unwrap().days.iter().find(|c|c.to_ms==day("2026-01-06")).unwrap().profit.map(|v|v.to_string()),Some("15".into()));
 assert_eq!(report.rows.iter().find(|r|r.name=="混合配置证券").and_then(|r|r.profit).map(|v|v.to_string()),Some("3".into()),"mixed detail must include securities as well as funds");
 let jan6=report.calendar.as_ref().unwrap().days.iter().find(|c|c.to_ms==day("2026-01-06")).unwrap();
 assert_eq!(jan6.contributions.iter().find(|c|c.name=="混合配置证券").and_then(|c|c.profit).map(|v|v.to_string()),Some("4".into()));
 let allocation=report.allocation.as_ref().unwrap();assert_eq!(allocation.net_assets.map(|v|v.to_string()),Some("1124".into()),"{:?}",allocation.issues);assert_eq!(allocation.holdings.map(|v|v.to_string()),Some("145".into()));assert_eq!(allocation.cash.map(|v|v.to_string()),Some("979".into()));assert_eq!(allocation.entries.len(),3);assert_eq!(allocation.entries.iter().find(|e|e.name=="混合配置证券").unwrap().value.map(|v|v.to_string()),Some("24".into()));
 // A second explicitly selected channel owns another five units of the same
 // fund. Full scope includes shared cash once; a subset cannot inherit it.
 let now=f.tick();f.platform=f.ledger.configure_fund_account(FundPlatform::Ccb,None,"second isolated channel".into(),true,"human reviewed independent channel".into(),true,now).unwrap().id;
 let second=f.statement("2026-01-02","10","5","50");f.order(&second,FundOrderKind::OpeningPosition,"2026-01-02","5","50","10");
 f.statement("2026-01-05","11","5","50");f.statement("2026-01-06","12.1","5","50");
 let groups=f.ledger.fund_portfolio_inventory().unwrap().groups;assert_eq!(groups.len(),2);
 let accounts=groups.iter().map(|g|g.group.account.clone()).collect::<Vec<_>>();
 let now=f.tick();let draft=f.ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"two declared channels and shared cash".into(),cash_accounts:vec![f.cash.clone()],groups:groups.iter().map(|g|g.group.id.clone()).collect(),reason:"explicit combined channel boundary".into()},now).unwrap();let now=f.tick();let scope=f.ledger.finish_fund_portfolio_scope(&draft,true,now).unwrap().unwrap();
 let now=f.tick();f.ledger.record_account_principal(&"e".repeat(32),&scope.id,"CNY",serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-06","opening":"1150","flows":[]})).unwrap(),"independent opening cash1000 plus two fund positions100/50",true,now).unwrap();
 query.fund_scope.as_mut().unwrap().id=scope.id;query.known_ms=f.clock+1;
 let combined_source=f.ledger.reporting_summary(&query).unwrap();
 let combined=f.ledger.fund_ledger_account_analysis(&combined_source,&accounts,None,None).unwrap();
 assert_eq!(combined.allocation.as_ref().unwrap().net_assets.map(|v|v.to_string()),Some("1184.5".into()));
 assert_eq!(combined.performance.as_ref().unwrap().points.last().and_then(|p|p.profit).map(|v|v.to_string()),Some("34.5".into()));
 assert_eq!(combined.principal_return.net_profit.map(|v|v.to_string()),Some("34.5".into()));
 let subset=f.ledger.fund_ledger_account_analysis(&combined_source,&accounts[..1],None,None).unwrap();
 assert!(subset.performance.as_ref().unwrap().points.is_empty());
 assert!(subset.principal_return.net_profit.is_none());
 assert!(subset.issues.iter().any(|i|i.contains("所选渠道与已确认现金范围不一致")));
 assert_eq!(serde_json::to_vec(&f.ledger.fund_ledger_account_analysis(&summary,&[report.accounts[0].clone()],None,None).unwrap()).unwrap(),serde_json::to_vec(&report).unwrap(),"new channel and principal must not change the old source");

}

#[path="modules/mixed_cash_lifecycle_contract.rs"] mod mixed_cash_lifecycle;

#[test]
fn calendar_date_filter_does_not_shift_source_dates_with_valuation_offset() {
    let mut f=Fixture::new();
    let first=f.statement("2026-01-02","10","10","100");
    let (order,_,_,_)=f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
    f.nav("2026-01-05","11",9871);
    let (legacy,account)=f.summary(true,"2026-01-05");
    let legacy_before=serde_json::to_value(f.ledger.fund_ledger_account_analysis(&legacy,&[account.clone()],Some("2026-01-02"),Some("2026-01-03")).unwrap()).unwrap();
    for offset in [-480,-300,0,480] {
        let mut query=legacy.query.clone();query.market_offset=offset;
        query.at_ms=day("2026-01-05")+86_399_999-i64::from(offset)*60_000;
        query.valuation_policy=ValuationPolicy::FundSessionInstantV5;
        let source=f.ledger.reporting_summary(&query).unwrap();
        let full=f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],None,None).unwrap();
        assert_eq!(full.allocation.as_ref().unwrap().net_assets.map(|v|v.to_string()),Some("1110".into()),"offset {offset}: source total {:?}; allocation {:?}",source.total,full.allocation);
        let range=f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],Some("2026-01-02"),Some("2026-01-02")).unwrap();
        let calendar=range.calendar.as_ref().unwrap();
        for role in ["order","confirmation","nav"] {
            assert!(calendar.events.iter().any(|event|event.order_id==order&&event.date_role==role&&event.at_ms==day("2026-01-02")),"offset {offset}: {role} on selected date is missing");
        }
        assert!(calendar.events.iter().all(|event|event.at_ms>=day("2026-01-02")&&event.at_ms<day("2026-01-03")),"selection must use displayed source dates");
        assert!(range.rows.iter().flat_map(|row|&row.records).any(|record|record["source"]["order_id"]==order),"offset {offset}: dated order detail remains reachable");
        let disclosure=f.ledger.fund_ledger_account_analysis(&source,&[account.clone()],Some("2026-01-03"),Some("2026-01-03")).unwrap();
        assert!(disclosure.calendar.as_ref().unwrap().events.iter().any(|event|event.order_id==order&&event.date_role=="disclosure"&&event.at_ms==day("2026-01-03")),"offset {offset}: independently dated disclosure survives filtering");
    }
    assert_eq!(serde_json::to_value(f.ledger.fund_ledger_account_analysis(&legacy,&[account],Some("2026-01-02"),Some("2026-01-03")).unwrap()).unwrap(),legacy_before,"the existing V4 source retains its exact report");
}

#[test]
fn principal_history_preserves_versions_and_isolates_scope_currency_and_missing_scope(){
 let mut f=Fixture::new();let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let(summary,_)=f.summary(true,"2026-01-02");let scope=summary.fund_portfolio.as_ref().unwrap().scope.id.clone();
 assert!(f.ledger.account_principal_history(&scope,"CNY").unwrap().records.is_empty());
 let h=|opening:&str|serde_json::from_value(serde_json::json!({"start_date":"2026-01-02","through_date":"2026-01-02","opening":opening,"flows":[]})).unwrap();
 let a=f.ledger.record_account_principal(&"a".repeat(32),&scope,"CNY",h("1100"),"original complete scope",true,f.clock).unwrap();
 let b=f.ledger.record_account_principal(&"b".repeat(32),&scope,"CNY",h("1200"),"corrected source",true,f.clock+1).unwrap();
 let view=f.ledger.account_principal_history(&scope,"CNY").unwrap();assert_eq!(view.scope_id,scope);assert_eq!(view.currency,"CNY");
 assert_eq!(serde_json::to_value(view.records).unwrap(),serde_json::to_value(vec![b,a]).unwrap());
 assert!(f.ledger.account_principal_history(&scope,"USD").unwrap().records.is_empty());
 assert!(f.ledger.account_principal_history(&"e".repeat(32),"CNY").is_err());
 assert!(f.ledger.account_principal_history(&scope,"NOT_CURRENCY").is_err());
}

#[test]
fn risk_rejects_carried_index_quotes_without_losing_account_volatility(){
 let mut f=Fixture::new();f.clock=day("2026-02-01");let first=f.statement("2026-01-02","10","10","100");f.order(&first,FundOrderKind::OpeningPosition,"2026-01-02","10","100","10");
 let mut quotes=vec![];
 for i in 0..=20 {let date=chrono::DateTime::from_timestamp_millis(day("2026-01-02")+i*86400000).unwrap().format("%Y-%m-%d").to_string();let price=if i%2==0{"10"}else{"12"};quotes.push(serde_json::json!([date,if i%2==0{"100"}else{"120"},if i%2==0{"100"}else{"120"}]));if i>0{f.nav(&date,price,1000+i as u32);}}
 let (summary,account)=f.summary(false,"2026-01-22");let raw=nanfeng_core::account_analysis::benchmarks::RawHistory{id:"csi300".into(),body:serde_json::json!({"code":0,"data":{"sh000300":{"day":quotes}}}).to_string(),fetched_ms:day("2026-02-01")};
 quotes.remove(10);
 let raw=nanfeng_core::account_analysis::benchmarks::RawHistory{body:serde_json::json!({"code":0,"data":{"sh000300":{"day":quotes}}}).to_string(),..raw};
 let report=f.ledger.fund_ledger_account_analysis_with_benchmarks(&summary,&[account],None,None,&[raw]).unwrap();let risk=report.risk.unwrap();assert_eq!(risk.samples,20);assert!(risk.volatility.is_some(),"{:?}",risk.issues);assert!(risk.sharpe.is_none());assert!(risk.beta[0].value.is_none(),"carried Jan 11 close must not certify Jan 12 risk return: {:?}",risk.beta);
}
