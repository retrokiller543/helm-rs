//! `push`, OCI `pull`, `show` and `dependency` against a real OCI registry. Start one as
//! `tests/README.md` describes; each test uses its own repository path.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use helm_rs::command::{
    ChartPathOptions, ChartRef, DependencyList, DependencyStatus, DependencyUpdate, Package, Pull,
    Push, ShowChart,
};
use helm_rs::{Chart, Error, Helm};

use super::home::{Home, fixtures};
use super::spy::{Spy, assert_cleaned_up};

const OPEN: &str = "HELM_RS_OCI_REGISTRY";
const PROTECTED: &str = "HELM_RS_OCI_AUTH_REGISTRY";

fn registry(variable: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| {
        panic!("{variable} must hold the host:port of a registry; see tests/README.md")
    })
}

fn unique(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();

    format!("{prefix}-{nanos}")
}

fn signed() -> PathBuf {
    fixtures().join("fetch/signed/demo-0.1.0.tgz")
}

fn plain_http() -> ChartPathOptions {
    ChartPathOptions {
        plain_http: true,
        ..ChartPathOptions::default()
    }
}

fn robot() -> ChartPathOptions {
    ChartPathOptions {
        username: Some("robot".into()),
        password: Some("hunter2".into()),
        ..plain_http()
    }
}

fn pushed(host: &str, path: &str) -> Push {
    Push {
        plain_http: true,
        ..Push::new(signed(), format!("oci://{host}/{path}"))
    }
}

