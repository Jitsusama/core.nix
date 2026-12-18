# shellcheck shell=bash # The check runs it with bash.
# Runs own-subvolumes.sh, the script named first, as a folder's waiter,
# which needs no Btrfs, with the stand-in named second for systemctl,
# and holds it to which writers named it counts as running and what it
# counts under: every writer that goes on running is said in one line,
# for whoever stops them to read, and never waited out; one only
# starting, stopping or mid-run is given thirty looks a second apart to
# end, or half a minute by the clock where looks are slow, the wait said
# once as it begins, and is said as running only if it hasn't; one
# standing with no process, or ended and waiting to be started again,
# isn't running; a look the manager doesn't answer is taken again the
# same way, its reason said once, and is a doubt, not a writer stopped,
# if none is answered; writers that come to run while it waits are said
# as they change; and what a move counted under other writers than it's told now, or under none as
# it once counted, is forgotten, so it tries again. It runs the script
# with errexit set, as its package does. That a move waits out a writer
# mid-run, holds one a timer fires and goes through, and takes a process
# left in a standing unit's group as running, is the VM test's to show
# (tests/vm/disks/subvolumes.nix).
set -euo pipefail
shopt -s nullglob

script=$1
standin=$2
work=$(mktemp -d)
work=$(realpath -- "$work")
cd "$work"

fail() {
  echo "✕ $1" >&2
  exit 1
}

# The stand-in is systemctl, and a sleep is where the writers change:
# the waiter looks, sleeps and looks again. Each sleep is written down
# by its seconds; after a second's sleep the writers stand as the file
# `soon` holds, where there is one, and the manager answers again; after
# the thirtieth such they've stopped, where there is a file `last`;
# after a half minute's the manager answers too, and they stand as the
# file `later` holds, or have stopped where there is none.
mkdir -p bin run folder
printf '%s\n' "#!$BASH" "exec '$BASH' '$standin' \"\$@\"" >bin/systemctl
printf '%s\n' "#!$BASH" "echo \"\$1\" >>'$work/slept'" \
  "case \$1 in" \
  "1)" \
  "  if [ -e '$work/soon' ]; then" \
  "    mv -- '$work/soon' '$work/stand'" \
  "    rm -f -- '$work/silent'" \
  "  fi" \
  "  if [ -e '$work/last' ] && [ \"\$(grep -c . '$work/slept')\" = 30 ]; then" \
  "    : >'$work/stand'" \
  "    rm -f -- '$work/last'" \
  "  fi" \
  "  ;;" \
  "*)" \
  "  mv -- '$work/later' '$work/stand' 2>/dev/null || : >'$work/stand'" \
  "  rm -f -- '$work/silent'" \
  "  ;;" \
  "esac" >bin/sleep
chmod +x bin/systemctl bin/sleep

# Runs the folder's waiter with the writers given, each a unit, keeping
# what it said, how it ended, the sleeps it took and which units it
# asked to start again. What earlier runs counted is cleared first,
# unless `counting` is set, and the waiter's shell reads the file `slow`
# names as it starts, where it names one.
counts="$work/run/own-subvolumes"
counting='' slow=''
said='' status=0 started='' slept=''
waits() {
  local -a named=()
  local unit
  for unit in "$@"; do
    named+=(--writer "$unit")
  done
  [ -n "$counting" ] || rm -rf -- "$counts"
  status=0
  : >asked
  : >slept
  said=$(PATH="$work/bin:$PATH" XDG_RUNTIME_DIR="$work/run" WRITERS_STAND="$work/stand" \
    WRITERS_ASKED="$work/asked" WRITERS_SILENT="$work/silent" BASH_ENV="$slow" \
    bash -e "$script" "${named[@]}" \
    --waiter waits.service --after-quit move.service "$work/folder" 2>&1) || status=$?
  started=$(<asked)
  slept=$(<slept)
  [ "$status" = 0 ] || fail "a waiter ended $status: $said"
}

# The count the waiter keeps of its starts, into `kept` and `count`.
kept=() count=''
counted() {
  kept=("$counts"/waits.service.*)
  count=''
  [ "${#kept[@]}" != 1 ] || count=$(<"${kept[0]}")
}

