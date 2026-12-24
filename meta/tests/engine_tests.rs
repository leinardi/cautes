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

//! `scripts/check-engine-tests.sh`, the release gate's check that the engine tests ran and passed
//! (docs/internal/release.md, "The gate"): it accepts the log of a strict build and refuses every way
//! the gate could pass without them.

use std::path::Path;

use meta::repo;
use repo_meta::scratch::ScratchRepo;

const SCRIPT: &str = "scripts/check-engine-tests.sh";
const LOG: &str = ".flatpak-builder/build/cautes-1/_flatpak_build/meson-logs/testlog.json";
const SELFTEST: &str = r#"{"name": "cautes:engine-selftest", "result": "OK", "duration": 41.5}"#;
const REPORT: &str = r#"{"name": "cautes:engine-report", "result": "OK", "duration": 3.1}"#;
const DESKTOP: &str = r#"{"name": "cautes:validate-desktop", "result": "OK", "duration": 0.1}"#;

/// A meson log a build left: its path and its lines.
type Log<'log> = (&'log str, &'log [&'log str]);

/// What the script says of a build that left `logs`.
fn check(logs: &[Log]) -> (bool, String) {
    let scratch = ScratchRepo::new();
    scratch.write(SCRIPT, &repo().read(SCRIPT));
    for (path, lines) in logs {
        scratch.write(path, &format!("{}\n", lines.join("\n")));
    }
    scratch.run(Path::new("bash"), &[SCRIPT])
}

#[test]
fn a_log_with_both_engine_tests_is_accepted() {
    let (accepted, printed) = check(&[(LOG, &[DESKTOP, SELFTEST, REPORT])]);
    assert!(accepted, "{printed}");
    assert!(
        printed.contains("cautes:engine-report: OK in 3.1 s"),
        "{printed}"
    );
}

#[test]
fn a_log_without_them_is_refused() {
    let failed = SELFTEST.replace("OK", "FAIL");
    let skipped = REPORT.replace("OK", "SKIP");
    let cargo = SELFTEST.replace("engine-selftest", "cargo-test");
    let other = LOG.replace("cautes-1", "cautes-2");
    let mlucas = LOG.replace("cautes-1", "mlucas-1");
    let cases: &[(&str, &[Log])] = &[
        ("found 0: none", &[]),
        ("found 0: none", &[(&mlucas, &[SELFTEST, REPORT])]),
        (
            "found 2",
            &[(LOG, &[SELFTEST, REPORT]), (&other, &[SELFTEST, REPORT])],
        ),
        ("did not run", &[(LOG, &[DESKTOP, REPORT])]),
        ("did not run", &[(LOG, &[DESKTOP, SELFTEST])]),
        ("did not run", &[(LOG, &[&failed, REPORT])]),
        ("did not run", &[(LOG, &[SELFTEST, &skipped])]),
        ("did not run", &[(LOG, &[SELFTEST, SELFTEST, REPORT])]),
        ("cargo-test ran", &[(LOG, &[SELFTEST, REPORT, &cargo])]),
    ];
    for (want, logs) in cases {
        let (accepted, printed) = check(logs);
        assert!(!accepted && printed.contains(want), "{logs:?}: {printed}");
    }
}
