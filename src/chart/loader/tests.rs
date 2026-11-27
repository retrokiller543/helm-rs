use std::io::Write;
use std::path::PathBuf;

use flate2::Compression;
use flate2::write::GzEncoder;

use super::{MAX_DECOMPRESSED_SIZE, load, load_archive_bytes};
use crate::chart::{Chart, Error};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/chart")
        .join(name)
}

/// Builds a gzipped tar whose entry names are written verbatim, so unsafe paths can be tested.
fn archive(entries: Entries) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());

    for (name, data) in entries {
        let mut header = tar::Header::new_gnu();

        header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append(&header, *data).expect("entry appended");
    }

    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());

    gz.write_all(&tar.into_inner().expect("tar finished"))
        .expect("gzip written");

    gz.finish().expect("gzip finished")
}

/// Archive entries: name and content.
type Entries<'a> = &'a [(&'a str, &'a [u8])];

const CHART_YAML: &[u8] = b"apiVersion: v2\nname: demo\nversion: 1.0.0\n";

fn names(files: &[crate::chart::File]) -> Vec<&str> {
    files.iter().map(|f| f.name.as_str()).collect()
}

#[test]
fn directory_and_archive_load_the_same_chart() {
    let dir = Chart::load(fixture("basic")).expect("directory loads");
    let tgz = Chart::load(fixture("basic-0.1.0.tgz")).expect("archive loads");

    assert_eq!(dir.name(), "basic");
    assert_eq!(dir.metadata, tgz.metadata);
    assert_eq!(dir.metadata.version, "0.1.0");
    assert_eq!(dir.metadata.app_version, "1.16.0");
    assert_eq!(dir.values, tgz.values);
    assert_eq!(dir.default_values()["replicaCount"], 1);
    assert_eq!(dir.default_values()["image"]["repository"], "nginx");
    assert!(
        dir.values_raw
            .as_deref()
            .expect("raw values")
            .starts_with(b"# Default values")
    );
    assert_eq!(names(&dir.templates), names(&tgz.templates));
    assert!(names(&dir.templates).contains(&"templates/NOTES.txt"));
    assert!(names(&dir.templates).contains(&"templates/_helpers.tpl"));
    assert!(names(&dir.templates).contains(&"templates/tests/test-connection.yaml"));
    assert_eq!(names(&dir.files), names(&tgz.files));
    assert!(names(&dir.files).contains(&".helmignore"));
    assert!(!names(&dir.files).contains(&"Chart.yaml"));
    assert_eq!(tgz.dependencies, Vec::<Chart>::new());
}

#[test]
fn subcharts_load_from_directories_and_nested_archives() {
    for source in ["parent", "parent-1.0.0.tgz"] {
        let parent = Chart::load(fixture(source)).expect("parent loads");
        let subs: Vec<&str> = parent.dependencies.iter().map(Chart::name).collect();

        assert_eq!(subs, ["child", "dirsub"], "source {source}");
        assert_eq!(parent.dependencies[0].default_values()["replicas"], 2);
        assert_eq!(parent.dependencies[1].default_values()["x"], true);
        assert_eq!(parent.metadata.dependencies.len(), 2);
        assert_eq!(
            parent.metadata.maintainers[0]
                .as_ref()
                .expect("maintainer")
                .name,
            "Jane"
        );
        assert_eq!(parent.metadata.keywords, ["demo", "sub charts"]);
        assert_eq!(parent.metadata.kube_version, ">=1.25.0-0");
        assert_eq!(parent.metadata.annotations["example.com/note"], "a < b & c");
        assert_eq!(parent.lock.as_ref().expect("lock").dependencies.len(), 2);
        assert_eq!(parent.default_values()["global"]["region"], "eu");
        assert!(names(&parent.files).contains(&"README.md"));
    }
}

#[test]
fn dependency_fields_decode() {
    let parent = Chart::load(fixture("parent")).expect("parent loads");
    let first = parent.metadata.dependencies[0]
        .as_ref()
        .expect("dependency");
    let second = parent.metadata.dependencies[1]
        .as_ref()
        .expect("dependency");

    assert_eq!(first.name, "child");
    assert_eq!(first.version, "~0.2.0");
    assert_eq!(first.repository, "file://../child");
    assert_eq!(first.condition, "child.enabled");
    assert_eq!(first.import_values, [serde_json::json!("replicas")]);
    assert_eq!(second.alias, "kid");
}

