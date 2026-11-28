//! Tests of the event parser: the event stream of documents, with comments and anchors attached
//! the way `yaml.v3` attaches them. The node-level differential check against the Go library
//! comes with the tree builder.

use super::events;

/// Inputs with the events they produce, as `Type line:column` plus the properties they carry.
const STREAMS: [(&str, &[&str]); 7] = [
    (
        "a: 1\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 1:1",
            "MappingStart 1:1",
            "Scalar 1:1 value=\"a\"",
            "Scalar 1:4 value=\"1\"",
            "MappingEnd 2:1",
            "DocumentEnd 2:1",
            "StreamEnd 2:1",
        ],
    ),
    (
        "# head\nkey: value # line\n# foot\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 2:1",
            "MappingStart 2:1",
            "Scalar 2:1 value=\"key\" head=\"# head\"",
            "Scalar 2:6 value=\"value\" line=\"# line\" foot=\"# foot\"",
            "MappingEnd 3:2",
            "DocumentEnd 4:1",
            "StreamEnd 4:1",
        ],
    ),
    (
        "- &x one\n- !!str two\n- *x\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 1:1",
            "SequenceStart 1:1",
            "Scalar 1:3 anchor=\"x\" value=\"one\"",
            "Scalar 2:3 tag=\"tag:yaml.org,2002:str\" value=\"two\"",
            "Alias 3:3 anchor=\"x\"",
            "SequenceEnd 4:1",
            "DocumentEnd 4:1",
            "StreamEnd 4:1",
        ],
    ),
    (
        "{a: [1, 2], b: c}\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 1:1",
            "MappingStart 1:1",
            "Scalar 1:2 value=\"a\"",
            "SequenceStart 1:5",
            "Scalar 1:6 value=\"1\"",
            "Scalar 1:9 value=\"2\"",
            "SequenceEnd 1:10",
            "Scalar 1:13 value=\"b\"",
            "Scalar 1:16 value=\"c\"",
            "MappingEnd 1:17",
            "DocumentEnd 2:1",
            "StreamEnd 2:1",
        ],
    ),
    (
        "k: |\n  text\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 1:1",
            "MappingStart 1:1",
            "Scalar 1:1 value=\"k\"",
            "Scalar 1:4 value=\"text\\n\"",
            "MappingEnd 3:1",
            "DocumentEnd 3:1",
            "StreamEnd 3:1",
        ],
    ),
    ("", &["StreamStart 1:1", "StreamEnd 2:1"]),
    (
        "---\n---\nb\n",
        &[
            "StreamStart 1:1",
            "DocumentStart 1:1",
            "Scalar 2:1",
            "DocumentEnd 2:1",
            "DocumentStart 2:1",
            "Scalar 3:1 value=\"b\"",
            "DocumentEnd 4:1",
            "StreamEnd 4:1",
        ],
    ),
];

#[test]
fn documents_become_the_events_yaml_v3_emits() {
    for (input, expected) in STREAMS {
        assert_eq!(events(input).expect("parses"), expected, "{input:?}");
    }
}

/// Inputs the parser rejects, with the message the real `yaml.v3` gives (recorded from Go).
const FAILURES: [(&str, &str); 3] = [
    (
        "key: [1, 2\nother: b\n",
        "yaml: line 1: did not find expected ',' or ']'",
    ),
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
            events(input).expect_err("fails").to_string(),
            expected,
            "{input:?}"
        );
    }
}
