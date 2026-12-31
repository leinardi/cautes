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

//! The words of the CPU map and of the dialog for choosing logical CPUs or cores (ui.md 1350 to
//! 1410): the dialog's title and status, the headings of packages, groups and cores, a cell's
//! label, the states and the subtitle of the row "Logical CPUs".

use engine::test::CoreRef;

use crate::{
    cpu_choice::{CellState, Choice, Chooser},
    cpu_map::{CacheNote, Cell, CoreBox, CoreKind, Group, GroupName, Package, Sharing, Thread},
    i18n::{gettext, gettext_f, ngettext_f, pgettext},
    words::{format::decimal, run::result::dotted},
};

/// The dialog's title: the name of the row that opened it.
pub(crate) fn title(choice: &Choice) -> String {
    match choice {
        // Translators: the CPUs the system sees: two for a core with two threads.
        Choice::Cpus(_) => gettext("Logical CPUs"),
        Choice::Skip(_) => gettext("Cores to Skip"),
    }
}

/// The status text over the map.
pub(crate) fn status(chooser: &Chooser) -> String {
    match chooser.choice() {
        Choice::Cpus(_) => {
            let selected = chooser.selected().to_string();
            let eligible = chooser.eligible().to_string();
            gettext_f(
                // Translators: the status of the dialog "Logical CPUs"; {n} of {total} are numbers.
                "Choose which logical CPUs take part. {n} of {total} selected.",
                &[("n", &selected), ("total", &eligible)],
            )
        }
        Choice::Skip(_) => match chooser.skipped() {
            0 => gettext("Click a core to skip it, or to test it again. None skipped."),
            skipped => ngettext_f(
                "Click a core to skip it, or to test it again. {n} skipped.",
                "Click a core to skip it, or to test it again. {n} skipped.",
                skipped as u64,
                &[("n", &skipped.to_string())],
            ),
        },
    }
}

/// The button that undoes every choice: "Select All" or "Skip None".
pub(crate) fn reset(choice: &Choice) -> String {
    match choice {
        // Translators: the button that chooses every logical CPU.
        Choice::Cpus(_) => gettext("Select All"),
        // Translators: the button that skips no core any more, instead of "Select All".
        Choice::Skip(_) => gettext("Skip None"),
    }
}

/// The two states the legend shows, with their words.
pub(crate) fn legend(choice: &Choice) -> [CellState; 2] {
    match choice {
        Choice::Cpus(_) => [CellState::Selected, CellState::NotSelected],
        Choice::Skip(_) => [CellState::Tested, CellState::Skipped],
    }
}

/// The word of a cell's state.
pub(crate) fn state(state: CellState) -> String {
    match state {
        CellState::Selected => pgettext("state of a logical CPU", "Selected"),
        CellState::NotSelected => pgettext("state of a logical CPU", "Not selected"),
        CellState::Tested => pgettext("state of a logical CPU", "Tested"),
        CellState::Skipped => pgettext("state of a logical CPU", "Skipped"),
        // Settled in M4a: the process's affinity (taskset, a cpuset) leaves this CPU out.
        CellState::Unavailable => {
            pgettext("state of a logical CPU", "Outside the CPUs Cautes may use")
        }
    }
}

/// "Core {N}".
pub(crate) fn core(core: CoreRef) -> String {
    gettext_f("Core {n}", &[("n", &core.core.to_string())])
}

/// The badge of a core's kind: "P" or "E".
pub(crate) fn kind_badge(kind: CoreKind) -> String {
    match kind {
        // Translators: the badge of a performance core, one letter.
        CoreKind::Performance => gettext("P"),
        // Translators: the badge of an efficiency core, one letter.
        CoreKind::Efficiency => gettext("E"),
    }
}

/// The tooltip of a core's box: "Core 0, performance core".
pub(crate) fn core_tooltip(core_box: &CoreBox) -> String {
    let name = core(core_box.core);
    match core_box.kind {
        None => name,
        // Translators: {core} is like "Core 3", or "core 3" inside a title.
        Some(CoreKind::Performance) => gettext_f("{core}, performance core", &[("core", &name)]),
        // Translators: {core} is like "Core 3", or "core 3" inside a title.
        Some(CoreKind::Efficiency) => gettext_f("{core}, efficiency core", &[("core", &name)]),
    }
}

/// A cell's tooltip and accessible label: "CPU 19 · Core 3, second thread · Selected".
pub(crate) fn cell(core_box: &CoreBox, cell: Cell, state: CellState) -> String {
    let cpu = cell.cpu.to_string();
    let core = core(core_box.core);
    let place = match cell.thread {
        None => gettext_f("CPU {cpu} · {core}", &[("cpu", &cpu), ("core", &core)]),
        Some(Thread::First) => gettext_f(
            "CPU {cpu} · {core}, first thread",
            &[("cpu", &cpu), ("core", &core)],
        ),
        Some(Thread::Second) => gettext_f(
            "CPU {cpu} · {core}, second thread",
            &[("cpu", &cpu), ("core", &core)],
        ),
    };
    gettext_f(
        // Translators: a logical CPU and its state, as in "CPU 19 · Core 3, second thread · Selected".
        "{place} · {state}",
        &[("place", &place), ("state", &self::state(state))],
    )
}

