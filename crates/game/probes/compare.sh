#!/usr/bin/env bash
# Runs every probe invocation in run-list.txt at two commits and says which outputs differ,
# lines holding a run's own timing ("real s", "on this machine") aside.
#
#     crates/game/probes/compare.sh [-j slots] [-o dir] [-l list] [-t seconds] base head
#
# Each side is checked out in a worktree of its own under the output directory (default
# target-probes/ at the repository root), and the examples the list names are built there with
# `cargo build --release -p game`; each probe runs from its side's worktree, so it reads that side's packs and
# defaults. Both sides' runs share one pool of `slots` (default: the machine's performance
# cores), the two sides of an invocation next to each other, longest first by this
# directory's last run, or by the list's own order before there is one. A run is stopped
# after `-t` seconds (default 2400).
#
# It writes out-base/ and out-head/, one .txt per invocation, log.txt (side, seconds, exit
# status and invocation for each run), times.txt (the order the next run starts in) and
# changed.txt, and prints a summary. Timing probes print figures that differ between any two
# runs, so they are listed apart, to be read by eye. Exits 0 when no output differs and no
# run failed, 1 otherwise.
#
# Output is evidence about the engine, never about cities.

set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
slots=$(sysctl -n hw.perflevel0.logicalcpu 2>/dev/null || getconf _NPROCESSORS_ONLN)
out=$root/target-probes
list=$here/run-list.txt
alarm=2400
# Probes whose output is a timing: never the same twice.
timing=" scale laying-probe "

usage() { sed -n '5p' "$0" | sed 's/^# *//' >&2; }
while getopts j:o:l:t: opt; do
  case $opt in
    j) slots=$OPTARG ;;
    o) out=$OPTARG ;;
    l) list=$OPTARG ;;
    t) alarm=$OPTARG ;;
    *) usage; exit 2 ;;
  esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || { usage; exit 2; }
base=$(git -C "$root" rev-parse --verify "$1^{commit}")
head=$(git -C "$root" rev-parse --verify "$2^{commit}")
mkdir -p "$out"
out=$(cd "$out" && pwd)
started=$(date +%s)

# The invocations, each with the seconds it took last time; those not yet timed go first.
invocations() { grep -v -e '^#' -e '^[[:space:]]*$' "$list" | awk '{$1 = $1; print}'; }
order() {
  invocations | awk -v times="$out/times.txt" '
    BEGIN { FS = "\t"; while ((getline l < times) > 0) { split(l, f, "\t"); t[f[2]] = f[1] } }
    { print (($0 in t) ? t[$0] : 999999999) "\t" NR "\t" $0 }' | sort -t "$(printf '\t')" -k1,1nr -k2,2n | cut -f3
}
examples=$(invocations | awk '{print "--example " $1}' | sort -u)

for side in base head; do
  rev=$base
  [ $side = head ] && rev=$head
  wt=$out/wt-$side
  if [ -d "$wt" ]; then
    git -C "$wt" checkout -q --detach "$rev"
  else
    git -C "$root" worktree add -q --detach "$wt" "$rev"
  fi
  echo "building $side at $(git -C "$wt" log -1 --format='%h %s' | cut -c1-80)"
  # shellcheck disable=SC2086
  (cd "$wt" && CARGO_TARGET_DIR=$out/target-$side cargo build -q --release -p game $examples)
  rm -rf "$out/out-$side"
  mkdir -p "$out/out-$side"
done
built=$(date +%s)

job() {
  local tab=$'\t'
  local side=${1%%"$tab"*} inv=${1#*"$tab"}
  local file
  file=$(printf '%s' "$inv" | tr ' /.' '___')
  set -- $inv
  local name=$1
  shift
  local t0 rc
  t0=$(date +%s)
  rc=0
  (cd "$OUT/wt-$side" && exec perl -e 'alarm shift; exec @ARGV or die "$ARGV[0]: $!\n"' "$ALARM" \
    "$OUT/target-$side/release/examples/$name" "$@") > "$OUT/out-$side/$file.txt" 2>&1 < /dev/null || rc=$?
  printf '%s\t%s\t%s\t%s\n' "$side" $(($(date +%s) - t0)) "$rc" "$inv"
}
export -f job
export OUT=$out ALARM=$alarm

echo "running $(invocations | wc -l | tr -d ' ') invocations on each side, $slots at a time"
order | awk '{ print "base\t" $0; print "head\t" $0 }' \
  | tr '\n' '\0' | xargs -0 -P "$slots" -n 1 bash -c 'job "$1"' _ > "$out/log.txt"

# The base side's seconds order the next run.
awk -F '\t' '$1 == "base" { print $2 "\t" $4 }' "$out/log.txt" > "$out/times.txt"

filtered() { grep -v -e 'real s' -e 'on this machine' "$1" || true; }
changed=() timed=() failed=()
: > "$out/changed.txt"
while IFS= read -r inv; do
  file=$(printf '%s' "$inv" | tr ' /.' '___').txt
  rcs=$(awk -F '\t' -v inv="$inv" '$4 == inv && $3 != 0 { print $1 "=" $3 }' "$out/log.txt" | tr '\n' ' ')
  [ -n "$rcs" ] && failed+=("$inv ($rcs)")
  case $timing in *" ${inv%% *} "*) timed+=("$inv"); continue ;; esac
  if ! cmp -s <(filtered "$out/out-base/$file") <(filtered "$out/out-head/$file"); then
    changed+=("$inv")
  fi
done < <(invocations)
[ ${#changed[@]} -eq 0 ] || printf '%s\n' "${changed[@]}" > "$out/changed.txt"

echo "built in $((built - started)) s, ran in $(($(date +%s) - built)) s"
echo "${#changed[@]} changed (listed in $out/changed.txt):"
[ ${#changed[@]} -eq 0 ] || printf '  %s\n' "${changed[@]}"
echo "timing probes, to read by eye:"
[ ${#timed[@]} -eq 0 ] || printf '  %s\n' "${timed[@]}"
if [ ${#failed[@]} -gt 0 ]; then
  echo "${#failed[@]} failed or timed out:"
  printf '  %s\n' "${failed[@]}"
fi
[ ${#changed[@]} -eq 0 ] && [ ${#failed[@]} -eq 0 ]
