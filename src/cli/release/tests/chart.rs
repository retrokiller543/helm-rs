use super::*;
use crate::cli::release::go_duration;

#[test]
fn values_files_and_sets_follow_the_chart_flags() {
    let mut command = install();

    command.chart_path.version = Some("1".into());
    command.values = Values::new().file("a.yaml").set_string("k", "v");

    assert_eq!(
        argv(&command),
        [
            "install",
            "web",
            "repo/web",
            "--version",
            "1",
            "-f",
            "a.yaml",
            "--set-string",
            "k=v",
            "-o",
            "json"
        ]
    );
}

#[test]
fn in_memory_values_reach_helm_through_a_private_file() {
    let mut command = install();

    command.values = Values::new().json(json!({"password": "s3cret"}));

    let inv = built(&command);
    let args = argv(&command);
    let path = inv
        .args
        .iter()
        .skip_while(|arg| *arg != "-f")
        .nth(1)
        .expect("a -f file");

    assert!(!args.join(" ").contains("s3cret"));
    assert_eq!(
        fs::read_to_string(path).expect("values file"),
        r#"{"password":"s3cret"}"#
    );
}

#[test]
fn an_oci_password_goes_to_a_private_registry_config_and_never_to_argv() {
    let mut command = Install::new(
        ReleaseName::Named("web".into()),
        ChartRef::Oci("oci://registry.example:5000/charts/web".into()),
    );

    command.chart_path = ChartPathOptions {
        username: Some("alice".into()),
        password: Some("s3cret".into()),
        version: Some("1.2.3".into()),
        ..ChartPathOptions::default()
    };

    let inv = built(&command);
    let args: Vec<String> = inv
        .args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let at = args
        .iter()
        .position(|arg| arg == "--registry-config")
        .expect("registry config");
    let config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&args[at + 1]).expect("config")).expect("json");

    assert!(
        !args
            .iter()
            .any(|arg| arg.contains("s3cret") || arg == "--password" || arg == "--username")
    );
    assert_eq!(
        config,
        json!({"auths": {"registry.example:5000": {"auth": "YWxpY2U6czNjcmV0"}}})
    );
    assert!(args.contains(&"1.2.3".to_owned()));
}

#[test]
fn passwords_helm_only_takes_on_argv_are_refused() {
    let with = |chart: ChartRef, username: Option<&str>| {
        let mut command = install();
        let mut options = ChartPathOptions::default();

        command.chart = chart;
        options.password = Some("s3cret".into());
        options.username = username.map(Into::into);
        command.chart_path = options;

        let mut inv = Invocation::default();

        command.build(&mut inv)
    };

    for (chart, username) in [
        (ChartRef::Repo("repo/web".into()), Some("alice")),
        (
            ChartRef::Url("https://x.example/web.tgz".into()),
            Some("alice"),
        ),
        (ChartRef::Oci("oci://r.example/web".into()), None),
    ] {
        let error = with(chart, username).expect_err("refused");

        assert!(matches!(error, Error::InvalidCommand(_)), "{error:?}");
        assert!(!error.to_string().contains("s3cret"));
    }
}

#[test]
fn go_durations_use_the_coarsest_exact_unit() {
    let table = [
        (Duration::from_secs(300), "300s"),
        (Duration::ZERO, "0s"),
        (Duration::from_millis(1500), "1500ms"),
        (Duration::from_nanos(1500), "1500ns"),
    ];

    for (duration, text) in table {
        assert_eq!(go_duration(duration), text);
    }
}
