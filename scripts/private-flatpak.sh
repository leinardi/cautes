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


# Runs a command against a Devel bundle installed into a fresh user installation of its own: a
# private session bus with no service directories, a runtime directory, a FLATPAK_USER_DIR and a
# HOME of the command's own, so nothing of the user's session or installations is touched (the GNOME
# runtime comes from the system installation, or is installed into the private one). Everything
# temporary is removed on exit. Used by scripts/harness-check.sh and scripts/campaign/campaign.sh.
#
# With --repo it installs APP_ID from a local repository instead, with its translations for LANGUAGES,
# separated by semicolons, as a user of these languages gets it from Flathub: a bundle does not carry
# the extension that holds them. Used by scripts/check-stable-locales.sh.
#
# Usage: scripts/private-flatpak.sh <bundle.flatpak> <command> [arguments]...
#        scripts/private-flatpak.sh --repo <repository> <app id> <languages> <command> [arguments]...

set -euo pipefail

RUNTIME=org.gnome.Platform//51
FLATHUB_REPO_FILE=https://dl.flathub.org/repo/flathub.flatpakrepo

die() {
	echo "private-flatpak: $*" >&2
	exit 1
}

if [[ ${PRIVATE_FLATPAK_INNER:-0} != 1 ]]; then
	if [[ ${1:-} == --repo && $# -ge 5 ]]; then
		[[ -f $2/config ]] || die "$2 is not a repository"
	elif [[ ${1:-} != --* && $# -ge 2 ]]; then
		[[ -f $1 ]] || die "$1 does not exist"
	else
		echo "Usage: scripts/private-flatpak.sh <bundle.flatpak> <command> [arguments]..." >&2
		echo "       scripts/private-flatpak.sh --repo <repository> <app id> <languages> <command> [arguments]..." >&2
		exit 2
	fi
	for tool in flatpak dbus-run-session; do
		command -v "$tool" >/dev/null || die "$tool is not installed"
	done
	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT
	mkdir -m 700 "$work/runtime"
	cat >"$work/session.conf" <<EOF
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:dir=$work/runtime</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
EOF
	status=0
	PRIVATE_FLATPAK_INNER=1 PRIVATE_FLATPAK_WORK=$work XDG_RUNTIME_DIR=$work/runtime \
		dbus-run-session --config-file="$work/session.conf" -- "$0" "$@" || status=$?
	exit "$status"
fi

bundle=
if [[ $1 == --repo ]]; then
	repository=$(realpath "$2")
	app_id=$3
	languages=$4
	shift 4
else
	bundle=$(realpath "$1")
	shift
fi
work=$PRIVATE_FLATPAK_WORK
export FLATPAK_USER_DIR=$work/flatpak
export HOME=$work/home
mkdir -p "$FLATPAK_USER_DIR" "$HOME"
if ! flatpak info --system "$RUNTIME" >/dev/null 2>&1; then
	echo "private-flatpak: $RUNTIME is not in the system installation; installing it into the private one"
	flatpak remote-add --user --if-not-exists flathub "$FLATHUB_REPO_FILE"
	flatpak install --user --noninteractive flathub "$RUNTIME"
fi
if [[ -n $bundle ]]; then
	flatpak install --user --noninteractive --bundle "$bundle"
else
	flatpak config --user --set languages "$languages"
	# The runtime keeps its locales in an extension too, and the system installation has only the
	# languages of this machine.
	flatpak remote-add --user --if-not-exists flathub "$FLATHUB_REPO_FILE"
	mapfile -t subpaths < <(tr ';' '\n' <<<"$languages" | sed 's|^|--subpath=/|')
	flatpak install --user --noninteractive "${subpaths[@]}" flathub "${RUNTIME%//*}.Locale//${RUNTIME#*//}"
	flatpak remote-add --user --no-gpg-verify local "file://$repository"
	flatpak install --user --noninteractive local "$app_id"
fi
"$@"
