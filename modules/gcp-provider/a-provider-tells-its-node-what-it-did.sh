# shellcheck shell=bash
# shellcheck disable=SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-provider-tells-its-node-what-it-did: gcp-provider, asked
# as a node or a cell asks it, through stand-in-gcloud.sh, says each
# stop, start and release of a place to this machine's node by a
# stand-in `mycelium` first on its path, which writes down its words
# and ends as it is told.
#
# - A stop, a start and a release each say `mycelium --realm work made
#   --by WORDS -- PLACE stopped|started|released` once, in the one shape
#   mycelium teaches for every place (KP0L6A 90a2c022), the words naming
#   the provider and the asker, or its node where a release names no
#   asker; a make says nothing. A release is written down in the
#   provider's own `stops` log too, with its time and asker.
# - A saying the node answered nothing whole to, ended 75, is said once
#   more at once, and a second 75 is not said a third time.
# - One the node refused, ended 1, is said once, and the stop still
#   ends 0, saying on its error output that the node may not know.
# - One that never ends is cut off at five seconds and not said again,
#   and the stop still ends 0. The five are read from the words the
#   saying was run under and from the clock as a least, never as a
#   most, which a loaded machine would miss.
# - With no mycelium on the path, a stop says nothing and ends 0.
# - A stop reads the system the place runs, through its own run, keeps
#   it, labels the VM by its store hash and writes it in `stops`; one it
#   can't read leaves its line as it was and stops the VM still. `system` says the
#   system it runs now beside its stop's: the same ends 0, another ends
#   3 and is written down, and none read ends 1 and is written down.
# - A provider with a necromass gatherer linked runs it as `once
#   --leaving PLACE --by gcp-provider-for-ASKER` before a release and
#   before a stop, one word, as the gatherer takes a who; one with none
#   linked gathers nothing (KP0L6A fb267f90).
# - A stop goes whatever the gatherer ends, and its line in `stops`
#   says how it ended and the last line it said.
# - A release goes on a gatherer that ended 0 or failed some other way
#   than 75, writing one that didn't end 0 down in `stops`. One that
#   ended 75, a line owed, holds it while the VM still runs: the
#   release fails, the place stays and the node hears nothing, unless
#   the gatherer's last line says only that the VM has no necromass,
#   whose lines nothing can read there. A VM that no longer runs, as
#   one stopped, can't be reached, so on a 75 it goes where our own
#   stop since it last ran gathered every line, or where the cloud
#   preempted it, saying which lines are lost; otherwise it is held,
#   said once in `stops` with its disks and their cost a day, until a
#   release says `--lines-lost` (KP0L6A c96bf77d, 74f6472c).
# - A release asks a forge to remove no key, even with a forge's command
#   on its path, gh or glab: a key gone from a forge leaves every commit
#   it signed unverified, and a VM released can't sign one again.
#
#   bash a-provider-tells-its-node-what-it-did.sh PROVIDER GATHERING-PROVIDER
set -euo pipefail

provider=$1
gathering=$2
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C HEARD=${work}/heard ANSWERS=${work}/answers GATHERED=${work}/gathered
export BOUNDS=${work}/bounds
mkdir -p "${HOME}" "${CLOUD}" "${work}/bin"
touch "${ASKED}" "${HEARD}" "${ANSWERS}" "${GATHERED}" "${BOUNDS}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

# The stand-in node's command: writes down its words, a line each, and
# in BOUNDS the words it was run under, those of the program that began
# it, up to its own name, read by a builtin so the provider's cut pays
# for no program more; then ends as the first line of ANSWERS says,
# taking it away, or 0 where none is left; `hang` never ends.
{
  printf '#!%s\n' "${BASH}"
  # shellcheck disable=SC2016 # the stand-in's own words, expanded as it runs.
  printf '%s\n' 'printf "%s\n" "$*" >>"${HEARD}"' \
    'mapfile -d "" -t under <"/proc/${PPID}/cmdline"' \
    'words="${under[*]}"' \
    'printf "%s\n" "${words%% mycelium *}" >>"${BOUNDS}"' \
    'answer=$(head -n 1 "${ANSWERS}")' \
    'sed -i 1d "${ANSWERS}"'
  # shellcheck disable=SC2016 # the stand-in's own words, expanded as it runs.
  printf '%s\n' '[[ "${answer}" != hang ]] || exec sleep 60' # a node that never answers, past the provider's five seconds
  # shellcheck disable=SC2016 # the stand-in's own words, expanded as it runs.
  printf '%s\n' 'exit "${answer:-0}"'
} >"${work}/bin/mycelium"
chmod +x "${work}/bin/mycelium"
bare_path=${PATH}
export PATH=${work}/bin:${PATH}

