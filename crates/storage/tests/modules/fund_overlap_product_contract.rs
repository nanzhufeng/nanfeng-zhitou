//! Identity-bound fund overlap product contract cases shared by the main identity suite.

use super::*;
use nanfeng_core::{
    fund_overlap::{
        Coverage, DataQuality, DirectPosition, FundComponent, NestedFundIdentity, OverlapRequest,
        OverlapStatus,
    },
    securities::InstrumentKind,
};
use nanfeng_storage::{
    identity_fund_overlap::{DirectDraft, DisclosureDraft, Draft, Prepared},
    ledger_workflow::{Input, Ledger},
};

#[test]
fn identity_fund_overlap_previews_immutable_facts_and_report_without_financial_writes() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&owner, "overlap-test", &session(&owner))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let account_preview = ledger
        .preview(
            Input::Account {
                label: "基金重叠核对".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 1,
                evidence: "明确零期初，仅用于重叠分析".into(),
            },
            100,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 101)
        .unwrap()
        .result
        .account
        .id;
    let mut define = |symbol: &str, name: &str, kind| {
        ledger
            .define_security(
                symbol,
                "XSYN",
                "USD",
                name,
                &format!("本地合成身份 {symbol}"),
                kind,
                "Asia/Shanghai",
                1,
                200,
            )
            .unwrap()
    };
    let fund = define("FUND", "合成基金", InstrumentKind::Etf);
    let child_fund = define("CHILD", "合成子基金", InstrumentKind::Etf);
    let grandchild_fund = define("GRAND", "合成孙基金", InstrumentKind::Etf);
    let stock_a = define("A", "成分A", InstrumentKind::Stock);
    let stock_b = define("B", "成分B", InstrumentKind::Stock);
    let stock_c = define("C", "直接持仓C", InstrumentKind::Stock);

    let mut components = vec![
        FundComponent {
            instrument: child_fund.instrument.clone(),
            nav_weight: Some("0.4".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: child_fund.catalog.clone(),
                fund: child_fund.instrument.clone(),
            }),
        },
        FundComponent {
            instrument: stock_a.instrument.clone(),
            nav_weight: Some("0.6".parse().unwrap()),
            nested_fund: None,
        },
    ];
    components.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let mut child_components = vec![
        FundComponent {
            instrument: grandchild_fund.instrument.clone(),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: Some(NestedFundIdentity {
                catalog: grandchild_fund.catalog.clone(),
                fund: grandchild_fund.instrument.clone(),
            }),
        },
        FundComponent {
            instrument: stock_b.instrument.clone(),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
    ];
    child_components.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let mut grandchild_components = vec![
        FundComponent {
            instrument: stock_a.instrument.clone(),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: stock_b.instrument.clone(),
            nav_weight: Some("0.5".parse().unwrap()),
            nested_fund: None,
        },
    ];
    grandchild_components.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let grandchild_disclosure = ledger
        .prepare_fund_overlap_fact(
            Draft::Disclosure(DisclosureDraft {
                catalog: grandchild_fund.catalog.clone(),
                fund_catalog: None,
                fund: grandchild_fund.instrument.clone(),
                as_of_ms: 100,
                published_ms: 150,
                source: "合成孙基金报告".into(),
                record_key: "grandchild-2026q2".into(),
                evidence: "孙基金A占50%，B占50%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                components: grandchild_components,
            }),
            298,
        )
        .unwrap();
    let grandchild_disclosure_id = match &grandchild_disclosure.prepared {
        Prepared::Fact(nanfeng_storage::identity_fund_overlap::PreparedFact::Disclosure(value)) => {
            value.id.clone()
        }
        _ => panic!("expected grandchild disclosure preview"),
    };
    ledger
        .finish_fund_overlap(&grandchild_disclosure.token, true, true, 299)
        .unwrap();
    let child_disclosure = ledger
        .prepare_fund_overlap_fact(
            Draft::Disclosure(DisclosureDraft {
                catalog: child_fund.catalog.clone(),
                fund_catalog: None,
                fund: child_fund.instrument.clone(),
                as_of_ms: 100,
                published_ms: 150,
                source: "合成子基金报告".into(),
                record_key: "child-2026q2".into(),
                evidence: "子基金A占50%，B占50%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                components: child_components,
            }),
            300,
        )
        .unwrap();
    let child_disclosure_id = match &child_disclosure.prepared {
        Prepared::Fact(nanfeng_storage::identity_fund_overlap::PreparedFact::Disclosure(value)) => {
            value.id.clone()
        }
        _ => panic!("expected child disclosure preview"),
    };
    ledger
        .finish_fund_overlap(&child_disclosure.token, true, true, 301)
        .unwrap();
    let disclosure = ledger
        .prepare_fund_overlap_fact(
            Draft::Disclosure(DisclosureDraft {
                catalog: fund.catalog.clone(),
                fund_catalog: None,
                fund: fund.instrument.clone(),
                as_of_ms: 100,
                published_ms: 150,
                source: "合成基金报告".into(),
                record_key: "fund-2026q2".into(),
                evidence: "基金A占40%，基金B占60%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                components,
            }),
            302,
        )
        .unwrap();
    let disclosure_id = match &disclosure.prepared {
        Prepared::Fact(nanfeng_storage::identity_fund_overlap::PreparedFact::Disclosure(value)) => {
            value.id.clone()
        }
        _ => panic!("expected disclosure preview"),
    };
    ledger
        .finish_fund_overlap(&disclosure.token, true, true, 303)
        .unwrap();

    let mut positions = vec![
        DirectPosition {
            instrument: stock_a.instrument.clone(),
            shares: Some("10".parse().unwrap()),
            basket_weight: Some("0.5".parse().unwrap()),
        },
        DirectPosition {
            instrument: stock_c.instrument.clone(),
            shares: Some("20".parse().unwrap()),
            basket_weight: Some("0.5".parse().unwrap()),
        },
    ];
    positions.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let direct = ledger
        .prepare_fund_overlap_fact(
            Draft::Direct(DirectDraft {
                account: account.clone(),
                catalog: fund.catalog.clone(),
                as_of_ms: 100,
                source: "本人直接持仓快照".into(),
                record_key: "direct-2026q2".into(),
                evidence: "A十份，C二十份；篮子权重各50%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                positions,
            }),
            304,
        )
        .unwrap();
    let direct_id = match &direct.prepared {
        Prepared::Fact(nanfeng_storage::identity_fund_overlap::PreparedFact::Direct(value)) => {
            value.id.clone()
        }
        _ => panic!("expected direct preview"),
    };
    ledger
        .finish_fund_overlap(&direct.token, true, true, 305)
        .unwrap();

    let request = OverlapRequest {
        direct_snapshot_id: direct_id,
        fund_catalog: None,
        funds: vec![fund.instrument.clone()],
        known_at_ms: 305,
    };
    let report_preview = ledger
        .prepare_fund_overlap_report(request.clone(), 306)
        .unwrap();
    let Prepared::Report(report) = &report_preview.prepared else {
        panic!("expected report preview")
    };
    assert_eq!(report.status, OverlapStatus::Comparable);
    assert_eq!(report.funds[0].matched_known_weight.to_string(), "0.7");
    assert_eq!(report.funds[0].disclosure_ids.len(), 3);
    assert_eq!(
        report.funds[0].matches[0]
            .direct_shares
            .unwrap()
            .to_string(),
        "10"
    );
    let view = ledger
        .finish_fund_overlap(&report_preview.token, true, true, 307)
        .unwrap();
    assert!(view.disclosures.iter().any(|item| item.id == disclosure_id));
    assert!(view.disclosures.iter().any(|item| item.id == child_disclosure_id));
    assert!(view.disclosures.iter().any(|item| item.id == grandchild_disclosure_id));
    assert_eq!(view.directs.len(), 1);
    assert_eq!(view.reports.len(), 1);
    assert_eq!(view.reports[0], *report);
    assert!(view.summaries.is_empty());
    assert!(view.funds.is_empty());
    assert!(ledger
        .fund_overlap_value(&report.input_fingerprint, &"f".repeat(32))
        .is_err());

    let snapshot = ledger.read(&account, 308).unwrap();
    assert!(snapshot.cash_events.is_empty());
    assert!(snapshot.trades.is_empty());

    let frozen = serde_json::to_value(&view).unwrap();
    let backup_root = root.path().join("backups");
    std::fs::create_dir(&backup_root).unwrap();
    let backup = ledger.backup_finance(&backup_root).unwrap();
    let recovery_code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered_root = parent.join("recovered").join(owner.key());
    let (pending, recovery_preview) = nanfeng_storage::financial_recovery::prepare(
        &recovered_root,
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &recovery_code,
        400,
    )
    .unwrap();
    assert_eq!(recovery_preview.fund_holding_disclosures, 3);
    assert_eq!(recovery_preview.direct_holding_snapshots, 1);
    assert_eq!(recovery_preview.fund_overlap_caches, 1);
    let (mut recovered, workspace) = pending
        .confirm(&recovery_preview.token, &grant, keys.clone(), 401)
        .unwrap();
    assert_eq!(
        serde_json::to_value(recovered.fund_overlap_view().unwrap()).unwrap(),
        frozen
    );
    assert!(
        recovered
            .prepare_fund_overlap_report(request.clone(), 402)
            .is_err()
    );
    assert!(
        recovered
            .prepare_fund_overlap_fact(
                Draft::Direct(DirectDraft {
                    account: account.clone(),
                    catalog: stock_a.catalog.clone(),
                    as_of_ms: 100,
                    source: "恢复库禁止写入".into(),
                    record_key: "readonly".into(),
                    evidence: "恢复工作区必须保持只读".into(),
                    coverage: Coverage::Unknown,
                    quality: DataQuality::Unknown,
                    positions: vec![],
                }),
                402,
            )
            .is_err()
    );
    drop(recovered);
    let mut reopened = nanfeng_storage::financial_recovery::open(
        &recovered_root,
        &workspace.id,
        &grant,
        keys.clone(),
        403,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(reopened.fund_overlap_view().unwrap()).unwrap(),
        frozen
    );
    drop(reopened);

    let extra = ledger
        .prepare_fund_overlap_fact(
            Draft::Disclosure(DisclosureDraft {
                catalog: fund.catalog,
                fund_catalog: None,
                fund: fund.instrument,
                as_of_ms: 200,
                published_ms: 250,
                source: "合成基金追加报告".into(),
                record_key: "fund-2026q3".into(),
                evidence: "追加披露用于验证主库指纹会随事实变化".into(),
                coverage: Coverage::Partial,
                quality: DataQuality::Confirmed,
                components: vec![FundComponent {
                    instrument: stock_a.instrument,
                    nav_weight: Some("0.5".parse().unwrap()),
                    nested_fund: None,
                }],
            }),
            450,
        )
        .unwrap();
    ledger
        .finish_fund_overlap(&extra.token, true, true, 451)
        .unwrap();
    drop(ledger);
    let mut control =
        nanfeng_storage::active_finance::ActiveControl::open(&parent, keys, &grant).unwrap();
    let switch = control
        .preview(
            &grant,
            Some(workspace.id),
            None,
            "验证基金重叠事实进入主库切换指纹".into(),
            500,
        )
        .unwrap();
    assert_eq!(switch.before.fund_holding_disclosures, 4);
    assert_eq!(switch.before.direct_holding_snapshots, 1);
    assert_eq!(switch.before.fund_overlap_caches, 1);
    assert_eq!(switch.after.fund_holding_disclosures, 3);
    assert_eq!(switch.after.direct_holding_snapshots, 1);
    assert_eq!(switch.after.fund_overlap_caches, 1);
    assert_ne!(
        switch.before.facts_fingerprint,
        switch.after.facts_fingerprint
    );
}

