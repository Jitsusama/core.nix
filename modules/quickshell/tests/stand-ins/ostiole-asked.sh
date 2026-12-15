# shellcheck shell=bash
# Stands in for the Ostiole's own program asked to turn a window that runs
# to a cell, for the check that Go To ends in the ostiole used last
# (modules/quickshell/checks/sessions.nix): it ends as the real one says a
# window answered (modules/portal's main.rs), by the cell's name, since the
# case can lay no window of its own. A cell whose name ends SHOWN is
# shown, 0; one that ends NONE had no ostiole answer, or one too slow to, 69; one that ends
# REFUSED was refused, 77; one that ends NEVER is never answered, the
# program still waiting when the case is over. Any other ask is asked wrongly, 64: one of
# another process than the ostiole used last, which OSTIOLE_USED_LAST
# names, unless its file says it is on that cell already, as OSTIOLES_ON
# lists them («PID CELL», a comma between), one with other words, or one
# for a cell Go To should have asked nothing of.
#
# usage: ostiole --to PID ADDRESS
if [ "$#" -ne 3 ] || [ "$1" != --to ]; then
  exit 64
fi
case ",${OSTIOLES_ON:-}," in
*",$2 $3,"*) ;;
*) [ "$2" = "${OSTIOLE_USED_LAST:?}" ] || exit 64 ;;
esac
case "$3" in
*SHOWN) exit 0 ;;
*NONE) exit 69 ;;
*REFUSED) exit 77 ;;
# It stays, so only the shell's own patience ends the ask.
*NEVER) exec sleep infinity ;;
*) exit 64 ;;
esac