fail() {
  printf 'a-provider-tells-its-node-what-it-did: %s\n--- the node heard:\n' "$1" >&2
  cat "${HEARD}" >&2
  exit 1
}

# Says the node's answers to the sayings that follow, a line each.
answers() {
  printf '%s\n' "$@" >"${ANSWERS}"
  : >"${HEARD}"
  : >"${BOUNDS}"
}

# Makes a place by the provider $1 for the asker $2, keeping make's
# answer in `made` and the place's name in `place`; $3 says what failed
# where the make did. Each make here is in a second no place here was
# made in. A place is named for its asker and the second of its make,
# and a release forgets the place but not its lines in `stops`, which
# the provider reads by name. A VM takes longer than a second to make
# and let go, so no cloud gives one asker two places of one name; the
# stand-in's, which answers at once, did. Where the last three makes
# for the person fell in one second, the third's release read the
# first's gathered stop as its own and wrote that every line since that
# stop was lost, not since its make, and this check failed: on a quick
# machine, three runs of twelve. So a make
# waits on the clock itself, for what is left of the second the last
# place is named for. The check so never makes a name twice, and its
# pass says nothing of a provider given one: its read of `stops` by
# name alone stands as it was.
made=
place=
make_place() {
  local last=${place##*-} left
  while ((EPOCHSECONDS <= ${last:-0})); do
    left=$((1000000 - 10#${EPOCHREALTIME##*[.,]}))
    sleep "$((left / 1000000)).$(printf '%06d' "$((left % 1000000))")"
  done
  made=$(MYCELIUM_ASKER=$2 "$1" make c3-standard-4-spot --lasting 600) || fail "$3"
  place=$(jq -r .place <<<"${made}")
  [[ "${place}" =~ ^made-gcp-machine-[a-z0-9]+-[0-9]+$ ]] || fail "the make named no place: ${made}"
}

make_place "${provider}" person "the make failed"
[[ ! -s "${HEARD}" ]] || fail "a make said something to the node"

answers 0
MYCELIUM_ASKER=person "${provider}" stop "${place}" || fail "the stop failed"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} stopped" ]] ||
  fail "a stop wasn't said once as stopped, by the provider for its asker"

answers 0
MYCELIUM_ASKER=person "${provider}" start "${place}" || fail "the start failed"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} started" ]] ||
  fail "a start wasn't said once as started"

answers 75 0
MYCELIUM_ASKER=person "${provider}" stop "${place}" || fail "the stop the node first missed failed"
[[ "$(wc -l <"${HEARD}")" = 2 ]] || fail "a stop the node answered nothing to wasn't said once more"

answers 75 75 0
MYCELIUM_ASKER=person "${provider}" start "${place}" || fail "the start the node missed twice failed"
[[ "$(wc -l <"${HEARD}")" = 2 ]] || fail "a start the node missed twice wasn't said exactly twice"

answers 1 0
said=$(MYCELIUM_ASKER=person "${provider}" stop "${place}" 2>&1) || fail "the stop the node refused failed"
[[ "$(wc -l <"${HEARD}")" = 1 ]] || fail "a stop the node refused was said again"
[[ "${said}" == *"the node may not know ${place} is stopped (mycelium made ended 1)"* ]] ||
  fail "a refused saying wasn't said on the error output: ${said}"

answers 0
MYCELIUM_ASKER=person "${provider}" start "${place}" || fail "the start before the hang failed"
answers hang 0
began=${SECONDS}
said=$(MYCELIUM_ASKER=person "${provider}" stop "${place}" 2>&1) || fail "the stop the node never answered failed"
took=$((SECONDS - began))
[[ "$(wc -l <"${HEARD}")" = 1 ]] || fail "a saying cut off at its bound was said again"
# That the saying was cut is read from how the provider says it ended,
# as timeout ends what it cuts; that the cut is five seconds from the
# words the saying was run under, and from the clock only as a least,
# which a loaded machine only adds to, where a most is one it could
# miss.
[[ "${said}" == *"the node may not know ${place} is stopped (mycelium made ended 124)"* ]] ||
  fail "a saying that never ended wasn't said as cut off: ${said}"
[[ "$(<"${BOUNDS}")" = "timeout 5" ]] ||
  fail "a saying that never ended was run under $(<"${BOUNDS}"), not a cut at five seconds"
((took >= 4)) || fail "a saying that never ended took ${took} s, under its five"

answers 0
PATH=${bare_path} MYCELIUM_ASKER=person "${provider}" start "${place}" ||
  fail "the start with no mycelium on the path failed"
[[ ! -s "${HEARD}" ]] || fail "a start with no mycelium on the path said something"

# Two systems, by store paths a run's readlink could answer.
first=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-nixos-system-stand-in-26.11
second=/nix/store/zyxwvsrqpnmlkjihgfdcba9876543210-nixos-system-stand-in-26.11
grep -q " ${place} person stopped$" "${state}/stops" ||
  fail "a stop that read no system didn't write its line as before"
answers 0
FAR_ANSWERS=${first} MYCELIUM_ASKER=person "${provider}" stop "${place}" || fail "the stop reading a system failed"
grep -q $'^compute\tinstances\tadd-labels\t'"${place}"$'\t.*--labels=mycelium-stopped-system=0123456789abcdfghijklmnpqrsvwxyz' "${ASKED}" ||
  fail "a stop didn't label its VM with the system's store hash"
written=$(tail -n 1 "${state}/stops")
[[ "${written}" == *" ${place} person stopped on ${first}" ]] ||
  fail "a stop didn't write down the system it read: ${written}"
answers 0
MYCELIUM_ASKER=person "${provider}" start "${place}" || fail "the start after a read stop failed"
said=$(FAR_ANSWERS=${first} MYCELIUM_ASKER=person "${provider}" system "${place}") ||
  fail "system on the system it was stopped with didn't end 0"
[[ "${said}" == *"runs the system it was stopped with, ${first}"* ]] || fail "system didn't say the same system: ${said}"
ended=0
FAR_ANSWERS=${second} MYCELIUM_ASKER=person "${provider}" system "${place}" 2>/dev/null || ended=$?
[[ "${ended}" = 3 ]] || fail "system on another system ended ${ended}, not 3"
written=$(tail -n 1 "${state}/stops")
[[ "${written}" == *" ${place} person system ${second}, stopped on ${first}" ]] ||
  fail "another system wasn't written down: ${written}"
ended=0
MYCELIUM_ASKER=person "${provider}" system "${place}" 2>/dev/null || ended=$?
[[ "${ended}" = 1 ]] || fail "system reading none ended ${ended}, not 1"
written=$(tail -n 1 "${state}/stops")
[[ "${written}" == *" ${place} person system read none" ]] || fail "a system read none wasn't written down: ${written}"

answers 0
"${provider}" release "${place}" || fail "the release failed"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for its node -- ${place} released" ]] ||
  fail "a release with no asker wasn't said once as released, by the provider for its node"
written=$(tail -n 1 "${state}/stops")
[[ "${written}" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z\ ${place}\ its-node\ released$ ]] ||
  fail "a release wasn't written down in stops with its time and asker: ${written}"
[[ ! -s "${GATHERED}" ]] || fail "a provider with no gatherer linked gathered: $(<"${GATHERED}")"

for ends in 0 3; do
  make_place "${gathering}" person "the gathering provider's make failed"
  : >"${GATHERED}"
  answers 0
  GATHER_ENDS=${ends} MYCELIUM_ASKER=person "${gathering}" release "${place}" ||
    fail "a release whose gatherer ended ${ends} failed"
  [[ "$(<"${GATHERED}")" = "once --leaving ${place} --by gcp-provider-for-person" ]] ||
    fail "a release didn't run the gatherer once, leaving its place, by its asker: $(<"${GATHERED}")"
  owed=$(grep -c " ${place} release gathered not every line, the gatherer ended " "${state}/stops") || true
  [[ "${owed}" = "$((ends == 0 ? 0 : 1))" ]] ||
    fail "a gatherer ending ${ends} was written down ${owed} times in stops"
done

# A stop runs the gatherer too, and goes whatever it ends, its line
# saying how it ended and the last line it said.
make_place "${gathering}" person "the make before a gathered stop failed"
: >"${GATHERED}"
answers 0
GATHER_ENDS=75 GATHER_SAYS="  ${place} holds 2 logs with no line here" MYCELIUM_ASKER=person \
  "${gathering}" stop "${place}" 2>/dev/null || fail "a stop whose gatherer ended 75 failed"
[[ "$(<"${GATHERED}")" = "once --leaving ${place} --by gcp-provider-for-person" ]] ||
  fail "a stop didn't run the gatherer once, leaving its place, by its asker: $(<"${GATHERED}")"
written=$(tail -n 1 "${state}/stops")
[[ "${written}" == *" ${place} person stopped, the gatherer ended 75: ${place} holds 2 logs with no line here" ]] ||
  fail "a gathered stop didn't write how the gatherer ended in its line: ${written}"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} stopped" ]] ||
  fail "a stop whose gatherer ended 75 wasn't said as stopped"

