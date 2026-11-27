use crate::command::{Env, Version};
use crate::error::Error;
use crate::helm::Helm;
use crate::mock::Mock;

#[tokio::test]
async fn handlers_answer_and_calls_are_recorded_in_order() {
    let mock = Mock::new().on::<Env>(|options, _| {
        Ok([(
            "HELM_NAMESPACE".to_owned(),
            options.namespace.clone().unwrap_or_default(),
        )]
        .into())
    });
    let helm = Helm::new(mock).with_namespace("a");

    let first = helm.run(Env).await.expect("env");
    let second = helm.with_namespace("b").run(Env).await.expect("env in b");

    assert_eq!(first["HELM_NAMESPACE"], "a");
    assert_eq!(second["HELM_NAMESPACE"], "b");
    assert_eq!(helm.backend().calls::<Env>(), vec![Env, Env]);
    assert_eq!(helm.backend().calls::<Version>().len(), 0);
}

#[tokio::test]
async fn handler_errors_pass_through_and_unhandled_commands_are_unsupported() {
    let mock = Mock::new().on::<Env>(|_, _| Err(Error::ReleaseNotFound("x".into())));
    let helm = Helm::new(mock);

    assert!(matches!(
        helm.run(Env).await,
        Err(Error::ReleaseNotFound(_))
    ));
    assert!(matches!(
        helm.run(Version).await,
        Err(Error::Unsupported(name)) if name.ends_with("Version")
    ));
    assert_eq!(helm.backend().calls::<Version>(), vec![Version]);
}
