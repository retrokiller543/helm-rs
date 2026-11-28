//! Tests of the comment remover.

use super::remove_comments;

/// Inputs with the text the remover returns. helm-schema 0.24.0 keeps the line that ends a
/// block of commented YAML back, so the lines after it overtake it and the list below ends up
/// before its key (its schema then types `items` as `null` and glues `- one - two` onto the
/// default of `optional`); here the line stays in place.
const CASES: [(&str, &str); 2] = [
    (
        "# optional: x\nitems:\n  - one\n  - two\n",
        "optional: x\n\nitems:\n  - one\n  - two\n",
    ),
    ("plain: 1\n# not yaml\n", "plain: 1\n# not yaml\n"),
];

#[test]
fn lines_after_a_commented_block_keep_their_order() {
    for (input, expected) in CASES {
        assert_eq!(remove_comments(input), expected, "{input}");
    }
}
