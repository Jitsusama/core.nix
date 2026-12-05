# shellcheck shell=bash
# Checks what watcher-ended makes of the mark that someone is at the
# machine, given a stand-in for systemctl that says whether the session
# carries on and writes what it's asked: the mark goes with a session that
# ended, however the watcher did; stays as it was, up or down, where the
# watcher ended cleanly and the session carries on, as at a switch; and is
# put up where the watcher ended any other way, or nothing says how, since
# a watcher that died saw no key or touch and can't say Joel is away.
# usage: watcher-ended-test.sh <watcher-ended.sh> <a folder for the stand-ins>
set -euo pipefail

script=$1
stand_ins=$2
said=$stand_ins/said
mark=$stand_ins/someone-at-the-machine
mkdir -p "$stand_ins/bin"
export STAND_IN_SAID=$said

fails() {
  echo "watcher-ended $1" >&2
  exit 1
}

cat > "$stand_ins/bin/systemctl" << 'EOF'
echo "systemctl $*" >> "$STAND_IN_SAID"
[[ $SESSION == on ]]
EOF
sed -i "1i #!$BASH" "$stand_ins/bin/systemctl"
chmod +x "$stand_ins/bin/systemctl"
export PATH=$stand_ins/bin:$PATH

# Runs the script with the session on or ended, the mark up or down before
# it, and the watcher ended as systemd names it, or `unsaid` for nothing
# saying how, and checks the mark is then up or down as expected.
expect() {
  local want=$1 session=$2 before=$3 result=$4
  rm -f "$mark" "$said"
  [[ $before == down ]] || touch "$mark"
  local status=0
  if [[ $result == unsaid ]]; then
    env -u SERVICE_RESULT SESSION="$session" "$BASH" "$script" "$mark" || status=$?
  else
    SERVICE_RESULT=$result SESSION=$session "$BASH" "$script" "$mark" || status=$?
  fi
  local when="with the session $session, the mark $before and the watcher ended $result"
  [[ $status == 0 ]] || fails "exited $status $when"
  local after=down
  [[ ! -e $mark ]] || after=up
  [[ $after == "$want" ]] || fails "left the mark $after, not $want, $when"
  local asked
  asked=$(< "$said")
  [[ $asked == "systemctl --user is-active --quiet graphical-session.target" ]] ||
    fails "asked after the session another way $when: $asked"
}

# A session ended has nobody, however its watcher went.
expect down ended up success
expect down ended up signal
expect down ended down exit-code

# A switch restarts the watcher cleanly while the session carries on, and
# a restart is no key or touch: the start once put the mark up, so every
# switch read as Joel at the machine (2026-11-11).
expect down on down success
expect up on up success

# Every other way systemd says a service ended.
for result in protocol timeout exit-code signal core-dump watchdog start-limit-hit oom-kill \
  resources unsaid; do
  expect up on down "$result"
  expect up on up "$result"
done

# Without the mark's path it does nothing and says so.
status=0
SESSION=on "$BASH" "$script" 2> "$stand_ins/err" || status=$?
[[ $status != 0 && -s $stand_ins/err ]] || fails "ran with no mark named"
