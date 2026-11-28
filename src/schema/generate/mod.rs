//! The annotations of a `values.yaml`, read as
//! [dadav/helm-schema](https://github.com/dadav/helm-schema) 0.24.0 (commit
//! `52bc2fd182c393c0453f5fc08b7cac68c8971a68`) reads them; generation of `values.schema.json`
//! builds on this.
//!
//! The Go files mirrored so far: `pkg/schema/schema.go` (annotation blocks in comments). The YAML
//! layer in `yaml` is a port of `gopkg.in/yaml.v3` v3.0.1, so comment attribution matches the Go
//! tool.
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
mod model;
mod schema_decode;
mod tree_ops;
mod yaml;

pub use annotation::{Annotation, annotations};
pub use error::{GenerateError, Result};

use yaml::{Kind, Node};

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

#[cfg(test)]
mod tests;