async fn pull_into(
    helm: &Helm<helm_rs::Cli>,
    reference: &str,
    out: &PathBuf,
    chart_path: ChartPathOptions,
) -> helm_rs::Result<helm_rs::command::Pulled> {
    fs::create_dir_all(out).expect("out");

    helm.run(Pull {
        chart_path: ChartPathOptions {
            version: Some("0.1.0".into()),
            ..chart_path
        },
        destination: Some(out.clone()),
        ..Pull::new(ChartRef::Oci(reference.to_owned()))
    })
    .await
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn a_chart_is_pushed_pulled_and_verified() {
    let host = registry(OPEN);
    let path = unique("push");
    let reference = format!("{host}/{path}/demo:0.1.0");
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");
    let artifact = helm.run(pushed(&host, &path)).await.expect("push");
    let plain = pull_into(
        &helm,
        &format!("oci://{host}/{path}/demo"),
        &out,
        plain_http(),
    )
    .await
    .expect("pull");
    let verified = pull_into(
        &helm,
        &format!("oci://{host}/{path}/demo"),
        &out,
        ChartPathOptions {
            verify: true,
            keyring: Some(fixtures().join("plugin/keys/pubring.gpg")),
            ..plain_http()
        },
    )
    .await
    .expect("verified");

    assert_eq!(artifact.reference, reference);
    assert!(artifact.digest.starts_with("sha256:"));
    assert_eq!(plain.artifacts.as_slice(), std::slice::from_ref(&artifact));
    assert_eq!(verified.artifacts.len(), 2);
    assert_eq!(verified.artifacts[0], artifact);
    assert_eq!(
        verified.verification.expect("signature").signed_by,
        ["helm-rs test plain <plain@example.invalid>"]
    );
    assert!(out.join("demo-0.1.0.tgz").exists());
    assert!(out.join("demo-0.1.0.tgz.prov").exists());
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn show_reads_a_chart_from_a_registry() {
    let host = registry(OPEN);
    let path = unique("show");
    let home = Home::new();
    let helm = home.helm().await;

    helm.run(pushed(&host, &path)).await.expect("push");

    let metadata = helm
        .run(ShowChart {
            chart_path: ChartPathOptions {
                version: Some("0.1.0".into()),
                ..plain_http()
            },
            ..ShowChart::new(ChartRef::Oci(format!("oci://{host}/{path}/demo")))
        })
        .await
        .expect("show");

    assert_eq!(metadata.name, "demo");
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn a_protected_registry_needs_the_password_which_never_reaches_argv() {
    let host = registry(PROTECTED);
    let path = unique("auth");
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");
    let anonymous = helm.run(pushed(&host, &path)).await;
    let wrong = helm
        .run(Push {
            username: Some("robot".into()),
            password: Some("wrong".into()),
            ..pushed(&host, &path)
        })
        .await;

    assert!(
        matches!(anonymous, Err(Error::Backend { .. })),
        "{anonymous:?}"
    );
    assert!(matches!(wrong, Err(Error::Backend { .. })), "{wrong:?}");

    let artifact = helm
        .run(Push {
            username: Some("robot".into()),
            password: Some("hunter2".into()),
            ..pushed(&host, &path)
        })
        .await
        .expect("push");
    let reference = format!("oci://{host}/{path}/demo");

    assert!(
        pull_into(&helm, &reference, &out, plain_http())
            .await
            .is_err()
    );

    let pulled = pull_into(&helm, &reference, &out, robot())
        .await
        .expect("pull");

    assert_eq!(pulled.artifacts, [artifact]);
    assert!(!home.config().join("registry/config.json").exists());
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn dependency_update_logs_in_to_the_oci_repository_of_a_dependency() {
    let host = registry(PROTECTED);
    let path = unique("deps");
    let home = Home::new();
    let helm = home.helm().await;
    let chart = home.dir.path().join("parent");

    helm.run(Push {
        username: Some("robot".into()),
        password: Some("hunter2".into()),
        ..pushed(&host, &path)
    })
    .await
    .expect("push");
    fs::create_dir_all(chart.join("templates")).expect("chart");
    fs::write(
        chart.join("Chart.yaml"),
        format!(
            "apiVersion: v2\nname: parent\nversion: 0.1.0\ndependencies:\n  - name: demo\n    \
             version: 0.1.0\n    repository: oci://{host}/{path}\n"
        ),
    )
    .expect("Chart.yaml");

    let mut update = DependencyUpdate::new(&chart);

    update.options.plain_http = true;

    assert!(helm.run(update.clone()).await.is_err());

    update.options.username = Some("robot".into());
    update.options.password = Some("hunter2".into());

    helm.run(update).await.expect("update");

    let listing = helm.run(DependencyList::new(&chart)).await.expect("list");

    assert!(chart.join("charts/demo-0.1.0.tgz").exists());
    assert_eq!(listing.dependencies.len(), 1);
    assert_eq!(listing.dependencies[0].status, DependencyStatus::Ok);
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn package_dependency_update_logs_in_to_the_oci_repository_of_a_dependency() {
    let host = registry(PROTECTED);
    let path = unique("package");
    let home = Home::new();
    let helm = home.helm().await;
    let chart = home.dir.path().join("parent");
    let out = home.dir.path().join("out");

    helm.run(Push {
        username: Some("robot".into()),
        password: Some("hunter2".into()),
        ..pushed(&host, &path)
    })
    .await
    .expect("push");
    fs::create_dir_all(chart.join("templates")).expect("chart");
    fs::create_dir_all(&out).expect("out");
    fs::write(
        chart.join("Chart.yaml"),
        format!(
            "apiVersion: v2\nname: parent\nversion: 0.2.0\ndependencies:\n  - name: demo\n    \
             version: 0.1.0\n    repository: oci://{host}/{path}\n"
        ),
    )
    .expect("Chart.yaml");

    let package = Package {
        dependency_update: true,
        destination: Some(out.clone()),
        plain_http: true,
        ..Package::new(&chart)
    };

    assert!(helm.run(package.clone()).await.is_err());

    let archives = helm
        .run(Package {
            username: Some("robot".into()),
            password: Some("hunter2".into()),
            ..package
        })
        .await
        .expect("package");

    assert_eq!(archives, [out.join("parent-0.2.0.tgz")]);
    assert!(chart.join("charts/demo-0.1.0.tgz").exists());
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn chart_fetch_loads_a_chart_from_an_open_registry() {
    let host = registry(OPEN);
    let path = unique("fetch");
    let home = Home::new();
    let helm = Spy::helm(&home).await;
    let chart = ChartRef::Oci(format!("oci://{host}/{path}/demo"));
    let options = ChartPathOptions {
        version: Some("0.1.0".into()),
        ..plain_http()
    };

    Home::new()
        .helm()
        .await
        .run(pushed(&host, &path))
        .await
        .expect("push");

    let fetched = Chart::fetch(&helm, &chart, &options).await;

    assert_eq!(
        fetched.expect("fetch"),
        Chart::load(signed()).expect("fixture loads")
    );
    assert_cleaned_up(&helm, 1);
}

#[tokio::test]
#[ignore = "needs an OCI registry"]
async fn chart_fetch_logs_in_to_a_protected_registry_with_the_password() {
    let host = registry(PROTECTED);
    let path = unique("fetch-auth");
    let home = Home::new();
    let helm = Spy::helm(&home).await;
    let chart = ChartRef::Oci(format!("oci://{host}/{path}/demo"));
    let with_version = |options: ChartPathOptions| ChartPathOptions {
        version: Some("0.1.0".into()),
        ..options
    };

    Home::new()
        .helm()
        .await
        .run(Push {
            username: Some("robot".into()),
            password: Some("hunter2".into()),
            ..pushed(&host, &path)
        })
        .await
        .expect("push");

    let anonymous = Chart::fetch(&helm, &chart, &with_version(plain_http())).await;
    let fetched = Chart::fetch(&helm, &chart, &with_version(robot())).await;

    assert!(
        matches!(anonymous, Err(Error::Backend { .. })),
        "{anonymous:?}"
    );
    assert_eq!(
        fetched.expect("fetch"),
        Chart::load(signed()).expect("fixture loads")
    );
    assert_cleaned_up(&helm, 2);
}
