use super::{chart_path, equals, force, json_output, labels, parse_json, timeout};
use crate::cli::invocation::flags;
use crate::cli::{CliCommand, Invocation};
use crate::command::{DryRun, Install, ReleaseName, ServerSide, Upgrade, ValuesMode, WaitStrategy};
use crate::error::Result;
use crate::release::Release;

/// The flags `install` and `upgrade` have in common, written for any command struct with these
/// field names.
macro_rules! shared_flags {
    ($inv:ident, $o:ident) => {
        flags! { $inv, $o;
            switch("--create-namespace", create_namespace);
            switch("--dependency-update", dependency_update);
            option("--description", description);
            switch("--devel", devel);
            switch("--disable-openapi-validation", disable_openapi_validation);
        }
        equals($inv, "--dry-run", $o.dry_run.map(DryRun::as_str));
        flags! { $inv, $o;
            switch("--enable-dns", enable_dns);
        }
        force($inv, $o.force);
        flags! { $inv, $o;
            switch("--hide-notes", hide_notes);
            switch("--hide-secret", hide_secret);
        }
        labels($inv, &$o.labels);
        flags! { $inv, $o;
            switch("--no-hooks", no_hooks);
            option("--post-renderer", post_renderer);
            each("--post-renderer-args", post_renderer_args);
            switch("--render-subchart-notes", render_subchart_notes);
            switch("--rollback-on-failure", rollback_on_failure);
            switch("--skip-crds", skip_crds);
            switch("--skip-schema-validation", skip_schema_validation);
            switch("--take-ownership", take_ownership);
        }
        timeout($inv, $o.timeout);
        equals($inv, "--wait", $o.wait.map(WaitStrategy::as_str));
        flags! { $inv, $o;
            switch("--wait-for-jobs", wait_for_jobs);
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
        shared_flags!(inv, self);
        inv.switch("--replace", self.replace);
        equals(
            inv,
            "--server-side",
            self.server_side.map(|on| if on { "true" } else { "false" }),
        );
        json_output(inv);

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
        shared_flags!(inv, self);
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
        equals(
            inv,
            "--server-side",
            self.server_side.map(ServerSide::as_str),
        );
        json_output(inv);

        Ok(())
    }

    fn parse(&self, stdout: String) -> Result<Release> {
        parse_json("helm upgrade", &stdout)
    }
}
