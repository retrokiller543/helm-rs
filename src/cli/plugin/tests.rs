use std::path::PathBuf;

use super::parse_plugins;
use crate::cli::CliCommand;
use crate::cli::testing::{Row, build, build_error, check};
use crate::command::{
    Passphrase, PluginInstall, PluginList, PluginPackage, PluginUninstall, PluginUpdate,
    PluginVerify,
};
use crate::error::Error;

const LIST: &str = include_str!("../../../tests/fixtures/commands/plugin/list.txt");

#[test]
fn plugin_install_maps_every_flag() {
    let table: Vec<Row<PluginInstall>> = vec![
        (
            PluginInstall::new("./p"),
            &["plugin", "install", "./p"],
            None,
        ),
        (
            PluginInstall {
                version: Some("^1".into()),
                keyring: Some(PathBuf::from("/ring")),
                cert_file: Some(PathBuf::from("/c")),
                key_file: Some(PathBuf::from("/k")),
                ca_file: Some(PathBuf::from("/ca")),
                insecure_skip_tls_verify: true,
                plain_http: true,
                username: Some("me".into()),
                verify: false,
                ..PluginInstall::new("oci://r/p")
            },
            &[
                "plugin",
                "install",
                "oci://r/p",
                "--version",
                "^1",
                "--keyring",
                "/ring",
                "--cert-file",
                "/c",
                "--key-file",
                "/k",
                "--ca-file",
                "/ca",
                "--insecure-skip-tls-verify",
                "--plain-http",
                "--username",
                "me",
                "--verify=false",
            ],
            None,
        ),
    ];

    check(table);
}

#[test]
fn plugin_list_filters_by_type() {
    check(vec![
        (PluginList::default(), &["plugin", "list"], None),
        (
            PluginList {
                kind: Some("getter/v1".into()),
            },
            &["plugin", "list", "--type", "getter/v1"],
            None,
        ),
    ]);
}

#[test]
fn plugin_package_maps_every_flag_and_the_passphrase_travels_on_stdin() {
    let stdin = PluginPackage {
        passphrase: Some(Passphrase::Stdin("pw".into())),
        ..PluginPackage::new("./p")
    };
    let table: Vec<Row<PluginPackage>> = vec![
        (
            PluginPackage::new("./p"),
            &["plugin", "package", "./p"],
            None,
        ),
        (
            PluginPackage {
                destination: Some(PathBuf::from("out")),
                sign: false,
                key: Some("me".into()),
                keyring: Some(PathBuf::from("/ring")),
                passphrase: Some(Passphrase::File(PathBuf::from("/pass"))),
                ..PluginPackage::new("./p")
            },
            &[
                "plugin",
                "package",
                "./p",
                "--destination",
                "out",
                "--key",
                "me",
                "--keyring",
                "/ring",
                "--sign=false",
                "--passphrase-file",
                "/pass",
            ],
            None,
        ),
        (
            stdin.clone(),
            &["plugin", "package", "./p", "--passphrase-file", "-"],
            Some("pw"),
        ),
    ];

    check(table);
    assert!(!build(&stdin).args.contains(&"pw".to_owned()));
}

#[test]
fn named_plugin_commands_and_verify_map_their_arguments() {
    check(vec![(
        PluginUninstall::new(["a", "b"]),
        &["plugin", "uninstall", "a", "b"],
        None,
    )]);
    check(vec![(
        PluginUpdate::new(["a"]),
        &["plugin", "update", "a"],
        None,
    )]);
    check(vec![
        (
            PluginVerify::new("p.tgz"),
            &["plugin", "verify", "p.tgz"],
            None,
        ),
        (
            PluginVerify {
                keyring: Some(PathBuf::from("/ring")),
                ..PluginVerify::new("p.tgz")
            },
            &["plugin", "verify", "p.tgz", "--keyring", "/ring"],
            None,
        ),
    ]);
    assert!(matches!(
        build_error(&PluginUninstall::new(Vec::<String>::new())),
        Error::InvalidCommand(_)
    ));
    assert!(matches!(
        build_error(&PluginUpdate::new(Vec::<String>::new())),
        Error::InvalidCommand(_)
    ));
}

