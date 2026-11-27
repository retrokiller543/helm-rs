use super::{Error, Index};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/commands/repo");

const UNSORTED: &str = r#"
apiVersion: v1
generated: "2026-01-01T00:00:00Z"
publicKeys: [key-1]
annotations: {a: b}
entries:
  web:
    - {name: web, version: 1.0.0, urls: [web-1.0.0.tgz]}
    - null
    - {name: web, version: 2.0.0-rc.1, urls: [web-2.0.0-rc.1.tgz]}
    - {name: web, version: not-semver, urls: [x.tgz]}
    - {name: web, version: v1.5.0, urls: [web-1.5.0.tgz], removed: true, digest: abc, created: "2026-01-02T03:04:05.5+02:00"}
    - {name: web, version: 2.1.0, urls: [web-2.1.0.tgz]}
  empty: []
  nothing:
"#;

fn fixture(name: &str) -> Index {
    Index::load(format!("{FIXTURES}/{name}")).expect("fixture loads")
}

fn versions(index: &Index, name: &str) -> Vec<String> {
    index.entries[name]
        .iter()
        .map(|v| v.metadata.version.clone())
        .collect()
}

#[test]
fn real_yaml_and_json_indexes_load_to_the_same_data() {
    let yaml = fixture("index.yaml");
    let json = fixture("index.json");
    let other = &yaml.entries["other"][0];

    assert_eq!(yaml.api_version, "v1");
    assert_eq!(versions(&yaml, "demo"), ["0.3.0-rc.1", "0.2.0", "0.1.0"]);
    assert_eq!(yaml.entries.keys().collect::<Vec<_>>(), ["demo", "other"]);
    assert_eq!(
        other.metadata.maintainers[0]
            .as_ref()
            .expect("maintainer")
            .email,
        "ada@example.com"
    );
    assert_eq!(other.metadata.keywords, ["demo", "metadata"]);
    assert_eq!(
        other.metadata.dependencies[0]
            .as_ref()
            .expect("dependency")
            .repository,
        "https://charts.example.com/common"
    );
    assert_eq!(other.metadata.annotations["category"], "Demo");
    assert_eq!(other.metadata.kube_version, ">=1.25.0-0");
    assert!(other.metadata.deprecated);
    assert_eq!(
        other.urls,
        ["https://charts.example.com/stable/other-1.0.0.tgz"]
    );
    assert_eq!(other.digest.len(), 64);
    assert!(other.created.is_some());
    assert!(yaml.generated.is_some());
    assert_eq!(versions(&json, "demo"), versions(&yaml, "demo"));
    assert_eq!(json.entries["other"][0].digest, other.digest);
    assert_eq!(json.entries["other"][0].metadata, other.metadata);
}

#[test]
fn loading_sorts_newest_first_and_drops_null_versions() {
    let index = Index::parse(UNSORTED).expect("parses");
    let web = &index.entries["web"];

    assert_eq!(
        versions(&index, "web"),
        ["2.1.0", "2.0.0-rc.1", "v1.5.0", "1.0.0", "not-semver"]
    );
    assert!(web[2].removed);
    assert_eq!(web[2].digest, "abc");
    assert!(web[2].created.is_some());
    assert_eq!(index.entries["empty"].len(), 0);
    assert_eq!(index.entries["nothing"].len(), 0);
    assert_eq!(index.public_keys, ["key-1"]);
    assert_eq!(index.annotations["a"], "b");
}

#[test]
fn get_picks_exact_then_constraint_and_skips_prereleases() {
    let index = Index::parse(UNSORTED).expect("parses");
    let table = [
        ("web", "", "2.1.0"),
        ("web", "1.0.0", "1.0.0"),
        ("web", "v1.5.0", "v1.5.0"),
        ("web", "2.0.0-rc.1", "2.0.0-rc.1"),
        ("web", "^1", "v1.5.0"),
        ("web", "<2.1.0", "v1.5.0"),
        ("web", ">=1.0.0 <1.5.0", "1.0.0"),
        ("web", ">=1.0.0, <1.5.0", "1.0.0"),
        ("web", "^9 || 2.1.x", "2.1.0"),
        ("web", "1", "v1.5.0"),
    ];

    for (name, version, expected) in table {
        let found = index.get(name, version).expect("found");

        assert_eq!(found.metadata.version, expected, "{name} {version}");
    }

    assert!(matches!(
        index.get("web", "not-semver"),
        Err(Error::InvalidConstraint { .. })
    ));
    assert!(index.has("web", "1.0.0"));
    assert!(!index.has("web", "9.9.9"));
}

#[test]
fn get_and_load_report_precise_errors() {
    let index = Index::parse(UNSORTED).expect("parses");

    assert!(matches!(index.get("nope", ""), Err(Error::NoChartName(n)) if n == "nope"));
    assert!(matches!(
        index.get("empty", ""),
        Err(Error::NoChartVersion { .. })
    ));
    assert!(
        matches!(index.get("web", "^9"), Err(Error::NoChartVersion { version, .. }) if version == "^9")
    );
    assert!(matches!(
        index.get("web", "x y"),
        Err(Error::InvalidConstraint { .. })
    ));
    assert!(matches!(Index::parse(""), Err(Error::Empty)));
    assert!(matches!(
        Index::parse("entries: {}"),
        Err(Error::NoApiVersion)
    ));
    assert!(matches!(
        Index::parse("apiVersion: [1"),
        Err(Error::Yaml(_))
    ));
    assert!(matches!(
        Index::load(format!("{FIXTURES}/missing.yaml")),
        Err(Error::Io(_))
    ));
}
