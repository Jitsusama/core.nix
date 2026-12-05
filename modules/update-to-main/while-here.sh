#!/usr/bin/env bash
# Whether a switch the follower asked for waits for someone at the machine
# (nixos.nix's switchesWhileHere), as a refuseWhile command: 0 while it
# waits, 1 while it may go. Nobody at the machine, it may go. Someone at
# it, it reads what the switch would stop or restart, the system's half by
# the new system's own `switch-to-configuration dry-activate` and each
# account's by sd-switch's dry run between its home-manager generations,
# and waits when that names a unit it spares, by name or by its slice;
# otherwise it waits while any of its own checks says so. A list it can't
# read whole waits, as one naming them would, since what it couldn't read
# may be the compositor. On 5 December a switch waited 45 minutes for
# someone to step away, though what it restarted was polkit and the disk
# guard, which nobody sees.
#
# The system that would switch is UPDATE_TO_MAIN_SYSTEM, as update-to-main
# names it while a switch waits (src/busy.rs). The list is read once for
# each running and new system, kept in the cache folder, and said once to
# the journal with the rule it went by, since update-to-main asks every
# second. Its last line on stderr says why it waits, which update-to-main
# gives after its own "someone is at the machine, saying".
#
#   while-here.sh SETTINGS
#
# SETTINGS is JSON: spares, unit names as shell globs; sparesSlices, slice
# names; waitsWhile, a list of {command, why}, each command answering as
# test does, 0 while the switch waits.
set -euo pipefail

PATH=@path@:${PATH}
settings=$1
runtime=${UPDATE_TO_MAIN_RUNTIME:-/run/user}
current=${UPDATE_TO_MAIN_CURRENT:-/run/current-system}
cache=${UPDATE_TO_MAIN_CACHE:-/run/update-to-main}

here=
for mark in "${runtime}"/*/someone-at-the-machine; do
  if [[ -e ${mark} ]]; then
    here=1
  fi
done
if [[ -z ${here} ]]; then
  exit 1
fi

# Says why it waits, as its last line on stderr, and waits.
waits() {
  printf '%s\n' "$1" >&2
  exit 0
}

# Said to the journal once, since it's asked every second.
say() {
  systemd-cat -t update-to-main-while-here printf '%s\n' "$1" || true
}

system=${UPDATE_TO_MAIN_SYSTEM:-}
if [[ -z ${system} || ! -d ${system} ]]; then
  waits "no system was named whose switch could be read"
fi

running=$(readlink -f "${current}")
key=$(printf '%s %s\n' "${running}" "${system}" | sha256sum | cut -c1-32)
list=${cache}/while-here-${key}

# Prints the units a list line names, one to a line.
names() {
  tr ',' '\n' <<< "$1" | sed -e 's/^ *//' -e 's/ *$//' -e '/^$/d'
}

# Prints the units the list says of KIND, names or read, comma between.
listed() {
  grep "^$1 " "${list}" | cut -d' ' -f3- | paste -sd, - || true
}

# Prints yes when UNIT is one SETTINGS spares by its name, or by SLICE,
# and no when it isn't. A glob's * and ? are matched as the shell does,
# and every other character as itself.
spared() {
  jq -r --arg unit "$1" --arg slice "$2" '
    def pattern: gsub("(?<c>[.+^$(){}|\\[\\]\\\\])"; "\\\(.c)")
      | gsub("\\*"; ".*") | gsub("\\?"; ".");
    if any(.spares[]; pattern as $p | $unit | test("^" + $p + "$"))
      or ($slice != "" and any(.sparesSlices[]; . == $slice))
    then "yes" else "no" end' "${settings}"
}

# Sorts the units LINE names into OUT, as "names WHO UNIT" for those it
# spares and "read WHO UNIT" for the rest, reading each one's slice with
# the systemctl that follows.
sort_units() {
  local out=$1 who=$2 line=$3 units unit slice is
  shift 3
  units=$(names "${line#*: }")
  while IFS= read -r unit; do
    [[ -n ${unit} ]] || continue
    if ! slice=$("$@" show -p Slice --value "${unit}" 2> /dev/null); then
      slice=
    fi
    is=$(spared "${unit}" "${slice}")
    if [[ ${is} == yes ]]; then
      printf 'names %s %s\n' "${who}" "${unit}" >> "${out}"
    else
      printf 'read %s %s\n' "${who}" "${unit}" >> "${out}"
    fi
  done <<< "${units}"
}

