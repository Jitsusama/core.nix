# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-kept-machine-is-the-persons: gcp-provider's keep (keep.sh),
# asked as mycelium's node asks it, through stand-in-gcloud.sh.
#
# - It keeps only for the person, only a place made for the person, and
#   only until its release (--lasting 0), refusing all else with exit 2,
#   as the node reads a refusal asking again won't change, before the
#   cloud is asked to change anything.
# - A kept machine is stopped, made standard with no run limit and no
#   termination action, its end put off to none in the metadata, labelled
#   as the person's, and started again.
# - A start refused for want of stock fails with the VM stopped, and keep
#   asked again goes on from there, changing its scheduling only once.
# - It answers one line: the place and machine as booked, the end
#   9999-01-01T00:00:00Z, the shape and its standard hourly cost in USD.
# - A machine that comes back with another host key than the one kept
#   is refused.
# - A kept place ends only at its release, which deletes its VM, and
#   which only the person asks: the node's, saying no asker, is refused.
# - A stopped machine, which its keep would start, is kept only while
#   room is left under the most, and a place a keep left stopped counts
#   against a make until it's started.
# - A place that reads another's disks isn't kept, nor one that began
#   to while its keep was asked: neither is stopped, started or marked.
#
#   bash a-kept-machine-is-the-persons.sh PROVIDER MOST
#
# MOST is package.nix's most places that may run at once.
set -euo pipefail

provider=$1 most=$2
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
places=${state}/places
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-kept-machine-is-the-persons: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

# Makes a c3-standard-8 machine for the asker $1 and says its place, a
# second after the last, so no two of one asker share a name. The
# person's, of a spot shape, is made spot and unkept, as one made before
# makes were standard for him was, which is what keep changes.
make_for() {
  local place
  sleep 1
  place=$(MYCELIUM_ASKER=$1 "${provider}" make c3-standard-8-spot --lasting 600 | jq -r .place)
  rm -f "${CLOUD}-beside/${place}.model" "${places}/${place}/kept"
  printf '%s\n' "${place}"
}

# How many times gcloud was asked instances $1 of the place $2.
asked() {
  grep -c "^compute	instances	$1	$2	" "${ASKED}" || true
}

# Keeps the place $2 as the asker $1 with the rest of the words, and says
# how it ended.
keep_as() {
  local asker=$1 place=$2 ended=0
  shift 2
  MYCELIUM_ASKER=${asker} "${provider}" keep "${place}" "$@" >"${work}/kept" 2>"${work}/said" ||
    ended=$?
  printf '%s\n' "${ended}"
}

theirs=$(make_for person) || fail "it made nothing for the person"
agents=$(make_for Some-Agent_7) || fail "it made nothing for an agent"

[[ "$(keep_as Some-Agent_7 "${theirs}" --lasting 0)" = 2 ]] ||
  fail "an agent's keep of the person's machine didn't end 2: $(cat "${work}/said")"
[[ "$(keep_as Person "${theirs}" --lasting 0)" = 2 ]] ||
  fail "a keep asked as Person, not person, didn't end 2"
[[ "$(keep_as person "${agents}" --lasting 0)" = 2 ]] ||
  fail "the person's keep of an agent's machine didn't end 2: $(cat "${work}/said")"
[[ "$(keep_as person "${theirs}" --lasting 600)" = 2 ]] ||
  fail "a keep for a while, not until its release, didn't end 2"
[[ "$(keep_as person "${theirs}")" = 2 ]] || fail "a keep with no --lasting didn't end 2"
for verb in stop set-scheduling add-metadata add-labels start; do
  [[ "$(asked "${verb}" "${theirs}")$(asked "${verb}" "${agents}")" = 00 ]] ||
    fail "a refused keep asked instances ${verb}"
done

# Out of stock at the start: stopped, made standard, and failing.
[[ "$(START_OUT_OF=1 keep_as person "${theirs}" --lasting 0)" = 1 ]] ||
  fail "a keep whose start found no stock didn't end 1: $(cat "${work}/said")"
[[ -e "${CLOUD}-beside/${theirs}.stopped" ]] || fail "a keep whose start found no stock left the VM running"
grep -q 'keep asked again goes on' "${work}/said" || fail "it didn't say keep goes on: $(cat "${work}/said")"
# Marked kept before its stop, so the release the node asks once its
# sessions end is refused while it stands stopped.
[[ -e "${places}/${theirs}/kept" ]] || fail "a keep cut off after its stop left the place unmarked"
if "${provider}" release "${theirs}" 2>"${work}/said"; then
  fail "a machine stopped by its keep was released with no asker"
