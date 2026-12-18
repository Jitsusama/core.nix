#!/usr/bin/env bash
# Turns a swap of the harness back where a pi host was left down
# starting on it, later than the swap's reading, and starts the host
# again on the version it last came back on.
#
#   fell.sh SYSTEMCTL INSTALL KEY RESTARTS NODE PACKAGES NAME
#
# SYSTEMCTL is systemd's own, by its path; INSTALL the folder the
# harness is installed in, holding its `current` and its versions; KEY
# the harness as `pi-packages status` names it; RESTARTS and NODE the
# guard's own answer to whether two versions differ in the hosts' code
# (restarts-hosts.sh) and the node it walks them with; PACKAGES the
# account's pi-packages; and NAME the host's unit without its suffix,
# as %i gives it to the unit a host's failure starts.
#
# The reading after a swap watches the hosts for minutes (read.sh).
# Where they hold their own restart until their person has left, a swap
# restarts none of them while it is read, and each restarts itself
# hours on. Through 18 December a host that fell then was started three
# times by systemd and left down, and nothing turned the harness back.
# So a host's failure asks this, before anybody is told the host is
# down (home.nix).
#
# A host says, once it is ready, which version it runs, in a file
# beside its socket that nothing takes back (the harness's
# host/service/came-back.ts), so after a start that never got ready
# the file still names the version the host last came back on. The
# swap is turned back to that version, and the commit `current` names
# kept from every update, as a reading's turn back keeps one
# (`pi-packages back`), where all of these hold:
#
# - the unit is failed and nothing is starting it again, since a
#   restart whose stop exits failing fails the unit on its way back up;
# - the host said what it last came back on, and that is a version the
#   install still keeps;
# - `current` names another version, whose host code is other code, by
#   the walk a host makes: a host that falls on the code it stood on
#   fell for something no turn back mends.
#
# Then the unit's start limit is cleared and the host started once. Had
# it fallen for something else, it falls again on the version it stood
# on, where the same asking finds nothing to turn back: a swap is
# turned back once for a fall, never twice.
#
# It ends 0 where it turned the swap back or found nothing that says
# to, saying which on stderr; 1 where it was to turn it back and
# couldn't; and 2 where it couldn't tell, which leaves `current` as it
# is. A host that got ready on the new version and fell after has said
# it came back on it, and one that falls at its first start since the
# account's runtime folder was made has said nothing: neither is
# turned back, and each is said to be down as before.
set -euo pipefail
shopt -s inherit_errexit

# Only what says so answers 0 or 1: any other ending, such as a
# command failing under errexit, is made 2, which turns nothing back.
going=
ended=0
scratch=
trap 'ended=$?
  [[ -z ${scratch} ]] || rm -rf "${scratch}"
  if [[ ${ended} != 0 && -z ${going} ]]; then exit 2; fi' EXIT
scratch=$(mktemp -d)
# Nothing says to turn the swap back.
leaves() {
  echo "$1, so the harness stays as it is" >&2
  exit 0
}
# It was to be turned back, and wasn't.
fails() {
  going=1
  echo "$1" >&2
  exit 1
}
untold() {
  echo "$1, so the harness stays as it is" >&2
  exit 2
}

systemctl=$1
install=$2
key=$3
restarts=$4
node=$5
packages=$6
name=$7
unit=${name}.service
host=${name#pi-host-}

# A version by the start of its folder's name, as a restart's line does.
short() {
  local version
  version=$(basename "$1")
  printf '%s' "${version:0:12}"
}

said=$("${systemctl}" --user show "${unit}" -p ActiveState -p Result)
state=$(sed -n 's/^ActiveState=//p' <<< "${said}")
result=${MONITOR_SERVICE_RESULT:-$(sed -n 's/^Result=//p' <<< "${said}")}
[[ -n ${state} ]] || untold "systemd didn't say how ${unit} stands"
waiting=$("${systemctl}" --user list-jobs --no-legend "${unit}")
[[ ${state} == failed && -z ${waiting} ]] \
  || leaves "${unit} is ${state}${waiting:+ with a start waiting}, not left down"
down="${unit} was left down (${result})"

runtime=${XDG_RUNTIME_DIR:?"the account's runtime folder isn't named"}
came_back=${runtime}/pi-host/${host}.came-back
[[ -f ${came_back} ]] \
  || leaves "${down}, and no host said in ${came_back} what it came back on"
root=$(jq -er '.root | strings | select(startswith("/"))' "${came_back}" 2> /dev/null) \
  || leaves "${down}, and ${came_back} names no version"

current=$(realpath -e "${install}/current") \
  || untold "${down}, and ${install}/current leads nowhere"
stood=$(realpath -e "${root}" 2> /dev/null) \
  || leaves "${down}, and ${root}, which it last came back on, is gone"
versions=$(realpath -e "${install}")
kept_in=$(dirname "${stood}")
[[ ${kept_in} == "${versions}/versions" || ${kept_in} == "${versions}/releases" ]] \
  || leaves "${down}, and ${stood}, which it last came back on, is no version of ${install}"
fell_on=$(short "${current}")
stood_on=$(short "${stood}")
[[ ${stood} != "${current}" ]] \
  || leaves "${down} on ${fell_on}, the version it last came back on"

# Whether the version it fell on holds other host code than the one it
# stood on, asked as a swap between the two is.
differs=0
PI_PACKAGES_FROM=${stood} PI_PACKAGES_TO=${current} \
  "${restarts}" "${node}" 2> "${scratch}/differs" || differs=$?
case ${differs} in
  0) ;;
  1)
    leaves "${down} on ${fell_on}, whose host code is that of ${stood_on}, which it last came back on"
    ;;
  *)
    said=$(tail -n 1 "${scratch}/differs")
    untold "${down} on ${fell_on}, and whether its host code is that of ${stood_on} couldn't be told: ${said}"
    ;;
esac

why="${down} starting on ${fell_on}, later than its swap's reading; it last came back on ${stood_on}"
"${packages}" back --to "${key}=$(basename "${stood}")" -- "${why}" >&2 \
  || fails "${why}, and the harness wasn't turned back to it"
turned="${why}; the harness is turned back to it"
# The start limit the falls spent would refuse this start too.
"${systemctl}" --user reset-failed "${unit}" \
  || fails "${turned}, and ${unit} couldn't be started"
"${systemctl}" --user start --no-block "${unit}" \
  || fails "${turned}, and ${unit} couldn't be started"
echo "${turned}, and ${unit} is started on it" >&2
exit 0
