//! Schema operations the dependency merge and `$ref` bundling need: `DisableRequiredProperties`,
//! `GetPropertyAtPath`, `SetPropertyAtPath` and `WithDefinitionPrefix`.

use std::collections::BTreeMap;

use super::model::Schema;
use super::tree_ops::Slot;

impl Schema {
    /// `DisableRequiredProperties`: clears every `required` below (not through `patternProperties`).
    pub(super) fn disable_required(&mut self) {
        self.required.strings = Vec::new();
        self.required.flag = false;

        for (slot, child) in self.children_mut() {
            if slot != Slot::Pattern {
                child.disable_required();
            }
        }
    }

    /// `GetPropertyAtPath`: follows a dotted path through `properties`.
    pub(super) fn property_at(&self, path: &str) -> Option<&Schema> {
        let mut current = self;

        for part in path.split('.').filter(|p| !p.is_empty()) {
            current = current.properties.as_ref()?.get(part)?;
        }

        Some(current)
    }

    /// `SetPropertyAtPath`: like [`Self::property_at`], creating missing object schemas.
    pub(super) fn property_at_or_create(&mut self, path: &str) -> &mut Schema {
        let mut current = self;

        for part in path.split('.').filter(|p| !p.is_empty()) {
            current = current
                .properties
                .get_or_insert_with(BTreeMap::new)
                .entry(part.to_owned())
                .or_insert_with(|| Schema {
                    types: vec!["object".to_owned()],
                    title: part.to_owned(),
                    properties: Some(BTreeMap::new()),
                    ..Schema::default()
                });
        }

        current
    }

    /// `WithDefinitionPrefix`: renames each definition to `prefix/name` and fixes the refs.
    pub(super) fn with_definition_prefix(mut self, prefix: &str) -> Self {
        let Some(definitions) = self.definitions.as_ref().filter(|d| !d.is_empty()) else {
            return self;
        };
        let renamed: BTreeMap<String, String> = definitions
            .keys()
            .map(|n| (n.clone(), format!("{prefix}/{n}")))
            .collect();
        let rewrite = |r: &str| -> String {
            let Some(pointer) = r.strip_prefix("#/definitions/") else {
                return r.to_owned();
            };
            let (name, rest) = match pointer.split_once('/') {
                Some((n, rest)) => (n, Some(rest)),
                None => (pointer, None),
            };
            let name = name.replace("~1", "/").replace("~0", "~");

            match renamed.get(&name) {
                Some(new) => {
                    let mut out = format!(
                        "#/definitions/{}",
                        new.replace('~', "~0").replace('/', "~1")
                    );

                    if let Some(rest) = rest {
                        out.push('/');
                        out.push_str(rest);
                    }

                    out
                }
                None => r.to_owned(),
            }
        };

        self.rewrite_refs(&rewrite);

        if let Some(defs) = self.definitions.take() {
            self.definitions = Some(
                defs.into_iter()
                    .map(|(n, d)| (renamed.get(&n).cloned().unwrap_or(n), d))
                    .collect(),
            );
        }

        self
    }

    fn rewrite_refs(&mut self, rewrite: &dyn Fn(&str) -> String) {
        self.reference = rewrite(&self.reference);
        self.rewrite_values(rewrite);

        for (_, child) in self.children_mut() {
            child.rewrite_refs(rewrite);
        }
    }
}
