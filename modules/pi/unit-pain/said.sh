# shellcheck shell=bash
# Says a failed service of the account's into the machine's count of its own
# pains, which the harness's scripts/own-pain.ts keeps: a line of which unit
# failed and how, kept as it happens. Five alike in a day make the pain sore,
# and the next pi session on the machine to end a call is told to put it to
# the network, so a unit that keeps failing is found by the machine itself
# rather than by whoever reads its journal. default.nix runs it from every
# service's OnFailure=, with the unit's name without its suffix, as %N gives
# it, the script's path and systemctl's, each named so its check can stand
# others in.
#
# A unit is counted only where it was left failed. One that is up again or
# coming back, as after a restart whose stop exited failing, is passed over
# as pi-host-down passes it over: a machine's updates restart its units many
# times a day, and each would read as a pain. So is a run of the moment,
# which systemd-run made and which may be gone by now: its caller reads it.
# A template's instances are said under the template's name, since each
# conversation's unit has a name of its own and none would ever be five
# alike. Nothing a unit wrote is said, only systemd's word for how it failed.
#
# A failure costs a shell and one ask of the manager, and a counted one a
# node as well, which reads the count's files. So one unit is said six times
# an hour at most, one more than makes it sore, and the nodes run one at a
# time. It ends 0 whatever became of the line, so the count never fails a
# unit of its own. Its help and failures take the shape every command of
# ours does (docs/commands.md), by hand.

if [ "$#" -eq 1 ]; then
  case "$1" in
  -h | --help)
    cat << 'EOF'
pi-unit-pain  say a failed unit's pain into the machine's count

  Every service of the account's runs it from OnFailure=
  with its own name. It keeps a line of which unit failed
  and how in the count pi's sessions keep of their own
  pains, where five alike in a day have a session told.

EXAMPLES
  pi-unit-pain quest-backup own-pain.ts systemctl

EXIT
  0   said, or passed over and why
  64  asked wrongly
EOF
    exit 0
    ;;
  *) ;;
  esac
fi

if [ "$#" -ne 3 ]; then
  printf '%s\n' "pi-unit-pain takes a unit's name, the count's script and systemctl" \
    "  try  pi-unit-pain --help" >&2
  exit 64
fi

name="$1"
script="$2"
systemctl="$3"
unit="$name.service"

# What the manager says of the unit, a line for each property. A manager
# that can't be asked says nothing, and the unit is counted as it is.
shown=$("$systemctl" --user show -p LoadState -p Transient -p ActiveState -p Result -- "$unit") ||
  shown=""
# The value of one property of those, or nothing.
of() {
  local line
  while IFS= read -r line; do
    case "$line" in
    "$1="*)
      printf '%s' "${line#*=}"
      return
      ;;
    *) ;;
    esac
  done <<< "$shown"
}
load=$(of LoadState)
transient=$(of Transient)
state=$(of ActiveState)
# systemd hands an OnFailure= unit what the failure was. By the time this
# runs, a unit that started again already says success, so the unit's own
# property is read only when systemd handed nothing.
result="${MONITOR_SERVICE_RESULT:-}"
[ -n "$result" ] || result=$(of Result)
# Only systemd's own words are said, each of small letters and hyphens.
case "$result" in
"" | *[!a-z-]*) result=unknown ;;
*) ;;
esac

# A run of the moment says so itself while it is loaded, and once it is
# collected the manager knows no unit of its name.
if [ "$transient" = yes ] || { [ -n "$shown" ] && [ "$load" != loaded ]; }; then
  echo "$unit failed ($result). It is a run of the moment, which its caller reads, so it isn't counted."
  exit 0
fi
waiting=$("$systemctl" --user list-jobs --no-legend -- "$unit") || waiting=""
case "$state" in
activating | active | reloading) back=yes ;;
*) back="${waiting:+yes}" ;;
esac
if [ -n "$back" ]; then
  echo "$unit failed ($result) and is up again or coming back, so it isn't counted."
  exit 0
fi

# The count names a program by letters, digits, dots, underscores and
# hyphens, sixty at most: a template's name stands for its instances, and
# anything else a unit's name holds, as an escape's backslash, is a hyphen.
# A name that opens with a hyphen would read as an option of the count's.
program=${name%%@*}
program=${program//[!A-Za-z0-9_.-]/-}
case "$program" in
-*) program="unit$program" ;;
*) ;;
esac
program=${program:0:60}

# Where the times this program was said in the last hour are kept, and the
# lock the nodes take turns by. With no runtime folder neither is kept.
kept="${XDG_RUNTIME_DIR:+$XDG_RUNTIME_DIR/pi-unit-pain}"
lock=/dev/null
if [ -n "$kept" ] && mkdir -p "$kept"; then
  lock="$kept/lock"
  printf -v now '%(%s)T' -1
  recent=()
  if [ -e "$kept/$program" ]; then
    while IFS= read -r at; do
      case "$at" in
      "" | *[!0-9]*) ;;
      *) [ "$at" -le $((now - 3600)) ] || recent+=("$at") ;;
      esac
    done < "$kept/$program"
  fi
  if [ "${#recent[@]}" -ge 6 ]; then
    echo "$unit failed ($result). It was said six times this hour, so this one isn't counted."
    exit 0
  fi
  printf '%s\n' "${recent[@]}" "$now" > "$kept/$program"
fi

flock "$lock" node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$script" \
  met failed "$program" "The unit failed: $result" ||
  echo "The count couldn't be told that $unit failed ($result)."
