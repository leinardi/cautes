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

use engine::{
    record::{self, Status},
    sequence::file as sequence_file,
    state::Verdict,
};
use tempfile::TempDir;

use super::*;
use crate::{history_index, i18n::fake};

/// The demo's time: Tuesday 1 December 2026, 10:15 in Berlin.
const NOW_MS: u64 = 1_796_116_500_000;

fn snapshot(machine: Machine) -> Snapshot {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("machine/tests/testdata")
        .join(machine.recording());
    Snapshot::read(&crate::demo::load(&dir).expect("the recording loads"))
}

fn verdict_of(end: End, loaded: &record::Loaded) -> bool {
    let outcome = loaded.state.outcome();
    match end {
        End::Passed => {
            matches!(loaded.status, Status::Ended(_))
                && outcome.is_some_and(|outcome| outcome.verdict == Verdict::Passed)
        }
        End::Failed(_) => {
            matches!(loaded.status, Status::Ended(_))
                && outcome.is_some_and(|outcome| outcome.verdict == Verdict::Failed)
        }
        End::Interrupted | End::FrozenInTurn => {
            loaded.status == Status::WithoutResult
                && outcome.is_some_and(|outcome| matches!(outcome.verdict, Verdict::Interrupted(_)))
        }
        End::FrozenAfterError(_) => {
            loaded.status == Status::WithoutResult
                && outcome.is_some_and(|outcome| outcome.verdict == Verdict::Failed)
        }
    }
}

#[test]
fn the_seeded_records_load_to_the_verdicts_written() {
    for machine in Machine::ALL {
        let runs = TempDir::new().expect("a temporary directory");
        let mut seeded = history(machine, NOW_MS);
        seeded.insert(0, interrupted(machine, NOW_MS));
        let pins = engine::session::SensorChoice {
            pinned: crate::demo::pins::pins_of(machine, &snapshot(machine)),
            derived: None,
        };
        let private = crate::demo::private::private(machine, &snapshot(machine));
        write_runs(
            runs.path(),
            machine,
            &snapshot(machine),
            &seeded,
            &pins,
            &private,
        )
        .expect("written");
        let mut loaded: Vec<record::Loaded> = fs::read_dir(runs.path())
            .expect("listed")
            .map(|entry| entry.expect("an entry"))
            .filter(|entry| record::is_run_name(&entry.file_name().to_string_lossy()))
            .map(|entry| record::load(&entry.path()).expect("loads"))
            .collect();
        loaded.sort_by_key(|record| std::cmp::Reverse(record.info.started_unix_ms));
        assert_eq!(loaded.len(), seeded.len(), "{machine:?}");
        for (run, record) in seeded.iter().zip(&loaded) {
            assert_eq!(record.info.title, run.title, "{machine:?}");
            assert_eq!(record.info.started_unix_ms, run.started_unix_ms);
            assert_eq!(record.info.origin, Some(run.origin));
            assert!(
                verdict_of(run.end, record),
                "{machine:?} {}: {:?} {:?}",
                run.title,
                record.status,
                record.state.outcome()
            );
            let duration: Duration = run.steps.iter().sum();
            assert_eq!(
                record.state.outcome().map(|outcome| outcome.duration),
                Some(duration),
                "{machine:?} {}",
                run.title
            );
        }
        // The Test view finds the interrupted run on top, and the last Quick Check.
        let index = history_index::scan(runs.path(), "");
        assert!(index.interrupted.is_some(), "{machine:?}");
        assert!(index.last_quick_check.is_some(), "{machine:?}");
    }
}

#[test]
fn machine_a_has_five_runs_and_the_others_two() {
    assert_eq!(history(Machine::Desktop, NOW_MS).len(), 5);
    for machine in [
        Machine::HybridLaptop,
        Machine::OlderLaptop,
        Machine::Workstation,
        Machine::Virtual,
    ] {
        let runs = history(machine, NOW_MS);
        assert_eq!(runs.len(), 2);
        assert!(runs.iter().all(|run| run.end == End::Passed));
        assert!(runs.iter().all(|run| run.started_unix_ms < NOW_MS));
    }
    let desktop = history(Machine::Desktop, NOW_MS);
    assert_eq!(desktop[0].end, End::Failed(5));
    assert_eq!(desktop[3].end, End::Interrupted);
    assert!(
        desktop
            .windows(2)
            .all(|pair| pair[0].started_unix_ms > pair[1].started_unix_ms),
        "newest first"
    );
    assert!(interrupted(Machine::Desktop, NOW_MS).started_unix_ms > desktop[0].started_unix_ms);
}

#[test]
fn curve_tuning_is_written_once_and_loads() {
    let dir = TempDir::new().expect("a temporary directory");
    let file = write_sequences(&dir.path().join("sequences")).expect("written");
    let sequence = sequence_file::load(&file).expect("loads");
    assert_eq!(sequence.name(), "Curve Tuning");
    assert_eq!(sequence.steps().len(), 3);
    assert_eq!(sequence.runs().count(), 6, "twice");
    assert_eq!(sequence.on_failure(), OnFailure::Stop);
    // A second start keeps what the user changed.
    fs::write(&file, "changed").expect("written");
    write_sequences(&dir.path().join("sequences")).expect("written");
    assert_eq!(fs::read_to_string(&file).expect("read"), "changed");
}

