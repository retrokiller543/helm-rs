use super::{Dependency, Maintainer, Metadata, is_valid_semver};

/// A table row: name, a tweak of the valid base, and the expected error text.
type Case = (
    &'static str,
    Box<dyn Fn(&mut Metadata)>,
    Option<&'static str>,
);

/// A valid base the table cases tweak.
fn base() -> Metadata {
    Metadata {
        name: "test".into(),
        api_version: "v2".into(),
        version: "1.0".into(),
        chart_type: "application".into(),
        ..Metadata::default()
    }
}

fn dep(name: &str, alias: &str) -> Dependency {
    Dependency {
        name: name.into(),
        alias: alias.into(),
        ..Dependency::default()
    }
}

/// Port of `TestValidate` in Helm's `pkg/chart/v2/metadata_test.go`.
#[test]
fn validate_matches_helm_table() {
    let cases: Vec<Case> = vec![
        ("valid", Box::new(|_| {}), None),
        (
            "no apiVersion",
            Box::new(|m| m.api_version.clear()),
            Some("chart.metadata.apiVersion is required"),
        ),
        (
            "no name",
            Box::new(|m| m.name.clear()),
            Some("chart.metadata.name is required"),
        ),
        (
            "dot name",
            Box::new(|m| m.name = ".".into()),
            Some("chart.metadata.name \".\" is not allowed"),
        ),
        (
            "dotdot name",
            Box::new(|m| m.name = "..".into()),
            Some("chart.metadata.name \"..\" is not allowed"),
        ),
        (
            "path name",
            Box::new(|m| m.name = "../../test".into()),
            Some("chart.metadata.name \"../../test\" is invalid"),
        ),
        (
            "no version",
            Box::new(|m| m.version.clear()),
            Some("chart.metadata.version is required"),
        ),
        (
            "bad type",
            Box::new(|m| m.chart_type = "test".into()),
            Some("chart.metadata.type must be application or library"),
        ),
        (
            "library type",
            Box::new(|m| m.chart_type = "library".into()),
            None,
        ),
        ("empty type", Box::new(|m| m.chart_type.clear()), None),
        (
            "bad version",
            Box::new(|m| m.version = "1.2.3.4".into()),
            Some("chart.metadata.version \"1.2.3.4\" is invalid"),
        ),
        (
            "valid alias",
            Box::new(|m| m.dependencies = vec![Some(dep("dependency", "legal-alias"))]),
            None,
        ),
        (
            "bad alias",
            Box::new(|m| m.dependencies = vec![Some(dep("bad", "illegal alias"))]),
            Some("dependency \"bad\" has disallowed characters in the alias"),
        ),
        (
            "same dependency twice",
            Box::new(|m| m.dependencies = vec![Some(dep("foo", "")), Some(dep("foo", ""))]),
            Some("more than one dependency with name or alias \"foo\""),
        ),
        (
            "alias shadows name",
            Box::new(|m| m.dependencies = vec![Some(dep("foo", "")), Some(dep("bar", "foo"))]),
            Some("more than one dependency with name or alias \"foo\""),
        ),
        (
            "null dependency",
            Box::new(|m| m.dependencies = vec![None]),
            Some("dependencies must not contain empty or null nodes"),
        ),
        (
            "null maintainer",
            Box::new(|m| m.maintainers = vec![None]),
            Some("maintainers must not contain empty or null nodes"),
        ),
    ];

    for (name, tweak, expected) in cases {
        let mut metadata = base();

        tweak(&mut metadata);

        let got = metadata.validate().err().map(|e| e.0);

        assert_eq!(got.as_deref(), expected, "case {name}");
    }
}

#[test]
fn validate_sanitizes_strings() {
    let mut metadata = base();

    metadata.description = "\u{7}descr\u{81}iption\rtest".into();
    metadata.maintainers = vec![Some(Maintainer {
        name: "\r".into(),
        ..Maintainer::default()
    })];
    metadata.validate().expect("valid");

    assert_eq!(metadata.description, "description test");
    assert_eq!(metadata.maintainers[0].as_ref().expect("kept").name, " ");
}

/// Versions probed against `helm template` 4.3.0 (Masterminds semver v3.5 `NewVersion`).
#[test]
fn semver_is_lenient_like_masterminds() {
    let cases: &[(&str, bool)] = &[
        ("1", true),
        ("1.2", true),
        ("v1.2.3", true),
        ("01.2.3", true),
        ("1.02.3", true),
        ("1.2.3-a.b+c", true),
        ("1.2.3+01", true),
        ("1.2.3-0", true),
        ("1.2.3-", false),
        ("1.2.3-01", false),
        ("1.2.3+", false),
        ("1.2.3.4", false),
        ("1.2.3-a..b", false),
        ("V1.2.3", false),
        ("1.2.3-0.01", false),
        ("1.2.3-a_b", false),
        ("", false),
    ];

    for (version, valid) in cases {
        assert_eq!(is_valid_semver(version), *valid, "version {version:?}");
    }
}