#[test]
fn library_and_legacy_charts_load() {
    let lib = Chart::load(fixture("lib-0.1.0.tgz")).expect("library loads");
    let legacy = Chart::load(fixture("legacy")).expect("legacy loads");
    let legacy_tgz = Chart::load(fixture("legacy-0.3.0.tgz")).expect("legacy archive loads");

    assert_eq!(lib.metadata.chart_type, "library");
    assert_eq!(legacy.metadata.api_version, "v1");
    assert_eq!(legacy.metadata.dependencies.len(), 1);
    assert_eq!(legacy.dependencies[0].name(), "child");
    assert!(names(&legacy.files).contains(&"requirements.yaml"));
    assert!(names(&legacy.files).contains(&"requirements.lock"));
    assert!(legacy.lock.is_some());
    assert_eq!(names(&legacy.files), names(&legacy_tgz.files));
}

#[test]
fn requirements_yaml_of_a_v2_chart_sets_dependencies_but_is_not_kept() {
    let bytes = archive(&[
        ("demo/Chart.yaml", CHART_YAML),
        (
            "demo/requirements.yaml",
            b"dependencies:\n- name: a\n  repository: ''\n",
        ),
    ]);
    let chart = load_archive_bytes(&bytes, MAX_DECOMPRESSED_SIZE).expect("loads");

    assert_eq!(chart.metadata.dependencies.len(), 1);
    assert_eq!(chart.files, vec![]);
}

#[test]
fn v3_charts_load_and_ignore_requirements() {
    let bytes = archive(&[
        (
            "demo/Chart.yaml",
            b"apiVersion: v3\nname: demo\nversion: 1.0.0\n",
        ),
        ("demo/requirements.yaml", b"dependencies:\n- name: a\n"),
    ]);
    let chart = load_archive_bytes(&bytes, MAX_DECOMPRESSED_SIZE).expect("loads");

    assert_eq!(chart.metadata.api_version, "v3");
    assert_eq!(chart.metadata.dependencies, vec![]);
    assert_eq!(names(&chart.files), ["requirements.yaml"]);
}

#[test]
fn missing_api_version_defaults_to_v1() {
    let bytes = archive(&[("demo/Chart.yaml", b"name: demo\nversion: 1.0.0\n")]);

    assert_eq!(
        load_archive_bytes(&bytes, 1 << 20)
            .expect("loads")
            .metadata
            .api_version,
        "v1"
    );
}

#[test]
fn unsafe_archives_are_rejected() {
    let cases: &[(Entries, &str)] = &[
        (
            &[("demo/Chart.yaml", CHART_YAML), ("demo//etc/passwd", b"x")],
            "chart illegally contains absolute paths",
        ),
        (
            &[("demo/Chart.yaml", CHART_YAML), ("demo/../evil", b"x")],
            "chart illegally references parent directory",
        ),
        (
            &[("demo/Chart.yaml", CHART_YAML), ("demo/a/../../evil", b"x")],
            "chart illegally references parent directory",
        ),
        (
            &[("demo/Chart.yaml", CHART_YAML), ("stray", b"x")],
            "chart illegally contains content outside the base directory: \"stray\"",
        ),
        (
            &[("demo/Chart.yaml", CHART_YAML), ("demo/c:/evil", b"x")],
            "chart contains illegally named files",
        ),
        (
            &[("Chart.yaml/x", b"x"), ("demo/Chart.yaml", CHART_YAML)],
            "chart yaml not in base directory",
        ),
        (
            &[("demo\\Chart.yaml", CHART_YAML), ("demo\\..\\evil", b"x")],
            "chart illegally references parent directory",
        ),
    ];

    for (entries, message) in cases {
        let error =
            load_archive_bytes(&archive(entries), MAX_DECOMPRESSED_SIZE).expect_err("rejected");

        assert!(
            matches!(&error, Error::Archive(m) if m == message),
            "got {error} want {message}"
        );
    }
}

