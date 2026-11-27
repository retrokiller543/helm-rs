use serde::de::DeserializeOwned;

use super::{CliCommand, Invocation, flags};
use crate::command::{HubChart, RepoChart, SearchHub, SearchRepo};
use crate::error::{Error, Result};

#[cfg(test)]
mod tests;

/// Parses the JSON array of a search.
fn parse_json<T: DeserializeOwned>(command: &'static str, stdout: &str) -> Result<Vec<T>> {
    serde_json::from_str(stdout).map_err(|e| Error::Parse {
        command,
        message: e.to_string(),
    })
}

impl CliCommand for SearchHub {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("search");
        inv.arg("hub");

        if let Some(keyword) = &self.keyword {
            inv.arg(keyword);
        }

        inv.arg("--output");
        inv.arg("json");

        flags! { inv, self;
            option("--endpoint", endpoint);
            switch("--fail-on-no-result", fail_on_no_result);
        }

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Vec<HubChart>> {
        parse_json("helm search hub", &stdout)
    }
}

impl CliCommand for SearchRepo {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("search");
        inv.arg("repo");

        if let Some(keyword) = &self.keyword {
            inv.arg(keyword);
        }

        inv.arg("--output");
        inv.arg("json");

        flags! { inv, self;
            switch("--devel", devel);
            switch("--fail-on-no-result", fail_on_no_result);
            switch("--regexp", regexp);
            option("--version", version);
            switch("--versions", versions);
        }

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Vec<RepoChart>> {
        parse_json("helm search repo", &stdout)
    }
}
