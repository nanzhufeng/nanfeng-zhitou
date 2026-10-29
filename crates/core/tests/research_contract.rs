use nanfeng_core::research::*;
#[path = "support/research_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn ai_cannot_publish_and_new_evidence_does_not_rewrite_confirmed_thesis() {
    let mut history = facts();
    let command = publish_command(&history);
    assert!(prepare_publication(&history, &command, &ai(), &book()).is_err());
    let published = prepare_publication(&history, &command, &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(published.clone()));
    let mut new = evidence(21);
    new.collected_ms = 60;
    history.push(ResearchFact::Evidence(new));
    let report = report(&history, &book(), &request()).unwrap();
    assert_eq!(report.latest_publication, Some(published));
    assert_eq!(report.pending_evidence_ids, vec![id(21)]);
}

#[test]
fn reprints_are_one_independent_report_and_stances_and_kinds_stay_separate() {
    let a = evidence(20);
    let mut b = evidence(21);
    b.kind = EvidenceKind::AuthorOpinion;
    let mut c = evidence(22);
    c.kind = EvidenceKind::ModelInference;
    c.extraction = ExtractionMethod::ModelExtraction;
    c.model = Some(ModelProvenance {
        model: "synthetic".into(),
        prompt_version: "v1".into(),
    });
    let mut draft = candidate(&a);
    draft.author = ai();
    draft.evidence = vec![
        ThesisEvidence {
            anchor: anchor(&a),
            stance: EvidenceStance::Support,
        },
        ThesisEvidence {
            anchor: anchor(&b),
            stance: EvidenceStance::Counter,
        },
        ThesisEvidence {
            anchor: anchor(&c),
            stance: EvidenceStance::Neutral,
        },
    ];
    let mut history = vec![
        ResearchFact::Original(original()),
        ResearchFact::Evidence(a),
        ResearchFact::Evidence(b),
        ResearchFact::Evidence(c),
        ResearchFact::Candidate(draft.clone()),
    ];
    let command = PublishThesis {
        id: id(40),
        candidate_id: draft.id.clone(),
        expected_candidate_fingerprint: fingerprint(&draft),
        expected_review_fingerprint: review_fingerprint(&history, &draft.id),
        confirmed_ms: 50,
        reason: "人工审阅 AI 候选".into(),
    };
    let p = prepare_publication(&history, &command, &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(p));
    let r = report(&history, &book(), &request()).unwrap();
    let counts = &r.evidence_sets[0];
    assert_eq!(
        (
            counts.evidence_links,
            counts.independent_reports,
            counts.support_links,
            counts.counter_links,
            counts.neutral_links
        ),
        (3, 1, 1, 1, 1)
    );
    assert_eq!(
        r.evidence.iter().map(|e| e.kind).collect::<Vec<_>>(),
        vec![
            EvidenceKind::PublicFact,
            EvidenceKind::AuthorOpinion,
            EvidenceKind::ModelInference
        ]
    );
}
#[test]
fn stale_review_is_rejected_and_new_version_keeps_old_publication_and_decision() {
    let mut history = facts();
    let command = publish_command(&history);
    let mut news = evidence(21);
    news.collected_ms = 45;
    history.push(ResearchFact::Evidence(news.clone()));
    assert!(prepare_publication(&history, &command, &human(), &book()).is_err());
    let command = PublishThesis {
        expected_review_fingerprint: review_fingerprint(&history, &id(30)),
        ..command
    };
    let first = prepare_publication(&history, &command, &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(first.clone()));
    let plan = decision(&first);
    validate_append(&history, &ResearchFact::Decision(plan.clone()), &book()).unwrap();
    history.push(ResearchFact::Decision(plan.clone()));
    let mut next = candidate(&news);
    next.id = id(32);
    next.created_ms = 70;
    next.base_publication = Some(first.id.clone());
    next.body = "修订后的合成观点".into();
    history.push(ResearchFact::Candidate(next.clone()));
    let cmd = PublishThesis {
        id: id(41),
        candidate_id: next.id.clone(),
        expected_candidate_fingerprint: fingerprint(&next),
        expected_review_fingerprint: review_fingerprint(&history, &next.id),
        confirmed_ms: 80,
        reason: "确认第二版".into(),
    };
    let second = prepare_publication(&history, &cmd, &human(), &book()).unwrap();
    assert_eq!(second.version, 2);
    history.push(ResearchFact::Publication(second.clone()));
    let r = report(&history, &book(), &request()).unwrap();
    assert_eq!(r.publications, vec![first.clone(), second.clone()]);
    assert_eq!(r.latest_publication, Some(second));
    assert_eq!(r.decisions, vec![plan]);
    assert_eq!(r.decisions[0].publication_fingerprint, fingerprint(&first));
    assert!(prepare_publication(&history, &command, &human(), &book()).is_err());
}
#[test]
fn evidence_metadata_raw_hash_locator_and_model_provenance_are_required() {
    for kind in 0..7 {
        let mut e = evidence(20);
        match kind {
            0 => e.source = SourceReference::Url("missing".into()),
            1 => e.document_sha256 = "0".repeat(64),
            2 => e.locator.byte_end = 10000,
            3 => e.applicable_to_ms = Some(9),
            4 => e.published_ms = 31,
            5 => e.kind = EvidenceKind::ModelInference,
            _ => e.original_report_id = id(99),
        }
        assert!(
            validate_append(
                &[ResearchFact::Original(original())],
                &ResearchFact::Evidence(e),
                &book()
            )
            .is_err(),
            "{kind}"
        );
    }
    let mut old = original();
    old.id = id(11); // Different ID or URL cannot turn byte-identical originals into two roots.
    old.canonical_source = SourceReference::Url("https://example.invalid/alias".into());
    assert!(
        validate_append(
            &[ResearchFact::Original(original())],
            &ResearchFact::Original(old),
            &book()
        )
        .is_err()
    );
}
#[test]
fn plans_decisions_and_execution_declarations_remain_distinct_and_bound() {
    let mut history = facts();
    let p = prepare_publication(&history, &publish_command(&history), &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(p.clone()));
    let plan = decision(&p);
    validate_append(&history, &ResearchFact::Decision(plan.clone()), &book()).unwrap();
    history.push(ResearchFact::Decision(plan));
    let mut decided = decision(&p);
    decided.id = id(51);
    decided.stage = DecisionStage::Decision;
    validate_append(&history, &ResearchFact::Decision(decided.clone()), &book()).unwrap();
    history.push(ResearchFact::Decision(decided));
    let mut executed = decision(&p);
    executed.id = id(52);
    executed.stage = DecisionStage::ExecutionFact;
    assert!(validate_append(&history, &ResearchFact::Decision(executed.clone()), &book()).is_err());
    executed.execution_evidence = Some(anchor(&evidence(20)));
    validate_append(&history, &ResearchFact::Decision(executed.clone()), &book()).unwrap();
    history.push(ResearchFact::Decision(executed));
    let r = report(&history, &book(), &request()).unwrap();
    assert_eq!(
        r.decisions.iter().map(|d| d.stage).collect::<Vec<_>>(),
        vec![
            DecisionStage::Plan,
            DecisionStage::Decision,
            DecisionStage::ExecutionFact
        ]
    );
    assert!(require_human(&ai(), &scope()).is_err());
}
#[test]
fn history_rejects_mutation_of_frozen_evidence_and_preserves_historical_cutoff() {
    let mut history = facts();
    let p = prepare_publication(&history, &publish_command(&history), &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(p));
    let mut req = request();
    req.as_of_ms = 40;
    let before = report(&history, &book(), &req).unwrap();
    assert!(before.latest_publication.is_none());
    assert_eq!(before.candidates_pending.len(), 1);
    let ResearchFact::Evidence(e) = &mut history[1] else {
        panic!()
    };
    e.title = "篡改标题，原文哈希仍有效".into();
    assert!(validate_history(&history, &book()).is_err());
}

