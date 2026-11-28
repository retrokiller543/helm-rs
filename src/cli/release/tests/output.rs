use super::*;
use crate::cli::release::read::parse_notes;

#[test]
fn install_and_upgrade_output_is_a_release() {
    let installed = install()
        .parse(fixture("install-dry-run.json"))
        .expect("install");
    let upgraded = upgrade()
        .parse(fixture("upgrade-dry-run.json"))
        .expect("upgrade");
    let status = Status::new("myrel")
        .parse(fixture("status.json"))
        .expect("status");

    assert_eq!(installed.name, "myrel");
    assert_eq!(installed.version, Revision(1));
    assert_eq!(installed.hooks.len(), 3);
    assert_eq!(installed.info.expect("info").status, State::PendingInstall);
    assert_eq!(upgraded.version, Revision(3));
    assert_eq!(upgraded.info.expect("info").status, State::PendingUpgrade);
    assert_eq!(status.version, Revision(2));
    assert!(status.chart.is_none());
    assert_eq!(status.info.expect("info").status, State::Deployed);
    assert!(install().parse("not json".into()).is_err());
}

#[test]
fn history_output_has_typed_revisions_and_times() {
    let entries = History::new("myrel")
        .parse(fixture("history.json"))
        .expect("history");

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].revision, Revision(1));
    assert_eq!(entries[0].status, State::Superseded);
    assert_eq!(entries[0].chart, "probe-0.1.0");
    assert_eq!(entries[0].app_version, "1.0.0");
    assert_eq!(entries[1].status, State::Deployed);
    assert_eq!(entries[1].rollback_revision, Revision(0));
    assert_eq!(
        entries[1].updated.expect("time").to_string(),
        "2026-11-27T19:51:47.850690633Z"
    );
}

#[test]
fn list_output_parses_string_revisions_and_go_times() {
    let items = List::new().parse(fixture("list.json")).expect("list");
    let never = r#"[{"name":"n","namespace":"d","revision":"7","updated":"-","status":"unknown","chart":"MISSING","app_version":"MISSING"}]"#;
    let utc = r#"[{"name":"n","namespace":"d","revision":"7","updated":"2020-06-18 14:17:46.125134977 +0000 UTC","status":"deployed","chart":"a-1","app_version":"1"}]"#;

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "broken");
    assert_eq!(items[0].status, State::Failed);
    assert_eq!(items[1].revision, Revision(2));
    assert_eq!(items[1].namespace, "helm-rs-seed");
    assert_eq!(
        items[1].updated.expect("time").to_string(),
        "2026-11-27T19:51:47.850690633Z"
    );
    assert_eq!(
        List::new().parse(never.into()).expect("never")[0].updated,
        None
    );
    assert_eq!(
        List::new().parse(utc.into()).expect("utc")[0]
            .updated
            .expect("time")
            .to_string(),
        "2020-06-18T14:17:46.125134977Z"
    );
    assert_eq!(List::new().parse("[]".into()).expect("empty").len(), 0);
    assert!(List::new().parse(r#"[{"name":"n","namespace":"d","revision":"x","updated":"-","status":"","chart":"","app_version":""}]"#.into()).is_err());
}

#[test]
fn get_metadata_lists_the_dependencies_under_their_alias() {
    let metadata = GetMetadata::new("deps")
        .parse(fixture("get-metadata-deps.json"))
        .expect("metadata");
    let [dependency] = metadata.dependencies.as_slice() else {
        panic!("one dependency: {:?}", metadata.dependencies);
    };

    assert_eq!(metadata.chart, "parent");
    assert_eq!(metadata.labels["owner"], "helm");
    assert_eq!(metadata.labels["status"], "deployed");
    assert_eq!(
        metadata.deployed_at.expect("time").to_string(),
        "2026-11-28T06:21:09Z"
    );
    assert_eq!(dependency.name, "inner");
    assert_eq!(dependency.alias, "inner");
    assert_eq!(dependency.version, "0.1.0");
    assert_eq!(dependency.repository, "file://../probe");
    assert_eq!(dependency.condition, "inner.enabled");
    assert_eq!(dependency.tags, ["backend"]);
    assert!(dependency.enabled);
    assert_eq!(
        dependency.import_values,
        [json!({"child": "message", "parent": "imported"})]
    );
}

#[test]
fn get_outputs_are_typed() {
    let metadata = GetMetadata::new("myrel")
        .parse(fixture("get-metadata.json"))
        .expect("metadata");
    let user = GetValues::new("myrel")
        .parse(fixture("get-values.json"))
        .expect("values");
    let all = GetValues::new("myrel")
        .parse(fixture("get-values-all.json"))
        .expect("all");
    let manifest = GetManifest::new("myrel")
        .parse(fixture("get-manifest.yaml"))
        .expect("manifest");
    let hooks = GetHooks::new("myrel")
        .parse(fixture("get-hooks.yaml"))
        .expect("hooks");
    let notes = GetNotes::new("myrel")
        .parse(fixture("get-notes.txt"))
        .expect("notes");

    assert_eq!(metadata.name, "myrel");
    assert_eq!(metadata.chart, "probe");
    assert_eq!(metadata.app_version, "1.0.0");
    assert_eq!(metadata.revision, Revision(2));
    assert_eq!(metadata.status, State::Deployed);
    assert_eq!(metadata.apply_method, Some(ApplyMethod::ServerSide));
    assert_eq!(
        metadata.deployed_at.expect("time").to_string(),
        "2026-11-27T19:51:47Z"
    );
    assert_eq!(user, json!({"message": "updated"}));
    assert_eq!(all["message"], "updated");
    assert_eq!(all["failHook"], false);
    assert_ne!(manifest.objects.len(), 0);
    assert!(manifest.objects.iter().all(|o| o.source.is_some()));
    assert_eq!(
        hooks.iter().map(|h| h.name.as_str()).collect::<Vec<_>>(),
        ["myrel-pre", "myrel-probe"]
    );
    assert_eq!(hooks[0].weight, -5);
    assert!(notes.starts_with("message is updated"));
    assert_eq!(
        Some(notes.as_str()),
        Status::new("myrel")
            .parse(fixture("status.json"))
            .expect("status")
            .info
            .as_ref()
            .map(|info| info.notes.as_str())
    );
}

#[test]
fn notes_text_loses_its_heading_and_an_empty_release_has_none() {
    assert_eq!(parse_notes("").expect("empty"), "");
    assert_eq!(parse_notes("NOTES:\nhello\n").expect("notes"), "hello");
    assert!(parse_notes("hello\n").is_err());
}

#[test]
fn text_outputs_pass_through_and_silent_commands_return_unit() {
    let text = fixture("test.txt");

    assert_eq!(Test::new("myrel").parse(text.clone()).expect("test"), text);
    assert_eq!(
        GetAll::new("myrel")
            .parse(fixture("get-all.txt"))
            .expect("all"),
        fixture("get-all.txt")
    );
    Rollback::new("a")
        .parse(fixture("rollback-dry-run.txt"))
        .expect("rollback");
    Uninstall::new("a")
        .parse(fixture("uninstall-dry-run.txt"))
        .expect("uninstall");
}
