//! Typed Helm commands, one file per group. Each command is a plain struct implementing
//! [`Command`](crate::backend::Command); backends implement
//! [`Execute`](crate::backend::Execute) for the ones they support.

mod env;
mod plugin;
mod registry;
mod repo;
mod search;
mod version;

pub use env::Env;
pub use plugin::{
    Passphrase, Plugin, PluginInstall, PluginList, PluginPackage, PluginUninstall, PluginUpdate,
    PluginVerification, PluginVerify,
};
pub use registry::{RegistryLogin, RegistryLogout};
pub use repo::{RepoAdd, RepoIndex, RepoList, RepoRemove, RepoUpdate, Repository};
pub use search::{HubChart, HubRepository, RepoChart, SearchHub, SearchRepo};
pub use version::{HelmVersion, Version};
