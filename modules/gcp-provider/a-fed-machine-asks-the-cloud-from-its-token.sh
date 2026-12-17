# shellcheck shell=bash
# A provider built for a machine that is fed its access token, as a room
# is, asks the cloud from that token and from no login, through the
# stand-in gcloud as a-made-machine-is-spot-and-holds-no-account.sh asks
# it: that check's provider names no token, so one that never named the
# file to gcloud would pass there.
#
# - Every call of a make says the token is in the file package.nix
#   names, and is still asked as the agents' account, which the stand-in
#   refuses a call without.
# - A provider whose token isn't there makes nothing, keeps no place and
#   asks the cloud for nothing, and still says what it offers. Nor does
#   any other of its words ask anything, and one whose token's file is
#   there and empty makes nothing either.
# - A provider naming no token says none to gcloud, so gcloud's own
#   login stands.
#
#   bash a-fed-machine-asks-the-cloud-from-its-token.sh PROVIDER TOKEN \
#     PROVIDER_OF_NO_TOKEN PROVIDER_NAMING_NONE PROVIDER_OF_AN_EMPTY_TOKEN
set -euo pipefail

provider=$1
token=$2
no_token=$3
naming_none=$4
empty_token=$5
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export ASKED_FROM=${work}/asked-from
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}" "${ASKED_FROM}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
# The log of the image's make, as whatever publishes it keeps it, of the image the
# stand-in cloud describes.
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-fed-machine-asks-the-cloud-from-its-token: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

# Each call of a make starts from the token's file.
MYCELIUM_ASKER=Fed-One "${provider}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "it refused a make though its token is at ${token}"
[[ -s "${ASKED_FROM}" ]] || fail "its make asked the cloud for nothing"
others=$(grep -vxF -- "${token}" "${ASKED_FROM}" || true)
[[ -z "${others}" ]] ||
  fail "a call of its make didn't say its token is at ${token}, but: ${others}"

# With no token where it's fed one, nothing is made, kept or asked.
: >"${ASKED}"
if said=$(MYCELIUM_ASKER=Fed-Two "${no_token}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "it made a machine though no token is where package.nix says it's fed one"
fi
[[ "${said}" = *"no access token is at "*", where package.nix says this machine is fed one, so nothing is asked of the cloud"* ]] ||
  fail "its refusal of a make with no token didn't say so: ${said}"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud for something though it has no token"
kept=$(find "${XDG_STATE_HOME}" -name 'made-gcp-machine-fedtwo-*' -print -quit)
[[ -z "${kept}" ]] || fail "it kept a place though it has no token"
"${no_token}" offers >/dev/null ||
  fail "it offered nothing for want of a token, though an offer asks the cloud nothing"
# Nor is its help, which asks the cloud nothing either, by either word.
for word in --help -h; do
  said=$("${no_token}" "${word}" 2>&1) ||
    fail "it refused ${word} for want of a token, though its help asks the cloud nothing"
  [[ "${said}" = "gcp-provider  "* ]] || fail "its ${word} with no token said no help: ${said}"
done

# Nor is anything asked by its other words, each of which asks the
# cloud: the refusal is of every word but `offers`, not of a make alone.
for word in link run release stop start keep; do
  : >"${ASKED}"
  if said=$(MYCELIUM_ASKER=Fed-Two "${no_token}" "${word}" made-gcp-machine-fedtwo-1 2>&1); then
    fail "its ${word} went on though no token is where package.nix says it's fed one"
  fi
  [[ "${said}" = *"no access token is at "*", so nothing is asked of the cloud"* ]] ||
    fail "its refusal of a ${word} with no token didn't say so: ${said}"
  [[ ! -s "${ASKED}" ]] || fail "its ${word} asked the cloud for something though it has no token"
done

# A token's file that is there and empty is no token either.
: >"${ASKED}"
if said=$(MYCELIUM_ASKER=Fed-Four "${empty_token}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "it made a machine though the token it's fed is empty"
fi
[[ "${said}" = *"no access token is at "*", so nothing is asked of the cloud"* ]] ||
  fail "its refusal of a make with an empty token didn't say so: ${said}"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud for something though the token it's fed is empty"
kept=$(find "${XDG_STATE_HOME}" -name 'made-gcp-machine-fedfour-*' -print -quit)
[[ -z "${kept}" ]] || fail "it kept a place though the token it's fed is empty"

# A provider naming no token says none, so gcloud's own login stands.
: >"${ASKED_FROM}"
MYCELIUM_ASKER=Fed-Three "${naming_none}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "a provider naming no token refused a make"
[[ -s "${ASKED_FROM}" ]] || fail "a provider naming no token asked the cloud for nothing"
others=$(grep -vxF none "${ASKED_FROM}" || true)
[[ -z "${others}" ]] || fail "a provider naming no token said one to gcloud: ${others}"