#[test]
fn metadata_only_evidence_correction_appends_a_version_and_preserves_old_publication() {
    let mut history = facts();
    let published =
        prepare_publication(&history, &publish_command(&history), &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(published.clone()));
    let mut corrected = evidence(20);
    corrected.id = id(23);
    corrected.collected_ms = 60;
    corrected.title = "更正后的标题，原文字节不变".into();
    corrected.supersedes = Some(id(20));
    validate_append(
        &history,
        &ResearchFact::Evidence(corrected.clone()),
        &book(),
    )
    .unwrap();
    history.push(ResearchFact::Evidence(corrected));
    let r = report(&history, &book(), &request()).unwrap();
    assert_eq!(r.latest_publication, Some(published));
    assert_eq!(r.pending_evidence_ids, vec![id(23)]);
}

#[test]
fn frozen_distinct_branches_compare_without_merging_or_rewriting_evidence() {
    let mut history = facts();
    let base = prepare_publication(&history, &publish_command(&history), &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(base));
    let mut bull_candidate = candidate(&evidence(20));
    bull_candidate.id = id(32);
    bull_candidate.branch = "bull".into();
    bull_candidate.title = "合成乐观分支".into();
    bull_candidate.assumptions = vec!["增长兑现".into()];
    bull_candidate.created_ms = 60;
    history.push(ResearchFact::Candidate(bull_candidate.clone()));
    let bull = prepare_publication(
        &history,
        &PublishThesis {
            id: id(41),
            candidate_id: bull_candidate.id.clone(),
            expected_candidate_fingerprint: fingerprint(&bull_candidate),
            expected_review_fingerprint: review_fingerprint(&history, &bull_candidate.id),
            confirmed_ms: 70,
            reason: "人工冻结乐观分支".into(),
        },
        &human(),
        &book(),
    )
    .unwrap();
    history.push(ResearchFact::Publication(bull));
    let mut base_request = request();
    base_request.as_of_ms = 80;
    let mut bull_request = base_request.clone();
    bull_request.branch = "bull".into();
    let comparison = compare_branches(
        &report(&history, &book(), &base_request).unwrap(),
        &report(&history, &book(), &bull_request).unwrap(),
    )
    .unwrap();
    assert_eq!(comparison.left.frozen_candidate.branch, "base");
    assert_eq!(comparison.right.frozen_candidate.branch, "bull");
    assert_eq!(comparison.differences.right_only_assumptions, vec!["增长兑现"]);
    assert_eq!(comparison.differences.left_only_assumptions, vec!["assumption"]);
    assert!(comparison.differences.title_changed);
    assert!(compare_branches(
        &report(&history, &book(), &base_request).unwrap(),
        &report(&history, &book(), &base_request).unwrap(),
    )
    .is_err());
}

