//! Tests of the token scanner: the tokens of documents with their positions, and the errors of
//! malformed input. The node-level differential check against the Go library comes with the tree
//! builder.

use super::tokens;

/// Inputs with their tokens, as `Type start-end` (1-based `line:column`) plus the text a token
/// carries.
const STREAMS: [(&str, &[&str]); 4] = [
    (
        "a: 1\n",
        &[
            "StreamStart 1:1-1:1",
            "BlockMappingStart 1:1-1:1",
            "Key 1:1-1:1",
            "Scalar 1:1-1:2 value=\"a\"",
            "Value 1:2-1:3",
            "Scalar 1:4-1:5 value=\"1\"",
            "BlockEnd 2:1-2:1",
            "StreamEnd 2:1-2:1",
        ],
    ),
    (
        "- [x, y]\n",
        &[
            "StreamStart 1:1-1:1",
            "BlockSequenceStart 1:1-1:1",
            "BlockEntry 1:1-1:2",
            "FlowSequenceStart 1:3-1:4",
            "Scalar 1:4-1:5 value=\"x\"",
            "FlowEntry 1:5-1:6",
            "Scalar 1:7-1:8 value=\"y\"",
            "FlowSequenceEnd 1:8-1:9",
            "BlockEnd 2:1-2:1",
            "StreamEnd 2:1-2:1",
        ],
    ),
    (
        "- - a\n  - b\n",
        &[
            "StreamStart 1:1-1:1",
            "BlockSequenceStart 1:1-1:1",
            "BlockEntry 1:1-1:2",
            "BlockSequenceStart 1:3-1:3",
            "BlockEntry 1:3-1:4",
            "Scalar 1:5-1:6 value=\"a\"",
            "BlockEntry 2:3-2:4",
            "Scalar 2:5-2:6 value=\"b\"",
            "BlockEnd 3:1-3:1",
            "BlockEnd 3:1-3:1",
            "StreamEnd 3:1-3:1",
        ],
    ),
    (
        "? k\n: v\n",
        &[
            "StreamStart 1:1-1:1",
            "BlockMappingStart 1:1-1:1",
            "Key 1:1-1:2",
            "Scalar 1:3-1:4 value=\"k\"",
            "Value 2:1-2:2",
            "Scalar 2:3-2:4 value=\"v\"",
            "BlockEnd 3:1-3:1",
            "StreamEnd 3:1-3:1",
        ],
    ),
];

#[test]
fn documents_become_the_tokens_yaml_v3_scans() {
    for (input, expected) in STREAMS {
        let found: Vec<String> = tokens(input)
            .expect("scans")
            .into_iter()
            .map(|line| line.replace(" value=\"\"", ""))
            .collect();

        assert_eq!(found, expected, "{input:?}");
    }
}

/// Inputs the scanner rejects, with the message the real `yaml.v3` gives (recorded from Go).
const FAILURES: [(&str, &str); 2] = [
    (
        "a: 1\n b: 2\n",
        "yaml: line 2: mapping values are not allowed in this context",
    ),
    (
        "a:\n\tb: 1\n",
        "yaml: line 2: found character that cannot start any token",
    ),
];

#[test]
fn malformed_documents_fail_with_yaml_v3_messages() {
    for (input, expected) in FAILURES {
        assert_eq!(
            tokens(input).expect_err("fails").to_string(),
            expected,
            "{input:?}"
        );
    }
}
