# shellcheck shell=bash
# The node's start (node-starts.sh, $1) tells the node the taints file
# root lays, by `--vias-taints` and the file, only where the unit names
# it by an absolute path of plain names and the mycelium that starts
# says, asked `node --help` in the realm, that it knows the word: a word
# it doesn't know would keep the node from starting at all. A file named
# by a word that isn't such a path, or none named, it starts without,
# asking the mycelium once all the same, since it asks there whether to
# name the guarded network (a-nodes-start-names-the-guarded-network.sh),
# and it asks once where it names a reader and the file. Run against a
# stand-in for the image's mycelium, written here, that knows each word
# only where a file says so, saying each word it was given, a line each.
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
# How it fails and what root kept are every such test's,
# handed in by their store path; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/a-nodes-start-begins.sh
source "${begins:?a-nodes-start-begins.sh, by its path}"
# The image's mycelium: asked for its help, it notes the words it was
# asked by and names --vias-taints only where `knows` is and
# --recalls-with only where `knows-recalls` is; otherwise it says each
# word.
cat >bin/mycelium <<STAND
#!${BASH}
for word in "\$@"; do
  if [[ \${word} == --help ]]; then
    printf '%s\n' "\$*" >>${here}/asked
    [[ ! -e ${here}/knows ]] || echo '      --vias-taints <VIAS_TAINTS>'
    [[ ! -e ${here}/knows-recalls ]] || echo '      --recalls-with <JSON>'
    echo '      --senses <SENSES>'
    exit 0
  fi
done
printf '%s\n' "\$@"
STAND
chmod +x bin/mycelium
lays_start "${source}" "${here}"
file=/var/lib/mycelium-taints/vias-taints
reader=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-node-pi-recall/bin/pi-recall
# Starts the node with the unit naming the taints file $2 and the reader
# $3, each none where it is unset, failing as $1 says where it ends in
# error, and leaves what it said in ${said}.
starts() {
  local named=()
  [[ -z "${2+set}" ]] || named=(taints="$2")
  [[ -z "${3+set}" ]] || named+=(recalls="$3")
  rm -f asked
  said=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${here}" said="${here}/said" kit=/nix/store/kit \
    workerUid=1001 senses=/nix/store/senses mycelium="${here}/bin/mycelium" "${named[@]}" \
    "${BASH}" start.sh 2>&1) || fail "ends in error $1" "${said}"
}
# Fails as $1 says unless the node was told the file, once.
toldIt() {
  [[ "${said}" == *$'\n--vias-taints\n'"${file}"$'\n'* ]] || fail "$1" "${said}"
  local times
  times=$(grep -cx -- --vias-taints <<<"${said}") || times=0
  ((times == 1)) || fail "$1, more than once" "${said}"
}
# Fails as $1 says where the node was told any taints file.
toldNone() {
  [[ "${said}" != *--vias-taints* ]] || fail "$1" "${said}"
}

touch knows
starts "naming the taints file to a mycelium that knows the word" "${file}"
toldIt "doesn't tell a mycelium that knows the word the taints file"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium by other words than its realm's node --help" "$(<asked)"

rm knows
starts "naming the taints file to a mycelium that doesn't know the word" "${file}"
toldNone "tells a mycelium that doesn't know the word a taints file, which would never start"

touch knows
starts "naming no taints file"
toldNone "tells the node a taints file where the unit names none"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium other than once by its realm's node --help where the unit names no file" "$(<asked)"
for word in "" vias-taints /var/lib/mycelium-taints/../../etc/passwd \
  '/var/lib/mycelium taints/vias-taints' '/var/lib/mycelium-taints/vias"taints' \
  /var/lib/mycelium-taints/; do
  starts "naming the taints file ${word@Q}" "${word}"
  toldNone "tells the node a taints file named ${word@Q}, which is no absolute path of plain names"
done

# A reader and the file both named ask the mycelium once, and each goes
# by its own word.
touch knows-recalls
starts "naming the taints file and a reader to a mycelium that knows both" "${file}" "${reader}"
toldIt "doesn't tell a mycelium that knows both words the taints file beside the reader"
[[ "${said}" == *$'\n--recalls-with\n["'"${reader}"$'"]\n'* ]] ||
  fail "gives no reader beside the taints file to a mycelium that knows both" "${said}"
[[ "$(<asked)" == "--realm work node --help" ]] ||
  fail "asks the mycelium more than once, or by other words, for a reader and the file" "$(<asked)"
