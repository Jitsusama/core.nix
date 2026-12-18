# shellcheck shell=bash
# The reds of a change's own lines: each line a change touches in a Rust
# crate, undone or bent one way at a time by cargo-mutants, with the
# crate's tests run against each, so a test that passes with its fix
# undone is found by a program rather than by hand. A mutant no test
# fails is printed as missed, with its file and line, for its author to
# answer with a test, or with why none can.
#
# It judges HEAD in a clone of its own, checked out at the commit and
# removed after, so nothing the checkout holds beyond HEAD reaches its
# tests and nothing it mutates reaches the checkout: a crate's path
# dependencies reach outside it, so a crate copied alone won't build. It
# refuses a checkout with changes, untracked files included, so no one
# takes them as judged. After each crate it looks at its clone again,
# and a tracked file changed there (a test writing one, or cargo
# rewriting a stale Cargo.lock) ends the run, since the mutants after it
# would run on a tree that isn't the commit. A file a crate's tests read
# that no commit holds, as the launcher's words are joined by nix, is
# made in the clone before any crate is tried, each as the commit's own
# made.txt says, and the tests' temporary folder is a short one of its
# own, gone with the clone. It takes no turn of its own
# and builds everything where it runs, an hour's heavy work for a large
# change, so run it on a lender, or while the machine has room; and on
# the platform the crate is built for, since a mutant in code another
# platform's cfg leaves out builds, passes and reads as missed. Once its
# checkout is cloned, the checkout is free: HEAD moving after changes
# nothing it judges.
#
#   bash tools/red-here/red-here.sh BASE [CRATE ...]
#
# BASE is what the change is judged against, such as origin/main; only
# what HEAD changed since its merge-base with BASE counts, so lines main
# moved since aren't judged as the change's, and a file moved counts as
# new. Each CRATE is a folder holding a package's Cargo.toml, named from
# the checkout's top; with none named, it's the nearest such crate
# holding each .rs or Cargo.toml file the change touches, and a .rs file
# no package holds is named as not mutated. RED_HERE_OUT, when set,
# names a folder outside the checkout that each crate's mutants.out is
# kept in, under the crate's path, cleared before each run; otherwise
# it's a temporary folder, removed once it has printed.
#
# Replacing a binary's main whole, in src/main.rs or src/bin, is left
# out: no unit test calls the whole program, so it's missed every time
# and says nothing. A binary its Cargo.toml places elsewhere has its
# main tried, and named as missed. A mutant inside main's body, and a library function
# named main, are still tried. A crate's lines are tried against
# its own tests alone, so a line in a shared crate that only a crate
# using it tests is named as missed. cargo-mutants mutates no test, so a
# change touching only tests has no mutant of its own. What is judged is
# red-here's to say, so a crate's own .cargo/mutants.toml is not read.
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
  bash tools/red-here/red-here.sh origin/main modules/cadence   one crate,
                                                       named from the top

EXIT
  0 every mutant was caught, or couldn't build · 1 a mutant no test failed ·
  3 none was missed, but one timed out, so a test may not fail without it ·
  64 asked wrongly · 66 not a clean git checkout · 69 cargo-mutants, a
  crate's own tests before any mutant, or nix making a file the commit's
  list names, failed · 70 a run changed a tracked file in its clone
EOF
  exit 0
  ;;
'') usage "red-here takes what the change is judged against, such as origin/main" ;;
-*) usage "red-here takes no option $1" ;;
*) ;;
esac
against=$1
shift

# A folder named to keep the results is read from where red-here was
# called, before it moves to the checkout's top.
out=${RED_HERE_OUT:-}
if [[ -n $out ]]; then
  mkdir -p "$out"
  out=$(cd "$out" && pwd -P)
fi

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
head=$(git rev-parse HEAD)
if [[ $base == "$head" ]]; then
  usage "HEAD holds nothing $against doesn't, so there's no change to judge"
