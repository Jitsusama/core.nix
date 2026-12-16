#!/usr/bin/env bash
# Finds the two words cadence copies from mycelium on both sides: what
# ends the words a machine is said stopped by while it runs still. The
# hour's crowded measure takes a machine stopped on any other word for
# one that is off and judges nothing of it, so a word reworded in
# mycelium, or a third one said there of a running machine, would read
# on the card as no machine crowded rather than as an error. Each is a
# whole line on both sides, so a test's fixture or a comment holding
# the same word can't stand in for one. How mycelium reads the two is
# pinned with them: by the end of what a stop is said by, and by those
# two alone. So are the two keys cadence reads when a stop was last
# said by, `stopped` and in it `said`, on mycelium's side: renamed
# there, every stop would read as saying no time, one whose own row
# crowds standing over every link that carried its machine after and
# any other lying under each such link whose time reads, or no row
# would read as off at all, with nothing saying so. A key is what
# serde prints of a field,
# so each is held as two lines one after the other, the field and the
# attribute over it, where a `rename` would go: held by the field's
# line alone, a rename on the wire passed (round 000461, F7). A
# `rename_all` on either struct would pass too, and changes neither
# word. Cadence's side of the keys is held by its own test of the
# reader (`when_a_stop_was_last_said_is_read_only_as_a_whole_number`
# in elsewhere.rs), not here, where a line of the reader failed on a
# re-indent that read the same key (F8, F17). This
# holds one tree's two sides to each other. The words
# of a hold-off are written by the far machine's build, so a machine
# still on a build from before a rewording reads as off until it
# updates, and nothing here sees that.
# It takes cadence's elsewhere.rs, then mycelium's
# link/membership/held_off.rs, link/at_rest.rs,
# facts/stopped.rs, where a stop's words are read and its `said` is
# kept, and facts.rs, where a machine's record keeps `stopped`.
# runs-still-catches.sh shows it fails each change it guards.
set -euo pipefail

elsewhere=$1
held_off=$2
at_rest=$3
stop=$4
record=$5

line() {
  grep -qxF -- "$2" "$1" || {
    echo "$1 no longer has the line: $2" >&2
    exit 1
  }
}

# The file $1 must hold the line $3 straight after the line $2.
pair() {
  awk -v over="$2" -v under="$3" \
    'before == over && $0 == under { found = 1 } { before = $0 } END { exit !found }' \
    "$1" || {
    echo "$1 no longer has, one after the other, the lines: $2 and $3" >&2
    exit 1
  }
}

line "$elsewhere" \
  'const RUNS_STILL: [&str; 2] = ["(mycelium hold-off)", "its link is let rest"];'
line "$held_off" 'pub const HOLD_OFF: &str = "(mycelium hold-off)";'
line "$at_rest" 'pub const SAID: &str = "its link is let rest";'
line "$stop" '        self.by.ends_with(crate::link::membership::HOLD_OFF)'
line "$stop" '        self.by.ends_with(crate::link::at_rest::SAID)'
line "$stop" '        self.holds_off() || self.rests()'
pair "$stop" '    #[serde(default)]' '    pub said: i64,'
pair "$record" '    #[serde(default, skip_serializing_if = "Option::is_none")]' \
  '    pub stopped: Option<Stopped>,'
