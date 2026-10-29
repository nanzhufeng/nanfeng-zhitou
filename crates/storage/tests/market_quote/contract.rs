use super::*;
#[test]
fn market_quote_identity_preview_confirmation_sources_and_recovery() {
    use nanfeng_core::{
        market_intake::{Coverage, DataKind, Permission, SourceContract},
        securities::InstrumentKind,
    };
    use nanfeng_storage::{ledger_workflow::Ledger, market_quote::Draft};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = l
        .define_security(
            "QUOTE",
            "XNAS",
            "USD",
            "Synthetic quote",
            "fixture",
            InstrumentKind::Stock,
            "UTC",
            1,
            100,
        )
        .unwrap();
    let source = SourceContract {
        name: "local synthetic quote protocol".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Complete,
        from_ms: 1,
        to_ms: 10000,
        delay_ms: Some(0),
    };
    let input=l.archive_market_file(&security.listing,0,"1970-01-01".into(),source.clone(),br#"{"kind":"quote","effective_ms":150,"price":"120","status":"official_realtime","interval":"tick"}"#.to_vec(),160).unwrap();
    let mut session_source = source.clone();
    session_source.kind = DataKind::Session;
    l.archive_market_file(
        &security.listing,
        0,
        "1970-01-01".into(),
        session_source.clone(),
        br#"{"kind":"session","effective_ms":150,"status":"trading"}"#.to_vec(),
        170,
    )
    .unwrap();
    let draft = Draft {
        input_ids: None,
        listing: security.listing.clone(),
        target_ms: 200,
        known_ms: 200,
        offset: 0,
        max_age_ms: 1000,
        quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis::Unknown,
        reason: "Explicit later knowledge, historical quote".into(),
    };
    for reason in ["合".repeat(43), "a".repeat(129), " leading".into(), "line\nbreak".into()] {
        let mut invalid = draft.clone();
        invalid.reason = reason;
        assert!(l.prepare_market_quote(invalid, 200).is_err(), "invalid confirmation reason must fail before preview");
    }
    let mut boundary = draft.clone();
    boundary.reason = "a".repeat(128);
    let boundary_preview = l.prepare_market_quote(boundary, 200).unwrap();
    assert!(l.finish_market_quote(&boundary_preview, true, 201).unwrap().is_some());
    let preview = l.prepare_market_quote(draft.clone(), 200).unwrap();
    assert_eq!(preview.view.value.unwrap().to_string(), "120");
    assert!(!preview.view.verified_external_source);
    assert!(
        l.finish_market_quote(&preview, false, 201)
            .unwrap()
            .is_none()
    );
    assert!(l.market_quote_snapshot(&preview.token).is_err());
    assert!(l.finish_market_quote(&preview, true, 300201).is_err());
    let mut foreign = preview.clone();
    foreign.command.query.owner = "22222222222222222222222222222222".into();
    assert!(l.finish_market_quote(&foreign, true, 201).is_err());
    let first = l.finish_market_quote(&preview, true, 201).unwrap().unwrap();
    assert_eq!(
        first.command.quote_action_basis,
        nanfeng_core::market_intake::QuoteActionBasis::Unknown
    );
    let mut post_action = draft.clone();
    post_action.quote_action_basis =
        nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions;
    let post_preview = l.prepare_market_quote(post_action, 202).unwrap();
    let post = l
        .finish_market_quote(&post_preview, true, 203)
        .unwrap()
        .unwrap();
    assert_eq!(
        post.command.quote_action_basis,
        nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions
    );
    let original = serde_json::to_vec(&first).unwrap();
    assert_eq!(first.command.confirmed_ms, 201);
    assert_eq!(first.view.effective_ms, Some(150));
    assert_eq!(
        serde_json::to_vec(&l.finish_market_quote(&preview, true, 201).unwrap().unwrap()).unwrap(),
        original
    );
    let mut future = draft.clone();
    future.target_ms = 201;
    assert!(l.prepare_market_quote(future, 200).is_err());
    let mut unknown = draft.clone();
    unknown.known_ms = 159;
    unknown.target_ms = 155;
    let missing = l.prepare_market_quote(unknown, 202).unwrap();
    assert!(missing.view.value.is_none());
    assert!(l.finish_market_quote(&missing, true, 203).is_err());
    let mut old = draft.clone();
    old.max_age_ms = 20;
    let stale = l.prepare_market_quote(old, 202).unwrap();
    assert_eq!(
        stale.view.quality,
        nanfeng_core::market_intake::Quality::Stale
    );
    assert!(l.finish_market_quote(&stale, true, 203).is_err());
    let prepared = l.prepare_market_quote(draft.clone(), 202).unwrap();
    l.archive_market_file(
        &security.listing,
        0,
        "1970-01-01".into(),
        session_source,
        br#"{"kind":"session","effective_ms":180,"status":"trading"}"#.to_vec(),
        210,
    )
    .unwrap();
    assert!(l.finish_market_quote(&prepared, true, 211).is_err());
    let excluded = l
        .review_market_input(
            &input.request.id,
            &input.raw_sha256,
            nanfeng_storage::market_review::Choice::Exclude,
            "Later exclusion".into(),
            230,
        )
        .unwrap();
    l.confirm_market_review_granted(&excluded.decision, &grant)
        .unwrap();
    assert_eq!(
        serde_json::to_vec(&l.market_quote_snapshot(&first.command.id).unwrap()).unwrap(),
        original
    );
    let mut later = draft.clone();
    later.known_ms = 240;
    let blocked = l.prepare_market_quote(later.clone(), 240).unwrap();
    assert!(blocked.view.value.is_none());
    assert!(l.finish_market_quote(&blocked, true, 241).is_err());
    let keep = l
        .review_market_input(
            &input.request.id,
            &input.raw_sha256,
            nanfeng_storage::market_review::Choice::Keep,
            "Later explicit keep".into(),
            242,
        )
        .unwrap();
    l.confirm_market_review_granted(&keep.decision, &grant)
        .unwrap();
    later.known_ms = 245;
    let second = l.prepare_market_quote(later.clone(), 245).unwrap();
    l.finish_market_quote(&second, true, 246).unwrap();
    l.archive_market_file(&security.listing,480,"1970-01-01".into(),source.clone(),br#"{"kind":"quote","effective_ms":150,"price":"99","status":"official_realtime","interval":"tick"}"#.to_vec(),250).unwrap();
    let mut chosen = draft.clone();
    chosen.known_ms = 300;
    assert!(
        l.prepare_market_quote(chosen.clone(), 300)
            .unwrap()
            .view
            .blocked
    );
    let inventory = l.market_quote_inputs(&security.listing, 300, 300).unwrap();
    assert_eq!(inventory.total, 4);
    assert!(!inventory.truncated);
    let page = l
        .market_quote_inputs_page(&security.listing, 300, Some(&inventory.items[1].id), 300)
        .unwrap();
    assert_eq!(page.total, 4);
    assert_eq!(page.items.len(), 2);
    assert!(page.items.iter().all(|r| r.id > inventory.items[1].id));
    assert!(
        l.market_quote_inputs_page(&security.listing, 300, Some("invalid"), 300)
            .is_err()
    );
    chosen.input_ids = Some(
        inventory
            .items
            .iter()
            .filter(|r| r.offset == 0 && !r.excluded)
            .map(|r| r.id.clone())
            .rev()
            .collect(),
    );
    let selected = l.prepare_market_quote(chosen.clone(), 300).unwrap();
    assert_eq!(selected.view.value.unwrap().to_string(), "120");
    assert_eq!(selected.view.unselected_input_ids.len(), 1);
    assert!(
        selected
            .command
            .query
            .input_ids
            .as_ref()
            .unwrap()
            .windows(2)
            .all(|w| w[0] < w[1])
    );
    l.finish_market_quote(&selected, true, 301).unwrap();
    let excluded_selection = l
        .review_market_input(
            &input.request.id,
            &input.raw_sha256,
            nanfeng_storage::market_review::Choice::Exclude,
            "Selected source later excluded".into(),
            302,
        )
        .unwrap();
    l.confirm_market_review_granted(&excluded_selection.decision, &grant)
        .unwrap();
    chosen.known_ms = 303;
    assert!(l.prepare_market_quote(chosen, 303).is_err());
    assert_eq!(
        l.market_quote_snapshot(&selected.token)
            .unwrap()
            .view
            .value
            .unwrap()
            .to_string(),
        "120"
    );
    let other = profile("22222222222222222222222222222222");
    let other_grant = cache
        .save_verified(&other, "fixture", &session(&other))
        .unwrap();
    let mut other_l = Ledger::open_identity(&parent, keys.clone(), &other_grant).unwrap();
    assert!(other_l.market_quote_snapshot(&first.command.id).is_err());
    drop(other_l);
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        330,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 331)
        .unwrap();
    assert_eq!(
        serde_json::to_vec(&copy.market_quote_snapshot(&first.command.id).unwrap()).unwrap(),
        original
    );
    assert!(copy.prepare_market_quote(later, 332).is_err());
    assert!(copy.finish_market_quote(&second, true, 332).is_err());
    drop(copy);
    drop(l);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(
        serde_json::to_vec(&reopened.market_quote_snapshot(&first.command.id).unwrap()).unwrap(),
        original
    );
}
