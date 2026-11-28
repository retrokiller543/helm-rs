//! The schema model of an annotation block and its decoder, as
//! [dadav/helm-schema](https://github.com/dadav/helm-schema) 0.24.0 (commit
//! `52bc2fd182c393c0453f5fc08b7cac68c8971a68`) reads it; generation of `values.schema.json`
//! builds on this.
//!
//! The Go files mirrored so far: `pkg/schema/schema.go` (the `Schema` type and its decoding) and
//! `pkg/schema/definitions.go` (`$defs` rewriting). The YAML layer in `yaml` is a port of
//! `gopkg.in/yaml.v3` v3.0.1, so decode errors read like the Go tool's.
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

mod decode;
mod model;
mod schema_decode;
mod tree_ops;
mod yaml;

/// Decodes `text` as the YAML (or, with `json`, the JSON) of a schema, the way helm-schema reads an
/// annotation block or a `$ref`ed schema file, and describes the result.
///
/// # Errors
/// Go's message: the YAML error, or the type errors of the decode.
pub fn decode_schema(text: &str, json: bool) -> Result<String, String> {
    schema_decode::parse_schema(text, json).map(|schema| format!("{schema:?}"))
}

#[cfg(test)]
mod tests;
