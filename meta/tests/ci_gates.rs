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
//
// Adapted from swarm-device-access/meta/tests/ci_gates.rs at 4cd31c4, originally Apache-2.0-licensed,
// Copyright (c) 2026 Roberto Leinardi

//! Every CI gate is required: each job of ci.yaml that is a gate rather than an annotation is needed
//! by `ci-result`, the one required check, and `pre-commit-all` skips only the hooks that needed jobs
//! run instead, with the command of the hook. sdk-checks tests every member of the application's
//! workspace, on every architecture that ships, and the meta job the meta-tests; rustdoc warnings fail
//! the local verify target and CI.

use meta::{document, edited, parse, repo};
use repo_meta::ci::{CiGates, command_problems};
use repo_meta::meson::CargoTestSplit;
use repo_meta::yaml::{Value, jobs, pre_commit_hooks};
use repo_meta::{Problem, report, workspace};

const CI_WORKFLOW: &str = ".github/workflows/ci.yaml";
const PRE_COMMIT: &str = ".pre-commit-config.yaml";
const RUST_FRAGMENT: &str = ".mk/rust.mk";

/// The job that checks the application's workspace, in the GNOME SDK.
const SDK_JOB: &str = "sdk-checks";
/// The job that captures an aarch64 machine for the fixtures of the machine crate, on a dispatch only.
const CAPTURE_JOB: &str = "capture";
/// The runners of the architectures Cautes ships for, x86-64 and aarch64: sdk-checks runs on both.
const SHIPPED_RUNNERS: [&str; 2] = ["ubuntu-26.04", "ubuntu-26.04-arm"];

/// The application's tests need GTK 4 and libadwaita, which only the GNOME SDK has, so they run in
/// sdk-checks, whose target directory is cached. The meta-tests read the git checkout, and run in the
/// meta job on the bare runner. `capture` judges nothing, so it stands with the jobs that only
/// annotate; [`capture_problems`] holds it to that. The advisories of the cargo-deny hooks run in the
/// audit job (`ci_wiring.rs`).
const GATES: CiGates<'static> = CiGates {
    result_job: "ci-result",
    pre_commit_job: "pre-commit-all",
    annotate_only: &[
        "actionlint",
        "pre-commit-hooks",
        "markdownlint",
        "shellcheck",
        "yamllint",
        CAPTURE_JOB,
    ],
    skipped_hook_runners: &[
        ("cargo-clippy", "sdk-checks"),
        ("cargo-clippy-meta", "meta"),
        ("cargo-test", "sdk-checks"),
        ("cargo-test-meta", "meta"),
        ("cargo-deny", "deny"),
        ("cargo-deny-meta", "deny"),
        ("blueprint-format", "sdk-checks"),
        ("meson-format", "sdk-checks"),
        ("flatpak-builder-lint", "flatpak"),
    ],
};

/// What the jobs run, as whole commands, so one that narrows its command to some tests, or allows
/// warnings, is not taken for it: the hooks they stand in for, but for cargo-test ([`TESTS`]), and the
/// rustdoc gates.
const COMMANDS: &[(&str, &str)] = &[
    (
        "meta",
        "cargo test --manifest-path meta/Cargo.toml --workspace --locked",
    ),
    (
        "meta",
        "cargo clippy --manifest-path meta/Cargo.toml --workspace --all-targets --all-features --locked -- -D warnings",
    ),
    ("meta", "make rust-doc-meta"),
    (
        "sdk-checks",
        "cargo clippy --workspace --all-targets --all-features --locked -- -D warnings",
    ),
    ("sdk-checks", "make rust-doc-app"),
    ("sdk-checks", "blueprint-compiler format data"),
    (
        "sdk-checks",
        "meson format --check-diff meson.options $(find . -name meson.build -not -path './_*' -not -path './.*' -not -path './target/*')",
    ),
    ("deny", "make rust-deny-offline"),
    (
        "flatpak",
        "make flatpak-lint-manifest FLATPAK_BUILDER_LINT=flatpak-builder-lint",
    ),
];

/// sdk-checks tests the application's workspace; the Devel manifest leaves cargo test out of the flatpak
/// job's meson test.
const TESTS: CargoTestSplit<'static> = CargoTestSplit {
    file: CI_WORKFLOW,
    meson: None,
    jobs: &[SDK_JOB],
};

/// What is wrong with the capture job: it runs only when the workflow is started by hand, so
/// `ci-result` does not need it.
fn capture_problems(workflow: &Value) -> Vec<Problem> {
    let condition = workflow
        .pointer(&format!("/jobs/{CAPTURE_JOB}/if"))
        .and_then(Value::as_str);
    if condition == Some("github.event_name == 'workflow_dispatch'") {
        Vec::new()
    } else {
        vec![Problem::at(
            CI_WORKFLOW,
            format!(
                "{CAPTURE_JOB} runs on more than a dispatch, and {} does not need it",
                GATES.result_job
            ),
        )]
    }
}

/// Each runner of [`SHIPPED_RUNNERS`] sdk-checks, which tests the packages that ship, does not run on.
fn architecture_problems(workflow: &Value) -> Vec<Problem> {
    let job = workflow.get("jobs").and_then(|jobs| jobs.get(SDK_JOB));
    let on_matrix =
        job.and_then(|job| job.get("runs-on")?.as_str()) == Some("${{ matrix.runner }}");
    let runners: Vec<&str> = job
        .filter(|_| on_matrix)
        .and_then(|job| job.pointer("/strategy/matrix/include")?.as_array())
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("runner")?.as_str())
        .collect();
    SHIPPED_RUNNERS
        .into_iter()
        .filter(|runner| !runners.contains(runner))
        .map(|runner| Problem::at(CI_WORKFLOW, format!("{SDK_JOB} does not run on {runner}")))
        .collect()
}

