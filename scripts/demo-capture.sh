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
# Adapted from GX52's scripts/screenshots.sh (same author and licence) at 3ff21b7.

# Captures the shots of the demo's manifest (src/demo/capture/manifest.rs) with the installed Devel
# Flatpak (make demo-capture installs it first): the demo's capture runs on a private headless
# weston, inside a private D-Bus session that activates nothing and has a runtime directory of its
# own (as scripts/smoke-test.sh), in an environment built from scratch, so the host's desktop,
# locale, theme and scale never reach the shots. Every shot the application lists must come out of
# the run. --never-ready adds a last shot that is never ready: the run must then fail, naming it.
# --store takes the store listing's screenshots instead (make screenshots), which must be the
# images the metainfo names, in its order.
#
# --locale takes the shots that show a translation (src/demo/capture/manifest/locale.rs), each page
# whole, in one language of po/LINGUAS, or in English with "en". The application compares two labels
# with the catalog before the first shot, so a run whose translation is not on screen fails rather
# than saving English pictures. Beside the shots it saves cli.txt, what the commands print, on the
# demo's machines where that depends on the machine; text.txt, each text and tooltip of the pages with
# the first shot it is on; and cut.txt, the labels cut off, without those the English run cuts off too
# once that run is in _locale-screenshots/en. --lc-all runs it
# under another locale of the language, such as de_DE, which is not UTF-8. The installed application
# is shown: after editing a catalog, use make locale-screenshots, which installs it first.
#
# Usage: scripts/demo-capture.sh [--store] [--never-ready] [OUTPUT_DIR]   (default: _demo/captures)
#        scripts/demo-capture.sh --locale TAG [--lc-all LOCALE] [--never-ready] [OUTPUT_DIR]
#                                                       (default: _locale-screenshots/TAG)

set -euo pipefail

readonly APP_ID=com.leinardi.Cautes.Devel
readonly METAINFO=data/com.leinardi.Cautes.metainfo.xml.in.in
# How long weston gets to create its socket, polled every 100 ms.
readonly WESTON_TRIES=100
# The output is larger than the widest shot (src/demo/capture/manifest.rs, Width), at scale 1, and
# than the tallest: of a translation, src/demo/capture/whole.rs, MAX_HEIGHT.
readonly WESTON_WIDTH=1600
weston_height=1200
# How long the whole capture may take, in seconds.
readonly LIMIT=900

die() {
	printf 'demo-capture: %s\n' "$*" >&2
	exit 1
}

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
never_ready=
set=
language=
locale=C.UTF-8
lc_all=
while [[ ${1:-} == --* ]]; do
	case $1 in
	--never-ready) never_ready=--never-ready ;;
	--store) set=--store ;;
	--locale)
		set=--locale
		language=${2:-}
		[[ -n $language ]] || die "--locale needs a language of po/LINGUAS, or en"
		shift
		;;
	--lc-all)
		lc_all=${2:-}
		[[ -n $lc_all ]] || die "--lc-all needs a locale"
		shift
		;;
	*) die "unknown option $1" ;;
	esac
	shift
done
default=$repo/_demo/captures
if [[ $set == --locale ]]; then
	default=$repo/_locale-screenshots/$language
	weston_height=8000
	if [[ $language != en ]]; then
		grep -v '^#' "$repo/po/LINGUAS" | tr -s ' ' '\n' | grep -xF -- "$language" >/dev/null ||
			die "\"$language\" is not a language of po/LINGUAS (LOCALE=TAG)"
		[[ -n $lc_all ]] || locale=$("$repo/scripts/locale-of.sh" "$language")
	fi
	locale=${lc_all:-$locale}
elif [[ -n $lc_all ]]; then
	die "--lc-all needs --locale"
fi
readonly locale
# A relative output is the caller's; the default is the repository's.
out=$(realpath -m "${1:-$default}")

for tool in weston flatpak dbus-run-session; do
	command -v "$tool" >/dev/null || die "$tool is not installed"
done
flatpak info "$APP_ID" >/dev/null 2>&1 || die "$APP_ID is not installed: run make flatpak-install"

