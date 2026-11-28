//! Typed Helm commands, one file per group. Each command is a plain struct implementing
//! [`Command`](crate::backend::Command); backends implement
//! [`Execute`](crate::backend::Execute) for the ones they support.
//!
//! Each command and each option group (such as [`ChartPathOptions`]) has a derived `bon` builder:
//! `Command::builder(required...)`, one setter per flag, `.build()`. A required argument cannot
//! be left out:
//!
//! ```compile_fail,E0061
//! use helm_rs::command::{Install, ReleaseName};
//!
//! let _ = Install::builder(ReleaseName::Generated);
//! ```

mod builder;
mod chart_ref;
mod dependency;
mod env;
mod fetch;
mod plugin;
mod registry;
mod release;
mod render;
mod repo;
mod search;
mod show;
mod version;

pub(crate) use builder::builder_collections;
pub use chart_ref::{ChartPathOptions, ChartRef};
pub use dependency::{
    DependencyBuild, DependencyList, DependencyListing, DependencyOptions, DependencyRow,
    DependencyStatus, DependencyUpdate,
};
pub use env::Env;
pub use fetch::{ChartVerification, Pull, Pulled, Push, RegistryArtifact, Verify};
pub use plugin::{
    Passphrase, Plugin, PluginInstall, PluginInstalled, PluginList, PluginPackage, PluginUninstall,
    PluginUpdate, PluginVerification, PluginVerify,
};
pub use registry::{RegistryLogin, RegistryLogout};
pub use release::{
    Cascade, DryRun, Force, GetAll, GetHooks, GetManifest, GetMetadata, GetNotes, GetValues,
    History, HistoryEntry, Install, List, ListItem, ReleaseMetadata, ReleaseName, Rollback,
    ServerSide, Status, Test, Uninstall, Upgrade, ValuesMode, WaitStrategy,
};
pub use render::{
    Create, Lint, LintMessage, LintReport, LintSummary, LintedChart, Package, Severity, Template,
    Templated,
};
pub use repo::{RepoAdd, RepoIndex, RepoList, RepoRemove, RepoUpdate, Repository};
pub use search::{HubChart, HubRepository, RepoChart, SearchHub, SearchRepo};
pub use show::{ChartInfo, ShowAll, ShowChart, ShowCrds, ShowReadme, ShowValues};
pub use version::{HelmVersion, Version};

#[cfg(test)]
mod tests;
