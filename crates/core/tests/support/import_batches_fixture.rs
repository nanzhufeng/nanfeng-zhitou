#![allow(dead_code)]
use nanfeng_core::{
    accounts::{Account, AccountState, Currency},
    import_batches::*,
    import_sessions::SyntheticTradeTemplate,
    securities::ListingVersion,
};
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn request() -> ArchiveRequest {
    ArchiveRequest {
        id: id(12000),
        template: SyntheticTradeTemplate {
            owner: id(13001),
            account: id(13101),
            catalog: id(3),
            instrument: id(4),
            listing: id(5),
            listing_revision: 1,
            currency: "USD".into(),
            source: "synthetic-import-v03".into(),
            source_version: "v1".into(),
        },
        file_name: "synthetic.csv".into(),
        acquired_ms: 100,
        as_of_ms: 90,
        created_by: id(13001),
        sensitive: true,
    }
}
pub fn context() -> ImportContext {
    ImportContext {
        account: Account {
            owner: id(13001),
            id: id(13101),
            currency: "USD".into(),
            state: AccountState::Active,
            revision: 2,
            currency_revision: 2,
            changed_ms: 2,
        },
        currency: Currency {
            owner: id(13001),
            code: "USD".into(),
            minor_unit: 2,
            enabled: true,
            revision: 2,
            changed_ms: 1,
        },
        listing: ListingVersion {
            catalog: id(3),
            id: id(5),
            instrument: id(4),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Etc/UTC".into(),
            revision: 1,
            periods: vec![nanfeng_core::securities::SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(6),
            reason: "synthetic identity".into(),
            recorded_ms: 2,
        },
    }
}
pub fn line(n: u32) -> String {
    format!(
        "{},buy,2.5,10.25,0.01,0,10,11,synthetic-order-{n},12",
        id(n)
    )
}
pub fn csv(lines: &[String]) -> Vec<u8> {
    format!("{HEADER}\n{}\n", lines.join("\n")).into_bytes()
}
pub fn batch() -> ImportBatch {
    archive(&request(), &csv(&[line(12100)])).unwrap()
}
pub fn human() -> ImportActor {
    ImportActor::Human { user_id: id(13001) }
}
pub fn command(p: &ImportPreview) -> ConfirmImport {
    ConfirmImport {
        id: id(12200),
        batch_id: p.batch_id.clone(),
        expected_preview: p.fingerprint.clone(),
        decisions: p
            .rows
            .iter()
            .map(|r| RowDecision {
                candidate_id: r.row.id.clone(),
                choice: match r.status {
                    RowStatus::New => RowChoice::Import,
                    RowStatus::NearDuplicate => RowChoice::ImportDistinct,
                    _ => RowChoice::Skip,
                },
                reason: "explicit synthetic row review".into(),
            })
            .collect(),
        confirmed_by: id(13001),
        confirmed_ms: 110,
        reason: "human reviewed synthetic input".into(),
    }
}
