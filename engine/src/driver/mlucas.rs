// Copyright 2026 Roberto Leinardi.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The report lines of Mlucas, written with `-report <file>`: one JSON object per line, of type
//! `radix_set`, `fft_length` or `done`.

use std::fmt;

use super::stream::{Line, ParseLine, bounded};

/// The longest report line: a `radix_set` line is about 300 bytes.
pub const MAX_LINE: usize = 1024;

/// The longest error code kept: Mlucas's are `ERR_` and a word.
const MAX_ERROR_CODE: usize = 40;

/// An error code of Mlucas, such as `ERR_ROUNDOFF`: `ERR_` and capitals, digits and underscores,
/// at most 40 bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ErrorCode(String);

impl ErrorCode {
    fn parse(text: &str) -> Option<Self> {
        let valid = text.len() <= MAX_ERROR_CODE
            && text.starts_with("ERR_")
            && text
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_');
        valid.then(|| Self(bounded(text, MAX_ERROR_CODE)))
    }

    /// The code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// How one radix set of a self-test ended.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// The residue was checked and correct, and the round-off error acceptable.
    Passed,
    /// The run completed, but there was nothing to check its residue against: no reference
    /// residue and no other radix set to agree with.
    Unverified,
    /// The run completed, but the round-off error is above what Mlucas accepts for this radix
    /// set: not an error (spike 5). `checked` when its residue agreed with a reference residue
    /// or with the other radix sets of its length.
    Roundoff {
        /// Whether the residue was checked and agreed.
        checked: bool,
    },
    /// Not run: a radix the build or the CPU does not support, or a length its code rejects.
    Skipped,
    /// A wrong residue or a halted run: a wrong result. The code where Mlucas gave one.
    Failed(Option<ErrorCode>),
}

/// What a report line says.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    /// One radix set of a self-test.
    RadixSet {
        /// The pass of the loop, from 0.
        pass: u32,
        /// The FFT length in K.
        fft_k: u32,
        /// The radix set.
        radix_set: u32,
        /// How it ended.
        outcome: Outcome,
    },
    /// The radix sets of one FFT length are done.
    FftLength {
        /// The pass of the loop.
        pass: u32,
        /// The FFT length in K.
        fft_k: u32,
        /// Radix sets that passed tuning: usable for this length.
        passed: u32,
        /// Radix sets tried: all but those the build has no code for.
        tested: u32,
    },
    /// The run is done: `-stress-test 0` writes it only after a stop.
    Done {
        /// Passes completed.
        passes: u32,
        /// Radix sets that failed: a wrong residue or a halt.
        failed: u32,
    },
}

impl Event {
    /// Whether the line shows a computation verified: a radix set that passed, or that was
    /// rejected for its round-off with a residue that was checked and correct.
    #[must_use]
    pub const fn is_verified(&self) -> bool {
        matches!(
            self,
            Self::RadixSet {
                outcome: Outcome::Passed | Outcome::Roundoff { checked: true },
                ..
            }
        )
    }

