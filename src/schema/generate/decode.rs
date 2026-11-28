//! Decoding of `yaml.v3` nodes into Rust values with the type-mismatch behaviour of
//! `yaml.Unmarshal` into Go types (`decode.go`): errors are collected as
//! `line N: cannot unmarshal ...` strings, `null` leaves the zero value, and duplicate mapping
//! keys are rejected.

use base64::Engine as _;
use serde_json::{Map, Number, Value};

use super::yaml::{Doc, Kind, Node, Resolved, YamlError, resolve};

/// The Go types a scalar can be decoded into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    String,
    Bool,
    Int,
    Float,
}

impl Target {
    fn go_name(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Float => "float64",
        }
    }
}

/// A decoded scalar of a typed field, `Null` when the YAML value was `null`.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Typed {
    Null,
    Str(String),
    Bool(bool),
    Int(i64),
    Float(f64),
}

/// Collects decode problems while walking nodes.
pub(super) struct Decoder<'a> {
    /// The document the node ids refer to.
    pub(super) doc: &'a Doc,
    /// The `line N: ...` problems found so far.
    pub(super) errors: Vec<String>,
    aliasing: Vec<usize>,
}

/// The failure of a decode: a hard YAML error, or the collected type problems.
pub(super) type Hard<T> = Result<T, YamlError>;

/// Renders the problems like `yaml.TypeError.Error`.
pub(super) fn type_error_text(errors: &[String]) -> String {
    format!("yaml: unmarshal errors:\n  {}", errors.join("\n  "))
}

