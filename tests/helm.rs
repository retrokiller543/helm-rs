//! Tests against the real `helm` binary (Helm 4); run with `--run-ignored only`.

use helm_rs::Helm;
use helm_rs::command::{Env, Version};

#[tokio::test]
#[ignore = "needs helm 4"]
async fn version_reports_helm_4() {
    let helm = Helm::detect().await.expect("helm 4 on PATH");
    let version = helm.run(Version).await.expect("version");

    assert!(version.version.major >= 4);
    assert_eq!(version.git_commit.len(), 40);
    assert!(version.go_version.starts_with("go"));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn env_lists_the_helm_settings_and_honours_options() {
    let helm = Helm::detect()
        .await
        .expect("helm 4 on PATH")
        .with_namespace("custom-ns");
    let env = helm.run(Env).await.expect("env");

    assert_eq!(env["HELM_NAMESPACE"], "custom-ns");
    assert!(env.contains_key("HELM_CACHE_HOME"));
    assert!(env.contains_key("HELM_BIN"));
}
