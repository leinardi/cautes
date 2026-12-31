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

# Prints the UTF-8 locale of a language of po/LINGUAS, such as de_DE.UTF-8 for de: the one the pages of
# a language are captured in (scripts/demo-capture.sh) and the installed application is checked in
# (scripts/check-stable-locales.sh). A new language that is not its own country's code is added here.
#
# Usage: scripts/locale-of.sh TAG

set -euo pipefail

case ${1:-} in
cs) echo cs_CZ.UTF-8 ;;
sv) echo sv_SE.UTF-8 ;;
uk) echo uk_UA.UTF-8 ;;
*_*) echo "$1.UTF-8" ;;
de | es | fr | it | nl | pl | ru) echo "${1}_${1^^}.UTF-8" ;;
*)
	echo "locale-of: no locale is known for the language \"${1:-}\": add it to scripts/locale-of.sh" >&2
	exit 1
	;;
esac
