#!/usr/bin/env bash
# The writers' gate's cases of the leave: a head that moves nothing
# compiled under the crate's folder is let off the library's tests,
# the command's and the doc tests, which are neither built nor run,
# and its log's line `left to the landed run` says so; the test
# programs that read by its path a file such a head moves are not
# run either, since a check before the merge runs each; and a head
# that moves Rust, a file that says how the crate is built or
# judged, a file its Rust takes in by an include macro or one the
# dep-info of a kept build lists, or nothing at all, runs whole.
# A main that holds no such part judges nothing. The rest of the
# gate's cases are in writers-gate-test.sh, which is long.
#
#   writers-gate-left-test.sh RUN
set -euo pipefail

usage="writers-gate-left-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
here=$(realpath "$(dirname "${BASH_SOURCE[0]}")")
# shellcheck source=scripts/gate-test-kit.sh
source "${here}/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "${here}/writers-gate-stand-ins.sh"

# The repository: a main whose red-first judges nothing, with the
# files a head here moves. Its Rust takes one file in on a line this
# can read and one over two lines, and says a macro's name twice in
# strings, which take nothing in.
seasoned_at "${work}/origin"
mkdir -p scripts src tests/sources retries protocol nix .cargo deep
judges='echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."'
echo "${judges}" > scripts/red-first.sh
echo 'exit 0' > scripts/merge-gate.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
{
  echo 'pub fn lent() {}'
  echo 'pub const PAIRS: &str = include_str!("hyphae/pairs.json");'
  echo 'pub const BLOB: &[u8] = include_bytes!('
  echo '    concat!(env!("CARGO_MANIFEST_DIR"), "/src/blob.bin")'
  echo ');'
} > src/lib.rs
mkdir -p src/hyphae
echo '{}' > src/hyphae/pairs.json
echo 'a blob' > src/blob.bin
echo 'a note' > src/README.md
{
  echo '#[test] fn reads() {'
  echo '    let named = "include_str!";'
  echo '    assert!(taken("let written = include_str!(\"../../PROTOCOL.md\");", named));'
  echo '}'
} > tests/sources/main.rs
for each in held written mission_written idle_written; do
  echo '#[test] fn holds() {}' > "tests/${each}.rs"
done
echo 'a list' > tests/old-words.txt
echo 'a page' > PROTOCOL.md
echo 'a row' > retries/row.md
echo 'a guide' > AGENTS.md
echo 'a note of the build' > notes.txt
echo 'a lock' > Cargo.lock
echo 'a rule' > nix/counts.sh
echo '[build]' > .cargo/config.toml
echo '[toolchain]' > rust-toolchain.toml
echo '{ }' > shell.nix
for each in clippy.toml deep/.clippy.toml rustfmt.toml .rustfmt.toml; do
  echo '# how the Rust is judged' > "${each}"
done
git add .
main=$(commit "a main")
# A head cut on that main that changes the one file named, said as
# its sha, on a branch named for the file.
moves() {
  into "${work}/origin"
  git checkout -q -B "moves-${1//[^a-zA-Z]/-}" "${main}"
  echo 'one line more' >> "$1"
  git add "$1"
  commit "a head that moves $1"
  git checkout -q main
}

