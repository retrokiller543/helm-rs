use std::path::PathBuf;

use crate::command::{ChartRef, Create, DryRun, Lint, Package, Passphrase, ReleaseName, Template};
use crate::options::Secret;
use crate::values::Values;

fn chart() -> ChartRef {
    ChartRef::Path(PathBuf::from("./web"))
}

#[test]
fn render_commands_build_what_the_literals_build() {
    assert_builds! {
        "template": Template::builder(chart())
            .name(ReleaseName::Named("web".to_owned()))
            .include_crds(true)
            .kube_version("1.31.0")
            .output_dir("/out")
            .dry_run(DryRun::Server)
            .api_version("v1")
            .add_show_only("templates/a.yaml")
            .values(Values::new().set("a", 1))
            .label("team", "a")
            .build()
            => Template {
                name: Some(ReleaseName::Named("web".to_owned())),
                include_crds: true,
                kube_version: Some("1.31.0".to_owned()),
                output_dir: Some(PathBuf::from("/out")),
                dry_run: Some(DryRun::Server),
                api_versions: vec!["v1".to_owned()],
                show_only: vec!["templates/a.yaml".to_owned()],
                values: Values::new().set("a", 1),
                labels: [("team".to_owned(), "a".to_owned())].into(),
                ..Template::new(chart())
            };
        "template defaults": Template::builder(chart()).build() => Template::new(chart());
        "lint": Lint::builder("./a")
            .path("./b")
            .quiet(true)
            .strict(true)
            .kube_version("1.31.0")
            .values(Values::new().set("a", 1))
            .build()
            => Lint {
                paths: vec![PathBuf::from("./a"), PathBuf::from("./b")],
                quiet: true,
                strict: true,
                kube_version: Some("1.31.0".to_owned()),
                values: Values::new().set("a", 1),
                ..Lint::new("./a")
            };
        "lint defaults": Lint::builder("./a").build() => Lint::new("./a");
        "package": Package::builder("./a")
            .chart("./b")
            .sign(true)
            .key("ci")
            .passphrase(Passphrase::File(PathBuf::from("/pass")))
            .password("hunter2")
            .app_version("2.0")
            .build()
            => Package {
                charts: vec![PathBuf::from("./a"), PathBuf::from("./b")],
                sign: true,
                key: Some("ci".to_owned()),
                passphrase: Some(Passphrase::File(PathBuf::from("/pass"))),
                password: Some(Secret::from("hunter2")),
                app_version: Some("2.0".to_owned()),
                ..Package::new("./a")
            };
        "package defaults": Package::builder("./a").build() => Package::new("./a");
        "create": Create::builder("./web").starter("web-starter").build()
            => Create { starter: Some(PathBuf::from("web-starter")), ..Create::new("./web") };
    }
}

#[test]
fn render_collections_add_and_replace() {
    let template = || Template::builder(chart());

    assert_vec_setters!(
        template(),
        api_versions,
        api_version,
        api_versions,
        String,
        [],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        template(),
        show_only,
        add_show_only,
        show_only,
        String,
        [],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        template(),
        post_renderer_args,
        post_renderer_arg,
        post_renderer_args,
        String,
        [],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        Lint::builder("first"),
        paths,
        path,
        paths,
        PathBuf,
        ["first"],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        Package::builder("first"),
        charts,
        chart,
        charts,
        PathBuf,
        ["first"],
        ["a", "b", "c"]
    );
}

#[test]
fn the_package_builder_cannot_print_a_secret() {
    let package = Package::builder("./a").password("hunter2");

    assert_not_debug!(Package::builder("./a").password("hunter2"));
    assert!(!format!("{:?}", package.build()).contains("hunter2"));
}
