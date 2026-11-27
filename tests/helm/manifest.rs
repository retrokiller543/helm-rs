//! Parses real `helm template` output of the fixture chart.

use std::path::PathBuf;
use std::process::Command;

use helm_rs::manifest::Rendered;

fn chart() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest/demo-chart")
}

#[test]
#[ignore = "needs helm 4"]
fn template_output_parses_into_crds_resources_and_hooks() {
    let output = Command::new("helm")
        .args(["template", "myrel"])
        .arg(chart())
        .arg("--include-crds")
        .output()
        .expect("runs helm");
    let rendered =
        Rendered::parse(&String::from_utf8(output.stdout).expect("utf-8")).expect("parses");

    assert!(output.status.success());
    assert_eq!(rendered.crds.len(), 1);
    assert_eq!(rendered.resources.len(), 6);
    assert_eq!(rendered.hooks.len(), 3);
}
