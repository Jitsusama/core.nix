#!/usr/bin/env bash
# The writers' gate's cases of a build that built nothing of the tree.
# Cargo holds the test programs of a kept target fresh while no file
# of the tree it is asked in is newer than they are, whichever tree
# built them, and then says no crate compiled: a half of the tests
# whose build ended well and said no such line of the crate is red,
# in a line read whole here, whatever its tests say, and the half
# beside it ends as it would; a line of another crate's, or one that
# only holds the words, is no such line; a build that failed is red by
# its own end and is said no such thing; and cargo is told to say its
# words unhushed and plain, so the line is there to be read. The line
# is the crate's where it names the folder the run builds in: a crate
# of the same name in another folder is another tree's. A program
# named to cargo as its compiler, or as what runs one, can have cargo
# say that line over an earlier build's programs, so each such name
# is left set and said in the log, a value or an address said there
# holds its one line, read byte by byte, and each line git says of a
# fetch is said as git's. The rest of the gate's cases are in
# writers-gate-test.sh, which is long.
#
#   writers-gate-stale-test.sh RUN
set -euo pipefail

usage="writers-gate-stale-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# A shell that names a main or a cargo to red-first, a place to fetch
# main from, or a bound, names none to these cases, nor a compiler
# to cargo or what runs one.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM WRITERS_GATE_QUIET
unset RUSTC RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
unset CARGO_BUILD_RUSTC CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# The repository: a main whose red-first judges nothing, and a head
# cut on it that changes the library.
seasoned_at "${work}/origin"
mkdir -p scripts src tests
echo 'echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 0."' \
  > scripts/red-first.sh
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add scripts src tests Cargo.toml
main=$(commit "a main")
git checkout -q -b head "${main}"
echo 'pub fn more() {}' >> src/lib.rs
git add src
head=$(commit "a head that changes the library")
git checkout -q main

# The run of the head with the orders a case laid before it: `code`
# is how it ended, `log` its log, `steps` each step's end in it,
# `ended` what its rc file says and `stale` each line of the log that
# says a build built nothing.
stale=
ran() {
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${work}/origin" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  code=0
  cd "${work}/run"
  WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${work}/target" \
    bash "${gate}" "${head}" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/out/gate-${head:0:8}.log")
  steps=$(grep -o '^[a-z-]*-rc=[0-9]*' <<< "${log}" | LC_ALL=C sort | tr '\n' ' ') || steps=
  ended="no rc file"
  [[ ! -f ${work}/out/rc ]] || ended=$(< "${work}/out/rc")
  stale=$(grep '^STALE IS RED: ' <<< "${log}") || stale=
}
# The folder the run builds in, as git says the checkout's top and
# cargo the crate's folder: with no link on the way to it.
tree=$(realpath "${work}")/run${crate_under:+/${crate_under}}
# The line the log holds of a half's build that built nothing, whole.
line_of() {
  local said="STALE IS RED: the step $1-build ended well and cargo said no line «Compiling"
  said+=" mycelium v» that names this tree's folder, ${tree}, in it, so this run built"
  said+=" nothing of this tree: the test programs under ${work}/target/gate/$1 are from an"
  said+=" earlier build, of this tree or of another, which cargo holds fresh while no file"
  said+=" here is newer than they are, so what the tests of this half say may be another"
  said+=" tree's, and the run is red. Lay the tree again in a fresh clone cut once the lock on"
  said+=" that folder is held, or name by CARGO_TARGET_DIR a folder no other run builds in,"
  said+=" and ask this run again."
  echo "${said}"
}
of_lib=$(line_of lib)
of_rest=$(line_of rest)
# Whether the last run's log says a build built nothing in the lines
# meant and no other, and what the case is.
says() {
  local meant=$1 why=$2
  if [[ ${stale} != "${meant}" ]]; then
    echo "FAIL ${why}: the log's lines of it: ${stale:-none}" >&2
    failed=1
  fi
}
every="doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 "

# A tree cargo builds: each build says the crate compiled, and cargo
# was told to say so, hushed by no shell and with no colour laid in.
orders
CARGO_TERM_QUIET=true CARGO_TERM_COLOR=always ran
ends 0 "${every}" "a run whose builds each say the crate compiled passes"
says "" "and no build of it is said to have built nothing"
told=$(LC_ALL=C sort "${STUB}/cargo-told" | tr '\n' ' ')
if [[ ${told} != "lib quiet=false colour=never rest quiet=false colour=never " ]]; then
  echo "FAIL each build is asked of a cargo told to say its words unhushed and plain, whatever" \
    "the shell that asked the run tells it: ${told}" >&2
  failed=1
fi