fi
if [[ -n $out && ($out == "$top" || $out == "$top"/*) ]]; then
  usage "red-here keeps its results outside the checkout it judges, and $out is inside it"
fi

# What the checkout at `dir` holds beyond HEAD, untracked files included
# whatever the caller's git config says.
differs() {
  git -C "$1" status --porcelain --untracked-files=normal
}

changes=$(differs .)
if [[ -n $changes ]]; then
  printf '%s\n' "✕ red-here judges HEAD alone, and this checkout has changes it wouldn't see" \
    "$changes" \
    "  try  commit them, or set them aside, and run it again" >&2
  exit 66
fi

# The diff as git's plain patch, whatever the caller's git config says,
# since cargo-mutants reads its paths and lines; a moved file's lines are
# all new, so none is left out as moved.
patch() {
  git -c core.quotePath=false diff --no-color --no-ext-diff --no-textconv --no-renames \
    --src-prefix=a/ --dst-prefix=b/ "$@"
}

# The clone sits in the caller's own cache, not a shared /tmp, since
# cargo reads a .cargo/config.toml in any folder above where it builds.
cache=${XDG_CACHE_HOME:-$HOME/.cache}/red-here
mkdir -p "$cache"
scratch=$(mktemp -d "$cache/run.XXXXXX")
if [[ -z $out ]]; then
  out=$scratch/out
  mkdir "$out"
fi
# The tests' temporary folder is a short one of red-here's own, whatever
# the caller's is: a socket's path holds some hundred bytes, and a test
# that binds one in its temporary folder fails before any mutant where a
# nix shell's folder under a session's own has spent them.
brief=$(mktemp -d /tmp/red-here.XXXXXX)
# The clone always goes, and the tests' folder, and the scratch folder
# with them, unless it holds the results of a run that stopped short,
# which clears `keep`.
keep=1
tidy() {
  rm -rf "$scratch/tree" "$brief"
  if [[ -n $keep || $out != "$scratch"/* ]]; then
    rm -rf "$scratch"
  fi
}
trap tidy EXIT

# The nearest folder at or above `file`'s that holds a Cargo.toml, the
# checkout's top included, as `found`, or nothing.
nearest() {
  local dir=$1
  found=
  while [[ $dir == */* ]]; do
    dir=${dir%/*}
    if [[ -e $dir/Cargo.toml ]]; then
      found=$dir
      return
    fi
  done
  if [[ -e Cargo.toml ]]; then
    found=.
  fi
}

crates=("$@")
if [[ ${#crates[@]} == 0 ]]; then
  patch --name-only --diff-filter=d "$base" "$head" -- '*.rs' '*Cargo.toml' > "$out/touched"
  : > "$out/nearest"
  : > "$out/alone"
  # A workspace's own Cargo.toml, with no package of its own, holds no
  # lines to mutate, and each member it holds is found by its own files;
  # a .rs file whose nearest Cargo.toml holds no package is in no crate.
  while IFS= read -r file; do
    nearest "$file"
    if [[ -n $found ]] && grep -q '^\[package\]' "$found/Cargo.toml"; then
      printf '%s\n' "$found" >> "$out/nearest"
    elif [[ $file == *.rs ]]; then
      printf '%s\n' "$file" >> "$out/alone"
    fi
  done < "$out/touched"
  sort -u "$out/nearest" > "$out/crates"
  while IFS= read -r crate; do
    crates+=("$crate")
  done < "$out/crates"
  while IFS= read -r file; do
    printf '%s\n' "not mutated  $file: no crate holds it"
  done < "$out/alone"
fi
if [[ ${#crates[@]} == 0 ]]; then
  printf '%s\n' "red-here: the change touches no Rust crate, so nothing was mutated"
  exit 0
fi

# Every crate is placed before any is mutated, so a mistyped one costs a
# second, not the hour the others before it would take: in the checkout,
# and in a workspace cargo can read, whose folder cargo-mutants names its
# files from (a crate no workspace holds is its own).
names=()
workspaces=()
for crate in "${crates[@]}"; do
  if [[ ! -e $crate/Cargo.toml ]]; then
    usage "red-here finds no Cargo.toml in $crate"
  fi
  where=$(cd "$crate" && pwd -P)
  if [[ $where != "$top" && $where != "$top"/* ]]; then
    usage "red-here judges only crates in the checkout it was run in, and $crate isn't"
  fi
  if ! manifest=$(cd "$crate" && cargo locate-project --workspace --message-format plain \
    2> "$out/placed"); then
    IFS= read -r why < "$out/placed" || true
    usage "cargo can't place $crate in a workspace: $why"
  fi
  from_top=${where#"$top"}
  from_top=${from_top#/}
  names+=("${from_top:-.}")
  workspace=$(dirname "$manifest")
  workspaces+=("$workspace")
done

tree=$scratch/tree
common=$(git rev-parse --path-format=absolute --git-common-dir)
git clone -q --shared --no-checkout "$common" "$tree"
git -C "$tree" checkout -q --detach "$head"

# The files a crate's tests read that no commit holds, each made in the
# clone as the commit's own list says (made.txt), before any crate's
# hour: nix is asked at the clone's top, so a file is made of what the
# commit holds and nothing the checkout does. A copy keeps the store's
# read-only mode, so no test rewrites it for the mutants after, and the
# clone's git is told to leave it out of what a run changed. A path the
# commit holds is left its own.
list=$tree/tools/red-here/made.txt
if [[ -e $list ]]; then
  mkdir -p "$tree/.git/info"
  while read -r path expression; do
    if [[ -z $path || $path == '#'* || -e $tree/$path ]]; then
      continue
    fi
    if ! from=$(cd "$tree" && nix eval --impure --raw --expr "$expression" 2> "$out/making") ||
      ! mkdir -p "$(dirname "$tree/$path")" 2>> "$out/making" ||
      ! cp "$from" "$tree/$path" 2>> "$out/making"; then
      printf '%s\n' "✕ red-here: nix can't make $path, which the commit's list names" \
        "  (tools/red-here/made.txt), so nothing was judged" >&2
      sed 's/^/  /' "$out/making" >&2
      exit 69
    fi
    printf '/%s\n' "$path" >> "$tree/.git/info/exclude"
  done < "$list"
fi

# How many mutants cargo-mutants put in `kind`'s list, as `counted`.
count() {
  counted=0
  if [[ -s $results/$1.txt ]]; then
    counted=$(grep -c . "$results/$1.txt" || true)
  fi
}

# Each line of `list`, said with `what` and the workspace's folder before it.
say() {
  local line
  while IFS= read -r line; do
    printf '%s  %s%s\n' "$1" "$within" "$line"
  done < "$results/$2.txt"
}

# A binary's main replaced whole, named as cargo-mutants names a mutant.
whole_main='(^|/)src/(main\.rs|bin/[^:]*):[0-9]+:[0-9]+: replace main( with| ->) '
missed=0
timed=0
for i in "${!names[@]}"; do
  crate=${names[i]}
  workspace=${workspaces[i]}
  kept="$out/$crate"
  results="$kept/mutants.out"
  # A list left from an earlier run kept here would read as this one's.
  rm -rf "$results" "$results.old"
  mkdir -p "$kept"
  within=${workspace#"$top"}
  within=${within#/}
  within=${within:+$within/}
  (cd "$tree/$within" && patch --relative "$base" "$head") > "$kept/change.diff"
  status=0
  (cd "$tree/$crate" && TMPDIR=$brief cargo mutants --in-place --no-config --in-diff "$kept/change.diff" \
    --output "$kept" --exclude-re "$whole_main") \
    > "$kept/said" 2>&1 || status=$?
  left=$(differs "$tree")
  if [[ -n $left ]]; then
    # What the run said is kept, so its hour isn't lost with the clone.
    keep=
    printf '%s\n' \
      "✕ red-here: the run in $crate changed tracked files in its clone, and exited $status" \
      "  so the mutants after it would run on a tree that isn't the commit:" "$left" \
      "  what the run said and found is kept in $kept" \
      "  try  a test writing a tracked file, a Cargo.lock cargo rewrote as stale, or," \
      "       where it exited other than 0, 2 or 3, a run killed with its mutant in place" >&2
    exit 70
  fi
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
  if ((status == 2 && uncaught == 0)); then
    printf '%s\n' "✕ red-here: cargo-mutants missed a mutant in $crate, and its list names none" \
      "  so what it missed can't be said; its words are kept in $kept" >&2
    keep=
    exit 69
  fi
  if ((caught + uncaught + late + unbuilt == 0)); then
    printf '%s\n' "$crate: no mutant on the lines the change touches"
    continue
  fi
  printf '%s\n' "$crate: $caught caught, $uncaught missed, $late timed out, $unbuilt couldn't build"
  if ((uncaught > 0)); then
    say missed missed
    missed=1
  fi
  if ((late > 0)); then
    say 'timed out' timeout
    timed=1
  fi
done
if ((missed)); then
  exit 1
fi
if ((timed)); then
  exit 3
fi
# With none missed or timed out, the script ends 0 from the `if` just above,
# whose test fails: a closing `exit 0` would hide from shellcheck that the
# trap calls `tidy`. A line added below this one sets red-here's status.
