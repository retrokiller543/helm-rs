//! Helm's `CoalesceValues` for a chart without subcharts (`pkg/chart/common/util/coalesce.go`).

use serde_json::{Map, Value};

use super::Error;
use crate::chart::Chart;

/// Merges `user` over the chart's default values exactly as Helm's `CoalesceValues`.
///
/// Mappings merge, scalars and lists are replaced, a user `null` removes a chart default, and
/// `null`s inside chart defaults are dropped.
pub(super) fn coalesce(chart: &Chart, user: &Value) -> Result<Value, Error> {
    let mut dest = match user {
        Value::Object(map) => map.clone(),
        Value::Null => Map::new(),
        _ => return Err(Error::Unsupported("user values must be a mapping")),
    };
    let defaults = match &chart.values {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };

    for (key, default) in defaults {
        match dest.get_mut(&key) {
            Some(Value::Null) => {
                dest.remove(&key);
            }
            Some(Value::Object(table)) => {
                if let Value::Object(mut source) = default {
                    clean_nulls(&mut source);
                    coalesce_tables(table, source);
                }
            }
            Some(_) => {}
            None => {
                let mut default = default;

                if default.is_null() {
                    continue;
                }
                if let Value::Object(map) = &mut default {
                    clean_nulls(map);
                }
                dest.insert(key, default);
            }
        }
    }

    Ok(Value::Object(dest))
}

/// Helm's `coalesceTablesFullKey` with `merge == false`: `dst` is authoritative.
fn coalesce_tables(dst: &mut Map<String, Value>, mut src: Map<String, Value>) {
    let originally_set: Vec<String> = src
        .iter()
        .filter(|(_, v)| !v.is_null())
        .map(|(k, _)| k.clone())
        .collect();

    for (key, value) in dst.iter() {
        if value.is_null() {
            src.insert(key.clone(), Value::Null);
        }
    }

    for (key, value) in src {
        match dst.get_mut(&key) {
            Some(Value::Null) if originally_set.contains(&key) => {
                dst.remove(&key);
            }
            None => {
                dst.insert(key, value);
            }
            Some(Value::Object(existing)) => {
                if let Value::Object(incoming) = value {
                    coalesce_tables(existing, incoming);
                }
            }
            Some(_) => {}
        }
    }
}

/// Recursively removes `null` entries, so chart default `null`s do not leak into the result.
fn clean_nulls(map: &mut Map<String, Value>) {
    map.retain(|_, v| !v.is_null());

    for value in map.values_mut() {
        if let Value::Object(inner) = value {
            clean_nulls(inner);
        }
    }
}
