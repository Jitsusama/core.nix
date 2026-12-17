# shellcheck shell=bash
# The node's start (node-starts.sh, $1) gives the node the room's reader
# of what its sessions wrote, by `--recalls-with` and a JSON list of its
# one word, and its reader of a session's entries the same way by
# `--entries-with`, each only where the unit names it by a store path of
# plain names and the mycelium that starts says, asked `node --help` in
# the realm, that it knows that word: the build taken, where one is, not
# the image's. A mycelium that doesn't know a word, a reader named
# outside the store or by a word that could break the list, or none
# named, it starts without that one, asking the mycelium once all the
# same, since it asks there whether to name the guarded network
# (a-nodes-start-names-the-guarded-network.sh). Run against a stand-in
# for the image's mycelium, written here, that knows each word only
# where a file says so, and a stand-in build in the store ($2) that
# knows both, each saying each word it was given, a line each; and a nix
# that says the build taken is signed by the unit's key, as the start
# asks it (a-node-starts-no-build-its-keys-dont-sign.sh holds that).
set -o errexit
set -o nounset
set -o pipefail

source=$1
knowing=$2
here=${PWD}
# How it fails and what root kept are every such test's,
# handed in by their store path; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/a-nodes-start-begins.sh
source "${begins:?a-nodes-start-begins.sh, by its path}"
printf '#!%s\nexit 0\n' "${BASH}" >bin/nix
chmod +x bin/nix
# The image's mycelium: asked for its help, it notes the words it was
# asked by and names --recalls-with only where `knows` is and
# --entries-with only where `knows-entries` is; otherwise it says each
# word.
cat >bin/mycelium <<STAND
#!${BASH}
for word in "\$@"; do
  if [[ \${word} == --help ]]; then
    printf '%s\n' "\$*" >>${here}/asked
    [[ ! -e ${here}/knows ]] || echo '      --recalls-with <JSON>'
    [[ ! -e ${here}/knows-entries ]] || echo '      --entries-with <JSON>'
    echo '      --senses <SENSES>'
    exit 0
  fi
done
printf '%s\n' "\$@"
STAND
chmod +x bin/mycelium
lays_start "${source}" "${here}"
reader=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-node-pi-recall/bin/pi-recall
given=$'--eases\n--recalls-with\n["'"${reader}"$'"]\n--eases-sleep\n'
entries=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-node-pi-record/bin/pi-record
# Starts the node with the unit naming the reader $2 and the entries'
# reader $3, each none where it is unset, failing as $1 says where it
# ends in error, and leaves what it said in ${said}.
starts() {
  local recalls=()
  [[ -z "${2+set}" ]] || recalls=(recalls="$2")
  [[ -z "${3+set}" ]] || recalls+=(entries="$3")
  rm -f asked
  said=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${here}" said="${here}/said" kit=/nix/store/kit \
    workerUid=1001 senses=/nix/store/senses mycelium="${here}/bin/mycelium" "${recalls[@]}" \
    MYCELIUM_TAKE_KEY=house-1:key nix="${here}/bin/nix" \
    "${BASH}" start.sh 2>&1) || fail "ends in error $1" "${said}"
}
# Fails as $1 says unless the node was given the reader.
givesIt() {
  [[ "${said}" == *$'\n'"${given}"* ]] || fail "$1" "${said}"
}
# Fails as $1 says where the node was given any reader.
givesNone() {
  [[ "${said}" != *--recalls-with* && "${said}" == *$'\n--eases\n--eases-sleep\n'* ]] ||
    fail "$1" "${said}"
}

touch knows
starts "naming a reader to a mycelium that knows the word" "${reader}"
givesIt "gives no reader to a mycelium that knows the word"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium by other words than its realm's node --help" "$(<asked)"

rm knows
starts "naming a reader to a mycelium that doesn't know the word" "${reader}"
givesNone "gives a reader to a mycelium that doesn't know the word, which would never start"

touch knows
starts "naming no reader"
givesNone "gives a reader where the unit names none"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium other than once by its realm's node --help where the unit names no reader" "$(<asked)"
for word in "" /run/pi-recall '/nix/store/0123456789abcdfghijklmnpqrsvwxyz-a"b/bin/pi-recall' \
  /nix/store/0123456789abcdfghijklmnpqrsvwxyz-node-pi-recall/../../etc/passwd \
  '/nix/store/0123456789abcdfghijklmnpqrsvwxyz-node-pi-recall/bin/pi recall' \
  /nix/store/short-node-pi-recall/bin/pi-recall; do
  starts "naming the reader ${word@Q}" "${word}"
  givesNone "gives a reader named ${word@Q}, which is no store path of plain names"
done

# A build taken that knows the word, the image's not knowing it, is the
# one asked, and the node is given the reader.
rm knows
ln -s -- "${knowing}" links/mycelium
starts "naming a reader to a taken mycelium that knows the word" "${reader}"
[[ ! -e asked ]] || fail "asks the image's mycelium its help where it starts a build taken"
[[ "${said}" == *$'\ntaken --eases\ntaken --recalls-with\ntaken ["'"${reader}"$'"]\ntaken --eases-sleep\n'* ]] ||
  fail "gives a taken mycelium that knows the word no reader, asking the image's" "${said}"

# The entries' reader, which a portal's :Record reads a room's session
# by, goes after the search's to a mycelium that knows both words, alone
# to one that knows only its own, and to none that doesn't know it.
rm -f links/mycelium
touch knows knows-entries
starts "naming both readers to a mycelium that knows both words" "${reader}" "${entries}"
[[ "${said}" == *$'\n--eases\n--recalls-with\n["'"${reader}"$'"]\n--entries-with\n["'"${entries}"$'"]\n--eases-sleep\n'* ]] ||
  fail "gives a mycelium that knows both words other than both readers" "${said}"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium more than once, or by other words, for both readers" "$(<asked)"
rm knows
starts "naming the entries' reader alone to a mycelium that knows its word" "" "${entries}"
[[ "${said}" == *$'\n--eases\n--entries-with\n["'"${entries}"$'"]\n--eases-sleep\n'* ]] ||
  fail "gives a mycelium that knows only --entries-with other than the entries' reader alone" "${said}"
rm knows-entries
starts "naming the entries' reader to a mycelium that doesn't know its word" "${reader}" "${entries}"
[[ "${said}" != *--entries-with* ]] ||
  fail "gives the entries' reader to a mycelium that doesn't know the word, which would never start" "${said}"
touch knows-entries
starts "naming an entries' reader outside the store" "${reader}" /run/pi-record
[[ "${said}" != *--entries-with* ]] ||
  fail "gives an entries' reader named outside the store" "${said}"
