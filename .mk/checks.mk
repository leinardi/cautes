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
ifndef MK_LOCAL_CHECKS_INCLUDED
MK_LOCAL_CHECKS_INCLUDED := 1

# Local snippet (NOT part of make-common): the checks and measurements only Cautes has, on the builds
# of make-common's meson.mk and flatpak.mk, whose variables (MESON_BUILD_DIR, FLATPAK_BUNDLE,
# FLATPAK_STABLE_ID) they use.

# The demo's actions on the real window of the Meson build (scripts/demo-check.sh).
.PHONY: demo-check
demo-check: meson-compile ## Run the demo's check on the real window, on a private headless weston
	scripts/demo-check.sh $(MESON_BUILD_DIR)

# The launch smoke test of the bundle just built (scripts/smoke-test.sh): a fresh user installation,
# a headless weston, the window mapped, app.quit, exit status 0.
.PHONY: smoke-test
smoke-test: flatpak-bundle ## Launch the Devel bundle on a headless weston, wait for the window, quit it (exit 0)
	scripts/smoke-test.sh $(FLATPAK_BUNDLE)

# The demo's capture with the installed Devel Flatpak (scripts/demo-capture.sh): every shot of the
# manifest on a private headless weston, into _demo/captures/.
DEMO_CAPTURE_DIR ?= _demo/captures

.PHONY: demo-capture
demo-capture: flatpak-install ## Capture the demo's shots with the installed Devel Flatpak into _demo/captures (needs weston)
	scripts/demo-capture.sh $(DEMO_CAPTURE_DIR)

# Every test kind through the harness of the bundle just built (scripts/harness-check.sh): a fresh
# user installation, each kind for HARNESS_SECONDS, its record replayed to the same verdict.
HARNESS_SECONDS ?= 20

.PHONY: harness-check
harness-check: flatpak-bundle ## Run every test kind through the Devel bundle's harness and replay each record
	scripts/harness-check.sh $(FLATPAK_BUNDLE) $(HARNESS_SECONDS)

# Every radix set of every FFT length Cautes runs, on the bundle's Mlucas build (scripts/radix-sweep.sh):
# a sweep and a two-pass loop per length; RADIX_SWEEP_OPTIONS=--coverage adds All Cores at sizes
# Medium and Large for two rotations each. The logs and the summary go to RADIX_SWEEP_DIR.
RADIX_SWEEP_BUILD ?= $(if $(filter aarch64,$(shell uname -m)),asimd,avx2)
RADIX_SWEEP_DIR ?= _radix-sweep
RADIX_SWEEP_OPTIONS ?=

.PHONY: radix-sweep
radix-sweep: flatpak-bundle ## Run every Mlucas radix set of every FFT length Cautes uses on the Devel bundle
	scripts/radix-sweep.sh $(FLATPAK_BUNDLE) $(RADIX_SWEEP_BUILD) $(RADIX_SWEEP_DIR) $(RADIX_SWEEP_OPTIONS)

# The fault-injection campaign of spike 5 through the supervisor (scripts/campaign/): first the
# comparison proved on the fake engine built from this tree, then the trials on the bundle just
# built, each judged by the supervisor and by the reference classifier, which must agree.
.PHONY: campaign-prove
campaign-prove: ## Prove the campaign's comparison on the fake engine through cautes harness trial
	scripts/campaign/prove.sh

.PHONY: campaign
campaign: flatpak-bundle campaign-prove ## Run the fault-injection campaign through the Devel bundle's trial mode
	scripts/campaign/campaign.sh $(FLATPAK_BUNDLE)

# What flatpak-build-stable runs on the stable build once it is made, with its directory as the last
# argument: the binaries, the engines of this architecture and their licences are in its /app.
FLATPAK_ARCH ?= $(shell uname -m)
FLATPAK_STABLE_CHECK = scripts/check-flatpak-app.sh $(FLATPAK_STABLE_ID) $(FLATPAK_ARCH)

# The translations of the stable build as Flathub ships them, in an extension of their own
# (scripts/check-stable-locales.sh): the build of flatpak-build-stable exported to a repository and
# installed from there.
FLATPAK_STABLE_REPO ?= $(FLATPAK_DIR)/stable-repo

.PHONY: stable-locale-check
stable-locale-check: ## Check the translations of the stable build, installed from a repository (after flatpak-build-stable)
	@test -d $(FLATPAK_STABLE_BUILD) || { echo "$(FLATPAK_STABLE_BUILD) does not exist; run make flatpak-build-stable first" >&2; exit 1; }
	$(FLATPAK_BUILDER) --export-only --disable-rofiles-fuse --state-dir=$(FLATPAK_STABLE_STATE) \
	    --repo=$(FLATPAK_STABLE_REPO) $(FLATPAK_STABLE_BUILD) $(FLATPAK_STABLE_MANIFEST)
	scripts/check-stable-locales.sh $(FLATPAK_STABLE_REPO)

endif  # MK_LOCAL_CHECKS_INCLUDED
