// Copyright 2027 Roberto Leinardi.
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

//! Two processes that delete the same record take turns. Alone in its test binary: between its fork
//! and its exec a child holds a copy of the locks of every test that runs beside it, which the tests
//! of `history.rs` would see as held.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use engine::record::{self, FORMAT, Recorder, RunInfo, RunPrivate, SAVE_BOUND};
use engine::safety::Safety;
use engine::sequence::OnFailure;
use engine::state::{Layout, Setup, StepSetup};
use engine::supervisor::{EventKind, FirstError, RunEvent, StopReason};
use engine::test::Kind;

/// Unwrapping in the helpers as in the tests: a failure is the test's failure.
trait Must<T> {
    fn must(self) -> T;
}

impl<T, E: std::fmt::Debug> Must<T> for Result<T, E> {
    fn must(self) -> T {
        self.unwrap_or_else(|error| panic!("{error:?}"))
    }
}

impl<T> Must<T> for Option<T> {
    fn must(self) -> T {
        self.unwrap_or_else(|| panic!("nothing there"))
    }
}

/// A run the user stopped, saved with its result and let go by its writer: its directory.
fn stopped(runs: &Path) -> PathBuf {
    let info = RunInfo {
        format: FORMAT,
        title: "All Cores".to_owned(),
        setup: Setup {
            steps: vec![StepSetup {
                kind: Kind::AllCores,
                layout: Some(Layout::Selected {
                    cpus: BTreeSet::from([0, 1]),
                }),
            }],
            on_failure: OnFailure::GoOn,
            cpus: vec![0, 1],
            cores: BTreeMap::new(),
        },
        safety: Safety::default(),
        first_error: FirstError::GoOn,
        started_unix_ms: 1_000,
        versions: BTreeMap::new(),
        snapshot: serde_json::Value::Null,
        origin: None,
        sensors: None,
        definition: None,
    };
    let mut recorder = Recorder::create(runs, &info, &RunPrivate::default()).must();
    for (second, kind) in [
        (0, EventKind::Started),
        (5, EventKind::Stopping(StopReason::User)),
        (6, EventKind::Finished),
    ] {
        recorder.record(&RunEvent {
            generation: 1,
            at: Duration::from_secs(second),
            kind,
        });
    }
    let directory = recorder.directory().to_path_buf();
    let finished = recorder.finish(SAVE_BOUND);
    finished.saved.must();
    finished.writer.wait();
    directory
}

/// Run by [`two_deleters_in_two_processes_take_turns`] in a process of its own: deletes the
/// record named by `CAUTES_DELETE_NAME` in `CAUTES_DELETE_RUNS` and prints what it did.
#[test]
#[ignore = "a helper process of another test"]
fn delete_in_a_process_of_its_own() {
    let (Ok(runs), Ok(name)) = (
        std::env::var("CAUTES_DELETE_RUNS"),
        std::env::var("CAUTES_DELETE_NAME"),
    ) else {
        return;
    };
    match record::delete(Path::new(&runs), &name) {
        Ok(deleted) => writeln!(io::stdout(), "DELETED {deleted:?}").must(),
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn two_deleters_in_two_processes_take_turns() {
    let runs = tempfile::tempdir().must();
    let directory = stopped(runs.path());
    let deleters: Vec<_> = (0..2)
        .map(|_| {
            Command::new(std::env::current_exe().must())
                .args([
                    "--exact",
                    "delete_in_a_process_of_its_own",
                    "--ignored",
                    "--nocapture",
                ])
                .env("CAUTES_DELETE_RUNS", runs.path())
                .env("CAUTES_DELETE_NAME", directory.file_name().must())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .must()
        })
        .collect();
    let mut said: Vec<String> = deleters
        .into_iter()
        .map(|deleter| {
            let output = deleter.wait_with_output().must();
            assert!(output.status.success(), "a deleter failed");
            String::from_utf8_lossy(&output.stdout).into_owned()
        })
        .collect();
    said.sort();
    let said: Vec<&str> = said
        .iter()
        .map(|output| {
            output
                .lines()
                .find(|line| line.starts_with("DELETED"))
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(said, ["DELETED Gone", "DELETED Removed"]);
    assert!(!directory.exists());
    assert!(record::list(runs.path()).is_empty());
}
