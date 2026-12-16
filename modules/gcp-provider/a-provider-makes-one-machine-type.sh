# shellcheck shell=bash
# The check a-made-machine-is-spot-and-holds-no-account's case for the
# one machine type: gcp-provider built for n2-standard-96 alone, as
# package.nix's defaults build it, asked through stand-in-gcloud.sh.
#
# - It offers the 96-core room and nothing else.
# - A make of a c3 shape, which its table still prices, is refused in
#   words naming the one type, and asks the cloud for nothing.
#
#   bash a-provider-makes-one-machine-type.sh PROVIDER
set -euo pipefail

provider=$1
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-provider-makes-one-machine-type: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

offered=$("${provider}" offers) || fail "its offers failed"
shapes=$(jq -r .shape <<<"${offered}" | paste -sd ' ')
[[ "${shapes}" = n2-standard-96-room ]] || fail "it offered ${shapes:-nothing}, not the 96-core room alone"

if said=$(MYCELIUM_ASKER=One-Type "${provider}" make c3-standard-8-spot --lasting 600 2>&1); then
  fail "it made c3-standard-8-spot, of another type than its one: ${said}"
fi
[[ "${said}" == *"c3-standard-8-spot is a c3-standard-8, and machines are made of one type, n2-standard-96, so none is made"* ]] ||
  fail "its refusal of a c3 shape didn't name the one type: ${said}"
if grep -q $'^compute\tinstances\tcreate\t' "${ASKED}"; then
  fail "a refused c3 make asked the cloud to create one"
fi

echo "a-provider-makes-one-machine-type: it offers and makes n2-standard-96 alone"
