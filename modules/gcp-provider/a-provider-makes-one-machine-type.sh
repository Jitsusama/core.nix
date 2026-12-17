# shellcheck shell=bash
# The check a-made-machine-is-spot-and-holds-no-account's case for the
# one machine type: gcp-provider built for n2-standard-96 alone, as
# package.nix's defaults build it, asked through stand-in-gcloud.sh.
#
# - It offers the 96-core room and nothing else.
# - A make of a c3 shape, which its table still prices, is refused in
#   words naming the one type, and asks the cloud for nothing.
# - Started in LOCALE, the one a machine gives its units, it still
#   holds a word to plain letters: a reason with an accented one is
#   refused, as it is in C, where every other case here runs it.
#
#   bash a-provider-makes-one-machine-type.sh PROVIDER LOCALE
set -euo pipefail

provider=$1
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${HOME}" "${CLOUD}" "${state}"
touch "${ASKED}"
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

# The locale is in force when an accented letter is one letter, not C's
# two bytes, and it tries the provider's own order only while its [a-z]
# takes that letter in, as glibc's en_US.UTF-8 does.
locale=${2:?the locale a machine gives its units}
(
  LC_ALL=${locale}
  accented=ä
  ((${#accented} == 1)) && [[ ${accented} =~ ^[a-z]$ ]]
) || fail "${locale} isn't in force, or its [a-z] no longer takes in ä, so nothing here tries the provider's own order"
if said=$(LC_ALL=${locale} MYCELIUM_ASKER=One-Type "${provider}" \
  make n2-standard-96-room --lasting 600 --no-seats gäte 2>&1); then
  fail "started in ${locale} it made a machine for a reason that isn't plain letters: ${said}"
fi
[[ "${said}" == *"--no-seats takes one word of why, of small letters, digits and dashes, once"* ]] ||
  fail "started in ${locale} it didn't refuse a reason with an accented letter in those words: ${said}"

echo "a-provider-makes-one-machine-type: it offers and makes n2-standard-96 alone, and holds a word to plain letters in ${locale}"
