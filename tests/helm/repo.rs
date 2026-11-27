//! `repo` commands against the real `helm`, in an isolated home.

use std::collections::HashMap;
use std::fs;

use helm_rs::Error;
use helm_rs::command::{RepoAdd, RepoIndex, RepoList, RepoRemove, RepoUpdate, SearchRepo};
use helm_rs::repo::Index;

use super::home::{Home, copy, copy_dir, fixtures};
use super::server::{Server, basic};

fn configured() -> Home {
    let home = Home::new();

    copy(
        &fixtures().join("repo/repositories.yaml"),
        &home.config().join("repositories.yaml"),
    );

    home
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn repositories_are_listed_and_removed() {
    let home = configured();
    let helm = home.helm().await;
    let listed = helm.run(RepoList).await.expect("list");

    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].name, "stable");
    assert_eq!(listed[1].url, "https://charts.example.com/private");

    helm.run(RepoRemove::new(["private"]))
        .await
        .expect("remove");

    assert_eq!(helm.run(RepoList).await.expect("list").len(), 1);
    assert!(matches!(
        helm.run(RepoRemove::new(["private"])).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("no repo named")
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn an_empty_home_lists_nothing_and_cannot_update() {
    let home = Home::new();
    let helm = home.helm().await;

    assert_eq!(helm.run(RepoList).await.expect("list").len(), 0);
    assert!(matches!(
        helm.run(RepoUpdate::default()).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("no repositories found")
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn adding_an_unreachable_repository_fails_with_the_password_on_stdin_only() {
    let home = Home::new();
    let helm = home.helm().await;
    let add = RepoAdd {
        username: Some("robot".into()),
        password: Some("hunter2".into()),
        timeout: Some(std::time::Duration::from_secs(5)),
        ..RepoAdd::new("dead", "http://127.0.0.1:1")
    };
    let error = helm.run(add).await.expect_err("unreachable");

    assert!(
        matches!(&error, Error::Backend { stderr, .. } if stderr.contains("not a valid chart repository")),
        "{error:?}"
    );
    assert!(!error.to_string().contains("hunter2"));
    assert_eq!(helm.run(RepoList).await.expect("list").len(), 0);
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn index_writes_a_file_the_native_loader_reads() {
    let home = Home::new();
    let helm = home.helm().await;
    let charts = home.dir.path().join("charts");

    copy_dir(&fixtures().join("repo/charts"), &charts);
    helm.run(RepoIndex {
        url: Some("https://charts.example.com/stable".into()),
        ..RepoIndex::new(&charts)
    })
    .await
    .expect("index");

    let index = Index::load(charts.join("index.yaml")).expect("loads");
    let demo = index.get("demo", ">=0.1.0, <0.3.0").expect("demo");

    assert_eq!(index.entries.len(), 2);
    assert_eq!(demo.metadata.version, "0.2.0");
    assert_eq!(
        demo.urls,
        ["https://charts.example.com/stable/demo-0.2.0.tgz"]
    );
    assert_eq!(
        index.get("demo", "").expect("stable").metadata.version,
        "0.2.0"
    );
    assert_eq!(
        index.entries["demo"][0].digest,
        Index::load(fixtures().join("repo/index.yaml"))
            .expect("fixture")
            .entries["demo"][0]
            .digest
    );

    let merged = home.dir.path().join("merged");

    fs::create_dir(&merged).expect("mkdir");
    copy(
        &charts.join("demo-0.1.0.tgz"),
        &merged.join("demo-0.1.0.tgz"),
    );
    helm.run(RepoIndex {
        merge: Some(charts.join("index.yaml")),
        json: true,
        ..RepoIndex::new(&merged)
    })
    .await
    .expect("merged index");

    let merged = Index::load(merged.join("index.yaml")).expect("json loads");

    assert_eq!(merged.entries["demo"].len(), 3);
    assert!(merged.entries.contains_key("other"));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn repo_index_of_a_missing_directory_fails() {
    let home = Home::new();
    let helm = home.helm().await;

    assert!(
        helm.run(RepoIndex::new("/nonexistent/charts"))
            .await
            .is_err()
    );
}

fn private_repository() -> Server {
    let repo = fixtures().join("repo");
    let index = fs::read_to_string(repo.join("index.yaml")).expect("index");
    let routes = HashMap::from([
        ("/index.yaml".to_owned(), index.into_bytes()),
        (
            "/demo-0.2.0.tgz".to_owned(),
            fs::read(repo.join("charts/demo-0.2.0.tgz")).expect("chart"),
        ),
    ]);

    Server::start(routes, Some(basic("robot", "hunter2")))
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn a_private_repository_is_added_updated_and_searched() {
    let server = private_repository();
    let url = format!("http://{}", server.host);
    let home = Home::new();
    let helm = home.helm().await;
    let add = |password: &str| RepoAdd {
        username: Some("robot".into()),
        password: Some(password.into()),
        ..RepoAdd::new("private", &url)
    };

    assert!(matches!(
        helm.run(add("wrong")).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("401")
    ));
    assert!(
        server
            .authorizations("/index.yaml")
            .contains(&Some(basic("robot", "wrong")))
    );
    assert_eq!(helm.run(RepoList).await.expect("list").len(), 0);

    helm.run(add("hunter2")).await.expect("add");

    let listed = helm.run(RepoList).await.expect("list");
    let stored = fs::read_to_string(home.config().join("repositories.yaml")).expect("file");

    assert_eq!(listed.len(), 1);
    assert_eq!(
        (listed[0].name.as_str(), listed[0].url.as_str()),
        ("private", url.as_str())
    );
    assert!(stored.contains("username: robot"), "{stored}");
    assert!(stored.contains("password: hunter2"), "{stored}");
    assert!(
        server
            .authorizations("/index.yaml")
            .contains(&Some(basic("robot", "hunter2")))
    );

    let before = server.authorizations("/index.yaml").len();

    helm.run(RepoUpdate::default()).await.expect("update");

    assert!(server.authorizations("/index.yaml").len() > before);
    let found = helm
        .run(SearchRepo {
            keyword: Some("private/demo".into()),
            ..SearchRepo::default()
        })
        .await
        .expect("search");

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "private/demo");
    assert_eq!(found[0].version, "0.2.0");
}
