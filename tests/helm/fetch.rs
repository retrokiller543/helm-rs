//! `pull`, `verify`, `show` and `dependency` commands against the real `helm`, with local charts
//! and the stub chart repository.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use helm_rs::command::{
    ChartInfo, ChartPathOptions, ChartRef, DependencyBuild, DependencyList, DependencyStatus,
    DependencyUpdate, Pull, ShowAll, ShowChart, ShowCrds, ShowReadme, ShowValues, Verify,
};
use helm_rs::{Chart, Error, Helm};

use super::home::{Home, fixtures};
use super::server::Server;
use super::spy::{Spy, assert_cleaned_up};

const SIGNER: &str = "helm-rs test plain <plain@example.invalid>";

fn fetch() -> PathBuf {
    fixtures().join("fetch")
}

fn keyring() -> PathBuf {
    fixtures().join("plugin/keys/pubring.gpg")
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

fn demo() -> ChartRef {
    ChartRef::Path(fetch().join("demo"))
}

fn repository(with_provenance: bool) -> Server {
    let signed = fetch().join("signed");
    let read = |name: &str| fs::read(signed.join(name)).expect("fixture");
    let mut routes = HashMap::from([
        ("/index.yaml".to_owned(), read("index.yaml")),
        ("/demo-0.1.0.tgz".to_owned(), read("demo-0.1.0.tgz")),
    ]);

    if with_provenance {
        routes.insert(
            "/demo-0.1.0.tgz.prov".to_owned(),
            read("demo-0.1.0.tgz.prov"),
        );
    }

    Server::start(routes, None)
}

fn from_repository(server: &Server) -> ChartPathOptions {
    ChartPathOptions {
        repo: Some(format!("http://{}", server.host)),
        ..ChartPathOptions::default()
    }
}

async fn pull(
    helm: &Helm<helm_rs::Cli>,
    server: &Server,
    change: impl FnOnce(&mut Pull),
) -> helm_rs::Result<helm_rs::command::Pulled> {
    let mut command = Pull::new(ChartRef::Repo("demo".into()));

    command.chart_path = from_repository(server);
    change(&mut command);

    helm.run(command).await
}

/// Runs `show all` and the four individual commands on `chart` and checks that they agree.
async fn show_all_agrees_with_the_parts(helm: &Helm<helm_rs::Cli>, chart: ChartRef) -> ChartInfo {
    let all = helm.run(ShowAll::new(chart.clone())).await.expect("all");

    assert_eq!(
        all.metadata,
        helm.run(ShowChart::new(chart.clone()))
            .await
            .expect("chart")
    );
    assert_eq!(
        all.values,
        helm.run(ShowValues::new(chart.clone()))
            .await
            .expect("values")
    );
    assert_eq!(
        all.readme,
        helm.run(ShowReadme::new(chart.clone()))
            .await
            .expect("readme")
    );
    assert_eq!(
        all.crds,
        helm.run(ShowCrds::new(chart)).await.expect("crds")
    );

    all
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn show_reads_every_part_of_a_local_chart() {
    let home = Home::new();
    let helm = home.helm().await;
    let source = |file: &str| fs::read_to_string(fetch().join("demo").join(file)).expect("file");
    let all = show_all_agrees_with_the_parts(&helm, demo()).await;
    let tag = helm
        .run(ShowValues {
            jsonpath: Some("{.image.tag}".into()),
            ..ShowValues::new(demo())
        })
        .await
        .expect("jsonpath");

    assert_eq!(all.metadata.name, "demo");
    assert_eq!(all.metadata.maintainers.len(), 1);
    assert_eq!(all.values, Some(source("values.yaml")));
    assert_eq!(all.readme, Some(source("README.md")));
    assert_eq!(all.crds.objects.len(), 2);
    assert_eq!(tag.as_deref(), Some("1.27"));

    let bare = show_all_agrees_with_the_parts(&helm, ChartRef::Path(fetch().join("bare"))).await;

    assert_eq!((bare.values, bare.readme), (None, None));
    assert_eq!(bare.crds.objects.len(), 0);
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn show_tells_an_empty_file_from_an_absent_one() {
    let home = Home::new();
    let helm = home.helm().await;
    let empty = home.dir.path().join("empty");

    copy_tree(&fetch().join("bare"), &empty);
    fs::write(empty.join("values.yaml"), "").expect("values");
    fs::write(empty.join("README.md"), "").expect("readme");

    let all = show_all_agrees_with_the_parts(&helm, ChartRef::Path(empty)).await;

    assert_eq!(all.values.as_deref(), Some(""));
    assert_eq!(all.readme.as_deref(), Some(""));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn show_fetches_a_chart_from_a_repository() {
    let server = repository(true);
    let home = Home::new();
    let helm = home.helm().await;
    let metadata = helm
        .run(ShowChart {
            chart_path: from_repository(&server),
            ..ShowChart::new(ChartRef::Repo("demo".into()))
        })
        .await
        .expect("chart");
    let missing = helm
        .run(ShowChart {
            chart_path: ChartPathOptions {
                version: Some("9.9.9".into()),
                ..from_repository(&server)
            },
            ..ShowChart::new(ChartRef::Repo("demo".into()))
        })
        .await;

    assert_eq!(metadata.version, "0.1.0");
    assert!(matches!(missing, Err(Error::Backend { .. })), "{missing:?}");
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn dependency_list_reports_every_status_and_the_stray_charts() {
    let home = Home::new();
    let helm = home.helm().await;
    let deps = helm
        .run(DependencyList::new(fetch().join("deps")))
        .await
        .expect("deps");
    let odd = helm
        .run(DependencyList::new(fetch().join("odd")))
        .await
        .expect("odd");
    let none = helm
        .run(DependencyList::new(fetch().join("bare")))
        .await
        .expect("none");
    let statuses = |rows: &helm_rs::command::DependencyListing| {
        rows.dependencies
            .iter()
            .map(|d| d.status)
            .collect::<Vec<_>>()
    };

    assert_eq!(
        statuses(&deps),
        [
            DependencyStatus::Ok,
            DependencyStatus::Unpacked,
            DependencyStatus::Missing,
            DependencyStatus::WrongVersion
        ]
    );
    assert_eq!(
        deps.dependencies[2].repository,
        "https://charts.example.com/stable"
    );
    assert_eq!(deps.warnings.len(), 1);
    assert!(deps.warnings[0].ends_with("extra\" is not in Chart.yaml."));
    assert_eq!(
        statuses(&odd),
        [
            DependencyStatus::Misnamed,
            DependencyStatus::InvalidVersion,
            DependencyStatus::TooManyMatches,
            DependencyStatus::BadPattern
        ]
    );
    assert_eq!(none.dependencies.len(), 0);
    assert!(none.warnings[0].starts_with("WARNING: no dependencies at "));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn dependency_update_and_build_fill_charts_from_file_dependencies() {
    let home = Home::new();
    let helm = home.helm().await;
    let work = home.dir.path().join("work");

    for chart in ["demo", "bare", "parent"] {
        copy_tree(&fetch().join(chart), &work.join(chart));
    }

    let parent = work.join("parent");
    let ok = |listing: helm_rs::command::DependencyListing| {
        listing
            .dependencies
            .iter()
            .all(|d| d.status == DependencyStatus::Ok)
            && listing.dependencies.len() == 2
    };

    assert!(!parent.join("charts").exists());

    helm.run(DependencyUpdate::new(&parent))
        .await
        .expect("update");

    assert!(parent.join("Chart.lock").exists());
    assert!(parent.join("charts/demo-0.1.0.tgz").exists());
    assert!(ok(helm
        .run(DependencyList::new(&parent))
        .await
        .expect("list")));

    fs::remove_dir_all(parent.join("charts")).expect("clean");

    let mut build = DependencyBuild::new(&parent);

    build.options.skip_refresh = true;
    helm.run(build).await.expect("build");

    assert!(parent.join("charts/bare-0.1.0.tgz").exists());
    assert!(ok(helm
        .run(DependencyList::new(&parent))
        .await
        .expect("list")));
    assert!(matches!(
        helm.run(DependencyUpdate::new(work.join("missing"))).await,
        Err(Error::Backend { .. })
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn verify_reports_the_signer_and_rejects_another_keyring() {
    let home = Home::new();
    let helm = home.helm().await;
    let signed = fetch().join("signed/demo-0.1.0.tgz");
    let verified = helm
        .run(Verify {
            keyring: Some(keyring()),
            ..Verify::new(&signed)
        })
        .await
        .expect("verify");
    let stranger = helm
        .run(Verify {
            keyring: Some(fixtures().join("plugin/keys/stranger-pubring.gpg")),
            ..Verify::new(&signed)
        })
        .await;

    assert_eq!(verified.signed_by, [SIGNER]);
    assert_eq!(
        verified.fingerprint,
        "8AE6B7E9A038BB3BC854770CEE9433C39DCCC623"
    );
    assert_eq!(
        verified.hash,
        "sha256:49436395949f449ddf0865932fdeb6ad1bf8fe8c698456b7cb3e74096b08f6e9"
    );
    assert!(matches!(
        stranger,
        Err(Error::Backend { stderr, .. }) if stderr.contains("unknown entity")
    ));
    assert!(matches!(
        helm.run(Verify::new(fetch().join("deps/charts/demo-0.1.0.tgz")))
            .await,
        Err(Error::Backend { .. })
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn pull_downloads_unpacks_and_verifies_a_repository_chart() {
    let server = repository(true);
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");

    fs::create_dir_all(&out).expect("out");

    let plain = pull(&helm, &server, |c| c.destination = Some(out.clone()))
        .await
        .expect("pull");

    assert!(out.join("demo-0.1.0.tgz").exists());
    assert!(!out.join("demo-0.1.0.tgz.prov").exists());
    assert_eq!((plain.artifacts.len(), plain.verification), (0, None));

    let prov = pull(&helm, &server, |c| {
        c.destination = Some(out.clone());
        c.prov = true;
    })
    .await
    .expect("prov");

    assert!(out.join("demo-0.1.0.tgz.prov").exists());
    assert_eq!(prov.verification, None);

    let verified = pull(&helm, &server, |c| {
        c.destination = Some(out.clone());
        c.chart_path.verify = true;
        c.chart_path.keyring = Some(keyring());
    })
    .await
    .expect("verified");

    assert_eq!(
        verified.verification.expect("signature").signed_by,
        [SIGNER]
    );

    let unpacked = out.join("unpacked");

    fs::create_dir_all(&unpacked).expect("dir");
    pull(&helm, &server, |c| {
        c.destination = Some(out.clone());
        c.untar = true;
        c.untardir = Some(unpacked.clone());
    })
    .await
    .expect("untar");

    assert!(unpacked.join("demo/Chart.yaml").exists());
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn pull_fails_when_verification_is_asked_for_and_impossible() {
    let unsigned = repository(false);
    let signed = repository(true);
    let home = Home::new();
    let helm = home.helm().await;
    let out = home.dir.path().join("out");

    fs::create_dir_all(&out).expect("out");

    let missing = pull(&helm, &unsigned, |c| {
        c.destination = Some(out.clone());
        c.chart_path.verify = true;
        c.chart_path.keyring = Some(keyring());
    })
    .await;
    let warned = pull(&helm, &unsigned, |c| {
        c.destination = Some(out.clone());
        c.prov = true;
    })
    .await
    .expect("prov without provenance");
    let stranger = pull(&helm, &signed, |c| {
        c.destination = Some(out.clone());
        c.chart_path.verify = true;
        c.chart_path.keyring = Some(fixtures().join("plugin/keys/stranger-pubring.gpg"));
    })
    .await;

    assert!(matches!(
        missing,
        Err(Error::Backend { stderr, .. }) if stderr.contains("failed to fetch provenance")
    ));
    assert_eq!(warned.warnings.len(), 1);
    assert!(warned.warnings[0].starts_with("WARNING: Verification not found for"));
    assert!(matches!(
        stranger,
        Err(Error::Backend { stderr, .. }) if stderr.contains("unknown entity")
    ));
}

fn signed_chart() -> Chart {
    Chart::load(fetch().join("signed/demo-0.1.0.tgz")).expect("fixture loads")
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn chart_fetch_loads_a_local_repository_and_url_chart_like_chart_load() {
    let server = repository(true);
    let home = Home::new();
    let helm = Spy::helm(&home).await;
    let url = ChartRef::Url(format!("http://{}/demo-0.1.0.tgz", server.host));
    let local = ChartRef::Path(fetch().join("demo"));
    let devel = ChartPathOptions {
        version: Some(">0.0.0-0".into()),
        ..from_repository(&server)
    };
    let cases = [
        (ChartRef::Repo("demo".into()), from_repository(&server)),
        (ChartRef::Repo("demo".into()), devel),
        (url, ChartPathOptions::default()),
    ];

    for (chart, options) in &cases {
        assert_eq!(
            Chart::fetch(&helm, chart, options).await.expect("fetch"),
            signed_chart(),
            "{chart:?}"
        );
    }

    assert_cleaned_up(&helm, cases.len());
    assert_eq!(
        Chart::fetch(&helm, &local, &ChartPathOptions::default())
            .await
            .expect("local"),
        Chart::load(fetch().join("demo")).expect("directory loads")
    );
    assert_cleaned_up(&helm, cases.len());
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn chart_fetch_verifies_before_loading_and_leaves_nothing_behind() {
    let signed = repository(true);
    let unsigned = repository(false);
    let home = Home::new();
    let helm = Spy::helm(&home).await;
    let verify = |server: &Server| ChartPathOptions {
        verify: true,
        keyring: Some(keyring()),
        ..from_repository(server)
    };
    let chart = ChartRef::Repo("demo".into());
    let verified = Chart::fetch(&helm, &chart, &verify(&signed)).await;
    let missing = Chart::fetch(&helm, &chart, &verify(&unsigned)).await;

    assert_eq!(verified.expect("verified"), signed_chart());
    assert!(matches!(
        missing,
        Err(Error::Backend { stderr, .. }) if stderr.contains("failed to fetch provenance")
    ));
    assert_cleaned_up(&helm, 2);
}
