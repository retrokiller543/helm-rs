//! `YamlToSchema` of helm-schema's `pkg/schema/schema.go`: walks a values document, reads the
//! annotations of every key and infers what is not annotated.

use std::collections::BTreeMap;
use std::mem;

use regex::Regex;
use serde_json::Value;

use super::comments::{
    remove_leading, root_schema_from_comment, schema_from_comment, strip_helm_docs,
};
use super::decode::{AliasBudget, Decoder};
use super::error::{GenerateError, Result};
use super::helm_docs::{helm_docs_types, parse_helm_docs};
use super::model::Schema;
use super::refs::handle_refs;
use super::types::{cast_by_type, type_from_tag};
use super::yaml::{Doc, Kind, YamlError};
use super::{GenerateOptions, SkipField};

const DRAFT_07: &str = "http://json-schema.org/draft-07/schema#";
const GLOBAL_DESCRIPTION: &str = "Global values are values that can be accessed from any chart or subchart by exactly the same name.";

/// Walks one values document.
pub(super) struct Walker<'a> {
    doc: Doc,
    options: &'a GenerateOptions,
    files: &'a BTreeMap<String, String>,
    active: Vec<usize>,
    budget: AliasBudget,
}

impl<'a> Walker<'a> {
    /// A walker over `doc`.
    pub(super) fn new(
        doc: Doc,
        options: &'a GenerateOptions,
        files: &'a BTreeMap<String, String>,
    ) -> Self {
        Self {
            doc,
            options,
            files,
            active: Vec::new(),
            budget: AliasBudget::default(),
        }
    }

    fn skips(&self, field: SkipField) -> bool {
        self.options.skip_auto_generation.contains(&field)
    }

