use std::collections::BTreeMap;

use super::*;

fn release(name: &str, version: u32) -> Release {
    Release {
        name: name.into(),
        version: Revision(version),
        ..Release::default()
    }
}

fn names(releases: &[Release]) -> Vec<(&str, u32)> {
    releases
        .iter()
        .map(|r| (r.name.as_str(), r.version.0))
        .collect()
}

#[test]
fn objects_are_named_and_selected_like_helm() {
    assert_eq!(object_name("web", Revision(3)), "sh.helm.release.v1.web.v3");
    assert_eq!(selector(Some("web"), None), "name=web,owner=helm");
    assert_eq!(
        selector(Some("web"), Some("deployed")),
        "name=web,owner=helm,status=deployed"
    );
    assert_eq!(selector(None, None), "owner=helm");
}

#[test]
fn history_is_sorted_by_revision_and_latest_is_the_highest() {
    let shuffled = vec![
        release("a", 3),
        release("a", 1),
        release("a", 10),
        release("a", 2),
    ];

    assert_eq!(
        names(&by_revision(shuffled.clone())),
        [("a", 1), ("a", 2), ("a", 3), ("a", 10)]
    );
    assert_eq!(latest(shuffled).map(|r| r.version), Some(Revision(10)));
    assert_eq!(latest(Vec::new()), None);
}

#[test]
fn list_keeps_the_latest_revision_of_each_name() {
    let all = vec![
        release("b", 2),
        release("a", 1),
        release("b", 5),
        release("a", 4),
        release("c", 1),
    ];

    assert_eq!(names(&latest_per_name(all)), [("a", 4), ("b", 5), ("c", 1)]);
}

#[test]
fn custom_labels_are_kept_and_system_labels_stripped() {
    let labels: BTreeMap<String, String> = [
        ("name", "web"),
        ("owner", "helm"),
        ("status", "deployed"),
        ("version", "1"),
        ("createdAt", "1"),
        ("modifiedAt", "2"),
        ("team", "core"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    let record = release("web", 1).encode().expect("encodes");
    let decoded = decode_object("obj", Some(&labels), Some(record.as_bytes())).expect("decodes");

    assert_eq!(
        decoded.labels,
        BTreeMap::from([("team".to_owned(), "core".to_owned())])
    );
    assert!(
        decode_object("obj", None, Some(record.as_bytes()))
            .expect("decodes")
            .labels
            .is_empty()
    );
}

#[test]
fn decode_errors_name_the_object() {
    let missing = decode_object("sh.helm.release.v1.a.v1", None, None).expect_err("missing");
    let broken = decode_object("sh.helm.release.v1.a.v2", None, Some(b"!!!")).expect_err("broken");

    assert!(matches!(&missing, Error::MissingRecord(name) if name == "sh.helm.release.v1.a.v1"));
    assert!(matches!(&broken, Error::Object { name, .. } if name == "sh.helm.release.v1.a.v2"));
    assert!(broken.to_string().contains("sh.helm.release.v1.a.v2"));
}
