# shellcheck shell=bash
# What becomes of the mark that someone is at the machine once swayidle-away
# has ended, which its unit runs after it with the mark's path. The mark
# goes with the session, since a session ended has nobody. A switch restarts
# swayidle-away while the session carries on, and a restart is no key or
# touch, so then the mark stays as it was.
# usage: watcher-ended.sh <the mark>
mark=${1:?watcher-ended needs the path of the mark}

if ! systemctl --user is-active --quiet graphical-session.target; then
  rm -f "$mark"
fi
