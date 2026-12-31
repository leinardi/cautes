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

//! The sections only a finished run shows (ui.md 2170 to 2213): "Sensors During the Run",
//! "Parameters" and "Hardware and Versions". A step that was skipped has its parameter row like any
//! other, with "Skipped: not available on this machine." in place of its engine (settled in M4b:
//! it never ran).

use engine::test::{ComputationSize, CoreOrder, Kind};

use crate::{
    i18n::{gettext, gettext_f, ngettext_f, pgettext},
    words::{
        format,
        kinds::{self, EngineVersions},
    },
};

/// The heading of the statistics.
pub(crate) fn statistics_heading() -> String {
    gettext("Sensors During the Run")
}

/// The statistics' columns: "Sensor", "Minimum", "Average", "Maximum".
pub(crate) fn columns() -> [String; 4] {
    [
        gettext("Sensor"),
        gettext("Minimum"),
        gettext("Average"),
        gettext("Maximum"),
    ]
}

/// The row of the mean clock, and the line under it.
pub(crate) fn mean_clock() -> [String; 2] {
    [gettext("Mean clock"), gettext("All logical CPUs")]
}

/// The dimmed line of a row in a narrow window: "Min 52.0 °C · avg 89.6 °C".
pub(crate) fn narrow_line(minimum: &str, average: &str) -> String {
    gettext_f(
        "Min {minimum} · avg {average}",
        &[("minimum", minimum), ("average", average)],
    )
}

/// The heading of the parameters.
pub(crate) fn parameters_heading() -> String {
    // Translators: the heading of the options a finished run had.
    gettext("Parameters")
}

/// A step's row title: "2 · Core by Core" in a sequence, else the test's title.
pub(crate) fn step_title(step: Option<usize>, title: &str) -> String {
    match step {
        Some(step) => super::steps::label(step, title),
        None => title.to_owned(),
    }
}

/// What a step's parameters name, as they apply (ui.md 2186 to 2195).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Parameter {
    /// "all sizes", "small sizes"…
    Sizes(ComputationSize),
    /// The instruction set; "AVX2 (automatic)" when not chosen.
    InstructionSet {
        /// The name of the set used: "AVX2".
        name: String,
        /// It was the processor's choice.
        automatic: bool,
    },
    /// The order of Core by Core.
    Order(CoreOrder),
    /// Both threads of a core, or one per core.
    BothThreads(bool),
    /// The skipped cores, by number.
    Skipping(Vec<u32>),
    /// "{k} of {N} logical CPUs".
    Cpus {
        /// Selected.
        selected: u64,
        /// All.
        all: u64,
    },
    /// "{n} thread(s)".
    Threads(u32),
    /// "{k} of 8 pattern tests".
    Patterns(usize),
}

/// A parameter in words.
pub(crate) fn parameter(parameter: &Parameter) -> String {
    match parameter {
        Parameter::Sizes(size) => match size {
            // Translators: the computation sizes, in a list of a test’s parameters.
            ComputationSize::All => gettext("all sizes"),
            // Translators: the computation sizes, in a list of a test’s parameters.
            ComputationSize::Small => gettext("small sizes"),
            // Translators: the computation sizes, in a list of a test’s parameters.
            ComputationSize::Medium => gettext("medium sizes"),
            // Translators: the computation sizes, in a list of a test’s parameters.
            ComputationSize::Large => gettext("large sizes"),
        },
        Parameter::InstructionSet { name, automatic } => {
            if *automatic {
                gettext_f("{set} (automatic)", &[("set", name)])
            } else {
                name.clone()
            }
        }
        Parameter::Order(order) => match order {
            // Translators: the order of the cores, in a list of a test’s parameters.
            CoreOrder::InSequence => gettext("in sequence"),
            // Translators: the order of the cores, in a list of a test’s parameters: from both ends
            // of the processor.
            CoreOrder::Alternating => gettext("alternating"),
            // Translators: the order of the cores, in a list of a test’s parameters.
            CoreOrder::Random => gettext("random order"),
            CoreOrder::PreferredFirst => gettext("preferred cores first"),
        },
        // Translators: a test runs on both threads of each core, in a list of its parameters.
        Parameter::BothThreads(true) => gettext("both threads"),
        Parameter::BothThreads(false) => gettext("one thread per core"),
        Parameter::Skipping(cores) => ngettext_f(
            "skipping core {list}",
            "skipping cores {list}",
            cores.len() as u64,
            &[("list", &format::numbers(cores))],
        ),
        Parameter::Cpus { selected, all } => ngettext_f(
            "{k} of {n} logical CPU",
            "{k} of {n} logical CPUs",
            *all,
            &[("k", &selected.to_string()), ("n", &all.to_string())],
        ),
        Parameter::Threads(threads) => ngettext_f(
            "{n} thread",
            "{n} threads",
            u64::from(*threads),
            &[("n", &threads.to_string())],
        ),
        Parameter::Patterns(on) => gettext_f("{k} of 8 pattern tests", &[("k", &on.to_string())]),
    }
}

