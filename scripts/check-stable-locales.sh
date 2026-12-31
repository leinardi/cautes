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

# Checks the translations as a user gets them (make stable-locale-check). The stable build keeps them
# in an extension of its own, com.leinardi.Cautes.Locale, of which Flatpak installs the languages of
# the installation; the Devel build does not split them, so only this check sees the extension.
#
# It installs the stable build from the repository it was exported to, with every language of
# po/LINGUAS, and runs "cautes help" in each: the help has to hold the catalog's text. pt_PT and zh_TW,
# which are not shipped, then have to be in English, not in Brazilian Portuguese or simplified Chinese.
# Before each, the runtime has to have the locale and load it: in the C locale gettext translates
# nothing, so an English help would prove nothing.
#
# Usage: scripts/check-stable-locales.sh <repository>

set -euo pipefail

readonly APP_ID=com.leinardi.Cautes
# Languages near a shipped one, which show the English text.
readonly UNSHIPPED=(pt_PT zh_TW)
# Messages of "cautes help" (src/words/cli.rs, usage).
readonly MESSAGES=(
	'Without a command, Cautes opens its window.'
	'Run a test or a sequence in the terminal'
	'Show this help, or the help of a command'
)

die() {
	printf 'check-stable-locales: %s\n' "$*" >&2
	exit 1
}

[[ $# -eq 1 ]] || {
	echo "Usage: scripts/check-stable-locales.sh <repository>" >&2
	exit 2
}
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
mapfile -t shipped < <(grep -v '^#' "$repo/po/LINGUAS" | tr -s ' ' '\n' | sed '/^$/d')

if [[ ${CHECK_STABLE_LOCALES_INNER:-0} != 1 ]]; then
	for tool in msgfmt python3; do
		command -v "$tool" >/dev/null || die "$tool is not installed"
	done
	# Flatpak names a language without its country.
	languages=$(printf '%s\n' "${shipped[@]}" "${UNSHIPPED[@]}" | sed 's/_.*//; /^$/d' | sort -u | paste -sd ';')
	CHECK_STABLE_LOCALES_INNER=1 exec "$repo/scripts/private-flatpak.sh" \
		--repo "$1" "$APP_ID" "$languages" "$0" "$1"
fi

# $2... run in the sandbox of the application under the locale $1.
sandboxed() {
	local locale=$1
	shift
	flatpak run --user --env=LC_ALL="$locale" --unset-env=LANGUAGE "$@"
}

# "cautes help" under the locale $1, once the runtime is known to have loaded that locale.
help_in() {
	local charmap
	charmap=$(sandboxed "$1" --command=locale "$APP_ID" charmap 2>/dev/null)
	[[ $charmap == UTF-8 ]] || die "the runtime does not have the locale $1 (its encoding is ${charmap:-unknown})"
	sandboxed "$1" "$APP_ID" help
}

# Whether the help on standard input holds the text of every message in the catalog $1, whose
# translations all differ from the English; spaces are left out, since the help is wrapped.
holds_catalog() {
	python3 -I -c '
import gettext, io, subprocess, sys
help_text = "".join(sys.stdin.read().split())
catalog = subprocess.run(["msgfmt", "--output-file=-", sys.argv[1]], stdout=subprocess.PIPE, check=True).stdout
translations = gettext.GNUTranslations(io.BytesIO(catalog))
for message in sys.argv[2:]:
    text = translations.gettext(message)
    if text == message:
        sys.exit(f"{sys.argv[1]} does not translate {message!r}")
    if "".join(text.split()) not in help_text:
        sys.exit(f"the help does not show {text!r}")
' "$1" "${MESSAGES[@]}"
}

english=$(sandboxed C.UTF-8 "$APP_ID" help)
for message in "${MESSAGES[@]}"; do
	[[ $english == *"$message"* ]] || die "the English help does not show \"$message\""
done
for language in "${shipped[@]}"; do
	locale=$("$repo/scripts/locale-of.sh" "$language")
	help_in "$locale" | holds_catalog "$repo/po/$language.po" ||
		die "$language is not what the installed application shows"
	echo "check-stable-locales: $language is translated"
done
for language in "${UNSHIPPED[@]}"; do
	[[ $(help_in "$language.UTF-8") == "$english" ]] ||
		die "$language, which is not shipped, does not show the English text"
	echo "check-stable-locales: $language is in English"
done