# Two daemons go on running beside a round mid-run and a unit standing
# with no process: both daemons are said, in one line, and nothing else,
# and the round isn't given its looks, since the daemons won't end.
all=(node.service daemon.service round.service stands.service idle.service)
printf '%s\n' 'node.service active running' 'daemon.service active running' \
  'round.service activating start' 'stands.service active exited' >stand
waits "${all[@]}"
[[ $said == *"node.service and daemon.service are running, so this waits"* ]] ||
  fail "it didn't say both writers that go on running, in one line: $said"
[[ $said != *round.service* && $said != *stands.service* && $said != *idle.service* ]] ||
  fail "it said a writer that doesn't go on running beside those that do: $said"
[ "$slept" = 30 ] || fail "it waited out a round beside writers that go on: ${slept//$'\n'/ }"
[[ $said != *"mid-run to end"* ]] || fail "it said it waits for a round it doesn't wait for: $said"
[ "$started" = move.service ] || fail "it didn't start the move once they stopped: $said"

# A writer stopped by hand may be started again by its socket, and
# another may come to run: what runs is said again as it changes, so the
# last such line is what there is to stop, and not said again unchanged.
echo 'node.service active running' >stand
echo 'daemon.service active running' >later
waits "${all[@]}"
[[ $said == *"node.service is running, so this waits"* ]] ||
  fail "it didn't say the writer that ran at first: $said"
[[ $said == *"daemon.service is running now, so this goes on waiting"* ]] ||
  fail "it didn't say the writer that came to run as it waited: $said"
[ "$slept" = $'30\n30' ] || fail "it didn't wait on for the second writer: ${slept//$'\n'/ }"
echo 'node.service active running' >stand
echo 'node.service active running' >later
waits "${all[@]}"
[[ $said != *"running now"* ]] || fail "it said the same writer a second time: $said"

# Three are said as a list.
printf '%s\n' 'node.service active running' 'daemon.service active running' \
  'idle.service active running' >stand
waits "${all[@]}"
[[ $said == *"node.service, daemon.service and idle.service are running, so"* ]] ||
  fail "it didn't say three writers running as a list: $said"

# A round mid-run alone that ends at the next look is waited for and not
# said, as is a unit stopping.
for passing in 'activating start' 'deactivating stop' 'reloading reload'; do
  echo "round.service $passing" >stand
  : >soon
  waits "${all[@]}"
  [ "$slept" = 1 ] || fail "it didn't look again a second on for a writer $passing: $slept"
  [[ $said == *"half a minute for what is mid-run to end: round.service"* ]] ||
    fail "it didn't say which writer mid-run it waits for: $said"
  [[ $said != *"is running"* ]] || fail "it said a writer that ended as it waited: $said"
  [ "$started" = move.service ] || fail "it didn't start the move once that ended: $said"
done

# One that hasn't ended in thirty looks is said, and waited for as a
# writer that goes on running is.
echo 'round.service activating start' >stand
waits "${all[@]}"
looks=$(printf '1\n%.0s' {1..30})
[ "$slept" = "$looks"$'\n30' ] ||
  fail "it didn't give a writer mid-run thirty looks a second apart: ${slept//$'\n'/ }"
[[ $said == *"round.service is running, so this waits"* ]] ||
  fail "it didn't say a writer still mid-run after its looks: $said"
