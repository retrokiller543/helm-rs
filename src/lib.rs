//! Typed Rust API for [Helm](https://helm.sh) 4.
//!
//! helm-rs drives Helm; it never reimplements Helm's engine. Everything Helm defines by a file
//! format or data (charts, values, schemas, release records, rendered manifests) is read natively
//! in Rust. Everything defined by Helm's behaviour (rendering, coalescing values, dependencies,
//! hooks, install, upgrade, wait) goes through a [`Backend`].
//!
//! The backend is a type parameter of [`Helm`], chosen statically; each backend sits behind its
//! own Cargo feature:
//!
//! - `cli` (default): [`cli::Cli`] runs the `helm` binary, Helm 4 only.
//! - `mock`: [`mock::Mock`], a scriptable backend for tests.
//! - `kube`: native reads that need a cluster connection ([`release::store`]).

//!
//! See [`cli::Cli`] for a `no_run` example against a real Helm and [`mock::Mock`] for a
//! runnable one.

mod error;
mod go_json;

pub mod backend;
pub mod chart;
pub mod command;
pub mod helm;
pub mod manifest;
pub mod options;
pub mod release;
pub mod repo;
pub mod schema;
pub mod values;
pub mod version;

#[cfg(feature = "cli")]
pub mod cli;
#[cfg(feature = "mock")]
pub mod mock;

pub use backend::{Backend, Command, Execute};
pub use chart::Chart;
#[cfg(feature = "cli")]
pub use cli::Cli;
pub use error::{Error, Result};
pub use helm::Helm;
pub use manifest::Manifest;
pub use options::{GlobalOptions, Secret};
pub use release::Release;
pub use values::Values;