/// The files of the record in `directory`, by their names.
fn bytes_of(directory: &Path) -> std::collections::BTreeMap<std::ffi::OsString, Vec<u8>> {
    fs::read_dir(directory)
        .expect("listed")
        .map(|entry| entry.expect("an entry"))
        .filter(|entry| entry.path().is_file())
        .map(|entry| {
            let bytes = fs::read(entry.path()).expect("read");
            (entry.file_name(), bytes)
        })
        .collect()
}

/// A test and a built-in sequence are shown under their translated titles, and what the user named
/// or what a record without an origin holds as it is stored; showing them changes no record.
#[test]
fn a_run_s_title_is_shown_in_the_user_s_language() {
    let machine = Machine::Desktop;
    let all_cores = Test::default_for(Kind::AllCores);
    let users = |name: &str| {
        Sequence::new(name, vec![all_cores.clone()], Repeat::ONCE, OnFailure::GoOn)
            .expect("a sequence")
    };
    let overnight = Sequence::overnight();
    let steps = vec![60; overnight.runs().count()];
    // Newest first, as the history lists them.
    let seeded = [
        Seeded::test(
            Kind::AllCores,
            all_cores.clone(),
            NOW_MS - DAY_MS,
            60,
            End::Passed,
        ),
        Seeded::sequence(&overnight, NOW_MS - 2 * DAY_MS, &steps, End::Passed),
        Seeded::sequence(&users("Overnight"), NOW_MS - 3 * DAY_MS, &[60], End::Passed),
        Seeded::sequence(&users("All Cores"), NOW_MS - 4 * DAY_MS, &[60], End::Passed),
    ];
    let runs = TempDir::new().expect("a temporary directory");
    let snapshot = snapshot(machine);
    write_runs(
        runs.path(),
        machine,
        &snapshot,
        &seeded,
        &engine::session::SensorChoice::default(),
        &crate::demo::private::private(machine, &snapshot),
    )
    .expect("written");
    let listed = || crate::history::scan(runs.path()).listed;
    let directories: Vec<_> = listed().into_iter().map(|entry| entry.directory).collect();
    assert_eq!(directories.len(), seeded.len());
    // The last one is from before the origin was kept.
    let legacy = directories[3].join(record::RUN);
    let mut info: serde_json::Value =
        serde_json::from_slice(&fs::read(&legacy).expect("read")).expect("JSON");
    info.as_object_mut().expect("an object").remove("origin");
    fs::write(&legacy, info.to_string()).expect("written");

    let before: Vec<_> = directories.iter().map(|path| bytes_of(path)).collect();
    let stored: Vec<String> = seeded.iter().map(|run| run.title.clone()).collect();
    let now = jiff::Timestamp::from_millisecond(i64::try_from(NOW_MS).expect("in range"))
        .expect("the demo's time")
        .to_zoned_datetime(jiff::tz::TimeZone::UTC);
    let inventory = Inventory::with(Path::new(config::LIBEXECDIR), Engine::ALL);
    let shown = ["Alle Kerne", "Über Nacht", "Overnight", "All Cores"];
    fake::with_catalogue(
        &[("All Cores", "Alle Kerne"), ("Overnight", "Über Nacht")],
        || {
            let listed = listed();
            let rows = crate::history_model::rows(&listed, &now);
            let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
            assert_eq!(titles, shown);
            for (row, title) in rows.iter().zip(shown) {
                assert!(row.label.starts_with(title), "{}", row.label);
            }
            for (directory, title) in directories.iter().zip(shown) {
                let past = crate::run::replay(directory, &inventory).expect("replays");
                assert_eq!(past.title(), title);
                let card = crate::words::interrupted::card(
                    &record::load(directory).expect("loads"),
                    &now,
                    crate::words::format::TemperatureUnit::Celsius,
                    &crate::sensor_settings::SensorSettings::default(),
                );
                assert!(card.text.contains(&format!("“{title}”")), "{}", card.text);
                assert!(card.pairs[0].1.starts_with(title), "{:?}", card.pairs[0]);
                let shared = crate::run_view_model::share::shared(
                    &past,
                    crate::words::format::TemperatureUnit::Celsius,
                    &crate::sensor_settings::SensorSettings::default(),
                    &now,
                );
                assert_eq!(shared.title, title);
            }
            let json = crate::cli::history::list_json(&listed);
            for (run, title) in json["runs"].as_array().expect("runs").iter().zip(&stored) {
                assert_eq!(run["title"], title.as_str());
            }
        },
    );
    let after: Vec<_> = directories.iter().map(|path| bytes_of(path)).collect();
    assert!(before == after, "a record changed");
}

/// The records of earlier versions: a test's title is translated where the record says that it was
/// one.
#[test]
fn the_titles_of_earlier_records() {
    let records = Path::new(env!("CARGO_MANIFEST_DIR")).join("engine/tests/testdata/records");
    let (mut translated, mut kept) = (0, 0);
    for entry in fs::read_dir(records).expect("listed") {
        let directory = entry.expect("an entry").path();
        let info = record::load(&directory).expect("loads").info;
        let shown = fake::translated(|| crate::words::kinds::run_title(info.origin, &info.title));
        if info.origin.is_some() {
            assert_eq!(shown, format!("⟦{}⟧", info.title));
            translated += 1;
        } else {
            assert_eq!(shown, info.title);
            kept += 1;
        }
    }
    assert!(translated > 0 && kept > 0, "{translated} {kept}");
}
