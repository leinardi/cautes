---
title: Home
template: home.html
hide: [navigation, toc]
home:
  text: Is anything broken in your machine?
  tagline: Stress-test the processor and the memory of a Linux machine, watch it while the tests run, and get a verdict.
  logo: https://raw.githubusercontent.com/leinardi/cautes/main/data/icons/com.leinardi.Cautes.svg
  actions:
    - { text: Get it on Flathub, link: https://flathub.org/apps/com.leinardi.Cautes, primary: true }
    - { text: Getting started, link: getting-started/ }
    - { text: GitHub, link: https://github.com/leinardi/cautes }
---

<div class="rdt-showcase" markdown>

<!-- make promo-publish replaces the address and the poster. -->
<video controls playsinline preload="none" width="1920" height="1080" poster="assets/promo-poster.jpg"
  aria-label="Cautes in a minute and a half: a test, its verdict, and the other views"
  src="https://github.com/user-attachments/assets/0afafd6b-419e-4ea4-bc33-d6ffe8d3ec8a"></video>

</div>

<div class="rdt-install" markdown>

```bash
flatpak install flathub com.leinardi.Cautes
flatpak run com.leinardi.Cautes
```

</div>

## See which core failed, not just that one did

Cautes checks every result while your processor works at full load. A core that gets one wrong is
marked on the map, with the heat and the clock beside it.

<div class="rdt-gallery" markdown>

![A run with two errors: two logical CPUs are red on the map of the cores](https://raw.githubusercontent.com/leinardi/cautes/main/data/screenshots/errors.png)
Two cores failed: they turn red, and the test goes on to find the rest.

![Graphs of the temperature and the clock over a whole run](https://raw.githubusercontent.com/leinardi/cautes/main/data/screenshots/passed.png)
Temperature and clock over the whole run, on one page.

![The map of a workstation with 128 logical CPUs during a run](https://raw.githubusercontent.com/leinardi/cautes/main/data/screenshots/cpu-map.png)
From a laptop to 128 logical CPUs: every one on the map.

</div>

## Pick the question, not the settings

| You want to know | Run | It takes |
| --- | --- | --- |
| Is anything broken? | Quick Check | 10 minutes and one memory round |
| Does my undervolt hold? | Undervolt Check | 2 hours, and 3 minutes per core |
| Is my memory sound? | Memory | 4 rounds |
| What holds my processor back: heat, power or clock? | Cooling | Until temperatures settle, at most 45 minutes |
| Does it hold up for hours? | Overnight | 2 hours, 6 minutes per core and 4 memory rounds |

[The tests](tests.md) describes each one and its options.

## Push it hard, with the brakes on

- **It knows when to stop.** At the processor's own temperature limit, when a laptop switches to
  battery, or when memory runs short. Some processors, many from AMD among them, report no limit:
  turn on the stop in Preferences first.
- **It keeps to itself.** No administrator rights and no network access.
- **A freeze is a result too.** Start Cautes again and it shows where the test was.

## More than a stress test

<div class="grid cards" markdown>

- :lucide-list-ordered:{ .lg }

    **Sequences**

    Chain tests into one run, each with its own options. Repeat it up to 50 times, and choose what
    happens when a step fails.

- :lucide-thermometer:{ .lg }

    **Sensors, Hardware and History**

    Follow every sensor live, look up your processor and memory modules, and open any past run with
    its errors and graphs.

- :lucide-panel-top:{ .lg }

    **Can run in the background**

    Close the window and let the test go on. The tray icon shows its state, and a notification
    brings the verdict.

- :lucide-terminal:{ .lg }

    **Command line**

    Run the same tests from a terminal or a script. The exit status tells a pass from a failure, and
    JSON output is built in.

</div>

Coming from GST? It is now Cautes. [See what changed](getting-started.md#coming-from-gst).
