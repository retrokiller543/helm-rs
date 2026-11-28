//! Tests of the inference of array items and of cyclic aliases.

use serde_json::{Value, json};

use super::super::{GenerateOptions, generate};

/// Values with the JSON they stand for: the generated schema must accept its own values.
const OWN_VALUES: [(&str, &str); 5] = [
    (
        "maps:\n  - &m {a: 1}\n  - *m\n",
        r#"{"maps": [{"a": 1}, {"a": 1}]}"#,
    ),
    (
        "matrix:\n  - [1, 2]\n  - [a]\n",
        r#"{"matrix": [[1, 2], ["a"]]}"#,
    ),
    ("deep:\n  - [[1]]\n", r#"{"deep": [[[1]]]}"#),
    (
        "anchors:\n  - &s hello\n  - *s\n",
        r#"{"anchors": ["hello", "hello"]}"#,
    ),
    (
        "seqs:\n  - &l [1, 2]\n  - *l\n",
        r#"{"seqs": [[1, 2], [1, 2]]}"#,
    ),
];

#[test]
fn generated_schemas_accept_nested_arrays_and_aliased_items() {
    for (values, json_values) in OWN_VALUES {
        let schema = generate(values, &GenerateOptions::default()).expect("generates");
        let validator = jsonschema::validator_for(&schema).expect("compiles");
        let instance: Value = serde_json::from_str(json_values).expect("json");

        assert!(validator.is_valid(&instance), "{values}: {schema}");
    }
}

#[test]
fn a_nested_array_item_is_an_array_schema() {
    let schema = generate("matrix:\n  - [1, 2]\n", &GenerateOptions::default()).expect("generates");
    let items = &schema["properties"]["matrix"]["items"]["anyOf"];

    assert_eq!(items[0]["type"], json!("array"));
    assert_eq!(items[0]["items"]["anyOf"][0]["type"], json!("integer"));
}

/// Values whose alias contains itself. helm-schema aborts with a stack overflow on the mappings;
/// here every one is an error in `yaml.v3`'s words.
#[test]
fn an_alias_that_contains_itself_is_an_error() {
    for values in [
        "a: &a\n  b: *a\n",
        "a: &a\n  b:\n    c: *a\n",
        "a: &a\n  - *a\n",
        "a: &a\n  - - *a\n",
        "a: &a\n  l:\n    - *a\n",
    ] {
        let error = generate(values, &GenerateOptions::default()).expect_err("fails");

        assert_eq!(
            error.to_string(),
            "yaml: anchor 'a' value contains itself",
            "{values}"
        );
    }
}
