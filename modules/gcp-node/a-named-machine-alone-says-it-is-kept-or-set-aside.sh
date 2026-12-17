# shellcheck shell=bash # run by the check with nixpkgs' bash.
# The check a-named-machine-alone-says-it-is-kept-or-set-aside: node-said
# as node-said.nix builds it (node-said.sh's declares), run as root runs
# it at boot and at a switch, over a stand-in metadata server
# (metadata-stands-in.sh) and a system that declares taints of its own,
# a `cordoned` that only prefers not among them, and saying in a file
# beside what it keeps each time it starts the node again.
#
# - The machine whose name is on the list of those kept says `kept`, and
#   nothing of being set aside; the one on the list of those set aside
#   says the one taint mycelium reads so, `cordoned` refusing never,
#   laid over the system's own of that key and beside its others, and
#   nothing of being kept; over a system that declares no taint, that
#   one taint alone. Each says in a line which word the list gave it.
# - A machine root's own mark keeps, set aside by the list, says `kept`
#   alone and says so in a line: the mark wins, laid before the
#   machine's first boot or since.
# - A machine of any other name says what a node-said with empty lists
#   says of it, byte for byte: one whose name only starts or ends as a
#   listed one does, the ten digits alone, and one no list comes near.
# - The word reaches a running machine at the switch that brings the
#   list: the declaration is laid anew, for reading alone, and the node
#   started again once; run again nothing is laid and no node started;
#   and on a system whose lists name it no more, the word is taken away
#   the same way. A machine no list names is laid nothing at either
#   switch, and its node is left running.
# - A machine taken off the list of those kept that root's own mark
#   keeps still says `kept`.
#
#   bash a-named-machine-alone-says-it-is-kept-or-set-aside.sh \
#     NAMING UNNAMING KEPT ASIDE BARE
#
# NAMING is node-said built with lists naming KEPT among those kept and
# ASIDE among those set aside, UNNAMING the same with empty lists, and
# BARE as NAMING over a system that declares no taint.
set -euo pipefail

naming=${1:?node-said with lists that name the two machines}
unnaming=${2:?node-said with empty lists}
keptName=${3:?the name on the list of machines kept}
asideName=${4:?the name on the list of machines set aside}
bare=${5:?node-said with those lists over a system that declares no taint}
work=$(mktemp -d)
fail() {
  printf 'a-named-machine-alone-says-it-is-kept-or-set-aside: %s\n' "$1" >&2
  exit 1
}

# runs PROGRAM MACHINE NAME: the node-said PROGRAM run over the machine
# MACHINE, a folder of its own here so no mark laid for one is another's,
# whose metadata names it NAME; what it says in says, how it ended in
# ended, and how many times it has started the node again in again.
# Its lock is a file in that folder, where a machine's is root's in
# /run (node-said.sh's said_lock).
runs() {
  local answers=${work}/$2/metadata
  mkdir -p "${answers}/attributes"
  printf '%s' work >"${answers}/attributes/mycelium-realm"
  printf '%s' "$3" >"${answers}/name"
  printf '%s' home >"${answers}/attributes/mycelium-from"
  printf '%s' 2026-11-23T04:00:00Z >"${answers}/attributes/mycelium-leaves-at"
  printf '%s' none >"${answers}/attributes/mycelium-carries"
  set +e
  says=$(answers=${answers} said=${work}/$2/said said_lock=${work}/$2/node-said.lock "$1" 2>&1)
  ended=$?
  set -e
  again=0
  [[ ! -e ${work}/$2/said.started-again ]] || again=$(wc -l <"${work}/$2/said.started-again")
}
# declared MACHINE: what the machine MACHINE declares, on one line.
declared() {
  jq -c . "${work}/$1/said/declared.json"
}
# words MACHINE: whether MACHINE says kept, and each taint it declares
# as its key and how hard it refuses, on one line.
words() {
  jq -c '[(if has("kept") then .kept else "unsaid" end), [.taints[]? | "\(.key) \(.effect)"]]' \
    "${work}/$1/said/declared.json"
}

systems='["unsaid",["person-works prefer_not","cordoned prefer_not"]]'
keeps='[true,["person-works prefer_not","cordoned prefer_not"]]'
asides='["unsaid",["person-works prefer_not","cordoned never"]]'

# At its first boot, each named machine says its own word alone.
runs "${naming}" keptfirst "${keptName}"
((ended == 0)) || fail "node-said refused the machine named kept: ${says}"
said=$(words keptfirst)
[[ ${said} == "${keeps}" ]] || fail "the machine named kept declared ${said} at its first boot"
[[ ${says} == *"node-said: ${keptName} is named kept by its system's list"* && ${says} != *'set aside'* ]] ||
  fail "the machine named kept didn't say the list named it kept, and that alone: ${says}"
runs "${naming}" asidefirst "${asideName}"
((ended == 0)) || fail "node-said refused the machine set aside: ${says}"
said=$(words asidefirst)
[[ ${said} == "${asides}" ]] || fail "the machine set aside declared ${said} at its first boot"
why=$(jq -r '.taints[] | select(.key == "cordoned") | .why' "${work}/asidefirst/said/declared.json")
[[ ${why} == "set aside from new work by its system's list of named machines" ]] ||
  fail "the machine set aside says why as: ${why}"
