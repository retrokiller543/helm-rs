//! Tests of the schema decoder: the error messages recorded from the real helm-schema 0.24.0
//! (`yaml.Unmarshal` into its `Schema` type) and the decoded shape.

use super::decode_schema;

/// Block texts that do not decode, with the error helm-schema logs for them (the part after the
/// `error parsing comment of key key: ` prefix).
const FAILURES: [(&str, &str); 6] = [
    (
        "minLength: abc",
        "yaml: unmarshal errors:\n  line 1: cannot unmarshal !!str `abc` into int",
    ),
    (
        "type: string\n\nminLength: x",
        "yaml: unmarshal errors:\n  line 3: cannot unmarshal !!str `x` into int",
    ),
    (
        "type: string\ntype: integer",
        "yaml: unmarshal errors:\n  line 2: mapping key \"type\" already defined at line 1",
    ),
    (
        "just text",
        "yaml: unmarshal errors:\n  line 1: cannot unmarshal !!str `just text` into schema.schemaAlias",
    ),
    (
        "required: yes",
        "could not unmarshal [] to slice of string or bool",
    ),
    (
        "type: [",
        "yaml: line 1: did not find expected node content",
    ),
];

#[test]
fn undecodable_blocks_fail_with_go_messages() {
    for (text, expected) in FAILURES {
        assert_eq!(
            decode_schema(text, false),
            Err(expected.to_owned()),
            "{text}"
        );
    }
}

#[test]
fn every_scalar_keyword_decodes() {
    let text = "type: [string, 'null']\ntitle: T\ndescription: D\nminLength: 1\nmaxLength: 5\nminimum: 1.5\npattern: ^a\nrequired: true\nenum: [a, b]\nx-custom: 1\n";
    let described = decode_schema(text, false).expect("decodes");

    for needle in [
        "\"string\"",
        "\"null\"",
        "\"T\"",
        "\"D\"",
        "\"^a\"",
        "x-custom",
    ] {
        assert!(described.contains(needle), "{needle} in {described}");
    }
}

#[test]
fn json_schemas_rewrite_defs_to_definitions() {
    let text =
        r##"{"$defs": {"id": {"type": "string"}}, "properties": {"a": {"$ref": "#/$defs/id"}}}"##;
    let described = decode_schema(text, true).expect("decodes");

    assert!(described.contains("#/definitions/id"), "{described}");
    assert!(!described.contains("#/$defs/id"), "{described}");
}

#[test]
fn an_empty_block_is_an_empty_schema() {
    assert!(decode_schema("", false).is_ok());
}
