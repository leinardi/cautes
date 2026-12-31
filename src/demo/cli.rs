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

//! What the commands `cautes history`, `cautes history RUN`, `cautes sensors` and `cautes hardware`
//! print on a demo machine with its seeded history (`cautes demo --cli`): the models and the words of
//! the commands themselves, on the demo's recording, time and records, so that a translation of the
//! command line can be read without the machine it runs on. The headings are the commands.

use engine::{
    inventory::{Engine, Inventory},
    record::Privacy,
    session::SensorChoice,
};
use jiff::ZonedDateTime;
use machine::Snapshot;

use super::{Session, feed, load, pins, private, seed};
use crate::{
    cli::{hardware, history as listed_history, sensors},
    hardware_view_model::{Installed, Serials},
    history,
    run_view_model::map::MapFrame,
    sensor_feed::SensorFeed,
    sensor_settings::SensorSettings,
    words::format::TemperatureUnit,
};

/// The commands and their output on the machine of `session` at `now`. It blocks on file I/O.
///
/// # Errors
///
/// When the recording does not load, the history cannot be written or a run cannot be read.
pub(crate) fn text(session: &Session, now: &ZonedDateTime) -> Result<String, String> {
    let machine = session.args().machine;
    let snapshot = Snapshot::read(&load(&session.recording(machine))?);
    let settings = SensorSettings::default();
    let unit = TemperatureUnit::default();
    let inventory = Inventory::with(std::path::Path::new(crate::config::LIBEXECDIR), Engine::ALL);
    let mut text = String::new();
    let mut section = |command: &str, output: &str| {
        text.push_str("$ cautes ");
        text.push_str(command);
        text.push('\n');
        text.push_str(output.trim_end());
        text.push_str("\n\n");
    };

    let runs = session.paths().runs;
    let choice = SensorChoice {
        pinned: pins::pins_of(machine, &snapshot),
        derived: None,
    };
    seed::write_runs(
        &runs,
        machine,
        &snapshot,
        &seed::history(
            machine,
            u64::try_from(now.timestamp().as_millisecond()).unwrap_or_default(),
        ),
        &choice,
        &private::private(machine, &snapshot),
    )
    .map_err(|error| format!("the history could not be written: {error}"))?;
    let listed = history::scan(&runs).listed;
    section("history", &listed_history::list_text(&listed, now));
    for entry in &listed {
        section(
            &format!("history {}", entry.name),
            &listed_history::shared_text(
                &entry.directory,
                &inventory,
                unit,
                &settings,
                now,
                Privacy::default(),
            )?,
        );
    }

    let map = MapFrame::new(&snapshot);
    let mut feed = SensorFeed::new();
    let view =
        |feed: &SensorFeed, all| sensors::view_of(&snapshot, &map, feed, &settings, unit, all);
    section("sensors", &sensors::text(&view(&feed, false), false));
    feed::fill(&mut feed, &feed::IdleSamples::new(&snapshot));
    section(
        "sensors --all --watch",
        &sensors::text(&view(&feed, true), true),
    );
    section(
        "hardware",
        &hardware::text(
            &snapshot,
            &settings,
            unit,
            Serials::default(),
            Installed::of(&inventory),
        ),
    );
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        demo::{Args, FIXED_TIME, LOCAL_ZONE, Machine, prepare_in},
        i18n::fake,
    };
    use jiff::tz::TimeZone;
    use std::{ffi::OsStr, path::Path};

    #[test]
    fn the_commands_speak_the_language_on_every_machine() {
        let now = FIXED_TIME.to_zoned_datetime(TimeZone::get(LOCAL_ZONE).expect("the zone"));
        let recordings = Path::new(env!("CARGO_MANIFEST_DIR")).join("machine/tests/testdata");
        for machine in [Machine::Desktop, Machine::Virtual] {
            let args = Args {
                machine,
                ..Args::default()
            };
            let session = prepare_in(args, Some(OsStr::new("memory")), &recordings, |_| Ok(()))
                .expect("prepared");
            let english = text(&session, &now).expect("the commands");
            for command in [
                "$ cautes history\n",
                "$ cautes sensors\n",
                "$ cautes hardware\n",
            ] {
                assert!(english.contains(command), "{command}");
            }
            let translated = fake::translated(|| text(&session, &now).expect("the commands"));
            assert!(translated.contains("⟦Quick Check⟧"), "{translated}");
        }
    }
}
