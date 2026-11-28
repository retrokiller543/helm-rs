use crate::cli::invocation::flags;
use crate::cli::{CliCommand, Invocation};
use crate::cli::{chart_path, parse_json};
use crate::command::{Install, ReleaseName, ServerSide, Upgrade, ValuesMode};
use crate::error::Result;
use crate::release::Release;

/// The flags every install-like command (`install`, `upgrade`, `template`) has in common, written
/// for any command struct with these field names. Must match
/// `crate::command::release::release_command`.
macro_rules! common_flags {
    ($inv:ident, $o:ident) => {
        $crate::cli::flags! { $inv, $o;
            switch("--create-namespace", create_namespace);
            switch("--dependency-update", dependency_update);
            option("--description", description);
            switch("--devel", devel);
            switch("--disable-openapi-validation", disable_openapi_validation);
        }
        $inv.equals("--dry-run", $o.dry_run.map($crate::command::DryRun::as_str));
        $crate::cli::flags! { $inv, $o;
            switch("--enable-dns", enable_dns);
        }
        $crate::cli::release::force($inv, $o.force);
        $crate::cli::release::labels($inv, &$o.labels);
        $crate::cli::flags! { $inv, $o;
            switch("--no-hooks", no_hooks);
            option("--post-renderer", post_renderer);
            each("--post-renderer-args", post_renderer_args);
            switch("--rollback-on-failure", rollback_on_failure);
            switch("--skip-crds", skip_crds);
            switch("--skip-schema-validation", skip_schema_validation);
            switch("--take-ownership", take_ownership);
        }
        $inv.timeout($o.timeout);
        $inv.equals("--wait", $o.wait.map($crate::command::WaitStrategy::as_str));
        $crate::cli::flags! { $inv, $o;
            switch("--wait-for-jobs", wait_for_jobs);
        }
    };
}

pub(in crate::cli) use common_flags;

/// The notes and Secret flags `install` and `upgrade` add (`template` has none of them).
macro_rules! output_flags {
    ($inv:ident, $o:ident) => {
        flags! { $inv, $o;
            switch("--hide-notes", hide_notes);
            switch("--hide-secret", hide_secret);
            switch("--render-subchart-notes", render_subchart_notes);
        }
    };
}

impl CliCommand for Install {
    const MUTATES: bool = true;

    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("install");

        if let ReleaseName::Named(name) = &self.name {
            inv.arg(name);
        }

        inv.arg(self.chart.as_os_str());

        match &self.name {
            ReleaseName::Named(_) => {}
            ReleaseName::Generated => inv.arg("--generate-name"),
            ReleaseName::Template(template) => {
                inv.option("--name-template", Some(template));
            }
        }

        chart_path(inv, &self.chart, &self.chart_path)?;
        inv.values(&self.values)?;
        common_flags!(inv, self);
        output_flags!(inv, self);
        inv.switch("--replace", self.replace);
        inv.equals(
            "--server-side",
            self.server_side.map(|on| if on { "true" } else { "false" }),
        );
        inv.json_output();

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Release> {
        parse_json("helm install", &stdout)
    }
}

impl CliCommand for Upgrade {
    const MUTATES: bool = true;

    fn build(&self, inv: &mut Invocation) -> Result<()> {
        inv.arg("upgrade");
        inv.arg(&self.release);
        inv.arg(self.chart.as_os_str());
        chart_path(inv, &self.chart, &self.chart_path)?;
        inv.values(&self.values)?;
        flags! { inv, self;
            switch("--cleanup-on-fail", cleanup_on_fail);
        }
        common_flags!(inv, self);
        output_flags!(inv, self);
        flags! { inv, self;
            number("--history-max", history_max);
            switch("--install", install);
        }
        match self.values_mode {
            Some(ValuesMode::Reset) => inv.arg("--reset-values"),
            Some(ValuesMode::Reuse) => inv.arg("--reuse-values"),
            Some(ValuesMode::ResetThenReuse) => inv.arg("--reset-then-reuse-values"),
            None => {}
        }
        inv.equals("--server-side", self.server_side.map(ServerSide::as_str));
        inv.json_output();

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Release> {
        parse_json("helm upgrade", &stdout)
    }
}
