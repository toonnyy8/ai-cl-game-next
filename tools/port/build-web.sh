#!/usr/bin/env bash
# Bevy port: a crate of rs/ as a page (index.html + index.js + index.wasm, the Artifact publish flow's files, + index.gzip.wasm).
#   tools/port/build-web.sh <crate> <out_dir> [release|web-dev]     e.g. tools/port/build-web.sh duel-app dist/rs-blank
# release (default): the measured page's settings, then wasm-opt -Oz; web-dev: rs/Cargo.toml's fast profile, no wasm-opt, and data/
# (a link to rs/duel-data/data) for `?data=dev`.
# The page shell is rs/<crate>/web/index.html; for duel-app, the page files beside it in rs/duel-app/web/ ship with it (head.html
# spliced into its <!--@HEAD@--> line, sw.js filled), as build.sh shipped duel/web's for the frozen page (copied here: M6-R4). Needs wasm-bindgen-cli at rs/Cargo.lock's wasm-bindgen version (~/.cargo/bin)
# and binaryen's wasm-opt for release (emsdk's, or WASM_OPT). (From M0a's spike, docs/bevy/M0A_SPEED.md.)
set -euo pipefail
crate=${1:?crate}; out_arg=${2:?out_dir}; profile=${3:-release}
case $profile in release | web-dev) ;; *) echo "profile must be release or web-dev" >&2; exit 2 ;; esac
root=$(cd "$(dirname "$0")/../.." && pwd); out=$(realpath -m "$out_arg")
WASM_OPT=${WASM_OPT:-$(command -v wasm-opt || echo /media/8tsp/projects/emsdk/upstream/bin/wasm-opt)}
PATH="$HOME/.cargo/bin:$PATH"
cd "$root/rs"
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' cargo build -p "$crate" --profile "$profile" --target wasm32-unknown-unknown
rm -rf "${out:?}"; mkdir -p "$out"
wasm-bindgen --target web --no-typescript --out-name index --out-dir "$out" "target/wasm32-unknown-unknown/$profile/$crate.wasm"
mv "$out/index_bg.wasm" "$out/index.wasm"
if [ "$profile" = release ]; then
  "$WASM_OPT" -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    --enable-reference-types --enable-multivalue "$out/index.wasm" -o "$out/index.wasm"
fi
web=""; [ "$crate" = duel-app ] && web=$root/rs/duel-app/web   # SOUL DUEL's page files (the frozen page's, shipped unchanged: M3B_NOTES §8)
headf=/dev/null; [ -n "$web" ] && headf=$web/head.html
sed -e "/<!--@HEAD@-->/{r $headf" -e "d}" "$root/rs/$crate/web/index.html" > "$out/index.html"   # (build.sh's splice of head.html)
gzip -9 -c -n "$out/index.wasm" > "$out/index.gzip.wasm"   # gzip bytes under a served name: what the Artifact page loads (binary files stop at 15 MB, .gz is not served)
if [ -n "$web" ]; then
  # build.sh's: every page file but head.html next to index.html, then sw.js's precache list (every file served but sw.js) and its
  # version (a hash of the build and the page files), after the gzip so index.gzip.wasm is cached too. One difference (the lead's
  # ruling, M3B_NOTES §8): index.wasm is left out of the list, since index.gzip.wasm ships beside it and the page loads that; the Artifact
  # cannot carry the 39 MB index.wasm, and one missing file makes cache.addAll reject (the app would never install)
  for f in "$web"/*; do case $(basename "$f") in head.html | index.html) ;; *) cp "$f" "$out/" ;; esac; done
  sed -i "s|@FILES@|[$(cd "$out" && printf "'./'"; for f in *; do [ -f "$f" ] && [ "$f" != sw.js ] && [ "$f" != index.wasm ] && printf ",'%s'" "$f"; done)]|" "$out/sw.js"
  sed -i "s/@VERSION@/$(cat "$out"/index.html "$out"/index.js "$out"/index.wasm "$web"/* | sha1sum | cut -c1-12)/" "$out/sw.js"
fi
# web-dev: data/ -> the repo's data, for the page's `?data=dev` (an edited JSON is a reload; tools/port/data-sync.sh makes it a copy;
# docs/bevy/BEVY_PORT.md §7.3). A directory, so sw.js's list above skips it; a release dist has none.
[ "$profile" = web-dev ] && [ "$crate" = duel-app ] && ln -s "$root/rs/duel-data/data" "$out/data"
ls -l "$out"
