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

# Checks that the engine tests ran and passed in the Flatpak build whose directories are kept in
# .flatpak-builder/build, below the current directory: the verify_command of the release gate
# (release.yaml, release-publish.yaml). meson test passing is not enough: without engine_selftest it
# would pass with no self-test at all. The log of the cautes module must hold exactly one
# cautes:engine-selftest and one cautes:engine-report (meson names a test by its project), passed,
# and no cautes:cargo-test, which cargo_tests=false leaves out.
#
# Usage: scripts/check-engine-tests.sh

set -euo pipefail

if [[ $# -ne 0 ]]; then
	echo "Usage: scripts/check-engine-tests.sh" >&2
	exit 2
fi

builds=.flatpak-builder/build
logs=()
if [[ -d $builds ]]; then
	mapfile -t logs < <(find "$builds" -path "$builds/cautes-*/*/meson-logs/testlog.json" -print)
fi
if [[ ${#logs[@]} -ne 1 ]]; then
	printf 'Expected one meson test log of the cautes module, found %d: %s\n' "${#logs[@]}" "${logs[*]:-none}" >&2
	exit 1
fi
jq -s -e '([.[] | select(.name == "cautes:engine-selftest")] | length == 1 and .[0].result == "OK")
          and ([.[] | select(.name == "cautes:engine-report")] | length == 1 and .[0].result == "OK")
          and ([.[] | select(.name == "cautes:cargo-test")] | length == 0)' \
	"${logs[0]}" >/dev/null || {
	echo "An engine test did not run or did not pass, or cargo-test ran:" >&2
	jq -s -c '.[] | {name, result}' "${logs[0]}" >&2
	exit 1
}
jq -s -r '.[] | "\(.name): \(.result) in \(.duration) s"' "${logs[0]}"
