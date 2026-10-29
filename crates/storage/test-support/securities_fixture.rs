//! Explicit synthetic identity evidence; never a real security or source adapter.
use nanfeng_core::securities::*;
use nanfeng_storage::{events::JournalError, securities::*, vault::EncryptedDatabase};
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn populate(db: &mut EncryptedDatabase) -> Result<(), JournalError> {
    create_catalog(
        db,
        LocalCatalog {
            id: id(900),
            label: "Local synthetic identities".into(),
        },
    )?;
    save_evidence(
        db,
        IdentityEvidence {
            catalog: id(900),
            id: id(901),
            source: "synthetic-only".into(),
            record_key: "ref-1".into(),
            source_version: "1".into(),
            raw: vec![0, 255, 16, 128],
            recorded_ms: 100,
        },
    )?;
    for (n, kind) in [
        (910, InstrumentKind::Stock),
        (911, InstrumentKind::DepositaryReceipt),
    ] {
        save_instrument(
            db,
            Instrument {
                catalog: id(900),
                id: id(n),
                kind,
                name: format!("Synthetic {n}"),
                evidence: id(901),
                recorded_ms: 100,
            },
        )?;
    }
    let mut l = ListingVersion {
        catalog: id(900),
        id: id(920),
        instrument: id(910),
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: "SYN".into(),
            from_ms: 100,
            to_ms: None,
        }],
        evidence: id(901),
        reason: "fixture creation".into(),
        recorded_ms: 200,
    };
    save_listing(db, l.clone())?;
    l.revision = 2;
    l.periods[0].to_ms = Some(200);
    l.periods.push(SymbolPeriod {
        symbol: "NEW".into(),
        from_ms: 200,
        to_ms: None,
    });
    l.reason = "fixture code change".into();
    l.recorded_ms = 300;
    save_listing(db, l)?;
    let p = MappingVersion::propose(MappingProposal {
        catalog: id(900),
        id: id(930),
        left: id(911),
        right: id(910),
        relation: Relation::DepositaryUnderlying,
        evidence: id(901),
        confidence: Confidence::High,
        recorded_ms: 200,
    })?;
    save_mapping(db, p.clone())?;
    save_mapping(
        db,
        p.review(
            1,
            MappingState::Confirmed,
            ManualDecision {
                reviewer: id(940),
                reason: "explicit synthetic review".into(),
                recorded_ms: 300,
            },
        )?,
    )?;
    Ok(())
}
