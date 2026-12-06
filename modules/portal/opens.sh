# shellcheck shell=bash
# What the launcher's row for the portal runs, in the terminal the launcher
# opens for it. That terminal closes as its command ends, which would take
# what a portal that failed said of why with it, so a failure holds the
# window until Return and then ends as the portal did. A portal Joel closed
# has nothing to say, and its window goes at once.
# usage: opens.sh PORTAL [CELL...], PORTAL being the portal to run. No
# command of ours: only the desktop entry in home.nix runs it.
set -uo pipefail

"$@" && exit
code=$?
printf '\nReturn closes this window. '
# A terminal closed under it reads nothing, and that ends it as well.
read -r _ || true
exit "$code"
