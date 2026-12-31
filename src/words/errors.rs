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

//! Why something was refused or could not be done: the engine's errors in the user's language. The
//! engine's own `Display` is English, for the logs, the JSON and the harness; without a translation the
//! two say the same, but for the memory, which the engine counts in halves of a GiB. What the system
//! or a parser says of an error stays as it comes.

use engine::{
    lock::{AcquireError, Refused},
    record::LoadError,
    sequence::{
        MAX_NAME_CHARS, MAX_STEPS, SequenceError,
        file::{FieldProblem, MAX_BYTES, ReadError},
    },
    session::StartError,
    test::{OptionError, Quantity},
};

use crate::{
    i18n::{gettext, gettext_f},
    words::{cli::file_problem, format, kinds, run::verdict, warnings},
};

/// Why an option refuses its value: "the rounds must be 1 to 100, not 0".
pub(crate) fn option(error: &OptionError) -> String {
    match error {
        OptionError::OutOfRange {
            quantity,
            low,
            high,
            value,
            ..
        } => out_of_range(*quantity, *low, *high, *value),
        OptionError::NoRounds(kind) => gettext_f(
            // Translators: {test} is a test's title, as in "Cooling".
            "{test} runs for a time, not a number of rounds",
            &[("test", &kinds::title(*kind))],
        ),
        OptionError::NoCpus => gettext("no logical CPU is chosen"),
        OptionError::Patterns => gettext("the pattern tests must be one to eight different tests"),
        OptionError::OtherKind { test, given } => gettext_f(
            // Translators: both are titles of tests, as in "options of Memory for a test of Cooling".
            "options of {given} for a test of {test}",
            &[
                ("given", &kinds::title(*given)),
                ("test", &kinds::title(*test)),
            ],
        ),
    }
}

/// A number outside its range, or off its step.
fn out_of_range(quantity: Quantity, low: u64, high: u64, value: u64) -> String {
    if quantity == Quantity::Memory {
        // Counted in halves of a GiB.
        #[expect(
            clippy::cast_precision_loss,
            reason = "a number of GiB typed by the user, shown with one decimal"
        )]
        let gib = value as f64 / 2.0;
        return gettext_f(
            "the memory to test must be 1 GiB to 1 PiB in steps of 0.5 GiB, not {value} GiB",
            &[("value", &format::decimal(gib, 1))],
        );
    }
    let (low, high, value) = (low.to_string(), high.to_string(), value.to_string());
    let args = [
        ("low", low.as_str()),
        ("high", high.as_str()),
        ("value", value.as_str()),
    ];
    match quantity {
        Quantity::Time => gettext_f(
            "the time must be {low} to {high} minutes, not {value}",
            &args,
        ),
        Quantity::Rounds => gettext_f("the rounds must be {low} to {high}, not {value}", &args),
        Quantity::TimeOnEachCore => gettext_f(
            "the time on each core must be {low} to {high} seconds in steps of 30, not {value}",
            &args,
        ),
        Quantity::Threads | Quantity::Memory => {
            gettext_f("the threads must be {low} to {high}, not {value}", &args)
        }
        Quantity::MaximumTime => gettext_f(
            "the maximum time must be {low} to {high} minutes in steps of 5, not {value}",
            &args,
        ),
    }
}

/// Why the steps, the name or the repeats do not make a sequence.
pub(crate) fn sequence(error: &SequenceError) -> String {
    match error {
        SequenceError::NoSteps => gettext("a sequence has at least one step"),
        SequenceError::TooManySteps(steps) => gettext_f(
            "a sequence has at most {most} steps, not {n}",
            &[("most", &MAX_STEPS.to_string()), ("n", &steps.to_string())],
        ),
        SequenceError::EmptyName => gettext("the name is empty"),
        SequenceError::LongName => gettext_f(
            "the name is longer than {n} characters",
            &[("n", &MAX_NAME_CHARS.to_string())],
        ),
        SequenceError::Repeat(count) => gettext_f(
            "the repeat count must be 1 to 50, not {n}",
            &[("n", &count.to_string())],
        ),
        SequenceError::UntilStoppedNotLast(step) => gettext_f(
            "only the last step can run until stopped, not step {n}",
            &[("n", &step.to_string())],
        ),
        SequenceError::NoSuchStep(step) => {
            gettext_f("there is no step {n}", &[("n", &step.to_string())])
        }
    }
}

