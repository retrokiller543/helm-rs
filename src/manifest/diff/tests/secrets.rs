use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;

use super::*;

/// A Secret with base64 `data` and plain `stringData`.
pub(super) fn secret(data: &[(&str, &str)], string_data: &[(&str, &str)]) -> String {
    let mut text =
        "apiVersion: v1\nkind: Secret\nmetadata:\n  name: creds\ntype: Opaque\n".to_owned();

    for (heading, entries, encode) in [("data", data, true), ("stringData", string_data, false)] {
        if entries.is_empty() {
            continue;
        }
        writeln!(text, "{heading}:").expect("writing to a String cannot fail");

        for (key, value) in entries {
            let value = if encode {
                STANDARD.encode(value)
            } else {
                (*value).to_owned()
            };

            writeln!(text, "  {key}: {value}").expect("writing to a String cannot fail");
        }
    }

    text
}

/// Everything a diff exposes, as one string.
fn everything(diff: &Diff) -> String {
    let displayed: String = diff.changes.iter().map(ToString::to_string).collect();

    format!("{diff:?}{displayed}")
}

fn secrets(mode: SecretMode) -> DiffOptions {
    DiffOptions::builder().secrets(mode).build()
}

const OLD: &str = "hunter2-old-secret";
const NEW: &str = "correct-horse-battery";
const KEPT: &str = "same-on-both-sides";

#[test]
fn a_redacted_secret_shows_that_something_changed_but_not_what() {
    let before = secret(&[("pw", OLD), ("kept", KEPT)], &[]);
    let after = secret(&[("pw", NEW), ("kept", KEPT)], &[]);
    let diff = diff(&[&before], &[&after], &DiffOptions::default());
    let change = &diff.changes[0];

    assert_eq!(
        field_summary(change),
        [(
            "data.pw".to_owned(),
            Some(json!(format!("-------- # ({} bytes)", OLD.len()))),
            Some(json!(format!("++++++++ # ({} bytes)", NEW.len()))),
        )]
    );
    assert!(
        change
            .text
            .contains(&format!("-   pw: '-------- # ({} bytes)'", OLD.len()))
    );
    assert!(
        change
            .text
            .contains(&format!("+   pw: '++++++++ # ({} bytes)'", NEW.len()))
    );
    assert!(
        change
            .text
            .contains(&format!("    kept: 'REDACTED # ({} bytes)'", KEPT.len()))
    );
}

#[test]
fn no_secret_byte_appears_in_the_default_output() {
    let values = [OLD, NEW, KEPT, "stringdata-secret", "added-secret"];
    let before = secret(
        &[("pw", OLD), ("kept", KEPT)],
        &[("s", "stringdata-secret")],
    );
    let after = secret(
        &[("pw", NEW), ("kept", KEPT)],
        &[("s", "stringdata-secret")],
    );
    let added = secret(&[("pw", "added-secret")], &[]);
    let cases = [
        ("changed", vec![&before], vec![&after]),
        ("added", vec![], vec![&added]),
        ("removed", vec![&before], vec![]),
    ];

    for (name, before, after) in cases {
        let diffs = [
            DiffOptions::default(),
            DiffOptions::builder().suppress_kind("Secret").build(),
        ]
        .map(|options| {
            diff(
                &before.iter().map(|text| text.as_str()).collect::<Vec<_>>(),
                &after.iter().map(|text| text.as_str()).collect::<Vec<_>>(),
                &options,
            )
        });

        for diff in diffs {
            let output = everything(&diff);

            for value in values {
                assert!(!output.contains(value), "{name}: plain {value}");
                assert!(
                    !output.contains(&STANDARD.encode(value)),
                    "{name}: base64 {value}"
                );
            }
        }
    }
}

#[test]
fn secret_values_move_between_data_and_string_data_without_a_change() {
    let before = secret(&[("pw", OLD)], &[]);
    let after = secret(&[], &[("pw", OLD)]);

    assert!(diff(&[&before], &[&after], &DiffOptions::default()).is_empty());
}

#[test]
fn added_and_removed_secrets_are_marked_on_their_side() {
    let one = secret(&[("pw", OLD)], &[]);
    let added = diff(&[], &[&one], &DiffOptions::default());
    let removed = diff(&[&one], &[], &DiffOptions::default());

    assert!(
        added.changes[0]
            .text
            .contains(&format!("+   pw: '++++++++ # ({} bytes)'", OLD.len()))
    );
    assert!(
        removed.changes[0]
            .text
            .contains(&format!("-   pw: '-------- # ({} bytes)'", OLD.len()))
    );
}

#[test]
fn malformed_secret_data_is_still_hidden() {
    let before = "apiVersion: v1\nkind: Secret\nmetadata:\n  name: creds\ndata: leaky-plain-text";
    let after = "apiVersion: v1\nkind: Secret\nmetadata:\n  name: creds\ndata:\n  pw: not base64 !!\n  n: 12345";
    let output = everything(&diff(&[before], &[after], &DiffOptions::default()));

    for leak in ["leaky-plain-text", "not base64 !!", "12345"] {
        assert!(!output.contains(leak), "{leak}");
    }
}

#[test]
fn the_options_show_the_secret_as_rendered_or_decoded() {
    let before = secret(&[("pw", OLD)], &[]);
    let after = secret(&[("pw", NEW)], &[]);
    let shown = diff(&[&before], &[&after], &secrets(SecretMode::Show));
    let decoded = diff(&[&before], &[&after], &secrets(SecretMode::Decode));

    assert_eq!(
        field_summary(&shown.changes[0]),
        [(
            "data.pw".to_owned(),
            Some(json!(STANDARD.encode(OLD))),
            Some(json!(STANDARD.encode(NEW))),
        )]
    );
    assert!(shown.changes[0].text.contains(&STANDARD.encode(NEW)));
    assert_eq!(
        field_summary(&decoded.changes[0]),
        [(
            "stringData.pw".to_owned(),
            Some(json!(OLD)),
            Some(json!(NEW))
        )]
    );
    assert!(decoded.changes[0].text.contains(&format!("+   pw: {NEW}")));
    assert!(!decoded.changes[0].text.contains(&STANDARD.encode(NEW)));
}
