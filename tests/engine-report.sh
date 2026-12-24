#!/usr/bin/env bash
#
# Copyright 2026 Roberto Leinardi.
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <https://www.gnu.org/licenses/>.
#

# The report test of meson test: the bundled Mlucas, started through the engine guard, writes its
# report to the FIFO and the engine crate's parser reads it (mlucas_reports_through_the_fifo in
# engine/tests/process.rs). Registered with the engine self-test, in the builds that have the
# engines. cargo test succeeds when a filter matches no test, so the test's own line is required.
#
# Usage: tests/engine-report.sh <cargo test command>...

set -euo pipefail

TEST=mlucas_reports_through_the_fifo

[[ $# -gt 0 ]] || {
	echo "Usage: tests/engine-report.sh <cargo test command>..." >&2
	exit 2
}

log=$(mktemp)
trap 'rm -f "$log"' EXIT
"$@" --test process -- --exact "$TEST" 2>&1 | tee "$log"
grep -qx "test $TEST ... ok" "$log" || {
	echo "engine-report: $TEST did not run" >&2
	exit 1
}
