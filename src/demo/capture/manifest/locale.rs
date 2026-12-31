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

//! The shots that show a translation (`cautes demo --capture <dir> --locale`): each page once, in
//! light, in a window tall enough to hold it whole (`capture::whole`), wide and narrow, and each
//! dialog once, but the widest ones also narrow. A reviewer of a language reads all of them
//! (docs/internal/release.md, "Pages in one language"), so a page that says nothing new is not here.

use engine::test::Kind;

use super::{
    DATA, DENIED, DERIVED, ERRORS, Entry, HIDDEN, INFERRED, LOAD_AND_IDLE, Look, MEMORY_ERROR,
    ManifestError, NO_TRAY, PRIVATE, Page, RETEST, START_FAILED, Shot, TROUBLESHOOTING, Width,
    in_table,
};
use crate::demo::{Dialog, Machine, PastRun, State, View};

/// The scenarios of the setup pages, one for each test: the page opened from the Test view of
/// state 2, with the test's default options.
pub(crate) const SETUP: [(&str, Kind); 6] = [
    ("setup-core-by-core", Kind::CoreByCore),
    ("setup-all-cores", Kind::AllCores),
    ("setup-memory", Kind::Memory),
    ("setup-processor-and-memory", Kind::ProcessorAndMemory),
    ("setup-cooling", Kind::Cooling),
    ("setup-processor-diagnostic", Kind::ProcessorDiagnostic),
];

/// The widths of a page.
const PAGE: &[Width] = &Width::ALL;

/// The width of a dialog that has the same size in both windows, or nearly.
const DIALOG: &[Width] = &[Width::Wide];

/// A page of the table and the widths it is captured at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LocaleShot {
    state: State,
    scenario: Option<&'static str>,
    view: View,
    result: Option<PastRun>,
    dialog: Option<Dialog>,
    machine: Machine,
    widths: &'static [Width],
}

/// `state` on the Test view of `machine`.
const fn state(state: State, machine: Machine, scenario: Option<&'static str>) -> LocaleShot {
    LocaleShot {
        state,
        scenario,
        view: View::Test,
        result: None,
        dialog: None,
        machine,
        widths: PAGE,
    }
}

/// `view` of `machine` over state 2.
const fn view(view: View, machine: Machine, scenario: Option<&'static str>) -> LocaleShot {
    LocaleShot {
        view,
        ..state(State::IDLE, machine, scenario)
    }
}

/// The result page of `run` over the History view of `machine`.
const fn result(run: PastRun, machine: Machine) -> LocaleShot {
    LocaleShot {
        result: Some(run),
        ..view(View::History, machine, None)
    }
}

/// `shot` with `dialog` open over it.
const fn dialog(dialog: Dialog, shot: LocaleShot) -> LocaleShot {
    LocaleShot {
        dialog: Some(dialog),
        widths: DIALOG,
        ..shot
    }
}

/// `shot` at both widths.
const fn at_both_widths(shot: LocaleShot) -> LocaleShot {
    LocaleShot {
        widths: PAGE,
        ..shot
    }
}

/// The page of A's state 2, under the dialogs of the primary menu.
const IDLE: LocaleShot = state(State::IDLE, Machine::Desktop, None);

