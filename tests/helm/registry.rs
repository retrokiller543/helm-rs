//! `registry` commands against the real `helm`, in an isolated home.

use std::collections::HashMap;
use std::fs;

use helm_rs::Error;
use helm_rs::command::{RegistryLogin, RegistryLogout};

use super::home::Home;
use super::server::{Server, basic};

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

#[tokio::test]
#[ignore = "needs helm 4"]
async fn login_sends_the_stdin_password_and_logout_removes_the_entry() {
    let server = Server::start(
        HashMap::from([("/v2/".to_owned(), b"{}".to_vec())]),
        Some(basic("robot", "hunter2")),
    );
    let home = Home::new();
    let helm = home.helm().await;
    let config = home.config().join("registry/config.json");
    let login = |password: &str| RegistryLogin {
        username: Some("robot".into()),
        password: Some(password.into()),
        plain_http: true,
        ..RegistryLogin::new(&server.host)
    };

    assert!(matches!(
        helm.run(login("wrong")).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("401")
    ));
    assert!(!config.exists());

    helm.run(login("hunter2")).await.expect("login");

    let stored = fs::read_to_string(&config).expect("config");

    assert!(stored.contains(&server.host), "{stored}");
    assert!(stored.contains("cm9ib3Q6aHVudGVyMg=="), "{stored}");
    assert!(
        server
            .authorizations("/v2/")
            .contains(&Some(basic("robot", "hunter2")))
    );

    helm.run(RegistryLogout::new(&server.host))
        .await
        .expect("logout");

    let stored = fs::read_to_string(&config).expect("config");

    assert!(!stored.contains(&server.host), "{stored}");
}
