---
name: promo-video
description: >
  Regenerate, update or adapt the promo video of Cautes: the screen recording of the demo mode with
  captions, camera moves, cursor and music that `make promo-video` builds from `scripts/promo/`.
  Use when the user asks for the promo, trailer, showcase or demo video, wants it refreshed after an
  interface change or for a release, or wants a scene, caption, length, order, music or format
  changed (a shorter cut, a vertical or silent version, another language), even if they only say
  "the video". Not for the store screenshots, which are `make screenshots`.
---

# Promo video

`make promo-video` does everything and writes to `_promo/`; what each file of `scripts/promo/` holds
and what the host needs is in `docs/internal/release.md`, "Promo video". Read `storyboard.py` and
`takes.py` before changing anything: they are the video.

## Refresh it after the interface changed

1. Run `make promo-video`. Start it in the background or with a long timeout: it records in real
   time, one take after another, and then renders.
2. If a take stops, its message names the label it did not find and the labels that are there, or the
   toast that showed. Fix `takes.py`, then record that take alone:
   `make promo-video PROMO_OPTIONS="record main"`.
3. Check the result (below).

## Change it

| Change | Edit | Then |
| --- | --- | --- |
| A caption, the camera, a card | `storyboard.py` | `stills`, then `render` |
| The order of scenes | `storyboard.py` | `render`; within a take, also `takes.py` and `record` |
| The length of a scene | `storyboard.py` | `record` its take if it grew, then `render` |
| What the pointer does, a new scene | `takes.py`, `storyboard.py` | `record` the take, `stills`, `render` |
| The music | `music.py` | `render` |
| The look, the frame size | `render.py` | `stills`, then `render` |

Pass each command as `PROMO_OPTIONS`. `stills 27.3 34` renders the frames at those seconds of the
video, which is much quicker than a render.

- **A new scene** is a `Scene` in the storyboard and a `rig.scene("name")` in its take. Find the demo
  state and machine that show the feature in `src/demo/mod.rs` (`STATE_TITLES`, `View`, `Machine`),
  and what can be injected into a run in `src/demo/simulate.rs`. If no state shows it, add one to the
  demo rather than faking it in the render.
- **A scene's length** is a multiple of the beat (0.6 s), so that scenes change with the music. Keep
  one idea to a scene, about 5 to 8 s, and the whole video under two minutes.
- **A shorter cut or another format** is another selection of scenes or other frame constants in the
  render, from the same takes. Add it as an option of `promo.py`, so that both versions can be made
  again, and keep every scene in `SCENES`: a take stops at a scene that is not there.
- **Another language** needs translated captions in the storyboard, the labels of that language in
  the takes, which find widgets by their text, and its locale as `LANG` in `rig.py`. The application
  reads its translations from the Meson prefix only (`/usr/local` unless the build was set up with
  another), so run `make meson-install` first.

## Traps

- Look a label up only once its page has finished sliding in, about a second after the click: earlier,
  the place is that of the animation and the click lands next to it, without an error.
- Machine A has no temperature per core: "Temperature" on the map answers with a toast.
- Do not open the primary menu: a development build shows its "Demo" section there.
- A zoom over about 1.1 cuts the cards of the run view off at the sides. Use more only to point at
  something.
- The takes are recorded in real time. Nothing heavy should run next to them, or the motion stutters.

## What the video may say

- Every caption has to be true of the application as it is released. Check it against `docs/tests.md`,
  `docs/getting-started.md` and the interface, not against the older caption.
- No test proves that a machine is stable (README, metainfo). Never say or imply that one does.
- Keep the time-lapse label on the scenes that are sped up, with the speed the take sets, and the line
  on the last card that says that the runs are simulated.
- The video opens on the finished card with the icon, the name and the tagline, and no fade or
  build-up: many sites show the first frame as the preview. Keep it so in every cut and format.
- The recordings of the demo are cleared for publication. Show no other machine's data.

## Check it

1. Look at `_promo/contact-sheet.png`: every caption with the right content under it, no toast, no
   dialog left open, nothing important cut off.
2. Look at the first frame, `PROMO_OPTIONS="stills 0"`: the whole opening card.
3. Render `stills` at the moments a scene is about, such as the red cell of an error, and look at them
   at full size.
4. Say what was not checked: stills do not show the motion, and the music can be measured but not
   heard. Ask the user to watch it once with the sound on.

## Publish it

The README and the website's home page show the video as an attachment on GitHub, the only kind a
README gets a player for. Uploading makes it public, so do it only when the user asks:

1. `make promo-publish` uploads `_promo/cautes-promo-web.mp4` with the login of `gh`, writes the new
   address into `README.md` and `docs/index.md`, and the first frame into
   `docs/assets/promo-poster.jpg`. It commits nothing.
2. Put the address on a line of its own in the description of the pull request. Until it is posted
   somewhere, GitHub answers visitors with a 404.
3. Before the merge, check that it is public: `curl -sSL -o /dev/null -w '%{http_code}' ADDRESS`,
   which sends no login, has to print 200.

Any other site is the user's: give them the paths.
