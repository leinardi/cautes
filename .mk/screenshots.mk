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

ifndef MK_LOCAL_SCREENSHOTS_INCLUDED
MK_LOCAL_SCREENSHOTS_INCLUDED := 1

# Local snippet (NOT part of make-common): the pages in one language, and the metainfo screenshots, the store listing's shots of
# the demo's capture (src/demo/capture/manifest.rs, STORE) taken by the installed Devel Flatpak on
# a private headless weston (scripts/demo-capture.sh --store): wide, light, accent blue, C.UTF-8,
# without the Devel stripes. Needs weston and dbus-run-session on the host, next to the Flatpak
# prerequisites.

SCREENSHOTS_DIR ?= data/screenshots

.PHONY: screenshots
screenshots: flatpak-install ## Regenerate the metainfo screenshots into data/screenshots (needs weston)
	scripts/demo-capture.sh --store $(SCREENSHOTS_DIR)

# Every page, dialog and command in one language, to review its translation
# (scripts/demo-capture.sh --locale): LOCALE is a tag of po/LINGUAS, or en for the labels English cuts
# off itself; LC_ALL_OVERRIDE runs it under another locale of the language, such as de_DE, which is
# not UTF-8.
LOCALE ?=
LC_ALL_OVERRIDE ?=
LOCALE_SCREENSHOTS_DIR ?= _locale-screenshots

.PHONY: locale-screenshots
locale-screenshots: flatpak-install ## Capture every page and command in one language, LOCALE=it, into _locale-screenshots (needs weston)
	scripts/demo-capture.sh --locale "$(LOCALE)" $(if $(LC_ALL_OVERRIDE),--lc-all "$(LC_ALL_OVERRIDE)") \
	  "$(LOCALE_SCREENSHOTS_DIR)/$(LOCALE)"

# The promo video (scripts/promo/): the demo of the Meson build recorded on a private Xvfb, then
# rendered with its captions and music. PROMO_OPTIONS runs a part of it: "record main", "stills",
# "render".
PROMO_DIR ?= _promo
PROMO_OPTIONS ?=

.PHONY: promo-video
promo-video: meson-compile ## Record and render the promo video into _promo (needs Xvfb, ffmpeg and Python modules it names)
	scripts/promo/promo.py --build $(MESON_BUILD_DIR) --out $(PROMO_DIR) $(PROMO_OPTIONS)

# Apart from promo-video, as it makes the video public; it changes the README and the website's home
# page, and commits nothing.
.PHONY: promo-publish
promo-publish: ## Upload the rendered promo video to GitHub and link it in the README and the website (needs gh)
	scripts/promo/promo.py --out $(PROMO_DIR) publish

endif  # MK_LOCAL_SCREENSHOTS_INCLUDED
