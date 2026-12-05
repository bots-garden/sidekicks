// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Go durations, as the configuration writes them: `30s`, `10m`, `1h30m`, `1.5h`, `250ms`, `0`.
//!
//! The grammar is the one of the schema's pattern, `0` or one or more `<number><unit>` where the
//! number may have a decimal part and the unit is `ms`, `s`, `m` or `h`: the subset of Go's
//! `time.ParseDuration` a configuration can hold. ADR 0004 chose `humantime` for this, but that
//! crate is reported unmaintained (RUSTSEC-2026-0542), and the grammar is small enough to own.

use std::fmt;
use std::time::Duration;

/// A text that is not a duration of the configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurationError {
    text: String,
}

impl DurationError {
    /// The text that could not be read.
    ///
    /// ```
    /// let error = sidekicks_config::parse_duration("ten minutes").unwrap_err();
    /// assert_eq!(error.text(), "ten minutes");
    /// ```
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0)",
            self.text
        )
    }
}

impl std::error::Error for DurationError {}

/// Reads a Go duration: `0`, or numbers followed by `ms`, `s`, `m` or `h`, one after the other.
///
/// ```
/// use std::time::Duration;
/// use sidekicks_config::parse_duration;
///
/// assert_eq!(parse_duration("1h30m"), Ok(Duration::from_mins(90)));
/// assert_eq!(parse_duration("1.5h"), Ok(Duration::from_mins(90)));
/// assert_eq!(parse_duration("250ms"), Ok(Duration::from_millis(250)));
/// assert_eq!(parse_duration("0"), Ok(Duration::ZERO));
/// assert!(parse_duration("10 minutes").is_err());
/// ```
///
/// # Errors
///
/// [`DurationError`] when the text does not follow the grammar, or the duration does not fit in a
/// [`Duration`].
pub fn parse_duration(text: &str) -> Result<Duration, DurationError> {
    let error = || DurationError {
        text: text.to_owned(),
    };
    if text == "0" {
        return Ok(Duration::ZERO);
    }
    if text.is_empty() {
        return Err(error());
    }
    let mut total: u128 = 0;
    let mut rest = text;
    while !rest.is_empty() {
        let (nanos, after) = term(rest).ok_or_else(error)?;
        total = total.checked_add(nanos).ok_or_else(error)?;
        rest = after;
    }
    let seconds = u64::try_from(total / NANOS_PER_SECOND).map_err(|_| error())?;
    let nanos = u32::try_from(total % NANOS_PER_SECOND).map_err(|_| error())?;
    Ok(Duration::new(seconds, nanos))
}

const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// The units, longest spelling first so that `ms` is not read as `m`.
const UNITS: [(&str, u128); 4] = [
    ("ms", 1_000_000),
    ("s", NANOS_PER_SECOND),
    ("m", 60 * NANOS_PER_SECOND),
    ("h", 3_600 * NANOS_PER_SECOND),
];

/// One `<number><unit>` at the start of `text`: its length in nanoseconds and what follows it.
fn term(text: &str) -> Option<(u128, &str)> {
    let (whole, rest) = digits(text)?;
    let (fraction, rest) = match rest.strip_prefix('.') {
        Some(after_dot) => {
            let (fraction, rest) = digits(after_dot)?;
            (fraction, rest)
        }
        None => ("", rest),
    };
    let (unit, rest) = UNITS
        .iter()
        .find_map(|(name, nanos)| rest.strip_prefix(name).map(|rest| (*nanos, rest)))?;
    let mut nanos = whole.parse::<u128>().ok()?.checked_mul(unit)?;
    // The decimal part, digit by digit, so `1.5h` is exact; digits finer than a nanosecond are
    // dropped, as Go does.
    let mut scale = unit;
    for digit in fraction.bytes() {
        scale /= 10;
        nanos = nanos.checked_add(u128::from(digit - b'0') * scale)?;
    }
    Some((nanos, rest))
}

/// The ASCII digits at the start of `text` (at least one) and what follows them.
fn digits(text: &str) -> Option<(&str, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    (end > 0).then(|| text.split_at(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_of_the_schema_is_read() {
        let cases = [
            ("30s", Duration::from_secs(30)),
            ("10m", Duration::from_mins(10)),
            ("1h30m", Duration::from_mins(90)),
            ("1.5h", Duration::from_mins(90)),
            ("250ms", Duration::from_millis(250)),
            ("1m30s250ms", Duration::from_millis(90_250)),
            ("0", Duration::ZERO),
            ("0s", Duration::ZERO),
            ("0.25s", Duration::from_millis(250)),
        ];
        for (text, expected) in cases {
            assert_eq!(parse_duration(text), Ok(expected), "{text}");
        }
    }

    #[test]
    fn anything_else_is_refused() {
        for text in [
            "",
            "10",
            "ten minutes",
            "10 m",
            "-5s",
            "1.h",
            ".5h",
            "5d",
            "10m ",
            "1e3s",
            "h",
        ] {
            assert_eq!(
                parse_duration(text),
                Err(DurationError { text: text.into() }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn an_overflow_is_an_error_not_a_panic() {
        assert!(parse_duration("99999999999999999999999999999999999999999h").is_err());
        assert!(parse_duration(&format!("{}h", u64::MAX)).is_err());
    }

    #[test]
    fn the_message_shows_examples() {
        let message = parse_duration("soon").unwrap_err().to_string();
        assert_eq!(
            message,
            "\"soon\" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0)"
        );
    }
}
