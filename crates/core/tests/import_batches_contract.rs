use nanfeng_core::import_batches::*;
#[path = "support/import_batches_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn raw_csv_produces_reviewable_candidates_without_a_financial_commit() {
    let b = batch();
    let p = preview(&b, &context(), &[]).unwrap();
    assert_eq!(b.raw, csv(&[line(12100)]));
    assert_eq!(p.rows[0].status, RowStatus::New);
    assert_eq!(
        p.rows[0].row.value.as_ref().unwrap().quantity.to_string(),
        "2.5"
    );
    assert!(!p.automatic_write_allowed);
    assert_eq!(b.rows[0].line, 2);
    let c = confirm(&b, &context(), &[], &command(&p), &human()).unwrap();
    assert_eq!(c.imported.len(), 1);
    assert_eq!(c.imported[0].fee.to_string(), "0.01");
    validate_commit(&b, &c).unwrap();
}

#[test]
fn invalid_fields_and_precision_remain_visible_without_dropping_good_rows() {
    for bad in [
        line(12101).replace("2.5", "1e3"),
        line(12101).replace("2.5", "0.12345678901234567890123456789"),
        line(12101).replace(",10,11,", ",10,9,"),
        line(12101).replace(",10,11,", ",2026-09-03,11,"),
        line(12101).replace(",12", ",101"),
        line(12101).replace(",0.01,", ",-1,"),
        line(12101).replace(",buy,", ",hold,"),
    ] {
        let b = archive(&request(), &csv(&[line(12100), bad])).unwrap();
        let p = preview(&b, &context(), &[]).unwrap();
        assert_eq!(p.rows.len(), 2);
        assert_eq!(p.rows[0].status, RowStatus::New);
        assert_eq!(p.rows[1].status, RowStatus::Invalid);
        assert!(!p.rows[1].row.issues.is_empty());
        let mut cmd = command(&p);
        cmd.decisions[1].choice = RowChoice::Import;
        assert!(confirm(&b, &context(), &[], &cmd, &human()).is_err());
        cmd.decisions[1].choice = RowChoice::Skip;
        assert_eq!(
            confirm(&b, &context(), &[], &cmd, &human())
                .unwrap()
                .imported
                .len(),
            1
        );
    }
    for raw in [b"wrong,header\n1,2".to_vec(), vec![0xff, 0x00]] {
        let b = archive(&request(), &raw).unwrap();
        assert_eq!(b.raw, raw);
        assert!(!b.issues.is_empty());
    }
}

