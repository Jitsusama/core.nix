#!/usr/bin/env bash
# Whether a switch the follower asked for waits for someone at the machine
# (nixos.nix's switchesWhileHere), as a refuseWhile command: 0 while it
# waits, 1 while it may go. Nobody at the machine, it may go. Someone at
# it, it reads what the switch would stop or restart, the system's half by
# the new system's own `switch-to-configuration dry-activate` and each
# account's by sd-switch's dry run between its home-manager generations,
# and waits when that names a unit it spares, by name or by its slice;
# otherwise it waits while any of its own checks says so. On 5 December a
# switch waited 45 minutes for someone to step away, though what it
# restarted was polkit and the disk guard, which nobody sees.
#
# One naming a unit it spares still goes, with away set, once the
# account of each unlocked session on the screens has a mark of its
# shell's that has said it is away for away's seconds, and no swayidle
# mark beside it: the compositor's own idle, which a screen kept awake
# doesn't stop, unlike logind's. On 6 December a screen kept awake for a
# week held every such switch its whole 45 minutes, the person asleep.
# The seconds count from the mark saying away, which the shell says ten
# minutes after the last key. A mark that isn't there, is a link, says
# anything else or was written within those seconds waits. What let a
# switch go, nobody there, the person away or none it spares, opens the
# journal's line saying it went; update-to-main says its own cap.
#
# It fails toward waiting. A list it can't read whole waits, as one naming
# what it spares would, since what it couldn't read may be the compositor:
# a tool that fails or runs out of time, words from either tool it doesn't
# know, a dry run missing the line each always prints, an account it can't
# find, a slice it can't read while it spares slices, settings missing a
# key. Only its own going answers 1; anything else that ends it, such as a
# command failing under errexit, answers 2, which update-to-main waits on.
#
# The system that would switch is UPDATE_TO_MAIN_SYSTEM, as update-to-main
# names it while a switch waits (src/busy.rs). update-to-main asks every
# second, so a list, or why one couldn't be read, is kept in the cache
# folder for a minute and read again after, since what a switch restarts
# depends on what runs; each thing it says to the journal is said once.
# update-to-main kills a command that hasn't answered in 30 seconds, so
# all of it, reads and checks, shares 25. Its last line on stderr says why
# it waits, which update-to-main gives after its own "someone is at the
# machine, saying".
#
# A system built elsewhere that isn't in this store yet is read from what
# UPDATE_TO_MAIN_UNITS names, which a command for such a system brings
# before it copies the system in (update-to-main clear): a folder holding
# system/, the new system's etc/systemd/system with each file's contents
# rather than its link, accounts/NAME/, each account's new
# home-files/.config/systemd/user the same way, NAME escaped as the
# account's home-manager unit escapes it, and a file named whole. The
# accounts' half is sd-switch's dry run over those folders, as for a
# system here; the system's half is each service, socket or timer whose
# file or drop-ins differ from the running system's, or that it drops,
# and that is active now, the restarts dry-activate would say but for a
# unit marked X-RestartIfChanged=false. On 6 December a system of 136 MB
# crossed a home line in a minute for a switch that then waited on its
# person, and main moved past it. Run as the account it reads, as the
# follower's command runs it, it reads that account alone, without
# runuser, and UPDATE_TO_MAIN_CACHE names a folder of the account's.
#
#   while-here.sh SETTINGS
#
# SETTINGS is JSON: spares, unit names as shell globs; sparesSlices, slice
# names, each sparing its units and those of the slices under it;
# handsOver, unit names as shell globs of those an account's dry run lists
# as kept that then take their new files by a hand-over of their own, so
# count as restarted, as the shell does (../quickshell/takes-new-files.sh);
# waitsWhile, a list of {command, why}, each command answering as test
# does, 0 while the switch waits; away, null or {mark, says, seconds},
# the name of the file in each account's runtime folder its shell writes,
# the word it says once nothing is typed or moved, and how long it must
# have said it.
set -Eeuo pipefail
shopt -s inherit_errexit

