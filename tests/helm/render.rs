//! `template`, `lint`, `package` and `create` against the real `helm`, with local charts only and
//! a private Helm home. `helm template --validate` and `--dry-run=server` talk to a cluster and are
//! never run.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use helm_rs::chart::Chart;
use helm_rs::command::{
    ChartRef, Create, Lint, Package, Passphrase, ReleaseName, Severity, Template, Templated,
};
use helm_rs::manifest::Rendered;
use helm_rs::{Error, Helm};

use super::home::{Home, fixtures};

fn charts() -> PathBuf {
    fixtures().join("chart")
}

fn demo_chart() -> ChartRef {
    ChartRef::Path(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest/demo-chart"),
    )
}

fn caps() -> Template {
    Template::new(ChartRef::Path(charts().join("caps")))
}

async fn render(helm: &Helm<helm_rs::cli::Cli>, command: Template) -> Rendered {
    match helm.run(command).await.expect("template") {
        Templated::Rendered(rendered) => rendered,
        Templated::Written(paths) => panic!("expected documents, got files {paths:?}"),
    }
}

fn data(rendered: &Rendered, key: &str) -> String {
    rendered.resources[0].value["data"][key]
        .as_str()
        .expect("string")
        .to_owned()
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn template_renders_with_names_values_and_faked_capabilities() {
    let helm = Home::new().helm().await;
    let plain = render(&helm, caps()).await;
    let faked = render(
        &helm,
        Template {
            name: Some(ReleaseName::Named("web".into())),
            kube_version: Some("1.27.0".into()),
            api_versions: vec!["example.com/v1".into()],
            is_upgrade: true,
            values: helm_rs::values::Values::new().set("greeting", "hi"),
            ..caps()
        },
    )
    .await;
    let templated = render(
        &helm,
        Template {
            name: Some(ReleaseName::Template("x-{{ \"y\" }}".into())),
            ..caps()
        },
    )
    .await;

    assert_eq!(plain.resources[0].name(), Some("release-name"));
    assert_eq!(data(&plain, "api"), "false");
    assert_eq!(data(&plain, "upgrade"), "false");
    assert_eq!(data(&plain, "install"), "true");
    assert_eq!(faked.resources[0].name(), Some("web"));
    assert_eq!(data(&faked, "kube"), "v1.27.0");
    assert_eq!(data(&faked, "api"), "true");
    assert_eq!(data(&faked, "upgrade"), "true");
    assert_eq!(data(&faked, "install"), "false");
    assert_eq!(data(&faked, "greeting"), "hi");
    assert_eq!(templated.resources[0].name(), Some("x-y"));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn template_selects_crds_hooks_tests_and_documents() {
    let helm = Home::new().helm().await;
    let counts = |r: &Rendered| (r.crds.len(), r.resources.len(), r.hooks.len());
    let base = Template {
        name: Some(ReleaseName::Named("myrel".into())),
        ..Template::new(demo_chart())
    };
    let table = [
        (base.clone(), (0, 6, 3)),
        (
            Template {
                include_crds: true,
                ..base.clone()
            },
            (1, 6, 3),
        ),
        (
            Template {
                skip_tests: true,
                ..base.clone()
            },
            (0, 6, 2),
        ),
        (
            Template {
                no_hooks: true,
                ..base.clone()
            },
            (0, 6, 0),
        ),
        (
            Template {
                show_only: vec!["templates/service.yaml".into()],
                ..base.clone()
            },
            (0, 1, 0),
        ),
        (
            Template {
                show_only: vec!["templates/tests/*".into()],
                ..base.clone()
            },
            (0, 0, 1),
        ),
    ];

    for (command, expected) in table {
        let rendered = render(&helm, command.clone()).await;

        assert_eq!(counts(&rendered), expected, "{command:?}");
    }

    let missing = Template {
        show_only: vec!["templates/nothing.yaml".into()],
        ..base
    };

    assert!(matches!(
        helm.run(missing).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("could not find template")
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn template_output_dir_returns_the_files_it_wrote() {
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");
    let command = |use_release_name| Template {
        name: Some(ReleaseName::Named("myrel".into())),
        include_crds: true,
        output_dir: Some(out.clone()),
        use_release_name,
        ..Template::new(demo_chart())
    };

    for use_release_name in [false, true] {
        let Templated::Written(paths) = helm.run(command(use_release_name)).await.expect("runs")
        else {
            panic!("files");
        };
        let service = out
            .join(if use_release_name { "myrel" } else { "" })
            .join("demo/templates/service.yaml");

        assert_eq!(paths.len(), 9);
        assert!(paths.iter().all(|path| path.is_file()), "{paths:?}");
        assert!(paths.contains(&service), "{paths:?}");
        assert!(paths.contains(&out.join("demo/crds/widget.yaml")));
        assert!(
            fs::read_to_string(&service)
                .expect("file")
                .contains("kind: Service")
        );
    }
}

fn lint_fixture(name: &str) -> Lint {
    Lint::new(charts().join("lint").join(name))
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn lint_reports_findings_and_failures_as_a_typed_result() {
    let helm = Home::new().helm().await;
    let run = |command: Lint| {
        let helm = helm.clone();

        async move { helm.run(command).await.expect("report") }
    };
    let clean = run(lint_fixture("clean")).await;
    let info = run(lint_fixture("info")).await;
    let warning = run(lint_fixture("warning")).await;
    let error = run(lint_fixture("error")).await;
    let strict = run(Lint {
        strict: true,
        ..lint_fixture("warning")
    })
    .await;
    let quiet = run(Lint {
        quiet: true,
        ..lint_fixture("info")
    })
    .await;
    let subcharts = run(Lint {
        with_subcharts: true,
        ..lint_fixture("parent")
    })
    .await;
    let missing = run(Lint::new(charts().join("lint/nonexistent"))).await;

    assert!(clean.passed() && clean.charts[0].messages.is_empty());
    assert_eq!(info.charts[0].messages[0].severity, Severity::Info);
    assert_eq!(info.charts[0].messages[0].path, "Chart.yaml");
    assert_eq!(info.charts[0].messages[0].message, "icon is recommended");
    assert!(warning.passed());
    assert_eq!(warning.charts[0].messages[0].severity, Severity::Warning);
    assert!(!error.passed());
    assert_eq!(error.summary.expect("totals").failed, 1);
    assert!(
        error.charts[0]
            .messages
            .iter()
            .any(|m| m.severity == Severity::Error && m.path == "Chart.yaml")
    );
    assert!(!strict.passed());
    assert_eq!(strict.summary.expect("totals").failed, 1);
    assert!(quiet.charts.is_empty() && quiet.summary.is_none() && quiet.passed());
    assert_eq!(subcharts.charts.len(), 2);
    assert_eq!(subcharts.summary.expect("totals").linted, 2);
    assert!(!missing.passed());
    assert_eq!(missing.charts[0].errors.len(), 1);
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn lint_without_a_values_file_is_an_error_not_a_report() {
    let home = Home::new();
    let command = Lint {
        values: helm_rs::values::Values::new().file(home.dir.path().join("missing.yaml")),
        ..lint_fixture("clean")
    };

    assert!(matches!(
        home.helm().await.run(command).await,
        Err(Error::Backend { .. })
    ));
}

fn keys() -> PathBuf {
    fixtures().join("plugin/keys")
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn package_writes_archives_that_load_and_returns_their_paths() {
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");
    let command = Package {
        charts: vec![charts().join("lint/clean"), charts().join("lint/info")],
        destination: Some(out.clone()),
        version: Some("2.0.0".into()),
        app_version: Some("9.9".into()),
        ..Package::new("unused")
    };
    let paths = helm.run(command).await.expect("package");

    assert_eq!(
        paths,
        [out.join("clean-2.0.0.tgz"), out.join("info-2.0.0.tgz")]
    );

    let loaded = Chart::load(&paths[0]).expect("loads");

    assert_eq!(loaded.metadata.version, "2.0.0");
    assert_eq!(loaded.metadata.app_version, "9.9");
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn package_signs_with_a_passphrase_that_never_reaches_argv() {
    let table = [
        ("plain", "plain-secring.gpg", None),
        ("locked", "locked-secring.gpg", Some("stdin")),
        ("locked", "locked-secring.gpg", Some("file")),
    ];

    for (key, ring, how) in table {
        let home = Home::new();
        let helm = home.helm().await;
        let file = home.dir.path().join("passphrase");

        fs::write(&file, "test-passphrase").expect("write passphrase");

        let passphrase = match how {
            Some("stdin") => Some(Passphrase::Stdin("test-passphrase".into())),
            Some(_) => Some(Passphrase::File(file)),
            None => None,
        };
        let out = home.dir.path().join("out");
        let paths = helm
            .run(Package {
                destination: Some(out.clone()),
                sign: true,
                key: Some(format!("helm-rs test {key}")),
                keyring: Some(keys().join(ring)),
                passphrase,
                ..Package::new(charts().join("lint/clean"))
            })
            .await
            .expect("signed package");
        let provenance = paths[0].with_extension("tgz.prov");
        let verified = Command::new("helm")
            .arg("verify")
            .arg(&paths[0])
            .arg("--keyring")
            .arg(keys().join("pubring.gpg"))
            .output()
            .expect("runs helm verify");

        assert!(provenance.is_file(), "{key} {how:?}");
        assert!(verified.status.success(), "{key} {how:?}");
    }
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn package_with_a_wrong_passphrase_fails() {
    let home = Home::new();
    let command = Package {
        destination: Some(home.dir.path().join("out")),
        sign: true,
        key: Some("helm-rs test locked".into()),
        keyring: Some(keys().join("locked-secring.gpg")),
        passphrase: Some(Passphrase::Stdin("wrong".into())),
        ..Package::new(charts().join("lint/clean"))
    };

    assert!(matches!(
        home.helm().await.run(command).await,
        Err(Error::Backend { .. })
    ));
}

fn assert_loads(dir: &Path, name: &str) {
    let loaded = Chart::load(dir).expect("the created chart loads");

    assert_eq!(loaded.metadata.name, name);
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn create_scaffolds_a_chart_that_loads_with_or_without_a_starter() {
    let home = Home::new();
    let helm = home.helm().await;
    let plain = helm
        .run(Create::new(home.dir.path().join("web")))
        .await
        .expect("create");
    let starter = helm
        .run(Create {
            starter: Some(charts().join("starter")),
            ..Create::new(home.dir.path().join("api"))
        })
        .await
        .expect("create from a starter");

    assert_eq!(plain, home.dir.path().join("web"));
    assert_loads(&plain, "web");
    assert_loads(&starter, "api");
    assert!(plain.join("templates/deployment.yaml").is_file());
    assert!(
        fs::read_to_string(starter.join("templates/configmap.yaml"))
            .expect("template")
            .contains("name: api-starter")
    );
    assert!(matches!(
        helm.run(Create::new(home.dir.path().join("missing/parent/web")))
            .await,
        Err(Error::Backend { .. })
    ));
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("mkdir");

    for entry in fs::read_dir(from).expect("read dir") {
        let path = entry.expect("entry").path();
        let target = to.join(path.file_name().expect("name"));

        if path.is_dir() {
            copy_tree(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy");
        }
    }
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn package_fetches_missing_dependencies_only_when_asked() {
    let home = Home::new();
    let helm = home.helm().await;
    let work = home.dir.path().join("work");

    let library = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/chart");

    copy_tree(&library.join("parent"), &work.join("parent"));
    copy_tree(&library.join("child"), &work.join("child"));
    fs::remove_dir_all(work.join("parent/charts")).expect("drop the dependencies");

    let command = |dependency_update| Package {
        destination: Some(work.join("out")),
        dependency_update,
        ..Package::new(work.join("parent"))
    };

    assert!(matches!(
        helm.run(command(false)).await,
        Err(Error::Backend { .. })
    ));

    let paths = helm.run(command(true)).await.expect("package");
    let packaged = Chart::load(&paths[0]).expect("loads");

    assert!(work.join("parent/charts/child-0.2.0.tgz").is_file());
    assert_eq!(packaged.dependencies.len(), 1);
}
