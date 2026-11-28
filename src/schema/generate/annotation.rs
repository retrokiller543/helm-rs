//! The annotation model: the `# @schema` keywords of a values file per values path.

use std::collections::BTreeMap;

use serde_json::Value;

use super::error::{GenerateError, Result};
use super::yaml::{self, Kind};
use super::{comments, parse_values};

/// The annotation block of one key of a values file: the keywords as written.
#[derive(Debug, Clone, PartialEq)]
pub struct Annotation {
    /// The values path of the key; empty for the `# @schema.root` of the whole file.
    pub path: Vec<String>,
    /// The keywords of the block with their values, as written (custom `x-` ones included).
    pub keywords: BTreeMap<String, Value>,
    /// The comment text outside the blocks that becomes the description.
    pub description: String,
    /// Whether the block is a `# @schema.root` block.
    pub root: bool,
}

fn collect_annotations(
    doc: &yaml::Doc,
    id: usize,
    path: &mut Vec<String>,
    keep_full_comment: bool,
    out: &mut Vec<Annotation>,
) -> Result<()> {
    let node = &doc.nodes[id];

    if node.kind != Kind::Mapping {
        return Ok(());
    }

    for pair in node.content.chunks(2) {
        let key = &doc.nodes[pair[0]];
        let comment = if keep_full_comment {
            key.head_comment.as_str()
        } else {
            comments::remove_leading(&key.head_comment)
        };

        path.push(key.value.clone());

        if let Some((keywords, description)) = comments::keywords(comment, false).map_err(|m| {
            GenerateError::annotation(format!("error parsing comment of key {}", key.value), m)
        })? {
            out.push(Annotation {
                path: path.clone(),
                keywords,
                description,
                root: false,
            });
        }

        let value = match doc.nodes[pair[1]].kind {
            Kind::Alias => doc.nodes[pair[1]].alias.unwrap_or(pair[1]),
            _ => pair[1],
        };

        collect_annotations(doc, value, path, keep_full_comment, out)?;
        path.pop();
    }

    Ok(())
}

/// Reads the annotation blocks of a values file: the keywords per values path, including the
/// `# @schema.root` blocks (path empty) of the document and of the first key of every mapping.
///
/// # Errors
/// [`GenerateError`] for invalid YAML or a malformed block.
pub fn annotations(values_yaml: &str, keep_full_comment: bool) -> Result<Vec<Annotation>> {
    let doc = parse_values(&values_yaml.replace("\r\n", "\n"))?;
    let root = doc.root.unwrap_or_default();
    let mut out = Vec::new();
    let mut heads = vec![doc.nodes[root].head_comment.as_str()];

    if let Some(&first) = doc.nodes[root].content.first()
        && let Some(&key) = doc.nodes[first].content.first()
    {
        heads.push(&doc.nodes[key].head_comment);
    }

    for head in heads {
        if let Some((keywords, description)) = comments::keywords(head, true).map_err(|m| {
            GenerateError::annotation("error parsing root schema comment".to_owned(), m)
        })? {
            out.push(Annotation {
                path: Vec::new(),
                keywords,
                description,
                root: true,
            });
        }
    }

    if let Some(&child) = doc.nodes[root].content.first() {
        collect_annotations(&doc, child, &mut Vec::new(), keep_full_comment, &mut out)?;
    }

    Ok(out)
}
