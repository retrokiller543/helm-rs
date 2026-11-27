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
    assert_eq!(entries[0].chart, "demo-0.1.0");
    assert_eq!(entries[0].app_version, "1.16.0");
    assert_eq!(entries[1].status, State::Deployed);
    assert_eq!(entries[1].rollback_revision, Revision(0));
    assert_eq!(
        entries[1].updated.expect("time").to_string(),
        "2026-11-27T20:00:00.123456789Z"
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
    assert_eq!(items[1].namespace, "prod");
    assert_eq!(
        items[1].updated.expect("time").to_string(),
        "2026-11-27T20:00:00.123456789Z"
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
    assert_eq!(metadata.chart, "demo");
    assert_eq!(metadata.app_version, "1.16.0");
    assert_eq!(metadata.dependencies[0].name, "sub");
    assert_eq!(metadata.revision, Revision(2));
    assert_eq!(metadata.status, State::Deployed);
    assert_eq!(metadata.apply_method, Some(ApplyMethod::ServerSide));
    assert_eq!(
        metadata.deployed_at.expect("time").to_string(),
        "2026-11-27T20:00:00Z"
    );
    assert_eq!(user, json!({"replicaCount": 2}));
    assert_eq!(all["replicaCount"], 2);
    assert_eq!(all["autoscaling"]["enabled"], false);
    assert_ne!(manifest.objects.len(), 0);
    assert!(manifest.objects.iter().all(|o| o.source.is_some()));
    assert_eq!(
        hooks.iter().map(|h| h.name.as_str()).collect::<Vec<_>>(),
        [
            "myrel-demo-post",
            "myrel-demo-test-connection",
            "myrel-demo-migrate"
        ]
    );
    assert_eq!(hooks[2].weight, -5);
    assert!(notes.starts_with("1. Get the application URL"));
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
