# shellcheck shell=bash
# Holds the judging of still-windows-draw-nothing-as-animations-start-on-niri.sh
# to a log its case wrote on a loaded builder (still-windows-left-alone.txt,
# 9 Dec 2026, each window's address and flags taken out of Qt's lines and
# nothing else). In its sixth start niri stopped showing the two moving
# windows, Qt found the still one alone shown, stopped its system timer and
# asked that window for an update to carry the animations on: no frame the
# patch ends, and the judging once failed the case for it. The log is judged
# twice, as written, which must pass, and with that stop of the timer taken
# out, which leaves the still window asked under the timer its start ran
# with and must fail naming the sixth start, so the judging can't pass the
# first by reading less.
# usage: still-windows-judged.sh <the judging script> <the kept log>
set -euo pipefail

judging=$1
kept=$2

if ! bash "$judging" --judged "$kept" > as-written.txt 2>&1; then
  echo "The log Qt wrote with one window left shown inside a start was judged" \
    "a frame showing nothing new:" >&2
  grep -v 'qt\.scenegraph\.renderloop\|^- \|^update \|^exposure\|^handle' as-written.txt >&2
  exit 1
fi
if ! grep -q 'for no update on the patched branch over 10 starts' as-written.txt; then
  echo "The log as written passed without the judging saying it read ten starts:" >&2
  cat as-written.txt >&2
  exit 1
fi

alone='Stopping system (not vsync-based) animation timer (exposedWindows=1 '
if ! grep -qF -- "$alone" "$kept"; then
  echo "The kept log holds no stop of Qt's timer with one window shown," \
    "so nothing can be taken out of it." >&2
  exit 1
fi
grep -vF -- "$alone" "$kept" > timer-kept.log
if bash "$judging" --judged timer-kept.log > timer-kept.txt 2>&1; then
  echo "With the stop of Qt's timer taken out, the still window was asked for an" \
    "update under the timer its start ran with, and the judging passed it:" >&2
  cat timer-kept.txt >&2
  exit 1
fi
if ! grep -q 'asked the still window for an update in starts 6,' timer-kept.txt; then
  echo "With the stop of Qt's timer taken out, the judging failed for something" \
    "else than the still window's update in the sixth start:" >&2
  grep -v 'qt\.scenegraph\.renderloop\|^- \|^update \|^exposure\|^handle' timer-kept.txt >&2
  exit 1
fi
echo "The judging passed the log as written and failed it with the timer's stop taken out."
