# shellcheck shell=bash
# What becomes of the mark that someone is at the machine once swayidle-away
# has ended, which its unit runs after it with the mark's path. The mark
# goes with the session, since a session ended has nobody. A switch restarts
# swayidle-away while the session carries on, and a restart is no key or
# touch, so after a clean end the mark stays as it was. After any other
# end, as systemd says it in SERVICE_RESULT, the mark is put up: a watcher
# that died saw no key or touch from then on and can't say Joel is away, so
# he counts as there until the next watcher sees two minutes without one,
# and for as long as none starts. One run with nothing saying how the
# watcher ended takes it as dead too.
# usage: watcher-ended.sh <the mark>
mark=${1:?watcher-ended needs the path of the mark}

if ! systemctl --user is-active --quiet graphical-session.target; then
  rm -f "$mark"
elif [[ ${SERVICE_RESULT-} != success ]]; then
  touch "$mark"
fi
