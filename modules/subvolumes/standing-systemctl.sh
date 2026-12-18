# shellcheck shell=bash # writers-check.sh runs it with bash.
# Stands in for systemctl in writers-check.sh, where no account's manager
# runs: it says how each unit asked after stands from the file
# WRITERS_STAND names, a line a unit as `UNIT ACTIVE SUB`, one it doesn't
# name standing inactive and dead, and writes each unit it's asked to
# start again to the file WRITERS_ASKED names. `show` answers as systemd
# does, a property a line and a blank line between two units; a unit's
# group is said empty, as a unit with no process has none. While the
# file WRITERS_SILENT names is there, `show` fails with no answer but
# its reason on stderr, as a manager that can't be reached does.
set -uo pipefail

stand=${WRITERS_STAND:?} asked=${WRITERS_ASKED:?} silent=${WRITERS_SILENT:?}
verb=''
units=()
while [ $# -gt 0 ]; do
  case $1 in
  -p) shift ;;
  show | is-active | restart) verb=$1 ;;
  -*) ;;
  *) units+=("$1") ;;
  esac
  shift
done

# How one unit stands, as `ACTIVE SUB`, into `active` and `sub`.
active='' sub=''
stands() {
  local found
  found=$(awk -v unit="$1" '$1 == unit { print $2, $3; exit }' "$stand")
  read -r active sub <<<"${found:-inactive dead}"
}

case $verb in
show)
  if [ -e "$silent" ]; then
    echo "standing-systemctl: no manager answers" >&2
    exit 1
  fi
  first=yes
  for unit in "${units[@]}"; do
    [ -n "$first" ] || echo
    first=''
    stands "$unit"
    printf '%s\n' "Id=$unit" "ActiveState=$active" "SubState=$sub" "ControlGroup="
  done
  ;;
is-active)
  stands "${units[0]}"
  echo "$active"
  [ "$active" = active ]
  ;;
restart) printf '%s\n' "${units[@]}" >>"$asked" ;;
*)
  echo "standing-systemctl: asked '$verb', which it doesn't stand in for" >&2
  exit 64
  ;;
esac