# The library's build ends well and says nothing of the crate: its
# tests pass, as another tree's would, and the half is red.
orders
: > "${STUB}/lib-build"
ran
ends 1 "${every}" "a library build that built nothing is red, each step ending as it would"
says "${of_lib}" "and the log says so whole, of the library's half alone"

# So with the rest's build.
orders
: > "${STUB}/rest-build"
ran
ends 1 "${every}" "a build of the rest that built nothing is red"
says "${of_rest}" "and the log says so whole, of the rest's half alone"

# Both, and each is said. The halves run beside one another, so the
# lines come in either order.
orders
: > "${STUB}/lib-build"
: > "${STUB}/rest-build"
ran
ends 1 "${every}" "a run neither of whose builds built anything is red"
stale=$(LC_ALL=C sort <<< "${stale}")
says "${of_lib}"$'\n'"${of_rest}" "and each half's line is in the log"

# What the crate depends on compiled, a crate whose name only opens
# as the crate's, and a line that holds the words past its opening:
# none is the crate compiled.
orders
printf '%s\n' "   Compiling serde v1.0.0" "   Compiling mycelium-kit v0.1.0 (/a/kit)" \
  "warning: while Compiling mycelium v0.1.0 a lint was met" \
  "    Finished \`test\` profile [unoptimized + debuginfo] target(s) in 0.31s" \
  > "${STUB}/lib-build"
ran
ends 1 "${every}" "a build that compiled other crates alone built nothing of the tree"
says "${of_lib}" "and the log says so"

# The crate's line of another folder, as a tree elsewhere would have
# it said: no line of this tree's.
orders
echo "   Compiling mycelium v0.1.0 (/a/tree/mycelium)" > "${STUB}/lib-build"
ran
ends 1 "${every}" "a build that compiled the crate of another folder built nothing of the tree"
says "${of_lib}" "and the log says so"
# Nor is one of a folder whose name this tree's only ends, or opens.
orders
printf '   Compiling mycelium v0.1.0 (%s)\n' "/a${tree}" "${tree}/more" > "${STUB}/rest-build"
ran
ends 1 "${every}" "a build that compiled the crate of folders named alike built nothing of it"
says "${of_rest}" "and the log says so"

# The crate's own line among others, laid as cargo lays it.
orders
printf '%s\n' "   Compiling serde v1.0.0" "   Compiling mycelium v0.1.0 (${tree})" \
  "    Finished \`test\` profile [unoptimized + debuginfo] target(s) in 41.07s" \
  | tee "${STUB}/lib-build" > "${STUB}/rest-build"
ran
ends 0 "${every}" "a build that says the crate compiled among other lines passes"
says "" "and is said to have built nothing in no line"

# A build that failed is red by its own end: it may say nothing of the
# crate for another cause, so it is not said to have built nothing.
orders
echo "error: failed to parse lock file" > "${STUB}/lib-build"
echo 101 > "${STUB}/rc-lib-build"
ran
ends 1 "doc-rc=0 lib-build-rc=101 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 " \
  "a build that failed is red by its own end"
says "" "and is not said to have built nothing"

# A program named to cargo as its compiler, or as what it runs one
# through, compiles in rustc's place. One that ends well and builds
# nothing leaves cargo saying the crate compiled over the test
# programs of an earlier build, so no line of a build tells such a
# run from a true one. A machine may build truly through one: each
# name set where the run was asked is left set, and said whole in
# the log.
named=(RUSTC=/a/rustc RUSTC_WRAPPER=/a/wrap RUSTC_WORKSPACE_WRAPPER=/a/own)
named+=(CARGO_BUILD_RUSTC=/b/rustc CARGO_BUILD_RUSTC_WRAPPER=/b/wrap)
named+=(CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER=/b/own)
orders
export "${named[@]}"
ran
unset "${named[@]%%=*}"
ends 0 "${every}" "a run asked with programs named to cargo as its compiler passes as another"
for each in "${named[@]}"; do
  line="${each%%=*} is set where this was asked, to «${each#*=}», and is left set: cargo"
  logged holds "${line} compiles by it" "what ${each%%=*} names to cargo is said in the log"
done
told=$(LC_ALL=C sort "${STUB}/cargo-by" | tr '\n' ' ')
if [[ ${told} != "lib ${named[*]#*=} rest ${named[*]#*=} " ]]; then
  echo "FAIL each build is asked of a cargo that holds each name as the run was asked: ${told}" >&2
  failed=1
fi
# A name set to nothing names no program, and nothing is said of it.
orders
RUSTC_WRAPPER='' ran
ends 0 "${every}" "a run asked with a wrapper named as nothing passes"
if [[ ${log} == *"and is left set: cargo compiles by it"* ]]; then
  echo "FAIL a run asked with no program named to cargo says no line of one: ${log}" >&2
  failed=1
