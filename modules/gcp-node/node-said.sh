# shellcheck shell=bash # writeShellApplication gives it bash.
# Run by root at boot on a machine gcp-provider made (nixos.nix): keeps on
# its first boot, in the folder ${said} on the boot disk, what the node
# reads of the VM's metadata, its realm, its name, its end and the
# machine that made it, which lends its model calls, one file each, open
# to read and to nobody to write,
# and declared.json, what the machine declares (${declared}) with that end
# as when it leaves, the declaration the node is started with, which
# mycelium trusts for its fence's `runs` only as root's.
# Only root reaches the metadata server, so the node, which runs as
# mycelium, reads these instead, and metadata changed after the provider
# made the VM changes nothing the node was told. Each is asked again while
# the metadata server doesn't answer, as it may not at once at boot. It is
# written beside ${said} first and put in place whole, and a folder already
# there is left as it is, since what was kept on the first boot is the
# provider's: kept outside /run, a reset after the metadata was changed
# reads nothing again, but for a later end (later_end).
#
# Asked by the one word `takes`, as whatever lays the machine a newer
# harness asks it once it has, it lays again beside what's kept the one
# line of what a carry's arrival takes here (takes_said) and does
# nothing else; before anything is kept it keeps nothing. Any other
# word is asked wrongly and ends 64.
set -euo pipefail
# Asked what it does, it says so and ends before it asks the metadata
# or touches what is kept, so the ask is safe on a made machine.
case ${1-} in
-h | --help)
  cat <<'EOF'
node-said  keeps what a made machine's metadata says

USAGE
  node-said [takes]

  Run by root as the machine boots. It keeps the realm, the
  machine's name, its end and its maker for the node, once,
  and takes a later end at a later boot. With takes, it lays
  again only the line of what a carry's arrival takes here.

EXIT
  0 kept, or kept before · 1 not kept, with why on stderr
  64 asked by another word
EOF
  exit 0
  ;;
