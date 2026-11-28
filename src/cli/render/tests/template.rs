use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use super::capture;
use crate::cli::CliCommand;
use crate::cli::release::tests::install::chart_path_rows;
use crate::cli::testing::{FlagRow, build_error, check, check_flags, invocation};
use crate::command::{
    ChartPathOptions, ChartRef, DryRun, Force, ReleaseName, Template, Templated, WaitStrategy,
};
use crate::error::Error;
use crate::values::Values;

fn template() -> Template {
    Template::new(ChartRef::Repo("repo/web".into()))
}

macro_rules! common_rows {
    () => {
        [
            (
                "create-namespace",
                (|c| c.create_namespace = true) as fn(&mut Template),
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
            (
                "labels",
                |c| {
                    c.labels = BTreeMap::from([("a".into(), "1".into()), ("b".into(), "2".into())]);
                },
                &["--labels", "a=1", "--labels", "b=2"],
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
                "wait-for-jobs",
                |c| c.wait_for_jobs = true,
                &["--wait-for-jobs"],
            ),
        ]
    };
}

#[test]
fn template_flags_map_to_argv() {
    let mut table = Vec::from(chart_path_rows!(Template));

    table.extend(common_rows!());
    table.extend::<[FlagRow<Template>; 14]>([
        (
            "api-versions",
            |c| c.api_versions = vec!["a/v1".into(), "b/v1".into()],
            &["--api-versions", "a/v1", "--api-versions", "b/v1"],
        ),
        (
            "include-crds",
            |c| c.include_crds = true,
            &["--include-crds"],
        ),
        ("is-upgrade", |c| c.is_upgrade = true, &["--is-upgrade"]),
        (
            "kube-version",
            |c| c.kube_version = Some("1.30.0".into()),
            &["--kube-version", "1.30.0"],
        ),
        (
            "output-dir",
            |c| c.output_dir = Some("out".into()),
            &["--output-dir", "out"],
        ),
        (
            "release-name",
            |c| c.use_release_name = true,
            &["--release-name"],
        ),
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
            "show-only",
            |c| c.show_only = vec!["templates/a.yaml".into(), "templates/b/*".into()],
            &[
                "--show-only",
                "templates/a.yaml",
                "--show-only",
                "templates/b/*",
            ],
        ),
        ("skip-tests", |c| c.skip_tests = true, &["--skip-tests"]),
        (
            "wait legacy",
            |c| c.wait = Some(WaitStrategy::Legacy),
            &["--wait=legacy"],
        ),
        (
            "wait hookOnly",
            |c| c.wait = Some(WaitStrategy::HookOnly),
            &["--wait=hookOnly"],
        ),
        (
            "combined",
            |c| {
                c.chart_path.version = Some("1.0.0".into());
                c.include_crds = true;
                c.output_dir = Some("out".into());
                c.use_release_name = true;
            },
            &[
                "--version",
                "1.0.0",
                "--include-crds",
                "--output-dir",
                "out",
                "--release-name",
            ],
        ),
    ]);

    check_flags(&template(), &["template", "repo/web"], &[], &table);
}

#[test]
fn template_names_and_chart_references_map_to_argv() {
    let named = |name: ReleaseName, chart: ChartRef| Template {
        name: Some(name),
        ..Template::new(chart)
    };

    check(vec![
        (
            Template::new(ChartRef::Path("./chart".into())),
            &["template", "./chart"],
            None,
        ),
        (
            named(
                ReleaseName::Named("web".into()),
                ChartRef::Repo("r/web".into()),
            ),
            &["template", "web", "r/web"],
            None,
        ),
        (
            named(ReleaseName::Generated, ChartRef::Path("./chart".into())),
            &["template", "./chart", "--generate-name"],
            None,
        ),
        (
            named(
                ReleaseName::Template("app-{{randNumeric 4}}".into()),
                ChartRef::Oci("oci://r.example/web".into()),
            ),
            &[
                "template",
                "oci://r.example/web",
                "--name-template",
                "app-{{randNumeric 4}}",
            ],
            None,
        ),
        (
            named(
                ReleaseName::Named("w".into()),
                ChartRef::Url("https://x.example/web-1.0.0.tgz".into()),
            ),
            &["template", "w", "https://x.example/web-1.0.0.tgz"],
            None,
        ),
    ]);
}

#[test]
fn template_is_always_a_dry_run() {
    let command = Template {
        dry_run: Some(DryRun::None),
        ..template()
    };

    assert!(matches!(build_error(&command), Error::InvalidCommand(_)));
}

#[test]
fn template_keeps_an_oci_password_out_of_argv() {
    let command = Template {
        chart_path: ChartPathOptions {
            username: Some("robot".into()),
            password: Some("s3cret".into()),
            ..ChartPathOptions::default()
        },
        values: Values::default(),
        ..Template::new(ChartRef::Oci("oci://r.example/web".into()))
    };
    let inv = invocation(&command);
    let args: Vec<String> = inv
        .args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    assert!(args.contains(&"--registry-config".to_owned()));
    assert!(args.iter().all(|arg| !arg.contains("s3cret")));
}

#[test]
fn template_output_parses_into_crds_resources_and_hooks() {
    let rendered = fs::read_to_string(format!(
        "{}/tests/fixtures/manifest/template-crds.yaml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("capture");
    let Templated::Rendered(rendered) = template().parse(rendered).expect("parses") else {
        panic!("printed documents");
    };

    assert_eq!(rendered.crds.len(), 1);
    assert_eq!(rendered.resources.len(), 6);
    assert_eq!(rendered.hooks.len(), 3);
}

#[test]
fn template_output_dir_returns_the_files_written() {
    let command = Template {
        output_dir: Some("out".into()),
        ..template()
    };
    let Templated::Written(paths) = command
        .parse(capture("template-output-dir.stdout"))
        .expect("parses")
    else {
        panic!("written files");
    };

    assert_eq!(paths.len(), 9);
    assert_eq!(paths[0], PathBuf::from("out/demo/crds/widget.yaml"));
    assert_eq!(
        paths[8],
        PathBuf::from("out/myrel/demo/templates/tests/test-connection.yaml")
    );
    assert_eq!(
        paths
            .iter()
            .filter(|p| p.ends_with("demo/templates/hooks.yaml"))
            .count(),
        1
    );
}