# A release of a VM that runs, whose gatherer says a line is owed, is
# held: it fails, keeps its place and says nothing to the node.
answers 0
MYCELIUM_ASKER=person "${gathering}" start "${place}" || fail "the start before a held release failed"
answers 0
ended=0
GATHER_ENDS=75 GATHER_SAYS=$'x a machine being let go would take a line with it\n  '"${place} holds 2 logs with no line here" \
  MYCELIUM_ASKER=person "${gathering}" release "${place}" 2>/dev/null || ended=$?
((ended != 0)) || fail "a release of a running VM that owes a line went"
[[ -d "${state}/places/${place}" ]] || fail "a held release took its place away"
[[ ! -s "${HEARD}" ]] || fail "a held release said something to the node: $(<"${HEARD}")"
grep -q " ${place} release refused, the gatherer ended 75: ${place} holds 2 logs with no line here$" \
  "${state}/stops" || fail "a held release wasn't written down with the line owed"

# One whose last line says only that the VM has no necromass goes.
answers 0
GATHER_ENDS=75 GATHER_SAYS=$'x a machine being let go would take a line with it\n  '"${place} has no necromass, so no log there has its line" \
  MYCELIUM_ASKER=person "${gathering}" release "${place}" 2>/dev/null ||
  fail "a release of a VM with no necromass was held"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} released" ]] ||
  fail "a release of a VM with no necromass wasn't said as released"

