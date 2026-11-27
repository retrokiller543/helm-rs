use std::path::PathBuf;

use crate::backend::Command;
use crate::options::Secret;

/// `helm registry login`: stores credentials for an OCI registry in the registry config.
///
/// The password or identity token reaches Helm through `--password-stdin` (never argv). Without a
/// password Helm prompts on a terminal, which a backend run does not have, so it fails.
#[derive(Debug, Clone, PartialEq)]
pub struct RegistryLogin {
    /// The registry host (`host`).
    pub host: String,
    /// Flag `--username` (`-u`); empty with a password means an identity token.
    pub username: Option<String>,
    /// Flag `--password-stdin`: the password or identity token, written to Helm's stdin.
    pub password: Option<Secret>,
    /// Flag `--cert-file`: the SSL client certificate.
    pub cert_file: Option<PathBuf>,
    /// Flag `--key-file`: the SSL client key.
    pub key_file: Option<PathBuf>,
    /// Flag `--ca-file`: the CA bundle that verifies the server.
    pub ca_file: Option<PathBuf>,
    /// Flag `--insecure`: allow connections to a TLS registry without certificates.
    pub insecure: bool,
    /// Flag `--plain-http`: use insecure HTTP connections.
    pub plain_http: bool,
}

impl RegistryLogin {
    /// Logs in to `host` with Helm's defaults.
    #[must_use]
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            username: None,
            password: None,
            cert_file: None,
            key_file: None,
            ca_file: None,
            insecure: false,
            plain_http: false,
        }
    }
}

impl Command for RegistryLogin {
    type Output = ();
}

/// `helm registry logout`: removes the stored credentials of a registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryLogout {
    /// The registry host (`host`).
    pub host: String,
}

impl RegistryLogout {
    /// Logs out of `host`.
    #[must_use]
    pub fn new(host: impl Into<String>) -> Self {
        Self { host: host.into() }
    }
}

impl Command for RegistryLogout {
    type Output = ();
}