[[ ${says} == *"node-said: ${asideName} is set aside from new work by its system's list"* && ${says} != *'named kept'* ]] ||
  fail "the machine set aside didn't say the list set it aside, and that alone: ${says}"
# Over a system that declares no taint, the list's is the only one.
runs "${bare}" asidebare "${asideName}"
said=$(words asidebare)
((ended == 0)) && [[ ${said} == '["unsaid",["cordoned never"]]' ]] ||
  fail "the machine set aside, on a system that declares no taint, declared ${said} (${ended}): ${says}"
runs "${bare}" keptbare "${keptName}"
said=$(words keptbare)
((ended == 0)) && [[ ${said} == '[true,[]]' ]] ||
  fail "the machine named kept, on a system that declares no taint, declared ${said} (${ended}): ${says}"

# A machine root's own mark keeps is never said set aside, whether the
# mark lay there at its first boot or was laid since.
mkdir -p "${work}/asidemarked"
: >"${work}/asidemarked/room-kept"
runs "${naming}" asidemarked "${asideName}"
said=$(words asidemarked)
((ended == 0)) && [[ ${said} == "${keeps}" ]] ||
  fail "a machine root's mark keeps, set aside by the list, declared ${said} at its first boot (${ended}): ${says}"
[[ ${says} == *"node-said: ${asideName} is set aside by its system's list but is kept, so it declares kept alone"* ]] ||
  fail "a machine root's mark keeps, set aside by the list, didn't say the mark won: ${says}"
: >"${work}/asidefirst/room-kept"
runs "${naming}" asidefirst "${asideName}"
said=$(words asidefirst)
((ended == 0)) && [[ ${said} == "${keeps}" && ${says} == *'laid anew from'* ]] ||
  fail "a machine set aside that root's mark has kept since declared ${said} (${ended}): ${says}"

# Any other name says what a node-said with empty lists says of it.
count=0
for other in "${keptName}0" "${keptName%?}" "x${asideName}" "${asideName#?}" "${keptName##*-}" \
  made-gcp-machine-none-1600000000; do
  count=$((count + 1))
  runs "${naming}" "other${count}" "${other}"
  ((ended == 0)) || fail "node-said refused a machine named ${other}: ${says}"
  runs "${unnaming}" "plain${count}" "${other}"
  ((ended == 0)) || fail "node-said with empty lists refused a machine named ${other}: ${says}"
  said=$(declared "other${count}")
  plain=$(declared "plain${count}")
  [[ ${said} == "${plain}" ]] ||
    fail "a machine named ${other}, on neither list, declared ${said}, not ${plain}"
  said=$(words "other${count}")
  [[ ${said} == "${systems}" ]] || fail "a machine named ${other}, on neither list, declared ${said}"
done

# switched MACHINE NAME WORDS WHAT: the machine MACHINE, named NAME,
# booted by a system whose lists are empty, then switched to one whose
# lists name NAME, where it must declare WORDS, laid anew once with its
# node started again once; then switched back, where it must declare
# what the system alone does, laid anew and its node started once more.
switched() {
  local said mode
  runs "${unnaming}" "$1" "$2"
  said=$(words "$1")
  ((ended == 0)) && [[ ${said} == "${systems}" ]] ||
    fail "$4, booted by a system that names nothing, declared ${said} (${ended}): ${says}"
  runs "${naming}" "$1" "$2"
  said=$(words "$1")
  ((ended == 0)) && [[ ${said} == "$3" && ${says} == *'laid anew from'* ]] ||
    fail "$4, switched to a system that names it, declared ${said} (${ended}): ${says}"
  ((again == 1)) || fail "$4, switched to a system that names it, started its node again ${again} times"
  mode=$(stat -c %a "${work}/$1/said/declared.json")
  [[ ${mode} == 444 ]] || fail "$4 was laid its word in a declaration open to write: ${mode}"
  runs "${naming}" "$1" "$2"
  ((ended == 0 && again == 1)) && [[ ${says} != *'laid anew from'* ]] ||
    fail "$4, already saying its word, was laid it again or its node started again (${ended}, ${again}): ${says}"
  runs "${unnaming}" "$1" "$2"
  said=$(words "$1")
  ((ended == 0 && again == 2)) && [[ ${said} == "${systems}" ]] ||
    fail "$4, switched to a system that names it no more, declared ${said} (${ended}, ${again}): ${says}"
}
switched keptlater "${keptName}" "${keeps}" 'the machine named kept'
switched asidelater "${asideName}" "${asides}" 'the machine set aside'

# A machine no list names is laid nothing at either switch.
runs "${unnaming}" unnamed made-gcp-machine-none-1600000000
before=$(declared unnamed)
for system in "${naming}" "${unnaming}"; do
  runs "${system}" unnamed made-gcp-machine-none-1600000000
  said=$(declared unnamed)
  ((ended == 0 && again == 0)) && [[ ${said} == "${before}" && ${says} != *'laid anew from'* ]] ||
    fail "a machine no list names was laid a declaration anew at a switch (${ended}, ${again}): ${says}"
done

# Taken off the list, a machine root's own mark keeps still says kept.
runs "${naming}" marked "${keptName}"
: >"${work}/marked/room-kept"
runs "${unnaming}" marked "${keptName}"
said=$(words marked)
((ended == 0)) && [[ ${said} == "${keeps}" ]] ||
  fail "a machine taken off the list that root's mark keeps declared ${said} (${ended}): ${says}"
