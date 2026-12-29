# Getting started

Cautes stress-tests the processor and the memory of a Linux machine, watches the machine while the
tests run, and gives a verdict at the end. This page covers installing it, running the first Quick
Check, reading the result and what changed for users of GST.

## Install

Cautes is distributed through Flathub as `com.leinardi.Cautes`:

```bash
flatpak install flathub com.leinardi.Cautes
flatpak run com.leinardi.Cautes
```

The Flatpak includes every test engine. Cautes runs on x86-64 and on 64-bit ARM (aarch64). To build
it yourself, see [Building from source](building.md).

The Flatpak brings the GNOME libraries Cautes needs. Only [running in the
background](#running-in-the-background) needs a desktop with a tray.

Cautes tests the processor, the memory and the cooling. It does not test the graphics card or the
drives.

## What Cautes can access

Cautes never asks for root and has no network access: nothing leaves your machine unless you share
it yourself. The Flatpak cannot read the files in your home folder. Cautes changes no firmware,
clock or voltage setting.

A shared result leaves out serial numbers and the host name unless you turn them on.

## The first Quick Check

The Quick Check answers one question: is anything broken in this machine? It is a built-in sequence
of two steps:

1. All Cores for 10 minutes: every logical CPU runs a computation whose answer is known.
2. One round of the Memory test over most of the free memory.

The whole check takes about 10 minutes plus one memory round. The card at the top of the Test view
shows the estimate for this machine, for example "About 12 min, then a plain answer."

Save your work first. A stress test makes the processor hot on purpose, and an unstable machine can
freeze or restart.

Cautes stops a run at the processor's own temperature limit, when a laptop switches to battery, and
when memory runs short. Some processors, many from AMD among them, report no limit. There Cautes
does not stop for heat until you set a temperature yourself: in Preferences, change **Stop At** to a
value from 50 to 110 °C. That also turns on **Stop Above a Temperature**. The switch alone is not
enough.

To start it, use **Start Quick Check** on that card, or press Ctrl+Return anywhere in the window.
The [tests](tests.md) page describes every test and the other sequences.

### Warnings before a start

Before any run starts, Cautes checks for conditions that may spoil the result. A test's setup page
lists those that apply under **Before You Start**. For other starts, such as a sequence's, a dialog
lists them and asks first. The test still starts if you choose **Start Anyway**, unless another test
is running.

| Warning | What it means |
| --- | --- |
| Power Saver mode is on | Clocks are held down, so the load is lighter than usual. |
| The laptop runs on battery | Laptops limit power on battery, so the result is not a fair one. |
| Something else is using the processor | Other programs used more than a quarter of all logical CPUs over the last 10 seconds. |
| Little memory is free | The memory test could cover only a small part of the memory. Shown only when the run includes a memory test. |
| A test is already running | Only one test or sequence runs at a time. Stop it first. |

## What the verdicts mean

Every run ends with one verdict.

| Verdict | Meaning |
| --- | --- |
| Passed | No errors in the time the run lasted. No test can prove that a machine is stable; this one found no error in the time it ran. |
| Failed | At least one error was found. A run that found an error is failed, whatever happens after it. |
| Stopped | You stopped the run before its end, without an error. It is not a pass: the test did not complete. |
| Aborted | The run ended for a reason that is not a hardware fault. The verdict names the reason, for example "Aborted: Temperature Limit". |
| Interrupted | The machine froze or restarted while the run was going on. For someone tuning a processor, a freeze is a result too. |

A run is aborted for one of these reasons:

| Reason | What happened |
| --- | --- |
| Temperature Limit | The processor reached the temperature limit in force: its own reported limit, or the one set in Preferences. |
| Switched to Battery | The laptop switched from mains to battery during the run. |
| Short of Memory | The system ran short of memory during the memory test, so the test gave its memory back. |
| Engine Not Started | A test engine could not be started. |
| Supervisor Failed | The process that supervises an engine failed. |
| Worker Did Not Exit | The memory worker reported its end but did not exit. |
| Nothing Verified | The test ran to its end, but its engine verified no result, so it proves nothing. |

The first three are safety stops, which protect the machine; the others mean the test could not go
on. When a run already had an error, a safety stop does not change its verdict: it stays Failed, and
the sentence says how it then ended.

Stopping a run asks first, because a stopped run is not a pass. Quitting Cautes during a run asks
too, and so does closing the window, unless [Cautes runs in the
background](#running-in-the-background): then the window hides and the run goes on.

When Cautes starts and finds that the last run never finished, the Test view shows the card "The
Last Test Did Not Finish" with where the run was and the last sensor values it logged. If that run
had already found an error, it counts as Failed rather than Interrupted.

The card also appears when Cautes itself was killed during a run. Cautes cannot tell this from a
freeze: in both cases it finds a log without an end.

The CPU map of a run colours each logical CPU by its state: Waiting, Running, Passed, Failed,
Skipped, Not yet tested, Not part of this test, Not selected, or **No errors before the stop**. The
last one marks a CPU that found no error but did not finish its share of the test, because the run
ended early or, in Core by Core, only some of its turns ran. It did not pass.

## When a run fails

Open the error in the result. A processor error names the logical CPU, its core, the time, and the
temperature and clock at that moment where the machine reports them. A memory error gives the
address and the bits that differed.

1. If the run has affected cores, choose **Retest Affected Cores…** to test only those again, with
   Core by Core.
2. If you changed the voltage, the clock or the memory profile, go back to the default settings and
   run the test again.
3. If it still fails, use **Share…** to copy the result for a forum or a support request.

An error reported by the kernel names no core: the kernel does not say which one it was.

## Where results go

- **History**: the History view lists every finished run with its date, duration, verdict and
  number of errors. Opening a run shows its full result: errors, graphs, events and the hardware it
  ran on. Preferences decide how long runs are kept (forever by default, or for a year, 3 months or
  a month) and can clear the history.
- **Sharing**: **Share…** on a result shows a text that reads well in a forum or a support request,
  with **Copy Text** and **Save as JSON…**. Serial numbers and the host name are left out unless you
  turn them on.
- **Retesting**: when a run found errors on some cores, **Retest Affected Cores…** opens Core by
  Core set up to test only those cores again.
- **Support report**: when Cautes misbehaves, **Save Support Report…** in the main menu saves one
  archive, `cautes-report-<date>.tar.gz`, to attach to an issue. It holds facts about this machine,
  its sensors and the diagnostic log, and optionally the last five runs. Serial numbers, the host
  name and the names you gave to sensors and sequences are left out, and Cautes checks every file
  for private values before saving.

## Sensors

The Sensors view lists the machine's temperatures, fans, voltages and power, with the minimum,
average and maximum since Cautes started or since you reset them. For each sensor you can:

- **pin** it, to graph it here and in the live view of a test;
- **rename** it, and the new name is used everywhere in Cautes;
- **hide** it, until you show it again with **Show Hidden Sensors** in the header bar.

**Reset Names, Hidden Sensors and Pins** in Preferences undoes all three.

A virtual machine usually has no sensors. The tests still run and still check every result, except
Cooling, which needs a processor temperature.

### Power is "Not measured"

Many machines have no power sensor that Cautes can read. If you know which current and voltage
sensors belong to the processor, choose them under **Derived Power** in Preferences. Cautes then
shows their product as power, marked "Derived". Check the value against what you expect: a wrong
pair still gives a number that looks plausible.

## Running in the background

Closing the window quits Cautes. During a run it asks first: a dialog offers to keep the window
open, keep testing in the background, or stop the test and close.

To keep Cautes in the tray instead, turn on "Run in the Background" in Preferences. Closing the
window then hides it, with or without a run. "Hide Cautes" in the tray menu does the same at any
time, whatever the switch says.

When the window hides during a run, the run goes on, the notification "Cautes Keeps Testing" says
so, and suspend and screen idle stay blocked. After the run Cautes stays in the tray, whose icon
shows the result.

Background running needs a desktop with a tray that allows it. Without a tray, closing the window
quits Cautes, and during a run the dialog offers only to keep the window open or to stop the test.
Cautes learns whether the desktop allows it when its window is about to hide. If it does not, an
idle Cautes quits; during a run the dialog comes back without the background choice, and the test
goes on until you decide. If you allow it later in the desktop's settings, the next close follows
that.

The tray icon shows the state of the run by its shape: idle, running, an error, passed, stopped,
aborted or interrupted. Its menu shows or hides the window, shows the run's progress and the hottest
processor temperature, stops a run, starts the Quick Check, Overnight, Undervolt Check, or All
Cores, Core by Core or Memory with their default options, and quits Cautes.

Cautes also sends notifications at the end of a run, at the first error and at a safety stop. Each
can be turned off in Preferences.

## Files, backup and removal

The Flatpak keeps its files in `~/.var/app/com.leinardi.Cautes/`:

| What | Where in that folder |
| --- | --- |
| Past runs | `data/cautes/runs/` |
| Your sequences | `config/cautes/sequences/` |
| Sensor names, pins, hidden sensors and derived power | `config/cautes/sensors.toml` |

To back them up, close Cautes and copy the folder.

With **Keep Runs** set to a year, 3 months or a month, Cautes deletes older runs when it starts. The
newest run of each test and each sequence always stays.

Uninstalling Cautes can leave this folder behind. The option `--delete-data` of [flatpak
uninstall](https://docs.flatpak.org/en/latest/flatpak-command-reference.html#flatpak-uninstall)
removes it too, with every result.

## Coming from GST

GST (GtkStressTesting) 0.7 is now Cautes, rewritten in Rust with GTK 4 and libadwaita. Its
application ID changed from `com.leinardi.gst` to `com.leinardi.Cautes`, and the Flatpak update
moves an installed GST to the new ID.

Flatpak moves GST's data folder along with it, but Cautes keeps nothing from GST 0.7: its settings
start from their defaults, and the old files are left unread. See
[Names](architecture.md#names) in the architecture.

Not kept from GST 0.7:

- the benchmarks;
- the check for updates.

New in Cautes:

- New tests on new engines. [Mlucas](https://github.com/primesearch/Mlucas) and OpenDCDiag load the
  processor, and Cautes's own memory test checks the memory. stress-ng is no longer used. OpenDCDiag
  runs only on x86-64.
- Cautes runs on 64-bit ARM (aarch64) as well as on x86-64.
- Fewer permissions: no network access and no commands run on the host.

## The name

Cautes is said /ˈkau̯.teːs/, "KOW-tayss". In Roman Mithraism Cautes is the torchbearer with the
raised, burning torch; in Latin *cautes* is a rocky crag, and *caute* means "carefully".