# A VM that no longer runs can't be reached, so its release on a 75
# reads how its lines were last taken. One our own stop gathered whole
# goes, its line naming that stop. Each such release keeps how it
# ended in `ended`.
unreached() {
  ended=0
  GATHER_ENDS=75 GATHER_SAYS="  $1 wasn't reached" MYCELIUM_ASKER=person \
    "${gathering}" release "$@" 2>/dev/null || ended=$?
}
make_place "${gathering}" person "the make before a stopped VM's release failed"
answers 0
GATHER_ENDS=0 MYCELIUM_ASKER=person "${gathering}" stop "${place}" ||
  fail "the gathered stop before a stopped VM's release failed"
answers 0
unreached "${place}"
((ended == 0)) || fail "a release of a VM whose stop gathered every line was held"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} released" ]] ||
  fail "a stopped VM's release on a 75 wasn't said as released"
grep -qE " ${place} release gathered not every line, the gatherer ended 75: ${place} wasn't reached, its VM is TERMINATED, its stop at [0-9T:-]+Z gathered every line$" \
  "${state}/stops" || fail "a stopped VM released on a 75 wasn't written down with its stop's gather"

# One whose stop gathered nothing is held, said once in stops with its
# disks and their cost, and goes on its holder's word that its lines
# may be lost.
make_place "${gathering}" person "the make before an ungathered VM's release failed"
answers 0
MYCELIUM_ASKER=person "${provider}" stop "${place}" || fail "the ungathered stop failed"
for _ in 1 2; do
  answers 0
  unreached "${place}"
  ((ended != 0)) || fail "a release of a stopped VM whose lines were never taken went"
  [[ -d "${state}/places/${place}" ]] || fail "a held release of a stopped VM took its place away"
  [[ ! -s "${HEARD}" ]] || fail "a held release of a stopped VM said something to the node: $(<"${HEARD}")"
