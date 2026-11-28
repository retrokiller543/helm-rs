//! Tests of the annotation reader: the error messages recorded from the real helm-schema 0.24.0
//! (`tests/fixtures/schema-gen/errors`, see its README) and the annotation model.

use std::fs;
use std::path::{Path, PathBuf};

use super::{GenerateError, annotations};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema-gen")
}

/// Go's `%q` escapes in a recorded log message.
fn unescape(text: &str) -> String {
    text.replace("\\n", "\n")
        .replace("\\\"", "\"")
        .replace("\\\\", "\\")
}

#[test]
fn errors_read_like_helm_schema() {
    let mut checked = 0;

    for entry in fs::read_dir(fixtures().join("errors/cases")).expect("cases") {
        let path = entry.expect("entry").path();

        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }

        let values = fs::read_to_string(&path).expect("values");
        let expected = unescape(
            fs::read_to_string(path.with_extension("err"))
                .expect("err")
                .trim_end(),
        );
        let error = annotations(&values, false).expect_err("fails");

        assert_eq!(error.to_string(), expected, "{}", path.display());
        checked += 1;
    }

    assert!(checked >= 8, "the error cases are missing");
}

#[test]
fn annotation_errors_name_the_line_inside_the_block() {
    let values =
        "# Some description\n#\n# @schema\n# type: string\n#\n# minLength: x\n# @schema\nkey: a\n";
    let error = annotations(values, false).expect_err("fails");

    assert!(
        matches!(error, GenerateError::Annotation { line: Some(3), .. }),
        "{error:?}"
    );
}

#[test]
fn annotations_are_exposed_per_values_path() {
    let values = "# @schema.root\n# title: Root\n# @schema.root\n# Docs.\n# @schema\n# type: integer\n# minimum: 1\n# @schema\nreplicas: 1\nimage:\n  # @schema\n  # type: string\n  # @schema\n  tag: x\n";
    let found = annotations(values, false).expect("reads");
    let paths: Vec<(Vec<String>, bool)> = found.iter().map(|a| (a.path.clone(), a.root)).collect();

    assert_eq!(
        paths,
        vec![
            (vec![], true),
            (vec!["replicas".to_owned()], false),
            (vec!["image".to_owned(), "tag".to_owned()], false)
        ]
    );
    assert_eq!(found[1].keywords["minimum"], 1);
    assert_eq!(found[1].description, "Docs.");
}
