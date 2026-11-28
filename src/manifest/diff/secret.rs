//! Hiding or decoding Secret values (`diff/diff.go` `redactSecrets`, `decodeSecrets`).

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Map, Value};

use super::SecretMode;
use super::object::View;
use crate::manifest::Error;

/// The Secret's values after the API server's `stringData` merge (`preHandleSecrets`): `data`
/// base64 decoded, then `stringData` on top. A value that is not valid base64 counts as its own
/// text, and anything that is not a string as its JSON, so that comparing and measuring never
/// fail; the bytes are only compared and counted, never shown.
fn secret_data(value: &Value) -> BTreeMap<String, Vec<u8>> {
    let mut data = BTreeMap::new();

    if let Some(Value::Object(entries)) = value.get("data") {
        for (key, entry) in entries {
            let bytes = entry.as_str().map_or_else(
                || entry.to_string().into_bytes(),
                |text| {
                    STANDARD
                        .decode(text)
                        .unwrap_or_else(|_| text.as_bytes().to_vec())
                },
            );

            data.insert(key.clone(), bytes);
        }
    }

    if let Some(Value::Object(entries)) = value.get("stringData") {
        for (key, entry) in entries {
            let bytes = entry.as_str().map_or_else(
                || entry.to_string().into_bytes(),
                |text| text.as_bytes().to_vec(),
            );

            data.insert(key.clone(), bytes);
        }
    }

    data
}

/// The marker of one redacted value: `kept` for a value present and equal on the other side.
fn marker(length: usize, kept: bool, side: char) -> String {
    let prefix = if kept {
        "REDACTED".to_owned()
    } else {
        side.to_string().repeat(8)
    };

    format!("{prefix} # ({length} bytes)")
}

/// The top-level keys of a typed Secret in the order Kubernetes serialises them (`v1.Secret`).
const SECRET_ORDER: [&str; 7] = [
    "apiVersion",
    "kind",
    "metadata",
    "immutable",
    "data",
    "stringData",
    "type",
];
/// The `metadata` keys in the order Kubernetes serialises them (`metav1.ObjectMeta`).
const METADATA_ORDER: [&str; 14] = [
    "name",
    "generateName",
    "namespace",
    "uid",
    "resourceVersion",
    "generation",
    "creationTimestamp",
    "deletionTimestamp",
    "deletionGracePeriodSeconds",
    "labels",
    "annotations",
    "ownerReferences",
    "finalizers",
    "managedFields",
];

/// The Secret as a YAML mapping with its keys in the order the plugin prints them, which is
/// the typed Secret's, not alphabetical (the plugin re-encodes a `v1.Secret`); keys outside that
/// order follow sorted.
fn ordered(value: &Value) -> Result<serde_norway::Value, Error> {
    let to_yaml = |value: &Value| {
        serde_norway::to_value(value).map_err(|error| Error::Serialize(error.to_string()))
    };
    let Value::Object(top) = value else {
        return to_yaml(value);
    };
    let mut mapping = serde_norway::Mapping::new();
    let keys = SECRET_ORDER.iter().copied().chain(
        top.keys()
            .map(String::as_str)
            .filter(|key| !SECRET_ORDER.contains(key)),
    );

    for key in keys.filter(|key| top.contains_key(*key)) {
        let entry = if let (Some(Value::Object(metadata)), "metadata") = (top.get(key), key) {
            let mut inner = serde_norway::Mapping::new();
            let names = METADATA_ORDER.iter().copied().chain(
                metadata
                    .keys()
                    .map(String::as_str)
                    .filter(|name| !METADATA_ORDER.contains(name)),
            );

            for name in names.filter(|name| metadata.contains_key(*name)) {
                inner.insert(name.into(), to_yaml(&metadata[name])?);
            }

            serde_norway::Value::Mapping(inner)
        } else {
            to_yaml(&top[key])?
        };

        mapping.insert(key.into(), entry);
    }

    Ok(serde_norway::Value::Mapping(mapping))
}

/// Replaces the Secret's `data` and `stringData` in `view`, then renders its text again with
/// the leading `# Source:` comment kept. `entries` are the new `data` (or `stringData` when
/// `decoded`); an object with no values keeps neither key.
fn rewrite(
    view: &mut View,
    entries: Map<String, Value>,
    decoded: bool,
) -> Result<(), crate::manifest::Error> {
    let key = if decoded { "stringData" } else { "data" };

    if let Value::Object(object) = &mut view.value {
        object.remove("data");
        object.remove("stringData");

        if !entries.is_empty() {
            object.insert(key.to_owned(), Value::Object(entries));
        }
    }

    view.render(&ordered(&view.value)?)
}

/// Applies `mode` to the two sides of one Secret, either of which may be missing. Nothing
/// secret is kept: only the lengths and whether a value equals the other side's.
pub(super) fn apply(
    mode: SecretMode,
    old: Option<&mut View>,
    new: Option<&mut View>,
) -> Result<(), crate::manifest::Error> {
    if mode == SecretMode::Show {
        return Ok(());
    }

    let old_data = old.as_deref().map(|view| secret_data(&view.value));
    let new_data = new.as_deref().map(|view| secret_data(&view.value));

    for (view, own, other, side) in [
        (old, &old_data, &new_data, '-'),
        (new, &new_data, &old_data, '+'),
    ] {
        let (Some(view), Some(own)) = (view, own) else {
            continue;
        };
        let entries = own
            .iter()
            .map(|(key, bytes)| {
                let text = if mode == SecretMode::Decode {
                    String::from_utf8_lossy(bytes).into_owned()
                } else {
                    let kept = other.as_ref().is_some_and(|other| {
                        other.get(key).map_or(&[][..], Vec::as_slice) == bytes.as_slice()
                    });

                    marker(bytes.len(), kept, side)
                };

                (key.clone(), Value::String(text))
            })
            .collect();

        rewrite(view, entries, mode == SecretMode::Decode)?;
    }

    Ok(())
}
