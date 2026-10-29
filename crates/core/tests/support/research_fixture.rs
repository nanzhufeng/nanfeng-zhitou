#![allow(dead_code)]
use nanfeng_core::{research::*, securities::*};
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn scope() -> ResearchScope {
    ResearchScope {
        owner: id(7001),
        catalog: id(7002),
        entity: id(7003),
    }
}
pub fn book() -> IdentitySnapshot {
    let mut b = IdentityBook::new(LocalCatalog {
        id: id(7002),
        label: "合成研究目录".into(),
    })
    .unwrap();
    b.add_evidence(IdentityEvidence {
        catalog: id(7002),
        id: id(7004),
        source: "synthetic".into(),
        record_key: "identity".into(),
        source_version: "v1".into(),
        raw: b"synthetic identity".to_vec(),
        recorded_ms: 1,
    })
    .unwrap();
    b.add_instrument(Instrument {
        catalog: id(7002),
        id: id(7003),
        kind: InstrumentKind::Stock,
        name: "合成公司".into(),
        evidence: id(7004),
        recorded_ms: 1,
    })
    .unwrap();
    b.snapshot()
}
pub fn original() -> OriginalReport {
    let document = b"synthetic original report".to_vec();
    OriginalReport {
        id: id(10),
        scope: scope(),
        canonical_source: SourceReference::Archive("synthetic/original-v1".into()),
        published_ms: 10,
        collected_ms: 20,
        document_sha256: bytes_hash(&document),
        archive_extraction: None,
        document,
    }
}
pub fn evidence(n: u32) -> ResearchEvidence {
    let document = format!("synthetic article {n}: observation").into_bytes();
    ResearchEvidence {
        id: id(n),
        scope: scope(),
        original_report_id: id(10),
        source: SourceReference::Url(format!("https://example.invalid/reprint-{n}")),
        title: "合成报道".into(),
        author: "synthetic source".into(),
        published_ms: 15,
        collected_ms: 30,
        applicable_from_ms: 10,
        applicable_to_ms: Some(100),
        locator: EvidenceLocator {
            label: "合成段落".into(),
            byte_start: 0,
            byte_end: 9,
        },
        document_sha256: bytes_hash(&document),
        document,
        archive_text_reference: None,
        kind: EvidenceKind::PublicFact,
        extraction: ExtractionMethod::Manual,
        model: None,
        supersedes: None,
    }
}
pub fn candidate(e: &ResearchEvidence) -> ThesisCandidate {
    ThesisCandidate {
        id: id(30),
        scope: scope(),
        thesis_id: id(31),
        branch: "base".into(),
        base_publication: None,
        title: "合成研究候选".into(),
        body: "仅供合同验证的合成观点".into(),
        time_horizon: "合成观察期".into(),
        value_drivers: vec!["driver".into()],
        assumptions: vec!["assumption".into()],
        risks: vec!["risk".into()],
        invalidation_conditions: vec!["failure condition".into()],
        catalysts: vec!["catalyst".into()],
        monitoring_metrics: vec!["metric".into()],
        evidence: vec![ThesisEvidence {
            anchor: anchor(e),
            stance: EvidenceStance::Support,
        }],
        author: ResearchActor::Human { user_id: id(7001) },
        created_ms: 40,
    }
}
pub fn anchor(e: &ResearchEvidence) -> EvidenceAnchor {
    EvidenceAnchor {
        evidence_id: e.id.clone(),
        fingerprint: fingerprint(e),
    }
}
pub fn facts() -> Vec<ResearchFact> {
    let e = evidence(20);
    vec![
        ResearchFact::Original(original()),
        ResearchFact::Evidence(e.clone()),
        ResearchFact::Candidate(candidate(&e)),
    ]
}
pub fn publish_command(facts: &[ResearchFact]) -> PublishThesis {
    let ResearchFact::Candidate(c) = &facts[2] else {
        panic!()
    };
    PublishThesis {
        id: id(40),
        candidate_id: c.id.clone(),
        expected_candidate_fingerprint: fingerprint(c),
        expected_review_fingerprint: review_fingerprint(facts, &c.id),
        confirmed_ms: 50,
        reason: "人工确认合成候选".into(),
    }
}
pub fn human() -> ResearchActor {
    ResearchActor::Human { user_id: id(7001) }
}
pub fn ai() -> ResearchActor {
    ResearchActor::Ai {
        model: "synthetic-model".into(),
        prompt_version: "v1".into(),
    }
}
pub fn request() -> ResearchRequest {
    ResearchRequest {
        scope: scope(),
        thesis_id: id(31),
        branch: "base".into(),
        as_of_ms: 100,
    }
}
pub fn decision(p: &ThesisPublication) -> DecisionSnapshot {
    DecisionSnapshot {
        id: id(50),
        scope: scope(),
        stage: DecisionStage::Plan,
        publication_id: p.id.clone(),
        publication_fingerprint: fingerprint(p),
        recorded_by: id(7001),
        recorded_ms: 60,
        rationale: "合成计划理由".into(),
        declared_context: "合成背景；未绑定真实持仓或估值".into(),
        execution_evidence: None,
    }
}
