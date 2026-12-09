# shellcheck shell=bash
# Runs modules/quickshell/join-ends.sh through each way a join's words
# end, over a stand-in for the shell's qs (stand-ins/shell-hears.sh): they
# end badly by themselves, which tells the shell the session's address,
# how they ended and the window's app id; they end well, or the window is
# hung up under them as Joel closing it does, which tells it nothing; and
# a shell that doesn't hear is said in the window. Each run ends as its
# words did. What the script tells the shell is held to what
# Sessions.qml's handler takes and passes on, so the two can't drift
# apart while both pass alone.
# usage: join-ends-doors.sh <sh> <join-ends.sh> <shell-hears.sh> <join-words.sh> <Sessions.qml>
set -euo pipefail

sh=$1
script=$2
hears=$3
words=$4
sessions=$5
work=$(mktemp -d)
mkdir -p "$work/bin"
printf '#!%s\n' "$sh" > "$work/bin/qs"
cat "$hears" >> "$work/bin/qs"
chmod +x "$work/bin/qs"
export PATH="$work/bin:$PATH" JOIN_ENDS_ASKED="$work/asked"
failed=0

# Says a case failed, by name, with what was found.
fail() {
  echo "join-ends: $1: $2" >&2
  failed=1
}

# What the shell was asked since the last look, each ask a line.
asked() {
  touch "$JOIN_ENDS_ASKED"
  cat "$JOIN_ENDS_ASKED"
  rm -f "$JOIN_ENDS_ASKED"
}

# A join whose words end 255, as ssh does when its connection drops.
ended=0
MYCELIUM_APP_ID=pi-session.7 "$sh" "$script" SKIFF1 "$sh" "$words" ends 255 \
  2> "$work/said" || ended=$?
told=$(asked)
said=$(cat "$work/said")
[ "$ended" = 255 ] || fail "a join cut ends as its words did" "$ended"
[ "$told" = "qs ipc call sessions joinEnded SKIFF1 255 pi-session.7" ] ||
  fail "a join cut tells the shell which, how and in what window" "$told"
[ -z "$said" ] || fail "a join the shell heard of says nothing more" "$said"

# One whose words end well, as a join he leaves does.
ended=0
MYCELIUM_APP_ID=pi-session.7 "$sh" "$script" SKIFF1 "$sh" "$words" ends 0 || ended=$?
told=$(asked)
[ "$ended$told" = 0 ] || fail "a join left well tells the shell nothing" "$ended $told"

# One whose words are given as several, each its own, and no app id.
ended=0
env -u MYCELIUM_APP_ID "$sh" "$script" DORY02 "$sh" "$words" ends 3 'a  b' "$work/word" ||
  ended=$?
told=$(asked)
word=$(cat "$work/word")
[ "$ended $told $word" = "3 qs ipc call sessions joinEnded DORY02 3  a  b" ] ||
  fail "each word reaches the join as given" "$ended $told $word"

# A shell that doesn't hear is said, and the run still ends as its words.
touch "$JOIN_ENDS_ASKED.unheard"
ended=0
"$sh" "$script" SKIFF1 "$sh" "$words" ends 255 2> "$work/said" || ended=$?
rm -f "$JOIN_ENDS_ASKED.unheard"
told=$(asked)
said=$(cat "$work/said")
[ "$ended" = 255 ] && [ -n "$told" ] &&
  [ "$said" = "sessions: the shell didn't hear that the join of SKIFF1 ended 255" ] ||
  fail "a shell that doesn't hear is said" "$ended $said"

# A window hung up under its join, as Joel closing it does: the script
# and its words are both hung up, the script first, which ends there, so
# the shell is told nothing, though the words then end as ssh cut would.
"$sh" "$script" SKIFF1 "$sh" "$words" hangs "$work/joined" &
closing=$!
until [ -s "$work/joined" ]; do sleep 0.1; done
kill -HUP "$closing"
joined=$(cat "$work/joined")
kill -HUP "$joined"
ended=0
wait "$closing" || ended=$?
told=$(asked)
[ "$ended$told" = 129 ] || fail "a window he closed tells the shell nothing" "$ended $told"

# The shell's handler takes the three words in the order the script says
# them, and passes them on to the shell's own joinEnded in that order.
taken=$(grep -c -F 'function joinEnded(address: string, code: string, named: string): void {' \
  "$sessions" || true)
passed=$(grep -c -F 'root.joinEnded(address, code, named);' "$sessions" || true)
[ "$taken$passed" = 11 ] || fail "the shell's handler takes what the script says" "$taken $passed"

exit "$failed"
