//! The node tree as JSON, in the shape the Go dump program writes, to compare this port with
//! `yaml.v3` node by node.

use serde_json::{Value, json};

use super::node::Style;
use super::{Doc, Kind, parse};

fn style_bits(style: Style) -> u32 {
    u32::from(style.tagged)
        | u32::from(style.double) << 1
        | u32::from(style.single) << 2
        | u32::from(style.literal) << 3
        | u32::from(style.folded) << 4
        | u32::from(style.flow) << 5
}

fn kind_number(kind: Kind) -> u32 {
    match kind {
        Kind::Document => 1,
        Kind::Sequence => 2,
        Kind::Mapping => 4,
        Kind::Scalar => 8,
        Kind::Alias => 16,
    }
}

fn dump_node(doc: &Doc, id: usize) -> Value {
    let node = &doc.nodes[id];
    let alias = node.alias.map_or(String::new(), |target| {
        format!("{}:{}", doc.nodes[target].line, doc.nodes[target].column)
    });

    json!({
        "kind": kind_number(node.kind),
        "style": style_bits(node.style),
        "tag": node.tag,
        "value": node.value,
        "anchor": node.anchor,
        "alias": alias,
        "head": node.head_comment,
        "lc": node.line_comment,
        "foot": node.foot_comment,
        "ln": node.line,
        "col": node.column,
        "content": node.content.iter().map(|&child| dump_node(doc, child)).collect::<Vec<_>>(),
    })
}

/// Parses `input` and dumps the tree in the JSON shape of the Go dump program
/// (`tests/fixtures/schema-gen/yamldump.go.txt`), or `{"error": ...}` when it does not parse.
#[must_use]
pub fn dump(input: &str) -> Value {
    match parse(input) {
        Err(error) => json!({ "error": error.to_string() }),
        Ok(doc) => match doc.root {
            Some(root) => json!({ "node": dump_node(&doc, root) }),
            None => json!({ "node": {
                "kind": 0, "style": 0, "tag": "", "value": "", "anchor": "", "alias": "",
                "head": "", "lc": "", "foot": "", "ln": 0, "col": 0, "content": [],
            } }),
        },
    }
}
