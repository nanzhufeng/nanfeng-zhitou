use nanfeng_core::ocr::{OcrEvidence, OcrLine, ReviewDraft, ReviewError};

fn evidence() -> OcrEvidence {
    OcrEvidence {
        source: "image".into(),
        mime_type: "image/png".into(),
        sha256: "ab".repeat(32),
        bytes: 128,
        original_width: 640,
        original_height: 480,
        width: 640,
        height: 480,
        exif_orientation: 1,
        engine: "synthetic-fixture".into(),
        text: "数量 1O0".into(),
        lines: vec![OcrLine {
            text: "数量 1O0".into(),
            bounds: Some([10, 20, 210, 50]),
            confidence: None,
        }],
    }
}

#[test]
fn review_preserves_original_evidence_and_records_human_correction_separately() {
    let draft = ReviewDraft::new("candidate-a".into(), evidence()).unwrap();
    let reviewed = draft.review("candidate-a", "数量 100".into()).unwrap();
    assert_eq!(reviewed.evidence.text, "数量 1O0");
    assert_eq!(reviewed.reviewed_text, "数量 100");
    assert_eq!(reviewed.evidence.lines[0].confidence, None);
    assert_eq!(reviewed.evidence.sha256, "ab".repeat(32));
}

#[test]
fn another_candidate_and_empty_review_cannot_be_confirmed() {
    let draft = ReviewDraft::new("candidate-b".into(), evidence()).unwrap();
    assert!(matches!(
        draft.review("candidate-a", "数量 100".into()),
        Err(ReviewError::StaleCandidate)
    ));
    assert!(matches!(
        draft.review("candidate-b", " \n ".into()),
        Err(ReviewError::InvalidReview)
    ));
}

#[test]
fn invalid_evidence_is_rejected_instead_of_showing_a_successful_candidate() {
    let mut wrong = evidence();
    wrong.lines[0].confidence = Some(1.5);
    assert!(ReviewDraft::new("candidate-a".into(), wrong).is_err());
    let mut empty = evidence();
    empty.text.clear();
    assert!(ReviewDraft::new("candidate-a".into(), empty).is_err());
}
