# shellcheck shell=bash
# shellcheck disable=SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-make-starts-what-follows-it: gcp-provider, asked as a node
# asks it through stand-in-gcloud.sh and stand-in-systemd-run.sh, with a
# stand-in for the program package.nix's `afterMake` names, which writes
# down its words and the settings it was handed where AFTER_MADE names.
#
# - A make that stands starts the program as a user unit of its own,
#   `gcp-provider-after-PLACE`, asked with --no-block so the make waits
#   on nothing of it, in background.slice and cut off after an hour,
#   with the place, its zone and its instance id as its words and the
#   provider's project, account and token program set for it; `stops`
#   says it was started, and the make's answer is the place as ever.
# - A make with no unit to start, as with no user manager, still stands
#   and answers the place, runs nothing in the unit's place and says in
#   `stops` that nothing was started after it.
# - A make refused, for an asker not said, starts nothing.
# - A provider naming no program starts no unit after its make.
#
#   bash a-make-starts-what-follows-it.sh PROVIDER BARE
#
# PROVIDER names a program to run after each make, BARE none, and
# AFTER_MADE_BY is the program PROVIDER names.
set -euo pipefail

provider=$1 bare=$2
program=${AFTER_MADE_BY:?the program the provider names to run after a make}
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C AFTER_MADE=${work}/after-made STAND_IN_SCOPES=${work}/scopes
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}" "${AFTER_MADE}" "${STAND_IN_SCOPES}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-make-starts-what-follows-it: %s\n--- systemd-run was asked:\n' "$1" >&2
  cat "${STAND_IN_SCOPES}" >&2
  printf -- '--- the program wrote:\n' >&2
  cat "${AFTER_MADE}" >&2
  exit 1
}

# The units asked of systemd-run that start a program after a make.
units_after() {
  grep -c $'\t--unit=gcp-provider-after-' "${STAND_IN_SCOPES}" || true
}

made=$(MYCELIUM_ASKER=Some-Agent_7 "${provider}" make c3-standard-8-spot --lasting 600) ||
  fail "it made nothing"
place=$(jq -r .place <<<"${made}")
[[ "${place}" =~ ^made-gcp-machine-someagent7-[0-9]+$ ]] || fail "its make answered ${made}, no place"
dir=${state}/places/${place}
zone=$(<"${dir}/zone")
id=$(<"${dir}/id")

asked=$(grep $'\t--unit=gcp-provider-after-' "${STAND_IN_SCOPES}") ||
  fail "the make started no unit after it"
[[ "$(units_after)" = 1 ]] || fail "the make started $(units_after) units after it, not one"
for word in --user --no-block --collect "--unit=gcp-provider-after-${place}" \
  --slice=background.slice --property=RuntimeMaxSec=3600 \
  --setenv=GCP_PROVIDER_PROJECT=made-up-project \
  --setenv=GCP_PROVIDER_ACTS_AS=maker@made-up-project.iam.gserviceaccount.com; do
  grep -qF $'\t'"${word}"$'\t' <<<$'\t'"${asked}"$'\t' ||
    fail "the unit after the make wasn't asked with ${word}"
done
# The words after `--` are the program's and the place's, and nothing else.
after=${asked#*$'\t--\t'}
[[ "${after}" = "${program}"$'\t'"${place}"$'\t'"${zone}"$'\t'"${id}" ]] ||
  fail "the unit after the make runs '${after}', not the program for ${place} in ${zone} as ${id}"
grep -qxF "words ${place} ${zone} ${id}" "${AFTER_MADE}" ||
  fail "the program after the make wasn't run with the place, its zone and its id"
grep -qx 'project made-up-project' "${AFTER_MADE}" ||
  fail "the program after the make wasn't handed the provider's project"
grep -qx 'token-program ' "${AFTER_MADE}" ||
  fail "the program after the make was handed a token program the provider names none of"
grep -qE "^[^ ]+ ${place} Some-Agent_7 make started gcp-provider-after-${place}" "${state}/stops" ||
  fail "stops doesn't say the make started its unit after it"

# With no unit to start, the make stands, and nothing runs in its place.
: >"${AFTER_MADE}"
made=$(STAND_IN_NO_SCOPE=1 MYCELIUM_ASKER=Other-Agent "${provider}" make c3-standard-8-spot --lasting 600) ||
  fail "a make with no unit to start after it failed"
place=$(jq -r .place <<<"${made}")
[[ "${place}" =~ ^made-gcp-machine-otheragent-[0-9]+$ ]] || fail "a make with no unit to start answered ${made}"
[[ ! -s "${AFTER_MADE}" ]] || fail "a make with no unit to start ran its program in the unit's place"
grep -qE "^[^ ]+ ${place} Other-Agent make started nothing after it" "${state}/stops" ||
  fail "stops doesn't say a make started nothing after it where no unit could start"

# A refused make starts nothing.
: >"${STAND_IN_SCOPES}"
if MYCELIUM_ASKER='' "${provider}" make c3-standard-8-spot --lasting 600 2>/dev/null; then
  fail "it made a machine for an asker not said"
fi
[[ "$(units_after)" = 0 ]] || fail "a refused make started a unit after it"

# A provider naming no program starts no unit after its make.
"${bare}" release "${place}" >/dev/null 2>&1 || true
made=$(MYCELIUM_ASKER=Bare-Agent "${bare}" make c3-standard-8-spot --lasting 600) ||
  fail "a provider naming no program made nothing"
[[ "$(units_after)" = 0 ]] || fail "a provider naming no program started a unit after its make"

echo "a-make-starts-what-follows-it: a make that stands starts its program in a unit of its own, unwaited, and stands without one"
