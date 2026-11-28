use super::super::release::common_flags;
use crate::cli::{CliCommand, Invocation, chart_path, flags};
use crate::command::{DryRun, ReleaseName, Template, Templated};
use crate::error::{Error, Result};
use crate::manifest::Rendered;

impl CliCommand for Template {
    fn build(&self, inv: &mut Invocation) -> Result<()> {
        if self.dry_run == Some(DryRun::None) {
            return Err(Error::InvalidCommand(
                "helm template is always a dry run: use client or server".to_owned(),
            ));
        }

        inv.arg("template");

        if let Some(ReleaseName::Named(name)) = &self.name {
            inv.arg(name);
        }

        inv.arg(self.chart.as_os_str());

        match &self.name {
            None | Some(ReleaseName::Named(_)) => {}
            Some(ReleaseName::Generated) => inv.arg("--generate-name"),
            Some(ReleaseName::Template(template)) => {
                inv.option("--name-template", Some(template));
            }
        }

        chart_path(inv, &self.chart, &self.chart_path)?;
        inv.values(&self.values)?;
        common_flags!(inv, self);
        flags! { inv, self;
            each("--api-versions", api_versions);
            switch("--include-crds", include_crds);
            switch("--is-upgrade", is_upgrade);
            option("--kube-version", kube_version);
            option("--output-dir", output_dir);
            switch("--release-name", use_release_name);
            switch("--replace", replace);
        }
        inv.equals(
            "--server-side",
            self.server_side.map(|on| if on { "true" } else { "false" }),
        );
        flags! { inv, self;
            each("--show-only", show_only);
            switch("--skip-tests", skip_tests);
        }

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Templated> {
        if self.output_dir.is_some() {
            return Ok(Templated::Written(written(&stdout)));
        }

        Ok(Templated::Rendered(Rendered::parse(&stdout)?))
    }
}

/// The paths of the `wrote <path>` lines of `--output-dir`, each once: a file with several hooks
/// is written once and appended to for the others.
fn written(stdout: &str) -> Vec<std::path::PathBuf> {
    let mut paths: Vec<std::path::PathBuf> = Vec::new();

    for path in stdout
        .lines()
        .filter_map(|line| line.strip_prefix("wrote "))
    {
        if !paths.iter().any(|seen| seen.as_os_str() == path) {
            paths.push(path.into());
        }
    }

    paths
}
