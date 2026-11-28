//! A port of the YAML reader of helm-schema 0.24.0 (`gopkg.in/yaml.v3` v3.0.1), the first layer of
//! a native `values.schema.json` generator.

#![allow(
    clippy::assigning_clones,
    clippy::struct_excessive_bools,
    clippy::too_many_lines
)]

pub mod yaml;