fi

# A value said in the log is said on its one line. One that holds a
# newline would lay a line after it that reads as the gate's own, a
# step's end among them, and one that holds a carriage return shows
# what follows it at the line's start, so such a value is said as
# bash writes one, each such character two.
orders
RED_FIRST_MAIN=$'theirs\nmain-rc=7' RED_FIRST_CARGO=$'cargo\rcargo-rc=7' \
  RUSTC_WRAPPER=$'/a/wrap\nwrap-rc=7' ran
ends 0 "${every}" "a run asked with values that hold a line of their own says no step of theirs"
shown="RED_FIRST_MAIN was set where this was asked, to «\$'theirs\\nmain-rc=7'», and is"
logged holds "${shown} unset here: red-first reads main as fetched" \
  "a main named over two lines is said on one"
logged holds "RED_FIRST_CARGO names \$'cargo\\rcargo-rc=7': red-first runs that as cargo" \
  "a cargo named with a carriage return in it is said with none"
shown="RUSTC_WRAPPER is set where this was asked, to «\$'/a/wrap\\nwrap-rc=7'», and is left"
logged holds "${shown} set: cargo compiles by it" "a wrapper named over two lines is said on one"
# A value is read byte by byte, whatever locale the shell that asked
# holds: a mark past ASCII that turns the letters after it, which
# one such locale reads as a letter, is said as its bytes from each.
shown="RUSTC_WRAPPER is set where this was asked, to «\$'/a/wrap\\342\\200\\2567=cr-parw'»"
for locale in C C.UTF-8; do
  orders
  LC_ALL=${locale} RUSTC_WRAPPER=$'/a/wrap\xe2\x80\xae7=cr-parw' ran
  logged holds "${shown}, and is left set: cargo compiles by it" \
    "a wrapper named with a mark that turns its letters is said as its bytes under ${locale}"
done

# So with the address main is fetched from, a folder here whose name
# holds a newline: it is said so as named and as git reads it.
far=${work}/far$'\n'from-rc=7
git clone -q --bare "${work}/origin" "${far}"
orders
WRITERS_GATE_FROM=${far} ran
ends 0 "${every}" "a run that fetches main from a folder named over two lines says no step of its"
shown="\$'${work}/far\\nfrom-rc=7'"
logged holds "WRITERS_GATE_FROM names ${shown}: main is fetched from there" \
  "a place named over two lines is said on one"
line="main is fetched from ${shown}, as git reads ${shown} by this checkout's"
logged holds "${line} and this account's settings" "and so as git reads it"

# What git says of a place it can't fetch from names the place as it
# was handed, so each line of git's is said as git's: the second line
# of a place named over two would read as the gate's own. Git writes
# a carriage return there as a question mark and a byte past ASCII
# as it is, so a line that holds one is said as bash writes it, read
# byte by byte whatever locale the asking shell holds. An empty line
# of git's is left out.
orders
WRITERS_GATE_FROM=${work}/nowhere$'\n'from-rc=7 ran
if [[ "${code} ${ended}" != "1 rc=no-main" || -n ${steps} ]]; then
  echo "FAIL a run that can't fetch main from a place named over two lines says no step of" \
    "its: it ended ${code} and ${ended}, its steps ${steps}, and its log: ${log}" >&2
  failed=1
fi
logged holds "git said: fatal: '${work}/nowhere" "what git says of such a place is said as git's"
logged holds "git said: from-rc=7' does not appear to be a git repository" "each line of it"
logged holds "git said: fatal: Could not read from remote repository." "to its last"
logged lacks "git said: " "an empty line of git's is left out"
shown="'${work}/nowhere?\\342\\200\\2567=cr-morf\\' does not appear to be a git repository'"
for locale in C C.UTF-8; do
  orders
  LC_ALL=${locale} WRITERS_GATE_FROM=${work}/nowhere$'\r\xe2\x80\xae'7=cr-morf ran
  logged holds "git said: \$'fatal: \\${shown}" \
    "a line of git's with a mark that turns it is said as its bytes under ${locale}"
done

# What cargo says as it lists the test programs is said as cargo's:
# a line of its own there would read as a step's end.
orders
echo "lib-rc=1 seconds=0 ended 00:00:00" > "${STUB}/metadata-says"
ran
logged holds "cargo said: lib-rc=1 seconds=0 ended 00:00:00" \
  "a line cargo says as it lists the test programs is said as cargo's"
[[ " ${steps}" != *" lib-rc=1 "* ]] || {
  echo "FAIL and it reads as no step of the run: ${steps}" >&2
  failed=1
}
finish