/// A step's row value: "4 rounds, 30.0 GiB, 16 threads, 8 of 8 pattern tests. Run by Cautes memory
/// engine 1.0.0."; a skipped step says so in place of its engine.
pub(crate) fn step_value(
    summary: &str,
    parameters: &[Parameter],
    kind: Kind,
    versions: Option<&EngineVersions>,
) -> String {
    let parameters = parameters_text(summary, parameters);
    let then = match versions {
        Some(versions) => kinds::engine_line(kind, versions),
        None => gettext("Skipped: not available on this machine."),
    };
    // A past run that did not keep what ran tells only its engine.
    if parameters.is_empty() {
        return then;
    }
    gettext_f(
        // Translators: {parameters} lists the options of a step; {then} is a sentence about the
        // step.
        "{parameters}. {then}",
        &[("parameters", &parameters), ("then", &then)],
    )
}

/// A step's summary and parameters, as its row and the shared text list them: "4 rounds, 30.0
/// GiB, 16 threads, 8 of 8 pattern tests"; empty when there are none.
pub(crate) fn parameters_text(summary: &str, parameters: &[Parameter]) -> String {
    let mut parts: Vec<String> = (!summary.is_empty())
        .then(|| summary.to_owned())
        .into_iter()
        .collect();
    parts.extend(parameters.iter().map(parameter));
    format::commas(&parts)
}

/// The row "When an error is found" and its value.
pub(crate) fn on_error(stop_at_first: bool) -> [String; 2] {
    [
        gettext("When an error is found"),
        if stop_at_first {
            gettext("Stop at the first error")
        } else {
            gettext("Continue, to find every failing core")
        },
    ]
}

/// The row "Temperature stop" and its value: the temperature, or off.
pub(crate) fn temperature_stop(temperature: Option<&str>) -> [String; 2] {
    [
        // Translators: the label of the temperature at which a run stops by itself.
        gettext("Temperature stop"),
        temperature.map_or_else(
            || gettext("Off: only the processor’s own protection"),
            ToOwned::to_owned,
        ),
    ]
}

/// The heading of the hardware.
pub(crate) fn hardware_heading() -> String {
    gettext("Hardware and Versions")
}

/// Its description.
pub(crate) fn hardware_description() -> String {
    gettext("A snapshot taken when the run started.")
}

/// The rows of the hardware.
pub(crate) fn hardware_rows() -> [String; 5] {
    [
        gettext("Processor"),
        gettext("Memory"),
        gettext("Board and firmware"),
        gettext("System"),
        gettext("Versions"),
    ]
}

/// "Memory" with module information: "4 × 16 GiB DDR4-3600 (Crucial Technology
/// BL16G36C16U4B.M16FE1)"; without the kind or the maker and part where the firmware gives none.
pub(crate) fn modules(count: usize, size: u64, kind: Option<&str>, part: Option<&str>) -> String {
    let count = count.to_string();
    let size = module_size(size);
    match (kind, part) {
        (Some(kind), Some(part)) => gettext_f(
            "{count} × {size} {kind} ({part})",
            &[
                ("count", &count),
                ("size", &size),
                ("kind", kind),
                ("part", part),
            ],
        ),
        (Some(kind), None) => gettext_f(
            "{count} × {size} {kind}",
            &[("count", &count), ("size", &size), ("kind", kind)],
        ),
        (None, Some(part)) => gettext_f(
            "{count} × {size} ({part})",
            &[("count", &count), ("size", &size), ("part", part)],
        ),
        (None, None) => gettext_f("{count} × {size}", &[("count", &count), ("size", &size)]),
    }
}

/// A module's size: whole GiB as modules come, "16 GiB", else the size format.
fn module_size(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes.is_multiple_of(GIB) {
        gettext_f("{value} GiB", &[("value", &format::integer(bytes / GIB))])
    } else {
        format::size(bytes)
    }
}

/// "Memory" without: "4.0 GiB · no module information".
pub(crate) fn no_modules(total: u64) -> String {
    gettext_f(
        "{size} · no module information",
        &[("size", &format::size(total))],
    )
}

/// "System": "Arch Linux, kernel 6.17.8-arch1-1".
pub(crate) fn system(os: &str, kernel: &str) -> String {
    gettext_f("{os}, kernel {kernel}", &[("os", os), ("kernel", kernel)])
}

