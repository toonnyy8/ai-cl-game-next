#!/usr/bin/env bash
# The playtest Artifact's data/ folder (docs/bevy/BEVY_PORT.md §7.3): copies rs/duel-data/data's JSON (the 14 files the page reads; hud-font/
# stays in the wasm) into <dist>/data/. The page loads data/ when data/manifest.json is served beside index.html, so a data-only change is an
# upload of these files, no wasm rebuild. A release dist has no data/ (deploy-pages.sh publishes it as is): run this on a copy to publish.
#   tools/port/artifact-data.sh <dist>
exec "$(dirname "$0")/data-sync.sh" "$@"
