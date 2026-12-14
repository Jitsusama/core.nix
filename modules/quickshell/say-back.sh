# shellcheck shell=bash
# What a press on the launcher's Marked Away row runs
# (pieces/MarkedAway.qml): `say-back DOOR` marks someone at the keys and
# then becomes DOOR, the harness's word that Joel is back at this machine
# (scripts/pi-here.ts in its install), run by node as `DOOR back`. The
# door marks nothing unless the desktop's mark of someone at the keys was
# written inside its last ten minutes, and that mark is written only as a
# key or a touch comes after a second without one (../swayidle/away.sh),
# so hands that never rested a second in ten minutes left it stale, and
# the press would have been refused for nobody being there. The press is
# a key or a click, so it writes the mark first. What the door says and
# exits with are passed on as they are.
#
# `say-back DOOR --marked MILLISECONDS` is what his keys back in use
# run, with no press, the launcher saying the press's own words and
# those two after them: the door is asked as `DOOR back --marked
# MILLISECONDS`, the time of the mark the launcher read his keys over,
# and takes no mark off that was said since. Asked bare, a mark said as
# he left, a moment before the node told the launcher of it, came off
# by keys that were back before it (a council, 2026-12-14). A door from
# before it took a time ends 2, asked wrongly as it sees it, and is
# then asked bare as a press asks it, its line of that never passed on:
# his keys still say him back on a machine whose harness is older, with
# the guard it never had, and this says so on stderr under its own
# name, for the launcher's journal (pieces/AwayKeys.js's BARE). It is
# known by its line of that (`older` below), since a door that takes a
# time may end 2 for a cause of its own, and asked bare then it took
# the mark off unweighed (a reader of this, 2026-12-14). The time is
# held to the door's own shape here, so a door that takes one doesn't
# end 2 over it. A signal that ends the door ends this by the same
# one, as it does a press, which is the door: the launcher tells a
# signal's end from an exit.
#
# `say-back --there DOOR` says only whether the door is there to run, by
# its exit and in no words, since the launcher asks it each minute a mark
# stands with none: a press that could do nothing is never offered.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
say-back  say he's back here, as a press at the desk

  Marks someone at the keys, then asks the harness's
  door, whose line and exit are passed on as they are.

EXAMPLES
  say-back DOOR           mark the desk, then ask DOOR
  say-back --there DOOR   only say whether DOOR is there
  say-back DOOR --marked 1797139536000
                          ask DOOR over the mark said then

EXIT
  0   marked back, or with --there DOOR is there
  1   with --there, DOOR isn't there
  2   the door was asked wrongly
  20  not marked, as stderr says
  21  a cloud machine, which keeps no mark
  22  with --marked, a mark said since stands
  23  nobody is at the keys, as stderr says
  64  asked wrongly
  69  DOOR isn't there, as stderr says
  An older door ends 1 for 20 and 3 for 21, and
  node itself ends 1 or 9 where it couldn't run DOOR.
  A signal that ends the door ends say-back too.
  A door that takes no --marked is asked without it,
  which stderr says.
EOF
  exit 0
  ;;
*) ;;
esac

wrongly() {
  printf '%s\n' "say-back takes the door's path, with only --there before it or --marked and" \
    "a whole count of milliseconds since 1970 after it, thirteen to fifteen digits" \
    "that don't open with 0" \
    "  try  say-back --help" >&2
  exit 64
}

looks=false
marked=
if [ "${1:-}" = --there ]; then
  looks=true
  shift
fi
if [ "$#" -eq 3 ] && [ "$2" = --marked ] && [ "$looks" = false ]; then
  # The door's own shape for a time: digits alone, thirteen to fifteen
  # of them. Fewer is a count of seconds, or a time in 1970, which the
  # door ends 2 over: ours asked wrongly, so it is said here as that.
  # So is one that opens with 0, which the door takes and reads as a
  # time before 2001 that every leave is newer than: no mark was said
  # then, and the door would refuse his keys for that coming back.
  case "$3" in
  *[!0-9]* | 0*) wrongly ;;
  *) ;;
  esac
  if [ "${#3}" -lt 13 ] || [ "${#3}" -gt 15 ]; then
    wrongly
  fi
  marked=$3
