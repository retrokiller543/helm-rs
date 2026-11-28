use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use sha2::{Digest, Sha256};

use super::secrets::secret;
use super::*;

const OLD: &str = "hunter2-old-secret";
const NEW: &str = "correct-horse-battery";
const KEPT: &str = "same-on-both-sides";

fn masked(masker: SecretMasker) -> DiffOptions {
    DiffOptions::builder()
        .secrets(SecretMode::Mask(masker))
        .build()
}

fn changed(options: &DiffOptions) -> ObjectChange {
    let before = secret(&[("pw", OLD), ("kept", KEPT)], &[]);
    let after = secret(&[("pw", NEW), ("kept", KEPT)], &[]);

    diff(&[&before], &[&after], options).changes.remove(0)
}

fn hash(value: &MaskedValue<'_>) -> String {
    let digest = Sha256::digest(value.bytes);

    format!("sha256:{:02x}{:02x}{:02x}", digest[0], digest[1], digest[2])
}

#[test]
fn custom_maskers_decide_what_is_shown() {
    let table: [(&str, SecretMasker, (&str, &str), &str); 3] = [
        (
            "constant",
            SecretMasker::new(|_| "hidden".to_owned()),
            ("hidden", "hidden"),
            "hidden",
        ),
        (
            "hash",
            SecretMasker::new(hash),
            (
                &format!("sha256:{}", hex(OLD)),
                &format!("sha256:{}", hex(NEW)),
            ),
            &format!("sha256:{}", hex(KEPT)),
        ),
        (
            "length only",
            SecretMasker::new(|value| format!("len={}", value.bytes.len())),
            (&format!("len={}", OLD.len()), &format!("len={}", NEW.len())),
            &format!("len={}", KEPT.len()),
        ),
    ];

    for (name, masker, (old, new), kept) in table {
        let change = changed(&masked(masker));

        assert_eq!(
            field_summary(&change),
            [("data.pw".to_owned(), Some(json!(old)), Some(json!(new)))],
            "{name}"
        );
        assert!(
            change.text.contains(&format!("    kept: {kept}")),
            "{name}: {}",
            change.text
        );
    }
}

fn hex(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());

    format!("{:02x}{:02x}{:02x}", digest[0], digest[1], digest[2])
}

#[test]
fn the_presets_are_helm_diff_and_opaque() {
    let helm_diff = changed(&masked(SecretMasker::helm_diff()));
    let default = changed(&DiffOptions::default());
    let opaque = changed(&masked(SecretMasker::opaque()));

    assert_eq!(helm_diff, default);
    assert_eq!(
        field_summary(&opaque),
        [(
            "data.pw".to_owned(),
            Some(json!("[secret, old]")),
            Some(json!("[secret, new]")),
        )]
    );
    assert!(opaque.text.contains("    kept: '[secret]'"));
    assert!(opaque.text.contains("-   pw: '[secret, old]'"));
    assert!(opaque.text.contains("+   pw: '[secret, new]'"));
    assert!(!opaque.text.contains("bytes"));
}

#[test]
fn the_mask_never_decides_whether_a_value_changed() {
    let constant = masked(SecretMasker::new(|_| "same".to_owned()));
    let before = secret(&[("pw", OLD)], &[]);
    let after = secret(&[("pw", NEW)], &[]);
    let diff = diff(&[&before], &[&after], &constant);
    let unchanged = self::diff(&[&before], &[&before], &constant);
    let moved = self::diff(&[&before], &[&secret(&[], &[("pw", OLD)])], &constant);

    assert_eq!(diff.changes.len(), 1);
    assert_eq!(
        field_summary(&diff.changes[0]),
        [(
            "data.pw".to_owned(),
            Some(json!("same")),
            Some(json!("same"))
        )]
    );
    assert!(!diff.changes[0].text.contains("\n+ ") && !diff.changes[0].text.contains("\n- "));
    assert!(unchanged.is_empty());
    assert!(moved.is_empty());
}

#[test]
fn an_unchanged_value_is_masked_once_and_the_masker_gets_the_context() {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let counter = std::sync::Arc::clone(&calls);
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = std::sync::Arc::clone(&seen);
    let masker = SecretMasker::new(move |value| {
        log.lock()
            .expect("lock")
            .push((value.id.name.clone(), value.key.to_owned(), value.side));

        format!("call-{}", counter.fetch_add(1, Ordering::SeqCst))
    });
    let before = secret(&[("pw", OLD), ("kept", KEPT)], &[]);
    let after = secret(&[("pw", NEW), ("kept", KEPT)], &[]);
    let change = diff(&[&before], &[&after], &masked(masker))
        .changes
        .remove(0);

    assert_eq!(calls.load(Ordering::SeqCst), 3);
    assert_eq!(change.fields.len(), 1);
    assert_eq!(
        seen.lock().expect("lock").as_slice(),
        [
            ("creds".to_owned(), "kept".to_owned(), SecretSide::Both),
            ("creds".to_owned(), "pw".to_owned(), SecretSide::Before),
            ("creds".to_owned(), "pw".to_owned(), SecretSide::After),
        ]
    );
}

#[test]
fn debug_output_never_shows_a_value() {
    let captured = "captured-secret-text";
    let options = DiffOptions::builder()
        .mask_secrets(move |_| captured.to_owned())
        .build();

    for output in [
        format!("{options:?}"),
        format!("{:?}", SecretMasker::helm_diff()),
        format!("{:?}", SecretMode::Mask(SecretMasker::opaque())),
    ] {
        assert!(!output.contains(captured), "{output}");
        assert!(
            output.contains("SecretMasker(..)") || output.contains("Redact"),
            "{output}"
        );
    }
}

#[test]
fn maskers_compare_by_identity() {
    let masker = SecretMasker::opaque();

    assert_eq!(masker, masker.clone());
    assert_ne!(masker, SecretMasker::opaque());
    assert_eq!(DiffOptions::default(), DiffOptions::default());
}

#[test]
fn malformed_secret_data_gets_a_fixed_marker_not_the_masker() {
    let malformed =
        "apiVersion: v1\nkind: Secret\nmetadata:\n  name: creds\ndata: leaky-plain-text";
    let options = masked(SecretMasker::new(|_| {
        panic!("the masker must not see malformed data")
    }));
    let added = diff(&[], &[malformed], &options);

    assert!(
        added.changes[0]
            .text
            .contains("data: '[malformed secret data]'")
    );
    assert!(!everything(&added).contains("leaky-plain-text"));
}

fn everything(diff: &Diff) -> String {
    format!("{diff:?}")
}
