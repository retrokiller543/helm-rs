//! The chart download flags every chart-fetching command shares, and the private registry config
//! that carries an OCI password.

use std::path::{Path, PathBuf};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use super::Invocation;
use crate::command::{ChartPathOptions, ChartRef};
use crate::error::{Error, Result};

/// Writes the chart download flags. A password is delivered through a temporary registry config
/// (see [`ChartPathOptions`]), never as `--password`.
pub(crate) fn chart_path(
    inv: &mut Invocation,
    chart: &ChartRef,
    o: &ChartPathOptions,
) -> Result<()> {
    let mut username = o.username.as_deref();

    if let Some(password) = &o.password {
        let ChartRef::Oci(reference) = chart else {
            return Err(Error::InvalidCommand(
                "Helm 4.3 reads a chart repository password only from --password or the \
                 repository config; add the repository with a password and reference the chart \
                 as repo/chart"
                    .to_owned(),
            ));
        };
        let user = username.take().ok_or_else(|| {
            Error::InvalidCommand("a registry password needs a username".to_owned())
        })?;
        let host = reference.strip_prefix("oci://").unwrap_or(reference);
        let host = host.split('/').next().unwrap_or(host);
        let auth = STANDARD.encode(format!("{user}:{}", password.expose()));
        let mut config = read_registry_config(&effective_registry_config(inv))?;

        config["auths"][host] = json!({ "auth": auth });

        let path = inv.temp_file(&serde_json::to_vec(&config)?)?;

        inv.option("--registry-config", Some(&path));
    }

    inv.option("--version", o.version.as_ref());
    inv.switch("--verify", o.verify);
    inv.option("--keyring", o.keyring.as_ref());
    inv.option("--repo", o.repo.as_ref());
    inv.option("--username", username);
    inv.option("--cert-file", o.cert_file.as_ref());
    inv.option("--key-file", o.key_file.as_ref());
    inv.option("--ca-file", o.ca_file.as_ref());
    inv.switch("--insecure-skip-tls-verify", o.insecure_skip_tls_verify);
    inv.switch("--plain-http", o.plain_http);
    inv.switch("--pass-credentials", o.pass_credentials);

    Ok(())
}

/// The registry config Helm would read: the last `--registry-config` of the invocation, else
/// `registry/config.json` below `HELM_CONFIG_HOME`, `$XDG_CONFIG_HOME/helm` or the platform
/// default (`pkg/helmpath/lazypath.go`, v4.3.0).
fn effective_registry_config(inv: &Invocation) -> PathBuf {
    let flag = inv
        .args
        .iter()
        .rposition(|arg| arg == "--registry-config")
        .and_then(|at| inv.args.get(at + 1));
    let config_home = inv
        .env
        .iter()
        .find(|(key, _)| key == "HELM_CONFIG_HOME")
        .map(|(_, value)| PathBuf::from(value));
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(|value| PathBuf::from(value).join("helm"));
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let platform = if cfg!(target_os = "macos") {
        home.join("Library/Preferences/helm")
    } else {
        home.join(".config/helm")
    };

    match flag {
        Some(path) => PathBuf::from(path),
        None => config_home
            .or(xdg)
            .unwrap_or(platform)
            .join("registry/config.json"),
    }
}

/// Reads a docker-style registry config as a JSON object with an `auths` object; a missing file
/// is an empty config. Other keys (credential helpers) are kept.
fn read_registry_config(path: &Path) -> Result<Value> {
    let mut config = match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(e.into()),
    };

    if !config.is_object() {
        return Err(Error::InvalidCommand(format!(
            "the registry config {} is not a JSON object",
            path.display()
        )));
    }

    if !config["auths"].is_object() {
        config["auths"] = json!({});
    }

    Ok(config)
}