#[test]
fn archive_size_limit_counts_all_files_and_the_boundary() {
    let bytes = archive(&[("demo/Chart.yaml", CHART_YAML), ("demo/a", &[0; 100])]);
    let total = i64::try_from(CHART_YAML.len()).expect("small") + 100;

    assert!(load_archive_bytes(&bytes, total + 1).is_ok());
    for limit in [total, total - 1, 100, 10] {
        let error = load_archive_bytes(&bytes, limit).expect_err("too large");

        assert!(
            matches!(error, Error::TooLarge { limit: l } if l == limit),
            "limit {limit}"
        );
    }
}

#[test]
fn malformed_archives_are_rejected() {
    let dir = tempfile::tempdir().expect("tempdir");
    let text = dir.path().join("values.yaml");
    let other = dir.path().join("chart.bin");

    std::fs::write(&text, "a: 1\n").expect("written");
    std::fs::write(&other, [0_u8, 1, 2]).expect("written");

    assert!(matches!(
        load(&text, 1 << 20).expect_err("yaml"),
        Error::NotAnArchive(m) if m.ends_with("seems to be a YAML file, but expected a gzipped archive")
    ));
    assert!(matches!(
        load(&other, 1 << 20).expect_err("binary"),
        Error::NotAnArchive(m) if m.ends_with("does not appear to be a gzipped archive; got 'application/octet-stream'")
    ));
    assert!(matches!(
        load_archive_bytes(&archive(&[]), 1 << 20),
        Err(Error::EmptyArchive)
    ));
    assert!(matches!(
        load_archive_bytes(&archive(&[("demo/README", b"x")]), 1 << 20),
        Err(Error::Archive(m)) if m.contains("no Chart.yaml")
    ));
}

#[test]
fn chart_yaml_errors() {
    let cases: &[(&[u8], &str)] = &[
        (
            b"apiVersion: v9\nname: demo\nversion: \"1\"\n",
            "unsupported chart version",
        ),
        (
            b"apiVersion: v2\nname: demo\nversion: 1.0\nappVersion: 1.5\n",
            "cannot load Chart.yaml: error unmarshaling JSON",
        ),
        (
            b"apiVersion: v2\nname: demo\n",
            "validation: chart.metadata.version is required",
        ),
        (
            b"apiVersion: v2\nname: demo\nversion: \"1\"\nmaintainers:\n- ~\n",
            "validation: maintainers must not contain empty or null nodes",
        ),
        (b"apiVersion: v2\nname: [", "cannot load Chart.yaml:"),
    ];

    for (yaml, message) in cases {
        let error = load_archive_bytes(&archive(&[("demo/Chart.yaml", yaml)]), 1 << 20)
            .expect_err("rejected");

        assert!(
            error.to_string().starts_with(message),
            "got {error} want {message}"
        );
    }
}

#[test]
fn bom_is_dropped_and_null_lists_are_empty() {
    let mut yaml = b"\xef\xbb\xbf".to_vec();

    yaml.extend_from_slice(
        b"apiVersion: v2\nname: demo\nversion: \"1\"\nkeywords:\nmaintainers:\n",
    );

    let bytes = archive(&[
        ("demo/Chart.yaml", &yaml),
        ("demo/values.yaml", b"\xef\xbb\xbfa: yes\n---\nb: 0777\n"),
    ]);
    let chart = load_archive_bytes(&bytes, 1 << 20).expect("loads");

    assert_eq!(chart.metadata.keywords, Vec::<String>::new());
    assert_eq!(chart.values, serde_json::json!({"a": true, "b": 511}));
    assert_eq!(
        chart.values_raw.as_deref(),
        Some(&b"a: yes\n---\nb: 0777\n"[..])
    );
}