PATH=@path@:${PATH}
settings=$1
runtime=${UPDATE_TO_MAIN_RUNTIME:-/run/user}
current=${UPDATE_TO_MAIN_CURRENT:-/run/current-system}
cache=${UPDATE_TO_MAIN_CACHE:-/run/update-to-main}
store=${UPDATE_TO_MAIN_STORE:-/nix/store}
keeps=${UPDATE_TO_MAIN_KEEPS:-60}
deadline=$((SECONDS + ${UPDATE_TO_MAIN_WITHIN:-25}))

going=
ended=0
temporaries=()
# Only goes answers 1: any other ending that would is made 2, which waits.
trap 'ended=$?
  if ((${#temporaries[@]} > 0)); then rm -rf "${temporaries[@]}" || true; fi
  if [[ ${ended} == 1 && -z ${going} ]]; then exit 2; fi' EXIT
trap 'printf "it failed reading what the switch would restart, at line %s\n" "${LINENO}" >&2' ERR

goes() {
  going=1
  exit 1
}

# Says why it waits, as its last line on stderr, and waits.
waits() {
  printf '%s\n' "$1" >&2
  exit 0
}

# Runs the command given, with no input, its output dropped and the list's
# lock closed to it, keeping how it ended in `answer` and the last line
# of its error stream that isn't blank in `last`, so a wait it causes
# says why. How it ended is its own status, never read from what it
# says, and its error stream goes to a file opened first, so a file that
# can't be made ends this under errexit, which waits, and something it
# leaves behind holding the stream holds nothing up. The line is read
# from the file's last 4 KiB as bytes, without the control bytes or any
# past 0x7f, which a journal line has no use for and a text tool in
# another locale could stop at; update-to-main cuts it further.
asking() {
  local said stream
  said=$(mktemp)
  temporaries+=("${said}")
  exec {stream}> "${said}"
  answer=0
  "$@" < /dev/null > /dev/null 2>&"${stream}" 9>&- || answer=$?
  exec {stream}>&-
  last=$(tail -c 4096 "${said}" | LC_ALL=C tr -d '\000-\010\013-\037\177-\377' \
    | LC_ALL=C grep -a -v '^[[:space:]]*$' | tail -n 1) || last=
}

# Says LINE to the journal unless it was the last thing said of this pair
# of KIND, its list, why it couldn't read one or that it went.
say() {
  local said=${list}.said-$1 last=
  if [[ -e ${said} ]]; then
    last=$(< "${said}")
  fi
  if [[ $2 != "${last}" ]]; then
    printf '%s\n' "$2" > "${said}"
    systemd-cat -t update-to-main-while-here printf '%s\n' "$2" || true
  fi
}

# Says, once a pair, that the switch goes as nobody is at the machine,
# when a system is named and what was said can be kept in the cache.
# Nothing in it can fail, so nobody there goes, as it always has.
nobody_there() {
  local named=${UPDATE_TO_MAIN_SYSTEM:-} running key said line last=
  [[ -n ${named} && -d ${named} ]] || return 0
  running=$(readlink -f "${current}") || return 0
  key=$(printf '%s %s\n' "${running}" "${named}" | sha256sum | cut -c1-32) || return 0
  said=${cache}/while-here-${key}.said-went
  line="update-to-main: the switch to ${named} goes, as nobody is at the machine: its screens are locked, or nobody is signed in"
  if [[ -f ${said} ]]; then
    last=$(< "${said}") || last=
  fi
  [[ ${line} != "${last}" ]] || return 0
  { printf '%s\n' "${line}" > "${said}"; } 2> /dev/null || return 0
  systemd-cat -t update-to-main-while-here printf '%s\n' "${line}" || true
}

# Whether someone is there is someone-is-here.sh's, as without
# switchesWhileHere, so the two never differ on it. It asks logind twice
# a session, a second at most on a loaded machine, so ten of the 25
# seconds are ample, and one that hangs is ended rather than left behind
# once update-to-main kills this.
UPDATE_TO_MAIN_RUNTIME=${runtime} asking timeout -k 2 10 @here@
case ${answer} in
  0) ;;
  1)
    nobody_there
    goes
    ;;
  *) waits "it couldn't tell whether someone is at the machine: it ended ${answer}${last:+, saying ${last}}" ;;