/// A group's title.
pub(crate) fn group_title(group: &Group) -> String {
    match group.name {
        GroupName::CoreComplex(n) => gettext_f("Core complex {n}", &[("n", &n.to_string())]),
        // Translators: a group in the CPU map: every core of the processor.
        GroupName::AllCores => gettext("All cores"),
        // Translators: a group in the CPU map of a virtual machine.
        GroupName::VirtualProcessors => gettext("Virtual processors"),
        // Translators: a group of cores in the CPU map.
        GroupName::PerformanceCores => gettext("Performance cores"),
        GroupName::EfficiencyCluster(n) => {
            gettext_f("Efficiency cluster {n}", &[("n", &n.to_string())])
        }
        GroupName::EfficiencyCores => gettext("Efficiency cores"),
    }
}

/// A group's caption: "L3 32 MiB shared · L2 512 KiB per core", or "Cache layout not exposed".
pub(crate) fn group_caption(group: &Group) -> String {
    let Some(caches) = &group.caches else {
        return gettext("Cache layout not exposed");
    };
    let notes: Vec<String> = caches.iter().map(cache_note).collect();
    dotted(&notes)
}

/// One cache of a group's caption.
fn cache_note(note: &CacheNote) -> String {
    let level = note.level.to_string();
    let size = cache_size(note.size_bytes);
    let args = [("level", level.as_str()), ("size", size.as_str())];
    match note.sharing {
        // Translators: a cache that the cores of a group share, as in "L3 32 MiB shared".
        Sharing::Shared => gettext_f("L{level} {size} shared", &args),
        // Translators: a cache each core of a group has, as in "L2 512 KiB per core".
        Sharing::PerCore => gettext_f("L{level} {size} per core", &args),
    }
}

/// A cache's size: KiB below a MiB, else MiB with up to two decimals: "512 KiB", "1.25 MiB",
/// "32 MiB".
pub(crate) fn cache_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    if bytes < MIB {
        return gettext_f("{value} KiB", &[("value", &(bytes / KIB).to_string())]);
    }
    let hundredths = bytes * 100 / MIB;
    let places = if hundredths.is_multiple_of(100) {
        0
    } else if hundredths.is_multiple_of(10) {
        1
    } else {
        2
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "a cache's size in hundredths of a MiB is far below the precision of an f64"
    )]
    let mib = hundredths as f64 / 100.0;
    gettext_f("{value} MiB", &[("value", &decimal(mib, places))])
}

/// A package's heading: "Package 0".
pub(crate) fn package_title(package: &Package) -> String {
    gettext_f("Package {n}", &[("n", &package.id.to_string())])
}

/// A package's caption: "4 core complexes", or the number of its cores.
pub(crate) fn package_caption(package: &Package) -> String {
    let complexes = package
        .groups
        .iter()
        .filter(|group| matches!(group.name, GroupName::CoreComplex(_)))
        .count();
    if complexes > 0 {
        return ngettext_f(
            "{n} core complex",
            "{n} core complexes",
            complexes as u64,
            &[("n", &complexes.to_string())],
        );
    }
    let cores: usize = package.groups.iter().map(|group| group.cores.len()).sum();
    ngettext_f(
        "{n} core",
        "{n} cores",
        cores as u64,
        &[("n", &cores.to_string())],
    )
}

/// The subtitle of the row "Logical CPUs": "All 32", or "12 of 32". A list that holds every CPU
/// that may be chosen reads "All" too.
pub(crate) fn cpus_subtitle(chooser: &Chooser) -> String {
    let eligible = chooser.eligible();
    let selected = chooser.selected();
    let all = matches!(
        chooser.choice(),
        Choice::Cpus(engine::test::CpuChoice::All) | Choice::Skip(_)
    ) || selected == eligible;
    if all {
        // Translators: every one of the logical CPUs, {n} of them.
        gettext_f("All {n}", &[("n", &eligible.to_string())])
    } else {
        gettext_f(
            // Translators: {k} of the {n} logical CPUs are chosen.
            "{k} of {n}",
            &[("k", &selected.to_string()), ("n", &eligible.to_string())],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cache_s_size_reads_as_ui_md_writes_it() {
        assert_eq!(cache_size(512 * 1024), "512 KiB");
        assert_eq!(cache_size(1_310_720), "1.25 MiB");
        assert_eq!(cache_size(2 * 1024 * 1024), "2 MiB");
        assert_eq!(cache_size(32 * 1024 * 1024), "32 MiB");
        assert_eq!(cache_size(1_572_864), "1.5 MiB");
    }
}
