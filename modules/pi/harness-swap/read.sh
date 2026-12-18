#!/usr/bin/env bash
# How a swap of the harness went for the pi hosts, as the `after`
# command of its guard (../../pi-packages/src/guard.rs).
#
#   read.sh SYSTEMCTL SECONDS UNIT... before
#   read.sh SYSTEMCTL SECONDS UNIT... after
#
# SYSTEMCTL is systemd's own, by its path. The word comes last, as its
# asker adds it to the command it was given.
#
# With `before`, ahead of the swap, it prints how each host's unit
# stands: whether it is active, its process and how often systemd has
# restarted it; and the pi units that have failed. It ends 2, which
# keeps the swap waiting, where a host is between a stop and a start,
# since nothing would be asked of that host after. With `after`, once
# `current` has moved, it reads the same against that file
# (PI_PACKAGES_BEFORE), every three seconds for SECONDS, and for as
# long again while a host is on its way down or up, since a host parks
# its conversations before it stops and one that began late is neither
# down nor up when the seconds end:
#
# - 1, which turns the swap back, where systemd has restarted a host
#   since, which it does for a crash alone, where a host's unit has
#   failed, or where a host that was active is inactive once twice the
#   seconds are up. A host that restarts itself for new code is started
#   by hand, which puts systemd's count back to nothing, so a host on
#   another process is held to a count of none and one on its old
#   process to the count it had. A session armed each swap by hand
#   through 17 December and read this itself, at 15, 45, 90 and 150
#   seconds.
# - 2, which leaves the swap and says it went unread, where a host is
#   still on its way down or up once twice the seconds are up, or where
#   a pi unit has failed that hadn't: it may be the version's doing or
#   not.
# - 0 otherwise: as soon as every host is active on a process of its
#   own choosing, a new one where the swap restarts them
#   (PI_PACKAGES_RESTARTS), and has stood so for ten seconds; or, the
#   seconds up, with every host active and some not yet restarted, said
#   on stderr for its asker to keep beside the swap, since a host waits
#   out a call and its conversations' own turns before it goes, and
#   what it does once it restarts is then read by nobody here.
#
# A host that wasn't active before is asked nothing after.
# HARNESS_SWAP_SETTLES and HARNESS_SWAP_LOOKS are the ten seconds and
# the three, unless its test says others.
set -euo pipefail
shopt -s inherit_errexit

# Only turn_back() answers 1: any other ending but 0, such as a
# command failing under errexit, is made 2, which turns nothing back.
# The trap stands before anything can fail, the scratch folder's making
# too.
going=
ended=0
scratch=
trap 'ended=$?
  [[ -z ${scratch} ]] || rm -rf "${scratch}"
  if [[ ${ended} != 0 && -z ${going} ]]; then exit 2; fi' EXIT
scratch=$(mktemp -d)
turn_back() {
  going=1
  echo "$1" >&2
  exit 1
}

systemctl=$1
seconds=$2
word=${*: -1}
set -- "${@:3:$#-3}"

# How one unit stands: its state, its process and systemd's restarts.
stands() {
  local said state pid restarts
  said=$("${systemctl}" --user show "$1" -p ActiveState -p MainPID -p NRestarts)
  state=$(sed -n 's/^ActiveState=//p' <<< "${said}")
  pid=$(sed -n 's/^MainPID=//p' <<< "${said}")
  restarts=$(sed -n 's/^NRestarts=//p' <<< "${said}")
  [[ -n ${state} && ${pid} =~ ^[0-9]+$ && ${restarts} =~ ^[0-9]+$ ]] || {
    echo "systemd didn't say how $1 stands: ${said//$'\n'/, }" >&2
    exit 2
  }
  printf '%s %s %s %s\n' "$1" "${state}" "${pid}" "${restarts}"
}
# The pi units that have failed, one a line, in order.
failed() {
  "${systemctl}" --user list-units --failed --plain --no-legend 'pi-*' \
    | awk '{ print "failed " $1 }' | sort
}

if [[ ${word} == before ]]; then
  for unit in "$@"; do
    stood=$(stands "${unit}")
    echo "${stood}"
    read -r _ state _ <<< "${stood}"
    # A host caught between a stop and a start would be asked nothing
    # after, as one that wasn't active: the swap waits for it to land.
    case ${state} in
      active | inactive | failed) ;;
      *)
        echo "${unit} is ${state} now, and would be read by nothing after the swap" >&2
        exit 2
        ;;
    esac
  done
  failed
  exit 0
fi
[[ ${word} == after ]] || {
  echo "say before or after, not ${word}" >&2
  exit 2
}

before=${PI_PACKAGES_BEFORE:?"what was read before the swap isn't named"}
restarts=${PI_PACKAGES_RESTARTS:-yes}
settle=${HARNESS_SWAP_SETTLES:-10}
looks=${HARNESS_SWAP_LOOKS:-3}
began=$(date +%s)
# Since when every host has stood up on a process of its choosing.
steady=
while :; do
  elapsed=$(($(date +%s) - began))
  down=
  moving=
  waiting=0
  hosts=0
  for unit in "$@"; do
    was=$(grep "^${unit} " "${before}") || {
      echo "${unit} wasn't read before the swap" >&2
      exit 2
    }
    read -r _ was_state was_pid was_restarts <<< "${was}"
    [[ ${was_state} == active ]] || continue
    hosts=$((hosts + 1))
    now=$(stands "${unit}")
    read -r _ state pid now_restarts <<< "${now}"
    ((now_restarts <= was_restarts)) \
      || turn_back "systemd restarted ${unit} $((now_restarts - was_restarts)) times since the swap"
    case ${state} in
      active)
        if [[ ${pid} == "${was_pid}" ]]; then
          [[ ${restarts} != yes ]] || waiting=$((waiting + 1))
        elif ((now_restarts > 0)); then
          turn_back "systemd restarted ${unit} ${now_restarts} times since it started anew"
        fi
        ;;
      failed) turn_back "${unit} has failed ${elapsed} s after the swap" ;;
      inactive) down="${unit} is inactive ${elapsed} s after the swap" ;;
      *) moving="${unit} is still ${state} ${elapsed} s after the swap" ;;
    esac
  done
  if [[ -z ${down}${moving} ]] && ((waiting == 0)); then
    steady=${steady:-${elapsed}}
    ((elapsed - steady < settle)) || break
  else
    steady=
  fi
  if [[ -z ${down}${moving} ]] && ((waiting > 0 && elapsed >= seconds)); then
    break
  fi
  if ((elapsed >= seconds * 2)); then
    [[ -z ${down} ]] || turn_back "${down}"
    [[ -n ${moving} ]] || break
    echo "${moving}" >&2
    exit 2
  fi
  sleep "${looks}"
done

grep '^failed ' "${before}" > "${scratch}/was" || true
failed > "${scratch}/now"
fell=$(comm -13 "${scratch}/was" "${scratch}/now" | sed 's/^failed //' | tr '\n' ' ')
if [[ -n ${fell} ]]; then
  echo "failed since the swap: ${fell% }" >&2
  exit 2
fi
if ((waiting > 0)); then
  echo "${waiting} of ${hosts} hosts have not restarted yet" >&2
fi
exit 0