esac

system=${UPDATE_TO_MAIN_SYSTEM:-}
units=
if [[ -n ${system} && ! -e ${system} && -n ${UPDATE_TO_MAIN_UNITS:-} ]]; then
  units=${UPDATE_TO_MAIN_UNITS}
  if [[ ! -f ${units}/whole || ! -d ${units}/system ]]; then
    waits "what the command brought of ${system}'s units, in ${units}, isn't whole"
  fi
elif [[ -z ${system} || ! -d ${system} ]]; then
  waits "no system was named whose switch could be read"
fi

shape=$(jq -r '
  if (.spares | type) == "array" and (.sparesSlices | type) == "array"
    and (.handsOver | type) == "array" and (.waitsWhile | type) == "array"
    and all(.waitsWhile[]; (.command | type) == "array"
      and (.command | length) > 0 and (.why | type) == "string")
    and (.away == null or ((.away | type) == "object"
      and (.away.mark | type) == "string" and (.away.mark | test("^[A-Za-z0-9._-]+$"))
      and (.away.says | type) == "string" and (.away.says | test("^[A-Za-z0-9._-]+$"))
      and (.away.seconds | type) == "number"
      and (.away.seconds | tostring | test("^[1-9][0-9]{0,8}$"))))
  then "whole" else "short" end' "${settings}")
if [[ ${shape} != whole ]]; then
  waits "its settings don't hold spares, sparesSlices, handsOver, waitsWhile and away as it reads them"
fi
slices=$(jq '.sparesSlices | length' "${settings}")

running=$(readlink -f "${current}")
me=$(id -u)
key=$(printf '%s %s\n' "${running}" "${system}" | sha256sum | cut -c1-32)
list=${cache}/while-here-${key}

# One read of a pair at a time, so the files it reads into are its own.
exec 9> "${list}.lock"
if ! flock -w 5 9; then
  waits "another read of what this switch would restart is under way"
fi

# Sets away_for to the seconds away's mark asks for when no account has
# swayidle's mark up and the account of each unlocked session on the
# screens (at_the_screens) has a mark of its shell's, a file and not a
# link, saying away's word since at least that long ago, and to nothing
# otherwise, with why in not_away unless away isn't set. A mark from the
# clock's future is no one away, which the age's arithmetic says alone;
# the first half of it is for the reader. Its words name no count, so a
# wait it causes reads the same each second and is said once.
away_enough() {
  local mark says seconds now uids uid folder written word key
  away_for=
  not_away=
  mark=$(jq -r '.away.mark // ""' "${settings}")
  [[ -n ${mark} ]] || return 0
  says=$(jq -r '.away.says' "${settings}")
  seconds=$(jq -r '.away.seconds' "${settings}")
  # swayidle's mark is up for two minutes from a key or touch, in any
  # account's folder, as someone-is-here.sh reads it: someone typing at
  # a lock, or a hung shell's mark beside an honest one, waits.
  for key in "${runtime}"/*/someone-at-the-machine; do
    if [[ -e ${key} ]]; then
      uid=${key%/someone-at-the-machine}
      not_away="account ${uid##*/} pressed a key or touched within two minutes, by swayidle's mark"
      return 0
    fi
  done
  budget
  uids=$(at_the_screens)
  if [[ ${uids} == *"?"* ]]; then
    not_away="it couldn't ask logind whose sessions are on the screens"
    return 0
  fi
  if [[ -z ${uids} ]]; then
    not_away="no unlocked session on the screens has a mark to say it is away"
    return 0
  fi
  now=$(date +%s)
  while IFS= read -r uid; do
    folder=${runtime}/${uid}
    if [[ -L ${folder}/${mark} || ! -f ${folder}/${mark} ]]; then
      not_away="account ${uid} has no ${mark} to say it is away"
      return 0
    fi
    # Read with no lock held and a time of its own, so a mark swapped for
    # a pipe holds nothing; what it says is never said back, so a mark
    # swapped for a link tells its account nothing of what root read.
    word=$(timeout -k 1 2 head -c 64 "${folder}/${mark}" 9>&- | head -n 1 \
      | LC_ALL=C tr -cd 'A-Za-z0-9 ._-') || word=
    if [[ ${word} != "${says}" ]]; then
      not_away="account ${uid}'s ${mark} doesn't say ${says}"
      return 0
    fi
    written=$(stat -c %Y "${folder}/${mark}")
    # Only a comparison that holds is away: one bash can't make waits.
    if ! ((written <= now && now - written >= seconds)); then
      not_away="account ${uid}'s ${mark} has said ${says} for under ${seconds} s"
      return 0
    fi
  done <<< "${uids}"
  away_for=${seconds}
}

