//! The manifest diff of two real `helm template` runs of one chart at different values.

use std::path::PathBuf;

use helm_rs::command::{ChartRef, ReleaseName, Template, Templated};
use helm_rs::manifest::{ChangeKind, Diff, DiffOptions};
use helm_rs::values::Values;
use helm_rs::{Helm, Manifest};

use super::home::Home;

fn diff_fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/diff")
}

async fn render(helm: &Helm<helm_rs::cli::Cli>, values: &str) -> Manifest {
    let command = Template {
        name: Some(ReleaseName::Named("web".into())),
        values: Values::new().file(diff_fixtures().join(values)),
        ..Template::new(ChartRef::Path(diff_fixtures().join("chart")))
    };

    match helm.run(command).await.expect("template") {
        Templated::Rendered(rendered) => rendered.manifest().expect("manifest"),
        Templated::Written(paths) => panic!("expected documents, got files {paths:?}"),
    }
}

#[tokio::test]
#[ignore = "needs helm 4"]
async fn two_renders_of_a_chart_diff_like_the_captured_ones() {
    let helm = Home::new().helm().await.with_namespace("shop");
    let before = render(&helm, "values-a.yaml").await;
    let after = render(&helm, "values-b.yaml").await;
    let diff = Diff::between(&before, &after, "shop", &DiffOptions::default()).expect("diffs");
    let count = |kind| diff.of_kind(kind).count();

    assert_eq!(count(ChangeKind::Changed), 3);
    assert_eq!(count(ChangeKind::Removed), 1);
    assert_eq!(count(ChangeKind::Added), 2);
}
