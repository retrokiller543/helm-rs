use std::collections::BTreeMap;
use std::time::Duration;

use super::{DryRun, Force, ServerSide, ValuesMode, WaitStrategy};
use crate::backend::Command;
use crate::command::{ChartPathOptions, ChartRef};
use crate::release::Release;
use crate::values::Values;

/// `helm upgrade -o json` (`pkg/cmd/upgrade.go`, `pkg/action/upgrade.go`): upgrades a release to a
/// chart and returns the release Helm recorded. With `install`, a missing or uninstalled release
/// is installed instead and the same JSON comes back.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools, reason = "one field per Helm flag")]
pub struct Upgrade {
    /// The `RELEASE` argument.
    pub release: String,
    /// The `CHART` argument.
    pub chart: ChartRef,
    /// Where to find the chart and how to authenticate.
    pub chart_path: ChartPathOptions,
    /// Flags `-f`, `--set`, `--set-string`, `--set-file`, `--set-json` and `--set-literal`.
    pub values: Values,
    /// Flag `--cleanup-on-fail`: delete the resources this upgrade created if it fails.
    pub cleanup_on_fail: bool,
    /// Flag `--create-namespace`: with `install`, create the release namespace if it is missing.
    pub create_namespace: bool,
    /// Flag `--dependency-update`: fetch missing chart dependencies first.
    pub dependency_update: bool,
    /// Flag `--description`: a custom release description.
    pub description: Option<String>,
    /// Flag `--devel`: also consider development versions (ignored when a version is set).
    pub devel: bool,
    /// Flag `--disable-openapi-validation`: do not validate against the Kubernetes `OpenAPI` schema.
    pub disable_openapi_validation: bool,
    /// Flag `--dry-run`.
    pub dry_run: Option<DryRun>,
    /// Flag `--enable-dns`: allow DNS lookups while rendering.
    pub enable_dns: bool,
    /// Flags `--force-replace` and `--force-conflicts`.
    pub force: Option<Force>,
    /// Flag `--hide-notes`: leave the notes out of the output.
    pub hide_notes: bool,
    /// Flag `--hide-secret`: hide Secrets in a dry-run (Helm requires a dry-run mode with it).
    pub hide_secret: bool,
    /// Flag `--history-max`: how many revisions to keep; 0 keeps all (Helm's default is 10).
    pub history_max: Option<u32>,
    /// Flag `--install`: install when the release does not exist.
    pub install: bool,
    /// Flag `--labels`: labels merged into the release's; the value `null` removes a label.
    pub labels: BTreeMap<String, String>,
    /// Flag `--no-hooks`: skip hooks.
    pub no_hooks: bool,
    /// Flag `--post-renderer`: the name of a post-renderer plugin.
    pub post_renderer: Option<String>,
    /// Flag `--post-renderer-args`, repeated: arguments for the post-renderer.
    pub post_renderer_args: Vec<String>,
    /// Flag `--render-subchart-notes`: include the subcharts' notes.
    pub render_subchart_notes: bool,
    /// Flags `--reset-values`, `--reuse-values` and `--reset-then-reuse-values`.
    pub values_mode: Option<ValuesMode>,
    /// Flag `--rollback-on-failure`: roll back to the previous release when the upgrade fails
    /// (waits with `watcher` unless `wait` says otherwise).
    pub rollback_on_failure: bool,
    /// Flag `--server-side` (Helm's default is `auto`).
    pub server_side: Option<ServerSide>,
    /// Flag `--skip-crds`: with `install`, do not install CRDs.
    pub skip_crds: bool,
    /// Flag `--skip-schema-validation`: do not validate the values against the chart's schema.
    pub skip_schema_validation: bool,
    /// Flag `--take-ownership`: adopt existing resources without Helm's ownership annotations.
    pub take_ownership: bool,
    /// Flag `--timeout` for any single Kubernetes operation (Helm's default is five minutes).
    pub timeout: Option<Duration>,
    /// Flag `--wait` (Helm's default is `hookOnly`).
    pub wait: Option<WaitStrategy>,
    /// Flag `--wait-for-jobs`: with a wait, also wait for Jobs to complete.
    pub wait_for_jobs: bool,
}

impl Upgrade {
    /// An upgrade of `release` to `chart` with every other setting left to Helm.
    #[must_use]
    pub fn new(release: impl Into<String>, chart: ChartRef) -> Self {
        Self {
            release: release.into(),
            chart,
            chart_path: ChartPathOptions::default(),
            values: Values::default(),
            cleanup_on_fail: false,
            create_namespace: false,
            dependency_update: false,
            description: None,
            devel: false,
            disable_openapi_validation: false,
            dry_run: None,
            enable_dns: false,
            force: None,
            hide_notes: false,
            hide_secret: false,
            history_max: None,
            install: false,
            labels: BTreeMap::new(),
            no_hooks: false,
            post_renderer: None,
            post_renderer_args: Vec::new(),
            render_subchart_notes: false,
            values_mode: None,
            rollback_on_failure: false,
            server_side: None,
            skip_crds: false,
            skip_schema_validation: false,
            take_ownership: false,
            timeout: None,
            wait: None,
            wait_for_jobs: false,
        }
    }
}

impl Command for Upgrade {
    type Output = Release;
}