[[ ${said#*mid-run to end} != *"mid-run to end"* ]] ||
  fail "it said that it waits for a writer mid-run at more than one look: $said"
[ "$started" = move.service ] || fail "it didn't start the move once that ended: $said"

# One that ends during the thirtieth second is found ended by a last
# look, and not said from the look before it.
echo 'round.service activating start' >stand
: >last
waits "${all[@]}"
[ "$slept" = "$looks" ] ||
  fail "it didn't look once more after its thirtieth second: ${slept//$'\n'/ }"
[[ $said != *"is running"* ]] || fail "it said a writer that ended in its last second: $said"

# Where each look takes ten seconds, the half minute ends by the clock:
# a sleep that is the waiter's own shell's, read as that shell starts,
# so it can move that shell's clock on, stands in for the slow looks.
printf '%s\n' "sleep() {" "  SECONDS=\$((SECONDS + 10))" "  command sleep \"\$@\"" "}" >slow
echo 'round.service activating start' >stand
slow="$work/slow"
waits "${all[@]}"
slow=''
[ "$slept" = $'1\n1\n1\n30' ] ||
  fail "it waited past half a minute by the clock for a writer mid-run: ${slept//$'\n'/ }"

# A unit standing with no process can't write, and one that ended and
# waits to be started again has none either, so nothing waits for them.
printf '%s\n' 'stands.service active exited' 'daemon.service activating auto-restart' \
  'idle.service activating auto-restart-queued' >stand
waits "${all[@]}"
[[ $said != *"is running"* ]] || fail "it waited for a unit with no process: $said"
[ -z "$slept" ] || fail "it slept on a unit with no process: ${slept//$'\n'/ }"
[ "$started" = move.service ] || fail "it didn't start the move past such units: $said"

# A manager that doesn't answer has said nothing of the writers, so it's
# asked again as a writer mid-run is looked at again, and the move isn't
# started until it answers. Why it didn't is said once, not each look.
: >stand
: >silent
waits "${all[@]}"
[[ $said == *"a writer may be running, as the account's manager doesn't say"* ]] ||
  fail "it took a look the manager didn't answer for no writer running: $said"
[ "$slept" = "$looks"$'\n30' ] ||
  fail "it didn't ask a manager that doesn't answer thirty times more: ${slept//$'\n'/ }"
[[ $said == *"no manager answers"* && ${said#*no manager answers} != *"no manager answers"* ]] ||
  fail "it didn't say once why the manager didn't answer: $said"
[ "$started" = move.service ] || fail "it didn't start the move once the manager answered: $said"

# One that answers a second on has only been busy, and nothing is said
# of a writer.
: >stand
: >silent
: >soon
waits "${all[@]}"
[ "$slept" = 1 ] || fail "it didn't ask a busy manager again a second on: ${slept//$'\n'/ }"
[[ $said != *"may be running"* ]] || fail "it doubted a manager that answered: $said"
[ "$started" = move.service ] || fail "it didn't start the move once the manager answered: $said"

# What was counted before the writers were kept apart, three starts of
# the move with nothing held, and three copies, would have this one
# start no move. It is forgotten, with what was counted under other
# writers, and the count begins at one under the writers told now.
: >stand
counting=yes
rm -rf -- "$counts"
mkdir -p "$counts"
echo 3 >"$counts/waits.service.idle"
echo 3 >"$counts/waits.service.copies"
: >"$counts/waits.service.waits"
echo 3 >"$counts/other.service.idle"
waits node.service
[ "$started" = move.service ] ||
  fail "a count kept before its writers were told held this move back: $said"
[ ! -e "$counts/waits.service.idle" ] && [ ! -e "$counts/waits.service.copies" ] &&
  [ ! -e "$counts/waits.service.waits" ] || fail "what was counted under no writers stands"
other=$(<"$counts/other.service.idle")
[ "$other" = 3 ] || fail "another folder's count went"
counted
[ "$count" = 1 ] || fail "the count didn't begin at one under the writers told: ${kept[*]}"
one=${kept[0]}

# The same writers count on, and after three such starts the move waits.
waits node.service
waits node.service
counted
[ "${kept[*]}" = "$one" ] && [ "$count" = 3 ] ||
  fail "the same writers didn't count on: ${kept[*]} holds $count"
waits node.service
[ -z "$started" ] || fail "a fourth start with nothing held started the move: $said"
[[ $said == *"3 times in a row with nothing held a minute"* ]] ||
  fail "it didn't say why it starts the move no more: $said"

# Told one writer more, it counts anew, and the old count is gone.
waits node.service daemon.service
[ "$started" = move.service ] ||
  fail "a move told another writer was held by the count of the old ones: $said"
[ ! -e "$one" ] || fail "the count under the old writers stands"
counted
[ "$count" = 1 ] || fail "the count didn't begin at one under the new writers: ${kept[*]}"

echo "the writers named are counted as they stand, and a count begins anew with them"
