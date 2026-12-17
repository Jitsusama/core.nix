# shellcheck shell=bash # writeShellApplication gives it bash.
# The node of a machine gcp-provider made (node-starts.nix), run by the mycelium
# account's user manager: of the realm the VM's metadata names, under the
# VM's own name, which is the place the provider said, declaring what
# the machine declares, as the provider's offers promised, and when it
# leaves: the end the provider said, named in the metadata. Declaring it
# is what has the node hand over once its work ends, so the provider is
# asked to release the machine then rather than at its end. mycelium can't
# reach the metadata server, so each is read from what root kept of it at
# boot (node-said.sh), the declaration too, given by `--declared` so the
# node trusts its fence's `runs` and never reads a file this account could
# rewrite; until that's kept, this ends, to be started again. Each session
# and run it starts finds the realm's kit, which its unit gives it as
# ${kit}, first on its path. Its model
# calls are lent by the machine that made it, the one the metadata names as
# from, and by no other. worker's sessions reach it by the realm's worker
# socket, answering the uid its unit gives as ${workerUid}, and no other.
set -euo pipefail
# The shapes below are held letter by letter, in C's order, whatever
# locale the unit is given (node-said.sh).
LC_ALL=C
# Asked what it does, it says so and starts nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-node  starts a made machine's node as root kept it

USAGE
  mycelium-node

  Run by the mycelium account's manager. It reads the
  realm, the machine's name and its maker from the folder
  its unit names, and becomes the node, lending from that
  maker alone.

EXIT
  1 nothing is kept yet, or no realm or maker is named;
  else as the node ends
EOF
  exit 0
  ;;
*) ;;
esac