# Prints the accounts, by id, of each unlocked local graphical session,
# skipping one closing and inactive as someone-is-here.sh does, once
# each, or a ? when logind can't say, says a session short, or the time
# runs out: it runs in a subshell, where budget's wait would end only
# that. It is stricter than someone-is-here.sh in counting only a lock
# said no. Wall-clock time counts a sleep as time away, but a session
# going to sleep locks first, and a locked one counts as nobody there.
at_the_screens() {
  local sessions id uid said key value found=
  local -A is
  left=$((deadline - SECONDS))
  if ((left < 1)) || ! sessions=$(timeout -k 2 "${left}" loginctl list-sessions --no-legend 9>&-); then
    echo '?'
    return 0
  fi
  while read -r id uid _; do
    [[ -n ${id} ]] || continue
    left=$((deadline - SECONDS))
    if ((left < 1)) || ! said=$(timeout -k 2 "${left}" loginctl show-session "${id}" \
      -p Class -p Type -p Remote -p LockedHint -p State -p Active 9>&-); then
      echo '?'
      return 0
    fi
    is=()
    while IFS='=' read -r key value; do
      [[ -z ${key} ]] || is[${key}]=${value}
    done <<< "${said}"
    if [[ -z ${is[Class]:-} || -z ${is[Type]:-} || -z ${is[Remote]:-} || -z ${is[LockedHint]:-} ]]; then
      echo '?'
      return 0
    fi
    if [[ ${is[State]:-} == closing && ${is[Active]:-} == no ]]; then
      continue
    fi
    [[ ${is[Class]} == user && ${is[Remote]} == no && ${is[LockedHint]} == no ]] || continue
    case ${is[Type]} in
      wayland | x11 | mir) found+="${uid}"$'\n' ;;
      *) ;;
    esac
  done <<< "${sessions}"
  printf '%s' "${found}" | sort -u
}

# Keeps why the list couldn't be read, so it's read again only once that's
# a minute old, says it, and waits.
unread() {
  printf '%s\n' "$1" > "${list}.unread"
  say unread "update-to-main: the switch to ${system} waits for nobody at the machine, since $1"
  waits "what the switch would restart couldn't be read whole: $1"
}

# Prints yes when FILE was written within the time a list is kept, and no
# when it wasn't, or isn't there.
fresh() {
  local now written
  if [[ ! -e $1 ]]; then
    echo no
    return
  fi
  now=$(date +%s)
  written=$(stat -c %Y "$1")
  # A list from the clock's future, as a clock set back leaves, is read
  # again.
  if ((written <= now && now - written < keeps)); then
    echo yes
  else
    echo no
  fi
}

# Sets left to the seconds left of what it has, or says it ran out.
budget() {
  left=$((deadline - SECONDS))
  if ((left < 1)); then
    unread "it ran out of the time it has to read what the switch would restart"
  fi
}

# Prints the units a list line names, one to a line.
names() {
  tr ',' '\n' <<< "$1" | sed -e 's/^ *//' -e 's/ *$//' -e '/^$/d'
}

# Prints the units the list says of KIND, names or read, comma between.
listed() {
  grep "^$1 " "${list}" | cut -d' ' -f3- | paste -sd, - || true
}

# A glob of unit names as jq's regex, its * and ? matched as the shell
# does and every other character as itself, for each list of globs.
glob='def pattern: gsub("(?<c>[.+^(){}|\\[\\]\\\\$])"; "\\\(.c)")
  | gsub("\\*"; ".*") | gsub("\\?"; ".");'

