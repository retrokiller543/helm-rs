//! Reads Helm release records from a real cluster (the current kubeconfig context).

use helm_rs::release::store::{Driver, ReleaseStore};

const NAMESPACE: &str = "default";

#[tokio::test]
#[ignore = "needs a cluster"]
async fn lists_and_reads_releases_from_both_drivers() {
    let client = kube::Client::try_default().await.expect("cluster client");

    for driver in [Driver::Secret, Driver::ConfigMap] {
        let store = ReleaseStore::new(client.clone(), NAMESPACE).with_driver(driver);

        for release in store.list().await.expect("lists") {
            let history = store.history(&release.name).await.expect("history");
            let latest = store
                .get(&release.name, None)
                .await
                .expect("get")
                .expect("latest exists");

            assert_eq!(history.last(), Some(&latest));
            assert_eq!(
                store
                    .get(&release.name, Some(latest.version))
                    .await
                    .expect("get revision"),
                Some(latest)
            );
        }
    }
}
