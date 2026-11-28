//! Differential check against `yaml.v3` dumps captured with the real Go library.

use serde_json::Value;

use super::dump;

#[test]
fn corpus_matches_go() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema-gen/yaml");
    let mut checked = 0;

    for entry in std::fs::read_dir(&dir).expect("corpus dir") {
        let path = entry.expect("entry").path();

        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }

        let input = std::fs::read(&path).expect("input");

        if path.file_name().is_some_and(|name| name == "crlf.yaml") {
            assert!(
                input.windows(2).any(|pair| pair == b"\r\n"),
                "crlf.yaml lost its CRLF"
            );
        }

        let expected =
            std::fs::read_to_string(format!("{}.go.json", path.display())).expect("go dump");
        let expected: Value = serde_json::from_str(&expected).expect("json");
        let actual = dump(&String::from_utf8_lossy(&input));

        assert_eq!(actual, expected, "{}", path.display());
        checked += 1;
    }

    assert!(checked >= 25, "the corpus is missing");
}

/// Scalars with the Go value `yaml.v3` decodes them into (`yaml.Unmarshal` into `interface{}`,
/// printed as `%T` and JSON) and the Rust rendering of the same value.
const RESOLVED: [(&str, &str, &str); 27] = [
    ("", "a", "Str(\"a\")"),
    ("", "~", "Null"),
    ("", "True", "Bool(true)"),
    ("", "yes", "Str(\"yes\")"),
    ("", "0x1F", "Int(31)"),
    ("", "0o17", "Int(15)"),
    ("", "017", "Int(15)"),
    ("", "0b101", "Int(5)"),
    ("", "1_000", "Int(1000)"),
    ("", "-12", "Int(-12)"),
    ("", "1e3", "Float(1000.0)"),
    ("", ".5", "Float(0.5)"),
    ("", ".inf", "Float(inf)"),
    ("", "-.inf", "Float(-inf)"),
    ("", "12345678901234567890", "Uint(12345678901234567890)"),
    ("", "18446744073709551616", "Float(1.8446744073709552e19)"),
    ("", "2001-12-14", "2001-12-14T00:00:00Z"),
    (
        "",
        "2001-12-14t21:59:43.10-05:00",
        "2001-12-14T21:59:43.1-05:00",
    ),
    ("", "2001-12-14 21:59:43", "2001-12-14T21:59:43Z"),
    (
        "",
        "2001-12-14T21:59:43.123456789Z",
        "2001-12-14T21:59:43.123456789Z",
    ),
    (
        "",
        "2001-12-14 21:59:43.10 -5",
        "Str(\"2001-12-14 21:59:43.10 -5\")",
    ),
    ("!!str", "12", "Str(\"12\")"),
    ("!!int", "0x10", "Int(16)"),
    ("!!float", "1", "Float(1.0)"),
    ("!!timestamp", "2001-12-14", "2001-12-14T00:00:00Z"),
    ("!!str", "true", "Str(\"true\")"),
    ("!!seq", "x", "Str(\"x\")"),
];

/// Explicit tags that do not fit their value, with the message `yaml.v3` fails with.
const MISFITS: [(&str, &str, &str); 4] = [
    ("!!int", "abc", "cannot decode !!str `abc` as a !!int"),
    ("!!bool", "yes", "cannot decode !!str `yes` as a !!bool"),
    ("!!null", "x", "cannot decode !!str `x` as a !!null"),
    (
        "!!timestamp",
        "nope",
        "cannot decode !!str `nope` as a !!timestamp",
    ),
];

#[test]
fn scalars_resolve_to_the_values_go_decodes() {
    for (tag, input, expected) in RESOLVED {
        let (_, value) = super::resolve::resolve(tag, input).expect("resolves");
        let shown = match value {
            super::resolve::Resolved::Timestamp(stamp) => stamp.to_string(),
            other => format!("{other:?}"),
        };

        assert_eq!(shown, expected, "{tag} {input}");
    }
}

#[test]
fn explicit_tags_that_do_not_fit_fail_like_go() {
    for (tag, input, expected) in MISFITS {
        assert_eq!(
            super::resolve::resolve(tag, input).expect_err("fails"),
            expected,
            "{tag} {input}"
        );
    }
}
