//! The release commands against the real `helm`, answered from the memory driver (no cluster).
//!
//! Helm 4.3.0 `pkg/cmd/root.go` calls `loadReleasesInMemory` when `HELM_DRIVER=memory`, and that
//! function (same file) replaces the kube client with
//! `&kubefake.PrintingKubeClient{Out: io.Discard}`, so install, upgrade, rollback, uninstall and
//! `test` never reach a cluster; they only touch the in-memory release store.

use std::path::PathBuf;

use helm_rs::cli::Cli;
use helm_rs::command::{
    ChartRef, DryRun, GetAll, GetHooks, GetManifest, GetMetadata, GetNotes, GetValues, History,
    Install, List, ReleaseName, Rollback, Status, Test, Uninstall, Upgrade,
};
use helm_rs::options::Driver;
use helm_rs::release::Revision;
use helm_rs::{Error, GlobalOptions, Helm};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/commands/release")
}

async fn helm(seed: &str) -> Helm<Cli> {
    let seed = fixtures().join(seed);

    Helm::detect()
        .await
        .expect("helm 4 on PATH")
        .with_options(GlobalOptions {
            namespace: Some("helm-rs-seed".into()),
            driver: Some(Driver::Memory),
            memory_driver_data: vec![seed],
            ..GlobalOptions::default()
        })
}

async fn seeded() -> Helm<Cli> {
    helm("seed.yaml").await
}

fn demo_chart() -> ChartRef {
    ChartRef::Path(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest/demo-chart"),
    )
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn read_commands_answer_from_the_seeded_store() {
    let helm = seeded().await;
    let list = helm.run(List::new()).await.expect("list");
    let history = helm.run(History::new("myrel")).await.expect("history");
    let status = helm.run(Status::new("myrel")).await.expect("status");
    let old = helm
        .run(Status {
            revision: Some(Revision(1)),
            ..Status::new("myrel")
        })
        .await
        .expect("status revision 1");
    let metadata = helm.run(GetMetadata::new("myrel")).await.expect("metadata");
    let values = helm.run(GetValues::new("myrel")).await.expect("values");
    let manifest = helm.run(GetManifest::new("myrel")).await.expect("manifest");
    let hooks = helm.run(GetHooks::new("myrel")).await.expect("hooks");
    let notes = helm.run(GetNotes::new("myrel")).await.expect("notes");
    let all = helm.run(GetAll::new("myrel")).await.expect("get all");

    assert_eq!(list.len(), 2);
    assert_eq!(history.len(), 2);
    assert_eq!(status.version, Revision(2));
    assert_eq!(old.version, Revision(1));
    assert_eq!(metadata.revision, Revision(2));
    assert_eq!(values["message"], "updated");
    assert_ne!(manifest.objects.len(), 0);
    assert_eq!(hooks.len(), 2);
    assert_eq!(notes, "message is updated\n");
    assert!(all.starts_with("NAME: myrel"));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn dry_run_install_upgrade_rollback_and_uninstall_work_without_a_cluster() {
    let helm = seeded().await;
    let fresh = Install {
        dry_run: Some(DryRun::Client),
        ..Install::new(ReleaseName::Named("fresh".into()), demo_chart())
    };
    let upgrade = Upgrade {
        dry_run: Some(DryRun::Client),
        install: true,
        ..Upgrade::new("fresh", demo_chart())
    };
    let installed = helm.run(fresh).await.expect("install");
    let upgraded = helm.run(upgrade).await.expect("upgrade --install");

    assert_eq!(installed.name, "fresh");
    assert_eq!(upgraded.version, Revision(1));

    helm.run(Rollback {
        dry_run: Some(DryRun::Client),
        revision: Some(Revision(1)),
        ..Rollback::new("myrel")
    })
    .await
    .expect("rollback");
    helm.run(Uninstall {
        dry_run: true,
        ..Uninstall::new("myrel")
    })
    .await
    .expect("uninstall");
    helm.run(Test::new("myrel")).await.expect("test");
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn a_missing_release_is_classified_and_ignore_not_found_succeeds() {
    let helm = seeded().await;
    let missing = helm
        .run(Uninstall::new("nope"))
        .await
        .expect_err("not found");

    assert!(matches!(missing, Error::ReleaseNotFound(_)), "{missing:?}");
    assert!(matches!(
        helm.run(Status::new("nope")).await,
        Err(Error::ReleaseNotFound(_))
    ));
    helm.run(Uninstall {
        ignore_not_found: true,
        ..Uninstall::new("nope")
    })
    .await
    .expect("ignored");
}
