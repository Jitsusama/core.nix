#!/usr/bin/env bash
# The cases of scripts/writers-gate.sh, a writer's own run of a head
# before it merges, in repositories made here and with programs that
# stand in for nix, nix-offload and cargo: each stand-in keeps what it
# was asked and answers as the case orders, so a case reads what the
# run asked for and what it said of the answers. The stand-in for
# cargo also keeps the commit and the state of the tree it was run
# in, and counts a test program for each file under tests/ there.
# What they hold: that the run's steps are red-first and cargo's
# tests and no other, with no lint, no type-check and no build in nix
# asked for; that the tests and their count are the head's tree's,
# with nothing changed there, and the log says what main gained
# since is not run against it; that a red test or a test program
# that said nothing is a red, what the run refuses, that red-first
# is handed no main but the one fetched, that a main that can't be
# fetched ends the run, that the log says what the shell that asked
# named for it and no key of an address, and that red-first's own
# word of why a head isn't read as a taking back is kept, and no
# other's.
#
# Long because each case runs in the one repository and with the one
# set of stand-ins made at the top: split, each half would make them
# again.
#
#   writers-gate-test.sh RUN
set -euo pipefail

usage="writers-gate-test.sh RUN"
gate=$(realpath "${1:?Name the run: ${usage}}")
# The folder the run lies in, where red-first lies beside it: kept
# before the kit below names a copy of the run where a crate under a
# folder is asked of.
beside_run=${gate%/*}
# A shell that names a main or a cargo to red-first, or a place to
# fetch main from, names none to these cases.
unset RED_FIRST_MAIN RED_FIRST_CARGO WRITERS_GATE_FROM
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

# The stand-ins, first on the path, as writers-gate-stand-ins.sh
# makes them: STUB names the folder a case's orders lie in.
# shellcheck source=scripts/writers-gate-stand-ins.sh
source "$(dirname "${BASH_SOURCE[0]}")/writers-gate-stand-ins.sh"

# A branch cut at a commit, to lay a head on.
cut_at() {
  git checkout -q -b "$1" "$2"
}

# The repository: a main, and the heads cut on it.
seasoned_at "${work}/origin"
mkdir -p scripts src tests
# The stand-in for red-first says which main and which cargo it was
# named, a word of why as red-first opens one, on the other stream,
# unless the case orders it calm, and its last line. A shell's hook
# says the same words first, further along its line. The opening is
# red-first's own, which the script beside the run must hold, so
# these words are tied to those: the run keeps the line that opens
# with them, not the first that holds them anywhere.
why="red-first: HEAD isn't read as one that only takes main back"
if ! grep -qF "echo \"${why}, since " "${beside_run}/red-first.sh"; then
  echo "FAIL red-first.sh beside the run opens its word of why as the run reads it: ${why}" >&2
  failed=1
fi
# The two lines the run keeps beside are tied so too, to words
# red-first's reader of Rust holds: what it says of a name the plain
# reading alone has, and of a file the reader lost its place in.
alone_said=' is named by the plain reading alone"'
lost_said='" is read here with no place kept in it: '
# And the words a case that only changed file is said in, which the
# run looks for where the tests ran.
moved_said='echo "moved, the same words in another file: '
for words in "${alone_said}" "${lost_said}" "${moved_said}"; do
  if ! grep -qF "${words}" "${beside_run}"/red-first{,-reads-rust}.sh; then
    echo "FAIL red-first beside the run says a line the run keeps as the run reads it: ${words}" >&2
    failed=1
  fi
done
cat > scripts/red-first.sh << EOF
echo "a hook says: ${why}, since a hook said so."
[[ -e \${STUB}/calm ]] || echo "${why}, since this stands in; it is judged." >&2
echo "main named by \${RED_FIRST_MAIN-nothing}, cargo by \${RED_FIRST_CARGO-nothing}"
echo "src/tests.rs: draft is named by the plain reading alone"
echo "a hook says: draft is named by the plain reading alone, it says"
echo "red-first: src/ahead.rs is read here with no place kept in it: it stands in." >&2
[[ ! -f \${STUB}/moved ]] || cat "\${STUB}/moved"
echo "0 red first, 0 pins that passed before. Named by the plain reading alone: 1."
EOF
printf '%s\n' '[package]' 'name = "fixture"' > Cargo.toml
echo 'pub fn lent() {}' > src/lib.rs
echo '#[test] fn holds() {}' > tests/held.rs
git add scripts src tests Cargo.toml
main=$(commit "a main")
# The heads. One that changes the library.
cut_at plain "${main}"
echo 'pub fn plain() {}' >> src/lib.rs
git add src
plain=$(commit "a head that changes the library")
# One whose last commit says it was made an hour before these cases.
cut_at aged "${main}"
echo 'pub fn aged() {}' >> src/lib.rs
git add src
hour_ago=$(($(date +%s) - 3600))
aged=$(GIT_COMMITTER_DATE="@${hour_ago} +0000" commit "a head an hour old")
TZ=UTC0 printf -v aged_said '%(%FT%TZ)T' "${hour_ago}"
# One whose last commit is dated two hours after these cases began.
cut_at ahead "${main}"
echo 'pub fn ahead() {}' >> src/lib.rs
git add src
ahead=$(GIT_COMMITTER_DATE="@$((hour_ago + 10800)) +0000" commit "a head dated two hours on")
# A main that gained a test program since `plain` was cut, which the
# head's tree doesn't hold.
cut_at more "${main}"
echo '#[test] fn more() {}' > tests/more.rs
git add tests
more=$(commit "a main that gained a test program")
git checkout -q main
# The same repository once main gained it, to fetch main from.
git clone -q "${work}/origin" "${work}/later-origin" 2> /dev/null
git -C "${work}/later-origin" checkout -q -B main "${more}"

# The run, in a checkout cloned of `from` and standing on no branch,
# asked of the sha after it: `code` is how it ended, `log` its log and
# `cargos` what cargo was asked.
code=0
log=
cargos=
# Where the run is told to keep its target folders.
target=${work}/target
# Where cargo was run: `tests_ran` how often for a test or the count
# of programs, `tests_elsewhere` how many of those anywhere but at the
# commit named with nothing changed or untracked there.
tests_ran=0
tests_elsewhere=0
ran_at() {
  local lines=
  [[ ! -f ${STUB}/cargo-at ]] || lines=$(grep -E ' (test|metadata) ' "${STUB}/cargo-at") || lines=
  tests_ran=$(grep -c . <<< "${lines}") || tests_ran=0
  tests_elsewhere=$(grep -c -v "^$1 left=0 " <<< "${lines}") || tests_elsewhere=0
  [[ -n ${lines} ]] || tests_elsewhere=0
}
# Whether each of cargo's five test askings kept its build under the
# folder named, and none anywhere else.
built_under() {
  local kept elsewhere lines=""
  [[ ! -f ${STUB}/cargo-kept ]] || lines=$(grep -E ' test ' "${STUB}/cargo-kept") || lines=
  kept=$(grep -c . <<< "${lines}") || kept=0
  elsewhere=$(grep -c -v -E "^$1/(lib|rest) " <<< "${lines}") || elsewhere=0
  [[ -n ${lines} ]] || elsewhere=0
  if [[ "${kept} ${elsewhere}" != "5 0" ]]; then
    echo "FAIL $2: cargo was asked ${kept} times for a test," \
      "${elsewhere} of them built anywhere but under ${1}" >&2
    cut -c1-160 "${STUB}/cargo-kept" >&2
    failed=1
  fi
}
# Whether every test and the count ran at the commit named, six
# askings of cargo in all.
tests_at() {
  ran_at "$1"
  if [[ "${tests_ran} ${tests_elsewhere}" != "6 0" ]]; then
    echo "FAIL $2: cargo was asked ${tests_ran} times for a test or the count," \
      "${tests_elsewhere} of them anywhere but at ${1:0:12} with nothing left there" >&2
    cut -c1-160 "${STUB}/cargo-at" >&2
    failed=1
  fi
}
ran() {
  local from=$1
  shift
  rm -rf "${work}/run" "${work}/out"
  git clone -q "${from}" "${work}/run" 2> /dev/null
  git -C "${work}/run" checkout -q --detach
  attempt "$@"
}
attempt() {
  code=0
  cd "${work}/run"
  WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${target}" \
    bash "${gate}" "$@" > "${work}/said" 2>&1 || code=$?
  cd "${work}"
  log=$(< "${work}/said")
  [[ ! -f ${work}/out/gate-${1:0:8}.log ]] || log+=$(< "${work}/out/gate-${1:0:8}.log")
  cargos=
  [[ ! -f ${STUB}/cargo ]] || cargos=$(< "${STUB}/cargo")
}
# Whether the run ended as meant and `words` stand in `where`, or, with
# `lacks`, don't.
check() {
  local meant=$1 has=$2 where=$3 words=$4 why=$5 found=has
  [[ ${where} == *"${words}"* ]] || found=lacks
  if [[ ${code} != "${meant}" || ${found} != "${has}" ]]; then
    echo "FAIL ${why}: it ended ${code}, and what was read ${found} «${words}»: ${where}" >&2
    echo "its log: ${log}" >&2
    failed=1
  fi
}

# The run of a head: its steps and no other, the tests and their
# count at the head, red-first's lines, and the one line that says
# the head and its base.
orders
ran "${work}/origin" "${plain}"
check 0 has "${log}" $'\n'"head ${plain} base ${main} tip none targets under ${target}/gate"$'\n' \
  "the log says the head, its base and where its targets are kept, in one line"
program=$(git hash-object --no-filters -- "${gate}")
check 0 has "${log}" $'\n'"program ${program}"$'\n' \
  "and which text ran, as git names the file's content"
steps=$(grep -o '^[a-z-]*-rc=[0-9]*' "${work}/out/gate-${plain:0:8}.log" | LC_ALL=C sort | tr '\n' ' ') ||
  steps=
if [[ ${steps} != "doc-rc=0 lib-build-rc=0 lib-rc=0 red-first-rc=0 rest-build-rc=0 rest-rc=0 " ]]; then
  echo "FAIL the run's steps are red-first, the library's tests, the rest and the doc tests," \
    "each built and run, and no other: ${steps}" >&2
  failed=1
fi
others=$(grep -c -v -E '^(test|metadata) ' "${STUB}/cargo") || others=0
if [[ ${others} != 0 || -e ${STUB}/offload || -e ${STUB}/nix-else ]]; then
  echo "FAIL the run asks cargo for its tests and their list alone, and nix for no build:" \
    "${others} other askings of cargo" >&2
  cut -c1-160 "${STUB}/cargo" >&2
  failed=1
fi
tests_at "${plain}" "every test and the count run at the head, with nothing changed there"
built_under "${work}/target/gate" "and the tests are built under the target folder named"
check 0 has "${log}" "tests: programs 4 of 4 listed, passed 10, failed 0" "the tests are counted"
check 0 has "${log}" "0 red first, 0 pins that passed before. Named by the plain reading alone: 1." \
  "red-first's last line is kept, its count of names the plain reading alone has with it"
check 0 has "${log}" $'\n'"src/tests.rs: draft is named by the plain reading alone"$'\n' \
  "and each line that says such a name"
check 0 has "${log}" $'\n'"red-first: src/ahead.rs is read here with no place kept in it: it stands in."$'\n' \
  "and each that says a file red-first's reader lost its place in"
check 0 lacks "${log}" "it says" "and no line that holds those words and ends otherwise"
check 0 has "${log}" $'\n'"${why}, since this stands in; it is judged."$'\n' \
  "and its word of why a head isn't read as a taking back, a line of its own"
check 0 lacks "${log}" "a hook said so" "and no line that holds those words further along"
check 0 lacks "${log}" "RED_FIRST_MAIN was set" "a run asked with no main named says nothing of one"
check 0 lacks "${log}" "WRITERS_GATE_FROM" "nor of a place named for main, where it is origin"
check 0 has "${log}" "main is fetched from ${work}/origin, as git reads origin by" \
  "and it says the address git reads origin as"
check 0 lacks "${log}" "RED_FIRST_CARGO" "nor of a cargo named to red-first"
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=0 ]]; then
  echo "FAIL a run that ended well says rc=0 in its rc file: ${said_rc}" >&2
  failed=1
fi
# Whatever takes the run as a pass reads its end from the log, whose
# last line is the run's own `rc=`: `rc.txt` is the folder's, and a
# later head's run in that folder writes over it.
closed=$(tail -n 1 "${work}/out/gate-${plain:0:8}.log")
if [[ ${closed} != rc=0 ]]; then
  echo "FAIL a run that ended well closes its log with rc=0: ${closed}" >&2
  failed=1
fi
# A second run in that folder reads nothing the first left: its `rc`
# is gone before a step of the next runs.
orders
attempt "${plain}"
check 0 has "${log}" "tests: programs 4 of 4 listed, passed 10, failed 0" \
  "a run in a folder used before runs as the first did"
if [[ -e ${STUB}/stale ]]; then
  echo "FAIL the last run's rc is gone before a step of the next runs: it stood" >&2
  failed=1
fi
# Asked as text, as a machine asks main's copy, the run names the same
# content as the file's: a shell drops the file's last newline as it
# reads the text, and the run puts it back before it names it.
orders
text=$(< "${gate}")
code=0
cd "${work}/run"
WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${target}" \
  bash -c "${text}" writers-gate.sh "${plain}" > "${work}/said" 2>&1 || code=$?
cd "${work}"
log=$(< "${work}/said")$(< "${work}/out/gate-${plain:0:8}.log")
check 0 has "${log}" $'\n'"program ${program}"$'\n' \
  "a run asked as text names the content of the file the text was read from"

# A main named to red-first where the run is asked is named to no
# step of it, and the log says so: handed on, it would have a head
# read against whatever line the shell named.
orders
RED_FIRST_MAIN=theirs RED_FIRST_CARGO="" ran "${work}/origin" "${plain}"
check 0 has "${log}" "RED_FIRST_MAIN was set where this was asked, to «theirs», and is unset here" \
  "a run asked with a main named to red-first says which, and that it is unset"
check 0 lacks "${log}" "RED_FIRST_CARGO" \
  "and a cargo named as nothing, which red-first reads as none named, is not said"
named="nothing kept"
[[ ! -f ${work}/out/red-first.out ]] || named=$(< "${work}/out/red-first.out")
check 0 has "${named}" "main named by nothing" "and red-first is named none"

# A red-first that says no word of why leaves its last line alone in
# the log, and the run ends as its steps did. And what the shell
# that asked names for the run is said: a cargo for red-first, which
# is handed on, a main named as nothing, and where main is fetched
# from. A place main can't be fetched from ends the run before a
# step: one that went on would read the head against the main its
# checkout last held.
orders
: > "${STUB}/calm"
RED_FIRST_MAIN="" RED_FIRST_CARGO=cargo WRITERS_GATE_FROM="${work}/origin" \
  ran "${work}/origin" "${plain}"
check 0 has "${log}" "0 red first, 0 pins that passed before." \
  "a red-first that says no word of why has its last line kept"
check 0 lacks "${log}" "isn't read as one that only takes main back" "and no word of why beside it"
check 0 has "${log}" "RED_FIRST_MAIN was set where this was asked, to «», and is unset here" \
  "a main named as nothing is said as set and unset"
check 0 has "${log}" "RED_FIRST_CARGO names cargo: red-first runs that as cargo" \
  "a cargo named to red-first is said"
check 0 has "${log}" "WRITERS_GATE_FROM names ${work}/origin: main is fetched from there" \
  "and so is where main is fetched from, where it isn't origin"
named="nothing kept"
[[ ! -f ${work}/out/red-first.out ]] || named=$(< "${work}/out/red-first.out")
check 0 has "${named}" "main named by nothing, cargo by cargo" "and the cargo is handed on"
orders
WRITERS_GATE_FROM="${work}/nowhere" ran "${work}/origin" "${plain}"
check 1 has "${log}" "main can't be fetched from ${work}/nowhere, so nothing here says what main holds" \
  "a main that can't be fetched ends the run"
check 1 lacks "${log}" "-rc=" "before any step of it"
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=no-main ]]; then
  echo "FAIL a run that couldn't fetch main says so in its rc file: ${said_rc}" >&2
  failed=1
fi
# An address handed for main that names someone and a key before its
# host is said without them, in each line that says it.
orders
WRITERS_GATE_FROM="https://someone:a-key@127.0.0.1:1/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" "main can't be fetched from https://127.0.0.1:1/main, so nothing here says" \
  "a main that can't be fetched from an address handed with a key ends the run"
check 1 has "${log}" "WRITERS_GATE_FROM names https://127.0.0.1:1/main: main is fetched from there" \
  "and the address is said without who it names"
check 1 lacks "${log}" "a-key" "and the key is in no line of the log"
# The host is read where curl reads it: after the last @ before the
# first slash, question mark or hash. A key that holds an @ is so
# left out whole by each line the gate itself says, and by git's
# own word of the fetch, which leaves a key out only as far as its
# first @. An address whose @ stands past a question mark or a hash
# and before any slash is read as two hosts by git and by curl, and
# a key that holds either mark looks the same: it is not said.
orders
WRITERS_GATE_FROM="https://someone:a=k@ey@127.0.0.1:1/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" "main can't be fetched from https://127.0.0.1:1/main, so nothing here says" \
  "a key that holds an @ is left out whole where the gate says main can't be fetched"
check 1 has "${log}" "WRITERS_GATE_FROM names https://127.0.0.1:1/main: main is fetched from there" \
  "and where it says what the asking shell named"
check 1 lacks "${log}" "ey@127.0.0.1" "and git's own word of the fetch says no tail of it"
orders
WRITERS_GATE_FROM="https://127.0.0.1:1?@host.invalid/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "an address whose @ stands past a question mark and before any slash is not said"
check 1 lacks "${log}" "WRITERS_GATE_FROM names https://host.invalid/main" \
  "and no line of the gate's says main is fetched from a host it wasn't asked of"
orders
WRITERS_GATE_FROM="https://someone:a=k?ey@127.0.0.1:1/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" "main can't be fetched from an address not said: an @ stands past its host's end, so" \
  "a key that holds a question mark is not said where the gate says main can't be fetched"
check 1 lacks "${log}" "a=k" "and no part of the key is in any line of the log"
# An address git hands to a helper of its own is the helper's to
# read: where an @ stands in it the log names the helper and says
# no more of it, and where none does it is said as handed, so the
# log still says where main was asked for. The helper here says
# the address it was handed, as one may.
printf '#!%s\n' "${BASH}" > "${work}/bin/git-remote-far"
cat >> "${work}/bin/git-remote-far" << 'FAR'
echo "far was handed $2" >&2
exit 1
FAR
chmod +x "${work}/bin/git-remote-far"
orders
WRITERS_GATE_FROM="far::someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "WRITERS_GATE_FROM names an address not said: an @ stands in what git hands its helper far: main is" \
  "an address handed to a helper of git's with an @ in it is not said but for the helper"
check 1 has "${log}" $'\n'"git said: far was handed host.invalid/main" \
  "what the helper says of the fetch is kept, without who stood before an @ in it"
check 1 lacks "${log}" "a-key" "and the key in it is in no line of the log"
orders
WRITERS_GATE_FROM="far::host.invalid/main" ran "${work}/origin" "${plain}"
rm -f "${work}/bin/git-remote-far"
check 1 has "${log}" "WRITERS_GATE_FROM names far::host.invalid/main: main is fetched from there" \
  "an address handed to a helper with no @ in it is said as handed"
check 1 has "${log}" "main can't be fetched from far::host.invalid/main, so nothing" \
  "in each line that says it"
# A helper's name may open with a digit, and a scheme git doesn't
# know is a helper's too: neither is said where an @ stands before
# its host's end.
orders
WRITERS_GATE_FROM="9far::someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" "an address not said: an @ stands in what git hands its helper 9far: main is" \
  "a helper whose name opens with a digit is read as one"
check 1 lacks "${log}" "a-key" "and the key handed it is in no line of the log"
orders
WRITERS_GATE_FROM="nope://someone:a-key@host.invalid/main" ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: an @ or a percent sign stands before its host's end: main is" \
  "an address of a scheme that is neither curl's nor ssh's is not said where an @ stands in it"
check 1 lacks "${log}" "a-key" "and its key is in no line of the log"
# A shell that has git trace its askings has git say each address
# it is handed, whole: an address the gate doesn't say is named as
# one there too, so no reading of its host is laid in the log, and
# the key of one it does say is left out.
orders
GIT_TRACE=1 WRITERS_GATE_FROM="https://someone:a=k?ey@127.0.0.1:1/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "ls-remote --get-url 'an address not said'" \
  "git's own trace of an asking is kept, with an address that isn't said named as one"
check 1 has "${log}" "fetch -q --no-tags 'an address not said'" \
  "as is its trace of the fetch"
check 1 lacks "${log}" "a=k" "so a traced run lays no part of the key in the log"
check 1 lacks "${log}" "127.0.0.1:1/main" "nor a host that only one reading of the address names"
if ls "${work}"/out/fetch-*.words > /dev/null 2>&1; then
  echo "FAIL git's own words of an asking are left in no file once they are read" >&2
  failed=1
fi
# Git hands ssh all that stands before an ssh address's first slash,
# and ssh reads its host after the last @ there, a question mark
# before it or none; in ssh's short form, before the first colon.
# The ssh here says who it was asked for, as ssh's own words do, and
# runs what it was asked to run on this machine.
mkdir -p "${work}/far"
printf '#!%s\n' "${BASH}" > "${work}/far/ssh"
cat >> "${work}/far/ssh" << 'SSH'
at=
asks=
for word; do
  at=${asks}
  asks=${word}
done
echo "${at}: a word of ssh's own" >&2
echo "asked as ssh://${at#*:}/ here" >&2
printf 'ssh://wh\377o@far.invalid/ is told too\n' >&2
echo "who@far.invalid: an @ of ssh's own" >&2
echo "what stood as [kestrel.invalid]@ is told" >&2
eval "exec git ${asks#git-}"
SSH
chmod +x "${work}/far/ssh"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://someone:a=k?ey@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names ssh://host.invalid/main: main is fetched from there" \
  "an ssh address is said from the host ssh reads, past a key that holds a question mark"
check 1 has "${log}" $'\n'"git said: host.invalid: a word of ssh's own" \
  "and what ssh says of the fetch is kept, without who it was asked for"
check 1 has "${log}" $'\n'"git said: asked as ssh://host.invalid/ here" \
  "and a line that says an ssh address with part of a key before its host says the host alone"
check 1 lacks "${log}" "a=k" "so no part of the key is in any line of the log"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="a=k@ey@host.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:main: main is fetched from there" \
  "an address in ssh's short form is said from its host"
check 1 has "${log}" $'\n'"git said: host.invalid: a word of ssh's own" \
  "and what ssh says of that fetch is kept, without who it was asked for"
check 1 lacks "${log}" "a=k" "so no part of a key that stood before the host is in the log"
# Where no @ stands before the short form's first colon and one
# stands past it, git asks the host before that colon and hands it
# the rest as a path, so what stands before the @ may be a key: the
# address is not said, and git's own word of the path loses it. An
# @ in the path of one that names its host plainly is said as
# handed.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:a-key@host.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon before its @ is not said"
check 1 has "${log}" $'\n'"git said: someone: a word of ssh's own" \
  "git having asked ssh for the host before that colon"
check 1 lacks "${log}" "a-key" "and no line of the log holds what stood between the colon and the @"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@host.invalid:kept/a@b" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:kept/a@b: main is fetched from there" \
  "a short form that names its host plainly is said from it, an @ in its path with it"
# Git reads a percent sign and the two letters after it as one
# letter before it finds an ssh address's host, so one that holds
# such a sign before its first slash is not said, and the key is
# left out of ssh's words as git read it.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://a%2Dkey@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands before its host's end: main is" \
  "an ssh address with a percent sign before its host's end is not said"
check 1 has "${log}" $'\n'"git said: host.invalid: a word of ssh's own" \
  "and what ssh says of it is kept, without the key as git read it"
check 1 lacks "${log}" "a-key" "so the key is in no line as git read it"
check 1 lacks "${log}" "a%2Dkey" "nor as it was handed"
# Git asks the host that stands in brackets before an @, and not
# the one after it, so an ssh address with a bracket before an @ in
# its host is not said in either form, and no line names the host
# nothing was asked of; one whose brackets follow its @ names its
# host plainly and is said from it.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="[kestrel.invalid]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "a short form with a bracketed word before its @ is not said"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in the brackets"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after the @"
check 1 lacks "${log}" "[kestrel.invalid]@" "nor holds what stood before it as it was handed"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "nor is an ssh address whose host opens with one"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "git having asked the bracketed host there too"
check 1 lacks "${log}" "osprey.invalid" "and the host after its @ is in no line either"
check 1 lacks "${log}" "[kestrel.invalid]@" "nor what stood before it as it was handed"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@[kestrel.invalid]:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names [kestrel.invalid]:main: main is fetched from there" \
  "a short form whose brackets follow its @ is said from its host"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "and what ssh says of it is kept, without who it was asked for"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://who@[kestrel.invalid]/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names ssh://[kestrel.invalid]/main: main is fetched from there" \
  "as is an ssh address whose brackets follow its @"
# Git looks for the first @ with a bracket after it over the whole
# address, its path too, and asks the host in those brackets, so an
# address with one past its host's end is not said in either form,
# and what stood before that @ is left out of ssh's words.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://who@osprey.invalid/a=k@[kestrel.invalid]/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: an @ stands before a bracket past its host's end: main is" \
  "an ssh address with an @ and a bracket in its path is not said"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in those brackets"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host before the path"
check 1 lacks "${log}" "a=k" "nor holds what stood before that @"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="who@osprey.invalid:a=k@[kestrel.invalid]:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: an @ stands before a bracket past its host's end: main is" \
  "nor is a short form with an @ and a bracket past its first colon"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "git having asked the bracketed host there too"
check 1 lacks "${log}" "osprey.invalid" "and the host before the colon is in no line"
check 1 lacks "${log}" "a=k" "nor what stood between the colon and that @"
# A bracket that closes past the first colon holds the host git
# asks to its close, a port in it or an address of numbers: the
# short form is read to that close, so one with an @ after it is
# not said, and one that ends there is said from its host. Whoever
# stands before a bracketed host is left out of ssh's words.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="a=k@[kestrel.invalid:22]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "a short form whose brackets hold a colon and stand before an @ is not said"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host in the brackets, at the port there"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after the @"
check 1 lacks "${log}" "a=k" "nor holds what stood before the brackets"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://someone:a=k@[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "what ssh says of a bracketed host is kept, without who stood before the brackets"
check 1 lacks "${log}" "a=k" "so no part of a key before them is in the log"
# Only who stands before an @ with a bracket after it is left out
# so: a bracket after plain letters takes no letter out of ssh's
# words, and a key with a bracket in it before such an @ goes whole.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://o[1]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a bracket stands before an @ in its host: main is" \
  "an ssh address with a bracket after plain letters before its @ is not said"
check 1 has "${log}" $'\n'"git said: osprey.invalid: a word of ssh's own" \
  "and ssh's words keep every letter that stood before that bracket"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="o[1]@osprey.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" $'\n'"git said: osprey.invalid: a word of ssh's own" \
  "as do ssh's words of a short form with one"
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://a=k[x@[kestrel.invalid]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" $'\n'"git said: kestrel.invalid: a word of ssh's own" \
  "a key with a bracket in it before a bracketed host is left out whole"
check 1 lacks "${log}" "[x@" "so no tail of it is in the log"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="who@[2001:db8::1]:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names [2001:db8::1]:main: main is fetched from there" \
  "a short form whose brackets hold colons and follow its @ is said from its host"
check 1 has "${log}" $'\n'"git said: 2001:db8::1: a word of ssh's own" \
  "and what ssh says of it is kept, without who it was asked for"
# A bracket that opens an ssh address's host and closes past its
# first slash holds the host git asks, slash and all: not said.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://[kestrel.invalid/x]@osprey.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a bracket is open at its host's end: main is" \
  "an ssh address whose bracket closes past its first slash is not said"
check 1 lacks "${log}" "osprey.invalid" "and no line names the host after its @"
# Git reads the percent signs of an ssh address's path as well
# before it looks for that @ and bracket, so one with a percent
# sign past its host's end is not said either.
orders
GIT_SSH="${work}/far/ssh" \
  WRITERS_GATE_FROM="ssh://osprey.invalid/x%40%5Bkestrel.invalid%5D/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands past its host's end: main is" \
  "an ssh address with a percent sign in its path is not said"
check 1 has "${log}" "x@kestrel.invalid: a word of ssh's own" \
  "git having asked ssh for the host those signs wrote"
# Git reads a slash that a percent sign wrote before the @ as the
# host's end: it asks the host before that slash and hands on the
# rest as a path, the @ in it, so what stood between the slash and
# the @ is left out of git's word of that path.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://some%2Fone@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" \
  "names an address not said: a percent sign stands before its host's end: main is" \
  "an ssh address whose key holds a slash a percent sign wrote is not said"
check 1 has "${log}" $'\n'"git said: some: a word of ssh's own" \
  "git having asked ssh for the host before that slash"
check 1 lacks "${log}" "one@host.invalid" \
  "and git's word of the path holds nothing of what stood before the @"
# Nobody stands before an @ that opens an address, so nothing is
# left out for it, and an @ in what git says of the fetch stands.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="@host.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names host.invalid:main: main is fetched from there" \
  "an address with nobody before its @ is said from its host"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of that fetch stands as said"
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:@host.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon and then an @ is not said"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of it stands, nothing having stood between the colon and the @"
# Nor is an @ alone left out where a key ends in a slash that a
# percent sign wrote: git hands on the @ as the path's first letter.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://some%2F@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" $'\n'"git said: some: a word of ssh's own" \
  "an ssh address whose key ends in a slash so written asks the host before it"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "and an @ in what git says of that fetch stands, no key's tail being the @ alone"
# Nor where a key is a percent sign's writing of no letter at all,
# which read as git reads the others leaves the @ alone.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://%00@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "who@far.invalid: an @ of ssh's own" \
  "an @ in what git says stands where a key read by its percent signs is the @ alone"
check 1 lacks "${log}" "%00" "and the key is left out as it was handed"
# Ssh's short form is handed on as it stands, a percent sign in it
# no letter written otherwise: what stood between its colon and its
# @ is left out of git's words whole, not from a slash so written.
orders
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="someone:a%2Fkey@host.invalid:main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names an address not said: an @ stands past its host's end: main is" \
  "a short form with a colon before its @ and a percent sign between is not said"
check 1 lacks "${log}" "a%2F" "and git's word of its path holds no part of what stood before the @"
# What git says is sieved as bytes: a word with a byte that is no
# letter in the shell's tongue loses what stands before its host all
# the same, and the key handed with it. The run is in a tongue of
# many-byte letters where this shell has one, which it is asked
# itself, no other program being sure to be here; where it has
# none the case holds either way.
letters=C
for one in C.UTF-8 C.utf8 en_US.UTF-8 en_US.utf8; do
  if LC_ALL=${one} "${BASH}" -c "one=\$(printf '\\303\\251'); [[ \${#one} -eq 1 ]]" \
    2> /dev/null; then
    letters=${one}
    break
  fi
done
orders
LC_ALL=${letters} GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://a=k@ey@host.invalid/main" \
  ran "${work}/origin" "${plain}"
check 1 has "${log}" $'\n'"git said: ssh://far.invalid/ is told too" \
  "a word of a fetch that holds a byte of no letter is sieved all the same"
check 1 lacks "${log}" "a=k" "and the key handed with it is cut from those words too"
# A folder is no host: a colon past a slash opens no short form, so
# a folder's path that holds an @ and then a colon is said whole.
orders
WRITERS_GATE_FROM="${work}/who@far:off/nowhere" ran "${work}/origin" "${plain}"
check 1 has "${log}" "WRITERS_GATE_FROM names ${work}/who@far:off/nowhere: main is fetched from there" \
  "a folder whose path holds an @ and a colon is said whole"
check 1 has "${log}" "main can't be fetched from ${work}/who@far:off/nowhere, so nothing" \
  "in each line that says it"
check 1 has "${log}" "'${work}/who@far:off/nowhere' does not appear to be a git repository" \
  "git's own word of it among them"
# The line said where a head can't be had names where it was asked
# for as every other line does: main is fetched here, by that ssh,
# from an address that holds a key, and the head is in no repository.
orders
gone=0123456789abcdef0123456789abcdef01234567
GIT_SSH="${work}/far/ssh" WRITERS_GATE_FROM="ssh://someone:a-key@host.invalid${work}/origin" \
  ran "${work}/origin" "${gone}"
check 1 has "${log}" \
  "the head ${gone} can't be had from ssh://host.invalid${work}/origin, or can't be laid" \
  "a head that can't be had from an address handed with a key is said without the key"
check 1 has "${log}" $'\n'"git said: host.invalid: a word of ssh's own" \
  "and what ssh says of the run's fetches is kept as well"
check 1 lacks "${log}" "a-key" "and the key is in no line of the log"
check 1 lacks "${log}" "main can't be fetched" "with main fetched from there"
check 1 lacks "${log}" "-rc=" "and no step is run"
said_rc=$(< "${work}/out/rc")
if [[ ${said_rc} != rc=no-commit ]]; then
  echo "FAIL a run whose head can't be had says rc=no-commit in its rc file: ${said_rc}" >&2
  failed=1
fi

# The log says how old the head was as the run began, from its last
# commit's own date, and again as one figure beside the run's
# seconds: how long a head waits for its gate is counted nowhere
# else. The date is this shell's own reading of the second the
# commit was given, not git's, and the figure is held between this
# clock's reading before the run and after it.
orders
ahead_of=$(date +%s)
ran "${work}/origin" "${aged}"
behind=$(date +%s)
check 0 has "${log}" "the head's last commit is dated ${aged_said}, " \
  "the log says when the head's last commit was made"
waited=none
age_line=$'\n'"head-age=([0-9]+)"$'\n'
[[ ! ${log} =~ ${age_line} ]] || waited=${BASH_REMATCH[1]}
if [[ ${waited} == none ]] || ((waited < ahead_of - hour_ago || waited > behind - hour_ago)); then
  echo "FAIL the log says the head's age as the run began, by the clock around it: ${waited}" >&2
  failed=1
fi
check 0 has "${log}" ", ${waited} seconds before this run began" "the same figure in words"
# A head dated after the run began is said as that, and no figure
# is given beside the run's seconds for a count to take as an age.
orders
ran "${work}/origin" "${ahead}"
check 0 has "${log}" " seconds after this run began: its date or this machine's clock is wrong" \
  "a head dated after the run began is said as dated wrongly"
check 0 lacks "${log}" "head-age=" "and is given no age beside the run's seconds"
# A head another commit stands in for in the checkout is read as it
# is: git's replacing is set aside with the names it reads a
# repository by, so the gate judges the head asked of and none laid
# over it.
git -C "${work}/run" replace "${aged}" "${main}"
orders
attempt "${aged}"
check 0 has "${log}" "the head's last commit is dated ${aged_said}, " \
  "a head replaced in the checkout is read as it is, by its own date"
git -C "${work}/run" replace -d "${aged}" > /dev/null
# A git that doesn't list the names it reads a repository by leaves
# the gate none to set aside: it ends before it reads a thing.
real_git=$(command -v git)
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
[[ "\$*" != "rev-parse --local-env-vars" ]] || exit 1
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
orders
rm -f "${work}/out/gate-${aged:0:8}.log"
attempt "${aged}"
rm -f "${work}/bin/git"
check 2 has "${log}" "git doesn't list the names it reads a repository by, so none" \
  "a git that lists no names of its own ends the gate, saying so"
check 2 lacks "${cargos}" "test" "with no test run"
if [[ -e ${work}/out/gate-${aged:0:8}.log ]]; then
  echo "FAIL a git that lists no names of its own ends the gate before its log is begun" >&2
  failed=1
fi

# A red test is a red, named in the log; so is a test program that
# said no result.
orders
printf '%s\n' "test a_lend_is_refused ... FAILED" "test result: FAILED. 4 passed; 1 failed; 0 ignored" > "${STUB}/lib"
echo 101 > "${STUB}/rc-lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "test a_lend_is_refused ... FAILED" "a failed test is named in the log"
check 1 has "${log}" "tests: programs 4 of 4 listed, passed 9, failed 1" "and counted"
closed=$(tail -n 1 "${work}/out/gate-${plain:0:8}.log")
if [[ ${closed} != rc=1 ]]; then
  echo "FAIL a run that ended red closes its log with rc=1: ${closed}" >&2
  failed=1
fi
orders
echo "test result: ok. 2 passed; 0 failed; 0 ignored" > "${STUB}/rest"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "COUNT IS RED: 3 test programs said a result and cargo lists 4" \
  "a test program that said no result is a red"

# A case red-first says only changed file is looked for where the
# tests ran: a test of its name that passed, or one that should
# panic and did. Red-first asks it of no run, and what stands over
# it where it arrives is read by nothing else. A head with none
# says nothing of them.
orders
ran "${work}/origin" "${plain}"
check 0 lacks "${log}" "only changed file" "a head that moves no case says nothing of one"
orders
was="moved, the same words in another file:"
printf '%s\n' "${was} kept_whole" "${was} trips" "${was} twice" \
  "a hook says: ${was} said_by_a_hook" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" \
  "test share::trips - should panic ... ok" "test link::twice ... ignored" \
  "test share::twice ... ok" \
  "test result: ok. 4 passed; 0 failed; 1 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 0 has "${log}" "moved: 3 cases only changed file, by red-first's word, and a test of each name passed where the tests ran" \
  "cases that only changed file and ran where the tests ran are said and counted"
check 0 lacks "${log}" "MOVED IS RED" "and nothing is red"
# One that cargo ignored where the tests ran, and that passed
# nowhere, is a red, named apart: both of red-first's readings can
# miss an `#[ignore]` laid over a case as it moves, and a case they
# read as moved that ran nowhere is one that stopped running.
orders
printf '%s\n' "${was} kept_whole" "${was} left_out" "${was} slow_one" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" "test left_out ... ignored" \
  "test share::slow_one ... ignored, it is slow" \
  "test result: ok. 1 passed; 0 failed; 2 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "MOVED IS RED: 2 of the 3 cases that only changed file, by red-first's word, were ignored where the tests ran and passed nowhere: left_out slow_one" \
  "a case that only changed file and is ignored where the tests ran is a red, named"
check 1 lacks "${log}" "passed in no test program" "and it isn't said as one no program ran"
# One that no line of cargo's says passed is a red, named: a longer
# name that ends or begins as it does and a line a test wrote
# don't stand in for it, and a line of a shell's hook that holds
# red-first's words further along names no case.
orders
printf '%s\n' "${was} kept_whole" "${was} lost" "${was} never_built" \
  "a hook says: ${was} said_by_a_hook" > "${STUB}/moved"
printf '%s\n' "test share::tests::kept_whole ... ok" "test share::not_lost ... ok" \
  "test share::lost_too ... ok" "it says: test lost ... ok" \
  "test result: ok. 5 passed; 0 failed; 0 ignored" > "${STUB}/lib"
ran "${work}/origin" "${plain}"
check 1 has "${log}" "MOVED IS RED: 2 of the 3 cases that only changed file, by red-first's word, passed in no test program where the tests ran: lost never_built" \
  "a case that only changed file and no test program ran is a red, named"
check 1 lacks "${log}" "said_by_a_hook" "and a hook's line names none"

# The tests are the head's own: a test program main gained since the
# head was cut is neither run nor counted, and the log says what that
# leaves unrun.
orders
ran "${work}/later-origin" "${plain}"
check 0 has "${log}" \
  "the tests run at the head ${plain:0:12}: what main gained since ${main:0:12} is not run against it" \
  "the log says the tests are the head's and what that leaves unrun"
check 0 has "${log}" "tests: programs 4 of 4 listed, passed 10, failed 0" \
  "and a test program main gained since is neither run nor counted"
tests_at "${plain}" "every test and the count run at the head"
# Another repository, to see that no run moves it: where it stands,
# on which branch, and that nothing is written where git would read
# borrowed objects from.
git clone -q "${work}/later-origin" "${work}/theirs" 2> /dev/null
theirs_on=$(git -C "${work}/theirs" symbolic-ref -q HEAD) || theirs_on=detached
theirs_stood=$(git -C "${work}/theirs" rev-parse HEAD)
theirs_as_made() {
  local on at
  on=$(git -C "${work}/theirs" symbolic-ref -q HEAD) || on=detached
  at=$(git -C "${work}/theirs" rev-parse HEAD)
  if [[ "${on} ${at}" != "${theirs_on} ${theirs_stood}" ||
    -e ${work}/theirs/.git/objects/info/alternates ]]; then
    echo "FAIL $1: it stands ${on} at ${at}" >&2
    failed=1
  fi
}
# The run's checkout taken back to main, so the run after it lays its
# head there anew: a case of what the asking shell hands git would
# pass by a run that asked git to lay nothing.
back_to_main() {
  git -C "${work}/run" checkout -q --detach "${main}"
}
# What git reads from the asking shell in place of the folder it is
# asked in is unset: a run asked with GIT_DIR naming another
# repository lays its head in its own all the same, and
# says which it found set.
orders
back_to_main
GIT_NO_REPLACE_OBJECTS=1 GIT_DIR="${work}/theirs/.git" attempt "${plain}"
check 0 has "${log}" "set where this was asked, and unset here: GIT_DIR: git answers" \
  "a run asked with GIT_DIR set says so and runs in its own checkout"
check 0 lacks "${log}" "GIT_NO_REPLACE_OBJECTS" \
  "and the one of git's names the run sets itself is not said as unset"
tests_at "${plain}" "and its tests run at the head in its own checkout"
theirs_as_made "a repository GIT_DIR named where the run was asked is left as it was"
# So is a setting the shell hands git: with a folder of hooks handed
# by GIT_CONFIG_COUNT, a program of the shell's choosing would run at
# each laying of a checkout. Git reads no work tree from a handed
# setting, so none is handed here. The hook is run once by hand first,
# so the case can't pass by a hook that never runs.
orders
mkdir -p "${work}/hooks"
printf '#!/bin/sh\necho ran >> "%s/hooked"\n' "${work}" > "${work}/hooks/post-checkout"
chmod +x "${work}/hooks/post-checkout"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0="${work}/hooks" \
  git clone -q "${work}/theirs" "${work}/shown" 2> /dev/null
rm -rf "${work}/shown"
if [[ ! -e ${work}/hooked ]]; then
  echo "FAIL a folder of hooks handed as a setting runs its hook where git is asked plainly" >&2
  failed=1
fi
rm -f "${work}/hooked"
back_to_main
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0="${work}/hooks" \
  attempt "${plain}"
check 0 has "${log}" "and unset here: GIT_CONFIG_COUNT: git answers" \
  "a run asked with a setting handed git says so and runs in its own checkout"
tests_at "${plain}" "and its tests run at the head in its own checkout"
if [[ -e ${work}/hooked ]]; then
  echo "FAIL a folder of hooks a handed setting named runs no hook as the run lays a checkout" >&2
  failed=1
fi
# And a namespace the shell names, by itself: with one named, main as
# fetched from a folder would not be found. The names are git's own
# list, not one kept here by hand.
orders
back_to_main
GIT_NAMESPACE=elsewhere attempt "${plain}"
check 0 has "${log}" "and unset here: GIT_NAMESPACE: git answers for the checkout this is run in" \
  "a run asked with a namespace named says so and runs in its own checkout"
tests_at "${plain}" "and its tests run at the head in its own checkout"
# The six names the gate set aside by hand before it asked git for
# its list are set aside still, whatever git lists: one that listed
# fewer would hand GIT_DIR through. The git here lists what
# `git-lists` holds.
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
if [[ "\$*" == "rev-parse --local-env-vars" ]]; then
  cat "${work}/git-lists"
  exit 0
fi
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
echo GIT_CONFIG_COUNT > "${work}/git-lists"
orders
back_to_main
GIT_DIR="${work}/theirs/.git" attempt "${plain}"
check 0 has "${log}" "set where this was asked, and unset here: GIT_DIR: git answers" \
  "a run asked with GIT_DIR set, of a git that doesn't list it, says so and runs in its own checkout"
tests_at "${plain}" "and its tests run at the head in its own checkout"
theirs_as_made "and the repository GIT_DIR named is left as it was"
# A line of git's list that is no name of git's is unset on nobody's
# word: the run ends before it reads a thing, saying which.
printf '%s\n' GIT_DIR PATH > "${work}/git-lists"
orders
attempt "${plain}"
rm -f "${work}/bin/git" "${work}/git-lists"
check 2 has "${log}" "git lists PATH among the names it reads a repository by, which is no name" \
  "a git that lists a name that is none of git's ends the gate, saying so"
check 2 lacks "${cargos}" "test" "with no test run"
# Where main is fetched from is said as git reads it: the address
# is the checkout's and the account's settings' to say, one that
# rewrites another among them, and a name or a key that stands
# before the host in it is left out of the log.
orders
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
git -C "${work}/run" config "url.${work}/later-origin.insteadOf" "${work}/origin"
attempt "${plain}"
check 0 has "${log}" "main is fetched from ${work}/later-origin, as git reads origin by" \
  "an address the checkout's settings rewrite is said as git reads it"
git -C "${work}/run" config --unset "url.${work}/later-origin.insteadOf"
git -C "${work}/run" config remote.origin.url "https://someone:a-key@127.0.0.1:1/main"
orders
attempt "${plain}"
check 1 has "${log}" "main is fetched from https://127.0.0.1:1/main, as git reads origin by" \
  "an address that names someone before its host is said without them"
check 1 lacks "${log}" "a-key" "and the key that stood there is in no line of the log"
git -C "${work}/run" config remote.origin.url "a-key@host.invalid:main"
orders
GIT_SSH="${work}/far/ssh" attempt "${plain}"
check 1 has "${log}" "main is fetched from host.invalid:main, as git reads origin by" \
  "an address in ssh's short form that the checkout names is said from its host"
check 1 has "${log}" $'\n'"git said: host.invalid: a word of ssh's own" \
  "and what ssh says of its fetch is kept, without who the checkout's address names"
check 1 lacks "${log}" "a-key" "so the key the checkout's address holds is in no line of the log"
# Where git can't say the address, the line says so and names
# nothing. The git here can't say the address.
orders
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
git -C "${work}/run" checkout -q --detach
printf '#!%s\n' "${BASH}" > "${work}/bin/git"
cat >> "${work}/bin/git" << GIT
if [[ "\$1 \$2" == "ls-remote --get-url" ]]; then
  exit 1
fi
exec "${real_git}" "\$@"
GIT
chmod +x "${work}/bin/git"
attempt "${plain}"
check 0 has "${log}" "main is fetched from an address git couldn't say, as git reads origin by" \
  "an address git can't say is said to be one, and the run goes on"
# And the key of an address handed is left out of git's own words
# where git can't say the address back: the trace is of the fetch.
orders
GIT_TRACE=1 WRITERS_GATE_FROM="a=k@ey@host.invalid:main" GIT_SSH="${work}/far/ssh" \
  attempt "${plain}"
rm -f "${work}/bin/git"
check 1 has "${log}" "fetch -q --no-tags host.invalid:main" \
  "git's trace of a fetch from an address it couldn't say back is kept, without the key handed"
check 1 lacks "${log}" "a=k" "and no part of that key is in any line of the log"

# What it refuses: a sha that isn't whole, a word too many, and a
# checkout standing on a branch at another commit, which is somebody's
# work. One standing on a branch at the head itself is run.
orders
ran "${work}/origin" "${plain:0:12}"
check 2 has "${log}" "${plain:0:12} isn't a whole sha" "a short sha is refused"
ran "${work}/origin" "${plain}" "${plain}"
check 2 has "${log}" "it takes a head and nothing else" "a word too many is refused"
# Read from stdin, a run has no text of its own to name, and nothing
# takes a run that names no copy as a pass: it is refused before it
# lays a folder, and told the call that asks main's copy as a string.
code=0
cd "${work}/run"
WRITERS_GATE_OUT="${work}/out" CARGO_TARGET_DIR="${target}" \
  bash -s -- "${plain}" < "${gate}" > "${work}/said" 2>&1 || code=$?
cd "${work}"
log=$(< "${work}/said")
check 2 has "${log}" "this run can't read which copy of the gate it is, as one read from stdin can't" \
  "a run read from stdin, which can't name its own text, is refused"
check 2 has "${log}" "scripts/writers-gate.sh)\" writers-gate.sh ${plain}\`" \
  "and told the call that asks main's copy as a string, at its own head"
if [[ -e ${work}/out ]]; then
  echo "FAIL a run refused for naming no copy lays nothing: its folder stands" >&2
  failed=1
fi
rm -rf "${work}/run" "${work}/out"
git clone -q "${work}/origin" "${work}/run" 2> /dev/null
attempt "${plain}"
check 2 has "${log}" "stands on main, which isn't ${plain:0:12}" "a checkout on a branch at another commit is refused"
stood=$(git -C "${work}/run" symbolic-ref -q --short HEAD) || stood="no branch"
if [[ ${stood} != main ]]; then
  echo "FAIL a refused checkout is left on its branch: it stands on ${stood}" >&2
  failed=1
fi
orders
attempt "${main}"
check 0 has "${log}" "head ${main} base ${main} tip none" "a checkout on a branch at the head itself is run"

# Each step is run in the dev shell of the flake the checkout stands
# in, named by no word where the flake has the one; a gate whose word
# names one of several asks for that one at every step.
orders
ran "${work}/origin" "${plain}"
shells=$(sort -u "${STUB}/shells" | tr '\n' ';')
if [[ ${shells} != "shell;" ]]; then
  echo "FAIL a gate with no word for its dev shell asks for the flake's own at each step:" \
    "${shells}" >&2
  failed=1
fi
unnamed=${gate}
gate=${work}/gate-shell-named
sed "s|^shell=\$|shell='named'|" "${unnamed}" > "${gate}"
changed=$(diff "${unnamed}" "${gate}" | grep -c '^>' || true)
if ((changed != 1)); then
  echo "FAIL the gate has ${changed} lines saying the word of its dev shell, where one is" \
    "looked for, so the case below judges nothing" >&2
  exit 1
fi
orders
ran "${work}/origin" "${plain}"
gate=${unnamed}
check 0 has "${log}" "head ${plain} base" "a gate that names its dev shell by a word runs as one that names none"
shells=$(sort -u "${STUB}/shells" | tr '\n' ';')
if [[ ${shells} != "shell .#named;" ]]; then
  echo "FAIL a gate that names its dev shell by a word asks for that shell at each step:" \
    "${shells}" >&2
  failed=1
fi

finish
