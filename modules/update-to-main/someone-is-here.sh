# shellcheck shell=bash
# Whether someone is at the machine, for a switch the follower asked for:
# 0 while someone is, 1 while nobody is. Someone is while an account's
# swayidle mark is up, from a key or touch until two minutes without one
# (../swayidle/home.nix), and after that until the shell says its lock has
# the screens, at five (../quickshell/Lock.qml). Two minutes of reading
# with hands off had read as nobody there, and at 01:28 UTC on 6 December
# a switch restarted the shell and dictation then, perhaps under Joel's
# eyes. A screen something keeps awake never locks, and someone watching
# or listening is there. A machine with neither mark has nobody at it.
#
#   someone-is-here.sh
#
# UPDATE_TO_MAIN_RUNTIME names the folder of the accounts' runtime
# folders, /run/user unless its test says another.
set -euo pipefail

runtime=${UPDATE_TO_MAIN_RUNTIME:-/run/user}
for account in "${runtime}"/*/; do
  if [[ -e ${account}someone-at-the-machine ]]; then
    exit 0
  fi
  # The lock writes its word whole as it takes or lets go of the screens;
  # a file it can't read is someone there, so the switch waits. A word a
  # shell gone left behind holds a switch no longer than the 45 minutes
  # any wait for someone does (nixos.nix).
  if [[ -e ${account}quickshell-locked ]]; then
    word=$(< "${account}quickshell-locked") || exit 0
    if [[ ${word} != locked ]]; then
      exit 0
    fi
  fi
done
exit 1
