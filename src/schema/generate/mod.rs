//! Generation of `values.schema.json` from an annotated `values.yaml`, a native port of
//! [dadav/helm-schema](https://github.com/dadav/helm-schema) 0.24.0 (commit
//! `52bc2fd182c393c0453f5fc08b7cac68c8971a68`). The output equals helm-schema's as a JSON
//! value, with the same alphabetical key order.
//!
//! The Go files mirrored: `pkg/schema/schema.go` (annotations, inference, validation),
//! `pkg/schema/definitions.go`, `pkg/util/file.go` (`--uncomment`) and helm-docs v1.14.2
//! `pkg/helm/comment.go`. The YAML layer in `yaml` is a port of `gopkg.in/yaml.v3` v3.0.1, so comment attribution matches the Go tool.
//!
//! The port keeps the shape of the Go code (long state functions, structs of flags), so the
//! matching pedantic lints are allowed in this module tree.
//!
//! Known differences from the Go tool are listed in the crate's fixture README
//! (`tests/fixtures/schema-gen/README.md`).

#![allow(
    clippy::assigning_clones,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::too_many_lines
)]

mod annotation;
mod comments;
mod decode;
mod error;
mod finish;
mod helm_docs;
mod infer;
mod merge_ops;
mod model;
mod options;
mod refs;
mod schema_decode;
mod schema_value;
mod tree_ops;
mod types;
mod uncomment;
mod validate;
mod yaml;

use std::collections::BTreeMap;

use jsonschema::{Draft, Retrieve, Uri};
use serde_json::Value;

pub use annotation::{Annotation, annotations};
pub use error::{GenerateError, Result};
pub use options::{GenerateOptions, SkipField};

use infer::Walker;
use model::Schema;
use yaml::{Kind, Node};

struct StubRetriever;

impl Retrieve for StubRetriever {
    fn retrieve(
        &self,
        _uri: &Uri<String>,
    ) -> std::result::Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Value::Bool(true))
    }
}

/// The text helm-schema reads: `\r\n` becomes `\n`, and `--uncomment` is applied.
fn prepare(text: &str, options: &GenerateOptions) -> String {
    let text = text.replace("\r\n", "\n");

    if options.uncomment {
        uncomment::remove_comments(&text)
    } else {
        text
    }
}

/// Parses a values file; an empty or `null` document is an empty mapping, as Helm reads it.
fn parse_values(text: &str) -> Result<yaml::Doc> {
    let mut doc = yaml::parse(text)?;

    match doc.root {
        None => {
            let mut mapping = Node::new(Kind::Mapping);
            let mut document = Node::new(Kind::Document);

            mapping.tag = "!!map".to_owned();
            document.content = vec![doc.add(mapping)];
            doc.root = Some(doc.add(document));
        }
        Some(root) => {
            if let Some(&child) = doc.nodes[root].content.first()
                && doc.nodes[child].tag == "!!null"
                && doc.nodes[child].kind == Kind::Scalar
            {
                let node = &mut doc.nodes[child];

                node.kind = Kind::Mapping;
                node.tag = "!!map".to_owned();
                node.value.clear();
                node.style = yaml::Style::default();
            }
        }
    }

    Ok(doc)
}

fn values_schema(
    text: &str,
    options: &GenerateOptions,
    files: &BTreeMap<String, String>,
) -> Result<Schema> {
    let doc = parse_values(&prepare(text, options))?;
    let root = doc.root.expect("parse_values always sets a root");

    Walker::new(doc, options, files).document(root)
}

/// Hoists definitions, serialises and checks that the result compiles as Draft 7.
fn finish(mut schema: Schema) -> Result<Value> {
    schema.hoist_definitions();

    let value = schema.to_value();

    jsonschema::options()
        .with_draft(Draft::Draft7)
        .with_retriever(StubRetriever)
        .build(&value)
        .map_err(|e| {
            GenerateError::schema("generated schema is not valid".to_owned(), e.to_string())
        })?;

    Ok(value)
}

/// Generates the schema of one `values.yaml`, without dependencies (`helm-schema` run with
/// `--no-dependencies` on a chart that only has this file).
///
/// # Errors
/// [`GenerateError`] for invalid YAML, a malformed annotation (naming the line inside the
/// annotation block), an unresolvable `$ref` or an invalid result.
pub fn generate(values_yaml: &str, options: &GenerateOptions) -> Result<Value> {
    finish(values_schema(values_yaml, options, &options.files)?)
}

#[cfg(test)]
mod tests;