[[ -e "${said:?}/declared.json" ]] || {
  printf 'mycelium-node: what the metadata says is not kept yet\n' >&2
  exit 1
}
realm=$(<"${said}/realm")
name=$(<"${said}/name")
# A folder kept before the maker was asked has none, said plainly below.
from=""
[[ -r "${said}/from" ]] && from=$(<"${said}/from")
[[ ${realm} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'mycelium-node: no realm is named in the metadata\n' >&2
  exit 1
}
[[ ${from} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'mycelium-node: no maker is named in the metadata\n' >&2
  exit 1
}
# The maker is kept as the node's own record of who made it, and laid
# anew where a link's hello kept it on its first word (node-maker.sh),
# before the node runs. Only where this account's home is, so a start
# outside a made machine writes nothing; the node starts either way,
# and where the maker's keeper itself fails, which it says it never
# does, that is said and the node still starts.
home=/home/mycelium
if [[ -d "${home}" ]]; then
  "${maker:?}" "${home}/.local/state/mycelium" "${from}" ||
    printf 'mycelium-node: node-maker ended %s, so the maker may not be kept\n' "$?" >&2
fi
# A mycelium the node took since its image was made (mycelium's take,
# KP0L6A e69201e8), at this account's own link, under folders of its
# alone that worker can't write (ISXEG8 5f102aaf): run when it leads into
# the store, else the image's own.
links=/home/mycelium/.local/state/mycelium/links
# A build on trial is counted here, not by itself, so one that dies
# before it can count still comes back (KP0L6A 1843a406; B6X0L3
# 6a99d114): take leaves mycelium.was naming the build it replaced. The
# first start beside it leaves mycelium.started; a second, the trial never
# having committed by removing both, points links/mycelium back at what
# .was names, or, where that's no build in the store, removes it for the
# image's own, and leaves mycelium.pointed-back naming the trial for the
# node that starts next to say. It removes mycelium.was first, as
# mycelium's own commit does, so a start cut off between the two leaves
# mycelium.started alone beside the build pointed back to, which the
# system's mycelium follows, never mycelium.was alone, which it reads as
# a trial (mycelium-as-taken.sh; 1OGSE7 436ffe75); the next start takes
# such a mycelium.started away, saying so. A mark is anything at its name,
# a link to nothing or a folder too, so none is written through or ends
# a start in error (1OGSE7 404ca6d9). A start counted here says so to the
# node.
counted=
if [[ -L "${links}/mycelium.was" || -e "${links}/mycelium.was" ]]; then
  counted=yes
  if [[ -L "${links}/mycelium.started" || -e "${links}/mycelium.started" ]]; then
    trial=$(readlink -- "${links}/mycelium") || trial=none
    # Left first and kept, so a start cut off partway names the trial,
    # never the build it was pointed back to.
    [[ -L "${links}/mycelium.pointed-back" ]] || {
      ln -sfn -- "${trial}" "${links}/.mycelium.pointed-back.new"
      mv -T -- "${links}/.mycelium.pointed-back.new" "${links}/mycelium.pointed-back"
    }
    back=$(realpath -e -- "${links}/mycelium.was" 2>/dev/null) || back=
    if [[ "${back}" == /nix/store/?* && -f "${back}/bin/mycelium" && -x "${back}/bin/mycelium" ]]; then
      ln -sfn -- "${back}" "${links}/.mycelium.new"
      mv -T -- "${links}/.mycelium.new" "${links}/mycelium"
    else
      rm -f -- "${links}/mycelium"
    fi
    rm -rf -- "${links}/mycelium.was" "${links}/mycelium.started"
  else
    : >"${links}/mycelium.started"
  fi
elif [[ -L "${links}/mycelium.started" || -e "${links}/mycelium.started" ]]; then
  # A start counted for no trial, by a commit or a point-back cut off
  # between its removes, taken away here as mycelium's next take takes it
  # away before its mycelium.was (take/pointed.rs; KP0L6A e1d4ceca), so
  # no count is left beside a build that stands. Said, as the one trace of
  # a commit cut off.
  rm -rf -- "${links}/mycelium.started"
  printf 'mycelium-node: took away a mycelium.started left with no trial\n' >&2
fi
# The unit's own build, said to the node whichever build then starts, so
# one that took a build lets the link go once the unit's own is later
# (mycelium's take; B6X0L3 8c61ec97). A build that doesn't read it starts
# as before.
export MYCELIUM_OWN_BUILD="${mycelium%/bin/mycelium}"
taken=$(realpath -e -- "${links}/mycelium" 2>/dev/null) || taken=
[[ "${taken}" == /nix/store/?* && -f "${taken}/bin/mycelium" && -x "${taken}/bin/mycelium" ]] ||
  taken=
# A build taken runs only while a key the unit names now signs it, by
# nix's own check, so taking a key out of the unit withdraws the builds
# it let in, which nothing else would: a committed build is otherwise run
# as it is at every start (9R6RA6 9877b56b). The keys are read as core
# reads them (mycelium/src/take/keys.rs): the house key, and beside it,
# only where that isn't empty, the space-parted keys of
# MYCELIUM_TAKE_KEY_ALSO. One no such key signs is withdrawn, its link
# and any trial's marks with it, so it is neither run, counted nor
# pointed back to, and the system's mycelium follows the image's own too
# (mycelium-as-taken.sh). Where nix can't say, as when its daemon is
# down, the image's own runs and the link stays for a start that can.
# The image's own build, linked, is run without asking, since the image
# holds it unsigned.
if [[ -n "${taken}" && "${taken}" != "${MYCELIUM_OWN_BUILD}" ]]; then
  keys=
  [[ -z "${MYCELIUM_TAKE_KEY-}" ]] || keys="${MYCELIUM_TAKE_KEY} ${MYCELIUM_TAKE_KEY_ALSO-}"
  signed=0
  "${nix:?}" --extra-experimental-features nix-command store verify --no-contents \
    --sigs-needed 1 --option trusted-public-keys "${keys}" --option secret-key-files '' \
    -- "${taken}" >/dev/null 2>&1 || signed=$?
  # nix ends 2 only where each path was read and some bore no
  # signature it trusts; any other failure leaves the question open.
  if ((signed == 2)); then
    rm -rf -- "${links}/mycelium" "${links}/mycelium.was" "${links}/mycelium.started"
    counted=
    printf 'mycelium-node: withdrew %s, which no key the unit names signs; the image'"'"'s own starts\n' "${taken}" >&2
    taken=
  elif ((signed != 0)); then
    printf 'mycelium-node: no store said whether a key the unit names signs %s; the image'"'"'s own starts\n' "${taken}" >&2
    taken=
  fi
fi
[[ -z "${taken}" ]] || mycelium=${taken}/bin/mycelium
[[ -z "${counted-}" ]] || export MYCELIUM_START_COUNTED=1
# The room's readers of what its sessions wrote, which the machine's
# own repository builds: the one the unit names as ${recalls}, for
# each search, given by
# `--recalls-with`, and the one it names as ${entries}, for each ask for
# a session's entries, which a portal's :Record reads, given by
# `--entries-with`; a node given none of the second refuses every such
# ask, so :Record showed nothing of a room's session (PUR3W9 f61a5084).
# Each goes as a JSON list of its one word only to a mycelium that says,
# asked here, that it knows the word (mycelium 407d0de3c): an unknown
# word would keep the node from starting at all, and a build taken or
# pointed back above may be older than it, so the build that starts is
# the one asked, once for all three words here. Each is given only by a
# store path of plain names, which can't break the list; else the node
# starts without it and answers each search as unread, or refuses each
# ask.
help=$("${mycelium}" --realm "${realm}" node --help 2>/dev/null) || help=
recallsWith=()
entriesWith=()
segment='/[A-Za-z0-9+_-][A-Za-z0-9+._-]*'
plain="^/nix/store/[0-9a-z]{32}-[A-Za-z0-9+._-]+(${segment})*$"
[[ ! "${recalls-}" =~ ${plain} || "${help}" != *--recalls-with* ]] ||
  recallsWith=(--recalls-with "[\"${recalls}\"]")
[[ ! "${entries-}" =~ ${plain} || "${help}" != *--entries-with* ]] ||
  entriesWith=(--entries-with "[\"${entries}\"]")
# The taints file root lays, the one the unit names as ${taints}, whose
# lines keep the work this node places off the machines they name, goes
# the same way by `--vias-taints`, named by an absolute path of plain
# names, so a line laid on a room binds that room's placing and not
# home's alone (GEC99M afe103b4).
viasTaints=()
plainFile="^(${segment})+$"
[[ ! "${taints-}" =~ ${plainFile} || "${help}" != *--vias-taints* ]] ||
  viasTaints=(--vias-taints "${taints}")
# The network a room's node guards, the one it was built to name
# (${guards}, node-starts.nix), or none where it was built to name
# none: mycelium guards one by name whatever a node says
# (mycelium/src/guarded.rs, `const ALWAYS`) until every node is started
# with it, so a node that names it here lets mycelium stop naming it
# (FCF1K1 8fc0ef51). Given, as the readers are, only
# to a mycelium that knows `--guards`; a build that doesn't still guards
# that network by its own source, or guards none at all. The word is
# known only whole, so help naming only a longer word that starts the
# same isn't taken for it.
guardsWith=()
knowsGuards='(^|[[:space:],])--guards([[:space:]=,]|$)'
[[ -z "${guards-}" || ! "${help}" =~ ${knowsGuards} ]] || guardsWith=(--guards "${guards}")
# What its lender feeds it goes where it was built to put each feed
# (${feeds}, node-starts.nix: a word for each, the feed's name, `=` and
# its folder, in the order given), each a folder its machine makes and
# says who reads; any other feed is written nowhere.
feedsWith=()
read -ra feedsGiven <<<"${feeds-}"
for feed in "${feedsGiven[@]}"; do
  feedsWith+=(--feeds-dir "${feed}")
done
# Steers go to a folder outside this account's home, which worker can't
# enter; the mesh group (mycelium and worker) holds it, so a lane reads
# what's steered to it (KP0L6A, 85PKB2 1b0c96de; ISXEG8 a056d7a2: no
# other-read or other-write). A link to another room
# that turned this one away is dialled again after five minutes, since a
# room's key is let in only as each is made (KP0L6A 7ce31339).
# The links to the rooms older than this one, as the room's startup
# script keeps them, one line of --ssh-file (--ssh from older bars) and
# --ssh-option words, in a file
# of root's and this account's alone (PUR3W9's room bar); with ssh on the
# path, since the node spawns it for each and its unit's path holds none.
# Read here, not by a rewrite of this line, which missed it once the line
# grew past --steer (9R6RA6 cf203e2c). Where there is none, none is added.
# The node looks each minute at what it would do to ease the room while
# it is over its limits and keeps each choice in its state's `eases`, a
# file a day (`--eases`; VTE40Q de2c0d5c). Of its eases it does only
# sleeps: it asks an idle session to park in the one folder it alone
# writes and each session's pi reads (its machine's ease folder; VTE40Q
# 0d1b6c1c). Its carries wait for a room to name where it sheds, never
# onto the person's machines.
# What its cells may sense of outside sources is the table its unit names
# as ${senses}, a file of the store's; a unit that
# names none starts no node. A room's reader and lanes are worker, which
# opens no node's socket, so the worker socket is opened to what cells
# sense by `--worker-senses`, said on this line alone and by no file a
# room keeps (HBZALA a0bb7772, 3911c37e): the cover of what they want to
# a reader, what it found taken as worker's word, and a lane told what
# its own cell senses. The bar's words can't unsay them: a file of the
# bar's that says either is of no shape the bar writes, so the node
# starts with none of its words, and were a second of either to reach
# mycelium all the same, it takes each once and would start no node,
# as a check in the machine's own repository holds.
# Of the bar's file the node is given only what the bar writes, so a
# room's node never runs other than its image says unseen (HBZALA
# 988b1547; PUR3W9 113bdf02). That's one line of words, each whole and
# with its value's shape: the file its siblings are read from each 30 s,
# the five ssh options, and, from bars before begin13, a sibling as
# mycelium at a 10/8 address. Any sibling comes with all five options, so
# ssh never falls to its own keys or known hosts. Nothing that opens a
# socket or widens who one answers, as `--worker-senses` would, is ever
# on it: the image alone says those, and the bar's siblings' file is
# taken once. A file of any other shape, or a thing there that is
# no regular file, or a file the node can't read, is said by name to the
# node's journal, and the node starts with none of its words, so it still
# runs, alone, marked so, until the bar's file changes: the bar restarts
# the node only when it writes the file anew, so a mend of another kind,
# its rights among them, starts it again by the mark, which root's watch
# of the file reads (its machine's mycelium-node-bar; PUR3W9 d729a25f). No
# file there, an empty one or one line of blanks says no words, and is
# said by none. The lines of
# the siblings' file are mycelium's to judge (src/link/discovery.rs), not
# this reader's, so the 10/8 rule binds older bars only.
# Of the bar's words the node is given its siblings alone, the bar's file
# first, so a room both files name is dialled for home's word. After them
# come the siblings the room's ways name (node-ways-read.sh), and the
# five ssh options, which the image says whether the bar gave siblings or
# none: the bar's, but with the ways' known hosts beside the bar's, since
# ssh takes the first of each option and reads every file one names.
peers=()
barLinks=()
waysLinks=(--ssh-file /var/lib/mycelium-ways/ssh-file)
sshOptions=(--ssh-option IdentityFile=/var/lib/room-bar/link/key --ssh-option IdentitiesOnly=yes
  --ssh-option "UserKnownHostsFile=/var/lib/room-bar/known_hosts /var/lib/mycelium-ways/known_hosts"
  --ssh-option StrictHostKeyChecking=yes --ssh-option BatchMode=yes)
refused=
peerArgs=/var/lib/room-bar/link/args
# A sibling's address: mycelium at 10/8, each part a number to 255.
octet='(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])'
barIs() {
  printf 'mycelium-node: %s %s, so the node starts with none of its words\n' \
    "${peerArgs}" "$1" >&2
  peers=()
  refused=yes
}
barSays() {
  local shown
  printf -v shown '%q' "${word}"
  [[ -z "${value}" ]] || printf -v shown '%s %q' "${shown}" "${value}"
  barIs "says ${shown}, which is no word the room bar may say"
}
if [[ -L "${peerArgs}" ]]; then
  barIs "is a link, which the room bar never writes"
elif [[ -e "${peerArgs}" && ! -f "${peerArgs}" ]]; then
  barIs "is no regular file, which the room bar never writes"
elif [[ -s "${peerArgs}" ]]; then
  if ! mapfile -t lines 2>/dev/null <"${peerArgs}"; then
    barIs "can't be read, so its words can't be judged"
  elif ((${#lines[@]} > 1)); then
    barIs "holds more than one line, which the room bar never writes"
  else
    read -ra peers <<<"${lines[0]-}"
  fi
  export PATH="${PATH:+${PATH}:}/run/current-system/sw/bin"
fi
declare -A given=()
siblings=
for ((at = 0; at < ${#peers[@]}; at += 2)); do
  word=${peers[at]}
  value=${peers[at + 1]-}
  case "${word} ${value}" in
  "--ssh-file /var/lib/room-bar/link/ssh-file")
    siblings=yes
    [[ -z "${given[ssh-file]-}" ]] || barIs "says --ssh-file twice, which the room bar never writes"
    given[ssh-file]=yes
    ;;
  "--ssh-option IdentityFile=/var/lib/room-bar/link/key") given[IdentityFile]=yes ;;
  "--ssh-option IdentitiesOnly=yes") given[IdentitiesOnly]=yes ;;
  "--ssh-option UserKnownHostsFile=/var/lib/room-bar/known_hosts") given[UserKnownHostsFile]=yes ;;
  "--ssh-option StrictHostKeyChecking=yes") given[StrictHostKeyChecking]=yes ;;
  "--ssh-option BatchMode=yes") given[BatchMode]=yes ;;
  "--ssh "*)
    siblings=yes
    [[ ${value} =~ ^mycelium@10(\.${octet}){3}$ ]] || barSays
    ;;
  *) barSays ;;
  esac