# Reads the whole list into the cache, or says what it couldn't read and
# leaves the cache as it was.
read_list() {
  local out said line account uid old new olds empty last
  out=$(mktemp)
  said=$(mktemp)
  empty=$(mktemp -d)
  if ! timeout 20 "${system}/bin/switch-to-configuration" dry-activate > "${said}" 2>&1; then
    last=$(tail -1 "${said}")
    printf 'its dry-activate failed: %s\n' "${last}"
    rm -rf "${out}" "${said}" "${empty}"
    return
  fi
  while IFS= read -r line; do
    case ${line} in
      "would stop the following units: "* | "would restart the following units: "*)
        sort_units "${out}" system "${line}" systemctl
        ;;
      *) ;;
    esac
  done < "${said}"
  for service in "${system}"/etc/systemd/system/home-manager-*.service; do
    [[ -e ${service} ]] || continue
    account=${service##*/home-manager-}
    account=${account%.service}
    new=$(grep -o '/nix/store/[a-z0-9]*-home-manager-generation' "${service}" | head -1 || true)
    old=$(grep -o '/nix/store/[a-z0-9]*-home-manager-generation' \
      "${running}/etc/systemd/system/home-manager-${account}.service" 2> /dev/null | head -1 || true)
    if [[ -z ${new} || ${old} == "${new}" ]]; then
      continue
    fi
    if ! uid=$(id -u "${account}" 2> /dev/null); then
      continue
    fi
    # An account with no manager running restarts nothing until it logs
    # in, when nobody's work is under it yet.
    if [[ ! -e ${runtime}/${uid}/bus ]]; then
      continue
    fi
    olds=${old}/home-files/.config/systemd/user
    if [[ -z ${old} || ! -d ${olds} ]]; then
      olds=${empty}
    fi
    as=(runuser -u "${account}" -- env "XDG_RUNTIME_DIR=${runtime}/${uid}"
      "DBUS_SESSION_BUS_ADDRESS=unix:path=${runtime}/${uid}/bus")
    if ! timeout 20 "${as[@]}" sd-switch --user --dry-run --old-units "${olds}" \
      --new-units "${new}/home-files/.config/systemd/user" > "${said}" 2>&1; then
      last=$(tail -1 "${said}")
      printf 'its dry run for %s failed: %s\n' "${account}" "${last}"
      rm -rf "${out}" "${said}" "${empty}"
      return
    fi
    while IFS= read -r line; do
      case ${line} in
        "Stopping units: "* | "Restarting units: "*)
          sort_units "${out}" "${account}" "${line}" "${as[@]}" systemctl --user
          ;;
        *) ;;
      esac
    done < "${said}"
  done
  mv "${out}" "${list}"
  rm -rf "${said}" "${empty}"
}

if [[ ! -e ${list} ]]; then
  why=$(read_list)
  if [[ -n ${why} ]]; then
    say "update-to-main: the switch to ${system} waits for nobody at the machine, since ${why}"
    waits "what the switch would restart couldn't be read whole: ${why}"
  fi
  named=$(listed names)
  rest=$(listed read)
  if [[ -n ${named} ]]; then
    say "update-to-main: the switch to ${system} would stop or restart ${named}, which it spares, so it waits for nobody at the machine; the rest it would: ${rest:-none}"
  else
    say "update-to-main: the switch to ${system} would stop or restart only ${rest:-nothing}, none it spares, so it goes with someone at the machine once none of its checks waits"
  fi
fi

named=$(listed names)
if [[ -n ${named} ]]; then
  waits "the switch would stop or restart ${named}, which it spares"
fi

count=$(jq '.waitsWhile | length' "${settings}")
for ((check = 0; check < count; check++)); do
  words=$(jq -r --argjson at "${check}" '.waitsWhile[$at].command[]' "${settings}")
  mapfile -t command <<< "${words}"
  why=$(jq -r --argjson at "${check}" '.waitsWhile[$at].why' "${settings}")
  answer=0
  timeout 20 "${command[@]}" < /dev/null > /dev/null 2>&1 || answer=$?
  case ${answer} in
    0) waits "${why}" ;;
    1) ;;
    *) waits "it can't tell whether ${why}: it ended ${answer}" ;;
  esac
done

if [[ ! -e ${list}.went ]]; then
  touch "${list}.went"
  say "update-to-main: the switch to ${system} goes with someone at the machine: it would stop or restart none it spares, and none of its checks waits"
fi
exit 1