# Prints yes when UNIT is one SETTINGS spares by its name, or by SLICE, a
# spared slice or one under it, and no when it isn't.
spared() {
  jq -r --arg unit "$1" --arg slice "$2" "${glob}"'
    if any(.spares[]; pattern as $p | $unit | test("^" + $p + "$"))
      or ($slice != "" and any(.sparesSlices[]; . as $spared
        | $slice == $spared
          or ($slice | startswith(($spared | rtrimstr(".slice")) + "-"))))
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
    budget
    if ! slice=$(timeout -k 2 "${left}" "$@" show -p Slice --value -- "${unit}" 2> /dev/null); then
      if ((slices > 0)); then
        unread "it couldn't read the slice of ${unit}"
      fi
      slice=
    fi
    is=$(spared "${unit}" "${slice}")
    case ${is} in
      yes) printf 'names %s %s\n' "${who}" "${unit}" >> "${out}" ;;
      no) printf 'read %s %s\n' "${who}" "${unit}" >> "${out}" ;;
      *) unread "it couldn't tell whether it spares ${unit}" ;;
    esac
  done <<< "${units}"
}

# Sets kept to the units the kept LINE names that hand over by themselves,
# comma between, matched as spared matches a unit's name, or says it
# can't tell of one and waits.
handed_over() {
  local unit is listing found=()
  listing=$(names "${1#*: }")
  while IFS= read -r unit; do
    [[ -n ${unit} ]] || continue
    is=$(jq -r --arg unit "${unit}" "${glob}"'
      if any(.handsOver[]; pattern as $p | $unit | test("^" + $p + "$"))
      then "yes" else "no" end' "${settings}")
    case ${is} in
      yes) found+=("${unit}") ;;
      no) ;;
      *) unread "it couldn't tell whether ${unit} hands itself over" ;;
    esac
  done <<< "${listing}"
  kept=$(IFS=, && printf '%s' "${found[*]}")
}

# Prints the home-manager generation the unit FILE runs, or nothing.
generation() {
  grep -o "${store}/[a-z0-9]*-home-manager-generation" "$1" | head -1 || true
}

