#!/usr/bin/env python3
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

"""The reference classifier of the fault-injection campaign (docs/architecture.md, "The harness").

Reads what `cautes harness trial` printed and judges the trial from its raw evidence alone, the
report lines with the time each was read and the guard's terminal outcome, by an explicit rule
written apart from the supervisor's code, which it never imports or mirrors:

  fail   a `wrong` or `halted` radix-set line, or exit 1 or 4 (by the engine itself, under a load
         pattern whose guard failed a switch)
  crash  a signal the guard was not asked for (the engine's own end by a signal)
  guard_failed
         under a load pattern, an end the engine did not make itself, with a switch its guard
         could not confirm (`switch_failed`)
  hang   a kill the dwell did not request, after a gap longer than the bound: before the first
         line, between two lines, or from the last line to the end; under a load pattern the
         scheduled idle windows are taken out of each gap, each counted once
  pass   verified lines (a radix set `passed`, or rejected for `roundoff` with a residue that
         agreed with a reference or with the other radix sets) and an end the dwell requested
  other  exit 2 by the engine itself with no verified line: nothing could be run
  other ends follow the termination table of the engine drivers: an exit by the engine itself
  (0 included) is a crash; anything else, `other`

A kill by the watchdog is judged by the timestamps, not by the kill itself.

Usage: classify.py <trial output>    prints REFERENCE<TAB>outcome<TAB>reason
"""

import json
import sys


def seconds(value):
    """A duration as serde writes it: {"secs": s, "nanos": n}."""
    return value["secs"] + value["nanos"] / 1e9


def idle_until(pattern, at):
    """The scheduled idle from the pattern's epoch to `at`: whole cycles, then the part of an idle
    window that has begun."""
    load, idle = seconds(pattern["load"]), seconds(pattern["idle"])
    since = max(0.0, at - seconds(pattern["epoch"]))
    cycles, into = divmod(since, load + idle)
    return cycles * idle + max(0.0, into - load)


def classify(lines):
    started_at, bound, end, end_at, pattern = None, None, None, None, None
    requests, reports = [], []
    for raw in lines:
        record = json.loads(raw)
        evidence = record.get("evidence")
        if evidence is None:
            continue
        (kind, body), = evidence.items()
        if kind == "started":
            started_at, bound = seconds(body["at"]), seconds(body["bound"])
            pattern = body.get("pattern")
        elif kind == "report":
            reports.append((seconds(body["at"]), body["text"]))
        elif kind == "asked":
            requests.append(body["why"])
        elif kind == "ended":
            end, end_at = body["end"], seconds(body["at"])
    if end is None:
        return "other", "no terminal outcome"
    if not isinstance(end, dict):  # "not_started" or "guard_failed"
        return "other", f"the guard said {end}"

    # Whole lines, each at the time of the read that completed it.
    stamped, pending = [], ""
    for at, text in reports:
        pending += text
        *complete, pending = pending.split("\n")
        stamped.extend((at, line) for line in complete if line.strip())
    statuses, verified = [], 0
    for _, line in stamped:
        try:
            value = json.loads(line)
        except ValueError:
            continue
        if isinstance(value, dict) and value.get("type") == "radix_set":
            status = value.get("status")
            statuses.append(status)
            checked = value.get("check") in ("reference", "consensus")
            checked = checked and value.get("agreed") is True
            verified += status == "passed" or (status == "roundoff" and checked)

    (how, detail), = end.items()
    code = detail.get("code") if how == "exited" else None
    signal = detail.get("signal") if how == "signalled" else None
    by = detail["by"]
    switch_failed = detail.get("switch_failed", False)

    failed = statuses.count("wrong") + statuses.count("halted")
    if failed or (code in (1, 4) and (by == "engine" or not switch_failed)):
        return "fail", f"failed lines {failed}, exit {code}"
    if signal is not None and by == "engine":
        return "crash", f"signal {signal}, nobody asked"
    if switch_failed and by != "engine":
        return "guard_failed", f"{how} {detail}: a switch the guard could not confirm"
    times = ([started_at] if started_at is not None else []) + [at for at, _ in stamped] + [end_at]

    def active(earlier, later):
        if pattern is None:
            return later - earlier
        return later - earlier - (idle_until(pattern, later) - idle_until(pattern, earlier))

    gap = max((active(earlier, later) for earlier, later in zip(times, times[1:])), default=0.0)
    if by == "kill" and "scheduled" not in requests and bound is not None and gap > bound:
        return "hang", f"a gap of {gap:.1f} s over the bound of {bound:.0f} s, then a kill"
    if code == 2 and by == "engine" and not verified:
        return "other", "exit 2 by the engine itself: nothing could be run"
    if verified and "scheduled" in requests and by in ("term", "kill"):
        return "pass", f"{verified} verified lines, ended by the dwell"
    if by == "engine":
        return "crash", f"exit {code} by the engine itself, unexpected"
    return "other", f"{how} {detail}, requests {requests}, {verified} verified lines"


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: classify.py <trial output>")
    with open(sys.argv[1], encoding="utf-8") as handle:
        outcome, reason = classify(handle.read().splitlines())
    print(f"REFERENCE\t{outcome}\t{reason}")


if __name__ == "__main__":
    main()