    /// Whether the line reports a wrong result.
    #[must_use]
    pub const fn is_failure(&self) -> bool {
        matches!(
            self,
            Self::RadixSet {
                outcome: Outcome::Failed(_),
                ..
            }
        )
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Passed,
    Unverified,
    Wrong,
    Roundoff,
    Halted,
    Skipped,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Check {
    None,
    Anchor,
    Reference,
    Consensus,
}

#[derive(serde::Deserialize)]
struct ByStatus {
    wrong: u32,
    halted: u32,
}

#[derive(serde::Deserialize)]
struct Tuning {
    passed: u32,
    tried: u32,
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Report {
    RadixSet {
        pass: u32,
        fft_k: u32,
        radix_set: u32,
        status: Status,
        check: Check,
        agreed: Option<bool>,
        error: Option<String>,
    },
    FftLength {
        pass: u32,
        fft_k: u32,
        tuning: Tuning,
    },
    Done {
        passes_completed: u32,
        by_status: ByStatus,
    },
}

/// The event of one report line; `None` for a line that is not one of the three types, has a field
/// of the wrong type, or a status, check or error code Mlucas does not write. Fields the parser does
/// not use (the exponent, the radices, the round-off error, the time) are not checked.
#[must_use]
pub fn parse_line(line: &str) -> Option<Event> {
    let report: Report = serde_json::from_str(line).ok()?;
    Some(match report {
        Report::RadixSet {
            pass,
            fft_k,
            radix_set,
            status,
            check,
            agreed,
            error,
        } => {
            let error = match error {
                None => None,
                Some(code) => Some(ErrorCode::parse(&code)?),
            };
            let outcome = match status {
                Status::Passed => Outcome::Passed,
                Status::Unverified => Outcome::Unverified,
                Status::Roundoff => Outcome::Roundoff {
                    checked: matches!(check, Check::Reference | Check::Consensus)
                        && agreed == Some(true),
                },
                Status::Skipped => Outcome::Skipped,
                Status::Wrong | Status::Halted => Outcome::Failed(error),
            };
            Event::RadixSet {
                pass,
                fft_k,
                radix_set,
                outcome,
            }
        }
        Report::FftLength {
            pass,
            fft_k,
            tuning,
        } => Event::FftLength {
            pass,
            fft_k,
            passed: tuning.passed,
            tested: tuning.tried,
        },
        Report::Done {
            passes_completed,
            by_status,
        } => Event::Done {
            passes: passes_completed,
            failed: by_status.wrong.saturating_add(by_status.halted),
        },
    })
}

/// The parser of the report stream.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parser;

impl ParseLine for Parser {
    type Event = Event;
    const ENGINE: &'static str = "mlucas";
    const MAX_LINE: usize = MAX_LINE;

    fn parse(&mut self, line: &str, emit: &mut dyn FnMut(Event)) -> Line {
        match parse_line(line) {
            Some(event) => {
                emit(event);
                Line::Known
            }
            None => Line::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_line_types() {
        let passed = parse_line(
            r#"{"type":"radix_set","pass":0,"number":"M1327099","fft_k":64,"radix_set":0,"radices":[64,32,16],"iters":1000,"status":"passed","check":"reference","agreed":true,"error":null,"max_err":0.281250000,"roundoff_limit_exceeded":false,"seconds":0.271}"#,
        );
        assert_eq!(
            passed,
            Some(Event::RadixSet {
                pass: 0,
                fft_k: 64,
                radix_set: 0,
                outcome: Outcome::Passed
            })
        );
        assert!(passed.is_some_and(|event| event.is_verified()));
        let halted = parse_line(
            r#"{"type":"radix_set","pass":1,"number":"M1327099","fft_k":64,"radix_set":1,"radices":[64,16,32],"iters":1000,"status":"halted","check":"none","agreed":null,"error":"ERR_CARRY","max_err":0.320312500,"roundoff_limit_exceeded":false,"seconds":null}"#,
        )
        .expect("a halted line");
        assert!(halted.is_failure());
        assert_eq!(
            parse_line(
                r#"{"type":"fft_length","pass":0,"fft_k":16,"tuning":{"passed":2,"tried":3,"unavailable":0},"usable":true,"cfg_written":true,"complete":true,"by_status":{"passed":2,"unverified":0,"wrong":0,"roundoff":1,"halted":0,"skipped":0}}"#
            ),
            Some(Event::FftLength {
                pass: 0,
                fft_k: 16,
                passed: 2,
                tested: 3
            })
        );
        assert_eq!(
            parse_line(
                r#"{"type":"done","passes_completed":0,"partial_pass":true,"by_status":{"passed":3,"unverified":0,"wrong":1,"roundoff":0,"halted":1,"skipped":0},"exit_status":1}"#
            ),
            Some(Event::Done {
                passes: 0,
                failed: 2
            })
        );
    }

    fn radix_set(status: &str, check: &str, agreed: &str, error: &str) -> Option<Event> {
        parse_line(&format!(
            r#"{{"type":"radix_set","pass":0,"fft_k":16,"radix_set":2,"status":"{status}","check":"{check}","agreed":{agreed},"error":{error}}}"#
        ))
    }

    #[test]
    fn wrong_and_halted_are_failures() {
        for (status, check, agreed, error) in [
            ("wrong", "reference", "false", r#""ERR_INCORRECT_RES64""#),
            ("wrong", "consensus", "false", "null"),
            ("halted", "none", "null", r#""ERR_ROUNDOFF""#),
            ("halted", "none", "null", r#""ERR_DWT_UNWEIGHT""#),
        ] {
            let event = radix_set(status, check, agreed, error).expect("a valid line");
            assert!(event.is_failure(), "{status} {check}");
            assert!(!event.is_verified(), "{status} {check}");
        }
    }

    #[test]
    fn roundoff_is_verified_only_when_its_residue_was_checked() {
        for (check, agreed, verified) in [
            ("reference", "true", true),
            ("consensus", "true", true),
            ("anchor", "null", false),
            ("none", "null", false),
        ] {
            let event = radix_set("roundoff", check, agreed, "null").expect("a valid line");
            assert!(!event.is_failure(), "{check}");
            assert_eq!(event.is_verified(), verified, "{check}");
        }
    }

    #[test]
    fn unverified_and_skipped_are_neither_errors_nor_verified() {
        for (status, error) in [
            ("unverified", "null"),
            ("skipped", r#""ERR_RADIX0_UNAVAILABLE""#),
            ("skipped", r#""ERR_ASSERT""#),
        ] {
            let event = radix_set(status, "none", "null", error).expect("a valid line");
            assert!(!event.is_failure(), "{status}");
            assert!(!event.is_verified(), "{status}");
        }
    }

    #[test]
    fn wrong_values_are_unknown() {
        for line in [
            r#"{"type":"radix_set","pass":0,"fft_k":16,"radix_set":-1,"status":"passed","check":"reference","agreed":true,"error":null}"#,
            r#"{"type":"radix_set","pass":0,"fft_k":16,"radix_set":0,"status":"great","check":"reference","agreed":true,"error":null}"#,
            r#"{"type":"radix_set","pass":0,"fft_k":16,"radix_set":0,"status":"passed","check":"vibes","agreed":true,"error":null}"#,
            r#"{"type":"radix_set","pass":0,"fft_k":16,"radix_set":0,"status":"halted","check":"none","agreed":null,"error":"carry"}"#,
            r#"{"type":"radix_set","pass":0,"fft_k":16,"radix_set":0,"status":"failed","check":"none","agreed":null,"error":null}"#,
            r#"{"type":"radix_set","pass":0,"fft_k":16,"status":"passed","check":"reference","agreed":true,"error":null}"#,
            r#"{"type":"fft_length","pass":0,"fft_k":16,"passed":2,"tested":3}"#,
            r#"{"type":"done","passes":1,"failed":0}"#,
            r#"{"type":"teleport"}"#,
            "radix set 0 passed",
        ] {
            assert_eq!(parse_line(line), None, "{line}");
        }
    }
}
