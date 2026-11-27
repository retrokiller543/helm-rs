use std::path::PathBuf;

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
