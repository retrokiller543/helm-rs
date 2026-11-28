//! Schema operations `$ref` bundling needs: `WithDefinitionPrefix`.

use std::collections::BTreeMap;

use super::model::Schema;

impl Schema {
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
