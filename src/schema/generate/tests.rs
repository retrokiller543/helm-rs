//! Golden tests against the output of the real helm-schema 0.24.0, recorded under
//! `tests/fixtures/schema-gen/` (see its README).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{GenerateError, GenerateOptions, SkipField, annotations, generate};
use crate::chart::Chart;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema-gen")
}

fn skip_fields(list: &str) -> Vec<SkipField> {
    list.split(',')
        .map(|name| match name {
            "type" => SkipField::Type,
            "title" => SkipField::Title,
            "description" => SkipField::Description,
            "required" => SkipField::Required,
            "default" => SkipField::Default,
            "additionalProperties" => SkipField::AdditionalProperties,
            other => panic!("unknown skip field {other}"),
        })
        .collect()
}

/// Maps the helm-schema flags of an `.args` file onto the options.
fn options_of(args: &str) -> GenerateOptions {
    let mut options = GenerateOptions::default();
    let mut words = args.split_whitespace();

    while let Some(flag) = words.next() {
        match flag {
            "--keep-full-comment" => options.keep_full_comment = true,
            "--uncomment" => options.uncomment = true,
            "--helm-docs-compatibility-mode" => options.helm_docs_compatibility_mode = true,
            "--dont-strip-helm-docs-prefix" => options.dont_strip_helm_docs_prefix = true,
            "--dont-add-global" => options.dont_add_global = true,
            "--skip-auto-generation" => {
                options.skip_auto_generation = skip_fields(words.next().expect("value"));
            }
            other => panic!("unknown flag {other}"),
        }
    }

    options
}

/// Every `(chart, variant, options, expected)` recorded.
fn cases() -> Vec<(String, String, GenerateOptions, Value)> {
    let mut out = Vec::new();

    for entry in fs::read_dir(fixtures().join("expected")).expect("expected dir") {
        let path = entry.expect("entry").path();

        if path.extension().is_none_or(|e| e != "args") {
            continue;
        }

        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .expect("name")
            .to_owned();
        let (chart, variant) = name.split_once('.').expect("chart.variant");
        let args = fs::read_to_string(&path).expect("args");
        let expected = fs::read_to_string(path.with_extension("json")).expect("expected json");

        out.push((
            chart.to_owned(),
            variant.to_owned(),
            options_of(&args),
            serde_json::from_str(&expected).expect("expected is json"),
        ));
    }

    out
}

fn load(chart: &str) -> Chart {
    Chart::load(fixtures().join(chart)).expect("fixture chart loads")
}

/// The values and the options of a chart, with the chart's files for relative `$ref`s.
fn inputs(chart: &Chart, options: &GenerateOptions) -> (String, GenerateOptions) {
    let values = String::from_utf8_lossy(chart.values_raw.as_deref().expect("values")).into_owned();
    let mut options = options.clone();

    options.files = chart
        .files
        .iter()
        .map(|f| {
            (
                f.name.clone(),
                String::from_utf8_lossy(&f.data).into_owned(),
            )
        })
        .collect();

    (values, options)
}

#[test]
fn output_equals_helm_schema() {
    let cases = cases();

    assert!(cases.len() >= 13, "the recorded cases are missing");

    for (chart, variant, options, expected) in cases {
        let (values, options) = inputs(&load(&chart), &options);
        let actual = generate(&values, &options).expect("generates");

        assert_eq!(actual, expected, "{chart}.{variant}");
        assert_eq!(
            serde_json::to_string_pretty(&actual).expect("serialises"),
            serde_json::to_string_pretty(&expected).expect("serialises"),
            "{chart}.{variant}: key order"
        );
    }
}

/// `--uncomment` schemas require keys that are only commented out, and the `refs` chart points at a
/// remote schema that validation cannot fetch, so both are skipped.
#[test]
fn generated_schemas_validate_the_chart_values() {
    for (chart, variant, options, _) in cases() {
        if options.uncomment || chart == "refs" {
            continue;
        }

        let mut loaded = load(&chart);
        let (values, options) = inputs(&loaded, &options);
        let schema = generate(&values, &options).expect("generates");

        loaded.schema_raw = Some(serde_json::to_vec(&schema).expect("serialises"));

        let values = loaded.values.clone();

        crate::schema::validate(&loaded, &values)
            .unwrap_or_else(|e| panic!("{chart}.{variant}: {e}"));
    }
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
        let error = generate(&values, &GenerateOptions::default()).expect_err("fails");

        assert_eq!(error.to_string(), expected, "{}", path.display());
        checked += 1;
    }

    assert!(checked >= 15, "the error cases are missing");
}

#[test]
fn annotation_errors_name_the_line_inside_the_block() {
    let values =
        "# Some description\n#\n# @schema\n# type: string\n#\n# minLength: x\n# @schema\nkey: a\n";
    let error = generate(values, &GenerateOptions::default()).expect_err("fails");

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