fn quote(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

impl<'a> Decoder<'a> {
    /// A decoder over `doc` without problems.
    pub(super) fn new(doc: &'a Doc) -> Self {
        Self {
            doc,
            errors: Vec::new(),
            aliasing: Vec::new(),
        }
    }

    pub(super) fn node(&self, id: usize) -> &'a Node {
        &self.doc.nodes[id]
    }

    /// `d.terror`: `tag` is the YAML tag the Go decoder reports unless the node has its own.
    pub(super) fn type_problem(&mut self, id: usize, tag: &str, target: &str) {
        let node = self.node(id);
        let tag = if node.tag.is_empty() { tag } else { &node.tag };
        let value = if tag == "!!seq" || tag == "!!map" {
            String::new()
        } else if node.value.chars().count() > 10 {
            let head: String = node.value.chars().take(7).collect();

            format!(" `{head}...`")
        } else {
            format!(" `{}`", node.value)
        };

        self.errors.push(format!(
            "line {}: cannot unmarshal {tag}{value} into {target}",
            node.line
        ));
    }

    /// Follows aliases the way `d.alias` does.
    pub(super) fn deref(&mut self, id: usize) -> Hard<usize> {
        let mut id = id;

        while self.node(id).kind == Kind::Alias {
            if self.aliasing.contains(&id) {
                return Err(YamlError::plain(&format!(
                    "anchor '{}' value contains itself",
                    self.node(id).value
                )));
            }

            self.aliasing.push(id);
            id = self.node(id).alias.unwrap_or(id);
        }

        self.aliasing.clear();

        Ok(id)
    }

    fn resolved(node: &Node) -> Hard<(String, Resolved)> {
        let indicated = short_is_str(node);

        if indicated {
            return Ok(("!!str".to_owned(), Resolved::Str(node.value.clone())));
        }

        let (tag, resolved) = resolve(&node.tag, &node.value).map_err(|m| YamlError::plain(&m))?;

        if tag == "!!binary" {
            let data = base64::engine::general_purpose::STANDARD
                .decode(node.value.as_bytes())
                .map_err(|_| YamlError::plain("!!binary value contains invalid base64 data"))?;

            return Ok((
                tag,
                Resolved::Str(String::from_utf8_lossy(&data).into_owned()),
            ));
        }

        Ok((tag, resolved))
    }

    /// Decodes a scalar into a Go type.
    pub(super) fn typed(&mut self, id: usize, target: Target) -> Hard<Typed> {
        let id = self.deref(id)?;
        let node = self.node(id);

        if node.kind != Kind::Scalar {
            let tag = if node.kind == Kind::Sequence {
                "!!seq"
            } else {
                "!!map"
            };

            self.type_problem(id, tag, target.go_name());

            return Ok(Typed::Null);
        }

        let (tag, resolved) = Self::resolved(node)?;

        if resolved == Resolved::Null {
            return Ok(Typed::Null);
        }

        let converted = match (target, &resolved) {
            (Target::String, _) => Some(Typed::Str(node.value.clone())),
            (Target::Bool, Resolved::Bool(b)) => Some(Typed::Bool(*b)),
            (Target::Bool, Resolved::Str(s)) => match s.as_str() {
                "y" | "Y" | "yes" | "Yes" | "YES" | "on" | "On" | "ON" => Some(Typed::Bool(true)),
                "n" | "N" | "no" | "No" | "NO" | "off" | "Off" | "OFF" => Some(Typed::Bool(false)),
                _ => None,
            },
            (Target::Int, Resolved::Int(i)) => Some(Typed::Int(*i)),
            (Target::Int, Resolved::Uint(u)) => i64::try_from(*u).ok().map(Typed::Int),
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            (Target::Int, Resolved::Float(f)) if *f <= i64::MAX as f64 && f.is_finite() => {
                Some(Typed::Int(*f as i64))
            }
            #[allow(clippy::cast_precision_loss)]
            (Target::Float, Resolved::Int(i)) => Some(Typed::Float(*i as f64)),
            #[allow(clippy::cast_precision_loss)]
            (Target::Float, Resolved::Uint(u)) => Some(Typed::Float(*u as f64)),
            (Target::Float, Resolved::Float(f)) => Some(Typed::Float(*f)),
            _ => None,
        };

        if let Some(value) = converted {
            Ok(value)
        } else {
            self.type_problem(id, &tag, target.go_name());

            Ok(Typed::Null)
        }
    }

    /// Decodes into `interface{}` and converts the result to JSON, as `json.Marshal` would write
    /// it. Mappings with non-string keys are the `map[interface {}]interface {}` Go cannot marshal.
    pub(super) fn any(&mut self, id: usize) -> Hard<Value> {
        let id = self.deref(id)?;
        let node = self.node(id);

        match node.kind {
            Kind::Scalar => self.any_scalar(id),
            Kind::Sequence => {
                let mut items = Vec::new();

                for &child in &node.content {
                    items.push(self.any(child)?);
                }

                Ok(Value::Array(items))
            }
            Kind::Mapping => self.any_mapping(id),
            Kind::Document => match node.content.first() {
                Some(&child) => self.any(child),
                None => Ok(Value::Null),
            },
            Kind::Alias => Ok(Value::Null),
        }
    }

    fn any_scalar(&mut self, id: usize) -> Hard<Value> {
        let node = self.node(id);
        let (_, resolved) = Self::resolved(node)?;

        Ok(match resolved {
            Resolved::Null => Value::Null,
            Resolved::Bool(b) => Value::Bool(b),
            Resolved::Int(i) => Value::from(i),
            Resolved::Uint(u) => Value::from(u),
            Resolved::Float(f) => match Number::from_f64(f) {
                Some(number) => Value::Number(number),
                None => {
                    return Err(YamlError::plain(&format!(
                        "json: unsupported value: {}",
                        if f.is_nan() {
                            "NaN"
                        } else if f > 0.0 {
                            "+Inf"
                        } else {
                            "-Inf"
                        }
                    )));
                }
            },
            Resolved::Str(s) => Value::String(s),
            Resolved::Timestamp(t) => Value::String(t.to_string()),
        })
    }

    fn any_mapping(&mut self, id: usize) -> Hard<Value> {
        let node = self.node(id);
        let mut map = Map::new();

        if !self.unique_keys(id) {
            return Ok(Value::Null);
        }

        for pair in node.content.chunks(2) {
            let key = self.deref(pair[0])?;
            let key_node = self.node(key);

            if key_node.kind != Kind::Scalar
                || !matches!(key_node.tag.as_str(), "!!str" | "!!merge")
            {
                return Err(YamlError::plain(
                    "json: unsupported type: map[interface {}]interface {}",
                ));
            }

            if key_node.tag == "!!merge" {
                let merged = self.any(pair[1])?;

                if let Value::Object(entries) = merged {
                    for (k, v) in entries {
                        map.insert(k, v);
                    }
                }

                continue;
            }

            let value = self.any(pair[1])?;

            map.insert(key_node.value.clone(), value);
        }

        Ok(Value::Object(map))
    }

    /// The duplicate key check of `d.mapping`; false when duplicates were recorded.
    pub(super) fn unique_keys(&mut self, id: usize) -> bool {
        let node = self.node(id);
        let before = self.errors.len();

        for i in (0..node.content.len()).step_by(2) {
            let first = self.node(node.content[i]);

            for j in ((i + 2)..node.content.len()).step_by(2) {
                let second = self.node(node.content[j]);

                if first.kind == second.kind && first.value == second.value {
                    self.errors.push(format!(
                        "line {}: mapping key {} already defined at line {}",
                        second.line,
                        quote(&second.value),
                        first.line
                    ));
                }
            }
        }

        self.errors.len() == before
    }
}

fn short_is_str(node: &Node) -> bool {
    node.kind == Kind::Scalar
        && (node.tag == "!!str"
            || ((node.tag.is_empty() || node.tag == "!") && node.style.indicates_string()))
}
