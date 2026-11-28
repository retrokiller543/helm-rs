use std::collections::BTreeMap;
use std::time::Duration;

use crate::command::{
    Cascade, ChartPathOptions, ChartRef, DryRun, Force, GetAll, GetHooks, GetManifest, GetMetadata,
    GetNotes, GetValues, History, Install, List, ReleaseName, Rollback, ServerSide, Status, Test,
    Uninstall, Upgrade, ValuesMode, WaitStrategy,
};
use crate::release::Revision;
use crate::values::Values;

fn chart() -> ChartRef {
    ChartRef::Repo("repo/web".to_owned())
}

fn name() -> ReleaseName {
    ReleaseName::Named("web".to_owned())
}

#[test]
fn install_and_upgrade_build_what_the_literals_build() {
    let chart_path = ChartPathOptions {
        version: Some("1.2.3".to_owned()),
        ..ChartPathOptions::default()
    };
    let labels = BTreeMap::from([("team".to_owned(), "a".to_owned())]);

    assert_builds! {
        "install": Install::builder(name(), chart())
            .chart_path(chart_path.clone())
            .values(Values::new().set("a", 1))
            .create_namespace(true)
            .description("first")
            .dry_run(DryRun::Client)
            .force(Force::Replace)
            .labels([("team", "a")])
            .post_renderer("kustomize")
            .post_renderer_args(["--flag"])
            .timeout(Duration::from_secs(30))
            .wait(WaitStrategy::Watcher)
            .server_side(true)
            .replace(true)
            .build()
            => Install {
                chart_path: chart_path.clone(),
                values: Values::new().set("a", 1),
                create_namespace: true,
                description: Some("first".to_owned()),
                dry_run: Some(DryRun::Client),
                force: Some(Force::Replace),
                labels: labels.clone(),
                post_renderer: Some("kustomize".to_owned()),
                post_renderer_args: vec!["--flag".to_owned()],
                timeout: Some(Duration::from_secs(30)),
                wait: Some(WaitStrategy::Watcher),
                server_side: Some(true),
                replace: true,
                ..Install::new(name(), chart())
            };
        "install defaults": Install::builder(name(), chart()).build() => Install::new(name(), chart());
        "install maybe setter": Install::builder(name(), chart()).maybe_description(None::<String>).build()
            => Install::new(name(), chart());
        "upgrade": Upgrade::builder("web", chart())
            .chart_path(chart_path.clone())
            .install(true)
            .history_max(5)
            .values_mode(ValuesMode::Reuse)
            .server_side(ServerSide::Auto)
            .cleanup_on_fail(true)
            .label("team", "a")
            .no_hooks(true)
            .build()
            => Upgrade {
                chart_path,
                install: true,
                history_max: Some(5),
                values_mode: Some(ValuesMode::Reuse),
                server_side: Some(ServerSide::Auto),
                cleanup_on_fail: true,
                labels,
                no_hooks: true,
                ..Upgrade::new("web", chart())
            };
        "upgrade defaults": Upgrade::builder("web", chart()).build() => Upgrade::new("web", chart());
    }
}

#[test]
fn install_and_upgrade_collections_add_and_replace() {
    let install = || Install::builder(name(), chart());
    let upgrade = || Upgrade::builder("web", chart());

    assert_vec_setters!(
        install(),
        post_renderer_args,
        post_renderer_arg,
        post_renderer_args,
        String,
        [],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        upgrade(),
        post_renderer_args,
        post_renderer_arg,
        post_renderer_args,
        String,
        [],
        ["a", "b", "c"]
    );

    for labels in [
        install().label("a", "1").label("b", "2").build().labels,
        upgrade().label("a", "1").label("b", "2").build().labels,
    ] {
        assert_eq!(
            labels,
            BTreeMap::from([
                ("a".to_owned(), "1".to_owned()),
                ("b".to_owned(), "2".to_owned())
            ])
        );
    }

    assert_eq!(
        install()
            .label("old", "x")
            .labels([("a", "1")])
            .build()
            .labels,
        BTreeMap::from([("a".to_owned(), "1".to_owned())]),
        "labels replaces"
    );
    assert_eq!(
        upgrade()
            .label("old", "x")
            .labels(BTreeMap::from([("a", "1")]))
            .build()
            .labels,
        BTreeMap::from([("a".to_owned(), "1".to_owned())]),
        "labels replaces"
    );
}