/// Parts joined by " · ", as "Board and firmware" and "Versions" join them.
pub(crate) fn dotted(parts: &[String]) -> String {
    // Translators: the separator between the parts of a line, as in "L3 32 MiB shared · L2 512 KiB
    // per core" and "Package 1: cores 3 and 5 · Package 2: core 4".
    parts.join(&pgettext("joins parts of a line", " · "))
}

/// "Processor": its name, "2 × AMD EPYC 7543 32-Core Processor" for several packages.
pub(crate) fn processor(name: &str, packages: usize) -> String {
    if packages > 1 {
        gettext_f(
            // Translators: several processors of one model, as in "2 × AMD EPYC 7543".
            "{count} × {name}",
            &[("count", &packages.to_string()), ("name", name)],
        )
    } else {
        name.to_owned()
    }
}

/// The name of an Arm processor, which `/proc/cpuinfo` gives by numbers: "Implementer 0x41,
/// part 0xd0c".
pub(crate) fn arm_processor(implementer: u32, part: u32) -> String {
    gettext_f(
        "Implementer {implementer}, part {part}",
        &[
            ("implementer", &format!("{implementer:#x}")),
            ("part", &format!("{part:#x}")),
        ],
    )
}

/// A hardware value the machine did not give.
pub(crate) fn unknown() -> String {
    // Translators: a part of the machine that its record does not describe.
    gettext("Unknown")
}

/// One of several devices of one kind, by its number: "Processor 1" (ui.md 2807).
pub(crate) fn numbered_device(device: &str, number: usize) -> String {
    gettext_f(
        // Translators: one of several devices, as in "Processor 1".
        "{device} {number}",
        &[("device", device), ("number", &number.to_string())],
    )
}

/// "Cautes 1.0.0", first of "Versions".
pub(crate) fn cautes(version: &str) -> String {
    gettext_f("Cautes {version}", &[("version", version)])
}

/// The heading of the alert "Delete a result".
pub(crate) fn delete_heading() -> String {
    gettext("Delete This Result?")
}

/// The body of the alert "Delete a result".
pub(crate) fn delete_body() -> String {
    gettext("The run and its full result are removed from the history.")
}

/// The toast after a result is deleted.
pub(crate) fn deleted() -> String {
    gettext("Result deleted")
}

/// The toast when a result could not be deleted.
pub(crate) fn not_deleted() -> String {
    gettext("The result could not be deleted.")
}

/// The toast when a result is still being written by a run, so it cannot be deleted yet.
pub(crate) fn still_written() -> String {
    gettext("The result is still being saved. Try again in a moment.")
}

/// The toast when a past run cannot be read.
pub(crate) fn not_read() -> String {
    gettext("The result could not be read.")
}

/// The note of a past run whose recorder fell behind or whose samples end early.
pub(crate) fn partial_note() -> String {
    gettext("Part of this run’s data was not saved. The graph and the figures show what was kept.")
}

/// The note of a past run whose log ends where it stops making sense.
pub(crate) fn log_cut_note() -> String {
    gettext(
        "Part of this run’s log could not be read. The graph and the events end where the readable part ends.",
    )
}

