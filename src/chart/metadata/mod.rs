//! `Chart.yaml` and `Chart.lock`, mirroring Helm v4.3.0 `pkg/chart/v2` (`metadata.go`,
//! `dependency.go`); `internal/chart/v3` is identical for these types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A chart maintainer (`Chart.yaml` `maintainers`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Maintainer {
    /// User or organisation name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Optional contact email.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub email: String,
    /// Optional URL.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub url: String,
}

/// A chart dependency, in `Chart.yaml` `dependencies` and `Chart.lock`.
///
/// Field order matters: [`hash_dependencies`](super::digest::hash_dependencies) serialises it
/// exactly like Go's `json.Marshal` of Helm's struct.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dependency {
    /// Name; must match the dependency's own `Chart.yaml`.
    pub name: String,
    /// Version or version range (a lock holds exactly one version).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// Repository URL, `file://` path, `oci://` reference or `@alias`.
    pub repository: String,
    /// Values path that enables or disables the dependency.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// Tags grouping dependencies for enabling together.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub tags: Vec<String>,
    /// Whether the chart is loaded.
    #[serde(skip_serializing_if = "is_false")]
    pub enabled: bool,
    /// Values to import: a child key string, or a `{child, parent}` mapping.
    #[serde(rename = "import-values", skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub import_values: Vec<Value>,
    /// Alias the dependency is rendered under.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub alias: String,
}

/// The `Chart.yaml` model. A YAML `null` inside `maintainers` or `dependencies` is kept as
/// `None` so that [`Metadata::validate`] can reject it like Helm.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metadata {
    /// Chart name. Required.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Project home page.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub home: String,
    /// Source code URLs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub sources: Vec<String>,
    /// Chart version, semver 2 (leniently: `1`, `v1.2` are accepted). Required.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// One-sentence description.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Keywords.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub keywords: Vec<String>,
    /// Maintainers.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub maintainers: Vec<Option<Maintainer>>,
    /// Icon URL.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// Chart API version: `v1`, `v2` (`v3` loads but Helm 4.3 actions reject it). Required.
    #[serde(rename = "apiVersion", skip_serializing_if = "String::is_empty")]
    pub api_version: String,
    /// Condition that enables the chart (a string, as in Helm's `Metadata`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// Tags that enable the chart (a string, as in Helm's `Metadata`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tags: String,
    /// Version of the application the chart deploys.
    #[serde(rename = "appVersion", skip_serializing_if = "String::is_empty")]
    pub app_version: String,
    /// Whether the chart is deprecated.
    #[serde(skip_serializing_if = "is_false")]
    pub deprecated: bool,
    /// Annotations, uninterpreted by Helm.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub annotations: std::collections::BTreeMap<String, String>,
    /// Semver constraint on the Kubernetes version.
    #[serde(rename = "kubeVersion", skip_serializing_if = "String::is_empty")]
    pub kube_version: String,
    /// Dependencies (apiVersion v2; v1 charts use `requirements.yaml`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub dependencies: Vec<Option<Dependency>>,
    /// `application` (default) or `library`.
    #[serde(rename = "type", skip_serializing_if = "String::is_empty")]
    pub chart_type: String,
}

/// The `Chart.lock` model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lock {
    /// When the lock was generated, RFC 3339 text (Go's `time.Time`).
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub generated: String,
    /// `sha256:` hash of the requested and locked dependencies; see
    /// [`hash_dependencies`](super::digest::hash_dependencies).
    pub digest: String,
    /// Locked dependencies.
    #[serde(deserialize_with = "crate::go_json::null_default")]
    pub dependencies: Vec<Option<Dependency>>,
}

/// A violation found by [`Metadata::validate`]; the text is Helm's `ValidationError`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("validation: {0}")]
pub struct ValidationError(pub String);

/// `serde` helper: omit `false`; the reference is what `skip_serializing_if` passes.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(value: &bool) -> bool {
    !*value
}

/// Replaces whitespace with a space and drops non-printable characters (Go `sanitizeString`).
fn sanitize(text: &str) -> String {
    text.chars()
        .filter_map(|c| {
            if c.is_whitespace() {
                Some(' ')
            } else if c.is_control() || c == '\u{feff}' {
                None
            } else {
                Some(c)
            }
        })
        .collect()
}

