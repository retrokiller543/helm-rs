//! The one definition of the fields `install`, `upgrade` and `template` have in common
//! (`addInstallFlags`, `pkg/cmd/install.go`).

/// Declares a command struct made of its own `required` fields (constructor arguments), its own
/// `flags` (each with its default) and the fields every install-like command shares, and writes a
/// private `with_defaults(chart, required...)` constructor for the command's `new`.
macro_rules! release_command {
    (
        $(#[$meta:meta])*
        $name:ident {
            required { $($(#[$rmeta:meta])* $rfield:ident: $rty:ty,)* }
            flags { $($(#[$fmeta:meta])* $field:ident: $ty:ty = $default:expr,)* }
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        #[allow(clippy::struct_excessive_bools, reason = "one field per Helm flag")]
        pub struct $name {
            $($(#[$rmeta])* pub $rfield: $rty,)*
            /// The `CHART` argument.
            pub chart: $crate::command::ChartRef,
            /// Where to find the chart and how to authenticate.
            pub chart_path: $crate::command::ChartPathOptions,
            /// Flags `-f`, `--set`, `--set-string`, `--set-file`, `--set-json` and `--set-literal`.
            pub values: $crate::values::Values,
            $($(#[$fmeta])* pub $field: $ty,)*
            /// Flag `--create-namespace`: create the release namespace if it is missing (`upgrade`
            /// only with `--install`).
            pub create_namespace: bool,
            /// Flag `--dependency-update`: fetch missing chart dependencies first.
            pub dependency_update: bool,
            /// Flag `--description`: a custom release description.
            pub description: Option<String>,
            /// Flag `--devel`: also consider development versions (ignored when a version is set).
            pub devel: bool,
            /// Flag `--disable-openapi-validation`: do not validate against the Kubernetes `OpenAPI`
            /// schema.
            pub disable_openapi_validation: bool,
            /// Flag `--dry-run`.
            pub dry_run: Option<$crate::command::DryRun>,
            /// Flag `--enable-dns`: allow DNS lookups while rendering.
            pub enable_dns: bool,
            /// Flags `--force-replace` and `--force-conflicts`.
            pub force: Option<$crate::command::Force>,
            /// Flag `--labels`: labels for the release record (on `upgrade` they are merged into
            /// the release's and the value `null` removes a label).
            pub labels: ::std::collections::BTreeMap<String, String>,
            /// Flag `--no-hooks`: skip hooks.
            pub no_hooks: bool,
            /// Flag `--post-renderer`: the name of a post-renderer plugin.
            pub post_renderer: Option<String>,
            /// Flag `--post-renderer-args`, repeated: arguments for the post-renderer.
            pub post_renderer_args: Vec<String>,
            /// Flag `--rollback-on-failure`: undo the operation when it fails (waits with `watcher`
            /// unless `wait` says otherwise).
            pub rollback_on_failure: bool,
            /// Flag `--skip-crds`: do not install CRDs (`upgrade` only with `--install`).
            pub skip_crds: bool,
            /// Flag `--skip-schema-validation`: do not validate the values against the chart's
            /// schema.
            pub skip_schema_validation: bool,
            /// Flag `--take-ownership`: adopt existing resources without Helm's ownership
            /// annotations.
            pub take_ownership: bool,
            /// Flag `--timeout` for any single Kubernetes operation (Helm's default is five
            /// minutes).
            pub timeout: Option<::std::time::Duration>,
            /// Flag `--wait` (Helm's default is `hookOnly`).
            pub wait: Option<$crate::command::WaitStrategy>,
            /// Flag `--wait-for-jobs`: with a wait, also wait for Jobs to complete.
            pub wait_for_jobs: bool,
        }

        impl $name {
            /// The command with every flag at Helm's default.
            fn with_defaults(chart: $crate::command::ChartRef, $($rfield: $rty),*) -> Self {
                Self {
                    $($rfield,)*
                    chart,
                    chart_path: $crate::command::ChartPathOptions::default(),
                    values: $crate::values::Values::default(),
                    $($field: $default,)*
                    create_namespace: false,
                    dependency_update: false,
                    description: None,
                    devel: false,
                    disable_openapi_validation: false,
                    dry_run: None,
                    enable_dns: false,
                    force: None,
                    labels: ::std::collections::BTreeMap::new(),
                    no_hooks: false,
                    post_renderer: None,
                    post_renderer_args: Vec::new(),
                    rollback_on_failure: false,
                    skip_crds: false,
                    skip_schema_validation: false,
                    take_ownership: false,
                    timeout: None,
                    wait: None,
                    wait_for_jobs: false,
                }
            }
        }
    };
}

pub(crate) use release_command;
