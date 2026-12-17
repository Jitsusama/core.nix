# shellcheck shell=bash # run by bash from checks.nix.
# The node of a made machine starts on what root kept of its metadata
# and on nothing else (node-starts.sh, checks.nix). Given the node as
# node-starts.nix builds it over a stand-in mycelium that says each word
# it was given, a line each, and knows --guards, built to guard a
# network and write two feeds ($1) and built to guard none and write
# none ($2), it starts each over the folder node-said ($3, over a
# stand-in metadata server) keeps, and over folders laid as it keeps
# them: in the kept realm, under the kept name, lending from the kept
# maker alone, guarding the network and writing the feeds it was built
# with, in their order, and not at all before anything is kept, where
# no maker is kept, or in a realm or from a maker that is no plain
# name, in the locale the machine gives its units.
set -euo pipefail

fed=${1:?the node, built to guard a network and write two feeds}
unfed=${2:?the node, built to guard none and write none}
keeps=${3:?node-said, over a stand-in metadata server}
# lend serve as lend-serves.nix builds it over that stand-in mycelium,
# which starts in the kept realm too and refuses the realms the node
# refuses.
serves=${4:?lend serve}
# As LANG, which is how the machine gives its units their locale, kept
# through to the node, which holds its shapes in C's order all the same.
unset LC_ALL LC_COLLATE LC_CTYPE
export LANG=${LANG:?the locale the machine gives its units}
work=$(mktemp -d)
trap 'rm -rf -- "${work}"' EXIT
fail() {
  printf 'a-made-machines-node-starts-on-what-root-kept: %s\n' "$1" >&2
  exit 1
}

