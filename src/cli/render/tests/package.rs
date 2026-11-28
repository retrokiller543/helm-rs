use std::path::PathBuf;

use super::capture;
use crate::cli::CliCommand;
use crate::cli::testing::{FlagRow, build, build_error, check, check_flags};
use crate::command::{Package, Passphrase};
use crate::error::Error;

#[test]
fn package_flags_map_to_argv() {
    let table: [FlagRow<Package>; 16] = [
        ("none", |_| {}, &[]),
        (
            "app-version",
            |c| c.app_version = Some("9".into()),
            &["--app-version", "9"],
        ),
        (
            "ca-file",
            |c| c.ca_file = Some("/ca.pem".into()),
            &["--ca-file", "/ca.pem"],
        ),
        (
            "cert-file",
            |c| c.cert_file = Some("/c.pem".into()),
            &["--cert-file", "/c.pem"],
        ),
        (
            "dependency-update",
            |c| c.dependency_update = true,
            &["--dependency-update"],
        ),
        (
            "destination",
            |c| c.destination = Some("out".into()),
            &["--destination", "out"],
        ),
        (
            "insecure-skip-tls-verify",
            |c| c.insecure_skip_tls_verify = true,
            &["--insecure-skip-tls-verify"],
        ),
        ("key", |c| c.key = Some("me".into()), &["--key", "me"]),
        (
            "key-file",
            |c| c.key_file = Some("/k.pem".into()),
            &["--key-file", "/k.pem"],
        ),
        (
            "keyring",
            |c| c.keyring = Some("/secring.gpg".into()),
            &["--keyring", "/secring.gpg"],
        ),
        (
            "passphrase file",
            |c| c.passphrase = Some(Passphrase::File("/pass".into())),
            &["--passphrase-file", "/pass"],
        ),
        (
            "passphrase stdin",
            |c| c.passphrase = Some(Passphrase::Stdin("s3cret".into())),
            &["--passphrase-file", "-"],
        ),
        ("plain-http", |c| c.plain_http = true, &["--plain-http"]),
        (
            "sign",
            |c| {
                c.sign = true;
                c.key = Some("me".into());
            },
            &["--key", "me", "--sign"],
        ),
        (
            "username",
            |c| c.username = Some("robot".into()),
            &["--username", "robot"],
        ),
        (
            "version",
            |c| c.version = Some("2.0.0".into()),
            &["--version", "2.0.0"],
        ),
    ];

    check_flags(&Package::new("./web"), &["package", "./web"], &[], &table);
}

#[test]
fn package_takes_several_charts() {
    let command = Package {
        charts: vec!["./a".into(), "./b".into()],
        ..Package::new("x")
    };

    check(vec![(command, &["package", "./a", "./b"], None)]);
}

#[test]
fn package_passphrase_travels_on_stdin_never_in_argv() {
    let command = Package {
        sign: true,
        key: Some("me".into()),
        passphrase: Some(Passphrase::Stdin("s3cret".into())),
        ..Package::new("./web")
    };
    let built = build(&command);

    assert_eq!(built.stdin.as_deref(), Some("s3cret"));
    assert!(built.args.iter().all(|arg| !arg.contains("s3cret")));
}

#[test]
fn package_rejects_what_helm_would_misread() {
    let table = [
        Package {
            charts: Vec::new(),
            ..Package::new("x")
        },
        Package {
            sign: true,
            ..Package::new("x")
        },
        Package {
            passphrase: Some(Passphrase::Stdin("two\nlines".into())),
            ..Package::new("x")
        },
    ];

    for command in table {
        assert!(matches!(build_error(&command), Error::InvalidCommand(_)));
    }
}

#[test]
fn package_returns_the_archives_helm_reports() {
    let command = Package {
        charts: vec!["lint/clean".into(), "lint/info".into()],
        ..Package::new("x")
    };
    let paths = command.parse(capture("package.stdout")).expect("parses");

    assert_eq!(
        paths,
        [
            PathBuf::from("pkout/clean-0.1.0.tgz"),
            PathBuf::from("pkout/info-0.1.0.tgz")
        ]
    );
    assert!(matches!(
        Package::new("x").parse(capture("package.stdout")),
        Err(Error::Parse { .. })
    ));
}
