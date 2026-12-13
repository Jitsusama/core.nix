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

EXIT
  0   marked back, or with --there DOOR is there
  1   with --there, DOOR isn't there
  2   the door was asked wrongly
  20  not marked, as stderr says
  21  a cloud machine, which keeps no mark
  64  asked wrongly
  69  DOOR isn't there, as stderr says
  An older door ends 1 for 20 and 3 for 21, and
  node itself ends 1 or 9 where it couldn't run DOOR.
EOF
  exit 0
  ;;
*) ;;
esac

looks=false
if [ "${1:-}" = --there ]; then
  looks=true
  shift
fi
if [ "$#" -ne 1 ] || [ -z "$1" ]; then
  printf '%s\n' "say-back needs the door's path and nothing else" \
    "  try  say-back --help" >&2
  exit 64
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
exec node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$door" back
