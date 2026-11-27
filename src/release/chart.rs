//! The chart embedded in a release record (`pkg/chart/v2` and `pkg/chart/common/file.go`).
//!
//! These types mirror the JSON Helm stores, not the chart loader's view: the chart's
//! dependencies are not nested (Helm keeps them unexported) and sub-chart archives travel in
//! `files`.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::time::{always, bytes, bytes_or_null, null_default, omit_zero};

/// The chart a release was made from (`Chart`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Chart {
    /// `Chart.yaml`.
    #[serde(default)]
    pub metadata: Option<Metadata>,
    /// `Chart.lock`.
    #[serde(default)]
    pub lock: Option<Lock>,
    /// The files under `templates/`.
    #[serde(default, deserialize_with = "null_default")]
    pub templates: Vec<File>,
    /// The chart's default `values.yaml` as JSON (`null` when the chart has none).
    #[serde(default)]
    pub values: Value,
    /// The raw `values.schema.json`; empty when the chart has none.
    #[serde(default, with = "bytes_or_null")]
    pub schema: Vec<u8>,
    /// The modification time of the schema (Go's zero time reads as `None`).
    #[serde(default, rename = "schemamodtime", with = "always")]
    pub schema_mod_time: Option<Timestamp>,
    /// Every other chart file (`crds/`, `.helmignore`, sub-chart archives).
    #[serde(default, deserialize_with = "null_default")]
    pub files: Vec<File>,
    /// The modification time of the chart.
    #[serde(
        default,
        rename = "modtime",
        with = "omit_zero",
        skip_serializing_if = "Option::is_none"
    )]
    pub mod_time: Option<Timestamp>,
}

/// A chart file (`common.File`): a name and its bytes, decoded from base64.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct File {
    /// The path relative to the chart root.
    #[serde(default)]
    pub name: String,
    /// The file contents.
    #[serde(default, with = "bytes")]
    pub data: Vec<u8>,
    /// The modification time.
    #[serde(
        default,
        rename = "modtime",
        with = "omit_zero",
        skip_serializing_if = "Option::is_none"
    )]
    pub mod_time: Option<Timestamp>,
}

/// `Chart.yaml` (`Metadata`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Metadata {
    /// The chart name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The project home page.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub home: String,
    /// Source URLs.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub sources: Vec<String>,
    /// The chart version (`SemVer` 2).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// A one-line description.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Search keywords.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub keywords: Vec<String>,
    /// The maintainers.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub maintainers: Vec<Maintainer>,
    /// A URL to an icon.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// The chart API version (`v1` or `v2`).
    #[serde(
        default,
        rename = "apiVersion",
        skip_serializing_if = "String::is_empty"
    )]
    pub api_version: String,
    /// The value path that enables the chart.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// Comma-separated tags that enable the chart.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tags: String,
    /// The version of the application the chart deploys.
    #[serde(
        default,
        rename = "appVersion",
        skip_serializing_if = "String::is_empty"
    )]
    pub app_version: String,
    /// Whether the chart is deprecated.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
    /// Free-form annotations.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "std::collections::BTreeMap::is_empty"
    )]
    pub annotations: std::collections::BTreeMap<String, String>,
    /// The Kubernetes version constraint.
    #[serde(
        default,
        rename = "kubeVersion",
        skip_serializing_if = "String::is_empty"
    )]
    pub kube_version: String,
    /// The declared dependencies.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub dependencies: Vec<Dependency>,
    /// `application` or `library`; empty means application.
    #[serde(default, rename = "type", skip_serializing_if = "String::is_empty")]
    pub kind: String,
}

/// A chart maintainer (`Maintainer`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Maintainer {
    /// The name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The email address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email: String,
    /// A URL.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
}

/// A chart dependency (`Dependency`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Dependency {
    /// The dependency's chart name.
    #[serde(default)]
    pub name: String,
    /// The version or version range.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// The repository URL or alias.
    #[serde(default)]
    pub repository: String,
    /// The value path that enables the dependency.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// Tags that enable the dependency.
    #[serde(
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub tags: Vec<String>,
    /// Whether the dependency is enabled.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enabled: bool,
    /// The `import-values` entries (strings or maps).
    #[serde(
        default,
        rename = "import-values",
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub import_values: Vec<Value>,
    /// The alias the dependency is installed under.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alias: String,
}

/// `Chart.lock` (`Lock`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lock {
    /// When the lock was generated (Go's zero time reads as `None`).
    #[serde(default, with = "always")]
    pub generated: Option<Timestamp>,
    /// The digest of the dependency declaration.
    #[serde(default)]
    pub digest: String,
    /// The locked dependencies.
    #[serde(default, deserialize_with = "null_default")]
    pub dependencies: Vec<Dependency>,
}