# Without the locale in force, the shapes below would be tried only in
# C's order, where each guard already holds: in force, ö is one letter
# that [a-z] takes in (a-made-machine-keeps-what-its-metadata-says.sh).
accented=ö
((${#accented} == 1)) && [[ ${accented} =~ ^[a-z]$ ]] ||
  fail "the machine's locale, ${LANG}, isn't in force, so nothing here tries the C guards"

# kept NAME REALM FROM: a folder as node-said keeps one, with no maker
# where FROM is "-".
kept() {
  mkdir -p "${work}/$1"
  printf '{}\n' >"${work}/$1/declared.json"
  printf '%s\n' "$2" >"${work}/$1/realm"
  printf 'made-gcp-machine-a\n' >"${work}/$1/name"
  [[ $3 == - ]] || printf '%s\n' "$3" >"${work}/$1/from"
}
# started NAME [NODE]: the node started over the folder NAME in the
# machine's locale, what it said left in ${says} and how it ended in
# ${ended}.
started() {
  ended=0
  says=$(env -i PATH="${PATH}" LANG="${LANG}" LOCALE_ARCHIVE="${LOCALE_ARCHIVE:?}" \
    XDG_RUNTIME_DIR="${work}" said="${work}/$1" kit=/kit \
    senses=/senses workerUid=4242 "${2:-${fed}}" 2>&1) || ended=$?
}
# served NAME [BUDGET [LISTEN]]: lend serve started over the folder NAME
# the same way, its unit naming the budget BUDGET, else asked, and the
# socket LISTEN, else one of this test's, each unnamed where it is "-".
served() {
  local named=()
  [[ ${2-asked} == - ]] || named+=(budget="${2-asked}")
  [[ ${3-set} == - ]] || named+=(listen="${work}/lend.sock")
  ended=0
  says=$(env -i PATH="${PATH}" LANG="${LANG}" LOCALE_ARCHIVE="${LOCALE_ARCHIVE:?}" \
    said="${work}/$1" "${named[@]}" "${serves}" 2>&1) || ended=$?
}
# With no bar's words, the start ends with the siblings' ways and the
# ssh options the machine always says.
last=(--ssh-file /var/lib/mycelium-ways/ssh-file
  --ssh-option IdentityFile=/var/lib/room-bar/link/key
  --ssh-option IdentitiesOnly=yes
  --ssh-option "UserKnownHostsFile=/var/lib/room-bar/known_hosts /var/lib/mycelium-ways/known_hosts"
  --ssh-option StrictHostKeyChecking=yes --ssh-option BatchMode=yes)
# meant REALM FOLDER [FEED]...: leaves in ${want} the words a start in
# REALM over FOLDER gives, writing each FEED, and guarding the network
# the node given feeds was built to guard.
meant() {
  local realm=$1 folder=$2 feeds=() feed guards=()
  shift 2
  for feed in "$@"; do feeds+=(--feeds-dir "${feed}"); done
  (($# == 0)) || guards=(--guards made-up-network)
  printf -v want '%s\n' --realm "${realm}" node --machine made-gcp-machine-a \
    --declared "${work}/${folder}/declared.json" --kit /kit --lends-from home \
    --worker-socket "/run/mycelium/${realm}-worker.sock" --worker-uid 4242 \
    "${guards[@]}" --steer /var/lib/mycelium-steer "${feeds[@]}" --refused-again-after 300 --eases \
    --eases-sleep /var/lib/mycelium-ease --senses /senses --worker-senses \
    --way /run/mycelium-way/way --ways /var/lib/mycelium-ways/ways "${last[@]}"
  want=${want%$'\n'}
}

# Before root keeps anything, no node starts, and it says why, and nor
# does lend serve.
mkdir "${work}/nothing"
started nothing
((ended == 1)) || fail "a node started before anything was kept, ending ${ended}: ${says}"
[[ ${says} == *'what the metadata says is not kept yet'* ]] ||
  fail "a node not started before anything was kept didn't say why: ${says}"
served nothing
((ended == 1)) && [[ ${says} == *'what the metadata says is not kept yet'* ]] ||
  fail "lend serve before anything was kept didn't end saying why (${ended}): ${says}"

# Over what node-said kept of a metadata server's words, the very
# folder, it starts in that realm, lending from that maker, guards the
# network and writes the feeds it was built with, in their order: so
# the names node-said keeps by are the names the start reads by.
answers=${work}/metadata
mkdir -p "${answers}/attributes"
printf work >"${answers}/attributes/mycelium-realm"
printf made-gcp-machine-a >"${answers}/name"
printf home >"${answers}/attributes/mycelium-from"
printf 2026-11-23T04:00:00Z >"${answers}/attributes/mycelium-leaves-at"
printf none >"${answers}/attributes/mycelium-carries"
says=$(answers=${answers} said=${work}/told said_lock=${work}/node-said.lock \
  restarted=${work}/restarted "${keeps}" 2>&1) || fail "node-said kept nothing to start on: ${says}"
started told
((ended == 0)) || fail "a node told its maker didn't start: ${says}"
meant work told first=/run/first-feed second=/var/lib/second-feed
[[ ${says} == "${want}" ]] ||
  fail "a node told its maker started other than meant: ${says}"
# lend serve starts over that folder in its realm, listening where and
# asking the budget its unit names, and not at all where it names
# neither.
served told
((ended == 0)) || fail "lend serve over what node-said kept didn't start: ${says}"
printf -v want '%s\n' --realm work lend serve --listen "${work}/lend.sock" --budget asked
[[ ${says} == "${want%$'\n'}" ]] || fail "lend serve started other than meant: ${says}"
served told -
((ended != 0)) && [[ ${says} == *budget* ]] ||
  fail "lend serve asking no budget started, or didn't say so (${ended}): ${says}"
served told asked -
((ended != 0)) && [[ ${says} == *listen* ]] ||
  fail "lend serve listening nowhere started, or didn't say so (${ended}): ${says}"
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

# A folder kept before the maker was asked holds none, and starts none.
kept unmade work -
started unmade
((ended == 1)) || fail "a node started with no maker kept, ending ${ended}: ${says}"
[[ ${says} == *'no maker is named in the metadata'* ]] ||
  fail "a node with no maker kept didn't say none is named: ${says}"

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
  served "realm${made}"
  ((ended == 1)) && [[ ${says} == *'no realm is named in the metadata'* ]] ||
    fail "lend serve told the realm '${realm}' started, or didn't say it names none: ${says}"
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
