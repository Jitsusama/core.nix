# shellcheck shell=bash
# Checks what watcher-ended makes of the mark that someone is at the
# machine: it stays as it was, up or down, where the watcher ended cleanly,
# as at a switch; and is put up where the watcher ended any other way, or
# nothing says how, since a watcher that died saw no key or touch and can't
# say Joel is away, and then it says how the watcher ended, on standard
# error for the account's journal to keep. It asks systemd nothing, which the stand-in for
# systemctl holds it to: a session being stopped still reads as running
# while its units stop, so the mark goes with the session by a unit of its
# own (home.nix).
# usage: watcher-ended-test.sh <watcher-ended.sh> <a folder for the stand-ins>
set -euo pipefail

script=$1
stand_ins=$2
said=$stand_ins/said
told=$stand_ins/told
mark=$stand_ins/someone-at-the-machine
mkdir -p "$stand_ins/bin"
export STAND_IN_SAID=$said

fails() {
  echo "watcher-ended $1" >&2
  exit 1
}

cat > "$stand_ins/bin/systemctl" << 'EOF'
echo "systemctl $*" >> "$STAND_IN_SAID"
EOF
sed -i "1i #!$BASH" "$stand_ins/bin/systemctl"
chmod +x "$stand_ins/bin/systemctl"
# The unit runs the script with coreutils alone to find its programs in
# (home.nix), so here it finds those and the stand-ins and nothing more:
# one that came to reach for another program would pass on a build's
# whole PATH and find nothing on the machine.
touch=$(command -v touch)
finds=$stand_ins/bin:${touch%/*}

# Runs the script with the mark up or down before it and the watcher ended
# as systemd names it, or `unsaid` for nothing saying how, and checks the
# mark is then up or down as expected, and that it said how the watcher
# ended only where it put the mark up, in one line and no more: a program
# it couldn't find would say so beside it and the script carry on.
expect() {
  local want=$1 before=$2 result=$3
  rm -f "$mark" "$said" "$told"
  [[ $before == down ]] || touch "$mark"
  local status=0
  if [[ $result == unsaid ]]; then
    env -u SERVICE_RESULT PATH="$finds" "$BASH" "$script" "$mark" 2> "$told" || status=$?
  else
    PATH=$finds SERVICE_RESULT=$result "$BASH" "$script" "$mark" 2> "$told" || status=$?
  fi
  local when="with the mark $before and the watcher ended $result"
  [[ $status == 0 ]] || fails "exited $status $when"
  local after=down
  [[ ! -e $mark ]] || after=up
  [[ $after == "$want" ]] || fails "left the mark $after, not $want, $when"
  [[ ! -e $said ]] || fails "asked systemd something $when: $(< "$said")"
  if [[ $result == success ]]; then
    [[ ! -s $told ]] || fails "said something $when: $(< "$told")"
    return
  elif [[ $result == unsaid ]]; then
    grep -q 'nothing saying how' "$told" || fails "didn't say why the mark is up $when"
  else
    grep -q -- "ended as $result" "$told" || fails "didn't say why the mark is up $when"
  fi
  local lines
  lines=$(wc -l < "$told")
  [[ $lines == 1 ]] || fails "said more than why the mark is up $when: $(< "$told")"
}

# A switch restarts the watcher cleanly while the session carries on, and
# a restart is no key or touch: the start once put the mark up, so every
# switch read as Joel at the machine (2026-11-11).
expect down down success
expect up up success

# Every other way systemd says a service ended.
for result in protocol timeout exit-code signal core-dump watchdog start-limit-hit oom-kill \
  resources exec-condition unsaid; do
  expect up down "$result"
  expect up up "$result"
done

# Without the mark's path it does nothing and says so.
rm -f "$mark" "$said" "$told"
status=0
PATH=$finds "$BASH" "$script" 2> "$told" || status=$?
[[ $status != 0 ]] || fails "ran with no mark named"
grep -q 'needs the path of the mark' "$told" || fails "didn't say it needs the mark's path"
[[ ! -e $mark && ! -e $said ]] || fails "did something with no mark named"
