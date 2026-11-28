use std::path::PathBuf;

use super::capture;
use crate::cli::CliCommand;
use crate::cli::testing::{
    FlagRow, build, build_error, chart_with, check, check_flags, invocation, registry_auths,
};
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
fn package_password_goes_to_one_registry_config_for_the_oci_hosts_of_every_chart() {
    let one = chart_with("  - {name: a, version: 1.0.0, repository: 'oci://one.example:5000/c'}\n");
    let two = chart_with(
        "  - {name: b, version: 1.0.0, repository: 'oci://two.example/c'}\n  \
         - {name: d, version: 1.0.0, repository: 'https://plain.example'}\n",
    );
    let command = Package {
        charts: vec![one.path().to_owned(), two.path().to_owned()],
        username: Some("alice".into()),
        password: Some("s3cret".into()),
        ..Package::new("x")
    };
    let inv = invocation(&command);
    let args = build(&command).args;
    let (auths, mode) = registry_auths(&inv);

    assert_eq!(
        auths,
        [
            ("one.example:5000".to_owned(), "YWxpY2U6czNjcmV0".to_owned()),
            ("two.example".to_owned(), "YWxpY2U6czNjcmV0".to_owned()),
        ]
    );
    assert_eq!(mode, 0o600);
    assert_eq!(args.iter().filter(|a| *a == "--registry-config").count(), 1);
    assert!(args.iter().all(|arg| !arg.contains("s3cret")));
    assert!(!args.contains(&"--username".to_owned()));
    assert!(!args.contains(&"--password".to_owned()));
}

#[test]
fn package_password_needs_a_username_and_an_oci_dependency() {
    let plain = chart_with("  - {name: d, version: 1.0.0, repository: 'https://plain.example'}\n");
    let oci = chart_with("  - {name: a, version: 1.0.0, repository: 'oci://one.example/c'}\n");

    for (dir, username) in [(&plain, Some("alice")), (&oci, None)] {
        let error = build_error(&Package {
            username: username.map(Into::into),
            password: Some("s3cret".into()),
            ..Package::new(dir.path())
        });

        assert!(matches!(error, Error::InvalidCommand(_)), "{error:?}");
        assert!(!error.to_string().contains("s3cret"));
    }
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
