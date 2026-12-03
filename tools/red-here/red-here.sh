# shellcheck shell=bash
# The reds of a change's own lines: each line a change touches in a Rust
# crate, undone or bent one way at a time by cargo-mutants, with the
# crate's tests run against each, so a test that passes with its fix
# undone is found by a program rather than by hand. A mutant no test
# fails is printed as missed, with its file and line, for its author to
# answer with a test, or with why none can.
#
# It mutates the checkout it's run in, in place, one mutant at a time,
# and puts each file back after, so it refuses a checkout with changes:
# a crate's path dependencies reach outside it, so a crate copied alone
# won't build. Run it in a clone at the commit to judge, as a gate's
# lender has.
#
#   bash tools/red-here/red-here.sh BASE [CRATE ...]
#
# BASE is the commit the change is judged against, main's merge-base with
# it. Each CRATE is a folder holding a Cargo.toml, from the checkout's
# top; with none named, it's each crate holding a .rs or Cargo.toml file
# the change touches. RED_HERE_OUT, when set, names the folder each
# crate's mutants.out is kept in, under the crate's path; otherwise it's
# a temporary folder, removed once it has printed.
#
# A binary's main and run are left out: no unit test calls the whole
# program, so undoing either is missed every time and says nothing.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ $1" "  try  bash tools/red-here/red-here.sh --help" >&2
  exit 64
}

case ${1:-} in
-h | --help)
  cat << 'EOF'
red-here  the reds of a change's own lines, each tried against its tests

EXAMPLES
  bash tools/red-here/red-here.sh origin/main          each crate it touches
  bash tools/red-here/red-here.sh origin/main modules/cadence   one crate

EXIT
  0 every mutant was caught or couldn't build · 1 a mutant no test failed
  64 asked wrongly · 66 not a clean git checkout · 69 cargo-mutants, or a
  crate's own tests before any mutant, failed
EOF
  exit 0
  ;;
'') usage "red-here takes the commit the change is judged against" ;;
-*) usage "red-here takes no option $1" ;;
*) ;;
esac
base=$1
shift

if ! top=$(git rev-parse --show-toplevel 2> /dev/null); then
  printf '%s\n' "✕ red-here reads a git checkout, and this isn't in one" \
    "  try  cd into core.nix's checkout first" >&2
  exit 66
fi
cd "$top"
if ! git rev-parse -q --verify "$base^{commit}" > /dev/null; then
  usage "red-here can't find the commit $base"
fi
changes=$(git status --porcelain --untracked-files=no)
if [ -n "$changes" ]; then
  printf '%s\n' "✕ red-here mutates the checkout in place, and this one has changes" \
    "  try  commit them, or run it in a clone at the commit to judge" >&2
  exit 66
fi

out=${RED_HERE_OUT:-}
if [ -z "$out" ]; then
  out=$(mktemp -d "${TMPDIR:-/tmp}/red-here.XXXXXX")
  trap 'rm -rf "$out"' EXIT
fi
# Each crate's run is made from its folder, so the folder is named whole.
mkdir -p "$out"
out=$(cd "$out" && pwd -P)

# The nearest folder above `file` that holds a Cargo.toml, if any.
nearest() {
  local dir=$1
  while [ "$dir" != "${dir%/*}" ]; do
    dir=${dir%/*}
    if [ -e "$dir/Cargo.toml" ]; then
      printf '%s\n' "$dir"
      return
    fi
  done
}

# The crates the change touches: the nearest crate above each .rs or
# Cargo.toml file it changes.
crates=("$@")
if [ ${#crates[@]} = 0 ]; then
  git diff --name-only "$base" HEAD -- '*.rs' '*Cargo.toml' > "$out/touched"
  while IFS= read -r file; do
    nearest "$file"
  done < "$out/touched" > "$out/nearest"
  sort -u "$out/nearest" > "$out/crates"
  while IFS= read -r crate; do
    crates+=("$crate")
  done < "$out/crates"
fi
if [ ${#crates[@]} = 0 ]; then
  printf '%s\n' "red-here: the change touches no Rust crate, so nothing was mutated"
  exit 0
fi

# red-here is the heavy job wherever it runs, so the dev shell's cargo
# runs each suite here, not sending a clean tree's to a lent builder
# (modules/nix-offload/cargo.sh).
export WORK_RUNS_ELSEWHERE=1

# How many mutants cargo-mutants put in `kind`'s list, as `counted`.
count() {
  counted=0
  if [ -s "$results/$1.txt" ]; then
    counted=$(grep -c . "$results/$1.txt" || true)
  fi
}

missed=0
for crate in "${crates[@]}"; do
  if [ ! -e "$crate/Cargo.toml" ]; then
    usage "red-here finds no Cargo.toml in $crate"
  fi
  kept="$out/$crate"
  mkdir -p "$kept"
  # cargo-mutants reads the diff's paths from the crate's folder.
  (cd "$crate" && git diff --relative "$base" HEAD) > "$kept/change.diff"
  status=0
  (cd "$crate" && cargo mutants --in-place --in-diff "$kept/change.diff" \
    --output "$kept" --exclude-re 'src/main\.rs:[0-9]+:[0-9]+: replace (main|run) ') \
    > "$kept/said" 2>&1 || status=$?
  results="$kept/mutants.out"
  # cargo-mutants exits 2 for a missed mutant and 3 for one timed out, each
  # judged; anything else, its own tests failing before any mutant among
  # them, is a run that judged nothing.
  case $status in
  0 | 2 | 3) ;;
  *)
    printf '%s\n' "✕ red-here: cargo-mutants exited $status in $crate, so nothing was judged" >&2
    sed 's/^/  /' "$kept/said" >&2
    exit 69
    ;;
  esac
  count caught
  caught=$counted
  count missed
  uncaught=$counted
  count timeout
  late=$counted
  count unviable
  unbuilt=$counted
  printf '%s\n' "$crate: $caught caught, $uncaught missed, $late timed out, $unbuilt couldn't build"
  if [ -s "$results/missed.txt" ]; then
    sed "s|^|missed  $crate/|" "$results/missed.txt"
    missed=1
  fi
  if [ -s "$results/timeout.txt" ]; then
    sed "s|^|timed out  $crate/|" "$results/timeout.txt"
  fi
done
exit "$missed"