# Prints a line for each unit FOLDER holds, a service, socket or timer:
# its name, then a sum of its file and its drop-ins. A link naming no
# file, as a masked unit's, sums as nothing, on either side.
unit_sums() {
  local folder=$1 file name sum
  for file in "${folder}"/*.service "${folder}"/*.socket "${folder}"/*.timer; do
    [[ -e ${file} || -L ${file} ]] || continue
    [[ ! -d ${file} ]] || continue
    name=${file##*/}
    sum=$({
      cat "${file}" 2> /dev/null || true
      if [[ -d ${file}.d ]]; then cat "${file}".d/* 2> /dev/null || true; fi
    } | sha256sum | cut -c1-32)
    printf '%s %s\n' "${name}" "${sum}"
  done
}

# Says, into FILE, what dry-activate would of a switch from the running
# system to the one UPDATE_TO_MAIN_UNITS brought: each active unit whose
# file or drop-ins changed restarted, unless it's marked not to be, and
# each active one the new system drops stopped.
units_dry_activate() {
  local file=$1 name sum was olds news restart=() stop=()
  local -A old=() new=()
  olds=$(unit_sums "${running}/etc/systemd/system")
  news=$(unit_sums "${units}/system")
  while read -r name sum; do [[ -z ${name} ]] || old[${name}]=${sum}; done <<< "${olds}"
  while read -r name sum; do [[ -z ${name} ]] || new[${name}]=${sum}; done <<< "${news}"
  for name in "${!new[@]}"; do
    was=${old[${name}]:-}
    [[ -n ${was} && ${was} != "${new[${name}]}" ]] || continue
    if grep -qx 'X-RestartIfChanged=false' "${units}/system/${name}" 2> /dev/null; then continue; fi
    budget
    if timeout -k 2 "${left}" systemctl is-active --quiet -- "${name}"; then restart+=("${name}"); fi
  done
  for name in "${!old[@]}"; do
    [[ -z ${new[${name}]:-} ]] || continue
    budget
    if timeout -k 2 "${left}" systemctl is-active --quiet -- "${name}"; then stop+=("${name}"); fi
  done
  {
    if ((${#stop[@]} > 0)); then
      printf 'would stop the following units: %s\n' "$(IFS=, && printf '%s' "${stop[*]}")"
    fi
    if ((${#restart[@]} > 0)); then
      printf 'would restart the following units: %s\n' "$(IFS=, && printf '%s' "${restart[*]}")"
    fi
    echo 'would activate the configuration'
  } > "${file}"
}

# Reads the whole list into the cache, or says what it couldn't read and
# waits, leaving the list as it was.
read_list() {
  local out=${list}.reading said=${list}.dry-run empty=${list}.empty
  local line service escaped account uid old new olds news last answer was kept etc
  temporaries+=("${out}" "${said}" "${empty}")
  : > "${out}"
  rm -rf "${empty}"
  mkdir -m 0755 "${empty}"
  budget
  answer=0
  if [[ -n ${units} ]]; then
    # Its every read is its own, with no tool beside it to end, so a
    # failure ends this under errexit, which waits.
    units_dry_activate "${said}"
    etc=${units}/system
  else
    timeout -k 2 "${left}" "${system}/bin/switch-to-configuration" dry-activate > "${said}" 2>&1 \
      || answer=$?
    etc=${system}/etc/systemd/system
  fi
  if ((answer != 0)); then
    last=$(tail -1 "${said}")
    unread "its dry-activate ended ${answer}: ${last}"
  fi
  if ! grep -q '^would activate the configuration' "${said}"; then
    unread "its dry-activate never said it would activate the configuration"
  fi
  while IFS= read -r line; do
    case ${line} in
      "would stop the following units: "* | "would restart the following units: "*)
        sort_units "${out}" system "${line}" systemctl
        ;;
      "would NOT "* | "would reload the following units: "* | \
        "would start the following units: "* | "would restart systemd"* | \
        "would stop swap device"* | "would activate the configuration"*) ;;
      "would "*) unread "its dry-activate said what isn't read here: ${line}" ;;
      *) ;;
    esac
  done < "${said}"
  for service in "${etc}"/home-manager-*.service; do
    [[ -e ${service} ]] || continue
    escaped=${service##*/home-manager-}
    escaped=${escaped%.service}
    # The unit is named by systemd's escape of the account, - as \x2d.
    account=$(printf '%b' "${escaped}")
    was=${running}/etc/systemd/system/home-manager-${escaped}.service
    new=$(generation "${service}")
    if [[ -z ${new} ]]; then
      unread "${service##*/} names no home-manager generation"
    fi
    old=
    if [[ -e ${was} ]]; then
      old=$(generation "${was}")
      if [[ -z ${old} ]]; then
        unread "the running ${was##*/} names no home-manager generation"
      fi
    fi
    if [[ ${old} == "${new}" ]]; then
      continue
    fi
    if ! uid=$(id -u "${account}" 2> /dev/null); then
      # An account the new system adds has nobody's work under it yet.
      if [[ -e ${was} ]]; then
        unread "it couldn't find the account ${account}"
      fi
      continue
    fi
    # An account with no manager running restarts nothing until it logs
    # in, when nobody's work is under it yet.
    if [[ ! -e ${runtime}/${uid}/bus ]]; then
      continue
    fi
    if [[ -n ${old} && ! -d ${old} ]]; then
      unread "the generation ${account} runs, ${old}, is gone"
    fi
    olds=${old}/home-files/.config/systemd/user
    if [[ -z ${old} || ! -d ${olds} ]]; then
      olds=${empty}
    fi
    news=${new}/home-files/.config/systemd/user
    if [[ -n ${units} ]]; then
      news=${units}/accounts/${escaped}
      if [[ ! -d ${news} ]]; then
        unread "what the command brought holds no units for ${account}"
      fi
    fi
    as=(runuser -u "${account}" -- env)
    # Run as the account it reads, it has no runuser to call, nor needs one.
    if [[ ${me} == "${uid}" ]]; then
      as=(env)
    elif [[ ${me} != 0 ]]; then
      unread "it runs as another account than ${account}, so it can't read its units"
    fi
    as+=("XDG_RUNTIME_DIR=${runtime}/${uid}" "DBUS_SESSION_BUS_ADDRESS=unix:path=${runtime}/${uid}/bus")
    budget
    answer=0
    timeout -k 2 "${left}" "${as[@]}" sd-switch --user --dry-run --old-units "${olds}" \
      --new-units "${news}" > "${said}" 2>&1 || answer=$?
    if ((answer != 0)); then
      last=$(tail -1 "${said}")
      unread "its dry run for ${account} ended ${answer}: ${last}"
    fi
    if ! grep -q '^Performing dry-run' "${said}"; then
      unread "its dry run for ${account} never said it was one"
    fi
    while IFS= read -r line; do
      case ${line} in
        "Stopping units: "* | "Restarting units: "*)
          sort_units "${out}" "${account}" "${line}" "${as[@]}" systemctl --user
          ;;
        # A kept unit that hands itself over restarts all the same, after
        # the switch and by its own hand, so it's read as one restarted.
        "Keeping old units: "*)
          handed_over "${line}"
          if [[ -n ${kept} ]]; then
            sort_units "${out}" "${account}" "handed over: ${kept}" "${as[@]}" systemctl --user
          fi
          ;;
        "Starting units: "* | "Reloading units: "* | "Performing dry-run"*) ;;
        *" units: "*) unread "its dry run for ${account} said what isn't read here: ${line}" ;;
        *) ;;
      esac
    done < "${said}"
  done
  echo whole >> "${out}"
  mv "${out}" "${list}"
  rm -f "${list}.unread"
}

