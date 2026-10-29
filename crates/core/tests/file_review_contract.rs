use nanfeng_core::file_input::{FileDraft, FileInputError, MAX_FILE_BYTES};

#[test]
fn selected_source_is_preserved_separately_from_review() {
    let raw = b"\xef\xbb\xbfSymbol,Note\r\nTEST.US,\"line one\nline two\"\r\n";
    let draft = FileDraft::from_bytes("candidate-1".into(), "sample.csv".into(), raw).unwrap();
    assert_eq!(draft.evidence().encoding, "UTF-8 BOM");
    assert_eq!(draft.evidence().records, 2);
    assert_eq!(draft.evidence().bytes, 45);
    assert_eq!(
        draft.evidence().sha256,
        "ab04f91ea57a1153c118a1c39f702d0347c50ac13f5c5caa7b16538990b1fce8"
    );
    assert_eq!(
        draft.evidence().text,
        "Symbol,Note\r\nTEST.US,\"line one\nline two\"\r\n"
    );
    let reviewed = draft
        .review("candidate-1", "Checked synthetic sample".into())
        .unwrap();
    assert_eq!(reviewed.evidence, *draft.evidence());
    assert_eq!(reviewed.reviewed_text, "Checked synthetic sample");
    assert_eq!(
        draft.review("old-candidate", "Checked".into()).unwrap_err(),
        FileInputError::StaleCandidate
    );
    assert_eq!(
        draft.review("candidate-1", "  ".into()).unwrap_err(),
        FileInputError::Empty
    );
}

#[test]
fn unsafe_or_damaged_text_never_produces_a_candidate() {
    for (name, bytes, error) in [
        ("binary.csv", b"a,\xff".as_slice(), FileInputError::Encoding),
        ("binary.txt", b"a\0b", FileInputError::ControlCharacter),
        ("blank.txt", b" \r\n", FileInputError::Empty),
        ("wrong.pdf", b"a,b", FileInputError::UnsupportedFormat),
        ("unclosed.csv", b"a,\"b", FileInputError::CsvSyntax),
        ("suffix.csv", b"a,\"b\"c", FileInputError::CsvSyntax),
    ] {
        assert_eq!(
            FileDraft::from_bytes("id".into(), name.into(), bytes).unwrap_err(),
            error
        );
    }
    assert_eq!(
        FileDraft::from_bytes(
            "id".into(),
            "huge.txt".into(),
            &vec![b'a'; MAX_FILE_BYTES + 1]
        )
        .unwrap_err(),
        FileInputError::TooLarge
    );
}

#[test]
fn variable_sections_and_formula_text_are_not_interpreted_as_financial_data() {
    let draft = FileDraft::from_bytes(
        "id".into(),
        "section.CSV".into(),
        b"Section,Header\nSection,Data,\"quoted \"\"text\"\"\",=1+1\n",
    )
    .unwrap();
    assert_eq!(draft.evidence().records, 2);
    assert_eq!(draft.evidence().min_columns, 2);
    assert_eq!(draft.evidence().max_columns, 4);
    assert!(draft.evidence().text.contains("=1+1"));
}