fi
scheduled=$(grep "^compute	instances	set-scheduling	${theirs}	" "${ASKED}")
for word in --provisioning-model=STANDARD --no-preemptible --clear-max-run-duration --clear-instance-termination-action; do
  grep -qF "	${word}	" <<<"${scheduled}	" || fail "its scheduling was set without ${word}: ${scheduled}"
done
grep -qFe '--metadata=mycelium-leaves-at=none,room-keep=yes' "${ASKED}" ||
  fail "its end wasn't put off in the metadata, with its own room-keep saying yes"
grep -qFe '--labels=mycelium-machine=joel' "${ASKED}" || fail "it wasn't labelled as the person's"

# Asked again, it goes on: started, answered, scheduled once.
[[ "$(keep_as person "${theirs}" --lasting 0)" = 0 ]] ||
  fail "keep asked again after a stockout failed: $(cat "${work}/said")"
[[ ! -e "${CLOUD}-beside/${theirs}.stopped" ]] || fail "keep asked again left the VM stopped"
[[ "$(asked set-scheduling "${theirs}")" = 1 ]] || fail "keep asked again set its scheduling again"
[[ "$(asked stop "${theirs}")" = 1 ]] || fail "keep asked again stopped a stopped VM"
[[ "$(wc -l <"${work}/kept")" = 1 ]] || fail "it answered other than one line: $(cat "${work}/kept")"
jq -e --arg place "${theirs}" '. == {place: $place, machine: $place,
  until: "9999-01-01T00:00:00Z", shape: "c3-standard-8-spot",
  costs: {currency: "USD", hourly: "0.46"}}' "${work}/kept" >/dev/null ||
  fail "it answered $(cat "${work}/kept")"

# A running kept machine is kept again without a stop or a start.
[[ "$(keep_as person "${theirs}" --lasting 0)" = 0 ]] || fail "keeping a kept machine failed"
[[ "$(asked stop "${theirs}")$(asked start "${theirs}")" = 12 ]] ||
  fail "keeping a kept machine stopped or started it"

# One that comes back with another host key is refused.
other=$(make_for person) || fail "it made no second machine for the person"
[[ "$(KEY_ONCE_STARTED='ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOtherOtherOtherOtherOtherOtherOtherOther' \
  keep_as person "${other}" --lasting 0)" = 1 ]] ||
  fail "a machine back with another host key was kept: $(cat "${work}/kept")"
grep -q 'another host key' "${work}/said" || fail "it didn't say the host key changed: $(cat "${work}/said")"

# A kept place ends at its release alone, which deletes its VM.
[[ -e "${places}/${theirs}/kept" ]] || fail "the kept place isn't marked kept"
if "${provider}" release "${theirs}" 2>"${work}/said"; then
  fail "a kept place was released with no asker"
fi
[[ -e "${CLOUD}/${theirs}" && "$(asked delete "${theirs}")" = 0 ]] ||
  fail "a refused release of a kept place deleted its VM"
if MYCELIUM_ASKER=Some-Agent_7 "${provider}" release "${theirs}" 2>"${work}/said"; then
  fail "a kept place was released for an agent"
fi
MYCELIUM_ASKER=person "${provider}" release "${theirs}" || fail "the person's release of a kept place failed"
[[ ! -e "${CLOUD}/${theirs}" && ! -e "${places}/${theirs}" ]] ||
  fail "the kept place's release left its VM or its folder"

# At most MOST places, package.nix's `most`, may be short of their end
# at once. `fill` adds $1 places of ten minutes more, as folders alone,
# and `drain` takes them away.
fill() {
  local n at
  at=$(date +%s)
  for ((n = 0; n < $1; n++)); do
    mkdir -p "${places}/made-gcp-machine-cap${n}-${at}"
    printf '%s\n' "$((at + 600))" >"${places}/made-gcp-machine-cap${n}-${at}/ends"
  done
}
drain() {
  rm -rf "${places}"/made-gcp-machine-cap*
}

# A stopped machine is started by its keep, and a started VM bills, so
# it's kept only while room is left under the most: at the most it is
# left stopped, unmarked, and nothing of it is changed.
cold=$(make_for person) || fail "it made no machine for the person to stop"
MYCELIUM_ASKER=person "${provider}" stop "${cold}" >/dev/null || fail "it didn't stop ${cold} for the person"
fill "${most}"
[[ "$(keep_as person "${cold}" --lasting 0)" = 1 ]] ||
  fail "a stopped machine was kept with ${most} places short of their end: $(cat "${work}/said")"
