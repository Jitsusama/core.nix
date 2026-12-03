# shellcheck shell=bash
# The reds of a change's own lines: each line a change touches in a Rust
# crate, undone or bent one way at a time by cargo-mutants, with the
# crate's tests run against each, so a test that passes with its fix
# undone is found by a program rather than by hand. A mutant no test
# fails is printed as missed, with its file and line, for its author to
# answer with a test, or with why none can.
#
# It mutates the checkout it's run in, in place, one mutant at a time,
# and puts each file back after, so it refuses a checkout with changes,
# untracked files included, since cargo builds and runs those too: a
# crate's path dependencies reach outside it, so a crate copied alone
# won't build. Run it in a clone at the commit to judge, as a gate's
# lender has. After each crate it looks again, and a checkout left
# changed (a test writing a tracked file) ends the run.
#
#   bash tools/red-here/red-here.sh BASE [CRATE ...]
#
# BASE is what the change is judged against, such as origin/main; only
# what HEAD changed since its merge-base with BASE counts, so lines main
# moved since aren't judged as the change's. Each CRATE is a folder
# holding a Cargo.toml, from the checkout's top; with none named, it's
# the nearest crate holding each .rs or Cargo.toml file the change
# touches. RED_HERE_OUT, when set, names the folder each crate's
# mutants.out is kept in, under the crate's path; otherwise it's a
# temporary folder, removed once it has printed.
#
# Replacing a binary's main, or src/main.rs's run, whole is left out: no
# unit test calls the whole program, so undoing either is missed every
# time and says nothing. A mutant inside main's body is still tried. A crate's lines are tried against its own tests alone,
# so a line in a shared crate that only a crate using it tests is named
# as missed. What is judged is red-here's to say, so a crate's own
# .cargo/mutants.toml is not read. Its help and failures take the shape
# every command of ours does (docs/commands.md), by hand.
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
  0 no mutant was missed (any timed out are named) · 1 a mutant no test
  failed · 64 asked wrongly · 66 not a clean git checkout · 69 cargo-mutants,
  or a crate's own tests before any mutant, failed · 70 a run left the
  checkout changed
EOF
  exit 0
  ;;
'') usage "red-here takes what the change is judged against, such as origin/main" ;;
-*) usage "red-here takes no option $1" ;;
*) ;;
esac
against=$1
shift

if ! top=$(git rev-parse --show-toplevel 2> /dev/null); then
  printf '%s\n' "✕ red-here reads a git checkout, and this isn't in one" \
    "  try  cd into core.nix's checkout first" >&2
  exit 66
fi
# cargo names its folders as the disk does, links followed, so the top is
# named that way too.
top=$(cd "$top" && pwd -P)
cd "$top"
if ! git rev-parse -q --verify "$against^{commit}" > /dev/null; then
  usage "red-here can't find the commit $against"
fi
if ! base=$(git merge-base "$against" HEAD); then
  usage "red-here finds no commit HEAD shares with $against"
fi
changes=$(git status --porcelain)
if [[ -n $changes ]]; then
  printf '%s\n' "✕ red-here mutates the checkout in place, and this one has changes" \
    "$changes" \
    "  try  commit them, or run it in a clone at the commit to judge; a red-here" \
    "       run cut short leaves its mutant, which git checkout -- FILE undoes" >&2
  exit 66
fi

# The diff as git's plain patch, whatever the caller's git config says,
# since cargo-mutants reads its paths and lines.
patch() {
  git -c core.quotePath=false diff --no-color --no-ext-diff --no-textconv \
    --src-prefix=a/ --dst-prefix=b/ "$@"
}

out=${RED_HERE_OUT:-}
if [[ -z $out ]]; then
  out=$(mktemp -d "${TMPDIR:-/tmp}/red-here.XXXXXX")
  trap 'rm -rf "$out"' EXIT
fi
# Each crate's run is made from its folder, so the folder is named whole.
mkdir -p "$out"
out=$(cd "$out" && pwd -P)

# The nearest folder at or above `file`'s that holds a Cargo.toml, if any,
# the checkout's top included.
nearest() {
  local dir=$1
  while [[ $dir == */* ]]; do
    dir=${dir%/*}
    if [[ -e $dir/Cargo.toml ]]; then
      printf '%s\n' "$dir"
      return
    fi
  done
  if [[ -e Cargo.toml ]]; then
    printf '%s\n' .
  fi
}

crates=("$@")
if [[ ${#crates[@]} == 0 ]]; then
  patch --name-only "$base" HEAD -- '*.rs' '*Cargo.toml' > "$out/touched"
  while IFS= read -r file; do
    nearest "$file"
  done < "$out/touched" > "$out/nearest"
  sort -u "$out/nearest" > "$out/crates"
  while IFS= read -r crate; do
    crates+=("$crate")
  done < "$out/crates"
fi
if [[ ${#crates[@]} == 0 ]]; then
  printf '%s\n' "red-here: the change touches no Rust crate, so nothing was mutated"
  exit 0
fi
# Every crate named is looked at before any is mutated, so a mistyped
# one costs a second, not the hour the others before it would take.
for crate in "${crates[@]}"; do
  if [[ ! -e $crate/Cargo.toml ]]; then
    usage "red-here finds no Cargo.toml in $crate"
  fi
done

# red-here is the heavy job wherever it runs, so the dev shell's cargo
# runs each suite here at once, not sending a clean tree's to a lent
# builder (modules/nix-offload/cargo.sh).
export NIX_OFFLOAD_CARGO=here

# How many mutants cargo-mutants put in `kind`'s list, as `counted`.
count() {
  counted=0
  if [[ -s $results/$1.txt ]]; then
    counted=$(grep -c . "$results/$1.txt" || true)
  fi
}

# Each line of `list`, said with `what` and the workspace's folder before it.
name() {
  local line
  while IFS= read -r line; do
    printf '%s  %s%s\n' "$1" "$within" "$line"
  done < "$results/$2.txt"
}

missed=0
for crate in "${crates[@]}"; do
  kept="$out/$crate"
  mkdir -p "$kept"
  # cargo-mutants names each file from its workspace's folder, which for
  # a crate no workspace holds is the crate's own, so the diff's paths are
  # cut from there.
  manifest=$(cd "$crate" && cargo locate-project --workspace --message-format plain)
  workspace=$(dirname "$manifest")
  within=${workspace#"$top"}
  within=${within#/}
  within=${within:+$within/}
  (cd "$workspace" && patch --relative "$base" HEAD) > "$kept/change.diff"
  status=0
  (cd "$crate" && cargo mutants --in-place --no-config --in-diff "$kept/change.diff" \
    --output "$kept" --exclude-re ': replace main( with| ->) ' \
    --exclude-re 'src/main\.rs:[0-9]+:[0-9]+: replace run ') \
    > "$kept/said" 2>&1 || status=$?
  left=$(git status --porcelain)
  if [[ -n $left ]]; then
    printf '%s\n' "✕ red-here: the run in $crate left the checkout changed" \
      "  so it's no longer the commit judged:" \
      "$left" \
      "  try  git checkout -- FILE for each, and make the crate's tests leave its files be" >&2
    exit 70
  fi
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
  if ((caught + uncaught + late + unbuilt == 0)); then
    printf '%s\n' "$crate: no mutant on the lines the change touches"
    continue
  fi
  printf '%s\n' "$crate: $caught caught, $uncaught missed, $late timed out, $unbuilt couldn't build"
  if ((uncaught > 0)); then
    name missed missed
    missed=1
  fi
  if ((late > 0)); then
    name 'timed out' timeout
  fi
done
exit "$missed"