*) ;;
esac
# The shapes below are held letter by letter, in C's order, whatever
# locale the unit is given: under en_US.UTF-8, [a-z] takes in letters
# such as ö.
LC_ALL=C
(($# == 0)) || [[ $# == 1 && $1 == takes ]] || {
  printf 'node-said: asked with no word, or with takes alone\n' >&2
  exit 64
}
# One run at a time changes what's kept: a run for the line alone and
# the unit's own each copy what's kept and swap it in whole, so two at
# once could swap an older copy over a newer. The lock is a file of
# root's alone under /run, made here open to no other account, held
# until this ends and gone at a boot, so nothing is left beside what's
# kept; the tests name another (said_lock). No account but root opens
# it, so none but root holds it: a lock on anything worker can open,
# as the folder above ${said} is, is worker's to take and keep, and
# every run would then wait at its start for good. The wait for it
# ends: each run that holds it ends in its own time, by the limits on
# its asks, and the lock is handed to nothing worker runs (takes_said),
# which could otherwise hold it past this run's end. A lock that can't
# be opened ends the run, nothing changed.
said_lock=${said_lock:-/run/node-said.lock}
masked=$(umask)
umask 077
if ! { exec {held}>>"${said_lock}"; } 2>/dev/null; then
  printf 'node-said: its lock, %s, could not be opened, so nothing is changed\n' "${said_lock}" >&2
  exit 1
fi
umask "${masked}"
flock "${held}"
# What this machine's pi-carry says its arrival takes, as `pi-carry
# takes` prints it here (the harness's #3137), kept beside the
# declaration as the one line mycelium reads strictly. A session about
# to leave for this machine acts on a word of that line only where the
# line it is told holds it, so the line is asked of the pi-carry the
# machine's sessions run, the one node-said.nix is given, and its words
# are written nowhere here: a harness that says more is said to say
# more once it's the one run (PUR3W9 63314177; DU4LUY; MXXB0I
# e08686e1). It's asked as worker, the account sessions run as, in
# worker's groups and never to gain a right again, with nothing of
# root's environment, and given ${takes_within} seconds, since a boot
# waits on it. What it says on stderr is read by nobody: it is worker's
# to write, and this unit's stderr is the console's too.
asks_takes() {
  timeout -k 5 "${takes_within:?}" setpriv --reuid=worker --regid=worker --init-groups --no-new-privs -- \
    env -i HOME=/home/worker USER=worker LOGNAME=worker PATH=/run/current-system/sw/bin "${carry:?}" takes 2>/dev/null
}
# The line said before any pi-carry was asked, which every image's
# arrival has taken since a room made a carried tree in its shared
# trees: what's kept where the pi-carry says no line, and where the
# machine is given no pi-carry to ask.
takes_unasked='{"takes":1,"roomTrees":true}'
# The longest line taken, the longest mycelium reads as one (its
# declared.rs, CARRY_TAKES_LONGEST) and the harness judges by.
takes_longest=400
# takes_said: the line to keep, on stdout. What the pi-carry prints is
# taken only as exactly one line and its end, of ${takes_longest} bytes
# at most, printable ASCII alone, that is one JSON object, and no more
# than that is ever read of it: a session of worker's can reach a
# process of worker's, so the line is worker's word at most, as the
# harness reads it (its arrival-takes.ts). One that fails, runs past
# its time or prints anything else keeps ${takes_unasked}, and the run
# says why on stderr; a machine given none keeps that line unsaid.
takes_said() {
  local printed ended line why='' braced='^\{[ -~]*\}$'
  [[ -n ${carry-} ]] || {
    printf '%s\n' "${takes_unasked}"
    return 0
  }
  # What it printed, cut two bytes past the longest line, then an x
  # and how the pi-carry ended, so the ends of its lines are kept and a
  # failure is read here rather than ending the run. The lock is
  # closed there first, so the pi-carry is never handed it. The read
  # has its own limit, a second past the pi-carry's last: a process
  # the pi-carry left holding its output would otherwise hold the read,
  # and so the boot, for as long as it lived. It is read a byte at a
  # time, by dd, which writes each on as it comes: head keeps what it
  # read to itself until its input ends, and loses it when stopped.
  printed=$(
    set +o errexit
    exec {held}<&-
    asks_takes | timeout "$((takes_within + 6))" dd bs=1 count="$((takes_longest + 2))" status=none
    printf 'x%s' "${PIPESTATUS[0]}"
  )
  ended=${printed##*x}
  printed=${printed%x*}
  line=${printed%$'\n'}
  if [[ ! ${ended} =~ ^[0-9]+$ ]]; then
    why='ended unsaid'
  elif ((ended != 0)); then
    why="ended ${ended}"
  elif [[ ${printed} != *$'\n' || ${line} == *$'\n'* ]]; then
    why='printed other than one line and its end'
  elif ((${#line} > takes_longest)); then
    why="printed a line past ${takes_longest} bytes"
  elif [[ ! ${line} =~ ${braced} ]]; then
    why='printed other than printable ASCII between braces'
  elif ! jq -e -s 'length == 1 and (.[0] | type == "object")' <<<"${line}" >/dev/null 2>&1; then
    why='printed no one JSON object'
  fi
  if [[ -n ${why} ]]; then
    printf 'node-said: pi-carry takes %s, so what it takes is kept as the line said before it was asked, %s\n' \
      "${why}" "${takes_unasked}" >&2
    line=${takes_unasked}
  fi
  printf '%s\n' "${line}"
}

# A machine the person keeps (gcp-provider's keep) is stopped, its end
# put off in the metadata, and started again, and its node acts on the
# end it declares: it steers each session there to hand over before it
# and leaves the realm once it passes (mycelium's handover.rs and
# store/mod.rs). So at each boot after the first, the end is asked
# again and taken only when it's a time later than the one kept; the
# realm, the name and the maker stay as kept, and an end is never moved
# sooner. An ask that fails, or an end not in the provider's shape, keeps
# what's there, so the node starts as before. The kept folder is swapped
# for the new one whole, by renameat2's exchange. An end of `none`, which
# the provider says for a machine kept until its release, is later than
# every time: the machine then declares no leaves_at, so its node never
# hands its work over (mycelium's handover::handed_over needs a leave
# time; KP0L6A 58f5a854), and one kept with none is never given a time.
# An end put off to none is the person keeping the machine until its
# release (keep.sh), so root's room-kept mark is laid too, and the
# declaration says kept from the run's follows on (declares). That is
# more than a time moved, and it rests on the metadata's word alone:
# whoever may set a VM's metadata can have a machine made to end say it
# is the person's kept one, which then hands no session over before
# Compute Engine takes it.
later_end() {
  # later, the new folder, isn't local: the EXIT trap that removes it
  # runs after this function has returned.
  local asked asked_at kept kept_at
  asked=$(curl -q --noproxy '*' -fsS --max-time 30 --retry 20 --retry-max-time 120 --retry-all-errors \
    --retry-delay 3 -H 'Metadata-Flavor: Google' "${metadata:?}/instance/attributes/mycelium-leaves-at") ||
    return 0
  # A folder kept by an older image may hold no end, and then there is
  # none to put off: follows says so and leaves it as kept.
  [[ -f ${said:?}/leaves-at ]] || return 0
  kept=$(<"${said}/leaves-at")
  [[ ${kept} != none ]] || return 0
  if [[ ${asked} != none ]]; then
    [[ ${asked} =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] || return 0
    asked_at=$(date -u -d "${asked}" +%s 2>/dev/null) || return 0
    kept_at=$(date -u -d "${kept}" +%s 2>/dev/null) || kept_at=0
    ((asked_at > kept_at)) || return 0
  else
    marks_kept the-persons-own 'laid as the person kept it until its release'
  fi
  later=$(mktemp -d "${said}.later-XXXXXX")
  trap 'rm -rf "${later-}" "${next-}"' EXIT
  cp "${said}"/* "${later}"
  chmod 644 "${later}"/*
  printf '%s' "${asked}" >"${later}/leaves-at"
  jq --arg leaves "${asked}" 'if $leaves == "none" then del(.leaves_at) else .leaves_at = $leaves end' \
    "${said}/declared.json" >"${later}/declared.json"
  chmod 444 "${later}"/*
  chmod 755 "${later}"
  sync "${later}"/* "${later}"
  mv --exchange -T "${later}" "${said}"
  sync "$(dirname "${said}")"
  printf 'node-said: the end is now %s, put off from %s\n' "${asked}" "${kept}" >&2
  # The node waits on no unit of root's, so it may have started already on
  # the end kept before, handing its sessions over and leaving at it; it's
  # started again, if it runs, to take the later one. Where no manager of
  # mycelium's answers, as in the tests, it says so and keeps the rest.
  restarts_node ||
    printf 'node-said: the node was not started again on the later end\n' >&2
}
# marks_kept WHY HOW: root's room-kept mark laid beside ${said}, which
# declares reads, its first line HOW and its second WHY, cut to one line
# of 200 printable ASCII bytes at the most, open to read and root's to
# write. Anything lying there already, a hand's mark among them, is
# left; a WHY that says nothing lays nothing. The mark is linked in
# whole, so a reset leaves either none or all of it. node-said never
# takes a mark away: a machine is let go of only by a hand lifting it.
marks_kept() {
  local mark why staged
  mark=$(dirname "${said:?}")/room-kept
  [[ ! -e ${mark} && ! -L ${mark} ]] || return 0
  why=${1%%$'\n'*}
  why=${why//[^[:print:]]/}
  why=${why:0:200}
  [[ -n ${why} ]] || {
    printf 'node-said: room-kept says nothing, so no mark is laid\n' >&2
    return 0
  }
  staged=$(mktemp "${mark}.staged-XXXXXX")
  printf '%s\n%s\n' "$2" "${why}" >"${staged}"
  chmod 644 "${staged}"
  sync "${staged}"
  if ln -T "${staged}" "${mark}" 2>/dev/null; then
    sync "$(dirname "${mark}")"
    printf 'node-said: %s laid, %s: %s\n' "${mark}" "$2" "${why}" >&2
  else
    printf 'node-said: %s could not be laid\n' "${mark}" >&2
  fi
  rm -f -- "${staged}"
}
# The machine goes by the name kept, its VM's, at every boot, as a shell's
# prompt and a commit's host show it. Nothing else names it: DHCP's name
# reaches dhcpcd, which sets it only through polkit, and the image runs
# none, nor the guest agent, so the kernel kept systemd's fallback,
# `nixos`, on every machine. One not set, as in the tests, which run
# this as no root, says so and keeps the rest.
named() {
  local name
  name=$(<"${said:?}/name")
  [[ ${name} =~ ^[a-z][a-z0-9-]{0,62}$ ]] || {
    printf 'node-said: the name kept, %s, is not a host name\n' "${name}" >&2
    return 0
  }
  printf '%s' "${name}" 2>/dev/null >/proc/sys/kernel/hostname ||
    printf 'node-said: the machine could not be named %s\n' "${name}" >&2
}
# declares FOLDER: what the machine declares, the system's own (${declared})
# with the end, the carries and the carried starts kept in FOLDER, as the
# node reads it. A carried start is kept only where the metadata named
# one, so its file may be missing.
# A machine root keeps for one purpose says `kept`, so the fleet's
# reading never names it the one to go: by root's own mark on the boot
# disk, in the folder that holds ${said}, which is /var/lib: room-kept,
# laid by hand or at its making, or the room's no-seats marker
# (room-kept.sh), whatever lies there, a link that names nothing too.
# What such a machine refuses sessions by doesn't last: the bar's taint
# is dropped each time the declaration is laid anew here, and a
# builder's seats word lies under /run, so only this word holds through
# a boot and a switch. A mark laid on a running machine is read at its
# next boot or switch, or once this unit is started again by hand.
# A machine its builder names says its word with no mark: `kept` where the
# name kept in FOLDER is one of ${namedKept}'s words, and, where it is one
# of ${namedAside}'s, that it is set aside from new work, as the one
# taint mycelium reads so (`cordoned`, refusing never), laid over any
# of that key the system declares and beside its others. Both are the
# lists node-said.nix is given, the same on every machine, so the
# name alone says which machine means them: a name that is only the
# start or the end of a listed one says nothing, nor does one not
# kept, and a machine taken off a list stops saying its word at the
# switch that brings the list, where no mark of root's keeps it. A
# machine kept, by the list or by root's mark, is never said set
# aside, since one never to be emptied isn't one being emptied: the
# lists can't name it both (node-said.nix), and a mark laid on a machine
# a list sets aside wins here, said in a line. Each word the list
# gives is said in a line too, so the journal says why a declaration
# was laid anew.
# asideWhy is why such a machine refuses new work, for a person reading
# where work went.
asideWhy="set aside from new work by its system's list of named machines"
declares() {
  local leaves carries starts=none kept=none aside=none above mark name one keptNamed asideNamed
  read -ra keptNamed <<<"${namedKept-}"
  read -ra asideNamed <<<"${namedAside-}"
  leaves=$(<"$1/leaves-at")
  carries=$(<"$1/carries")
  [[ ! -e $1/starts-carried ]] || starts=$(<"$1/starts-carried")
  above=$(dirname "${said:?}")
  for mark in "${above}/room-kept" "${above}/room-bar/no-seats"; do
    [[ ! -e ${mark} && ! -L ${mark} ]] || kept=true
  done
  name=$(<"$1/name")
  for one in "${keptNamed[@]}"; do
    [[ ${one} != "${name}" ]] || {
      kept=true
      printf 'node-said: %s is named kept by its system'\''s list, so it declares kept\n' "${name}" >&2
    }
  done
  for one in "${asideNamed[@]}"; do
    [[ ${one} != "${name}" ]] || aside=true
  done
  if [[ ${aside} == true && ${kept} == true ]]; then
    aside=none
    printf 'node-said: %s is set aside by its system'\''s list but is kept, so it declares kept alone\n' "${name}" >&2
  elif [[ ${aside} == true ]]; then
    printf 'node-said: %s is set aside from new work by its system'\''s list, so it declares the cordoned taint\n' "${name}" >&2
  fi
  jq --arg leaves "${leaves}" --arg carries "${carries}" --arg starts "${starts}" --arg kept "${kept}" \
    --arg aside "${aside}" --arg why "${asideWhy}" \
    '. + (if $leaves == "none" then {} else {leaves_at: $leaves} end) + (if $carries == "takes" then {takes_carries: true} else {} end)
    + (if $starts == "true" then {starts_carried: true} else {} end) + (if $kept == "true" then {kept: true} else {} end)
    + (if $aside == "true" then {taints: (((.taints // []) | map(select(.key != "cordoned"))) + [{key: "cordoned", effect: "never", why: $why}])} else {} end)' \
    "${declared:?}"
}
# The kept declaration follows the system. A room switched in place to a
# newer system declares new launchers, but what the first boot kept names
# the old ones, so its node would start sessions through the old system's
# launchers for good; the rounds that switched rooms in place in December
# laid the new declaration by hand (9R6RA6, PUR3W9). So at each boot after
# the first, and at each switch whose system declares otherwise, which
# starts this unit again (nixos.nix's restartTriggers), the system's own
# declaration is laid anew with what was kept beside it. The kept
# folder is swapped whole, as later_end swaps it, only where the result
# differs, and the node is started again if it runs, to read it.
#
# The line of what a carry's arrival takes follows the room's pi-carry
# the same way: asked again at each such run, and laid again where it
# says another line than the one kept, as it does once the node took a
# harness that says more, or less. `follows takes` lays that line
# alone, the declaration left as kept.
follows() {
  # A folder kept by an older image may hold no carries, and then the
  # declaration it keeps stays, rather than the node being kept down.
  [[ -f ${said:?}/leaves-at && -f ${said}/carries ]] || {
    printf 'node-said: %s keeps no end or carries, so its declaration stays as kept\n' "${said}" >&2
    return 0
  }
  # The pi-carry is asked before what's kept is copied, since it may
  # take its whole time to answer and a machine's maker may swap the
  # same folder, under no lock, to declare its carried starts: a copy
  # made before the wait would be swapped in over that.
  local laid='' differs='' takes kept=''
  takes=$(takes_said)
  # next, the new folder, isn't local, for the EXIT trap later_end's
  # also reads.
  next=$(mktemp -d "${said:?}.later-XXXXXX")
  trap 'rm -rf "${later-}" "${next-}"' EXIT
  cp "${said}"/* "${next}"
  chmod 644 "${next}"/*
  # A folder a boot kept before node-said wrote takes (10 Dec)
  # holds none, so the node there says nothing of what a carry's
  # program takes; it's laid here (9R6RA6, KP0L6A fdd897d9, on the
  # machine ending 442102), and a line kept is laid again where it is
  # byte for byte other than the one the pi-carry says now and its end.
  # The node reads it at each measuring, so it alone starts no node again.
  [[ ! -e ${next}/takes ]] || kept=$(
    cat -- "${next}/takes"
    printf x
  )
  if [[ ${kept} != "${takes}"$'\n'x ]]; then
    printf '%s\n' "${takes}" >"${next}/takes"
    laid=first
    [[ -z ${kept} ]] || laid=again
  fi
  if [[ ${1-} != takes ]]; then
    declares "${next}" >"${next}/declared.json"
    [[ $(<"${next}/declared.json") == "$(<"${said}/declared.json")" ]] || differs=1
  fi
  [[ -n ${differs} || -n ${laid} ]] || return 0
  chmod 444 "${next}"/*
  chmod 755 "${next}"
  sync "${next}"/* "${next}"
  mv --exchange -T "${next}" "${said}"
  sync "$(dirname "${said}")"
  case ${laid} in
  first) printf 'node-said: %s/takes laid, since the boot that kept %s kept none\n' "${said}" "${said}" >&2 ;;
  again) printf 'node-said: %s/takes laid again, now saying %s\n' "${said}" "${takes}" >&2 ;;
  *) ;;
  esac
  [[ -n ${differs} ]] || return 0
  printf 'node-said: the declaration follows the system, laid anew from %s\n' "${declared}" >&2
  restarts_node ||
    printf 'node-said: the node was not started again on the declaration laid anew\n' >&2
}
# A folder already kept isn't asked afresh, but the folder holding it is
# synced again, since the run that kept it may have failed to, and a reset
# before it's on the disk would ask the metadata afresh. Only its end may
# then be put off, by later_end above, and its declaration follow the
# system's, by follows. Asked for the line alone, only that line is
# laid again, and before anything is kept nothing is.
if [[ ${1-} == takes ]]; then
  if [[ -e ${said:?} ]]; then
    follows takes
  else
    printf 'node-said: %s is not kept yet, so what a carry takes there is laid when it is\n' "${said}" >&2
  fi
  exit 0
fi
if [[ -e ${said:?} ]]; then
  sync "$(dirname "${said}")" || {
    printf 'node-said: %s was kept earlier, but the folder above it is not synced\n' "${said}" >&2
    exit 1
  }
  later_end
  follows
  named
  exit 0
fi
taking=$(mktemp -d "${said}.taking-XXXXXX")
# However the script ends, a refusal or a metadata server that never
# answers among them, it leaves nothing beside ${said}; once put in place,
# nothing is left there. A kill the shell never sees leaves its folder to
# tmpfiles, which clears it at the next boot (nixos.nix).
trap 'rm -rf "${taking}"' EXIT
# ask WHAT INTO: the metadata's WHAT, kept in the file INTO. Each try ends
# within 30 s and no try starts after 120 s, so a server that takes the
# connection and never answers fails the run in under three minutes
# rather than holding the node and lend serve back for good. Five such
# runs and the unit's start limit stops asking, and only a reset of the
# VM, which nothing here does, asks again: the VM otherwise idles until
# its end. An ask that fails for good says which it was, since curl's own
# words name no path, and how it ended: curl's 22 for an answer refused or
# 28 for none in time, but 23 for one it couldn't write, and 1 for a file
# never opened, which are this disk's, not the metadata's. A server
# answering each ask only at its last try could keep a run past the
# limit's window, which then never stops it. -q, first as curl needs it, reads no .curlrc, so no file
# beside the command can undo those limits either, and --noproxy asks
# through no proxy, whatever variable the manager or the kernel gives
# the unit: a proxy could answer for the metadata with any realm.
ask() {
  curl -q --noproxy '*' -fsS --max-time 30 \
    --retry 20 --retry-max-time 120 --retry-all-errors --retry-delay 3 \
    -H 'Metadata-Flavor: Google' "${metadata:?}/instance/$1" >"${taking}/$2" || {
    ended=$?
    printf 'node-said: asking the metadata for %s failed, ending %d\n' "$1" "${ended}" >&2
    exit 1
  }
}
ask attributes/mycelium-realm realm
ask name name
ask attributes/mycelium-from from
ask attributes/mycelium-leaves-at leaves-at
ask attributes/mycelium-carries carries
# A room named for it starts sessions carried to it (mycelium's
# `starts_carried`, VTE40Q 86bba995), by the one word `true` in its
# metadata's mycelium-starts-carried; any other word, or none, declares
# nothing, and a word other than `true` says so on stderr, since a near
# miss (`True`, a stray space) otherwise goes unseen (1OGSE7 e07071b4).
# It's asked only where the metadata's list of names holds it, since an
# ask for a name not there fails only after its retries; a machine made
# without it starts none, as before.
ask attributes/ names
names=$(<"${taking}/names")
starts=none
if [[ $'\n'${names}$'\n' == *$'\n'mycelium-starts-carried$'\n'* ]]; then
  ask attributes/mycelium-starts-carried starts-carried
  starts=$(<"${taking}/starts-carried")
  [[ ${starts} == true ]] ||
    printf 'node-said: mycelium-starts-carried is not "true", so no carried session starts here\n' >&2
fi
# A machine its maker keeps, the person's own as gcp-provider makes
# it, is named so by its metadata's room-kept, whose value says why:
# root's room-kept mark is laid from it before the declaration, so the
# machine says kept from its first record. It's asked only where the
# list of names holds it, as the carried starts are.
if [[ $'\n'${names}$'\n' == *$'\n'room-kept$'\n'* ]]; then
  ask attributes/room-kept kept-by
  kept_by=$(<"${taking}/kept-by")
  marks_kept "${kept_by}" 'laid at its making by its room-kept key'
  rm -f -- "${taking}/kept-by"
fi
rm -f -- "${taking}/names"
realm=$(<"${taking}/realm")
leaves=$(<"${taking}/leaves-at")
from=$(<"${taking}/from")
carries=$(<"${taking}/carries")
# A realm, an end or a maker not in the shape the provider writes is never
# kept, so the node and lend serve never start on it, and once the
# metadata is mended a reset of the VM asks again; systemd asks again
# too, until its start limit. lend serve and the node refuse the same
# realms (lend-serves.sh, node-starts.sh).
[[ ${realm} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'node-said: no realm is named in the metadata\n' >&2
  exit 1
}
[[ ${leaves} == none || ${leaves} =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] || {
  printf 'node-said: no end is named in the metadata\n' >&2
  exit 1
}
# An end of that shape naming no time, a 13th month or a 30th of February,
# mycelium reads as no declaration at all, so the node would declare no
# fence and never hand over (src/declared.rs, `read`, at 8ef973a4): it's
# kept only if date reads it as a time. GNU date refuses any it would
# have to move to read, a 24th hour or a 60th second among them. `none`,
# a machine kept until its release, declares no leaves_at (later_end).
[[ ${leaves} == none ]] || date -u -d "${leaves}" >/dev/null 2>&1 || {
  printf 'node-said: no end is named in the metadata\n' >&2
  exit 1
}
[[ ${from} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'node-said: no maker is named in the metadata\n' >&2
  exit 1
}
# The person's machine alone takes carried sessions, as the provider says
# it in the one word `takes`; `none` takes none, and any other word keeps
# nothing, as an unread realm doesn't.
[[ ${carries} =~ ^(takes|none)$ ]] || {
  printf 'node-said: no carries are named in the metadata\n' >&2
  exit 1
}
# Said, it's declared of the whole machine, beside takes_carries, the
# one place mycelium reads it (its declared.rs and carry/ground.rs;
# 1OGSE7 a2be6b6a, VTE40Q 92af3a40): a key under a fence's level is
# dropped unread. The strict and fenced levels' launchers make a
# carried arrival a session; the unfenced level's reads no arrival, so
# one placed there runs as worker like any of its commands, unfenced
# (run-as-worker.sh; 1OGSE7 e07071b4).
takes_said >"${taking}/takes"
declares "${taking}" >"${taking}/declared.json"
chmod 444 "${taking}"/*
chmod 755 "${taking}"
# Each file and the folder are synced to the disk before it's put in
# place, and the folder holding it after, since a reset soon after could
# otherwise leave ${said} there with its files empty, kept for good as
# naming no realm. A sync after it's in place that fails says so apart:
# what's kept is whole, and the next run, finding it, keeps nothing more
# but syncs that folder again.
sync "${taking}"/* "${taking}"
mv -T "${taking}" "${said}"
sync "$(dirname "${said}")" || {
  printf 'node-said: kept in %s, but the folder above it is not synced\n' "${said}" >&2
  exit 1
}
named
