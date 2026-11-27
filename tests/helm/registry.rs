//! `registry` commands against the real `helm`, in an isolated home.

use helm_rs::Error;
use helm_rs::command::{RegistryLogin, RegistryLogout};

use super::home::Home;

#[tokio::test]
#[ignore = "needs helm 4"]
async fn login_to_an_unreachable_registry_fails_without_leaking_the_password() {
    let home = Home::new();
    let helm = home.helm().await;
    let login = RegistryLogin {
        username: Some("robot".into()),
        password: Some("hunter2".into()),
        plain_http: true,
        ..RegistryLogin::new("127.0.0.1:1")
    };
    let error = helm.run(login).await.expect_err("unreachable");

    assert!(matches!(error, Error::Backend { .. }), "{error:?}");
    assert!(!error.to_string().contains("hunter2"));
    assert!(!home.config().join("registry/config.json").exists());
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn logout_of_a_registry_without_credentials_is_accepted() {
    let home = Home::new();
    let helm = home.helm().await;
    let outcome = helm.run(RegistryLogout::new("127.0.0.1:1")).await;

    assert!(outcome.is_ok(), "{outcome:?}");
}
