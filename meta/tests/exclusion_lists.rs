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

//! The files outside the hooks are listed twice: the `exclude` of `.pre-commit-config.yaml` and, because
//! the license header hook lists files itself, the `exempt` lines of `.license-headers.conf`. The two name
//! the same trees and files, so nothing leaves one check alone. The fixtures under `testdata/`, which only
//! the headers skip, are apart.

use std::collections::BTreeSet;

use meta::{edited, excluded, repo};

const LICENSES: &str = ".license-headers.conf";

/// The trees and files of the pre-commit `exclude`, a verbose pattern of alternatives, one per line.
fn excluded_paths(config: &str) -> BTreeSet<String> {
    let pattern = excluded::pattern_text(config).unwrap_or_else(|error| panic!("{error}"));
    let alternatives = pattern
        .trim()
        .strip_prefix("(?x)^(")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("the exclude is not (?x)^( ... ): {pattern}"));
    alternatives
        .split('|')
        .map(|path| {
            path.trim()
                .replace("\\.", ".")
                .trim_end_matches('$')
                .to_owned()
        })
        .collect()
}

/// The trees and files the license header hook skips, but for the fixtures: a tree as `<tree>/*`.
fn exempt_paths(conf: &str) -> BTreeSet<String> {
    conf.lines()
        .filter_map(|line| line.strip_prefix("exempt "))
        .filter(|pattern| !pattern.contains("testdata/"))
        .map(|pattern| pattern.strip_suffix('*').unwrap_or(pattern).to_owned())
        .collect()
}

#[test]
fn the_exclusion_lists_agree() {
    let config = repo().read(excluded::PRE_COMMIT_CONFIG);
    let conf = repo().read(LICENSES);
    let excluded = excluded_paths(&config);
    assert!(excluded.contains("spikes/"), "{excluded:?}");
    assert_eq!(excluded, exempt_paths(&conf));

    // The negative control: a path added to, or taken from, either list alone.
    for (from, to) in [
        ("exempt spikes/*\n", "exempt spikes/*\nexempt src/*\n"),
        ("exempt spikes/*\n", ""),
    ] {
        assert_ne!(excluded, exempt_paths(&edited(&conf, from, to)), "{to:?}");
    }
    for (from, to) in [
        ("    spikes/|\n", "    spikes/|\n    src/|\n"),
        ("    spikes/|\n", ""),
    ] {
        let altered = excluded_paths(&edited(&config, from, to));
        assert_ne!(altered, exempt_paths(&conf), "{to:?}");
    }
}
