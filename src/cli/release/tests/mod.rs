use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use crate::cli::{CliCommand, Invocation};
use crate::command::{
    Cascade, ChartPathOptions, ChartRef, DryRun, Force, GetAll, GetHooks, GetManifest, GetMetadata,
    GetNotes, GetValues, History, Install, List, ReleaseName, Rollback, ServerSide, Status, Test,
    Uninstall, Upgrade, ValuesMode, WaitStrategy,
};
use crate::error::Error;
use crate::release::{ApplyMethod, Revision, Status as State};
use crate::values::Values;

pub(super) type Row<C> = (&'static str, fn(&mut C), &'static [&'static str]);

pub(super) fn fixture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/commands/release/{name}",
        env!("CARGO_MANIFEST_DIR")
    );

    fs::read_to_string(path).expect("fixture")
}

pub(super) fn built<C: CliCommand>(command: &C) -> Invocation {
    let mut inv = Invocation::default();

    command.build(&mut inv).expect("build");

    inv
}

pub(super) fn argv<C: CliCommand>(command: &C) -> Vec<String> {
    built(command)
        .args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

/// Asserts the exact argv of `base` after each row's change: `prefix`, the row's flags, `suffix`.
pub(super) fn check_rows<C: CliCommand + Clone>(
    base: &C,
    prefix: &[&str],
    suffix: &[&str],
    table: &[Row<C>],
) {
    for (label, change, flags) in table {
        let mut command = base.clone();

        change(&mut command);

        let expected: Vec<&str> = prefix
            .iter()
            .chain(flags.iter())
            .chain(suffix.iter())
            .copied()
            .collect();

        assert_eq!(argv(&command), expected, "{label}");
    }
}

pub(super) fn install() -> Install {
    Install::new(
        ReleaseName::Named("web".into()),
        ChartRef::Repo("repo/web".into()),
    )
}

pub(super) fn upgrade() -> Upgrade {
    Upgrade::new("web", ChartRef::Repo("repo/web".into()))
}

pub(super) fn labels(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

mod chart;
mod install;
mod lifecycle;
mod output;