/// The tooltip of "Run Again" for a run recorded before Cautes kept its settings.
pub(crate) fn no_rerun() -> String {
    gettext(
        "This run was recorded before Cautes kept its settings, so it cannot be run again with the same options.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statistics() {
        // ui.md 2172 to 2181, 1590 to 1592.
        assert_eq!(statistics_heading(), "Sensors During the Run");
        assert_eq!(columns(), ["Sensor", "Minimum", "Average", "Maximum"]);
        assert_eq!(mean_clock(), ["Mean clock", "All logical CPUs"]);
        assert_eq!(
            narrow_line("52.0 °C", "89.6 °C"),
            "Min 52.0 °C · avg 89.6 °C"
        );
    }

    #[test]
    fn parameters() {
        // ui.md 2183 to 2204.
        let versions = kinds::built_versions("1.0.0");
        assert_eq!(parameters_heading(), "Parameters");
        assert_eq!(step_title(None, "Memory"), "Memory");
        assert_eq!(step_title(Some(2), "Core by Core"), "2 · Core by Core");
        assert_eq!(
            step_value(
                "4 rounds, 30.0 GiB",
                &[Parameter::Threads(16), Parameter::Patterns(8)],
                Kind::Memory,
                Some(&versions)
            ),
            "4 rounds, 30.0 GiB, 16 threads, 8 of 8 pattern tests. Run by Cautes memory engine 1.0.0."
        );
        assert_eq!(
            step_value(
                "2 rounds, 3 min per core",
                &[
                    Parameter::Sizes(ComputationSize::All),
                    Parameter::InstructionSet {
                        name: "AVX2".to_owned(),
                        automatic: true
                    },
                    Parameter::Order(CoreOrder::InSequence),
                    Parameter::BothThreads(false),
                ],
                Kind::CoreByCore,
                Some(&versions)
            ),
            "2 rounds, 3 min per core, all sizes, AVX2 (automatic), in sequence, one thread per core. Run by Mlucas 21.0.2 (development snapshot 0149b46, with Cautes’s patches)."
        );
        assert_eq!(
            step_value("1 hour", &[], Kind::ProcessorDiagnostic, None),
            "1 hour. Skipped: not available on this machine."
        );
        let words: Vec<String> = [
            Parameter::Sizes(ComputationSize::Small),
            Parameter::Sizes(ComputationSize::Medium),
            Parameter::Sizes(ComputationSize::Large),
            Parameter::InstructionSet {
                name: "SSE2".to_owned(),
                automatic: false,
            },
            Parameter::Order(CoreOrder::Alternating),
            Parameter::Order(CoreOrder::Random),
            Parameter::Order(CoreOrder::PreferredFirst),
            Parameter::BothThreads(true),
            Parameter::Skipping(vec![3, 5]),
            Parameter::Skipping(vec![3]),
            Parameter::Cpus {
                selected: 12,
                all: 16,
            },
            Parameter::Threads(1),
        ]
        .iter()
        .map(parameter)
        .collect();
        assert_eq!(
            words,
            [
                "small sizes",
                "medium sizes",
                "large sizes",
                "SSE2",
                "alternating",
                "random order",
                "preferred cores first",
                "both threads",
                "skipping cores 3 and 5",
                "skipping core 3",
                "12 of 16 logical CPUs",
                "1 thread",
            ]
        );
        assert_eq!(
            on_error(true),
            ["When an error is found", "Stop at the first error"]
        );
        assert_eq!(on_error(false)[1], "Continue, to find every failing core");
        assert_eq!(
            temperature_stop(Some("95 °C")),
            ["Temperature stop", "95 °C"]
        );
        assert_eq!(
            temperature_stop(None)[1],
            "Off: only the processor’s own protection"
        );
    }

    #[test]
    fn hardware_and_versions() {
        // ui.md 2206 to 2213.
        assert_eq!(hardware_heading(), "Hardware and Versions");
        assert_eq!(
            hardware_description(),
            "A snapshot taken when the run started."
        );
        assert_eq!(
            hardware_rows(),
            [
                "Processor",
                "Memory",
                "Board and firmware",
                "System",
                "Versions"
            ]
        );
        let gib = 1024 * 1024 * 1024;
        assert_eq!(
            modules(
                4,
                16 * gib,
                Some("DDR4-3600"),
                Some("Crucial Technology BL16G36C16U4B.M16FE1")
            ),
            "4 × 16 GiB DDR4-3600 (Crucial Technology BL16G36C16U4B.M16FE1)"
        );
        assert_eq!(modules(2, 8 * gib, Some("DDR5"), None), "2 × 8 GiB DDR5");
        assert_eq!(
            modules(1, 8 * gib, None, Some("Samsung M425R4GA3BB0")),
            "1 × 8 GiB (Samsung M425R4GA3BB0)"
        );
        assert_eq!(modules(1, 8 * gib, None, None), "1 × 8 GiB");
        assert_eq!(no_modules(4 * gib), "4.0 GiB · no module information");
        assert_eq!(
            system("Arch Linux", "6.17.8-arch1-1"),
            "Arch Linux, kernel 6.17.8-arch1-1"
        );
        let board = [
            "ASUSTeK COMPUTER INC. ROG CROSSHAIR VII HERO".to_owned(),
            "American Megatrends Inc.".to_owned(),
            "4603".to_owned(),
            "2021-09-14".to_owned(),
        ];
        assert_eq!(
            dotted(&board),
            "ASUSTeK COMPUTER INC. ROG CROSSHAIR VII HERO · American Megatrends Inc. · 4603 · 2021-09-14"
        );
        assert_eq!(cautes("1.0.0"), "Cautes 1.0.0");
        assert_eq!(
            processor("AMD EPYC 7543 32-Core Processor", 2),
            "2 × AMD EPYC 7543 32-Core Processor"
        );
        assert_eq!(
            processor("Intel(R) Core(TM) i7-6600U", 1),
            "Intel(R) Core(TM) i7-6600U"
        );
        assert_eq!(arm_processor(0x41, 0xd0c), "Implementer 0x41, part 0xd0c");
        assert_eq!(numbered_device("Processor", 1), "Processor 1");
    }
}
