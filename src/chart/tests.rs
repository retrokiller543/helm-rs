use std::path::PathBuf;

use serde_json::json;

use super::{Chart, File, read_values, read_values_file};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/chart")
        .join(name)
}

#[test]
fn values_merge_documents_deeply_and_default_to_empty() {
    let merged =
        read_values(b"a: {x: 1, q: 2}\nb: [1]\n---\na: {q: 3, z: 4}\nb: [2]\n").expect("parses");

    assert_eq!(merged, json!({"a": {"x": 1, "q": 3, "z": 4}, "b": [2]}));
    assert_eq!(read_values(b"").expect("parses"), json!({}));
    assert_eq!(
        read_values(b"# only a comment\n").expect("parses"),
        json!({})
    );
}

#[test]
fn values_must_be_a_mapping() {
    for bad in ["- 1\n", "5\n", "a: .inf\n"] {
        assert!(read_values(bad.as_bytes()).is_err(), "input {bad:?}");
    }
}

#[test]
fn values_files_read_from_disk() {
    let values = read_values_file(fixture("basic/values.yaml")).expect("reads");

    assert_eq!(values["service"]["port"], 80);
    assert!(read_values_file(fixture("missing.yaml")).is_err());
}

#[test]
fn schema_is_parsed_on_demand() {
    let mut chart = Chart::default();

    assert!(chart.schema().expect("no schema").is_none());

    chart.schema_raw = Some(br#"{"type": "object"}"#.to_vec());

    assert_eq!(
        chart.schema().expect("valid"),
        Some(json!({"type": "object"}))
    );

    chart.schema_raw = Some(b"{".to_vec());

    assert!(chart.schema().is_err());
}

#[test]
fn crds_are_manifest_files_under_crds() {
    let file = |name: &str| File {
        name: name.into(),
        ..File::default()
    };
    let chart = Chart {
        files: [
            "crds/a.yaml",
            "crds/b.YML",
            "crds/c.json",
            "crds/README.md",
            "other/d.yaml",
        ]
        .map(file)
        .to_vec(),
        ..Chart::default()
    };
    let crds: Vec<&str> = chart.crds().map(|f| f.name.as_str()).collect();

    assert_eq!(crds, ["crds/a.yaml", "crds/b.YML", "crds/c.json"]);
}