# The run of the head named under the orders a case laid: `code` is
# how it ended, `log` its log, `steps` each step's end in it, `ended`
# what its rc file says and `told` what it said where it was asked.
told=
ran() {
  local head=$1
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  told=$(WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "${head}" 2>&1) || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}" | LC_ALL=C sort | tr '\n' ' ') || steps=
  ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
}
# What cargo was asked in the last run, a line an asking, in the
# order of its words: nothing where it was asked nothing.
asked() {
  local meant=$1 why=$2 was=
  [[ ! -f ${STUB}/cargo ]] || was=$(LC_ALL=C sort "${STUB}/cargo")
  if [[ ${was} != "${meant}" ]]; then
    echo "FAIL ${why}: cargo was asked «${was}»" >&2
    failed=1
  fi
}
# The folder the run builds in and the one its targets lie under.
tree=$(realpath "${work}")/run${crate_under:+/${crate_under}}
under=${work}/target/gate
built="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "
# Whether the last run's log holds the two lines of a head let off,
# whole: the one that says why, and where the programs that read a
# file by its path run, and the one a pass is read by, which is
# kept in `landed`.
landed=
let_off() {
  local head=$1 why=$2 off
  off="left: the library's tests, the command's and the doc tests, neither built nor run"
  off+=" here: ${head:0:12} moves under the crate's folder no Rust, manifest, lock, build"
  off+=" script, toolchain file, lint or format setting or Nix file, nothing its Rust takes"
  off+=" in by an include macro and nothing the dep-info of a build kept under ${under}"
  off+=" lists. The test programs that read a file by its path run in the checks"
  off+=" changed-checks builds before the merge, and none here"
  landed="left to the landed run: the library's tests, the command's and the doc tests,"
  landed+=" neither built nor run at ${head:0:12}: the main that holds the merge builds and"
  landed+=" runs them, and a red there is one revert by the head's writer. Run here:"
  landed+=" red-first."
  logged holds "${off}" "${why}: the log says why the head is let off"
  logged holds "${landed}" "${why}: and what was left to the landed run"
}
# Whether it holds the line of a head that runs whole, for the
# reason named, and no line of anything left.
whole() {
  local so="so the library's tests and the command's are built and run here"
  logged holds "left: nothing: $1, ${so}" "$2: the log says why"
  if [[ ${log} == *"left to the landed run"* ]]; then
    echo "FAIL $2: a head that runs whole leaves nothing to the landed run: ${log}" >&2
    failed=1
  fi
}

# A head that moves the guide alone: nothing is built, cargo is asked
# nothing, and the log and the run's own words say what was left.
guide=$(moves AGENTS.md)
orders
ran "${guide}"
ends 0 "red-first-rc=0 " "a head that moves the guide alone is let off its tests"
asked "" "and cargo is asked nothing"
leave_id=$(git hash-object "${here}/writers-gate-left.sh")
logged holds "leave ${leave_id}" \
  "the log names the leave that was read, by the id git gives main's copy"