# The outer part starts the private session; the inner part runs inside it.
if [[ ${DEMO_CAPTURE_INNER:-0} != 1 ]]; then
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
	DEMO_CAPTURE_INNER=1 XDG_RUNTIME_DIR=$work/runtime \
		dbus-run-session --config-file="$work/session.conf" -- \
		"$0" ${set:+"$set"} ${language:+"$language"} ${lc_all:+--lc-all "$lc_all"} \
		${never_ready:+"$never_ready"} "$out"
	exit
fi

cd "$repo"
: "${XDG_RUNTIME_DIR:?XDG_RUNTIME_DIR must be set}"
: "${DBUS_SESSION_BUS_ADDRESS:?DBUS_SESSION_BUS_ADDRESS must be set}"

# The environment weston and the application start from: what flatpak run needs, nothing else.
base_env=(
	"HOME=$HOME"
	"PATH=$PATH"
	"XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
	"DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS"
)

mkdir -p "$out"
capture=$(mktemp -d "$out/.capture.XXXXXX")
weston_log=$XDG_RUNTIME_DIR/weston.log
weston_pid=
cleanup() {
	if [[ -n $weston_pid ]]; then
		kill "$weston_pid" 2>/dev/null || true
		wait "$weston_pid" 2>/dev/null || true
	fi
	rm -rf "$capture"
}
trap cleanup EXIT

# The translation of $1 in the catalog of $language; fails when it is missing or the English.
translation() {
	msgfmt --output-file=- "po/$language.po" | python3 -I -c '
import gettext, sys
text = gettext.GNUTranslations(sys.stdin.buffer).gettext(sys.argv[1])
if text == sys.argv[1]:
    sys.exit(1)
sys.stdout.buffer.write(text.encode())
' "$1" || die "po/$language.po does not translate \"$1\", which shows that the run is translated"
}

expected=()
if [[ -n $language && $language != en ]]; then
	for tool in msgfmt python3; do
		command -v "$tool" >/dev/null || die "$tool is not installed"
	done
	hardware=$(translation Hardware)
	all_cores=$(translation 'All Cores')
	expected=("--env=CAUTES_EXPECT_HARDWARE=$hardware" "--env=CAUTES_EXPECT_ALL_CORES=$all_cores")
fi

readonly SOCKET=cautes-demo-capture
env -i "${base_env[@]}" weston --no-config --backend=headless --renderer=pixman \
	--socket="$SOCKET" --width="$WESTON_WIDTH" --height="$weston_height" --scale=1 \
	--idle-time=0 >"$weston_log" 2>&1 &
weston_pid=$!
for ((try = 0; try < WESTON_TRIES; try++)); do
	[[ -S $XDG_RUNTIME_DIR/$SOCKET ]] && break
	kill -0 "$weston_pid" 2>/dev/null || {
		cat "$weston_log" >&2
		die "weston exited"
	}
	sleep 0.1
done
[[ -S $XDG_RUNTIME_DIR/$SOCKET ]] || {
	cat "$weston_log" >&2
	die "weston did not create its socket"
}

# Every variable the application reads is set or unset here, over anything the sandbox would pass
# on. An empty GTK_THEME is not the same as none: it drops the libadwaita and app stylesheets.
# flatpak itself needs a UTF-8 locale to take a label that is not ASCII.
log_level=cautes=debug
run_app() {
	env -i "${base_env[@]}" LC_ALL=C.UTF-8 WAYLAND_DISPLAY="$SOCKET" \
		timeout --kill-after=10 "$LIMIT" flatpak run --die-with-parent --no-documents-portal \
		--env=LC_ALL="$locale" --env=LANG="$locale" --unset-env=LANGUAGE "${expected[@]}" \
		--env=GSETTINGS_BACKEND=memory --env=GDK_BACKEND=wayland --env=GSK_RENDERER=cairo \
		--unset-env=GTK_THEME --unset-env=GDK_SCALE --unset-env=GDK_DPI_SCALE \
		--unset-env=GTK_DEBUG --env=ADW_DEBUG_HIGH_CONTRAST=0 --env=ADW_DEBUG_ACCENT_COLOR=blue \
		--nosocket=x11 --nosocket=fallback-x11 --nodevice=all --filesystem="$capture" \
		--env=RUST_LOG="$log_level" \
		"$APP_ID" "$@"
}