#[test]
fn personal_overlap_value_binds_real_fund_identity_to_frozen_summary_and_recovery() {
    use nanfeng_core::{
        fund_orders::FundOrderKind,
        fund_platforms::FundPlatform,
        market_intake::{
            Coverage as MarketCoverage, DataKind, Permission, SourceContract,
        },
        trade_executions::TradeSide,
    };
    use nanfeng_storage::{
        fund_settlements::{Choice as SettlementChoice, Draft as SettlementDraft},
        identity_fund_orders::{Draft as FundOrderDraft, Preview as FundOrderPreview},
    };

    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&owner, "overlap-value-test", &session(&owner))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();

    let fund_account = ledger
        .configure_fund_account(
            FundPlatform::Southern,
            None,
            "本人基金账户".into(),
            true,
            "独立合成基金账户".into(),
            true,
            100,
        )
        .unwrap();
    let fund_file = ledger
        .archive_fund(
            &fund_account.id,
            "fund.json".into(),
            br#"{"version":1,"fund_code":"REALFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":350,"nav_date_ms":340,"disclosure_date_ms":355,"status":"confirmed","source":"synthetic fund statement"}"#.to_vec(),
            true,
            356,
        )
        .unwrap();
    let receipt = ledger
        .confirm_fund(&fund_file.id, &fund_file.raw_sha256, true, 357)
        .unwrap();
    let inventory = ledger.fund_portfolio_inventory().unwrap();
    let group = inventory
        .groups
        .iter()
        .find(|candidate| candidate.group.fund == receipt.report.snapshot.fund)
        .unwrap()
        .group
        .clone();
    let account_preview = ledger
        .preview_mapped(
            Input::Account {
                label: "本人直接证券".into(),
                opening: "300".parse().unwrap(),
                opening_ms: 1,
                evidence: "合成期初资金".into(),
            },
            110,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 111)
        .unwrap()
        .result
        .account
        .id;
    let order_preview = ledger
        .prepare_fund_order(
            FundOrderDraft {
                statement_id: fund_file.id.clone(),
                kind: FundOrderKind::Subscribe,
                currency: "CNY".into(),
                amount: Some("20".parse().unwrap()),
                shares: None,
                order_ms: 100,
                estimate: None,
                estimate_ms: None,
                reason: "合成申购用于完整基金估值".into(),
                distribution_ref: None,
                corrects: None,
            },
            130,
        )
        .unwrap();
    let order = match &order_preview {
        FundOrderPreview::Candidate(value) => value.order.clone(),
        _ => panic!("expected fund order candidate"),
    };
    ledger
        .finish_fund_order_preview(&order_preview, true, 131)
        .unwrap();
    let confirmation_file = ledger
        .archive_fund_confirmation(
            &order.id,
            "fund-confirmation.json".into(),
            serde_json::to_vec(&serde_json::json!({
                "order_id": order.id,
                "shares": "10",
                "value": "20",
                "nav": "2",
                "confirmation_ms": 340,
                "nav_ms": 340,
                "disclosure_ms": 355,
                "status": "confirmed"
            }))
            .unwrap(),
            true,
            358,
        )
        .unwrap();
    let confirmation = ledger
        .prepare_fund_confirmation(&confirmation_file.id, 359)
        .unwrap();
    ledger
        .finish_fund_order_preview(&confirmation, true, 360)
        .unwrap();
    let settlement_file = ledger
        .archive_fund_settlement(
            &order.id,
            "fund-settlement.json".into(),
            serde_json::to_vec(&serde_json::json!({
                "order_id": order.id,
                "confirmation_id": confirmation_file.id,
                "order_source_fingerprint": order.source_fingerprint,
                "confirmation_evidence_fingerprint": confirmation_file.raw_sha256,
                "currency": "CNY",
                "source": "synthetic bank settlement",
                "source_ref": "fund-overlap-value",
                "status": "settled",
                "settlement_ms": 200,
                "actual_amount": "20",
                "fee_amount": "0"
            }))
            .unwrap(),
            true,
            361,
        )
        .unwrap();
    let settlement = ledger
        .prepare_fund_settlement(
            SettlementDraft {
                file_id: settlement_file.id,
                cash_account: account.clone(),
                choice: SettlementChoice::Create {
                    business_order: 1,
                    order_domain: "bank".into(),
                },
                reason: "合成申购结算绑定直接账户".into(),
            },
            362,
        )
        .unwrap();
    ledger
        .finish_fund_settlement(&settlement, true, 363)
        .unwrap();
    let scope_preview = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "重叠金额基金范围".into(),
                cash_accounts: vec![account.clone()],
                groups: vec![group.id.clone()],
                reason: "绑定真实基金身份与直接证券账户".into(),
            },
            364,
        )
        .unwrap();
    let scope = ledger
        .finish_fund_portfolio_scope(&scope_preview, true, 365)
        .unwrap()
        .unwrap();
    let stock_a = ledger
        .define_security(
            "OVLA",
            "XSYN",
            "CNY",
            "重叠证券A",
            "本地合成身份A",
            InstrumentKind::Stock,
            "Asia/Shanghai",
            1,
            120,
        )
        .unwrap();
    let stock_c = ledger
        .define_security(
            "OVLC",
            "XSYN",
            "CNY",
            "重叠证券C",
            "本地合成身份C",
            InstrumentKind::Stock,
            "Asia/Shanghai",
            1,
            121,
        )
        .unwrap();
    for (security, now, market_now) in [(&stock_a, 210, 370), (&stock_c, 220, 372)] {
        let trade = ledger
            .preview_mapped(
                Input::Trade {
                    account: account.clone(),
                    side: TradeSide::Buy,
                    quantity: "1".parse().unwrap(),
                    price: "150".parse().unwrap(),
                    fee: "0".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 200,
                    settlement_ms: 200,
                    evidence: format!("合成买入 {}", security.symbol),
                },
                now,
                None,
                Some(security.listing.clone()),
            )
            .unwrap();
        ledger.confirm(&trade.token, now + 1).unwrap();

        let source = SourceContract {
            name: format!("合成行情 {}", security.symbol),
            version: "1".into(),
            kind: DataKind::Quote,
            permission: Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: MarketCoverage::Partial,
            from_ms: 1,
            to_ms: 1000,
            delay_ms: Some(0),
        };
        ledger
            .archive_market_file(
                &security.listing,
                480,
                "1970-01-01".into(),
                source.clone(),
                br#"{"kind":"quote","effective_ms":350,"price":"150","status":"derived_estimate","interval":"tick"}"#.to_vec(),
                market_now,
            )
            .unwrap();
        let mut session = source;
        session.kind = DataKind::Session;
        session.coverage = MarketCoverage::Complete;
        ledger
            .archive_market_file(
                &security.listing,
                480,
                "1970-01-01".into(),
                session,
                br#"{"kind":"session","effective_ms":350,"status":"trading"}"#.to_vec(),
                market_now + 1,
            )
            .unwrap();
    }

    let mut components = vec![
        FundComponent {
            instrument: stock_a.instrument.clone(),
            nav_weight: Some("0.25".parse().unwrap()),
            nested_fund: None,
        },
        FundComponent {
            instrument: stock_c.instrument.clone(),
            nav_weight: Some("0.75".parse().unwrap()),
            nested_fund: None,
        },
    ];
    components.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let disclosure = ledger
        .prepare_fund_overlap_fact(
            Draft::Disclosure(DisclosureDraft {
                catalog: stock_a.catalog.clone(),
                fund_catalog: Some(group.catalog.clone()),
                fund: group.fund.clone(),
                as_of_ms: 350,
                published_ms: 355,
                source: "合成基金披露".into(),
                record_key: "real-fund-350".into(),
                evidence: "证券A占25%，证券C占75%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                components,
            }),
            360,
        )
        .unwrap();
    ledger
        .finish_fund_overlap(&disclosure.token, true, true, 361)
        .unwrap();
    let mut positions = vec![
        DirectPosition {
            instrument: stock_a.instrument.clone(),
            shares: Some("1".parse().unwrap()),
            basket_weight: Some("0.5".parse().unwrap()),
        },
        DirectPosition {
            instrument: stock_c.instrument.clone(),
            shares: Some("1".parse().unwrap()),
            basket_weight: Some("0.5".parse().unwrap()),
        },
    ];
    positions.sort_by(|a, b| a.instrument.cmp(&b.instrument));
    let direct = ledger
        .prepare_fund_overlap_fact(
            Draft::Direct(DirectDraft {
                account: account.clone(),
                catalog: stock_a.catalog.clone(),
                as_of_ms: 350,
                source: "本人直接持仓快照".into(),
                record_key: "direct-350".into(),
                evidence: "证券A与证券C各占直接篮子50%".into(),
                coverage: Coverage::Complete,
                quality: DataQuality::Confirmed,
                positions,
            }),
            362,
        )
        .unwrap();
    let direct_id = match &direct.prepared {
        Prepared::Fact(nanfeng_storage::identity_fund_overlap::PreparedFact::Direct(value)) => {
            value.id.clone()
        }
        _ => panic!("expected direct preview"),
    };
    ledger
        .finish_fund_overlap(&direct.token, true, true, 363)
        .unwrap();
    let request = OverlapRequest {
        direct_snapshot_id: direct_id,
        fund_catalog: Some(group.catalog.clone()),
        funds: vec![group.fund.clone()],
        known_at_ms: 363,
    };
    let overlap_preview = ledger.prepare_fund_overlap_report(request, 364).unwrap();
    let overlap = match &overlap_preview.prepared {
        Prepared::Report(value) => value.clone(),
        _ => panic!("expected overlap report"),
    };
    assert_eq!(overlap.status, OverlapStatus::Comparable);
    ledger
        .finish_fund_overlap(&overlap_preview.token, true, true, 365)
        .unwrap();

    let query = nanfeng_storage::financial_summary::Query {
        currency: "CNY".into(),
        at_ms: 350,
        known_ms: 390,
        market_offset: 480,
        market_max_age: 1000,
        fx_max_age: 1000,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(nanfeng_storage::financial_summary::FundScopeQuery {
            id: scope.id,
            nav_max_age_ms: 1000,
        }),
    };
    let summary = ledger.reporting_summary(&query).unwrap();
    let direct_row = summary
        .rows
        .iter()
        .find(|row| row.account == account)
        .unwrap();
    assert_eq!(
        direct_row.holdings.map(|value| value.to_string()),
        Some("300".into()),
        "{direct_row:#?}"
    );
    let frozen = ledger
        .freeze_summary(&query, &summary.fingerprint, 391)
        .unwrap();
    let value = ledger
        .fund_overlap_value(&overlap.input_fingerprint, &frozen.id)
        .unwrap();
    assert_eq!(value.status, nanfeng_core::fund_overlap::ExposureValueStatus::ComparableEstimate);
    let a = value
        .rows
        .iter()
        .find(|row| row.instrument == stock_a.instrument)
        .unwrap();
    assert_eq!(a.direct_value.unwrap().to_string(), "150");
    assert_eq!(a.funds[0].value.unwrap().to_string(), "5");
    assert_eq!(a.combined_value.unwrap().to_string(), "155");
    let c = value
        .rows
        .iter()
        .find(|row| row.instrument == stock_c.instrument)
        .unwrap();
    assert_eq!(c.funds[0].value.unwrap().to_string(), "15");
    assert_eq!(c.combined_value.unwrap().to_string(), "165");
    let view = ledger.fund_overlap_view().unwrap();
    assert!(view.funds.iter().any(|item| {
        item.catalog == group.catalog && item.fund == group.fund
    }));
    assert!(view.summaries.iter().any(|item| item.id == frozen.id));

    let expected = serde_json::to_value(&value).unwrap();
    let backup_root = root.path().join("backups-value");
    std::fs::create_dir(&backup_root).unwrap();
    let backup = ledger.backup_finance(&backup_root).unwrap();
    let recovery_code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered_root = root.path().join("recovered-value");
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
        &recovered_root,
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &recovery_code,
        400,
    )
    .unwrap();
    let (mut recovered, workspace) = pending
        .confirm(&preview.token, &grant, keys.clone(), 401)
        .unwrap();
    assert_eq!(
        serde_json::to_value(
            recovered
                .fund_overlap_value(&overlap.input_fingerprint, &frozen.id)
                .unwrap()
        )
        .unwrap(),
        expected
    );
    drop(recovered);
    let mut reopened = nanfeng_storage::financial_recovery::open(
        &recovered_root,
        &workspace.id,
        &grant,
        keys,
        402,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(
            reopened
                .fund_overlap_value(&overlap.input_fingerprint, &frozen.id)
                .unwrap()
        )
        .unwrap(),
        expected
    );
}
