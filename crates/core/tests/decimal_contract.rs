use nanfeng_core::decimal::DecimalValue;

#[test]
fn a_value_larger_than_javascript_integer_precision_survives_json_exactly() {
    let input = r#""9007199254740993.12345678""#;
    let value: DecimalValue = serde_json::from_str(input).expect("valid exact decimal");
    assert_eq!(value.to_string(), "9007199254740993.12345678");
    assert_eq!(serde_json::to_string(&value).unwrap(), input);
}

#[test]
fn input_is_plain_decimal_text_without_silent_rounding_or_coercion() {
    for invalid in [
        "",
        " 1",
        "1 ",
        "+1",
        ".5",
        "1.",
        "1_000",
        "1e3",
        "1,000",
        "NaN",
        "0.00000000000000000000000000001",
        "79228162514264337593543950336",
    ] {
        assert!(
            invalid.parse::<DecimalValue>().is_err(),
            "accepted invalid value {invalid}"
        );
    }
    for json in ["0.1", "9007199254740993", "null", "true"] {
        assert!(serde_json::from_str::<DecimalValue>(json).is_err());
    }
    assert_eq!(
        "-12.3400".parse::<DecimalValue>().unwrap().to_string(),
        "-12.34"
    );
    assert_eq!("-0.00".parse::<DecimalValue>().unwrap().to_string(), "0");
}
