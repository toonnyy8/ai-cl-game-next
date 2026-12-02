#!/usr/bin/env bash
# Bevy port M6 Task 2 (M6-R4, M6-R8): the Lisp-less tree's check, Task 9's entry gate. A temp worktree of HEAD (committed work
# only), M6-R8's list deleted from it (duel/ engine/ vendor/ tests/ but tests/scripts/, the Lisp tools, the key generators, the
# lisp-wasm-game skill), then the workspace tests (with ORACLE), clippy (native, wasm32, the probe features), the release page, page-smoke
# and page-log-check. Exit 0 = rs/ builds, tests and ships the page with nothing of the Lisp in the tree.
#   tools/port/lispless-check.sh DIST_NAME     e.g. rs-m6: the page goes to this tree's dist/DIST_NAME, the logs to build/lispless-DIST_NAME/
# The temp tree's build/oracle links to the key ($ORACLE, else this tree's build/oracle) and its rs/target to this tree's rs/target
# (TARGET=DIR for another; shared read-write: the registry's crates are built once, the workspace's own are keyed by their path).
# page-smoke's row 1 (the wall clock) can fail under load: rerun it alone (ROWS=1 tools/port/page-smoke.sh dist/DIST_NAME).
set -uo pipefail
name=${1:?usage: lispless-check.sh DIST_NAME}
root=$(cd "$(dirname "$0")/../.." && pwd)
oracle=$(realpath -e "${ORACLE:-$root/build/oracle}") || { echo "lispless-check: no key at ${ORACLE:-$root/build/oracle}" >&2; exit 2; }
target=$(realpath -m "${TARGET:-$root/rs/target}"); dist=$root/dist/$name; logs=$root/build/lispless-$name
mkdir -p "$target" "$logs"; D=$(mktemp -d -t lispless.XXXXXX)
cleanup() { rm -f "${D:?}/tree/build/oracle" "${D:?}/tree/rs/target"; git -C "$root" worktree remove --force "${D:?}/tree" 2> /dev/null; rm -rf "${D:?}"; git -C "$root" worktree prune; }
trap cleanup EXIT
git -C "$root" worktree add -q --detach "$D/tree" HEAD || exit 2
cd "$D/tree" || exit 2
echo "lispless-check: HEAD $(git rev-parse --short HEAD) in $D/tree; key $oracle; target $target; logs $logs"

# M6-R8: what leaves main with the Lisp. Every entry must exist before (a stale or misspelled one fails loudly) and be gone after.
gone=(build.sh compile_flags.txt vendor duel engine skills/lisp-wasm-game .claude/skills/lisp-wasm-game
  tools/{build.lisp,pkgcheck.sh,pkgcheck.lisp,unit-forms.lisp,sp-cost-table.lisp,simgate.py,simlib.py,simgate}
  tools/{aieval.py,matchup-eval.py,combo-trial.py,setup-cloud-env.sh,glyph-bake.py,sdf-bake.py}
  tools/strategy-*.py tools/teach-*.py tools/mc-*.py tools/vendor-*.sh
  tools/port/{oracle,extract,capture,cl-vectors.lisp,sim-bench.lisp,musl-hash.c,m0a-perf.py})
for p in "${gone[@]}"; do [ -e "$p" ] || [ -L "$p" ] || { echo "lispless-check: M6-R8 entry missing before delete: $p" >&2; exit 2; }; done
rm -rf -- "${gone[@]}"
find tests -mindepth 1 -maxdepth 1 ! -name scripts -exec rm -rf {} +
for p in "${gone[@]}"; do [ -e "$p" ] || [ -L "$p" ] && { echo "lispless-check: still present after delete: $p" >&2; exit 2; }; done
[ "$(ls -A tests)" = scripts ] || { echo "lispless-check: tests/ holds more than scripts/: $(ls -A tests)" >&2; exit 2; }
echo "  deleted: $(git ls-files -d | wc -l) tracked files; left in tests/: $(ls tests)"
mkdir -p build && ln -s "$oracle" build/oracle && ln -s "$target" rs/target

fails=0
step() { local n=$1; shift; "$@" > "$logs/$n.log" 2>&1; e=$?
  if [ $e = 0 ]; then echo "PASS $n"; else echo "FAIL $n (exit $e, $logs/$n.log)"; fails=$((fails + 1)); fi; }
export ORACLE=$oracle
step test bash -c 'cd rs && cargo test --workspace --release --no-fail-fast'
grep -E '^test result:' "$logs/test.log" | awk '{p += $4; f += $6; i += $8} END {print "  tests: " p + 0 " passed, " f + 0 " failed, " i + 0 " ignored"}'
step clippy-native bash -c 'cd rs && cargo clippy --workspace --all-targets --release -- -D warnings'
step clippy-wasm32 bash -c 'cd rs && cargo clippy --workspace --release --target wasm32-unknown-unknown -- -D warnings'
step clippy-features bash -c 'cd rs && cargo clippy --workspace --all-targets --release --features duel-look/frame-timing,duel-tools/frame-timing,duel-app/pass-probe -- -D warnings'
step build-web tools/port/build-web.sh duel-app "$dist" release
[ $e = 0 ] || { echo "FAIL page-smoke, page-log-check: not run (no page)"; echo "lispless-check: $((fails + 2)) step(s) failed"; exit 1; }
step page-smoke tools/port/page-smoke.sh "$dist"
echo "  page-smoke: $(grep -c '^PASS ' "$logs/page-smoke.log") rows PASS, $(grep -c '^FAIL ' "$logs/page-smoke.log") FAIL"
step page-log-check tools/port/page-log-check.sh "$dist"
echo "  page-log-check: $(grep -c '^PASS ' "$logs/page-log-check.log") rows PASS, $(grep -c '^FAIL ' "$logs/page-log-check.log") FAIL"
[ $fails = 0 ] && echo "lispless-check: the Lisp-less tree passes ($dist)" || echo "lispless-check: $fails step(s) failed"
exit $((fails > 0))