    fn apply_root(
        &self,
        target: &mut Schema,
        source: &mut Schema,
    ) -> std::result::Result<(), String> {
        if !source.title.is_empty() {
            target.title.clone_from(&source.title);
        }

        if !source.description.is_empty() {
            target.description.clone_from(&source.description);
        }

        if !source.reference.is_empty() {
            handle_refs(source, self.files)?;
            target.reference.clone_from(&source.reference);
        }

        if !source.examples.is_empty() {
            target.examples.clone_from(&source.examples);
        }

        for name in ["deprecated", "readOnly", "writeOnly"] {
            if source.bool_of(name) {
                target.simple.insert(name, Value::Bool(true));
            }
        }

        if source.additional_properties.is_some() {
            target
                .additional_properties
                .clone_from(&source.additional_properties);
        }

        if !source.required.strings.is_empty() || source.required.flag {
            target.required = source.required.clone();
        }

        for (mine, theirs) in [
            (&mut target.pattern_properties, &source.pattern_properties),
            (&mut target.definitions, &source.definitions),
        ] {
            if let Some(theirs) = theirs.as_ref().filter(|m| !m.is_empty()) {
                mine.get_or_insert_with(BTreeMap::new)
                    .extend(theirs.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }

        for (mine, theirs) in [
            (&mut target.all_of, &source.all_of),
            (&mut target.any_of, &source.any_of),
            (&mut target.one_of, &source.one_of),
        ] {
            if !theirs.is_empty() {
                mine.clone_from(theirs);
            }
        }

        if source.not.is_some() {
            target.not.clone_from(&source.not);
        }

        target
            .custom
            .extend(source.custom.iter().map(|(k, v)| (k.clone(), v.clone())));

        Ok(())
    }

    /// The document case: draft-07 header, root annotations, `global` and `additionalProperties`.
    pub(super) fn document(&mut self, id: usize) -> Result<Schema> {
        let node = &self.doc.nodes[id];
        let mut schema = Schema::new("object");
        let comment = node.head_comment.clone();

        if node.content.len() != 1 {
            return Err(GenerateError::schema(
                "unexpected yaml document structure".to_owned(),
                format!("expected 1 content node, got {}", node.content.len()),
            ));
        }

        let child = node.content[0];

        schema
            .simple
            .insert("$schema", Value::String(DRAFT_07.to_owned()));

        if !comment.is_empty() {
            let from_doc = "from document comment";
            let (mut root, _) = root_schema_from_comment(&comment).map_err(|m| {
                GenerateError::annotation(format!("error parsing root schema {from_doc}"), m)
            })?;

            if root.has_data {
                self.apply_root(&mut schema, &mut root).map_err(|m| {
                    GenerateError::schema(format!("error applying root schema {from_doc}"), m)
                })?;
                root.validate().map_err(|m| {
                    GenerateError::schema(format!("error validating root schema {from_doc}"), m)
                })?;
            }
        }

        let mut required = mem::take(&mut schema.required.strings);
        let mut generated = self.node_schema(child, &mut required)?;

        schema.required.strings = required;
        schema.properties = generated.properties.take();
        self.apply_root(&mut schema, &mut generated).map_err(|m| {
            GenerateError::schema(
                "error applying root schema properties from child".to_owned(),
                m,
            )
        })?;

        if !self.options.dont_add_global
            && !schema
                .properties
                .as_ref()
                .is_some_and(|p| p.contains_key("global"))
        {
            let mut global = Schema::new("object");

            if !self.skips(SkipField::Title) {
                global.title = "global".to_owned();
            }

            if !self.skips(SkipField::Description) {
                global.description = GLOBAL_DESCRIPTION.to_owned();
            }

            schema
                .properties
                .get_or_insert_with(BTreeMap::new)
                .insert("global".to_owned(), global);
        }

        if !self.skips(SkipField::AdditionalProperties) && schema.additional_properties.is_none() {
            schema.additional_properties = Some(Value::Bool(false));
        }

        Ok(schema)
    }

    /// The non-document cases: a mapping yields its properties, anything else an empty object.
    fn node_schema(&mut self, id: usize, required: &mut Vec<String>) -> Result<Schema> {
        let mut schema = Schema::new("object");

        if self.doc.nodes[id].kind != Kind::Mapping || self.doc.nodes[id].content.is_empty() {
            return Ok(schema);
        }

        self.active.push(id);

        let first = self.doc.nodes[id].content[0];
        let (mut root, remaining) = root_schema_from_comment(&self.doc.nodes[first].head_comment)
            .map_err(|m| {
            GenerateError::annotation("error parsing root schema comment".to_owned(), m)
        })?;

        if root.has_data {
            self.apply_root(&mut schema, &mut root)
                .map_err(|m| GenerateError::schema("error applying root schema".to_owned(), m))?;
            root.validate()
                .map_err(|m| GenerateError::schema("error validating root schema".to_owned(), m))?;
            self.doc.nodes[first].head_comment = remaining;
        }

        let pairs: Vec<(usize, usize)> = self.doc.nodes[id]
            .content
            .chunks(2)
            .map(|p| (p[0], p[1]))
            .collect();

        for (key_id, value_id) in pairs {
            self.budget.tick()?;

            let aliased = self.doc.nodes[value_id].kind == Kind::Alias;
            let value_id = self.resolve_alias(value_id)?;
            let key = self.doc.nodes[key_id].value.clone();

            if aliased {
                self.budget.enter_alias();
            }

            let property = self.key_schema(key_id, value_id, &key, required)?;

            if aliased {
                self.budget.leave_alias();
            }

            schema
                .properties
                .get_or_insert_with(BTreeMap::new)
                .insert(key, property);
        }

        self.active.pop();

        Ok(schema)
    }

    /// The node an alias points to. Helm-schema overflows its stack when an alias reaches a node
    /// that is still being walked; here that is an error.
    fn resolve_alias(&self, id: usize) -> Result<usize> {
        let node = &self.doc.nodes[id];

        if node.kind != Kind::Alias {
            return Ok(id);
        }

        let target = node.alias.unwrap_or(id);

        if self.active.contains(&target) {
            return Err(YamlError::plain(&format!(
                "anchor '{}' value contains itself",
                node.value
            ))
            .into());
        }

        Ok(target)
    }

    fn key_schema(
        &mut self,
        key_id: usize,
        value_id: usize,
        key: &str,
        required: &mut Vec<String>,
    ) -> Result<Schema> {
        let head = self.doc.nodes[key_id].head_comment.clone();
        let comment = if self.options.keep_full_comment {
            head.as_str()
        } else {
            remove_leading(&head)
        };
        let (mut schema, mut description) = schema_from_comment(comment).map_err(|m| {
            GenerateError::annotation(format!("error parsing comment of key {key}"), m)
        })?;
        if self.options.helm_docs_compatibility_mode {
            let lines: Vec<&str> = head.split('\n').collect();
            let docs = parse_helm_docs(&lines);

            if !docs.default.is_empty() {
                schema.has_data = true;
                schema.default = Some(Value::String(docs.default));
            }

            if !docs.description.is_empty() {
                schema.has_data = true;
                schema.description = docs.description;
            }

            if !docs.value_type.is_empty()
                && let Ok(types) = helm_docs_types(&docs.value_type)
            {
                schema.has_data = true;
                schema.types = types;
            }
        }

        if !self.options.dont_strip_helm_docs_prefix {
            description = strip_helm_docs(&description);
        }

        if !schema.reference.is_empty()
            || schema
                .pattern_properties
                .as_ref()
                .is_some_and(|p| !p.is_empty())
        {
            handle_refs(&mut schema, self.files).map_err(|m| {
                GenerateError::schema(format!("error resolving $ref for key {key}"), m)
            })?;
        }

        if schema.const_from_value {
            if schema.const_was_set {
                return Err(GenerateError::schema(
                    format!("error validating schema of key {key}"),
                    "const and const-from-value cannot be used together".to_owned(),
                ));
            }

            let value = Decoder::new(&self.doc).any(value_id).map_err(|e| {
                GenerateError::schema(
                    format!("error decoding value for const-from-value on key {key}"),
                    e.to_string(),
                )
            })?;

            schema.const_ = if value.is_null() { None } else { Some(value) };
            schema.const_was_set = true;
        }

        if schema.has_data {
            schema.validate().map_err(|m| {
                GenerateError::schema(format!("error validating schema of key {key}"), m)
            })?;
        } else if !self.skips(SkipField::Type) {
            schema.types = type_from_tag(&self.doc.nodes[value_id].tag).map_err(|m| {
                GenerateError::schema(format!("error inferring type for key {key}"), m)
            })?;
        }

        let auto_required = schema.required.strings.is_empty()
            && !self.skips(SkipField::Required)
            && !schema.has_data;

        if (schema.required.flag || auto_required) && !required.iter().any(|r| r == key) {
            required.push(key.to_owned());
        }

        if schema.reference.is_empty() {
            self.fill(&mut schema, value_id, key, description)?;
        }

        Ok(schema)
    }

    fn fill(
        &mut self,
        schema: &mut Schema,
        value_id: usize,
        key: &str,
        description: String,
    ) -> Result<()> {
        let kind = self.doc.nodes[value_id].kind;

        if !self.skips(SkipField::AdditionalProperties)
            && kind == Kind::Mapping
            && (!schema.has_data || schema.additional_properties.is_none())
        {
            schema.additional_properties = Some(Value::Bool(false));
        }

        if schema.title.is_empty() && !self.skips(SkipField::Title) {
            schema.title = key.to_owned();
        }

        if schema.description.is_empty() && !self.skips(SkipField::Description) {
            schema.description = description;
        }

        if !self.skips(SkipField::Default) && schema.default.is_none() && kind == Kind::Scalar {
            schema.default = Some(cast_by_type(&self.doc.nodes[value_id].value, &schema.types));
        }

        if kind == Kind::Mapping && schema.properties.is_none() {
            self.fill_properties(schema, value_id)?;
        } else if kind == Kind::Sequence && schema.items.is_none() {
            self.fill_items(schema, value_id)?;
        }

        Ok(())
    }

    fn fill_properties(&mut self, schema: &mut Schema, value_id: usize) -> Result<()> {
        let mut required = mem::take(&mut schema.required.strings);
        let generated = self.node_schema(value_id, &mut required);

        schema.required.strings = required;

        let mut generated = generated?.properties.unwrap_or_default();
        let mut properties = BTreeMap::new();
        let mut patterns = Vec::new();

        for pattern in schema.pattern_properties.iter().flat_map(BTreeMap::keys) {
            patterns.push(Regex::new(pattern).map_err(|e| {
                GenerateError::schema(
                    format!("invalid pattern '{pattern}' in patternProperties"),
                    e.to_string(),
                )
            })?);
        }

        for pair in self.doc.nodes[value_id].content.chunks(2) {
            let name = &self.doc.nodes[pair[0]].value;

            if patterns.iter().any(|p| p.is_match(name)) {
                continue;
            }

            if let Some(property) = generated.remove(name) {
                properties.insert(name.clone(), property);
            }
        }

        schema.properties = Some(properties);

        Ok(())
    }

    fn fill_items(&mut self, schema: &mut Schema, value_id: usize) -> Result<()> {
        let mut items = Schema::default();
        let children = self.doc.nodes[value_id].content.clone();

        self.active.push(value_id);

        for child in children {
            let aliased = self.doc.nodes[child].kind == Kind::Alias;

            self.budget.tick()?;

            if aliased {
                self.budget.enter_alias();
            }

            items.any_of.push(self.item_schema(child)?);

            if aliased {
                self.budget.leave_alias();
            }
        }

        self.active.pop();

        schema.items = Some(Box::new(items));
        schema.fix_required();

        Ok(())
    }

    fn item_schema(&mut self, child: usize) -> Result<Schema> {
        let child = self.item_node(child)?;

        if self.doc.nodes[child].kind == Kind::Sequence {
            let mut inner = Schema::new("array");

            self.fill_items(&mut inner, child)?;

            return Ok(inner);
        }

        if self.doc.nodes[child].kind == Kind::Scalar {
            let types = type_from_tag(&self.doc.nodes[child].tag).map_err(|m| {
                GenerateError::schema("error inferring type for array item".to_owned(), m)
            })?;

            return Ok(Schema::new(&types[0]));
        }

        let mut required = Vec::new();
        let mut item = self.node_schema(child, &mut required)?;

        item.required.strings.extend(required);

        if !self.skips(SkipField::AdditionalProperties)
            && self.doc.nodes[child].kind == Kind::Mapping
            && (!item.has_data || item.additional_properties.is_none())
        {
            item.additional_properties = Some(Value::Bool(false));
        }

        Ok(item)
    }

    /// An array item: an alias to a scalar or a sequence is followed, so the item gets the schema
    /// of its value (helm-schema gives such an alias the schema of an object, which rejects it);
    /// an alias to a mapping stays an alias, as in helm-schema.
    fn item_node(&self, id: usize) -> Result<usize> {
        let target = self.resolve_alias(id)?;

        if target != id && self.doc.nodes[target].kind == Kind::Mapping {
            return Ok(id);
        }

        Ok(target)
    }
}

#[cfg(test)]
mod tests;
