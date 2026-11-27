use super::Secret;

#[test]
fn secrets_are_redacted_in_debug_and_exposed_on_request() {
    let secret = Secret::from("hunter2".to_owned());

    assert_eq!(format!("{secret:?}"), "Secret(<redacted>)");
    assert_eq!(secret.expose(), "hunter2");
}