#[test]
fn the_plugin_table_is_parsed_from_a_real_capture() {
    let plugins = PluginList::default()
        .parse(LIST.to_owned())
        .expect("parses");

    assert_eq!(plugins.len(), 2);
    assert_eq!(plugins[0].name, "hello");
    assert_eq!(plugins[0].version, "0.1.0");
    assert_eq!(plugins[0].kind, "cli/v1");
    assert_eq!(plugins[0].api_version, "v1");
    assert_eq!(plugins[0].provenance, "local dev");
    assert_eq!(plugins[0].source, None);
    assert_eq!(plugins[1].api_version, "legacy");
    assert_eq!(plugins[1].provenance, "unknown");
}

#[test]
fn the_plugin_table_tolerates_empty_cells_and_rejects_other_shapes() {
    let header = "NAME \tVERSION\tTYPE  \tAPIVERSION\tPROVENANCE\tSOURCE \n";
    let blank_version =
        format!("{header}x   \t       \tcli/v1\tv1        \tsigned    \thttps://s/x\n");
    let parsed = parse_plugins(&blank_version).expect("parses");

    assert_eq!(parsed[0].version, "");
    assert_eq!(parsed[0].source.as_deref(), Some("https://s/x"));
    assert_eq!(parse_plugins(header).expect("header only").len(), 0);
    assert!(parse_plugins("").is_err());
    assert!(parse_plugins("NAME\tOTHER\n").is_err());
    assert!(parse_plugins(&format!("{header}a\tb\n")).is_err());
}

fn install_capture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/commands/plugin/{name}",
        env!("CARGO_MANIFEST_DIR")
    );

    std::fs::read_to_string(path).expect("capture")
}

#[test]
fn the_install_output_is_parsed_from_real_captures() {
    let install = PluginInstall::new("./p");
    let signed = install
        .parse(install_capture("install-signed.txt"))
        .expect("signed");
    let verification = signed.verification.expect("verification");

    assert_eq!(signed.name, "hello");
    assert_eq!(
        verification.signed_by,
        ["helm-rs test plain <plain@example.invalid>"]
    );
    assert_eq!(
        verification.fingerprint,
        "8AE6B7E9A038BB3BC854770CEE9433C39DCCC623"
    );
    assert_eq!(
        verification.hash,
        "sha256:c703d420f6c81af94bb767f17b9c666d16c4ec4e3d8698428b20ad61657cd931"
    );

    for file in ["install-dir.txt", "install-unverified.txt"] {
        let installed = install.parse(install_capture(file)).expect(file);

        assert_eq!(installed.name, "hello", "{file}");
        assert_eq!(installed.verification, None, "{file}");
    }

    assert!(
        install
            .parse("Verifying plugin signature...\n".into())
            .is_err()
    );
    assert!(
        install
            .parse("Using Key With Fingerprint: AB\nInstalled plugin: x\n".into())
            .is_err()
    );
}

#[test]
fn the_verify_report_is_parsed_from_a_real_capture() {
    let stdout = "Signed by: helm-rs test plain <plain@example.invalid>\n\
        Using Key With Fingerprint: 8AE6B7E9A038BB3BC854770CEE9433C39DCCC623\n\
        Plugin Hash Verified: sha256:d536\n";
    let verified = PluginVerify::new("p.tgz")
        .parse(stdout.to_owned())
        .expect("parses");

    assert_eq!(
        verified.signed_by,
        ["helm-rs test plain <plain@example.invalid>"]
    );
    assert_eq!(
        verified.fingerprint,
        "8AE6B7E9A038BB3BC854770CEE9433C39DCCC623"
    );
    assert_eq!(verified.hash, "sha256:d536");
    assert!(
        PluginVerify::new("p.tgz")
            .parse("Signed by: x\n".to_owned())
            .is_err()
    );
}
