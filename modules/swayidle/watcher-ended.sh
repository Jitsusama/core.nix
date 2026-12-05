# shellcheck shell=bash
# What becomes of the mark that someone is at the machine once swayidle-away
# has ended, which its unit runs after it with the mark's path. A switch
# restarts swayidle-away while the session carries on, and a restart is no
# key or touch, so after a clean end the mark stays as it was, which the
# unit ending it by SIGHUP leaves swayidle no chance to change. After any
# other end, as systemd says it in SERVICE_RESULT, the mark is put up: a
# watcher that died saw no key or touch from then on and can't say Joel is
# away, so he counts as there until the next watcher sees two minutes
# without one. It says so, since a mark up with nobody there holds back
# everything that waits for Joel to be away: the account's journal keeps
# the line, under no unit where its writer had gone before journald asked
# whose it was, so `journalctl --user --grep 'swayidle-away ended'` finds
# it where the unit's own journal may not. One run with nothing saying how
# the watcher ended takes it as dead too. systemd calls an end clean when
# the watcher left by itself with no error as well; the next watcher,
# started two seconds later, marks Joel at his next key.
#
# It asks systemd nothing. It once asked whether the session carried on,
# to take the mark down with a session that ended, but a session being
# stopped reads as running until its units have stopped, this one among
# them. The mark goes with the session by a unit of its own (home.nix).
# usage: watcher-ended.sh <the mark>
mark=${1:?watcher-ended needs the path of the mark}

if [[ ${SERVICE_RESULT-} != success ]]; then
  how=${SERVICE_RESULT:+ended as $SERVICE_RESULT}
  echo "swayidle-away ${how:-ended with nothing saying how}, so Joel counts as at the" \
    "machine until a watcher sees two minutes without a key or touch" >&2
  touch "$mark"
fi
