use serde_json::{Value, json};

use super::{parse_documents, parse_first};

/// Expected JSON for inputs recorded from `helm template -f` (Helm 4.3.0, `{{ .Values | toJson }}`).
#[test]
fn scalars_follow_helm_yaml_semantics() {
    let cases: &[(&str, Value)] = &[
        (
            "a: yes\nb: No\nc: on\nd: y\ne: n\nf: OFF",
            json!({"a": true, "b": false, "c": true, "d": true, "e": false, "f": false}),
        ),
        (
            "f: 0777\ng: 0o17\nh: 1_000\nk: 0x1F\ns: 0b11\nu: +12",
            json!({"f": 511, "g": 15, "h": 1000, "k": 31, "s": 3, "u": 12}),
        ),
        (
            "i: 1e3\nj: 1.\nk: .5\nm: 0.0\nr: 1.0\nt: 1.5e+3\nx: 3.0e0\nw: -0",
            json!({"i": 1000, "j": 1, "k": 0.5, "m": 0, "r": 1, "t": 1500, "x": 3, "w": 0}),
        ),
        (
            "l: 1:30\no: 2001-12-14\nv: 1,000\nz: 0xG\nbig: 1e400",
            json!({"l": "1:30", "o": "2001-12-14", "v": "1,000", "z": "0xG", "big": "1e400"}),
        ),
        (
            "q: \"yes\"\nr: 'on'\ns: \"12\"\nt: |\n  y\n",
            json!({"q": "yes", "r": "on", "s": "12", "t": "y\n"}),
        ),
        (
            "p: !!str 12\nq: !!int \"12\"\nr: ! 7",
            json!({"p": "12", "q": 12, "r": "7"}),
        ),
        (
            "a: ~\nb: null\nc:\nd: Null",
            json!({"a": null, "b": null, "c": null, "d": null}),
        ),
        (
            "j: 12345678901234567890\nk: 9007199254740993\nl: 123456789012345678901234567890",
            json!({"j": 12_345_678_901_234_567_000_f64, "k": 9_007_199_254_740_992_i64, "l": 1.234_567_890_123_456_8e29}),
        ),
        (
            "g: [1, \"2\", 3.50]\nh: 0.1",
            json!({"g": [1, "2", 3.5], "h": 0.1}),
        ),
    ];

    for (input, expected) in cases {
        let parsed = parse_first(input.as_bytes()).expect("parses");

        assert_eq!(&parsed, expected, "input: {input}");
    }
}

#[test]
fn keys_are_stringified_and_merge_keys_apply_in_order() {
    let input = "base: &b {x: 1, y: 2}\na: {x: 9, <<: *b}\nc: {<<: *b, x: 9}\nd: {<<: [*b, {y: 7, z: 8}]}\n1: one\n2.5: two\ntrue: three\nn: ~\n";
    let parsed = parse_first(input.as_bytes()).expect("parses");

    assert_eq!(parsed["a"], json!({"x": 1, "true": 2}));
    assert_eq!(parsed["c"], json!({"x": 9, "true": 2}));
    assert_eq!(parsed["d"], json!({"x": 1, "true": 2, "z": 8}));
    assert_eq!(parsed["1"], "one");
    assert_eq!(parsed["2.5"], "two");
    assert_eq!(parsed["true"], "three");
    assert_eq!(parsed["false"], Value::Null);
}

#[test]
fn documents_duplicates_and_errors() {
    assert_eq!(
        parse_documents(b"a: 1\n---\nb: 2\n").expect("parses").len(),
        2
    );
    assert_eq!(
        parse_first(b"a: 1\na: 2\n").expect("parses"),
        json!({"a": 2})
    );
    assert_eq!(parse_first(b"").expect("parses"), Value::Null);

    for bad in ["a: .inf", "a: .NaN", "a: -.inf", "a: [1, 2", "? [a]: b"] {
        assert!(parse_first(bad.as_bytes()).is_err(), "input: {bad}");
    }
}