done
if [[ -n "${siblings}" ]] && ((${#peers[@]} > 0)); then
  for option in IdentityFile IdentitiesOnly UserKnownHostsFile StrictHostKeyChecking BatchMode; do
    [[ -n "${given[${option}]-}" ]] && continue
    barIs "names siblings without the ssh option ${option}, which the room bar always gives"
    break
  done
fi
# What stands of the bar's words once judged, less its ssh options.
for ((at = 0; at < ${#peers[@]}; at += 2)); do
  [[ "${peers[at]}" == --ssh-option ]] || barLinks+=("${peers[@]:at:2}")
done
# The mark root's mycelium-node-bar reads, in this account's runtime
# folder; a start that takes the bar's words, or finds none, lets it go.
alone=${XDG_RUNTIME_DIR:-/run/user/${UID}}/mycelium-node.alone
if [[ -n "${refused-}" ]]; then
  { : >"${alone}"; } 2>/dev/null ||
    printf 'mycelium-node: %s could not be kept, so no change of the bar'\''s file starts the node again\n' "${alone}" >&2
else
  rm -f -- "${alone}" 2>/dev/null || true
fi
# --way is given always: the node reads the room's own way, which root
# writes once the bar lays its key (node-way.sh), every 30 seconds, and
# one not there yet is said in its log and read again, where a node
# started without it never says its way (KP0L6A 7a510f3b). It writes
# every way it holds to --ways, which root's mycelium-ways-read reads.
exec "${mycelium:?}" --realm "${realm}" node --machine "${name}" \
  --declared "${said}/declared.json" --kit "${kit:?}" --lends-from "${from}" \
  --worker-socket "/run/mycelium/${realm}-worker.sock" --worker-uid "${workerUid:?}" \
  "${guardsWith[@]}" --steer /var/lib/mycelium-steer "${feedsWith[@]}" \
  --refused-again-after 300 --eases "${recallsWith[@]}" "${entriesWith[@]}" "${viasTaints[@]}" \
  --eases-sleep /var/lib/mycelium-ease --senses "${senses:?}" --worker-senses \
  --way /run/mycelium-way/way --ways /var/lib/mycelium-ways/ways \
  "${barLinks[@]}" "${waysLinks[@]}" "${sshOptions[@]}"
