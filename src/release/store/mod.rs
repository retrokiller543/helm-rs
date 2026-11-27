//! Reads release records from the cluster (`pkg/storage/driver/secrets.go`, `cfgmaps.go`,
//! `pkg/storage/storage.go`). Read-only: nothing is ever written.
//!
//! Helm stores each revision as a Secret (default) or `ConfigMap` named
//! `sh.helm.release.v1.<name>.v<revision>`, labelled `name`, `owner=helm`, `status` and
//! `version`, with the encoded record under `data.release`.

use std::collections::BTreeMap;

use k8s_openapi::api::core::v1::{ConfigMap, Secret};
use kube::{Api, Client, api::ListParams};

use super::{Error, Release, Revision};

/// The storage object name prefix (`HelmStorageType`).
const STORAGE_TYPE: &str = "sh.helm.release.v1";
/// The labels Helm reserves for itself; they are not custom release labels.
const SYSTEM_LABELS: [&str; 6] = [
    "name",
    "owner",
    "status",
    "version",
    "createdAt",
    "modifiedAt",
];

/// Which Kubernetes object holds the records (`HELM_DRIVER`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Driver {
    /// Secrets of type `helm.sh/release.v1` (Helm's default).
    #[default]
    Secret,
    /// `ConfigMaps`.
    ConfigMap,
}

/// A read-only view of the releases stored in one namespace.
#[derive(Clone)]
pub struct ReleaseStore {
    client: Client,
    namespace: String,
    driver: Driver,
}

impl ReleaseStore {
    /// A store over the Secrets of `namespace`.
    pub fn new(client: Client, namespace: impl Into<String>) -> Self {
        Self {
            client,
            namespace: namespace.into(),
            driver: Driver::default(),
        }
    }

    /// Reads from `driver` instead of Secrets.
    #[must_use]
    pub fn with_driver(mut self, driver: Driver) -> Self {
        self.driver = driver;

        self
    }

    /// One revision of a release, or the latest when `revision` is `None`; `None` if it does not
    /// exist.
    pub async fn get(
        &self,
        name: &str,
        revision: Option<Revision>,
    ) -> Result<Option<Release>, Error> {
        let Some(revision) = revision else {
            return Ok(latest(self.history(name).await?));
        };

        Ok(self
            .fetch(Some(&object_name(name, revision)), None)
            .await?
            .pop())
    }

    /// Every revision of a release, oldest first (the `Storage.History` query).
    pub async fn history(&self, name: &str) -> Result<Vec<Release>, Error> {
        Ok(by_revision(
            self.fetch(None, Some(&selector(Some(name), None))).await?,
        ))
    }

    /// The latest revision of every release, sorted by name (like `helm list --all`).
    pub async fn list(&self) -> Result<Vec<Release>, Error> {
        Ok(latest_per_name(
            self.fetch(None, Some(&selector(None, None))).await?,
        ))
    }

    /// The latest revision whose `status` label is `deployed` (the `Storage.Deployed` query).
    pub async fn deployed(&self, name: &str) -> Result<Option<Release>, Error> {
        let selector = selector(Some(name), Some("deployed"));

        Ok(latest(self.fetch(None, Some(&selector)).await?))
    }

    /// Reads and decodes the objects named `key` or matching `selector`.
    async fn fetch(
        &self,
        key: Option<&str>,
        selector: Option<&str>,
    ) -> Result<Vec<Release>, Error> {
        let params = ListParams::default().labels(selector.unwrap_or_default());

        match self.driver {
            Driver::Secret => {
                let api = Api::<Secret>::namespaced(self.client.clone(), &self.namespace);
                let objects = match key {
                    Some(key) => api.get_opt(key).await?.into_iter().collect(),
                    None => api.list(&params).await?.items,
                };

                objects
                    .into_iter()
                    .map(|object| {
                        let record = object
                            .data
                            .as_ref()
                            .and_then(|data| data.get("release"))
                            .map(|bytes| bytes.0.as_slice());

                        decode_object(
                            object.metadata.name.as_deref().unwrap_or_default(),
                            object.metadata.labels.as_ref(),
                            record,
                        )
                    })
                    .collect()
            }
            Driver::ConfigMap => {
                let api = Api::<ConfigMap>::namespaced(self.client.clone(), &self.namespace);
                let objects = match key {
                    Some(key) => api.get_opt(key).await?.into_iter().collect(),
                    None => api.list(&params).await?.items,
                };

                objects
                    .into_iter()
                    .map(|object| {
                        let record = object
                            .data
                            .as_ref()
                            .and_then(|data| data.get("release"))
                            .map(String::as_bytes);

                        decode_object(
                            object.metadata.name.as_deref().unwrap_or_default(),
                            object.metadata.labels.as_ref(),
                            record,
                        )
                    })
                    .collect()
            }
        }
    }
}

/// The storage object name of a revision (`makeKey`): `sh.helm.release.v1.<name>.v<revision>`.
fn object_name(name: &str, revision: Revision) -> String {
    format!("{STORAGE_TYPE}.{name}.v{revision}")
}

/// The label selector for a release's records: `owner=helm`, plus `name` and `status` when given.
fn selector(name: Option<&str>, status: Option<&str>) -> String {
    let mut parts = Vec::new();

    if let Some(name) = name {
        parts.push(format!("name={name}"));
    }
    parts.push("owner=helm".to_owned());
    if let Some(status) = status {
        parts.push(format!("status={status}"));
    }

    parts.join(",")
}

/// Sorts records by revision, oldest first.
fn by_revision(mut releases: Vec<Release>) -> Vec<Release> {
    releases.sort_by_key(|release| release.version);

    releases
}

/// The record with the highest revision.
fn latest(releases: Vec<Release>) -> Option<Release> {
    releases.into_iter().max_by_key(|release| release.version)
}

/// The highest revision of every release name, sorted by name.
fn latest_per_name(mut releases: Vec<Release>) -> Vec<Release> {
    let mut latest: Vec<Release> = Vec::new();

    releases.sort_by(|a, b| (&a.name, a.version).cmp(&(&b.name, b.version)));
    for release in releases {
        match latest.last_mut() {
            Some(last) if last.name == release.name => *last = release,
            _ => latest.push(release),
        }
    }

    latest
}

/// Decodes one storage object's record and attaches its custom labels (system labels removed).
/// A failure names the object.
fn decode_object(
    name: &str,
    labels: Option<&BTreeMap<String, String>>,
    record: Option<&[u8]>,
) -> Result<Release, Error> {
    let Some(record) = record else {
        return Err(Error::MissingRecord(name.to_owned()));
    };
    let mut release = Release::decode(record).map_err(|source| Error::Object {
        name: name.to_owned(),
        source: Box::new(source),
    })?;

    release.labels = labels
        .into_iter()
        .flatten()
        .filter(|(key, _)| !SYSTEM_LABELS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();

    Ok(release)
}

#[cfg(test)]
mod tests;
