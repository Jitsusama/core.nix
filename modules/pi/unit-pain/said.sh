# shellcheck shell=bash
# Says a failed service of the account's into the machine's count of its own
# pains, which the harness's scripts/own-pain.ts keeps: a line of which unit
# failed and how, kept as it happens. Five alike in a day make the pain sore,
# and the next pi session on the machine to end a call is told to put it to
# the network, so a unit that keeps failing is found by the machine itself
# rather than by whoever reads its journal. default.nix runs it from every
# service's OnFailure=, with the unit's name without its suffix, as %N gives
# it, the script's path and systemctl's, each named so its check can stand
# others in. A run of the moment, which systemd-run made, is
# passed over: its failing is its caller's to read, and its name is new each
# time, so it would only use up what the count takes in an hour. Nothing a
# unit wrote is said, only systemd's own word for how it failed. It ends 0
# whatever became of the line, so the count never fails a unit of its own.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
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

if [ "$#" -ne 3 ]; then
  printf '%s\n' "pi-unit-pain takes a unit's name, the count's script and systemctl" \
    "  try  pi-unit-pain --help" >&2
  exit 64
fi

name="$1"
script="$2"
systemctl="$3"
unit="$name.service"
# systemd hands an OnFailure= unit what the failure was. By the time this
# runs, a unit that started again already says success, so the unit's own
# properties are read only when systemd handed nothing. A manager that
# can't be asked leaves the word unknown and the unit counted.
result="${MONITOR_SERVICE_RESULT:-}"
if [ -z "$result" ]; then
  result=$("$systemctl" --user show -p Result --value "$unit") || result=unknown
fi
# Only systemd's own words are said, each of small letters and hyphens.
case "$result" in
"" | *[!a-z-]*) result=unknown ;;
*) ;;
esac
transient=$("$systemctl" --user show -p Transient --value "$unit") || transient=no
if [ "$transient" = yes ]; then
  echo "$unit failed ($result). It is a run of the moment, so its caller reads it and it isn't counted."
  exit 0
fi
# The count names a program by letters, digits, dots, underscores and
# hyphens, sixty at most; an instance's @ and a path's escape become hyphens.
program=${name//[!A-Za-z0-9_.-]/-}
program=${program:0:60}
node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$script" \
  met failed "$program" "The unit failed: $result" ||
  echo "The count couldn't be told that $unit failed ($result)."