grep -q "places here are short of their end, and at most ${most} may be" "${work}/said" ||
  fail "its refusal at the most didn't say so: $(cat "${work}/said")"
[[ "$(asked set-scheduling "${cold}")$(asked start "${cold}")" = 00 ]] ||
  fail "a keep refused at the most changed the machine's scheduling or started it"
[[ ! -e "${places}/${cold}/kept" && ! -e "${places}/${cold}/starting" ]] ||
  fail "a keep refused at the most left the place marked kept or starting"
drain

# A keep that left its machine stopped, as for want of stock, leaves the
# place marked as starting, so a make asked before keep goes on counts
# it: taken for a VM at rest, the make would pass one short of the most
# and the keep's start run past it.
[[ "$(START_OUT_OF=1 keep_as person "${cold}" --lasting 0)" = 1 ]] ||
  fail "a keep of a stopped machine whose start found no stock didn't end 1: $(cat "${work}/said")"
[[ -e "${places}/${cold}/starting" ]] || fail "a keep that left its machine stopped left it unmarked as starting"
others=$(find "${places}" -mindepth 1 -maxdepth 1 -type d -name 'made-gcp-machine-*' ! -name "${cold}" | wc -l)
fill "$((most - 1 - others))"
if said=$(MYCELIUM_ASKER=Some-Agent_7 "${provider}" make c3-standard-8-spot --lasting 600 2>&1); then
  fail "a make passed at one short of the most while a keep stood between its stop and its start"
fi
[[ "${said}" = *"${most} places here are short of their end, and at most ${most} may be"* ]] ||
  fail "a make refused for a keep under way didn't say the most was reached: ${said}"
[[ "$(keep_as person "${cold}" --lasting 0)" = 0 ]] ||
  fail "keep asked again, room left under the most, failed: $(cat "${work}/said")"
[[ ! -e "${places}/${cold}/starting" && ! -e "${CLOUD}-beside/${cold}.stopped" ]] ||
  fail "keep asked again left the place marked starting or its VM stopped"
drain

# A place that reads another's disks holds their copies attached, which
# a boot could take for its own, so it isn't kept until it has unread:
# nothing of it is stopped, started or marked.
warm=$(make_for person) || fail "it made no machine for the person to read at"
mkdir -p "${places}/${warm}/reads"
: >"${places}/${warm}/reads/${agents}"
[[ "$(keep_as person "${warm}" --lasting 0)" = 1 ]] ||
  fail "a machine reading another place's disks was kept: $(cat "${work}/kept")"
grep -q "still reads another place's disks" "${work}/said" ||
  fail "its refusal of a place that reads didn't say so: $(cat "${work}/said")"
[[ "$(asked stop "${warm}")$(asked start "${warm}")" = 00 && ! -e "${places}/${warm}/kept" &&
  ! -e "${places}/${warm}/starting" ]] ||
  fail "a keep refused for a read stopped or started the machine, or left it marked"
rm -r "${places}/${warm}/reads"
# Nor is one whose read began while its keep was asked: the read wrote
# its note before it looked for the mark, so the keep, once it holds
# the mark, finds the note and leaves. The count's list is held here
# while the note is written, after the keep first looked for one.
fill "${most}"
held=${work}/list-held
: >"${held}"
LIST_HELD=${held} MYCELIUM_ASKER=person "${provider}" keep "${warm}" --lasting 0 >"${work}/kept" 2>"${work}/said" &
keeping=$!
until [[ -e "${held}.asked" ]]; do
  kill -0 "${keeping}" 2>/dev/null || fail "a keep at the most ended before it asked which VMs are stopped: $(cat "${work}/said")"
  sleep 0.05 # polled, until the keep's count has asked the cloud its list
done
mkdir -p "${places}/${warm}/reads"
: >"${places}/${warm}/reads/${agents}"
rm "${held}"
if wait "${keeping}"; then
  fail "a machine that began to read while its keep was asked was kept: $(cat "${work}/kept")"
fi
grep -q "began to read another place's disks" "${work}/said" ||
  fail "its refusal of a place that began to read didn't say so: $(cat "${work}/said")"
[[ "$(asked stop "${warm}")$(asked start "${warm}")" = 00 && ! -e "${places}/${warm}/kept" &&
  ! -e "${places}/${warm}/starting" ]] ||
  fail "a keep refused for a read begun meanwhile stopped or started the machine, or left it marked"
drain