kept=$(fresh "${list}.unread")
if [[ ${kept} == yes ]]; then
  why=$(< "${list}.unread")
  waits "what the switch would restart couldn't be read whole: ${why}"
fi
kept=$(fresh "${list}")
if [[ ${kept} != yes ]]; then
  read_list
fi
last=$(tail -1 "${list}")
if [[ ${last} != whole ]]; then
  unread "the list it kept was cut short"
fi

named=$(listed names)
rest=$(listed read)
if [[ -n ${named} ]]; then
  away_enough
  if [[ -z ${away_for} ]]; then
    say list "update-to-main: the switch to ${system} would stop or restart ${named}, which it spares, so it waits for nobody at the machine; the rest it would: ${rest:-none}"
    waits "the switch would stop or restart ${named}, which it spares${not_away:+, and ${not_away}}"
  fi
  say list "update-to-main: the switch to ${system} would stop or restart ${named}, which it spares, so it goes with someone at the machine only once each account at the screens has been away ${away_for} s by its mark, and none of its checks waits; the rest it would: ${rest:-none}"
else
  say list "update-to-main: the switch to ${system} would stop or restart only ${rest:-nothing}, none it spares, so it goes with someone at the machine once none of its checks waits"
fi

words=${list}.words
temporaries+=("${words}")
count=$(jq '.waitsWhile | length' "${settings}")
for ((check = 0; check < count; check++)); do
  # A word is ended by NUL, so one holding a newline stays one word.
  jq -j --argjson at "${check}" '.waitsWhile[$at].command[] | . + "\u0000"' "${settings}" > "${words}"
  mapfile -d '' -t command < "${words}"
  why=$(jq -r --argjson at "${check}" '.waitsWhile[$at].why' "${settings}")
  budget
  asking timeout -k 2 "${left}" "${command[@]}"
  case ${answer} in
    0) waits "${why}" ;;
    1) ;;
    *) waits "it can't tell whether ${why}: it ended ${answer}${last:+, saying ${last}}" ;;
  esac
done

# Said once while it's the last said of this pair, so a pair that goes a
# second time for another reason says that reason too.
if [[ -n ${named} ]]; then
  say went "update-to-main: the switch to ${system} goes, as each account at the screens has said it is away for ${away_for} s by its mark, though it would stop or restart ${named}, which it spares, and none of its checks waits"
else
  say went "update-to-main: the switch to ${system} goes with someone at the machine: it would stop or restart none it spares, and none of its checks waits"
fi
goes
