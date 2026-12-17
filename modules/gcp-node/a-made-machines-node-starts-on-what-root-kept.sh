# shellcheck shell=bash # run by bash from checks.nix.
# The node of a made machine starts on what root kept of its metadata
# and on nothing else (node-starts.sh, checks.nix). Given the node as
# node-starts.nix builds it over a stand-in mycelium that says each word
# it was given, a line each, built to write two feeds ($1) and built to
# write none ($2), it starts each over folders laid as node-said keeps
# them: in the kept realm, under the kept name, lending from the kept
# maker alone, its feeds in the order it was built with, and not at all
# before anything is kept, or in a realm or from a maker that is no
# plain name.
set -euo pipefail

fed=${1:?the node, built to write two feeds}
unfed=${2:?the node, built to write none}
work=$(mktemp -d)
trap 'rm -rf -- "${work}"' EXIT
fail() {
  printf 'a-made-machines-node-starts-on-what-root-kept: %s\n' "$1" >&2
  exit 1
}

# kept NAME REALM FROM: a folder as node-said keeps one.
kept() {
  mkdir -p "${work}/$1"
  printf '{}\n' >"${work}/$1/declared.json"
  printf '%s\n' "$2" >"${work}/$1/realm"
  printf 'made-gcp-machine-a\n' >"${work}/$1/name"
  printf '%s\n' "$3" >"${work}/$1/from"
}
# started NAME [NODE]: the node started over the folder NAME, what it
# said left in ${says} and how it ended in ${ended}.
started() {
  ended=0
  says=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${work}" said="${work}/$1" kit=/kit \
    senses=/senses workerUid=4242 "${2:-${fed}}" 2>&1) || ended=$?
}
# With no bar's words, the start ends with the siblings' ways and the
# ssh options the machine always says.
last=(--ssh-file /var/lib/mycelium-ways/ssh-file
  --ssh-option IdentityFile=/var/lib/room-bar/link/key
  --ssh-option IdentitiesOnly=yes
  --ssh-option "UserKnownHostsFile=/var/lib/room-bar/known_hosts /var/lib/mycelium-ways/known_hosts"
  --ssh-option StrictHostKeyChecking=yes --ssh-option BatchMode=yes)
# meant REALM FOLDER [FEED]...: leaves in ${want} the words a start in
# REALM over FOLDER gives, writing each FEED.
meant() {
  local realm=$1 folder=$2 feeds=() feed
  shift 2
  for feed in "$@"; do feeds+=(--feeds-dir "${feed}"); done
  printf -v want '%s\n' --realm "${realm}" node --machine made-gcp-machine-a \
    --declared "${work}/${folder}/declared.json" --kit /kit --lends-from home \
    --worker-socket "/run/mycelium/${realm}-worker.sock" --worker-uid 4242 \
    --steer /var/lib/mycelium-steer "${feeds[@]}" --refused-again-after 300 --eases \
    --eases-sleep /var/lib/mycelium-ease --senses /senses --worker-senses \
    --way /run/mycelium-way/way --ways /var/lib/mycelium-ways/ways "${last[@]}"
  want=${want%$'\n'}
}

# Before root keeps anything, no node starts, and it says why.
mkdir "${work}/nothing"
started nothing
((ended == 1)) || fail "a node started before anything was kept, ending ${ended}: ${says}"
[[ ${says} == *'what the metadata says is not kept yet'* ]] ||
  fail "a node not started before anything was kept didn't say why: ${says}"

# Over what was kept it starts in that realm, lending from that maker,
# and writes the feeds it was built with, in their order.
kept told work home
started told
((ended == 0)) || fail "a node told its maker didn't start: ${says}"
meant work told first=/run/first-feed second=/var/lib/second-feed
[[ ${says} == "${want}" ]] ||
  fail "a node told its maker started other than meant: ${says}"
# Built to write none, it names no feed.
started told "${unfed}"
((ended == 0)) || fail "a node built to write no feed didn't start: ${says}"
meant work told
[[ ${says} == "${want}" ]] ||
  fail "a node built to write no feed started other than meant: ${says}"
# A realm but work's, so a start naming work itself would be seen.
kept shop shop-2 home
started shop
meant shop-2 shop first=/run/first-feed second=/var/lib/second-feed
[[ ${says} == "${want}" ]] ||
  fail "a node started in other than the kept realm: ${says}"

# A realm or a maker that is no plain name starts no node, in C's order
# whatever the locale: under en_US.UTF-8, [a-z] takes in ö.
made=0
for realm in '' Work 'work else' wörk --machine=else; do
  made=$((made + 1))
  kept "realm${made}" "${realm}" home
  started "realm${made}"
  ((ended == 1)) || fail "a node started in the realm '${realm}', ending ${ended}: ${says}"
  [[ ${says} == *'no realm is named in the metadata'* ]] ||
    fail "a node told the realm '${realm}' didn't say it names none: ${says}"
done
for from in '' Home 'home else' höme --machine=else; do
  made=$((made + 1))
  kept "from${made}" work "${from}"
  started "from${made}"
  ((ended == 1)) || fail "a node started lending from '${from}', ending ${ended}: ${says}"
  [[ ${says} == *'no maker is named in the metadata'* ]] ||
    fail "a node told the maker '${from}' didn't say it names none: ${says}"
done
echo "a made machine's node starts on what root kept"
