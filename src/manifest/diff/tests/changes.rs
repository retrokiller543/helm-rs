use serde_json::json;

use super::*;
use ChangeKind::{Added, Changed, Removed};

const CM_KEY: &str = "shop, one, ConfigMap (v1)";

#[test]
fn reports_added_removed_and_changed_objects() {
    let one = config_map("one", "a");
    check(vec![
        ("identical", &[&one], &[&one], vec![]),
        ("empty", &[], &[], vec![]),
        ("added", &[], &[&one], vec![(Added, CM_KEY)]),
        ("removed", &[&one], &[], vec![(Removed, CM_KEY)]),
        (
            "changed",
            &[&one],
            &[&config_map("one", "b")],
            vec![(Changed, CM_KEY)],
        ),
        (
            "renamed is removed plus added, changed first",
            &[&one, &config_map("two", "x")],
            &[&config_map("three", "a"), &config_map("two", "y")],
            vec![
                (Changed, "shop, two, ConfigMap (v1)"),
                (Removed, CM_KEY),
                (Added, "shop, three, ConfigMap (v1)"),
            ],
        ),
    ]);
}

#[test]
fn field_changes_have_concrete_paths_and_values() {
    let deployment = |body: &str| {
        format!("apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\n{body}")
    };
    let table = [
        (
            "scalar",
            "spec:\n  replicas: 1",
            "spec:\n  replicas: 3",
            vec![("spec.replicas", Some(json!(1)), Some(json!(3)))],
        ),
        (
            "list element added, replaced and removed",
            "spec:\n  args: [a, b, c]",
            "spec:\n  args: [a, x]",
            vec![
                ("spec.args[1]", Some(json!("b")), Some(json!("x"))),
                ("spec.args[2]", Some(json!("c")), None),
            ],
        ),
        (
            "list element added",
            "spec:\n  args: [a]",
            "spec:\n  args: [a, b]",
            vec![("spec.args[1]", None, Some(json!("b")))],
        ),
        (
            "map key added and removed",
            "spec:\n  labels: {a: '1', b: '2'}",
            "spec:\n  labels: {b: '2', c: '3'}",
            vec![
                ("spec.labels.a", Some(json!("1")), None),
                ("spec.labels.c", None, Some(json!("3"))),
            ],
        ),
        (
            "map inside a list",
            "spec:\n  containers:\n    - {name: web, image: v1}",
            "spec:\n  containers:\n    - {name: web, image: v2}",
            vec![(
                "spec.containers[0].image",
                Some(json!("v1")),
                Some(json!("v2")),
            )],
        ),
        (
            "a type change replaces the value",
            "spec:\n  x: {a: 1}",
            "spec:\n  x: text",
            vec![("spec.x", Some(json!({"a": 1})), Some(json!("text")))],
        ),
        (
            "null is absent",
            "spec:\n  x: null\n  y: 1",
            "spec:\n  y: 1\n  z: null",
            vec![],
        ),
    ];

    for (name, before, after, expected) in table {
        let diff = diff(
            &[&deployment(before)],
            &[&deployment(after)],
            &DiffOptions::default(),
        );
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(path, before, after)| (path.to_owned(), before, after))
            .collect();

        match diff.changes.first() {
            Some(change) => assert_eq!(field_summary(change), expected, "{name}"),
            None => assert!(expected.is_empty(), "{name}: no change"),
        }
    }
}

#[test]
fn added_and_removed_objects_have_no_field_changes_and_print_like_the_plugin() {
    let added = diff(&[], &[&config_map("one", "a")], &DiffOptions::default());
    let removed = diff(&[&config_map("one", "a")], &[], &DiffOptions::default());

    assert_eq!(added.changes[0].fields.len(), 0);
    assert_eq!(
        added.changes[0].to_string(),
        "shop, one, ConfigMap (v1) has been added:\n- \n+ apiVersion: v1\n+ kind: ConfigMap\n+ metadata:\n+   name: one\n+ data:\n+   key: a\n"
    );
    assert_eq!(
        removed.changes[0].to_string(),
        "shop, one, ConfigMap (v1) has been removed:\n- apiVersion: v1\n- kind: ConfigMap\n- metadata:\n-   name: one\n- data:\n-   key: a\n+ \n"
    );
}