#[test]
fn human_reassessment_clears_pending_only_after_a_new_publication_and_keeps_v1() {
    let mut history = facts();
    let v1 = prepare_publication(&history, &publish_command(&history), &human(), &book()).unwrap();
    history.push(ResearchFact::Publication(v1.clone()));
    let frozen_prefix = history.clone();
    let mut corrected = evidence(23);
    corrected.supersedes = Some(id(20));
    corrected.collected_ms = 60;
    corrected.title = "本人纠错后的观点".into();
    history.push(ResearchFact::Evidence(corrected.clone()));
    let mut draft = candidate(&corrected);
    draft.id = id(32);
    draft.created_ms = 70;
    draft.base_publication = Some(v1.id.clone());
    draft.evidence[0].stance = EvidenceStance::Counter;
    history.push(ResearchFact::Candidate(draft.clone()));
    let mut selection = request();
    selection.as_of_ms = 100;
    assert_eq!(report(&history, &book(), &selection).unwrap().pending_evidence_ids, vec![id(23)]);
    let command = PublishThesis {
        id: id(41), candidate_id: draft.id.clone(),
        expected_candidate_fingerprint: fingerprint(&draft),
        expected_review_fingerprint: review_fingerprint(&history, &draft.id),
        confirmed_ms: 80, reason: "本人按反证重新评估".into(),
    };
    assert!(prepare_publication(&history, &command, &ai(), &book()).is_err());
    let v2 = prepare_publication(&history, &command, &human(), &book()).unwrap();
    assert_eq!(report(&history, &book(), &selection).unwrap().pending_evidence_ids, vec![id(23)]);
    assert_eq!(v2.version, 2);
    assert_eq!(v2.frozen_candidate, draft);
    history.push(ResearchFact::Publication(v2.clone()));
    let result = report(&history, &book(), &selection).unwrap();
    assert!(result.pending_evidence_ids.is_empty());
    assert_eq!(result.latest_publication, Some(v2));
    assert_eq!(&history[..frozen_prefix.len()], frozen_prefix.as_slice());
    assert_eq!(result.publications[0], v1);
}
