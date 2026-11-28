//! A YAML reader with the semantics of `gopkg.in/yaml.v3` v3.0.1, the library helm-schema decodes
//! `values.yaml` with.
//!
//! helm-schema reads descriptions from the comments `yaml.v3` attaches to nodes, infers types
//! from the tags it resolves, and reports the line numbers it prints, so a different YAML library
//! would produce different schemas. This module is a port of `yaml.v3`'s scanner
//! (`scannerc.go`) and parser (`parserc.go`), which are themselves ports of libyaml: input becomes
//! tokens, and tokens become events with the comments the scanner collected attached to them.
//! The node tree and tag resolution are built on top of this in a later layer.
//!
//! Upstream licences: `yaml.v3` is MIT and Apache-2.0 licensed (Copyright 2011-2019 Canonical
//! Ltd, Copyright 2006-2010 Kirill Simonov for the libyaml parts).

use std::fmt::Write as _;

mod block;
mod comments;
mod events;
mod fetch;
mod flow;
mod keys;
mod nodes;
mod parser;
mod plain;
mod queue;
mod quoted;
mod scalars;
mod scanner;
mod token;

/// A position in the input, as `yaml.v3` marks it: character index, 0-based line and column.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Mark {
    pub(super) index: usize,
    pub(super) line: usize,
    pub(super) column: usize,
}

/// A YAML error, formatted like `yaml.v3`: `yaml: line N: problem` (no line when it is 0).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.render())]
pub struct YamlError {
    /// The line `yaml.v3` prints, 0 when it prints none.
    pub line: usize,
    /// The problem, without the `yaml: line N:` prefix.
    pub message: String,
}

impl YamlError {
    fn render(&self) -> String {
        if self.line == 0 {
            return format!("yaml: {}", self.message);
        }

        format!("yaml: line {}: {}", self.line, self.message)
    }

    /// A scanner error: `yaml.v3` adds one to the line of the mark it reports.
    pub(super) fn scanner(context: Mark, problem: Mark, message: &str) -> Self {
        let line = match (context.line, problem.line) {
            (0, 0) => 0,
            (0, line) | (line, _) => line + 1,
        };

        Self {
            line,
            message: message.to_owned(),
        }
    }

    /// A parser error: the line is the 0-based line of the context (or problem) mark.
    pub(super) fn parser(context: Mark, problem: Mark, message: &str) -> Self {
        let line = if context.line == 0 {
            problem.line
        } else {
            context.line
        };

        Self {
            line,
            message: message.to_owned(),
        }
    }

    /// An error without a position.
    pub(super) fn plain(message: &str) -> Self {
        Self {
            line: 0,
            message: message.to_owned(),
        }
    }
}

/// The events of the first stream of `input`, one line per event: its type, then the anchor, tag,
/// value and comments it carries.
///
/// # Errors
/// The first scanner or parser error, in `yaml.v3`'s words.
pub fn events(input: &str) -> Result<Vec<String>, YamlError> {
    let mut parser = parser::Parser::new(input)?;
    let mut lines = Vec::new();

    loop {
        let event = parser.next_event()?;

        if event.typ == events::EventType::None {
            return Ok(lines);
        }

        let mut line = format!(
            "{:?} {}:{}",
            event.typ,
            event.start_mark.line + 1,
            event.start_mark.column + 1
        );

        for (name, bytes) in [
            ("anchor", &event.anchor),
            ("tag", &event.tag),
            ("value", &event.value),
            ("head", &event.head_comment),
            ("line", &event.line_comment),
            ("foot", &event.foot_comment),
        ] {
            if !bytes.is_empty() {
                let _ = write!(line, " {name}={:?}", String::from_utf8_lossy(bytes));
            }
        }

        lines.push(line);
    }
}

#[cfg(test)]
mod tests;
