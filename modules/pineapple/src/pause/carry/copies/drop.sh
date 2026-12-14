#!/bin/sh
# What a machine runs to drop the copy of a stop it was given: only a
# copy that names where it was carried from, never a stop of its own
# reader's. pineapple sends it after the assignments it writes for
# each run (copies.rs, `taken_away`):
#
#   begun  the line that says the script began
#   name   the stop's name, as a file's
#
# It needs sh, grep and rm; a sync it uses where there is one, found
# on its path as they are and trusted no more.
set -e
echo "${begun:?}" >&2
d="${XDG_STATE_HOME:-$HOME/.local/state}/pineapple/stops"
f="$d/${name?}.json"
if grep -q '"carried_from"' "$f" 2>/dev/null; then
	rm -f "$f"
fi
# The folder is synced behind the script, as keep.sh syncs what it
# writes and within the same limits: a copy a power loss put back
# would stand here with nothing left where it came from to take it
# away, what each machine holds being forgotten there once its end
# lands. It is synced whether or not this run dropped the copy, so an
# end sent again, after a run cut off between its drop and its sync,
# still asks for the drop to be kept.
sync "$d" >/dev/null 2>&1 </dev/null &
