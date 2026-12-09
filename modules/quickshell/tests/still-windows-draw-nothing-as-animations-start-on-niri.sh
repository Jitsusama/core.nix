# shellcheck shell=bash
# Starts a shell of three windows (still-windows-draw-nothing-as-animations-start.qml,
# as the shell's root), one still and two whose squares start moving ten
# times, one by a NumberAnimation and one by an XAnimator, through Qt's
# threaded render loop as the laptop's shell draws. Qt 6.12.0 asks every
# window for a frame as animations start, and while its system timer
# advances them, as with more than one window shown, the still window drew
# a frame showing nothing new each time; the shell's six windows did on the
# laptop (2026-11-20). The case names each window, so Qt's own lines say
# which window each update it asks is for, and this judges their order
# alone: no time, and no count of frames, which niri showing a window
# again adds to whatever a start asked.
# usage: still-windows-draw-nothing-as-animations-start-on-niri.sh <shell folder> <logs>
#    or: still-windows-draw-nothing-as-animations-start-on-niri.sh --judged <log>
# The second judges a log the case wrote before and starts no shell, which
# is how still-windows-judged.sh holds the judging to a log Qt wrote on a
# loaded builder.
set -euo pipefail

shell=$1
logs=$2
# Qt's threaded loop, where the frames were asked, rather than the basic
# one or Qt's software renderer, which draw on the GUI thread.
export QT_QUICK_BACKEND=rhi QSG_RHI_BACKEND=opengl QSG_RENDER_LOOP=threaded QSG_INFO=1
# The loop says when it starts the timer that advances animations, and
# names the window each update it asks is for, which is what's judged.
export QT_LOGGING_RULES=qt.scenegraph.renderloop.debug=true
# The shell runs with no frame callback timeout, as Joel's does, given by
# checks/helpers.nix from its unit: Qt's default takes a window as no
# longer shown once niri's frame callback is 100 ms late, and on a loaded
# builder Qt then found one and two windows shown at a stop and a start
# (21 November).
said=$logs/shell.log
if [ "$shell" = --judged ]; then
  said=$logs
else
  : "${QT_WAYLAND_FRAME_CALLBACK_TIMEOUT:?set by checks/helpers.nix from the shell unit}"
fi
# The case's own lines, and the loop's on starts, stops, its timer, the
# updates it asks and the windows it finds shown, in the order said: what
# a failure is read by, since the log goes with a failed build.
in_order() {
  grep -E -e 'The case |Start [0-9]+ \(|Over [0-9]+ starts' \
    -e 'animationSt(art|opp)ed|animation timer' \
    -e '- update request|update from item|update on window|exposureChanged|handleExposure' \
    "$said" | sed 's/.*qt\.scenegraph\.renderloop: //' >&2 || true
}
ran=0
# A guard against a hang alone: the case waits on nothing but the windows'
# frames, so a run that goes on this long has stopped hearing one.
if [ "$shell" != --judged ]; then
  timeout 180 qs -p "$shell" > "$said" 2>&1 || ran=$?
fi
grep 'drew' "$said" || true
grep 'animation timer' "$said" | sed 's/.*\*\*\* //' | sort | uniq -c || true
if [ "$ran" -eq 124 ]; then
  last=$(grep -E 'The case |Start [0-9]+ \(' "$said" | tail -n 1 || true)
  echo "The case hung: no window drew what its step waited for." \
    "Its last word: ${last:-none}" >&2
  in_order
  exit 1
fi
if [ "$ran" -ne 0 ]; then
  echo "The shell failed (exit $ran):" >&2
  grep -v 'qt.scenegraph.renderloop' "$said" >&2
  exit 1
fi
if [ "$shell" != --judged ] && ! grep -q 'threaded render loop' "$said"; then
  echo "The shell didn't draw through Qt's threaded render loop." >&2
  exit 1
fi

