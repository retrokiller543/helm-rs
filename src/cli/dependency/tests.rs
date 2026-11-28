use std::path::PathBuf;

use super::*;
use crate::cli::chart_rows::capture;
use crate::cli::testing::{
    FlagRow, argv, build_error, chart_with, check_flags, invocation, registry_auths,
};

fn options_rows() -> Vec<FlagRow<DependencyBuild>> {
    vec![
        ("verify", |c| c.options.verify = true, &["--verify"]),
        (
            "keyring",
            |c| c.options.keyring = Some(PathBuf::from("/k.gpg")),
            &["--keyring", "/k.gpg"],
        ),
        (
            "skip-refresh",
            |c| c.options.skip_refresh = true,
            &["--skip-refresh"],
        ),
        (
            "username",
            |c| c.options.username = Some("alice".into()),
            &["--username", "alice"],
        ),
        (
            "cert-file",
            |c| c.options.cert_file = Some(PathBuf::from("/c.pem")),
            &["--cert-file", "/c.pem"],
        ),
        (
            "key-file",
            |c| c.options.key_file = Some(PathBuf::from("/k.pem")),
            &["--key-file", "/k.pem"],
        ),
        (
            "ca-file",
            |c| c.options.ca_file = Some(PathBuf::from("/ca.pem")),
            &["--ca-file", "/ca.pem"],
        ),
        (
            "insecure-skip-tls-verify",
            |c| c.options.insecure_skip_tls_verify = true,
            &["--insecure-skip-tls-verify"],
        ),
        (
            "plain-http",
            |c| c.options.plain_http = true,
            &["--plain-http"],
        ),
    ]
}

#[test]
fn build_and_update_map_every_flag() {
    check_flags(
        &DependencyBuild::new("chart"),
        &["dependency", "build", "chart"],
        &[],
        &options_rows(),
    );

    let update = DependencyUpdate::new("chart");
    let rows: Vec<FlagRow<DependencyUpdate>> = vec![
        ("verify", |c| c.options.verify = true, &["--verify"]),
        (
            "skip-refresh",
            |c| c.options.skip_refresh = true,
            &["--skip-refresh"],
        ),
    ];

    check_flags(&update, &["dependency", "update", "chart"], &[], &rows);
}

#[test]
fn list_asks_for_untruncated_cells() {
    assert_eq!(
        argv(&DependencyList::new("chart")),
        [
            "dependency",
            "list",
            "chart",
            "--max-col-width",
            "4294967295"
        ]
    );
}

#[test]
fn a_dependency_password_goes_to_the_registry_config_of_every_oci_host() {
    let dir = chart_with(
        "  - {name: a, version: 1.0.0, repository: 'oci://one.example:5000/charts'}\n  \
         - {name: b, version: 1.0.0, repository: 'oci://two.example/charts'}\n  \
         - {name: c, version: 1.0.0, repository: 'oci://one.example:5000/other'}\n  \
         - {name: d, version: 1.0.0, repository: 'https://plain.example'}\n",
    );
    let mut command = DependencyUpdate::new(dir.path());

    command.options.username = Some("alice".into());
    command.options.password = Some("s3cret".into());
    command.options.verify = true;

    let inv = invocation(&command);
    let args = argv(&command);
    let (auths, mode) = registry_auths(&inv);

    assert_eq!(
        auths,
        [
            ("one.example:5000".to_owned(), "YWxpY2U6czNjcmV0".to_owned()),
            ("two.example".to_owned(), "YWxpY2U6czNjcmV0".to_owned()),
        ]
    );
    assert_eq!(mode, 0o600);
    assert_eq!(
        inv.args
            .iter()
            .filter(|arg| *arg == "--registry-config")
            .count(),
        1
    );
    assert_eq!(args.iter().filter(|arg| *arg == "--verify").count(), 1);
    assert!(!args.join(" ").contains("s3cret"));
    assert!(!args.contains(&"--username".to_owned()));
    assert!(inv.stdin.is_none());
}

#[test]
fn a_dependency_password_needs_an_oci_dependency_and_a_username() {
    let plain = chart_with("  - {name: d, version: 1.0.0, repository: 'https://plain.example'}\n");
    let oci = chart_with("  - {name: a, version: 1.0.0, repository: 'oci://one.example/c'}\n");

    for (dir, username) in [(&plain, Some("alice")), (&oci, None)] {
        let mut command = DependencyBuild::new(dir.path());

        command.options.username = username.map(Into::into);
        command.options.password = Some("s3cret".into());

        let error = build_error(&command);

        assert!(matches!(error, Error::InvalidCommand(_)), "{error:?}");
        assert!(!error.to_string().contains("s3cret"));
    }
}

#[test]
fn the_listing_is_parsed_from_real_captures() {
    use DependencyStatus::{
        BadPattern, InvalidVersion, Misnamed, Missing, Ok, TooManyMatches, Unpacked, WrongVersion,
    };

    let list = DependencyList::new("c");
    let table = [
        (
            "dependency-list.txt",
            vec![
                ("demo", "0.1.0", "file://../demo", Ok),
                ("bare", "0.1.0", "file://../bare", Unpacked),
                (
                    "gone",
                    "1.0.0",
                    "https://charts.example.com/stable",
                    Missing,
                ),
                ("wrong", ">=2.0.0", "file://../wrong", WrongVersion),
            ],
            vec!["WARNING: \"deps/charts/extra\" is not in Chart.yaml."],
        ),
        (
            "dependency-list-odd.txt",
            vec![
                ("misnamed", "1.0.0", "file://../misnamed", Misnamed),
                (
                    "badver",
                    "not-a-constraint",
                    "file://../badver",
                    InvalidVersion,
                ),
                ("many", "1.0.0", "file://../many", TooManyMatches),
                ("bad[pattern", "1.0.0", "file://../x", BadPattern),
            ],
            vec!["WARNING: \"odd/charts/misnamed-1.0.0.tgz\" is not in Chart.yaml."],
        ),
        (
            "dependency-list-none.txt",
            vec![],
            vec!["WARNING: no dependencies at bare/charts"],
        ),
    ];

    for (file, rows, warnings) in table {
        let listing = list.parse(capture(file)).expect(file);
        let got: Vec<_> = listing
            .dependencies
            .iter()
            .map(|d| {
                (
                    d.name.as_str(),
                    d.version.as_str(),
                    d.repository.as_str(),
                    d.status,
                )
            })
            .collect();

        assert_eq!(got, rows, "{file}");
        assert_eq!(listing.warnings, warnings, "{file}");
    }
}

#[test]
fn every_status_helm_prints_is_known_and_a_malformed_table_is_an_error() {
    let statuses = [
        "ok",
        "unpacked",
        "missing",
        "wrong version",
        "invalid version",
        "corrupt",
        "misnamed",
        "too many matches",
        "bad pattern",
    ];

    for status in statuses {
        assert!(DependencyStatus::from_helm(status).is_some(), "{status}");
    }

    assert_eq!(DependencyStatus::from_helm("fine"), None);

    let header = "NAME\tVERSION\tREPOSITORY\tSTATUS\n";
    let empty_repository = parse_listing(&format!("{header}a\t1\t\tok\n")).expect("empty cell");

    assert_eq!(empty_repository.dependencies[0].repository, "");
    assert!(parse_listing(&format!("{header}a\t1\tok\n")).is_err());
    assert!(parse_listing(&format!("{header}a\t1\tr\tfine\n")).is_err());
    assert_eq!(
        parse_listing("").expect("empty"),
        DependencyListing::default()
    );
}
