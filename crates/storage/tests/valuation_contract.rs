#[path = "../test-support/valuation_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    research::{ResearchActor, bytes_hash},
    valuation::*,
};
use nanfeng_storage::valuation as store;
#[test]
fn candidate_calculates_publishes_and_replays_without_ledger_writes() {
    let (_dir, mut db) = database();
    let cmd = command(&db);
    let p = store::publish(&mut db, &cmd, &human()).unwrap();
    assert_eq!(store::publish(&mut db, &cmd, &human()).unwrap(), p);
    let o = observation(&db);
    store::save_observation(&mut db, &o, &human()).unwrap();
    store::save_observation(&mut db, &o, &human()).unwrap();
    let changes = db.read(|c| Ok(c.total_changes())).unwrap();
    let report = store::refresh_report(&mut db, &request()).unwrap();
    assert_eq!(db.read(|c| Ok(c.total_changes())).unwrap() - changes, 1);
    assert_eq!(report.status, OpportunityStatus::ReadyForReview);
    assert!(!report.blocks_execution_record);
    assert_eq!(store::load_report(&db, &request()).unwrap(), report);
    assert_eq!(
        db.read(
            |c| c.query_row("SELECT COUNT(*) FROM valuation_facts", [], |r| r
                .get::<_, i64>(0))
        )
        .unwrap(),
        3
    );
}
#[test]
fn dcf_candidate_is_frozen_and_replayed_as_its_own_model() {
    let (_dir, mut db) = database();
    let mut candidate = candidate();
    candidate.id = id(8003);
    candidate.valuation_id = id(8004);
    candidate.model = ValuationModel::FcffDcf;
    candidate.scenarios = std::array::from_fn(|_| Scenario {
        fcff: None,
        multiple: None,
    });
    candidate.dcf = Some(DcfInputs {
        discount_rate: Some(d("0.10")),
        scenarios: [
            DcfScenario {
                annual_fcff: vec![d("80")],
                terminal_growth: Some(d("0.02")),
            },
            DcfScenario {
                annual_fcff: vec![d("100")],
                terminal_growth: Some(d("0.03")),
            },
            DcfScenario {
                annual_fcff: vec![d("120")],
                terminal_growth: Some(d("0.04")),
            },
        ],
    });
    store::save_candidate(&mut db, &candidate).unwrap();
    let calculation = store::calculate_candidate(&db, &candidate.id).unwrap();
    assert_eq!(calculation.formula_version, FCFF_DCF_VERSION);
    assert!(matches!(calculation.status, CalculationStatus::Computed(_)));
    assert_eq!(
        store::load_fact(&db, &candidate.id).unwrap(),
        ValuationFact::Candidate(candidate)
    );
}
#[test]
fn ai_publish_and_observation_rejected_including_historical_retries() {
    let (_dir, mut db) = database();
    let cmd = command(&db);
    let ai = ResearchActor::Ai {
        model: "synthetic".into(),
        prompt_version: "v1".into(),
    };
    assert!(store::publish(&mut db, &cmd, &ai).is_err());
    store::publish(&mut db, &cmd, &human()).unwrap();
    assert!(store::publish(&mut db, &cmd, &ai).is_err());
    let o = observation(&db);
    assert!(store::save_observation(&mut db, &o, &ai).is_err());
}
#[test]
fn late_research_invalidates_cached_observation_without_changing_publication() {
    let (_dir, mut db) = database();
    let cmd = command(&db);
    let p = store::publish(&mut db, &cmd, &human()).unwrap();
    let o = observation(&db);
    store::save_observation(&mut db, &o, &human()).unwrap();
    let initial = store::refresh_report(&mut db, &request()).unwrap();
    late_evidence(&mut db);
    assert!(store::load_report(&db, &request()).is_err());
    let next = store::refresh_report(&mut db, &request()).unwrap();
    assert_ne!(initial.input_fingerprint, next.input_fingerprint);
    assert_eq!(next.status, OpportunityStatus::Review);
    assert_eq!(store::publish(&mut db, &cmd, &human()).unwrap(), p);
}
#[test]
fn immutable_rows_reject_update_delete_replace_and_conflicting_id() {
    let (_dir, mut db) = database();
    let mut changed = candidate();
    changed.reason = "changed".into();
    assert!(store::save_candidate(&mut db, &changed).is_err());
    for sql in [
        "DELETE FROM valuation_facts",
        "UPDATE valuation_facts SET recorded_ms=99",
        "INSERT OR REPLACE INTO valuation_facts SELECT * FROM valuation_facts",
    ] {
        assert!(db.write(|tx| tx.execute_batch(sql)).is_err());
    }
    assert_eq!(
        store::load_fact(&db, &id(8001)).unwrap(),
        ValuationFact::Candidate(candidate())
    );
}
#[test]
fn forged_calculation_or_report_with_recomputed_hash_fails_replay() {
    for kind in 0..3 {
        let (_dir, mut db) = database();
        let cmd = command(&db);
        store::publish(&mut db, &cmd, &human()).unwrap();
        let o = observation(&db);
        store::save_observation(&mut db, &o, &human()).unwrap();
        let mut r = store::refresh_report(&mut db, &request()).unwrap();
        if kind == 0 {
            r.status = OpportunityStatus::Risk;
            let bytes = serde_json::to_vec(&r).unwrap();
            db.write(|tx| {
                tx.execute(
                    "UPDATE valuation_report_cache SET report_json=?1,report_sha256=?2",
                    rusqlite::params![bytes, bytes_hash(&bytes)],
                )
            })
            .unwrap();
            assert!(store::load_report(&db, &request()).is_err());
            assert!(store::refresh_report(&mut db, &request()).is_ok());
        } else {
            let mut f = store::load_fact(&db, &id(8010)).unwrap();
            let ValuationFact::Publication(p) = &mut f else {
                panic!()
            };
            if kind == 1 {
                let CalculationStatus::Computed(v) = &mut p.calculation.status else {
                    panic!()
                };
                v.attractive_price = d("999");
            } else {
                p.confirmed_by = id(9999);
            }
            let bytes = serde_json::to_vec(&f).unwrap();
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER valuation_facts_no_update")?;
                tx.execute(
                    "UPDATE valuation_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                    rusqlite::params![bytes, bytes_hash(&bytes), id(8010)],
                )
            })
            .unwrap();
            assert!(store::load_fact(&db, &id(8010)).is_err());
            assert!(store::refresh_report(&mut db, &request()).is_err());
        }
    }
}
