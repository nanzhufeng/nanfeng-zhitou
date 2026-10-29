#![allow(dead_code)]
use nanfeng_core::{fund_overlap::*, securities::*};
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn identities() -> IdentitySnapshot {
    let mut b = IdentityBook::new(LocalCatalog {
        id: id(1),
        label: "合成身份目录".into(),
    })
    .unwrap();
    b.add_evidence(IdentityEvidence {
        catalog: id(1),
        id: id(2),
        source: "synthetic".into(),
        record_key: "identities".into(),
        source_version: "v1".into(),
        raw: b"synthetic identities".to_vec(),
        recorded_ms: 5,
    })
    .unwrap();
    for (n, kind) in [
        (10, InstrumentKind::FundUnit),
        (11, InstrumentKind::Etf),
        (12, InstrumentKind::FundUnit),
        (13, InstrumentKind::Etf),
        (14, InstrumentKind::FundUnit),
        (30, InstrumentKind::FundUnit),
        (31, InstrumentKind::FundUnit),
        (32, InstrumentKind::FundUnit),
        (33, InstrumentKind::FundUnit),
        (34, InstrumentKind::FundUnit),
        (35, InstrumentKind::FundUnit),
        (36, InstrumentKind::FundUnit),
        (37, InstrumentKind::FundUnit),
        (38, InstrumentKind::FundUnit),
        (20, InstrumentKind::Stock),
        (21, InstrumentKind::Stock),
        (22, InstrumentKind::DepositaryReceipt),
    ] {
        b.add_instrument(Instrument {
            catalog: id(1),
            id: id(n),
            kind,
            name: "同名合成证券".into(),
            evidence: id(2),
            recorded_ms: 5,
        })
        .unwrap();
    }
    b.snapshot()
}
pub fn evidence(key: &str, recorded_ms: i64) -> SourceEvidence {
    SourceEvidence {
        source: "synthetic".into(),
        record_key: key.into(),
        fingerprint: "a".repeat(64),
        recorded_ms,
    }
}
pub fn disclosure(n: u32, fund: u32, date: i64) -> FundHoldingDisclosure {
    FundHoldingDisclosure {
        id: id(n),
        catalog: id(1),
        fund_catalog: None,
        fund: id(fund),
        as_of_ms: date,
        published_ms: 110,
        evidence: evidence(&format!("disclosure-{n}"), 120),
        coverage: Coverage::Complete,
        quality: DataQuality::Confirmed,
        components: vec![
            FundComponent {
                instrument: id(20),
                nav_weight: Some("0.4".parse().unwrap()),
                nested_fund: None,
            },
            FundComponent {
                instrument: id(21),
                nav_weight: Some("0.6".parse().unwrap()),
                nested_fund: None,
            },
        ],
    }
}
pub fn direct() -> DirectHoldingSnapshot {
    DirectHoldingSnapshot {
        id: id(200),
        owner: id(3),
        account: id(4),
        catalog: id(1),
        as_of_ms: 100,
        evidence: evidence("direct-200", 110),
        coverage: Coverage::Complete,
        quality: DataQuality::Confirmed,
        positions: vec![
            DirectPosition {
                instrument: id(20),
                shares: Some("10".parse().unwrap()),
                basket_weight: Some("0.5".parse().unwrap()),
            },
            DirectPosition {
                instrument: id(22),
                shares: Some("5".parse().unwrap()),
                basket_weight: Some("0.5".parse().unwrap()),
            },
        ],
    }
}
pub fn request() -> OverlapRequest {
    OverlapRequest {
        direct_snapshot_id: id(200),
        fund_catalog: None,
        funds: vec![id(10), id(11)],
        known_at_ms: 150,
    }
}
