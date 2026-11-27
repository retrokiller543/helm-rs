//! The release lifecycle against a real cluster: install, upgrade, rollback, uninstall in a
//! unique temporary namespace that is deleted afterwards.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use helm_rs::command::{
    ChartRef, GetValues, History, Install, List, ReleaseName, Rollback, Status, Uninstall, Upgrade,
};
use helm_rs::release::{Revision, Status as State};
use helm_rs::{Helm, Values};
use k8s_openapi::api::core::v1::Namespace;
use kube::api::{Api, DeleteParams};
use serde_json::json;

fn chart() -> ChartRef {
    ChartRef::Path(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/commands/release/chart"),
    )
}

async fn lifecycle(helm: &Helm<helm_rs::cli::Cli>) {
    let install = Install {
        create_namespace: true,
        ..Install::new(ReleaseName::Named("lifecycle".into()), chart())
    };
    let upgrade = Upgrade {
        values: Values::new().json(json!({"message": "changed"})),
        ..Upgrade::new("lifecycle", chart())
    };
    let installed = helm.run(install).await.expect("install");
    let upgraded = helm.run(upgrade).await.expect("upgrade");
    let values = helm.run(GetValues::new("lifecycle")).await.expect("values");

    assert_eq!(installed.version, Revision(1));
    assert_eq!(upgraded.version, Revision(2));
    assert_eq!(values["message"], "changed");

    helm.run(Rollback {
        revision: Some(Revision(1)),
        ..Rollback::new("lifecycle")
    })
    .await
    .expect("rollback");

    let history = helm.run(History::new("lifecycle")).await.expect("history");
    let status = helm.run(Status::new("lifecycle")).await.expect("status");

    assert_eq!(history.len(), 3);
    assert_eq!(history[2].rollback_revision, Revision(1));
    assert_eq!(status.info.expect("info").status, State::Deployed);

    helm.run(Uninstall {
        keep_history: true,
        ..Uninstall::new("lifecycle")
    })
    .await
    .expect("uninstall");

    let kept = helm
        .run(List {
            uninstalled: true,
            ..List::new()
        })
        .await
        .expect("list");

    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].status, State::Uninstalled);

    helm.run(Uninstall::new("lifecycle")).await.expect("purge");
}

#[tokio::test]
#[ignore = "needs a cluster"]
async fn install_upgrade_rollback_and_uninstall_in_a_temporary_namespace() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let namespace = format!("helm-rs-{nanos}");
    let helm = Helm::detect()
        .await
        .expect("helm 4 on PATH")
        .with_namespace(&namespace);
    let client = kube::Client::try_default().await.expect("cluster client");

    lifecycle(&helm).await;

    Api::<Namespace>::all(client)
        .delete(&namespace, &DeleteParams::default())
        .await
        .expect("namespace deleted");
}