/// Everything wrong with the gates of `workflow`.
fn gate_problems(workflow: &Value) -> Vec<Problem> {
    let hooks = pre_commit_hooks(PRE_COMMIT, &document(PRE_COMMIT))
        .unwrap_or_else(|problem| panic!("{problem}"));
    let members = workspace::packages(&repo()).unwrap_or_else(|problem| panic!("{problem}"));
    let jobs = jobs(workflow);
    [
        GATES.result_problems(&jobs),
        GATES.skip_problems(&jobs, &hooks),
        command_problems(CI_WORKFLOW, workflow, COMMANDS),
        TESTS.problems(workflow, "", &members),
        capture_problems(workflow),
        architecture_problems(workflow),
    ]
    .concat()
}

#[test]
fn ci_gates_are_required_and_complete() {
    let problems = gate_problems(&document(CI_WORKFLOW));
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// The negative control, on the real file: a gate `ci-result` does not need, a hook skipped that no job
/// runs, each command replaced or narrowed, a member of the workspace no longer tested or a package
/// tested that is none, an architecture dropped, and a capture on other events.
#[test]
fn weakened_gates_are_refused() {
    let workflow = repo().read(CI_WORKFLOW);
    let mut edits = vec![
        ("      - sdk-checks\n", "", "sdk-checks"),
        (
            "SKIP: cargo-clippy,",
            "SKIP: docs-links,cargo-clippy,",
            "docs-links",
        ),
        ("SKIP: cargo-clippy,", "SKIP: ghost,cargo-clippy,", "ghost"),
        ("\n  meta:\n", "\n  other:\n", "meta"),
        (
            "meta/Cargo.toml --workspace --locked\n",
            "meta/Cargo.toml --workspace --locked --test ci_gates\n",
            COMMANDS[0].1,
        ),
        (" -p ramtest\n", "\n", "ramtest"),
        (" -p ramtest\n", " -p ramtest -p ghost\n", "ghost"),
        (
            "cargo test --locked -p cautes",
            "cargo build --locked -p cautes",
            "sdk-checks runs no cargo test",
        ),
        (
            "    if: github.event_name == 'workflow_dispatch'\n    runs-on",
            "    if: github.event_name == 'workflow_dispatch' || true\n    runs-on",
            "capture runs on more",
        ),
    ];
    edits.extend(
        COMMANDS
            .iter()
            .map(|(_, command)| (*command, "echo none", *command)),
    );
    for (from, to, want) in edits {
        let problems = gate_problems(&parse(CI_WORKFLOW, &edited(&workflow, from, to)));
        assert!(
            report(&problems).contains(want),
            "{from:?} -> {to:?}: {}",
            report(&problems)
        );
    }

    // The matrix of sdk-checks alone: the flatpak job has the same runners.
    let (before, sdk) = workflow
        .split_once("\n  sdk-checks:\n")
        .expect("there is an sdk-checks job");
    for (from, to) in [
        ("runner: ubuntu-26.04-arm", "runner: ubuntu-26.04"),
        ("${{ matrix.runner }}", "ubuntu-26.04"),
    ] {
        let altered = format!("{before}\n  sdk-checks:\n{}", edited(sdk, from, to));
        let problems = gate_problems(&parse(CI_WORKFLOW, &altered));
        assert!(
            report(&problems).contains("sdk-checks does not run on ubuntu-26.04-arm"),
            "{from:?}: {}",
            report(&problems)
        );
    }
}

/// Whether rustdoc warnings fail `make verify-rust` in each workspace. [`COMMANDS`] holds CI to the
/// same two targets.
fn rustdoc_gate_present(fragment: &str) -> bool {
    const DOC: &str = "RUSTDOCFLAGS=\"$(RUSTDOCFLAGS) -D warnings\" $(CARGO) doc";
    const SCOPE: &str = "--workspace --all-features --no-deps --locked";
    let has = |rule: &str| fragment.contains(&format!("\n{rule}\n"));
    let verify = fragment.lines().any(|line| {
        line.starts_with("verify-rust:")
            && line.split_whitespace().any(|target| target == "rust-doc")
    });
    verify
        && has(
            "rust-doc: rust-doc-app rust-doc-meta ## Check Rust documentation, warnings as errors",
        )
        && has(&format!("rust-doc-app:\n\t{DOC} {SCOPE}"))
        && has(&format!(
            "rust-doc-meta:\n\t{DOC} --manifest-path $(META_MANIFEST) {SCOPE}"
        ))
}

#[test]
fn rust_documentation_is_a_required_gate() {
    assert!(rustdoc_gate_present(&repo().read(RUST_FRAGMENT)));
}

/// The negative control: a gate absent from verify, or one allowing warnings.
#[test]
fn weakened_rustdoc_gates_are_refused() {
    let fragment = repo().read(RUST_FRAGMENT);
    for (from, to) in [
        ("rust-test rust-doc", "rust-test"),
        (
            " -D warnings\" $(CARGO) doc --workspace",
            "\" $(CARGO) doc --workspace",
        ),
        (
            " -D warnings\" $(CARGO) doc --manifest",
            "\" $(CARGO) doc --manifest",
        ),
        (
            "rust-doc: rust-doc-app rust-doc-meta",
            "rust-doc: rust-doc-app",
        ),
    ] {
        assert!(
            !rustdoc_gate_present(&edited(&fragment, from, to)),
            "{from:?}"
        );
    }
}