mapfile -t shots < <(run_app demo --list-shots ${set:+"$set"})
((${#shots[@]} > 0)) || die "the application lists no shot"
if [[ $set == --store ]]; then
	[[ -r $repo/$METAINFO ]] || die "cannot read $repo/$METAINFO"
	mapfile -t named < <(grep -oE 'data/screenshots/[a-z0-9-]+\.png' "$repo/$METAINFO" | sed 's|.*/||')
	[[ "${shots[*]}" == "${named[*]}" ]] ||
		die "the store shots (${shots[*]}) are not the metainfo's screenshots (${named[*]:-none}), in order"
fi

app_log=$XDG_RUNTIME_DIR/app.log
if ! run_app demo --capture "$capture" ${set:+"$set"} ${never_ready:+"$never_ready"} 2>&1 | tee "$app_log"; then
	failure=$(grep -o 'Capture: .*' "$app_log" | tail -n 1)
	die "the capture failed: ${failure:-see the log above}"
fi
[[ -z $never_ready ]] || die "the capture passed with --never-ready"

for shot in "${shots[@]}"; do
	[[ -f $capture/$shot ]] || die "the capture did not save $shot"
done

# What the commands print, each under its command line: their help and refusals, then the output that
# depends on the machine, on the demo's machines A, B and E. Every "run" here is refused before it
# starts anything.
commands() {
	local line log_level=off
	while read -r line; do
		printf '$ cautes %s\n' "$line"
		# shellcheck disable=SC2086 # the words of a command line written below
		run_app $line 2>&1 </dev/null || true
		printf '\n'
	done <<-EOF
		help
		run --help
		sensors --help
		hardware --help
		history --help
		report --help
		help help
		help nothing
		run
		run nothing
		run all-cores --nothing
		run all-cores --duration
		run all-cores --duration soon
		run all-cores --size huge
		run memory --memory-gib much
		run memory --cpus 0
		run cooling --rounds 2
		run core-by-core --skip-cores all
		run --sequence nothing
		history nothing
		history --json --serial-numbers
		hardware --json --serial-numbers
	EOF
	for machine in a b e; do
		printf 'Demo machine %s\n\n' "${machine^^}"
		run_app demo --cli --machine "$machine" 2>/dev/null ||
			die "the demo could not print the commands' output on machine $machine"
	done
}

if [[ $set == --locale ]]; then
	commands >"$capture/cli.txt"
	# A label the English run cuts off too is no fault of the translation. The place of a label, the
	# second column, is the same in every language. A page too wide is listed in any case.
	english=$repo/_locale-screenshots/en/cut.txt
	if [[ $language != en && -r $english ]]; then
		awk -F '\t' 'FILENAME == ARGV[1] { cut[$1 FS $2]; next }
			$2 == "too-wide" || !(($1 FS $2) in cut)' \
			"$english" "$capture/cut.txt" >"$capture/cut-here.txt"
		mv "$capture/cut-here.txt" "$capture/cut.txt"
	elif [[ $language != en ]]; then
		printf 'demo-capture: %s is missing (make locale-screenshots LOCALE=en), so cut.txt also lists what English cuts off\n' \
			"$english"
	fi
	mv -f "$capture/cli.txt" "$capture/cut.txt" "$capture/text.txt" "$out/"
fi
for shot in "${shots[@]}"; do
	mv -f "$capture/$shot" "$out/$shot"
done
if [[ $set == --locale ]]; then
	if grep -F $'\ttoo-wide\t' "$out/cut.txt"; then
		die "the pages above do not fit their window"
	fi
	if [[ -s $out/cut.txt ]]; then
		printf 'demo-capture: labels cut off, to look at (%s):\n' "$out/cut.txt"
		cat "$out/cut.txt"
	fi
fi
printf 'demo-capture: saved %d shots into %s\n' "${#shots[@]}" "$out"