/// Why a sequence file does not read.
pub(crate) fn sequence_file(error: &ReadError) -> String {
    match error {
        ReadError::Io(error) => gettext_f(
            // Translators: {error} is what the system says, as in "Permission denied".
            "cannot read the file: {error}",
            &[("error", &error.to_string())],
        ),
        ReadError::TooLarge => gettext_f(
            "the file is larger than {n} bytes",
            &[("n", &MAX_BYTES.to_string())],
        ),
        ReadError::NotText => gettext("the file is not text"),
        ReadError::Syntax(error) => gettext_f(
            // Translators: {error} is what the TOML parser says, in English.
            "the file is not valid TOML: {error}",
            &[("error", error)],
        ),
        ReadError::NoFormat => gettext("the file has no format number"),
        ReadError::Future(format) => gettext_f(
            "the file has format {n}, newer than this version of Cautes reads",
            &[("n", &format.to_string())],
        ),
        ReadError::UnknownFormat(format) => gettext_f(
            "the file has format {n}, which no version of Cautes writes",
            &[("n", &format.to_string())],
        ),
        ReadError::Field { path, problem } => file_problem(path, &field_problem(problem)),
    }
}

/// What is wrong with a key of a sequence file.
fn field_problem(problem: &FieldProblem) -> String {
    match problem {
        // Translators: a key of a sequence file is missing, as in "step[0].test: missing".
        FieldProblem::Missing => gettext("missing"),
        FieldProblem::NotWholeNumber => gettext("must be a whole number"),
        FieldProblem::NotMultipleOf(step) => {
            gettext_f("must be a multiple of {n}", &[("n", &step.to_string())])
        }
        FieldProblem::NotFor(kind) => gettext_f(
            // Translators: a key of a sequence file; {test} is a test's title.
            "does not apply to {test}",
            &[("test", &kinds::title(*kind))],
        ),
        FieldProblem::OnlyTrue => gettext_f(
            // Translators: {value} is a word of the file's format.
            "only {value} is meaningful; leave it out instead",
            &[("value", "true")],
        ),
        FieldProblem::Length => gettext_f(
            // Translators: the three are keys of a sequence file.
            "one of {minutes} and {rounds}; with {until_stopped}, the one its test keeps",
            &[
                ("minutes", "minutes"),
                ("rounds", "rounds"),
                ("until_stopped", "until_stopped"),
            ],
        ),
        FieldProblem::Cpus(error) => gettext_f(
            // Translators: {list} is in quotes, as in "0-x".
            "invalid CPU list {list}",
            // As the engine shows it: what a file holds reaches the terminal escaped.
            &[("list", &format!("{:?}", error.list()))],
        ),
        FieldProblem::Option(error) => option(error),
        FieldProblem::Sequence(error) => sequence(error),
        FieldProblem::Parser(message) => message.clone(),
    }
}

/// Why a run's record does not read: the file, and what the system or the parser says.
pub(crate) fn record(error: &LoadError) -> String {
    match error {
        LoadError::Io { path, source } => {
            file_problem(&path.display().to_string(), &source.to_string())
        }
        LoadError::Run { path, source } => {
            file_problem(&path.display().to_string(), &source.to_string())
        }
    }
}

/// Why a run did not start, as the alert and the toast say it.
pub(crate) fn start(error: &StartError) -> String {
    match error {
        StartError::Refused(reason) => kinds::unavailable(reason),
        StartError::Lock(error) => acquire(error),
        StartError::Record(error) | StartError::Start(error) => error.to_string(),
    }
}

