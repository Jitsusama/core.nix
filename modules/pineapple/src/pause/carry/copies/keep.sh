#!/bin/sh
# What a machine runs to hold a stop another machine's reader heard:
# the stop's record written whole beside the machine's stops and
# renamed into place, so its guard never reads half of one. pineapple
# sends it after the assignments it writes for each run (copies.rs,
# `script`):
#
#   begun   the line that says the script began
#   name    the stop's name, as a file's
#   place   a dot and the realm the run is asked in, as a file's name
#           takes it; nothing where no realm is named
#   record  the stop as it stands here, naming in carried_from the
#           machine whose reader heard it
#
# It needs sh, mkdir, mv and rm; a sync it uses where there is one,
# found on its path as they are and trusted no more.
set -e
echo "${begun:?}" >&2
d="${XDG_STATE_HOME:-$HOME/.local/state}/pineapple/stops"
mkdir -p "$d"
# The record is written under a name of the run's own, since a machine
# two realms list is run this in each at once and keeps one folder:
# each run then puts a whole record in place, where two sharing a name
# would have one rename the other's half and the other fail. The name
# holds the realm, which the two differ by, ahead of the shell's
# number, which runs fenced apart may share and which alone parts a
# run sent again from one still going.
t="$d/${name?}.new${place?}.$$"
# What a run that fails wrote is taken away as it ends, as is that of
# one told to stop or hung up on, which says so, where it is read
# still, once the command it waits on ends. One killed outright leaves
# what it wrote, which nothing reads as a stop.
trap 'rm -f "$t"' EXIT
trap 'trap "" PIPE; echo "pineapple: stopped by a signal" >&2; exit 1' HUP PIPE TERM
printf '%s\n' "${record:?}" >"$t"
mv "$t" "$d/$name.json"
trap - EXIT
# The record and its folder are synced behind the script, as stop.sh
# syncs its own, for its reasons and within its limits: waited for by
# nothing, and the copy kept all the same, unsaid, where there is no
# sync or it fails.
sync "$d/$name.json" "$d" >/dev/null 2>&1 </dev/null &