/// The table. The first shot holds the two labels that prove the translation is on screen
/// (`capture::whole::PROOF`). The setup pages come last: they stay open over state 2.
pub(crate) const LOCALE: &[LocaleShot] = &[
    // The Test view.
    state(State::FIRST_START, Machine::Desktop, None),
    IDLE,
    LocaleShot {
        widths: DIALOG,
        ..state(State::IDLE, Machine::Desktop, Some(START_FAILED))
    },
    state(State::EDITING, Machine::Desktop, None),
    state(State::WARNINGS, Machine::Desktop, None),
    state(State::WARNINGS, Machine::HybridLaptop, None),
    state(State::INTERRUPTED, Machine::Desktop, None),
    state(State::UNAVAILABLE, Machine::Virtual, None),
    // The run view.
    state(State::PREPARING, Machine::Desktop, None),
    state(State::RUNNING, Machine::Desktop, Some("limit-unknown")),
    state(State::RUNNING, Machine::Virtual, Some("value-missing")),
    state(State::RUNNING, Machine::HybridLaptop, None),
    state(State::FAILING, Machine::Desktop, Some(ERRORS)),
    state(State::FAILING, Machine::Desktop, Some(MEMORY_ERROR)),
    state(State::STOPPING, Machine::Desktop, None),
    state(State::PASSED, Machine::Desktop, None),
    state(State::PASSED, Machine::Desktop, Some(LOAD_AND_IDLE)),
    state(State::FAILED, Machine::Desktop, Some(ERRORS)),
    state(State::STOPPED, Machine::Desktop, None),
    state(State::ABORTED, Machine::Desktop, None),
    state(State::COOLING, Machine::Desktop, Some(INFERRED)),
    state(State::COOLING, Machine::HybridLaptop, None),
    state(State::NOT_SETTLED, Machine::Desktop, None),
    // The alerts of closing and quitting during a run.
    LocaleShot {
        widths: DIALOG,
        ..state(State::NO_TRAY, Machine::Desktop, None)
    },
    dialog(
        Dialog::QuitRunning,
        state(State::RUNNING, Machine::Desktop, None),
    ),
    // The Sensors view and its dialogs.
    view(View::Sensors, Machine::Desktop, Some(HIDDEN)),
    view(View::Sensors, Machine::Desktop, Some(DERIVED)),
    view(View::Sensors, Machine::HybridLaptop, None),
    view(View::Sensors, Machine::Virtual, None),
    at_both_widths(dialog(
        Dialog::DerivedPower,
        view(View::Sensors, Machine::Desktop, None),
    )),
    dialog(
        Dialog::DerivedPower,
        view(View::Sensors, Machine::Desktop, Some(DERIVED)),
    ),
    dialog(
        Dialog::RenameSensor,
        view(View::Sensors, Machine::Desktop, None),
    ),
    // The Hardware view.
    view(View::Hardware, Machine::Desktop, None),
    view(View::Hardware, Machine::HybridLaptop, None),
    view(View::Hardware, Machine::Workstation, None),
    view(View::Hardware, Machine::Virtual, None),
    // The History view, its result pages and their dialogs.
    view(View::History, Machine::Desktop, None),
    LocaleShot {
        state: State::FIRST_START,
        ..view(View::History, Machine::Desktop, None)
    },
    result(PastRun::CoreByCore, Machine::Desktop),
    result(PastRun::Overnight, Machine::Desktop),
    result(PastRun::Cooling, Machine::Desktop),
    result(PastRun::Memory, Machine::Workstation),
    result(PastRun::QuickCheck, Machine::Virtual),
    LocaleShot {
        result: Some(PastRun::Interrupted),
        ..state(State::INTERRUPTED, Machine::Desktop, None)
    },
    LocaleShot {
        scenario: Some(RETEST),
        ..result(PastRun::CoreByCore, Machine::Desktop)
    },
    at_both_widths(dialog(
        Dialog::Share,
        LocaleShot {
            scenario: Some(PRIVATE),
            ..result(PastRun::CoreByCore, Machine::Desktop)
        },
    )),
    dialog(Dialog::Share, result(PastRun::QuickCheck, Machine::Virtual)),
    dialog(
        Dialog::DeleteResult,
        result(PastRun::CoreByCore, Machine::Desktop),
    ),
    dialog(
        Dialog::ClearHistory,
        view(View::History, Machine::Desktop, None),
    ),
    // The dialogs of the primary menu.
    at_both_widths(dialog(Dialog::Preferences, IDLE)),
    dialog(
        Dialog::Preferences,
        state(State::IDLE, Machine::Desktop, Some(NO_TRAY)),
    ),
    dialog(
        Dialog::Preferences,
        state(State::IDLE, Machine::Desktop, Some(DENIED)),
    ),
    at_both_widths(dialog(
        Dialog::Preferences,
        state(State::IDLE, Machine::Desktop, Some(DATA)),
    )),
    dialog(Dialog::Shortcuts, IDLE),
    dialog(Dialog::About, IDLE),
    dialog(
        Dialog::About,
        state(State::IDLE, Machine::Desktop, Some(TROUBLESHOOTING)),
    ),
    dialog(Dialog::Report, IDLE),
    // The setup pages.
    state(State::IDLE, Machine::Desktop, Some(SETUP[0].0)),
    state(State::IDLE, Machine::Desktop, Some(SETUP[1].0)),
    state(State::IDLE, Machine::Desktop, Some(SETUP[2].0)),
    state(State::IDLE, Machine::Desktop, Some(SETUP[3].0)),
    state(State::IDLE, Machine::Desktop, Some(SETUP[4].0)),
    state(State::IDLE, Machine::Desktop, Some(SETUP[5].0)),
];

