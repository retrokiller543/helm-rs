use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use super::{Invocation, go_duration, without_registry_lines};
use crate::options::{Color, Driver, GlobalOptions};
use crate::values::Values;

type Mutate = fn(&mut GlobalOptions);
type Row<'a> = (Mutate, &'a [&'a str], &'a [(&'a str, &'a str)]);

fn strings(items: &[OsString]) -> Vec<String> {
    items
        .iter()
        .map(|i| i.to_string_lossy().into_owned())
        .collect()
}

fn env_pairs(inv: &Invocation) -> Vec<(String, String)> {
    inv.env
        .iter()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            )
        })
        .collect()
}

#[test]
#[allow(clippy::too_many_lines, reason = "one table row per option")]
fn every_global_option_maps_to_its_flag_or_env() {
    let table: Vec<Row> = vec![
        (|_| {}, &[], &[]),
        (
            |o| o.kubeconfig = Some(PathBuf::from("/k")),
            &["--kubeconfig", "/k"],
            &[],
        ),
        (
            |o| o.kube_context = Some("ctx".into()),
            &["--kube-context", "ctx"],
            &[],
        ),
        (
            |o| o.namespace = Some("ns".into()),
            &["--namespace", "ns"],
            &[],
        ),
        (
            |o| o.kube_apiserver = Some("https://a".into()),
            &["--kube-apiserver", "https://a"],
            &[],
        ),
        (
            |o| o.kube_as_user = Some("u".into()),
            &["--kube-as-user", "u"],
            &[],
        ),
        (
            |o| o.kube_as_group = vec!["g1".into(), "g2".into()],
            &["--kube-as-group", "g1", "--kube-as-group", "g2"],
            &[],
        ),
        (
            |o| o.kube_ca_file = Some(PathBuf::from("/ca")),
            &["--kube-ca-file", "/ca"],
            &[],
        ),
        (
            |o| o.kube_insecure_skip_tls_verify = true,
            &["--kube-insecure-skip-tls-verify"],
            &[],
        ),
        (
            |o| o.kube_tls_server_name = Some("sn".into()),
            &["--kube-tls-server-name", "sn"],
            &[],
        ),
        (
            |o| o.kube_token = Some("tok".into()),
            &[],
            &[("HELM_KUBETOKEN", "tok")],
        ),
        (|o| o.qps = Some(2.5), &["--qps", "2.5"], &[]),
        (|o| o.burst_limit = Some(-1), &["--burst-limit", "-1"], &[]),
        (|o| o.debug = true, &["--debug"], &[]),
        (|o| o.color = Some(Color::Never), &["--color", "never"], &[]),
        (
            |o| o.color = Some(Color::Always),
            &["--color", "always"],
            &[],
        ),
        (
            |o| o.registry_config = Some(PathBuf::from("/r")),
            &["--registry-config", "/r"],
            &[],
        ),
        (
            |o| o.repository_config = Some(PathBuf::from("/rc")),
            &["--repository-config", "/rc"],
            &[],
        ),
        (
            |o| o.repository_cache = Some(PathBuf::from("/rca")),
            &["--repository-cache", "/rca"],
            &[],
        ),
        (
            |o| o.content_cache = Some(PathBuf::from("/cc")),
            &["--content-cache", "/cc"],
            &[],
        ),
        (
            |o| o.cache_home = Some(PathBuf::from("/ch")),
            &[],
            &[("HELM_CACHE_HOME", "/ch")],
        ),
        (
            |o| o.config_home = Some(PathBuf::from("/cf")),
            &[],
            &[("HELM_CONFIG_HOME", "/cf")],
        ),
        (
            |o| o.data_home = Some(PathBuf::from("/d")),
            &[],
            &[("HELM_DATA_HOME", "/d")],
        ),
        (
            |o| o.driver = Some(Driver::ConfigMap),
            &[],
            &[("HELM_DRIVER", "configmap")],
        ),
        (
            |o| o.driver_sql_connection_string = Some("pg://x".into()),
            &[],
            &[("HELM_DRIVER_SQL_CONNECTION_STRING", "pg://x")],
        ),
        (
            |o| o.max_history = Some(5),
            &[],
            &[("HELM_MAX_HISTORY", "5")],
        ),
        (
            |o| o.plugins = Some(PathBuf::from("/p")),
            &[],
            &[("HELM_PLUGINS", "/p")],
        ),
        (|o| o.no_plugins = true, &[], &[("HELM_NO_PLUGINS", "1")]),
        (
            |o| o.memory_driver_data = vec![PathBuf::from("/a"), PathBuf::from("/b")],
            &[],
            &[("HELM_MEMORY_DRIVER_DATA", "/a:/b")],
        ),
    ];

    for (mutate, args, env) in table {
        let mut options = GlobalOptions::default();
        let mut inv = Invocation::default();

        mutate(&mut options);
        inv.globals(&options).expect("globals");

        assert_eq!(strings(&inv.args), args, "{options:?}");
        assert_eq!(
            env_pairs(&inv),
            env.iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect::<Vec<_>>(),
            "{options:?}"
        );
    }
}

#[test]
fn values_follow_helms_precedence_and_keep_secrets_out_of_argv() {
    let values = Values::new()
        .set_literal("l", "1")
        .set_file("f", "/v.txt")
        .set_string("s", "2")
        .set("a.b", 3)
        .set_json("j", &json!({"x": 1}))
        .url("https://h/values.yaml")
        .json(json!({"password": "hunter2"}))
        .file("/one.yaml");
    let mut inv = Invocation::default();

    inv.values(&values).expect("values");

    let args = strings(&inv.args);
    let temp = args[3].clone();

    assert_eq!(
        [&args[0..3], &args[4..]].concat(),
        [
            "-f",
            "https://h/values.yaml",
            "-f",
            "-f",
            "/one.yaml",
            "--set-json",
            "j={\"x\":1}",
            "--set",
            "a.b=3",
            "--set-string",
            "s=2",
            "--set-file",
            "f=/v.txt",
            "--set-literal",
            "l=1"
        ]
    );
    assert!(!args.join(" ").contains("hunter2"));
    assert_eq!(
        std::fs::read_to_string(&temp).expect("temp file"),
        r#"{"password":"hunter2"}"#
    );
    assert_eq!(
        std::fs::metadata(&temp)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

#[test]
fn go_durations_use_the_coarsest_exact_unit() {
    let table = [
        (Duration::from_secs(300), "300s"),
        (Duration::ZERO, "0s"),
        (Duration::from_millis(1500), "1500ms"),
        (Duration::from_nanos(1500), "1500ns"),
    ];

    for (duration, text) in table {
        assert_eq!(go_duration(duration), text);
    }
}

#[test]
fn registry_lines_before_json_are_skipped() {
    let json = "{\"name\":\"web\"}";
    let cases = [
        (json.to_owned(), json),
        (
            format!("Pulled: ghcr.io/traefik/helm/traefik:43.0.0\nDigest: sha256:abc\n{json}"),
            json,
        ),
        (
            format!("\nPulled: r:1\r\nDigest: sha256:abc\r\n{json}\n"),
            "{\"name\":\"web\"}\n",
        ),
        ("Pulled: r:1\nDigest: sha256:abc".to_owned(), ""),
    ];

    for (stdout, expected) in cases {
        assert_eq!(without_registry_lines(&stdout), expected, "{stdout:?}");
    }
}