# The patch acts in animationStarted(), which Qt runs only as its driver
# starts again after stopping: where the system timer runs as it starts,
# it asks no window for an update, and where the timer doesn't, it asks
# every window, patched or not. So an update the loop asks of the still
# window is judged by the animationStarted() before it:
# - The patched branch: the timer was running then, or started as the
#   loop's next line on the GUI thread after "- animationStarted()". The
#   loop's other callers that start the timer (animationStopped,
#   handleExposure, handleObscurity, windowDestroyed, polishAndSync) each
#   say a line of their own first, so none passes for it; the one
#   exception, a polish that starts an animation and finds bad vsync,
#   says so first on qt.scenegraph.general, which QSG_INFO turns on, and
#   that line ends it too. Render-thread lines, marked (RT), come between.
# - Asked for nothing of its own: no "update from item", "update on
#   window", exposureChanged() or handleExposure() naming the still window
#   that no update since has answered, which would be its own change or
#   niri showing it again. Qt says "- update request" as it handles the
#   request, after the ask it answers was posted, so an ask of the window's
#   own posted just before a start is answered by a request said after the
#   start's animationStarted(); it lasts until a request answers it or the
#   start stops, rather than ending as the start begins.
# - Still that start's: its animationStopped() ends what it may answer
#   for, since Qt asks its updates while the animations it started run,
#   and a request after the stop and before the next start is no start's.
# - Still under the timer the start ran with: Qt stopping its system timer
#   inside a start, with no animationStopped() before it, is the loop
#   finding one window left shown and handing the animations to that
#   window's own frames, which it asks that window for an update to begin
#   (startOrStopAnimationTimer's "make sure we keep on animating"). On a
#   loaded builder niri stopped showing the two moving windows inside a
#   start, the still one was the one left, and its update was read as the
#   frame the patch ends: one start of ten, 9 Dec 2026, the log kept as
#   still-windows-left-alone.txt. Such a stop ends what the start answers
#   for, as its animationStopped() does.
# An update the still window is asked for on that branch, with nothing of
# its own, is the frame the patch ends, and fails the case. Every start
# must also have the moving window's updates named, and the still
# window's colour change its own, so a Qt that words or names a window
# otherwise fails the case rather than passing it unread.
# Without Qt's timer line with all three windows shown straight after the
# start's "- animationStarted()", a start didn't reach the patched branch
# with all three shown, so at least half of the starts must have it: on a
# loaded builder Qt once found a window not shown at a stop (2026-11-21).
# These lines are Qt 6.12.0's wording, which a Qt bump may change.
counts=$(awk '
  /The case starts its squares moving, start / { inside = 1; started = 0; starts++; next }
  /Over [0-9]+ starts the still window drew/ {
    inside = 0
    counted = $0
    sub(/.*Over /, "", counted)
    sub(/ .*/, "", counted)
  }
  /The case changes the still window.s colour/ { hearing = 1; next }
  hearing && /- update request .*name="still"/ { heard = 1 }
  /- animationStarted\(\)/ {
    started = 1
    branch = timing ? "patched" : "pending"
    next
  }
  /- animationStopped\(\)/ { started = 0; branch = ""; own = 0; next }
  started && /is determined to have broken vsync throttling/ {
    started = 0
    if (branch == "pending") branch = "asks"
  }
  started && /qt\.scenegraph\.renderloop/ && !/\(RT\)/ &&
    !/Starting system \(not vsync-based\) animation timer/ {
    started = 0
    if (branch == "pending") branch = "asks"
  }
  /Starting system \(not vsync-based\) animation timer \(exposedWindows=/ {
    timing = 1
    shown = $0
    sub(/.*exposedWindows=/, "", shown)
    sub(/ .*/, "", shown)
    if (inside) {
      mark = shown (started ? "" : "-other")
      seen[starts] = seen[starts] (seen[starts] == "" ? "" : ",") mark
      if (started && shown == 3) timed[starts] = 1
    }
    if (started) branch = "patched"
    started = 0
  }
  /Stopping system \(not vsync-based\) animation timer/ {
    timing = 0
    if (branch == "patched") branch = "handed"
  }
  /(update from item|update on window|exposureChanged\(\)|handleExposure\(\)).*name="still"/ {
    own = 1
  }
  inside && /- update request .*name="moving"/ { named[starts] = 1 }
  /- update request .*name="still"/ {
    if (own) {
      own = 0
    } else if (inside && branch == "patched") {
      asked = asked (asked == "" ? "" : ",") starts
    }
  }
  END {
    n = 0
    missing = ""
    unnamed = ""
    for (s = 1; s <= starts; s++) {
      if (s in timed) {
        n++
      } else {
        missing = missing (missing == "" ? "" : ",") s "(" (s in seen ? seen[s] : "none") ")"
      }
      if (!(s in named)) unnamed = unnamed (unnamed == "" ? "" : ",") s
    }
    print starts + 0, counted + 0, n, heard + 0, (missing == "" ? "-" : missing),
      (unnamed == "" ? "-" : unnamed), (asked == "" ? "-" : asked)
  }' "$said")
read -r starts counted timed heard missing unnamed asked <<< "$counts"
if [ "$counted" -eq 0 ]; then
  echo "The log holds no 'Over N starts the still window drew' line the script can read." >&2
  exit 1
fi
if [ "$starts" -ne "$counted" ]; then
  echo "The case counted $counted starts but logged 'The case starts its squares moving'" \
    "for $starts, so the log can't say which of Qt's lines came in which start." >&2
  exit 1
fi
if [ "$unnamed" != "-" ] || [ "$heard" -eq 0 ]; then
  echo "Qt's '- update request' lines didn't name the moving window in starts $unnamed," \
    "or the still window after its colour changed (heard: $heard), so they can't say" \
    "which window an update was asked for." >&2
  in_order
  exit 1
fi
echo "Qt started its animation timer with all three windows shown in $timed of $starts starts."
if [ $((timed * 2)) -lt "$starts" ]; then
  echo "That's fewer than half: 'Starting system (not vsync-based) animation timer" \
    "(exposedWindows=3 ...)' never came straight after '- animationStarted()' in" \
    "starts $missing, the windows Qt found shown at that start's timer lines in" \
    "brackets, -other where one came from elsewhere." >&2
  in_order
  exit 1
fi
if [ "$asked" != "-" ]; then
  echo "Qt asked the still window for an update in starts $asked, after an" \
    "animationStarted() with its timer running and nothing of the window's own:" \
    "a frame that shows nothing new." >&2
  in_order
  exit 1
fi
echo "Qt asked the still window for no update on the patched branch over $starts starts."
