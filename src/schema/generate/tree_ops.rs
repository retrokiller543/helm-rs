//! Walks over a [`Schema`] tree: the children of a schema and `rewriteDefsRefs`, with the
//! generic-value copy it needs (`pkg/schema/definitions.go`).

use serde_json::Value;

use super::model::Schema;

/// Where a child schema sits in its parent, so callers can pick the keywords a Go walk visits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    Property,
    Pattern,
    Definition,
    Other,
}

impl Schema {
    /// Every child schema with its slot, in the order Go's walks visit them.
    pub(super) fn children_mut(&mut self) -> Vec<(Slot, &mut Schema)> {
        let mut out: Vec<(Slot, &mut Schema)> = Vec::new();

        if let Some(map) = &mut self.properties {
            out.extend(map.values_mut().map(|s| (Slot::Property, s)));
        }

        if let Some(map) = &mut self.pattern_properties {
            out.extend(map.values_mut().map(|s| (Slot::Pattern, s)));
        }

        if let Some(map) = &mut self.definitions {
            out.extend(map.values_mut().map(|s| (Slot::Definition, s)));
        }

        for child in [
            &mut self.items,
            &mut self.contains,
            &mut self.property_names,
            &mut self.if_,
            &mut self.then,
            &mut self.else_,
            &mut self.not,
        ]
        .into_iter()
        .flatten()
        {
            out.push((Slot::Other, &mut **child));
        }

        for list in [&mut self.all_of, &mut self.any_of, &mut self.one_of] {
            out.extend(list.iter_mut().map(|s| (Slot::Other, s)));
        }

        out
    }

    /// `rewriteDefsRefs`: `#/$defs/x` becomes `#/definitions/x` everywhere.
    pub(super) fn with_defs_rewritten(mut self) -> Self {
        self.rewrite_defs_refs();

        self
    }

    fn rewrite_defs_refs(&mut self) {
        self.reference = defs_to_definitions(&self.reference);
        self.rewrite_values(&defs_to_definitions);

        for (_, child) in self.children_mut() {
            child.rewrite_defs_refs();
        }
    }

    pub(super) fn rewrite_values(&mut self, rewrite: &dyn Fn(&str) -> String) {
        if let Some(deps) = &mut self.dependencies {
            for value in deps.values_mut() {
                *value = copy_value(value, rewrite);
            }
        }

        for value in [&mut self.additional_properties, &mut self.additional_items]
            .into_iter()
            .flatten()
        {
            if value.is_object() {
                *value = copy_value(value, rewrite);
            }
        }
    }
}

/// `copySchemaValue`: copies a schema held as a generic value, rewriting `$ref` strings.
pub(super) fn copy_value(value: &Value, rewrite: &dyn Fn(&str) -> String) -> Value {
    const MAPS: [&str; 5] = [
        "properties",
        "patternProperties",
        "definitions",
        "$defs",
        "dependencies",
    ];
    const SCHEMAS: [&str; 12] = [
        "items",
        "additionalItems",
        "additionalProperties",
        "contains",
        "propertyNames",
        "not",
        "if",
        "then",
        "else",
        "allOf",
        "anyOf",
        "oneOf",
    ];

    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(keyword, child)| {
                    let child = match (keyword.as_str(), child) {
                        ("$ref", Value::String(r)) => Value::String(rewrite(r)),
                        (k, Value::Object(children)) if MAPS.contains(&k) => Value::Object(
                            children
                                .iter()
                                .map(|(n, s)| (n.clone(), copy_value(s, rewrite)))
                                .collect(),
                        ),
                        (k, _) if SCHEMAS.contains(&k) => copy_value(child, rewrite),
                        _ => child.clone(),
                    };

                    (keyword.clone(), child)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(|i| copy_value(i, rewrite)).collect()),
        other => other.clone(),
    }
}

fn defs_to_definitions(reference: &str) -> String {
    match reference.strip_prefix("#/$defs/") {
        Some(rest) => format!("#/definitions/{rest}"),
        None => reference.to_owned(),
    }
}
