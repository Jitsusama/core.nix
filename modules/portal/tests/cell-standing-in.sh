# shellcheck shell=bash
# A cell standing in for a session, for a check that opens the portal in a
# real terminal: talk long enough to scroll back through, a question and
# a tool's work boxed as pi boxes them, an answer, what landed and what it
# waits on, then a prompt and a status line laid out as pi's are,
# with the cursor left on the prompt. It stays until it's ended.
set -euo pipefail

# What pi asks of its terminal: keys told apart, each key's release and its
# other spellings, and a paste in brackets. Of these the portal asks its own
# terminal for each key's release because its cell did; keys told apart and a
# paste in brackets it asks for always, and other spellings never. So kitty
# reports to the portal what it does under a session of his.
printf '\e[>7u\e[?2004h'

muted=$'\e[2m'
strong=$'\e[1m'
plain=$'\e[0m'

# More lines than any window has rows, twice over, so a line midway is
# one the view can be put on first, last or between.
for line in $(seq 200); do
  printf '%s  %2d%s  the gate reads the room and says what it found, line %d\n' \
    "$muted" "$line" "$plain" "$line"
done
# What it was told and what its tool did, each on a ground of its own
# from edge to edge as pi boxes them, a blank row between: the portal's
# outline folds the two into one row, between what's on the plain ground
# over them and the answer under them.
told=$'\e[48;5;236m'
did=$'\e[48;5;22m'
printf '\n%s Does the gate run on a room yet?\e[K%s\n\n' "$told" "$plain"
printf '%s $ gate --on room-7\e[K%s\n' "$did" "$plain"
printf '%s built the sandbox, ran 12 checks: all passed\e[K%s\n' "$did" "$plain"
printf '\n%sThe gate runs on a room now.%s It builds the sandbox it will be judged in,\n' \
  "$strong" "$plain"
printf 'runs the change'\''s own checks there, and says what each found.\n\n'
printf '%slanded%s    the mirror builds\n' "$muted" "$plain"
printf '%snow%s       the gate, on a room\n' "$muted" "$plain"
printf '%swaits on%s  rooms link to rooms\n\n' "$muted" "$plain"
printf '> \n'
# From the row's first square, as pi's own starts: the portal's line is
# pictured under it, and a square between the two would hide whether they
# line up.
printf '%s~/src/core.nix  opus  41%%  38 cents%s' "$muted" "$plain"
# Up a line and to the third column: after the prompt.
printf '\e[1A\e[3G'
exec sleep infinity
