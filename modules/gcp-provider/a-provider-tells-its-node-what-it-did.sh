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
#   and the stop still ends 0.
# - With no mycelium on the path, a stop says nothing and ends 0.
# - A stop reads the system the place runs, through its own run, keeps
#   it, labels the VM by its store hash and writes it in `stops`; one it
#   can't read leaves its line as it was and stops the VM still. `system` says the
#   system it runs now beside its stop's: the same ends 0, another ends
#   3 and is written down, and none read ends 1 and is written down.
# - A provider with a necromass gatherer linked runs it as `once
#   --leaving PLACE --by gcp-provider-for-ASKER` before a release, one
#   word, as the gatherer takes a who, and
#   releases whatever it ends, writing one that didn't end 0 down in
#   `stops`; one with none linked gathers nothing.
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
mkdir -p "${HOME}" "${CLOUD}" "${work}/bin"
touch "${ASKED}" "${HEARD}" "${ANSWERS}" "${GATHERED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

# The stand-in node's command: writes down its words, a line each, then
# ends as the first line of ANSWERS says, taking it away, or 0 where
# none is left; `hang` never ends.
{
  printf '#!%s\n' "${BASH}"
  # shellcheck disable=SC2016 # the stand-in's own words, expanded as it runs.
  printf '%s\n' 'printf "%s\n" "$*" >>"${HEARD}"' \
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
}

made=$(MYCELIUM_ASKER=person "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "the make failed"
place=$(jq -r .place <<<"${made}")
[[ "${place}" =~ ^made-gcp-machine-[a-z0-9]+-[0-9]+$ ]] || fail "the make named no place: ${made}"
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
MYCELIUM_ASKER=person "${provider}" stop "${place}" 2>/dev/null || fail "the stop the node never answered failed"
took=$((SECONDS - began))
[[ "$(wc -l <"${HEARD}")" = 1 ]] || fail "a saying cut off at its bound was said again"
((took >= 4 && took < 30)) || fail "a saying that never ended took ${took} s, not its five"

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

for ends in 0 75; do
  made=$(MYCELIUM_ASKER=person "${gathering}" make c3-standard-4-spot --lasting 600) ||
    fail "the gathering provider's make failed"
  place=$(jq -r .place <<<"${made}")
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
made=$(MYCELIUM_ASKER=signer "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "the make before a release with a forge's commands failed"
place=$(jq -r .place <<<"${made}")
answers 0
FORGE_ASKED=${work}/forge-asked PATH=${work}/forge:${PATH} MYCELIUM_ASKER=signer "${provider}" release "${place}" ||
  fail "a release with a forge's commands on its path failed"
[[ ! -s "${work}/forge-asked" ]] ||
  fail "a release asked a forge to remove its key: $(<"${work}/forge-asked")"

echo "a-provider-tells-its-node-what-it-did: each stop, start and release is said to the node, each stop's system kept, each release gathered first and asking a forge nothing"
