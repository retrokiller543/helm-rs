use super::*;

macro_rules! chart_path_rows {
    ($command:ty) => {
        [
            ("none", (|_| {}) as fn(&mut $command), &[] as &[&str]),
            (
                "version",
                |c| c.chart_path.version = Some("^2.0.0".into()),
                &["--version", "^2.0.0"],
            ),
            ("verify", |c| c.chart_path.verify = true, &["--verify"]),
            (
                "keyring",
                |c| c.chart_path.keyring = Some(PathBuf::from("/k.gpg")),
                &["--keyring", "/k.gpg"],
            ),
            (
                "repo",
                |c| c.chart_path.repo = Some("https://charts.example".into()),
                &["--repo", "https://charts.example"],
            ),
            (
                "username",
                |c| c.chart_path.username = Some("alice".into()),
                &["--username", "alice"],
            ),
            (
                "cert-file",
                |c| c.chart_path.cert_file = Some(PathBuf::from("/c.pem")),
                &["--cert-file", "/c.pem"],
            ),
            (
                "key-file",
                |c| c.chart_path.key_file = Some(PathBuf::from("/k.pem")),
                &["--key-file", "/k.pem"],
            ),
            (
                "ca-file",
                |c| c.chart_path.ca_file = Some(PathBuf::from("/ca.pem")),
                &["--ca-file", "/ca.pem"],
            ),
            (
                "insecure-skip-tls-verify",
                |c| c.chart_path.insecure_skip_tls_verify = true,
                &["--insecure-skip-tls-verify"],
            ),
            (
                "plain-http",
                |c| c.chart_path.plain_http = true,
                &["--plain-http"],
            ),
            (
                "pass-credentials",
                |c| c.chart_path.pass_credentials = true,
                &["--pass-credentials"],
            ),
            (
                "values",
                |c| c.values = Values::new().file("v.yaml").set("a", "b"),
                &["-f", "v.yaml", "--set", "a=b"],
            ),
        ]
    };
}

pub(in crate::cli) use chart_path_rows;

/// Rows for the flags `install` and `upgrade` have in common.
macro_rules! shared_rows {
    ($command:ty) => {
        [
            (
                "create-namespace",
                (|c| c.create_namespace = true) as fn(&mut $command),
                &["--create-namespace"] as &[&str],
            ),
            (
                "dependency-update",
                |c| c.dependency_update = true,
                &["--dependency-update"],
            ),
            (
                "description",
                |c| c.description = Some("two words".into()),
                &["--description", "two words"],
            ),
            ("devel", |c| c.devel = true, &["--devel"]),
            (
                "disable-openapi-validation",
                |c| c.disable_openapi_validation = true,
                &["--disable-openapi-validation"],
            ),
            (
                "dry-run none",
                |c| c.dry_run = Some(DryRun::None),
                &["--dry-run=none"],
            ),
            (
                "dry-run client",
                |c| c.dry_run = Some(DryRun::Client),
                &["--dry-run=client"],
            ),
            (
                "dry-run server",
                |c| c.dry_run = Some(DryRun::Server),
                &["--dry-run=server"],
            ),
            ("enable-dns", |c| c.enable_dns = true, &["--enable-dns"]),
            (
                "force-replace",
                |c| c.force = Some(Force::Replace),
                &["--force-replace"],
            ),
            (
                "force-conflicts",
                |c| c.force = Some(Force::Conflicts),
                &["--force-conflicts"],
            ),
            ("hide-notes", |c| c.hide_notes = true, &["--hide-notes"]),
            ("hide-secret", |c| c.hide_secret = true, &["--hide-secret"]),
            (
                "labels",
                |c| c.labels = labels(&[("a", "1"), ("b", "null")]),
                &["--labels", "a=1", "--labels", "b=null"],
            ),
            ("no-hooks", |c| c.no_hooks = true, &["--no-hooks"]),
            (
                "post-renderer",
                |c| {
                    c.post_renderer = Some("kustomize".into());
                    c.post_renderer_args = vec!["--flag".into(), "x".into()];
                },
                &[
                    "--post-renderer",
                    "kustomize",
                    "--post-renderer-args",
                    "--flag",
                    "--post-renderer-args",
                    "x",
                ],
            ),
            (
                "render-subchart-notes",
                |c| c.render_subchart_notes = true,
                &["--render-subchart-notes"],
            ),
            (
                "rollback-on-failure",
                |c| c.rollback_on_failure = true,
                &["--rollback-on-failure"],
            ),
            ("skip-crds", |c| c.skip_crds = true, &["--skip-crds"]),
            (
                "skip-schema-validation",
                |c| c.skip_schema_validation = true,
                &["--skip-schema-validation"],
            ),
            (
                "take-ownership",
                |c| c.take_ownership = true,
                &["--take-ownership"],
            ),
            (
                "timeout",
                |c| c.timeout = Some(Duration::from_secs(300)),
                &["--timeout", "300s"],
            ),
            (
                "wait watcher",
                |c| c.wait = Some(WaitStrategy::Watcher),
                &["--wait=watcher"],
            ),
            (
                "wait hookOnly",
                |c| c.wait = Some(WaitStrategy::HookOnly),
                &["--wait=hookOnly"],
            ),
            (
                "wait legacy",
                |c| c.wait = Some(WaitStrategy::Legacy),
                &["--wait=legacy"],
            ),
            (
                "wait-for-jobs",
                |c| c.wait_for_jobs = true,
                &["--wait-for-jobs"],
            ),
        ]
    };
}

