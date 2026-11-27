//! `search repo` against the real `helm`, reading cached indexes of an isolated home.

use helm_rs::Error;
use helm_rs::command::SearchRepo;

use super::home::{Home, copy, fixtures};

fn cached() -> Home {
    let home = Home::new();
    let repo = fixtures().join("repo");

    copy(
        &repo.join("repositories.yaml"),
        &home.config().join("repositories.yaml"),
    );

    for name in ["stable", "private"] {
        copy(
            &repo.join("index.yaml"),
            &home.cache().join(format!("repository/{name}-index.yaml")),
        );
    }

    home
}

fn names(charts: &[helm_rs::command::RepoChart]) -> Vec<String> {
    charts
        .iter()
        .map(|c| format!("{}@{}", c.name, c.version))
        .collect()
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn search_repo_filters_by_keyword_version_and_stability() {
    let home = cached();
    let helm = home.helm().await;
    let table = [
        (SearchRepo::default(), 4),
        (
            SearchRepo {
                keyword: Some("other".into()),
                ..SearchRepo::default()
            },
            2,
        ),
        (
            SearchRepo {
                keyword: Some("demo".into()),
                versions: true,
                ..SearchRepo::default()
            },
            6,
        ),
        (
            SearchRepo {
                keyword: Some("demo".into()),
                devel: true,
                ..SearchRepo::default()
            },
            4,
        ),
        (
            SearchRepo {
                keyword: Some("dep.*ed".into()),
                regexp: true,
                ..SearchRepo::default()
            },
            2,
        ),
        (
            SearchRepo {
                keyword: Some("demo".into()),
                version: Some("0.1.0".into()),
                ..SearchRepo::default()
            },
            2,
        ),
        (
            SearchRepo {
                keyword: Some("nothing-like-this".into()),
                ..SearchRepo::default()
            },
            0,
        ),
    ];

    for (command, count) in table {
        let found = helm.run(command.clone()).await.expect("search");

        assert_eq!(found.len(), count, "{command:?}: {:?}", names(&found));
    }

    let latest = helm
        .run(SearchRepo {
            keyword: Some("demo".into()),
            devel: true,
            ..SearchRepo::default()
        })
        .await
        .expect("search");

    assert_eq!(latest[0].version, "0.3.0-rc.1");
    assert_eq!(latest[0].app_version, "1.16.0");
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn search_repo_fails_on_no_result_when_asked() {
    let home = cached();
    let helm = home.helm().await;
    let command = SearchRepo {
        keyword: Some("nothing-like-this".into()),
        fail_on_no_result: true,
        ..SearchRepo::default()
    };

    assert!(matches!(
        helm.run(command).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("no results found")
    ));
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn search_repo_without_repositories_fails() {
    let home = Home::new();
    let helm = home.helm().await;

    assert!(matches!(
        helm.run(SearchRepo::default()).await,
        Err(Error::Backend { stderr, .. }) if stderr.contains("no repositories configured")
    ));
}