/// The shots of the table, in its order.
///
/// # Errors
///
/// [`ManifestError`] for a shot whose state never shows on its machine or hides the window, that
/// shows a page outside the demo's tables, or that comes twice.
pub(crate) fn shots() -> Result<Vec<Shot>, ManifestError> {
    let mut shots: Vec<Shot> = Vec::new();
    for page in LOCALE {
        let machine = page.machine;
        if page.state == State::WINDOW_CLOSED {
            return Err(ManifestError::WindowHidden(page.state));
        }
        if page.state.machine(machine) != machine {
            return Err(ManifestError::Excluded(page.state, machine));
        }
        let entry = Entry {
            state: page.state,
            machines: &[],
            scenario: page.scenario,
            view: page.view,
            result: page.result,
            dialog: page.dialog,
        };
        if !in_table(&entry, machine) {
            return Err(ManifestError::NotInTable(
                Page {
                    state: page.state,
                    view: page.view,
                    result: page.result,
                    dialog: page.dialog,
                    scenario: page.scenario,
                },
                machine,
            ));
        }
        for &width in page.widths {
            let shot = Shot {
                state: page.state,
                scenario: page.scenario,
                view: page.view,
                result: page.result,
                dialog: page.dialog,
                machine,
                width,
                look: Look::Light,
            };
            if shots.contains(&shot) {
                return Err(ManifestError::Twice(page.state, machine, page.scenario));
            }
            shots.push(shot);
        }
    }
    Ok(shots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::capture::manifest::{MANIFEST, shots as review_shots};

    #[test]
    fn every_locale_shot_is_a_review_shot_or_a_setup_page() {
        let review = review_shots(MANIFEST).expect("the manifest is valid");
        for shot in shots().expect("the table is valid") {
            assert!(
                shot.setup().is_some() || review.contains(&shot),
                "{} is not in the manifest",
                shot.name()
            );
        }
    }

    #[test]
    fn every_page_and_dialog_of_the_review_is_shown_once_to_a_translator() {
        let locale = shots().expect("the table is valid");
        for shot in review_shots(MANIFEST).expect("the manifest is valid") {
            assert!(
                locale.iter().any(|shown| {
                    (shown.view, shown.result, shown.dialog)
                        == (shot.view, shot.result, shot.dialog)
                }),
                "no shot of the page of {}",
                shot.name()
            );
            // The states' own pages: 3's Core by Core page is a setup page here.
            assert!(
                shot.state == State::CONFIGURING
                    || locale.iter().any(|shown| shown.state == shot.state),
                "no shot of the state of {}",
                shot.name()
            );
        }
    }

    #[test]
    fn every_test_has_the_shot_of_its_setup_page() {
        let locale = shots().expect("the table is valid");
        for kind in Kind::ALL {
            assert!(
                locale.iter().any(|shot| shot.setup() == Some(kind)),
                "{kind}"
            );
        }
        // They stay open over state 2, so nothing of state 2 comes after them.
        let first = locale
            .iter()
            .position(|shot| shot.setup().is_some())
            .expect("a setup page");
        assert!(locale[first..].iter().all(|shot| shot.setup().is_some()));
    }
}
