//! The diff of real `helm template` output and of the deployed release fixtures, compared with
//! what the helm-diff plugin v3.15.15 printed for the same inputs (`tests/fixtures/diff/README.md`).

use serde::Deserialize;
use serde_json::Value;

use super::*;
use crate::release::Release;

const TEMPLATE_A: &str = include_str!("../../../../tests/fixtures/diff/template-a.yaml");
const TEMPLATE_B: &str = include_str!("../../../../tests/fixtures/diff/template-b.yaml");
const SEED: &str = include_str!("../../../../tests/fixtures/diff/seed.yaml");
const STRUCTURED: &str = include_str!("../../../../tests/fixtures/diff/helm-diff/structured.json");
const PROBE_SEED: &str = include_str!("../../../../tests/fixtures/commands/release/seed.yaml");
const PROBE_TEMPLATE: &str = include_str!("../../../../tests/fixtures/diff/release-template.yaml");

/// The plugin's `--output structured` entry.
#[derive(Deserialize)]
struct Structured {
    namespace: String,
    name: String,
    kind: String,
    #[serde(rename = "changeType")]
    change_type: String,
    #[serde(default)]
    changes: Vec<StructuredField>,
}

#[derive(Deserialize)]
struct StructuredField {
    path: String,
    field: String,
    change: String,
    #[serde(default, rename = "oldValue")]
    old_value: Option<Value>,
    #[serde(default, rename = "newValue")]
    new_value: Option<Value>,
}

fn deployed() -> Release {
    serde_json::from_str::<Vec<Release>>(SEED)
        .expect("seed")
        .remove(0)
}

fn upgrade(options: &DiffOptions) -> Diff {
    Diff::against_release(
        &deployed(),
        &Manifest::parse(TEMPLATE_B).expect("template"),
        options,
    )
    .expect("diffs")
}

fn printed(diff: &Diff) -> String {
    diff.changes.iter().map(ToString::to_string).collect()
}

#[test]
fn text_matches_the_plugin_for_every_option() {
    let table = [
        (
            "default",
            DiffOptions::default(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/default.txt"),
        ),
        (
            "show-secrets",
            DiffOptions::builder().secrets(SecretMode::Show).build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/show-secrets.txt"),
        ),
        (
            "decoded-context",
            DiffOptions::builder()
                .secrets(SecretMode::Decode)
                .context(1)
                .build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/decoded-context.txt"),
        ),
        (
            "suppress",
            DiffOptions::builder()
                .suppress(["Secret", "Deployment"])
                .build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/suppress.txt"),
        ),
        (
            "include-tests",
            DiffOptions::builder().include_tests(true).build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/include-tests.txt"),
        ),
        (
            "no-hooks",
            DiffOptions::builder().no_hooks(true).build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/no-hooks.txt"),
        ),
        (
            "context-0",
            DiffOptions::builder().context(0).build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/context-0.txt"),
        ),
        (
            "normalize",
            DiffOptions::builder().normalize_manifests(true).build(),
            include_str!("../../../../tests/fixtures/diff/helm-diff/normalize.txt"),
        ),
    ];

    for (name, options, expected) in table {
        assert_eq!(printed(&upgrade(&options)), expected, "{name}");
    }
}

#[test]
fn the_change_set_and_field_changes_match_the_plugin() {
    let expected: Vec<Structured> = serde_json::from_str(STRUCTURED).expect("structured");
    let diff = upgrade(&DiffOptions::default());
    let keyed = |change: &ObjectChange| {
        let kind = match change.kind {
            ChangeKind::Added => "ADD",
            ChangeKind::Removed => "REMOVE",
            ChangeKind::Changed => "MODIFY",
        };

        (
            kind.to_owned(),
            change.id.namespace.clone().unwrap_or_default(),
            change.id.name.clone(),
            change.id.kind.clone(),
        )
    };
    let mut mine: Vec<_> = diff.changes.iter().map(keyed).collect();
    let mut theirs: Vec<_> = expected
        .iter()
        .map(|entry| {
            (
                entry.change_type.clone(),
                entry.namespace.clone(),
                entry.name.clone(),
                entry.kind.clone(),
            )
        })
        .collect();

    mine.sort();
    theirs.sort();

    assert_eq!(mine, theirs);

    for entry in &expected {
        let change = diff
            .changes
            .iter()
            .find(|change| {
                change.id.name == entry.name
                    && change.id.kind == entry.kind
                    && change.id.namespace.as_deref() == Some(&entry.namespace)
            })
            .expect("same object");
        let theirs: Vec<_> = entry
            .changes
            .iter()
            .map(|field| {
                let path = match (field.path.as_str(), field.field.parse::<usize>()) {
                    ("", _) => field.field.clone(),
                    (path, Ok(index)) => format!("{path}[{index}]"),
                    (path, Err(_)) => format!("{path}.{}", field.field),
                };

                (
                    path,
                    field.change.clone(),
                    field.old_value.clone(),
                    field.new_value.clone(),
                )
            })
            .collect();
        let mine: Vec<_> = change
            .fields
            .iter()
            .map(|field| {
                let operation = match (&field.before, &field.after) {
                    (None, _) => "add",
                    (_, None) => "remove",
                    _ => "replace",
                };

                (
                    field.path.to_string(),
                    operation.to_owned(),
                    field.before.clone(),
                    field.after.clone(),
                )
            })
            .collect();

        assert_eq!(mine, theirs, "{}", entry.name);
    }
}

#[test]
fn a_deployed_release_and_a_fresh_render_diff_like_two_renders() {
    let release = upgrade(&DiffOptions::default());
    let renders = Diff::between(
        &Manifest::parse(TEMPLATE_A).expect("template"),
        &Manifest::parse(TEMPLATE_B).expect("template"),
        "shop",
        &DiffOptions::default(),
    )
    .expect("diffs");

    assert_eq!(release, renders);
    assert_eq!(release.changes.len(), 6);
    assert!(
        release
            .changes
            .iter()
            .all(|change| change.id.name != "web-test" && change.id.name != "web-data")
    );
}

#[test]
fn the_probe_release_changes_one_value() {
    let releases: Vec<Release> = serde_json::from_str(PROBE_SEED).expect("seed");
    let deployed = releases
        .iter()
        .find(|release| release.name == "myrel" && release.version.0 == 2)
        .expect("revision 2");
    let diff = Diff::against_release(
        deployed,
        &Manifest::parse(PROBE_TEMPLATE).expect("template"),
        &DiffOptions::default(),
    )
    .expect("diffs");

    assert_eq!(
        summary(&diff),
        [(
            ChangeKind::Changed,
            "helm-rs-seed, myrel-cm, ConfigMap (v1)".to_owned()
        )]
    );
    assert_eq!(
        field_summary(&diff.changes[0]),
        [(
            "data.message".to_owned(),
            Some(Value::from("updated")),
            Some(Value::from("hello")),
        )]
    );
}