#[test]
fn utf8_bom_and_newline_forms_preserve_rows_while_header_and_encoding_are_exact() {
    let lf = csv(&[line(12100)]);
    let mut bom_crlf = b"\xEF\xBB\xBF".to_vec();
    bom_crlf.extend_from_slice(&String::from_utf8(lf.clone()).unwrap().replace('\n', "\r\n").into_bytes());
    for raw in [lf, bom_crlf] {
        let b = archive(&request(), &raw).unwrap();
        assert_eq!(b.raw, raw);
        assert!(b.issues.is_empty());
        assert_eq!(b.rows.len(), 1);
        assert_eq!(b.rows[0].line, 2);
        let p = preview(&b, &context(), &[]).unwrap();
        assert_eq!(p.rows[0].status, RowStatus::New);
        assert_eq!(confirm(&b, &context(), &[], &command(&p), &human()).unwrap().imported.len(), 1);
    }

    let wrong_header = String::from_utf8(csv(&[line(12100)]))
        .unwrap()
        .replacen("id,side", "id,side ", 1)
        .into_bytes();
    let b = archive(&request(), &wrong_header).unwrap();
    assert!(b.rows.is_empty());
    assert_eq!(b.issues[0].line, 1);
    assert_eq!(b.issues[0].field, "header");
    assert_eq!(b.issues[0].code, "unsupported_template");

    let b = archive(&request(), &[0xff, 0x00]).unwrap();
    assert!(b.rows.is_empty());
    assert_eq!(b.issues[0].line, 0);
    assert_eq!(b.issues[0].field, "file");
    assert!(b.issues[0].code.contains("UTF-8"));
}
#[test]
fn file_duplicates_conflicts_and_near_matches_have_distinct_review_states() {
    let exact = archive(&request(), &csv(&[line(12100), line(12100)])).unwrap();
    let p = preview(&exact, &context(), &[]).unwrap();
    assert_eq!(p.rows[0].status, RowStatus::New);
    assert_eq!(p.rows[1].status, RowStatus::Duplicate);
    assert_eq!(
        confirm(&exact, &context(), &[], &command(&p), &human())
            .unwrap()
            .imported
            .len(),
        1
    );
    let changed = line(12100).replace("10.25", "12.25");
    let b = archive(&request(), &csv(&[line(12100), changed])).unwrap();
    let p = preview(&b, &context(), &[]).unwrap();
    assert!(p.rows.iter().all(|r| r.status == RowStatus::Conflict));
    let mut cmd = command(&p);
    cmd.decisions[0].choice = RowChoice::Import;
    assert!(confirm(&b, &context(), &[], &cmd, &human()).is_err());
    let b = archive(&request(), &csv(&[line(12100), line(12101)])).unwrap();
    let p = preview(&b, &context(), &[]).unwrap();
    assert!(p.rows.iter().all(|r| r.status == RowStatus::NearDuplicate));
    let mut cmd = command(&p);
    cmd.decisions[0].choice = RowChoice::Import;
    assert!(confirm(&b, &context(), &[], &cmd, &human()).is_err());
    assert_eq!(
        confirm(&b, &context(), &[], &command(&p), &human())
            .unwrap()
            .imported
            .len(),
        2
    );
}
#[test]
fn cross_batch_external_keys_distinguish_exact_changed_and_different_sources() {
    let b = batch();
    let old = b.rows[0].value.clone().unwrap();
    let mut req = request();
    req.id = id(12001);
    req.acquired_ms = 120;
    req.template.source_version = "v2".into();
    let raw = csv(&[line(12100)
        .replace(&id(12100), &id(12109))
        .replace(",12", ",115")]);
    let b = archive(&req, &raw).unwrap();
    let p = preview(&b, &context(), std::slice::from_ref(&old)).unwrap();
    assert_eq!(p.rows[0].status, RowStatus::Duplicate);
    let changed = archive(&req, &csv(&[line(12100).replace("10.25", "99.25")])).unwrap();
    assert_eq!(
        preview(&changed, &context(), std::slice::from_ref(&old))
            .unwrap()
            .rows[0]
            .status,
        RowStatus::Conflict
    );
    req.template.source = "other-synthetic-source".into();
    let b = archive(&req, &raw).unwrap();
    assert_eq!(
        preview(&b, &context(), &[old]).unwrap().rows[0].status,
        RowStatus::NearDuplicate
    );
}
#[test]
fn currency_account_and_review_revision_are_checked_at_confirmation() {
    let b = batch();
    let p = preview(&b, &context(), &[]).unwrap();
    let cmd = command(&p);
    for changed in 0..3 {
        let mut c = context();
        match changed {
            0 => c.currency.enabled = false,
            1 => c.listing.currency = "EUR".into(),
            _ => c.account.state = nanfeng_core::accounts::AccountState::Closed,
        };
        let p2 = preview(&b, &c, &[]).unwrap();
        assert!(!p2.issues.is_empty());
        assert!(confirm(&b, &c, &[], &command(&p2), &human()).is_err());
    }
    let mut newer = context();
    newer.account.revision += 1;
    newer.account.changed_ms = 105;
    assert!(matches!(
        confirm(&b, &newer, &[], &cmd, &human()),
        Err(ImportBatchError::Stale)
    ));
}
#[test]
fn only_owner_human_can_confirm_every_selected_or_skipped_row() {
    let b = batch();
    let p = preview(&b, &context(), &[]).unwrap();
    let cmd = command(&p);
    for actor in [
        ImportActor::Automated,
        ImportActor::Human { user_id: id(999) },
    ] {
        assert!(matches!(
            confirm(&b, &context(), &[], &cmd, &actor),
            Err(ImportBatchError::HumanRequired)
        ));
    }
    let mut missing = cmd.clone();
    missing.decisions.clear();
    assert!(confirm(&b, &context(), &[], &missing, &human()).is_err());
    let mut early = cmd;
    early.confirmed_ms = 90;
    assert!(confirm(&b, &context(), &[], &early, &human()).is_err());
}
#[test]
fn new_financial_fact_makes_old_preview_stale_instead_of_replaying_a_write() {
    let b = batch();
    let p = preview(&b, &context(), &[]).unwrap();
    let cmd = command(&p);
    let old = b.rows[0].value.clone().unwrap();
    assert!(matches!(
        confirm(&b, &context(), std::slice::from_ref(&old), &cmd, &human()),
        Err(ImportBatchError::Stale)
    ));
    let now = preview(&b, &context(), std::slice::from_ref(&old)).unwrap();
    let c = confirm(&b, &context(), &[old], &command(&now), &human()).unwrap();
    assert!(c.imported.is_empty());
    assert_eq!(c.skipped.len(), 1);
}
#[test]
fn tampered_raw_candidate_and_receipt_cannot_pass_deterministic_replay() {
    let b = batch();
    let p = preview(&b, &context(), &[]).unwrap();
    let c = confirm(&b, &context(), &[], &command(&p), &human()).unwrap();
    let saved: ImportCommit = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    validate_commit(&b, &saved).unwrap();
    let mut raw = b.clone();
    raw.raw.push(b' ');
    raw.raw_sha256 = nanfeng_core::research::bytes_hash(&raw.raw);
    assert!(validate_batch(&raw).is_err());
    let mut candidate = b.clone();
    candidate.rows[0].value.as_mut().unwrap().quantity = "9".parse().unwrap();
    assert!(validate_batch(&candidate).is_err());
    let mut forged = c;
    forged.imported[0].fee = "0".parse().unwrap();
    assert!(validate_commit(&b, &forged).is_err());
}