/// Reports whether `version` is accepted by `semver.NewVersion` of Masterminds semver v3.
///
/// That is lenient: an optional `v`, one to three numeric parts, a pre-release whose numeric
/// identifiers have no leading zero, and build metadata.
#[must_use]
pub fn is_valid_semver(version: &str) -> bool {
    let rest = version.strip_prefix('v').unwrap_or(version);
    let (rest, build) = match rest.split_once('+') {
        Some((r, b)) => (r, Some(b)),
        None => (rest, None),
    };
    let (core, pre) = match rest.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (rest, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    let numeric = |p: &str| {
        !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u64>().is_ok()
    };
    let identifier =
        |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let pre_ok = pre.is_none_or(|p| {
        p.split('.').all(|id| {
            identifier(id)
                && (!id.bytes().all(|b| b.is_ascii_digit()) || id == "0" || !id.starts_with('0'))
        })
    });
    let build_ok = build.is_none_or(|b| b.split('.').all(identifier));

    (1..=3).contains(&parts.len()) && parts.iter().all(|p| numeric(p)) && pre_ok && build_ok
}

impl Metadata {
    /// Sanitises string fields and checks the metadata like Helm's `Metadata.Validate`.
    ///
    /// Like Helm this normalises in place (whitespace becomes a space, non-printable characters
    /// are dropped) before checking apiVersion, name (`.`, `..` and path separators are
    /// rejected), semver version, type, maintainers and dependencies (alias characters, a name
    /// or alias used twice).
    ///
    /// # Errors
    /// The first violation, with Helm's message.
    pub fn validate(&mut self) -> Result<(), ValidationError> {
        for field in [
            &mut self.name,
            &mut self.description,
            &mut self.home,
            &mut self.icon,
            &mut self.condition,
            &mut self.tags,
            &mut self.app_version,
            &mut self.kube_version,
        ] {
            *field = sanitize(field);
        }
        for text in self.sources.iter_mut().chain(&mut self.keywords) {
            *text = sanitize(text);
        }

        let fail = |message: String| Err(ValidationError(message));

        if self.api_version.is_empty() {
            return fail("chart.metadata.apiVersion is required".into());
        }
        if self.name.is_empty() {
            return fail("chart.metadata.name is required".into());
        }
        if self.name == "." || self.name == ".." {
            return fail(format!(
                "chart.metadata.name {:?} is not allowed",
                self.name
            ));
        }
        if self.name.contains('/') {
            return fail(format!("chart.metadata.name {:?} is invalid", self.name));
        }
        if self.version.is_empty() {
            return fail("chart.metadata.version is required".into());
        }
        if !is_valid_semver(&self.version) {
            return fail(format!(
                "chart.metadata.version {:?} is invalid",
                self.version
            ));
        }
        if !matches!(self.chart_type.as_str(), "" | "application" | "library") {
            return fail("chart.metadata.type must be application or library".into());
        }

        for maintainer in &mut self.maintainers {
            let Some(m) = maintainer else {
                return fail("maintainers must not contain empty or null nodes".into());
            };

            m.name = sanitize(&m.name);
            m.email = sanitize(&m.email);
            m.url = sanitize(&m.url);
        }

        let mut seen: Vec<String> = Vec::new();

        for dependency in &mut self.dependencies {
            let Some(d) = dependency else {
                return fail("dependencies must not contain empty or null nodes".into());
            };

            d.validate()?;

            let key = if d.alias.is_empty() {
                &d.name
            } else {
                &d.alias
            };

            if seen.contains(key) {
                return fail(format!(
                    "more than one dependency with name or alias {key:?}"
                ));
            }
            seen.push(key.clone());
        }

        Ok(())
    }
}

impl Dependency {
    /// Sanitises the fields and checks the alias, like Helm's `Dependency.Validate`.
    ///
    /// # Errors
    /// When the alias contains anything but letters, digits, `_` and `-`.
    pub fn validate(&mut self) -> Result<(), ValidationError> {
        for field in [
            &mut self.name,
            &mut self.version,
            &mut self.repository,
            &mut self.condition,
        ] {
            *field = sanitize(field);
        }
        for tag in &mut self.tags {
            *tag = sanitize(tag);
        }

        let alias_ok = self
            .alias
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');

        if !alias_ok {
            return Err(ValidationError(format!(
                "dependency {:?} has disallowed characters in the alias",
                self.name
            )));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests;
