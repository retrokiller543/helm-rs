use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::{archive_digest, go_escape, hash_dependencies, hash_dependencies_v2};
use crate::chart::Chart;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/chart")
        .join(name)
}

/// The digest `helm repo index` wrote for the packaged chart (`basic-index.yaml`).
#[test]
fn archive_digest_matches_helm_repo_index() {
    let index = std::fs::read_to_string(fixture("basic-index.yaml")).expect("index fixture");
    let expected = index
        .lines()
        .find_map(|l| l.trim().strip_prefix("digest: "))
        .expect("digest line");

    assert_eq!(
        archive_digest(fixture("basic-0.1.0.tgz")).expect("digest"),
        expected
    );
}

#[test]
fn archive_digest_reports_missing_files() {
    assert!(archive_digest(fixture("nope.tgz")).is_err());
}

/// `Chart.lock` digests written by `helm dependency update` 4.3.0.
#[test]
fn lock_digest_matches_helm() {
    let parent = Chart::load(fixture("parent")).expect("parent loads");
    let lock = parent.lock.as_ref().expect("lock");

    assert_eq!(
        hash_dependencies(&parent.metadata.dependencies, &lock.dependencies),
        lock.digest
    );
    assert_eq!(parent.lock_is_stale(), Some(false));
}

#[test]
fn lock_digest_matches_helm_for_v1_requirements() {
    let legacy = Chart::load(fixture("legacy")).expect("legacy loads");
    let lock = legacy.lock.as_ref().expect("lock");

    assert_eq!(
        hash_dependencies(&legacy.metadata.dependencies, &lock.dependencies),
        lock.digest
    );
    assert_ne!(
        hash_dependencies_v2(&legacy.metadata.dependencies),
        lock.digest
    );
    assert_eq!(legacy.lock_is_stale(), Some(false));
}

#[test]
fn changed_dependencies_make_the_lock_stale() {
    let mut parent = Chart::load(fixture("parent")).expect("parent loads");

    parent.metadata.dependencies.pop();

    assert_eq!(parent.lock_is_stale(), Some(true));
    assert_eq!(Chart::default().lock_is_stale(), None);
}

#[test]
fn go_json_escapes_html_characters() {
    assert_eq!(
        go_escape("a<b>&c\u{2028}"),
        b"a\\u003cb\\u003e\\u0026c\\u2028"
    );
}

/// Copies a directory tree.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create dir");

    for entry in std::fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());

        if entry.file_type().expect("type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy");
        }
    }
}

/// Writes `content` to `path` under `root`, creating directories.
fn write(root: &Path, path: &str, content: &str) {
    let target = root.join(path);

    std::fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
    std::fs::write(target, content).expect("write");
}

/// The `parent` fixture (a directory and an archive subchart) plus a schema, a CRD and a
/// `.helmignore`, in a temporary directory.
fn chart_dir() -> TempDir {
    let dir = TempDir::new().expect("temp dir");

    copy_dir(&fixture("parent"), dir.path());
    write(dir.path(), "values.schema.json", "{\"type\": \"object\"}");
    write(
        dir.path(),
        "crds/crd.yaml",
        "kind: CustomResourceDefinition\n",
    );
    write(dir.path(), ".helmignore", "*.bak\n");

    dir
}

fn digest_of(dir: &TempDir) -> String {
    Chart::load(dir.path()).expect("chart loads").digest()
}

#[test]
fn content_digest_is_pinned() {
    let chart = Chart::load(fixture("basic")).expect("basic loads");

    assert_eq!(
        chart.digest(),
        "sha256:d38d9dd00ff9359220e81f6dae0d7f0295c57a539be56d2cae4cb9b95bc0fdb3"
    );
}

#[test]
fn directory_and_archive_digests_agree() {
    let dir = Chart::load(fixture("basic")).expect("directory loads");
    let archive = Chart::load(fixture("basic-0.1.0.tgz")).expect("archive loads");

    assert_eq!(dir.digest(), archive.digest());
}

#[test]
fn content_changes_change_the_digest() {
    let rows = [
        ("template byte", "templates/cm.yaml", "kind: Other\n"),
        ("values value", "values.yaml", "replicas: 99\n"),
        ("schema byte", "values.schema.json", "{\"type\": \"array\"}"),
        ("crd file", "crds/crd.yaml", "kind: Changed\n"),
        (
            "subchart template",
            "charts/dirsub/templates/cm.yaml",
            "x: 1\n",
        ),
        (
            "chart version",
            "Chart.yaml",
            "apiVersion: v2\nname: parent\nversion: 9.9.9\n",
        ),
    ];
    let base = digest_of(&chart_dir());

    for (what, path, content) in rows {
        let dir = chart_dir();

        write(dir.path(), path, content);

        assert_ne!(digest_of(&dir), base, "{what}");
    }
}

#[test]
fn irrelevant_changes_keep_the_digest() {
    let base = digest_of(&chart_dir());
    let dir = chart_dir();
    let values = std::fs::read_to_string(dir.path().join("values.yaml")).expect("values");

    write(
        dir.path(),
        "values.yaml",
        &format!("# a comment\n\n{values}\n\n"),
    );
    assert_eq!(digest_of(&dir), base, "values comments and whitespace");

    write(dir.path(), "junk.bak", "ignored");
    assert_eq!(digest_of(&dir), base, ".helmignore'd file");

    let template = std::fs::File::options()
        .write(true)
        .open(dir.path().join("templates/cm.yaml"))
        .expect("open");

    template
        .set_modified(std::time::SystemTime::UNIX_EPOCH)
        .expect("set mtime");
    assert_eq!(digest_of(&dir), base, "modification time");
}