#[test]
fn subchart_loading_rules() {
    let tgz = archive(&[(
        "sub/Chart.yaml",
        b"apiVersion: v2\nname: sub\nversion: \"1\"\n",
    )]);
    let bytes = archive(&[
        ("demo/Chart.yaml", CHART_YAML),
        ("demo/charts/sub-1.tgz", &tgz),
        ("demo/charts/_hidden/Chart.yaml", b"junk: ["),
        ("demo/charts/.dot/Chart.yaml", b"junk: ["),
        ("demo/charts/sub-1.tgz.prov", b"sig"),
    ]);
    let chart = load_archive_bytes(&bytes, 1 << 20).expect("loads");

    assert_eq!(chart.dependencies.len(), 1);
    assert_eq!(chart.dependencies[0].name(), "sub");
    assert_eq!(names(&chart.files), ["charts/sub-1.tgz.prov"]);

    let broken = archive(&[
        ("demo/Chart.yaml", CHART_YAML),
        ("demo/charts/README", b"x"),
    ]);
    let error = load_archive_bytes(&broken, 1 << 20).expect_err("rejected");

    assert_eq!(
        error.to_string(),
        "error unpacking subchart README in demo: Chart.yaml file is missing"
    );
}

#[test]
fn directory_loading_honours_helmignore_defaults_and_sorts() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    let files = [
        ("Chart.yaml", "apiVersion: v2\nname: demo\nversion: 1.0.0\n"),
        (".helmignore", "*.bak\ndocs/\n/rootonly\n"),
        ("rootonly", "x"),
        ("sub/rootonly", "x"),
        ("a.bak", "x"),
        ("docs/guide.md", "x"),
        ("README.md", "x"),
        ("templates/.hidden.yaml", "x"),
        ("templates/b.yaml", "x"),
        ("templates/a.yaml", "x"),
    ];

    for (name, content) in files {
        let path = root.join(name);

        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(path, content).expect("written");
    }

    let chart = Chart::load(root).expect("loads");

    assert_eq!(
        names(&chart.templates),
        ["templates/a.yaml", "templates/b.yaml"]
    );
    assert_eq!(
        names(&chart.files),
        [".helmignore", "README.md", "sub/rootonly"]
    );
}

#[test]
fn directory_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    assert!(matches!(
        Chart::load(root).expect_err("no chart"),
        Error::NoChart { .. }
    ));
    assert!(matches!(
        Chart::load(root.join("missing")).expect_err("missing"),
        Error::Io { .. }
    ));

    std::fs::write(root.join("Chart.yaml"), CHART_YAML).expect("written");
    std::fs::write(root.join(".helmignore"), "a/**/b\n").expect("written");

    assert!(matches!(
        Chart::load(root).expect_err("bad ignore"),
        Error::Ignore(_)
    ));

    std::fs::write(root.join(".helmignore"), "").expect("written");
    std::fs::write(root.join("big"), [0_u8; 64]).expect("written");

    assert!(matches!(
        load(root, 100).expect_err("too large"),
        Error::Archive(m) if m == "error reading big: chart exceeds maximum decompressed size of 100 bytes"
    ));
}

#[cfg(unix)]
#[test]
fn symlinks_are_followed_but_a_cycle_is_an_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    std::fs::write(root.join("Chart.yaml"), CHART_YAML).expect("written");
    std::fs::create_dir_all(root.join("docs")).expect("dirs");
    std::fs::write(root.join("docs/guide.md"), "x").expect("written");
    std::os::unix::fs::symlink("docs", root.join("alias")).expect("symlink");

    let chart = Chart::load(root).expect("a symlink to a sibling directory loads");

    assert_eq!(names(&chart.files), ["alias/guide.md", "docs/guide.md"]);

    std::os::unix::fs::symlink("..", root.join("docs/up")).expect("symlink");

    assert!(matches!(
        Chart::load(root).expect_err("cycle"),
        Error::SymlinkCycle { path } if path.ends_with("up")
    ));
}

#[cfg(unix)]
#[test]
fn irregular_files_are_rejected() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    std::fs::write(root.join("Chart.yaml"), CHART_YAML).expect("written");

    let _socket = std::os::unix::net::UnixListener::bind(root.join("sock")).expect("socket");
    let error = Chart::load(root).expect_err("irregular");

    assert!(
        matches!(&error, Error::Archive(m) if m.contains("cannot load irregular file") && m.contains("sock")),
        "{error}"
    );
}
