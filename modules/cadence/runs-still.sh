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
# two alone. So is the key cadence reads when a stop was last said
# by, on both sides: renamed in mycelium, every stop would read as
# saying no time and stand over every link that carried its machine
# after, as before the measure read it, with nothing saying so. This
# holds one tree's two sides to each other. The words
# of a hold-off are written by the far machine's build, so a machine
# still on a build from before a rewording reads as off until it
# updates, and nothing here sees that.
# It takes cadence's elsewhere.rs, then mycelium's
# link/membership/held_off.rs, link/at_rest.rs and
# facts/stopped.rs.
# runs-still-catches.sh shows it fails each change it guards.
set -euo pipefail

elsewhere=$1
held_off=$2
at_rest=$3
facts=$4

line() {
  grep -qxF -- "$2" "$1" || {
    echo "$1 no longer has the line: $2" >&2
    exit 1
  }
}

line "$elsewhere" \
  'const RUNS_STILL: [&str; 2] = ["(mycelium hold-off)", "its link is let rest"];'
line "$held_off" 'pub const HOLD_OFF: &str = "(mycelium hold-off)";'
line "$at_rest" 'pub const SAID: &str = "its link is let rest";'
line "$facts" '        self.by.ends_with(crate::link::membership::HOLD_OFF)'
line "$facts" '        self.by.ends_with(crate::link::at_rest::SAID)'
line "$facts" '        self.holds_off() || self.rests()'
line "$elsewhere" \
  '                    stop_said: m["stopped"]["said"].as_i64().filter(|said| *said > 0),'
line "$facts" '    pub said: i64,'