#[test]
fn install_flags_map_to_argv() {
    let mut table = Vec::from(chart_path_rows!(Install));

    table.extend(shared_rows!(Install));
    table.extend::<[FlagRow<Install>; 4]>([
        ("replace", |c| c.replace = true, &["--replace"]),
        (
            "server-side on",
            |c| c.server_side = Some(true),
            &["--server-side=true"],
        ),
        (
            "server-side off",
            |c| c.server_side = Some(false),
            &["--server-side=false"],
        ),
        (
            "combined",
            |c| {
                c.chart_path.version = Some("1.0.0".into());
                c.create_namespace = true;
                c.wait = Some(WaitStrategy::Watcher);
                c.timeout = Some(Duration::from_millis(1500));
            },
            &[
                "--version",
                "1.0.0",
                "--create-namespace",
                "--timeout",
                "1500ms",
                "--wait=watcher",
            ],
        ),
    ]);

    check_flags(
        &install(),
        &["install", "web", "repo/web"],
        &["-o", "json"],
        &table,
    );
}

#[test]
fn install_names_and_chart_references_map_to_argv() {
    let table = [
        (
            Install::new(ReleaseName::Generated, ChartRef::Path("./chart".into())),
            vec!["install", "./chart", "--generate-name", "-o", "json"],
        ),
        (
            Install::new(
                ReleaseName::Template("app-{{randNumeric 4}}".into()),
                ChartRef::Oci("oci://r.example/web".into()),
            ),
            vec![
                "install",
                "oci://r.example/web",
                "--name-template",
                "app-{{randNumeric 4}}",
                "-o",
                "json",
            ],
        ),
        (
            Install::new(
                ReleaseName::Named("w".into()),
                ChartRef::Url("https://x.example/web-1.0.0.tgz".into()),
            ),
            vec![
                "install",
                "w",
                "https://x.example/web-1.0.0.tgz",
                "-o",
                "json",
            ],
        ),
    ];

    for (command, expected) in table {
        assert_eq!(argv(&command), expected);
    }
}

#[test]
fn upgrade_flags_map_to_argv() {
    let mut table = Vec::from(chart_path_rows!(Upgrade));

    table.extend(shared_rows!(Upgrade));
    table.extend::<[FlagRow<Upgrade>; 10]>([
        (
            "cleanup-on-fail",
            |c| c.cleanup_on_fail = true,
            &["--cleanup-on-fail"],
        ),
        (
            "history-max",
            |c| c.history_max = Some(0),
            &["--history-max", "0"],
        ),
        ("install", |c| c.install = true, &["--install"]),
        (
            "reset-values",
            |c| c.values_mode = Some(ValuesMode::Reset),
            &["--reset-values"],
        ),
        (
            "reuse-values",
            |c| c.values_mode = Some(ValuesMode::Reuse),
            &["--reuse-values"],
        ),
        (
            "reset-then-reuse-values",
            |c| c.values_mode = Some(ValuesMode::ResetThenReuse),
            &["--reset-then-reuse-values"],
        ),
        (
            "server-side auto",
            |c| c.server_side = Some(ServerSide::Auto),
            &["--server-side=auto"],
        ),
        (
            "server-side true",
            |c| c.server_side = Some(ServerSide::Enabled),
            &["--server-side=true"],
        ),
        (
            "server-side false",
            |c| c.server_side = Some(ServerSide::Disabled),
            &["--server-side=false"],
        ),
        (
            "install with create-namespace",
            |c| {
                c.install = true;
                c.create_namespace = true;
            },
            &["--create-namespace", "--install"],
        ),
    ]);

    check_flags(
        &upgrade(),
        &["upgrade", "web", "repo/web"],
        &["-o", "json"],
        &table,
    );
}