done
held=$(grep -c " ${place} release held, " "${state}/stops") || true
[[ "${held}" = 1 ]] || fail "a stopped VM's held release was written down ${held} times, not once"
grep -q " ${place} release held, the gatherer ended 75: ${place} wasn't reached, its VM is TERMINATED, and no stop here gathered every line since it last ran; its disks hold 300 GiB, about 1.00 USD a day, till a release says --lines-lost$" \
  "${state}/stops" || fail "a stopped VM's held release didn't name its disks and their cost"
answers 0
unreached "${place}" --lines-lost
((ended == 0)) || fail "a release said --lines-lost was held"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} released" ]] ||
  fail "a release said --lines-lost wasn't said as released"
grep -q " ${place} release gathered not every line, the gatherer ended 75: ${place} wasn't reached, its VM is TERMINATED, its lines let go by person$" \
  "${state}/stops" || fail "a release said --lines-lost wasn't written down as letting its lines go"

# One stopped by another hand, with no stop here, is held the same way;
# one the cloud preempted goes, saying which of its lines are lost.
make_place "${gathering}" person "the make before an unstopped VM's release failed"
answers 0
VM_STATUS=TERMINATED unreached "${place}"
((ended != 0)) || fail "a release of a VM stopped by another hand went"
mkdir -p "${CLOUD}-beside"
date -u -d '+1 minute' +%Y-%m-%dT%H:%M:%S.000-00:00 >"${CLOUD}-beside/${place}.preempted"
answers 0
VM_STATUS=TERMINATED unreached "${place}"
((ended == 0)) || fail "a release of a preempted VM was held"
[[ "$(<"${HEARD}")" = "--realm work made --by gcp-provider for person -- ${place} released" ]] ||
  fail "a preempted VM's release wasn't said as released"
grep -qE " ${place} release gathered not every line, the gatherer ended 75: ${place} wasn't reached, its VM is TERMINATED, preempted at [0-9T:.-]+, so every line since its make is lost$" \
  "${state}/stops" || fail "a preempted VM's release didn't say which lines are lost"

# A release with two forges' commands on its path, gh and glab: each
# stand-in writes down whatever it is asked, so a release that asked a
# forge for anything shows.
mkdir -p "${work}/forge"
for command in gh glab; do
  {
    printf '#!%s\n' "${BASH}"
    # shellcheck disable=SC2016 # the stand-in's own words, expanded as it runs.
    printf '%s\n' 'printf "%s %s\n" "${0##*/}" "$*" >>"${FORGE_ASKED}"'
  } >"${work}/forge/${command}"
  chmod +x "${work}/forge/${command}"
done
make_place "${provider}" signer "the make before a release with a forge's commands failed"
answers 0
FORGE_ASKED=${work}/forge-asked PATH=${work}/forge:${PATH} MYCELIUM_ASKER=signer "${provider}" release "${place}" ||
  fail "a release with a forge's commands on its path failed"
[[ ! -s "${work}/forge-asked" ]] ||
  fail "a release asked a forge to remove its key: $(<"${work}/forge-asked")"

echo "a-provider-tells-its-node-what-it-did: each stop, start and release is said to the node, each stop's system kept, each stop and release gathered first, a release held by a line owed on a running VM, and asking a forge nothing"
