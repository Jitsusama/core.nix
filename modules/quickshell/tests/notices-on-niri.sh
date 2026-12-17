# shellcheck shell=bash
# Starts the shell's notices (notices.qml, in the account's shell folder) on
# the niri tests/lib/nested-niri.sh runs, sends a notice as a program does, and
# checks the shell showed it on the arrival line, niri's notices layer, an
# overlay that takes no keys and stays mapped, off the screen, while it's
# quiet. A second, sent while the first shows, waits its turn and then has its
# time. Then a critical one, which stays until it's dealt with, is put away by
# what Super+Shift+N runs, and kept in the history unread. And a sender whose
# notices are missed until seen keeps one that answers what Joel just did,
# said by the x-answers hint, unmissed, as Google Drive's saves are. The
# critical one is a meeting's, saying as the shell's own does that he's in
# it with others and that it hasn't begun, a yes and a no after which its
# words come past `--`, and is kept as important: the one place the two
# hints cross the real notify-send and the bus to the daemon's judging.
# usage: notices-on-niri.sh <shell folder> <logs> <shell-says.sh>
#   <what Super+Shift+N runs>...
set -euo pipefail

shell=$1
logs=$2
# shellcheck source=SCRIPTDIR/../../../tests/lib/shell-says.sh
source "$3"
shift 3
said=$logs/shell.log
# How long, in tenths of a second, the shell may take to say each thing.
saying=300

qs -p "$shell" > "$said" 2>&1 &
drawing=$!
# Ends the shell, and where a step failed says which of the notices' sets each
# line from the daemon set, since two cases below wait on exactly those.
# shellcheck disable=SC2329 # Run by the trap below, which shellcheck can't follow.
ended() {
  local failed=$?
  kill "$drawing" 2> /dev/null || true
  [ "$failed" -eq 0 ] || grep -F "report[notices set" "$said" >&2 || true
}
trap ended EXIT

says "Configuration Loaded"
# Waits until the line shows what's given, "notice" or "playing", or nothing
# while it's quiet. What it shows is asked of it rather than read from the log,
# since the line says "unlines" each time it goes down, and an earlier one
# would answer for one still to come.
shows() {
  local showing
  for _ in $(seq "$saying"); do
    showing=$(qs -p "$shell" ipc call notices shows)
    [ "$showing" = "$1" ] && return 0
    sleep 0.1
  done
  echo "The arrival line shows '$showing' rather than '$1' $2." >&2
  exit 1
}
# Whether niri lists the arrival line, an overlay layer that never takes the
# keys, waiting while a loaded machine sends its first frame.
line='any(.[]; .namespace == "notifications" and .layer == "Overlay"
  and .keyboard_interactivity == "None")'
listed() {
  for _ in $(seq "$saying"); do
    niri msg --json layers | jq -e "$line" > /dev/null && return 0
    sleep 0.1
  done
  echo "niri lists no arrival line on the overlay layer without the keys $1:" >&2
  niri msg --json layers >&2
  exit 1
}
# Kept mapped while quiet, a notice draws on a layer niri already has rather
# than waiting on a new one's first frame (NoticeLine.qml).
listed "while it's quiet"
shows "" "with no notice"
notify-send --app-name=Check "A notice" "Sent as a program sends one."
says "report[shows card A notice]"
says "report[lines notice A notice]"
shows notice "with a notice to show"
listed "with a notice on it"
says "report[drawn notifications]"

# The line shows the first until its time is up, then the second, whose own
# time counts from there, so neither stays up for good.
notify-send --app-name=Check --expire-time=1500 "A second notice" "Sent while the first shows."
says "report[shows card A second notice]"
says "report[rests A notice]"
says "report[rests A second notice]"
# A card resting moves which rest and which is in front, and nothing the history
# holds of it, so the history isn't set again and none of its readers run. Each
# of the two says so, and the second is waited for: its rest is reported as it's
# asked, and the daemon tells what changes together as one line, so a seen asked
# before the rest was told would be heard with it.
says_again "report[notices set resting front]" 1
# Seen, as Super+N's step onto them asks, with both resting and nothing's time
# running, the open notices change only in the history: no card reads whether
# one was seen, so neither those open nor those resting are set again, which ran
# every reader of the cards under Joel's keys.
seen=$(grep -c -F "report[notices set kept]" "$said" || true)
qs -p "$shell" ipc call notices seen
says_again "report[notices set kept]" "$seen"

notify-send --app-name="Google Drive" --hint=string:x-answers:save \
  "Saved to Google Drive" "Notes.txt, in My Drive"
says "report[shows card Saved to Google Drive]"
notify-send --app-name="Google Drive" "Not Saved to Google Drive" "Notes.txt: Google signed out"
says "report[shows card Not Saved to Google Drive]"
# Read before Super+Shift+N below, which counts every missed one seen.
# What the notices daemon keeps (modules/notices), read as each changes.
kept_file=$XDG_STATE_HOME/notices/notices.json
answered='any(.notices[]; .summary == "Saved to Google Drive" and (.missed | not))'
missed='any(.notices[]; .summary == "Not Saved to Google Drive" and .missed)'
held_apart=false
for _ in $(seq "$saying"); do
  kept=$(cat "$kept_file" 2> /dev/null || true)
  if jq -e "($answered) and ($missed)" <<< "$kept" > /dev/null 2>&1; then
    held_apart=true
    break
  fi
  sleep 0.1
done
if [ "$held_apart" != true ]; then
  echo "The history doesn't keep the answer unmissed and the failure missed: $kept" >&2
  exit 1
fi

notify-send --urgency=critical --app-name=Calendar --hint=boolean:x-meeting-others:true \
  --hint=boolean:x-meeting-begun:false -- Standup "in five minutes"
says "report[shows card Standup]"
# The cards went once already, when the first two rested, so only their going
# after Super+Shift+N counts. The critical one keeps them up until then.
gone=$(grep -c -F "report[gone notifications]" "$said" || true)
"$@"
says_again "report[gone notifications]" "$gone"
# Every notice put away, the arrival line shows nothing, still mapped.
shows "" "with every notice put away"
listed "once it's quiet again"
# The history is written a moment after the cards go.
unread='any(.notices[];
  .summary == "Standup" and (.read | not) and .noticeKind == "important")'
for _ in $(seq "$saying"); do
  kept=$(cat "$kept_file" 2> /dev/null || true)
  jq -e "$unread" <<< "$kept" > /dev/null 2>&1 && exit 0
  sleep 0.1
done
echo "The notice put away isn't kept unread, as an important meeting's: $kept" >&2
exit 1
