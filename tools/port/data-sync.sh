#!/usr/bin/env bash
# The page's `?data=dev` files (docs/bevy/BEVY_PORT.md §7.3): <dist>/data/ becomes a copy of rs/duel-data/data's JSON, again (a web-dev
# dist's data/ is a link to the repo's: this detaches it, so an edit there leaves the repo alone; rerun it to start over from the repo).
#   tools/port/data-sync.sh <dist>      then edit <dist>/data/*.json and reload the page with ?data=dev
set -euo pipefail
dist=${1:?dist}
[ -f "$dist/index.html" ] || { echo "data-sync: $dist has no index.html" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
rm -rf "${dist:?}/data"   # (a link: only the link goes)
mkdir "$dist/data"
cp "$root"/rs/duel-data/data/*.json "$dist/data/"
ls "$dist/data"
