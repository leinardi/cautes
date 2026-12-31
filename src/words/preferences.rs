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

//! The words of the Preferences dialog that depend on the machine or the settings (ui.md,
//! "Preferences dialog"); the fixed ones are in its Blueprint template.

use crate::i18n::{gettext, gettext_f};

/// The derived power where it can be set up and is not.
pub(crate) fn derived_off() -> String {
    gettext("Off. Choose a current and a voltage sensor to show their product as power.")
}

/// "On: CPU VRM Output Current (curr1) × CPU Core Voltage (in0)".
pub(crate) fn derived_on(inputs: &str) -> String {
    gettext_f("On: {inputs}", &[("inputs", inputs)])
}

/// The derived power on a machine whose only currents and voltages are the battery's.
pub(crate) fn derived_battery_only() -> String {
    gettext(
        "Not available. The only current and voltage sensors are the battery’s: their product is the whole laptop’s power while it discharges, never the processor’s.",
    )
}

/// "Not available. This machine measures power: Processors."
pub(crate) fn derived_measured(sensor: &str) -> String {
    gettext_f(
        "Not available. This machine measures power: {sensor}.",
        &[("sensor", sensor)],
    )
}

/// The derived power on a machine without a current or voltage sensor.
pub(crate) fn derived_no_inputs() -> String {
    gettext("Not available. This machine has no current or voltage sensor.")
}

/// "Set Up…", where the derived power is not set up.
pub(crate) fn set_up() -> String {
    gettext("Set Up…")
}

/// "Change…", once it is.
pub(crate) fn change() -> String {
    gettext("Change…")
}

/// The toast of "Reset Names, Hidden Sensors and Pins".
pub(crate) fn sensors_reset() -> String {
    gettext("Sensor names, hidden sensors and pins reset")
}
