#!/usr/bin/env bash
# mycelium, as gate-there.test.ts stands it in for a node asked to run
# a gate on a room. Asked for the realm's machines, it prints
# $FAKE_MACHINES, or fails where that is unset, and keeps nothing. Any
# other asking keeps its words in $FAKE_WORDS, a NUL after each, and a
# line for each time it was asked beside them, then answers. Its first
# $FAKE_TURNED_AWAY askings end 75, as a run a room turned away does,
# saying $FAKE_SAID_AWAY; the rest say $FAKE_SAID and end $FAKE_EXIT.
if [[ $1 == --realm && $3 == machines ]]; then
  [[ -n ${FAKE_MACHINES:-} ]] || exit 1
  printf '%s\n' "$FAKE_MACHINES"
  exit 0
fi
printf '%s\0' "$@" > "$FAKE_WORDS"
echo asked >> "$FAKE_WORDS.askings"
if (($(wc -l < "$FAKE_WORDS.askings") <= ${FAKE_TURNED_AWAY:-0})); then
  [[ -n ${FAKE_SAID_AWAY:-} ]] && printf '%s\n' "$FAKE_SAID_AWAY"
  exit 75
fi
[[ -n ${FAKE_SAID:-} ]] && printf '%s\n' "$FAKE_SAID"
exit "${FAKE_EXIT:-0}"
