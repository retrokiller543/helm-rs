//! Shared scaffolding of the per-command argv tests.

use super::{CliCommand, Invocation};

/// What a command asks of the process: argv and stdin.
pub(super) struct Built {
    pub(super) args: Vec<String>,
    pub(super) stdin: Option<String>,
}

/// Builds `command` the way the backend does, without global options.
pub(super) fn build<C: CliCommand>(command: &C) -> Built {
    let mut inv = Invocation::default();

    command.build(&mut inv).expect("builds");

    Built {
        args: inv
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect(),
        stdin: inv
            .stdin
            .as_ref()
            .map(|s| String::from_utf8_lossy(s).into_owned()),
    }
}

/// The error of building `command`.
pub(super) fn build_error<C: CliCommand>(command: &C) -> crate::error::Error {
    command
        .build(&mut Invocation::default())
        .expect_err("rejected")
}

/// A table row of an argv test: the command and the argv, stdin it must produce.
pub(super) type Row<C> = (C, &'static [&'static str], Option<&'static str>);

/// Asserts every row of an argv table.
pub(super) fn check<C: CliCommand>(table: Vec<Row<C>>) {
    for (command, args, stdin) in table {
        let built = build(&command);

        assert_eq!(built.args, args);
        assert_eq!(built.stdin.as_deref(), stdin);
    }
}
