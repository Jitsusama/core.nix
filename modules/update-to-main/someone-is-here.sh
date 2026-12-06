# shellcheck shell=bash
# Whether someone is at the machine, for a switch the follower asked for:
# 0 while someone is, 1 while nobody is, and 2 when it can't tell, which
# its callers wait on. Someone is while an account's swayidle mark is up,
# from a key or touch until two minutes without one (../swayidle/home.nix),
# and after that while logind holds a local graphical session it doesn't
# say is locked, which the shell's lock tells it as it takes the screens,
# at five (../quickshell/Lock.qml). Two minutes of reading with hands off
# had read as nobody there, and at 01:28 UTC on 6 December a switch
# restarted the shell and dictation then, perhaps under Joel's eyes. A
# screen something keeps awake never locks, and someone watching or
# listening is there. A session signed out is gone from logind, so it
# holds nothing, as does one logind says is closing and no longer the
# active one on its seat, whose processes outlived its sign-out; one
# closing but still active, as one whose sign-in died under a desktop
# that runs outside it, counts as it is. Root reads no file an account
# wrote but the mark's name. A machine with neither has nobody at it.
#
#   someone-is-here.sh
#
# UPDATE_TO_MAIN_RUNTIME names the folder of the accounts' runtime
# folders, /run/user unless its test says another.
set -euo pipefail

# Only nobody() answers 1: any other ending that would, such as a command
# failing under errexit, is made 2, which waits.
going=
ended=0
trap 'ended=$?
  if [[ ${ended} == 1 && -z ${going} ]]; then exit 2; fi' EXIT
nobody() {
  going=1
  exit 1
}

runtime=${UPDATE_TO_MAIN_RUNTIME:-/run/user}
for mark in "${runtime}"/*/someone-at-the-machine; do
  if [[ -e ${mark} ]]; then
    exit 0
  fi
done

# A session logind can't say whole ends it 2, under errexit as one gone
# between the list and its read does, or as one missing any of the four
# keys it's asked does, and the switch waits for the next ask.
sessions=$(loginctl list-sessions --no-legend)
ids=$(awk '{ print $1 }' <<< "${sessions}")
while IFS= read -r id; do
  [[ -n ${id} ]] || continue
  said=$(loginctl show-session "${id}" -p Class -p Type -p Remote -p LockedHint -p State -p Active)
  class=''
  type=''
  remote=''
  locked=''
  state=''
  active=''
  while IFS='=' read -r key value; do
    case ${key} in
      Class) class=${value} ;;
      Type) type=${value} ;;
      Remote) remote=${value} ;;
      LockedHint) locked=${value} ;;
      State) state=${value} ;;
      Active) active=${value} ;;
      *) ;;
    esac
  done <<< "${said}"
  # Said on one line, as its callers keep only the last.
  if [[ -z ${class} || -z ${type} || -z ${remote} || -z ${locked} ]]; then
    echo "logind didn't say session ${id}'s class, type, remote and lock: ${said//$'\n'/, }" >&2
    exit 2
  fi
  # Only a person's own session on this machine's screens counts: not an
  # account's manager, a login over the network, a text console or one
  # signed out, closing and said to be no longer active. One whose
  # activity logind didn't say counts as it is, as what it can't read
  # waits.
  if [[ ${class} != user || ${remote} != no ]] \
    || [[ ${state} == closing && ${active} == no ]]; then
    continue
  fi
  case ${type} in
    wayland | x11 | mir) ;;
    *) continue ;;
  esac
  if [[ ${locked} != yes ]]; then
    exit 0
  fi
done <<< "${ids}"
nobody