#[test]
fn lifecycle_commands_build_what_the_literals_build() {
    assert_builds! {
        "rollback": Rollback::builder("web")
            .revision(Revision(2))
            .cleanup_on_fail(true)
            .history_max(3)
            .server_side(ServerSide::Disabled)
            .wait_for_jobs(true)
            .build()
            => Rollback {
                revision: Some(Revision(2)),
                cleanup_on_fail: true,
                history_max: Some(3),
                server_side: Some(ServerSide::Disabled),
                wait_for_jobs: true,
                ..Rollback::new("web")
            };
        "uninstall": Uninstall::builder("web")
            .release("db")
            .cascade(Cascade::Orphan)
            .keep_history(true)
            .timeout(Duration::from_secs(9))
            .build()
            => Uninstall {
                releases: vec!["web".to_owned(), "db".to_owned()],
                cascade: Some(Cascade::Orphan),
                keep_history: true,
                timeout: Some(Duration::from_secs(9)),
                ..Uninstall::new("web")
            };
        "uninstall defaults": Uninstall::builder("web").build() => Uninstall::new("web");
        "test": Test::builder("web").add_filter("name=smoke").logs(true).build()
            => Test { filter: vec!["name=smoke".to_owned()], logs: true, ..Test::new("web") };
        "history": History::builder("web").max(10).show_rollback_revision(true).build()
            => History { max: Some(10), show_rollback_revision: true, ..History::new("web") };
        "list": List::builder().all_namespaces(true).filter("^web").max(5).uninstalled(true).build()
            => List {
                all_namespaces: true,
                filter: Some("^web".to_owned()),
                max: Some(5),
                uninstalled: true,
                ..List::default()
            };
        "list defaults": List::builder().build() => List::new();
    }
}

#[test]
fn lifecycle_collections_add_and_replace() {
    assert_vec_setters!(
        Uninstall::builder("first"),
        releases,
        release,
        releases,
        String,
        ["first"],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        Test::builder("web"),
        filter,
        add_filter,
        filter,
        String,
        [],
        ["a=b", "c=d", "e=f"]
    );
}

#[test]
fn read_commands_build_what_the_literals_build() {
    assert_builds! {
        "status": Status::builder("web").revision(Revision(3)).build()
            => Status { revision: Some(Revision(3)), ..Status::new("web") };
        "manifest": GetManifest::builder("web").revision(Revision(3)).build()
            => GetManifest { revision: Some(Revision(3)), ..GetManifest::new("web") };
        "hooks": GetHooks::builder("web").revision(Revision(3)).build()
            => GetHooks { revision: Some(Revision(3)), ..GetHooks::new("web") };
        "notes": GetNotes::builder("web").revision(Revision(3)).build()
            => GetNotes { revision: Some(Revision(3)), ..GetNotes::new("web") };
        "metadata": GetMetadata::builder("web").revision(Revision(3)).build()
            => GetMetadata { revision: Some(Revision(3)), ..GetMetadata::new("web") };
        "all": GetAll::builder("web").template("{{ .Release.Name }}").revision(Revision(3)).build()
            => GetAll {
                revision: Some(Revision(3)),
                template: Some("{{ .Release.Name }}".to_owned()),
                ..GetAll::new("web")
            };
        "values": GetValues::builder("web").all(true).build()
            => GetValues { all: true, ..GetValues::new("web") };
        "values defaults": GetValues::builder("web").build() => GetValues::new("web");
    }
}
