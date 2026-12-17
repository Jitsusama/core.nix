# shellcheck shell=bash
# The check a-made-machine-is-spot-and-holds-no-account's case for the
# join of the image's make and the provider: gcp-provider built to read
# the log's field `landed`, from the first image logged, and to boot an
# image no line names, given as its log the one line gcp-image's own
# tests hold a make to (modules/gcp-image/tests/a-make-logged.json,
# which leaves out the tarball's sha256, a field the provider reads
# nothing of), asked through stand-in-gcloud.sh.
#
# - A make falls back to the image that line names, by the id the line
#   logged for it, and says so: so the provider reads the image's name,
#   its id and its landed commit where a make writes each, and takes the
#   name a make gives as a node image's.
# - The same line with its landed commit under another field's name is
#   an image from no landed commit, and nothing is made.
#
#   bash a-provider-boots-the-image-a-make-logged.sh PROVIDER LINE
set -euo pipefail

provider=${1:?the provider, built to read the field landed}
line=${2:?the line a make of gcp-image writes, as the tests of it keep it}
work=$(mktemp -d)
export LC_ALL=C HOME=${work}/home XDG_STATE_HOME=${work}/state
export CLOUD=${work}/cloud ASKED=${work}/asked
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${HOME}" "${CLOUD}" "${state}"
: >"${ASKED}"
fail() {
  printf 'a-provider-boots-the-image-a-make-logged: %s\n' "$1" >&2
  exit 1
}

logged=$(jq -r .image "${line}")
id=$(jq -r .id "${line}")
[[ "${logged}" = made-gcp-machine-node-* && "${id}" =~ ^[0-9]+$ ]] ||
  fail "the line kept names ${logged} with the id ${id}, not a made node image and a number"
# A make, asked of a stand-in cloud that holds the logged image under
# its id.
make=(env "OWN_IMAGE=${logged}" "IMAGE_ID=${id}" "BOOTED_ID=${id}" MYCELIUM_ASKER=Logged
  "${provider}" make c3-standard-4-spot --lasting 600)

jq -c . "${line}" >"${state}/images.jsonl"
"${make[@]}" >"${work}/made" 2>"${work}/said" ||
  fail "it made nothing of the image a make logged: $(<"${work}/said")"
place=$(jq -r .place "${work}/made")
grep $'^compute\tinstances\tcreate\t' "${ASKED}" | grep -qF $'\t'"--image=${logged}"$'\t' ||
  fail "its machine wasn't made of ${logged}: $(<"${ASKED}")"
kept=$(<"${state}/places/${place}/image")
[[ "${kept}" = "${logged} ${id} fallback-for made-gcp-machine-node-standin" ]] ||
  fail "its place's record didn't say the image a make logged, by its id, as a fallback: ${kept}"
"${provider}" release "${place}" >/dev/null || fail "it released nothing of that machine"

jq -c '.["landed-as-another"] = .landed | del(.landed)' "${line}" >"${state}/images.jsonl"
: >"${ASKED}"
if "${make[@]}" >"${work}/made" 2>"${work}/said"; then
  fail "it made a machine of an image logged from no landed commit: $(<"${work}/made")"
fi
[[ "$(<"${work}/said")" = *"nor for any image at or past the floor 1"* ]] ||
  fail "its refusal didn't name the floor: $(<"${work}/said")"
if grep -q $'^compute\tinstances\tcreate\t' "${ASKED}"; then
  fail "a make with no image to boot asked the cloud to create one"
fi

echo "a-provider-boots-the-image-a-make-logged: it falls back to the image a make's own line names, by its id"