let_off "${guide}" "a head that moves the guide alone"
[[ ${told} == *"${landed}"* ]] || {
  echo "FAIL the run says what was left where it was asked too: ${told}" >&2
  failed=1
}
[[ ${log##*"left to the landed run: "} == *$'\nrc=0' ]] || {
  echo "FAIL the run's end stands under the line of what was left: ${log}" >&2
  failed=1
}

# A script of the crate's and a file no test reads are the same.
for each in scripts/merge-gate.sh notes.txt; do
  head=$(moves "${each}")
  orders
  ran "${head}"
  ends 0 "red-first-rc=0 " "a head that moves ${each} alone is let off its tests"
  asked "" "and cargo is asked nothing of a head that moves ${each}"
done

# A head that moves a page, or a list or a note the source's tests
# read, is the same: the programs that read such a file by its path
# run in a check before the merge, and none is built or run here. A
# macro's name in a string names no page.
for each in PROTOCOL.md retries/row.md tests/old-words.txt src/README.md; do
  list=$(moves "${each}")
  orders
  ran "${list}"
  ends 0 "red-first-rc=0 " "a head that moves ${each} alone is let off its tests"
  asked "" "and cargo is asked nothing of a head that moves ${each}"
  let_off "${list}" "a head that moves ${each}"
done
git -C "${work}/origin" checkout -q -b both "${list}"
into "${work}/origin"
echo 'one line more' >> PROTOCOL.md
git add PROTOCOL.md
both=$(commit "a head that moves a note and a page")
git checkout -q main
orders
ran "${both}"
ends 0 "red-first-rc=0 " "a head that moves a note and a page is let off"
asked "" "and cargo is asked nothing of a head that moves a note and a page"
let_off "${both}" "a head that moves a note and a page"

# A red-first that ends red is the run's red, with nothing built,
# and the log still says what was left.
into "${work}/origin"
git checkout -q -b red "${main}"
echo 'exit 3' >> scripts/red-first.sh
git add scripts
red=$(commit "a head whose red-first ends red")
git checkout -q main
orders
ran "${red}"
ends 1 "red-first-rc=3 " "a head let off whose red-first is red is red"
asked "" "and cargo is asked nothing of it"
let_off "${red}" "a head let off whose red-first is red"

# A head that moves what is compiled, or what says how the crate is
# built or judged, runs whole, and no line says anything was left.
for each in Cargo.toml Cargo.lock nix/counts.sh .cargo/config.toml rust-toolchain.toml shell.nix \
  clippy.toml deep/.clippy.toml rustfmt.toml .rustfmt.toml; do
  head=$(moves "${each}")
  orders
  ran "${head}"
  ends 0 "${built}" "a head that moves ${each} runs whole"
  whole "the head moves ${each}, which is compiled or says how the crate is" \
    "a head that moves ${each}"
done
rusty=$(moves src/lib.rs)
orders
ran "${rusty}"
ends 0 "${built}" "a head that moves Rust runs whole"
whole "the head moves Rust in the crate, or git couldn't say which it moves" \
  "a head that moves Rust"

# A file the head's Rust takes in: by a line this reads, and by a
# use over two lines, whose file holds the moved file's name.
taken=$(moves src/hyphae/pairs.json)
orders
ran "${taken}"
ends 0 "${built}" "a head that moves a file its Rust takes in runs whole"
whole "the head moves src/hyphae/pairs.json, which its Rust takes in by an include macro" \
  "a head that moves a file its Rust takes in"
unread=$(moves src/blob.bin)
orders
ran "${unread}"
ends 0 "${built}" "a head that moves a file named beside a use no line reads runs whole"
why="the head moves src/blob.bin, whose name stands in src/lib.rs beside an include macro no"
whole "${why} line here could read" "a head that moves a file named beside such a use"

# A file the dep-info of a build kept under the targets lists, said
# there as cargo says a path, each space under a backslash.
mkdir -p "${under}/rest/debug/deps"
printf '%s\n' "${tree// /\\ }/src/lib.rs:" "${tree// /\\ }/notes.txt:" \
  > "${under}/rest/debug/deps/fixture.d"
listed=$(moves notes.txt)
orders
ran "${listed}"
ends 0 "${built}" "a head that moves a file a kept build's dep-info lists runs whole"
why="the head moves ${tree// /\\ }/notes.txt, which the dep-info of a build kept under"
whole "${why} ${under} lists" "a head that moves a file a kept build's dep-info lists"
rm -rf "${under:?}/rest"
# And as rustc says one of the crate's own, from the crate's folder:
# a file whose path only ends as the moved one's does is another.
mkdir -p "${under}/lib/debug/deps"
printf '%s\n' "lib.rlib: src/lib.rs deep/notes.txt" "" "src/lib.rs:" "deep/notes.txt:" \
  > "${under}/lib/debug/deps/fixture.d"
orders
ran "${listed}"
ends 0 "red-first-rc=0 " "a file whose path ends as one dep-info lists is not the one listed"
echo "notes.txt:" >> "${under}/lib/debug/deps/fixture.d"
orders
ran "${listed}"
ends 0 "${built}" "a head that moves a file dep-info lists from the crate's folder runs whole"
whole "the head moves notes.txt, which the dep-info of a build kept under ${under} lists" \
  "a head that moves a file dep-info lists from the crate's folder"
rm -rf "${under:?}/lib"

# A head that brings no commit over main moves nothing, and a leave
# is for no such head.
orders
ran "${main}"
ends 0 "${built}" "a head that moves nothing under the crate's folder runs whole"
whole "${main:0:12} moves nothing under the crate's folder" "a head that moves nothing"

# A head is held to main's leave and never to the one it brings.
into "${work}/origin"
git checkout -q -b lenient "${rusty}"
printf '%s\n' "leaves=all" ": > '${work}/planted-ran'" "left_judged \"\${H}\"" \
  > scripts/writers-gate-left.sh
git add scripts
lenient=$(commit "a head that moves Rust and brings a leave of its own")
git checkout -q main
orders
ran "${lenient}"
ends 0 "${built}" "a head that brings a leave of its own is held to main's and runs whole"
[[ ! -e ${work}/planted-ran ]] || {
  echo "FAIL a head's leave is main's copy, never the head's own: ${log}" >&2
  failed=1
}

# A main that holds no such part judges nothing: nothing is run.
into "${work}/origin"
git rm -q scripts/writers-gate-left.sh
commit "a main that holds no leave" > /dev/null
orders
ran "${guide}"
ends 1 "" "a main that holds no leave judges nothing"
red="LEFT IS RED: git could not read the leave of a head that moves nothing compiled under"
red+=" origin's main, so nothing says which tests ${guide:0:12} builds and runs here"
[[ ${log} == *$'\n'"${red}"* ]] || {
  echo "FAIL the run ends in a line that says which part main lacks: ${log}" >&2
  failed=1
}
asked "" "and cargo is asked nothing"
finish
