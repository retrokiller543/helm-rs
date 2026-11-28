use std::path::PathBuf;

use super::{Color, Driver, GlobalOptions, Secret};

#[test]
fn secrets_are_redacted_in_debug_and_exposed_on_request() {
    let secret = Secret::from("hunter2".to_owned());

    assert_eq!(format!("{secret:?}"), "Secret(<redacted>)");
    assert_eq!(secret.expose(), "hunter2");
}

#[test]
fn the_builder_builds_what_the_literal_builds() {
    let built = GlobalOptions::builder()
        .kubeconfig("/kube/config")
        .namespace("prod")
        .kube_as_group(["a"])
        .add_kube_as_group("b")
        .kube_insecure_skip_tls_verify(true)
        .kube_token("token")
        .qps(5.0)
        .burst_limit(-1)
        .color(Color::Never)
        .config_home("/cfg")
        .driver(Driver::Memory)
        .driver_sql_connection_string("postgres://secret")
        .max_history(7)
        .memory_driver_data(["/one.yaml"])
        .memory_driver_file("/two.yaml")
        .maybe_kube_context(None::<String>)
        .build();
    let literal = GlobalOptions {
        kubeconfig: Some(PathBuf::from("/kube/config")),
        namespace: Some("prod".to_owned()),
        kube_as_group: vec!["a".to_owned(), "b".to_owned()],
        kube_insecure_skip_tls_verify: true,
        kube_token: Some(Secret::from("token")),
        qps: Some(5.0),
        burst_limit: Some(-1),
        color: Some(Color::Never),
        config_home: Some(PathBuf::from("/cfg")),
        driver: Some(Driver::Memory),
        driver_sql_connection_string: Some(Secret::from("postgres://secret")),
        max_history: Some(7),
        memory_driver_data: vec![PathBuf::from("/one.yaml"), PathBuf::from("/two.yaml")],
        ..GlobalOptions::default()
    };

    assert_eq!(built, literal);
    assert_eq!(GlobalOptions::builder().build(), GlobalOptions::default());
    assert_eq!(
        GlobalOptions::builder()
            .add_kube_as_group("a")
            .kube_as_group(["b", "c"])
            .build()
            .kube_as_group,
        ["b", "c"]
    );
}
