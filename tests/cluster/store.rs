//! Reads release records Helm wrote to a real cluster (the current kubeconfig context).
//!
//! The test writes its own records with the `helm` binary into a fresh namespace named
//! `helm-rs-store-<pid>-<nanos>` and deletes the namespace afterwards, also when an assertion fails.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use helm_rs::release::Status;
use helm_rs::release::store::{Driver, ReleaseStore};

const CHART: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/manifest/demo-chart"
);

/// A namespace for one test, deleted with its releases when dropped.
struct Namespace(String);

impl Namespace {
    fn create() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .subsec_nanos();
        let name = format!("helm-rs-store-{}-{nanos}", std::process::id());

        kubectl(&["create", "namespace", &name]);

        Self(name)
    }

    fn helm(&self, driver: &str, args: &[&str]) {
        let status = Command::new("helm")
            .args(args)
            .args(["--namespace", &self.0])
            .env("HELM_DRIVER", driver)
            .status()
            .expect("run helm");

        assert!(status.success(), "helm {args:?} failed");
    }
}

impl Drop for Namespace {
    fn drop(&mut self) {
        kubectl(&["delete", "namespace", &self.0, "--wait=false"]);
    }
}

fn kubectl(args: &[&str]) {
    let status = Command::new("kubectl")
        .args(args)
        .status()
        .expect("run kubectl");

    assert!(status.success(), "kubectl {args:?} failed");
}

#[tokio::test]
#[ignore = "needs a cluster"]
async fn reads_the_records_helm_wrote_with_both_drivers() {
    let namespace = Namespace::create();
    super::require_kind();

    let client = kube::Client::try_default().await.expect("cluster client");

    assert!(Path::new(CHART).is_dir(), "{CHART}");
    namespace.helm("secret", &["install", "demo", CHART]);
    namespace.helm(
        "secret",
        &["upgrade", "demo", CHART, "--set", "replicaCount=2"],
    );
    namespace.helm("configmap", &["install", "demo-cm", CHART]);

    let secrets = ReleaseStore::new(client.clone(), &namespace.0);
    let configmaps = ReleaseStore::new(client, &namespace.0).with_driver(Driver::ConfigMap);

    let history = secrets.history("demo").await.expect("history");
    let revisions: Vec<(u32, Status)> = history
        .iter()
        .map(|release| {
            (
                release.version.0,
                release.info.as_ref().expect("info").status.clone(),
            )
        })
        .collect();

    assert_eq!(revisions, [(1, Status::Superseded), (2, Status::Deployed)]);
    assert_eq!(history[1].config["replicaCount"], 2);

    let latest = secrets
        .get("demo", None)
        .await
        .expect("get")
        .expect("latest");
    let first = secrets
        .get("demo", Some(history[0].version))
        .await
        .expect("get v1")
        .expect("v1");
    let deployed = secrets.deployed("demo").await.expect("deployed");

    assert_eq!(latest, history[1]);
    assert_eq!(first, history[0]);
    assert_eq!(deployed.as_ref(), Some(&history[1]));
    assert_eq!(
        secrets.get("missing", None).await.expect("get missing"),
        None
    );

    let names = |releases: Vec<helm_rs::release::Release>| -> Vec<String> {
        releases.into_iter().map(|release| release.name).collect()
    };

    assert_eq!(names(secrets.list().await.expect("list secrets")), ["demo"]);
    assert_eq!(
        names(configmaps.list().await.expect("list configmaps")),
        ["demo-cm"]
    );
    assert_eq!(
        configmaps
            .deployed("demo-cm")
            .await
            .expect("deployed cm")
            .map(|release| release.version.0),
        Some(1)
    );
}