elif [ "$#" -ne 1 ]; then
  wrongly
fi
if [ -z "$1" ]; then
  wrongly
fi
door=$1

if ! [ -f "$door" ]; then
  if [ "$looks" = false ]; then
    # It ends as an action whose command this machine doesn't have
    # does (docs/commands.md: 69), the door being what it becomes. The
    # launcher says that as a press that marked nothing and said why,
    # and offers none again until it finds the door: 1 is what node ends
    # with where a door never ran, read as a fault of ours
    # (pieces/AwayMark.js). The launcher knows this end by the words
    # the line opens with, "say-back: this machine's pi has no door",
    # since the line below about the mark bears the same name:
    # tests/say-back-marks-first.sh puts this line to the launcher's
    # pattern, so a change to either alone fails there.
    echo "say-back: this machine's pi has no door for a press yet ($door isn't there):" \
      "tell a session on this machine you're back" >&2
    exit 69
  fi
  exit 1
fi
if [ "$looks" = true ]; then
  exit 0
fi

# Told of no runtime folder there is no mark to write, and the door says
# so itself. A mark that can't be written stops nothing: one a key wrote
# may stand fresh all the same, and the door's own line follows this one.
mark=${XDG_RUNTIME_DIR:-}/someone-at-the-machine
if [ -n "${XDG_RUNTIME_DIR:-}" ] && ! touch "$mark" 2> /dev/null; then
  echo "say-back: couldn't mark someone at the keys ($mark)," \
    "so the door may say nobody is there" >&2
fi
asks=(node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$door" back)
if [ -z "$marked" ]; then
  exec "${asks[@]}"
fi
# What the door says on stderr is kept until its exit and that line
# tell whether it is a door that takes a time, and passed on then;
# stdout passes as it comes.
#
# A door a signal ended reads here as 128 and the signal's number, and
# passed on as that exit the launcher read no signal in it, where a
# press, which becomes the door, tells it one (a council, 2026-12-14).
# This ends itself by the same signal, and by the exit where the
# signal is one it doesn't die of. A number that names a signal that
# stops is no signal's end, since a stop ends nothing: it is the
# door's own exit and passes on, where this sent itself that signal
# and stopped, the launcher's ask never coming back (HBZALA,
# 2026-12-14). Stopped itself while the door runs,
# it leaves the door to end, which it does in a moment, waiting on
# nothing; the launcher stops no ask.
#
# `older` is the line the harness's door said of anything after `back`
# while it took nothing there (lib/internal/away/desk-word.ts in the
# harness, until its 9b8efe57), whole and under the door's name, which
# tests/say-back-marks-first.sh stands its older door in by. It is
# looked for as one line of what the door left, since node may say a
# line of its own above it. Found anywhere in a line, a door that takes
# a time and says of one it won't take a sentence built on those words
# was asked bare (a council, 2026-12-14). A 2 said otherwise is the
# door's own and passes on as it is.
older="pi-here: back takes nothing after it: run \`pi-here back\`"
ended=0
{ said=$("${asks[@]}" --marked "$marked" 2>&1 >&3 3>&-); } 3>&1 || ended=$?
bare=false
if [ "$ended" -eq 2 ]; then
  while IFS= read -r one; do
    if [ "$one" = "$older" ]; then
      bare=true
    fi
  done <<< "$said"
fi
if [ "$bare" = true ]; then
  echo "say-back: this door takes no mark's time, so it is asked as a press asks" >&2
  exec "${asks[@]}"
fi
if [ -n "$said" ]; then
  printf '%s\n' "$said" >&2
fi
if [ "$ended" -gt 128 ]; then
  case "$(kill -l "$((ended - 128))" 2> /dev/null)" in
  STOP | TSTP | TTIN | TTOU | '') ;;
  *) kill -s "$((ended - 128))" "$$" 2> /dev/null || true ;;
  esac
fi
exit "$ended"