#[test]
fn the_source_comment_is_part_of_the_text() {
    let source = |path: &str| format!("# Source: {path}\n{}", config_map("one", "a"));
    let diff = diff(
        &[&source("c/templates/a.yaml")],
        &[&source("c/templates/b.yaml")],
        &DiffOptions::default(),
    );

    assert_eq!(
        diff.changes[0].text.lines().take(3).collect::<Vec<_>>(),
        [
            "- # Source: c/templates/a.yaml",
            "+ # Source: c/templates/b.yaml",
            "  apiVersion: v1"
        ]
    );
    assert_eq!(diff.changes[0].fields.len(), 0);
}

#[test]
fn namespaces_default_and_cluster_scoped_objects_have_none() {
    let in_namespace = |namespace: &str| {
        format!("apiVersion: v1\nkind: ConfigMap\nmetadata:\n  name: one\n  namespace: {namespace}")
    };
    let cluster_role = |namespace: &str| {
        format!(
            "apiVersion: rbac.authorization.k8s.io/v1\nkind: ClusterRole\nmetadata:\n  name: reader\n{namespace}"
        )
    };
    let widget = "apiVersion: example.com/v1\nkind: Widget\nmetadata:\n  name: w";
    let defaulted = manifest(&[&config_map("one", "a")]);
    let ids = |manifest: &Manifest, namespace: &str| -> Vec<String> {
        let diff = Diff::between(
            &Manifest::parse("").expect("empty"),
            manifest,
            namespace,
            &DiffOptions::default(),
        )
        .expect("diffs");

        diff.changes
            .iter()
            .map(|change| change.id.to_string())
            .collect()
    };

    assert_eq!(ids(&defaulted, "prod"), ["prod, one, ConfigMap (v1)"]);
    assert_eq!(ids(&defaulted, ""), [", one, ConfigMap (v1)"]);
    assert_eq!(
        ids(
            &manifest(&[&cluster_role("  namespace: ignored"), &cluster_role("")]),
            "prod"
        ),
        [", reader, ClusterRole (rbac.authorization.k8s.io)"]
    );
    assert_eq!(
        ids(&manifest(&[widget]), "prod"),
        ["prod, w, Widget (example.com)"]
    );

    let identity = &Diff::between(
        &Manifest::parse("").expect("empty"),
        &manifest(&[&cluster_role("")]),
        "prod",
        &DiffOptions::default(),
    )
    .expect("diffs")
    .changes[0]
        .id;

    assert_eq!(identity.namespace, None);
    assert_eq!(identity.group, "rbac.authorization.k8s.io");

    let table = [
        ("explicit equals default", "shop", vec![ChangeKind::Changed]),
        (
            "explicit differs",
            "other",
            vec![ChangeKind::Removed, ChangeKind::Added],
        ),
    ];

    for (name, namespace, expected) in table {
        let diff = diff(
            &[&config_map("one", "a")],
            &[&in_namespace(namespace)],
            &DiffOptions::default(),
        );
        let kinds: Vec<_> = diff.changes.iter().map(|change| change.kind).collect();

        assert_eq!(kinds, expected, "{name}");
    }
}

#[test]
fn multi_document_edge_cases() {
    let keep = "apiVersion: v1\nkind: PersistentVolumeClaim\nmetadata:\n  name: data\n  annotations:\n    helm.sh/resource-policy: keep";
    let list = "apiVersion: v1\nkind: ConfigMapList\nitems:\n  - apiVersion: v1\n    kind: ConfigMap\n    metadata:\n      name: one\n    data: {key: a}";
    check(vec![
        (
            "the first of two identical identities wins",
            &[&config_map("one", "a"), &config_map("one", "b")],
            &[&config_map("one", "a")],
            vec![],
        ),
        (
            "comment-only and kind-less documents are skipped",
            &["# nothing here", "just: data"],
            &[],
            vec![],
        ),
        (
            "a removed object with resource-policy keep is not reported",
            &[keep],
            &[],
            vec![],
        ),
        (
            "an added object with resource-policy keep is reported",
            &[],
            &[keep],
            vec![(Added, "shop, data, PersistentVolumeClaim (v1)")],
        ),
        (
            "list items are objects of their own",
            &[list],
            &[&config_map("one", "b")],
            vec![(Changed, CM_KEY)],
        ),
        (
            "empty labels and annotations equal absent ones",
            &[
                "apiVersion: v1\nkind: ConfigMap\nmetadata:\n  name: one\n  labels:\n  annotations: {}\ndata:\n  key: a",
            ],
            &[&config_map("one", "a")],
            vec![],
        ),
    ]);
}
