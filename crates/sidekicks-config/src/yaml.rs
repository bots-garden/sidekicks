// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The YAML reader: `serde-saphyr` with the settings of the configuration.
//!
//! ADR 0004 chose `serde_yaml_ng`; its parser `unsafe-libyaml` is reported unmaintained
//! (RUSTSEC-2024-0449), so the reader is `serde-saphyr`, safe Rust, which the advisory names.

use serde::de::DeserializeOwned;
use serde_saphyr::{DefaultMessageFormatter, MessageFormatter, Options};

use crate::problem::{Problem, ProblemKind};

/// Reads `text` into `T`, or the problem with its line and column.
pub(crate) fn read<T: DeserializeOwned>(text: &str) -> Result<T, Problem> {
    serde_saphyr::from_str_with_options(text, options()).map_err(|error| {
        let (line, column) = error.location().map_or((0, 0), |location| {
            (to_usize(location.line()), to_usize(location.column()))
        });
        Problem {
            line,
            column,
            path: String::new(),
            kind: ProblemKind::Syntax {
                detail: DefaultMessageFormatter.format_message(&error).into_owned(),
            },
        }
    })
}

/// YAML 1.2 booleans only (`yes` is text, as Go's `yaml.v3` reads it into an untyped value), and
/// plain errors: the location is ours to show.
fn options() -> Options {
    let mut options = Options::default();
    options.strict_booleans = true;
    options.with_snippet = false;
    options
}

fn to_usize(number: u64) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}
