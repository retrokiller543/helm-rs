//! The CLI side of the release commands: argv building and output parsing for install, upgrade,
//! rollback, uninstall, test and the read commands (`pkg/cmd/*.go`, Helm v4.3.0).
//!
//! Flags that take an optional value (`--dry-run`, `--wait`) or are booleans with a default of
//! true (`install --server-side`) are always written as `--flag=value`: Helm's flag parser would
//! otherwise read the next word as a positional argument.

mod install;
mod lifecycle;
mod read;

#[cfg(test)]
mod tests;

use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::de::DeserializeOwned;
use serde_json::json;

use super::Invocation;
use crate::command::{ChartPathOptions, ChartRef, Force};
use crate::error::{Error, Result};

/// Writes `--flag=value` when the value is set.
fn equals(inv: &mut Invocation, flag: &str, value: Option<&str>) {
    if let Some(value) = value {
        inv.arg(format!("{flag}={value}"));
    }
}

/// Writes the choice between `--force-replace` and `--force-conflicts`.
fn force(inv: &mut Invocation, force: Option<Force>) {
    match force {
        Some(Force::Replace) => inv.arg("--force-replace"),
        Some(Force::Conflicts) => inv.arg("--force-conflicts"),
        None => {}
    }
}

/// Formats a duration the way Go's `time.ParseDuration` reads it: whole seconds as `300s`, whole
/// milliseconds as `1500ms`, anything finer in nanoseconds.
fn go_duration(duration: Duration) -> String {
    if duration.subsec_nanos() == 0 {
        format!("{}s", duration.as_secs())
    } else if duration.subsec_nanos().is_multiple_of(1_000_000) {
        format!("{}ms", duration.as_millis())
    } else {
        format!("{}ns", duration.as_nanos())
    }
}

/// Writes `--timeout` when set.
fn timeout(inv: &mut Invocation, timeout: Option<Duration>) {
    inv.option("--timeout", timeout.map(go_duration).as_ref());
}

/// Writes `--labels key=value` once per label.
fn labels(inv: &mut Invocation, labels: &std::collections::BTreeMap<String, String>) {
    let pairs: Vec<String> = labels.iter().map(|(k, v)| format!("{k}={v}")).collect();

    inv.each("--labels", &pairs);
}

/// Requests Helm's JSON output.
fn json_output(inv: &mut Invocation) {
    inv.arg("-o");
    inv.arg("json");
}

/// Parses JSON output into `T`.
fn parse_json<T: DeserializeOwned>(command: &'static str, stdout: &str) -> Result<T> {
    serde_json::from_str(stdout).map_err(|e| Error::Parse {
        command,
        message: e.to_string(),
    })
}

/// Writes the chart download flags. A password is delivered through a temporary registry config
/// (see [`ChartPathOptions`]), never as `--password`.
fn chart_path(inv: &mut Invocation, chart: &ChartRef, o: &ChartPathOptions) -> Result<()> {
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
        let config = json!({ "auths": { host: { "auth": auth } } });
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