/// Why the locks of a run were not taken.
fn acquire(error: &AcquireError) -> String {
    match error {
        AcquireError::Refused(Refused::AlreadyRunning) => warnings::already_running(),
        AcquireError::Refused(Refused::PreviousEnding) => verdict::still_ending(),
        AcquireError::Io { source, .. } => source.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use engine::{
        sequence::file::from_toml,
        test::{
            CoolingMaximum, CoreTime, CpuChoice, Kind, MemorySize, Minutes, Patterns, Rounds,
            Threads,
        },
    };

    use super::*;
    use crate::i18n::fake;

    /// Every error of an option.
    fn option_errors() -> Vec<OptionError> {
        vec![
            Minutes::new(0).expect_err("no time"),
            Rounds::new(101).expect_err("too many"),
            CoreTime::from_secs(45).expect_err("off the step"),
            Threads::new(0).expect_err("no thread"),
            CoolingMaximum::new(12).expect_err("off the step"),
            OptionError::NoRounds(Kind::Cooling),
            CpuChoice::only("".parse().expect("an empty list")).expect_err("no CPU"),
            Patterns::new(Vec::new()).expect_err("no pattern"),
            OptionError::OtherKind {
                test: Kind::Cooling,
                given: Kind::Memory,
            },
        ]
    }

    fn sequence_errors() -> Vec<SequenceError> {
        vec![
            SequenceError::NoSteps,
            SequenceError::TooManySteps(99),
            SequenceError::EmptyName,
            SequenceError::LongName,
            SequenceError::Repeat(51),
            SequenceError::UntilStoppedNotLast(1),
            SequenceError::NoSuchStep(7),
        ]
    }

    fn file_errors() -> Vec<ReadError> {
        let step = |keys: &str| {
            from_toml(&format!("format = 1\nname = \"A\"\n[[step]]\n{keys}\n"))
                .expect_err("a file that is refused")
        };
        let mut errors = vec![
            ReadError::Io(io::Error::from(io::ErrorKind::PermissionDenied)),
            ReadError::TooLarge,
            ReadError::NotText,
            ReadError::Syntax("expected a value".to_owned()),
            from_toml("").expect_err("no format"),
            from_toml("format = 2").expect_err("a newer format"),
            from_toml("format = 0").expect_err("an unknown format"),
            from_toml("format = \"1\"").expect_err("not a number"),
            from_toml("format = 1\nname = \"\"\n").expect_err("no step"),
            step(""),
            step("test = \"memory\"\nmemory_mib = 700"),
            step("test = \"memory\"\ncpus = \"0\""),
            step("test = \"memory\"\nuntil_stopped = false"),
            step("test = \"memory\"\nminutes = 1\nrounds = 1"),
            step("test = \"all_cores\"\ncpus = \"0-x\""),
            step("test = \"all_cores\"\ncpus = \"\\u001b[2J\""),
            step("test = \"all_cores\"\nminutes = 0"),
            step("test = \"nothing\""),
        ];
        errors.extend(sequence_errors().into_iter().map(|error| ReadError::Field {
            path: "step".to_owned(),
            problem: FieldProblem::Sequence(error),
        }));
        errors
    }

    /// In English the words are the engine's, so a message that changes in one place only fails
    /// here.
    #[test]
    fn in_english_the_words_are_the_engine_s() {
        for error in option_errors() {
            assert_eq!(option(&error), error.to_string());
        }
        for error in file_errors() {
            assert_eq!(sequence_file(&error), error.to_string());
        }
        let missing = LoadError::Io {
            path: "/runs/a/run.json".into(),
            source: io::Error::from(io::ErrorKind::NotFound),
        };
        assert_eq!(record(&missing), missing.to_string());
    }

    #[test]
    fn the_memory_is_told_in_gib() {
        let error = MemorySize::from_half_gib(1).expect_err("half a GiB");
        assert_eq!(
            option(&error),
            "the memory to test must be 1 GiB to 1 PiB in steps of 0.5 GiB, not 0.5 GiB"
        );
    }

    /// Every message goes through gettext, and a test's title with it.
    #[test]
    fn the_words_are_translated() {
        for error in option_errors() {
            assert!(
                fake::is_translated(&fake::translated(|| option(&error))),
                "{error}"
            );
        }
        for error in file_errors() {
            assert!(
                fake::is_translated(&fake::translated(|| sequence_file(&error))),
                "{error}"
            );
        }
        assert_eq!(
            fake::translated(|| option(&OptionError::NoRounds(Kind::Cooling))),
            "⟦⟦Cooling⟧ runs for a time, not a number of rounds⟧"
        );
    }
}
