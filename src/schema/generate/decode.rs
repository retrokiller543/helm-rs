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

/// The alias expansion limit of `yaml.v3` (`d.decodeCount`, `d.aliasCount`, `d.aliasDepth`): a
/// document whose nodes come almost all from expanding aliases is refused.
#[derive(Debug, Default)]
pub(super) struct AliasBudget {
    decoded: usize,
    aliased: usize,
    depth: usize,
}

const RATIO_RANGE_LOW: usize = 400_000;
const RATIO_RANGE_HIGH: usize = 4_000_000;

/// `allowedAliasRatio`: 99% below 400,000 decodes, scaling down to 10% at 4,000,000.
#[allow(clippy::cast_precision_loss)]
fn allowed_alias_ratio(decoded: usize) -> f64 {
    if decoded <= RATIO_RANGE_LOW {
        0.99
    } else if decoded >= RATIO_RANGE_HIGH {
        0.10
    } else {
        0.99 - 0.89
            * ((decoded - RATIO_RANGE_LOW) as f64 / (RATIO_RANGE_HIGH - RATIO_RANGE_LOW) as f64)
    }
}

impl AliasBudget {
    /// Counts one node visited, as `d.unmarshal` does, and fails on excessive aliasing.
    #[allow(clippy::cast_precision_loss)]
    pub(super) fn tick(&mut self) -> Hard<()> {
        self.decoded += 1;

        if self.depth > 0 {
            self.aliased += 1;
        }

        if self.aliased > 100
            && self.decoded > 1000
            && self.aliased as f64 / self.decoded as f64 > allowed_alias_ratio(self.decoded)
        {
            return Err(YamlError::plain("document contains excessive aliasing"));
        }

        Ok(())
    }

    /// Starts counting the nodes below an alias as aliased.
    pub(super) fn enter_alias(&mut self) {
        self.depth += 1;
    }

    /// Ends the alias `enter_alias` started.
    pub(super) fn leave_alias(&mut self) {
        self.depth -= 1;
    }
}

/// Collects decode problems while walking nodes.
pub(super) struct Decoder<'a> {
    /// The document the node ids refer to.
    pub(super) doc: &'a Doc,
    /// The `line N: ...` problems found so far.
    pub(super) errors: Vec<String>,
    aliasing: Vec<usize>,
    budget: AliasBudget,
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
            budget: AliasBudget::default(),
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

    /// The node an alias points to, or the node itself.
    pub(super) fn deref(&self, id: usize) -> usize {
        let node = self.node(id);

        if node.kind == Kind::Alias {
            node.alias.unwrap_or(id)
        } else {
            id
        }
    }

    /// Follows an alias for the duration of a nested decode, as `d.alias` marks it: the alias
    /// stays marked until `leave`, so an alias met again while its own value decodes is a cycle.
    /// Returns the node to decode and whether an alias was entered.
    pub(super) fn enter(&mut self, id: usize) -> Hard<(usize, bool)> {
        let node = self.node(id);

        self.budget.tick()?;

        if node.kind != Kind::Alias {
            return Ok((id, false));
        }

        if self.aliasing.contains(&id) {
            return Err(YamlError::plain(&format!(
                "anchor '{}' value contains itself",
                node.value
            )));
        }

        self.aliasing.push(id);
        self.budget.enter_alias();
        self.budget.tick()?;

        Ok((node.alias.unwrap_or(id), true))
    }

    /// Ends the alias `enter` started.
    pub(super) fn leave(&mut self, entered: bool) {
        if entered {
            self.aliasing.pop();
            self.budget.leave_alias();
        }
    }

    /// The key/value pairs of a mapping with its `<<` merges applied (`d.merge`): own keys win,
    /// then the merged mappings in order, the first to set a key keeping it.
    pub(super) fn pairs(&mut self, id: usize) -> Hard<Vec<(usize, usize)>> {
        let node = self.node(id);
        let mut out = Vec::new();
        let mut merge = None;

        for pair in node.content.chunks(2) {
            if self.is_merge_key(pair[0]) {
                merge = Some(pair[1]);
            } else {
                out.push((pair[0], pair[1]));
            }
        }

        let Some(merge) = merge else {
            return Ok(out);
        };
        let mut seen: Vec<String> = out.iter().map(|&(key, _)| self.key_text(key)).collect();
        let sources = self.merge_sources(merge)?;

        for source in sources {
            let (target, entered) = self.enter(source)?;
            let merged = self.pairs(target);

            self.leave(entered);

            for (key, value) in merged? {
                let text = self.key_text(key);

                if !seen.contains(&text) {
                    seen.push(text);
                    out.push((key, value));
                }
            }
        }

        Ok(out)
    }

    fn is_merge_key(&self, id: usize) -> bool {
        let node = self.node(id);

        node.kind == Kind::Scalar && node.tag == "!!merge"
    }

    fn key_text(&self, id: usize) -> String {
        self.node(self.deref(id)).value.clone()
    }

    fn merge_sources(&self, id: usize) -> Hard<Vec<usize>> {
        let wrong = || YamlError::plain("map merge requires map or sequence of maps as the value");
        let is_map = |id: usize| {
            let node = self.node(id);

            node.kind == Kind::Mapping
                || (node.kind == Kind::Alias
                    && node
                        .alias
                        .is_some_and(|t| self.node(t).kind == Kind::Mapping))
        };
        let node = self.node(id);

        match node.kind {
            _ if is_map(id) => Ok(vec![id]),
            Kind::Sequence if node.content.iter().all(|&c| is_map(c)) => Ok(node.content.clone()),
            _ => Err(wrong()),
        }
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
        let id = self.deref(id);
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
            (Target::String, Resolved::Str(decoded)) if tag == "!!binary" => {
                Some(Typed::Str(decoded.clone()))
            }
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
        let (id, entered) = self.enter(id)?;
        let value = self.any_node(id);

        self.leave(entered);

        value
    }

    fn any_node(&mut self, id: usize) -> Hard<Value> {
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
        let mut map = Map::new();

        if !self.unique_keys(id) {
            return Ok(Value::Null);
        }

        for (key, value) in self.pairs(id)? {
            let key_node = self.node(self.deref(key));

            if key_node.kind != Kind::Scalar || key_node.tag != "!!str" {
                return Err(YamlError::plain(
                    "json: unsupported type: map[interface {}]interface {}",
                ));
            }

            let text = key_node.value.clone();

            map.insert(text, self.any(value)?);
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

#[cfg(test)]
mod tests;
