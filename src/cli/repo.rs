use std::time::Duration;

use super::{CliCommand, Invocation, flags};
use crate::command::{RepoAdd, RepoIndex, RepoList, RepoRemove, RepoUpdate, Repository};
use crate::error::{Error, Result};

#[cfg(test)]
mod tests;

/// Formats a timeout the way Go's `time.ParseDuration` accepts it: whole seconds when possible,
/// else milliseconds.
pub(super) fn go_duration(duration: Duration) -> String {
    if duration.subsec_nanos() == 0 {
        format!("{}s", duration.as_secs())
    } else {
        format!("{}ms", duration.as_millis())
    }
}

impl CliCommand for RepoAdd {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        if self.password.is_some() && self.username.is_none() {
            return Err(Error::InvalidCommand(
                "repo add reads the password from stdin only when a username is set".to_owned(),
            ));
        }

        inv.arg("repo");
        inv.arg("add");
        inv.arg(&self.name);
        inv.arg(&self.url);

        flags! { inv, self;
            option("--username", username);
            switch("--pass-credentials", pass_credentials);
            switch("--force-update", force_update);
            switch("--allow-deprecated-repos", allow_deprecated_repos);
            option("--cert-file", cert_file);
            option("--key-file", key_file);
            option("--ca-file", ca_file);
            switch("--insecure-skip-tls-verify", insecure_skip_tls_verify);
        }

        inv.option("--timeout", self.timeout.map(go_duration).as_ref());

        if let Some(password) = &self.password {
            inv.arg("--password-stdin");
            inv.stdin = Some(password.expose().as_bytes().to_vec());
        }

        Ok(())
    }

    fn parse(&self, _stdout: String) -> Result<()> {
        Ok(())
    }
}

impl CliCommand for RepoIndex {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("repo");
        inv.arg("index");
        inv.arg(&self.dir);

        flags! { inv, self;
            option("--url", url);
            option("--merge", merge);
            switch("--json", json);
        }

        Ok(())
    }

    fn parse(&self, _stdout: String) -> Result<()> {
        Ok(())
    }
}

impl CliCommand for RepoList {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("repo");
        inv.arg("list");
        inv.arg("--output");
        inv.arg("json");

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Vec<Repository>> {
        serde_json::from_str(&stdout).map_err(|e| Error::Parse {
            command: "helm repo list",
            message: e.to_string(),
        })
    }
}

impl CliCommand for RepoRemove {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        if self.names.is_empty() {
            return Err(Error::InvalidCommand(
                "repo remove needs at least one repository".to_owned(),
            ));
        }

        inv.arg("repo");
        inv.arg("remove");

        for name in &self.names {
            inv.arg(name);
        }

        Ok(())
    }

    fn parse(&self, _stdout: String) -> Result<()> {
        Ok(())
    }
}

impl CliCommand for RepoUpdate {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("repo");
        inv.arg("update");

        for name in &self.names {
            inv.arg(name);
        }

        inv.option("--timeout", self.timeout.map(go_duration).as_ref());

        Ok(())
    }

    fn parse(&self, _stdout: String) -> Result<()> {
        Ok(())
    }
}
