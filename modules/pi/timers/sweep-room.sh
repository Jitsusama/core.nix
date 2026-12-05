# shellcheck shell=bash
# Waits, before each sweep of ended sessions' work trees, for the
# machine to have room for it, run as the unit's ExecCondition. The sweep
# walks thousands of trees, and on 26 November one run that started while
# the disk was already contended held the whole machine's I/O stalled a
# fifth of its time for half an hour. So it waits while the kernel's
# five-minute averages of memory and I/O stalls are high or under a
# quarter of memory is free, and starts the sweep once they fall back.
# Those averages trail a stall that ends by minutes, so a wait often runs
# most of its length. A wait that runs out skips this run, since a sweep
# started without room on 27 November read 367 MB/s for ten minutes on a
# disk already saturated. A skip must leave the next run its turn: a
# host's own sweep takes over once the last whole sweep ended two hours
# ago, on the host's one thread and with no limits, and two skipped hours
# on 26 November did just that. So past its wait it skips only when the
# stamp, at the next quarter hour, when the timer runs it again, will
# still be young enough for that run to start before the hosts. That
# holds however this run began, by hand, late or after a
# suspend, since it judges by the clock as it ends. It lets the sweep
# start at once when the last sweep's stamp is too old for a wait to end
# before the hosts take over, is dated ahead of the clock, or on a reading
# it can't make. It reads the stamp again on every pass, the last too,
# since a machine that sleeps through a wait wakes with the stamp older
# than the wait counted,
# and sleeps between passes a second at a time by the wall clock, since
# `sleep` doesn't count a suspend, so a pass ends within a second of
# waking, and no longer than its count of seconds if the clock steps
# back. It ends a wait two minutes and one pass short of the hosts' two
# hours, so its last sleep and the sweep's own start to its lock end
# before them. The stall marks, 3.5% and 1.4%, are 70% of the
# 5% and 2% at which an agent's heavy work stops, held over five minutes
# as a start is judged; a quarter free is the jobs door's own room.
# The stalls are read where they cost someone: the unit gives the slices
# Joel's apps, his desktop and the agents run in, and the worst of them
# is judged, not the machine's. The machine's counts the background's
# own waits too, as its weight of 1 and its read cap hold it back: on 4
# December the machine read 18 to 28% stalled, nearly all of it the disk
# guard's and the jobs' slices, while the apps' slice read 0.1%, and 68
# runs since the day before had skipped against 15 that ran. Given
# several folders, it names the slice each figure came from, those not
# there, as a slice nothing has started in yet is, and those whose
# memory or I/O reading can't be made, so a wrong path shows in the
# journal. It judges every reading it could make: one it can't make in
# any folder, free memory's too, is left out of the judging rather than
# letting the sweep start over a stall or a shortage it did read. It
# warns once a run of a folder there without a reading, which is never
# a healthy state, and of free memory it couldn't read, but not of a
# folder not there whose parent is, even every folder, as at a login
# whose catch-up run comes before the slices' first units: the account
# manager's own folder stands while the unit runs, so that is no fault,
# and a renamed slice fails the unit's check. Any other folder not
# there is a wrong path, which it names in full and warns of, given
# alone too: one whose parent isn't there either, one named from the
# working folder or just under the root, whose parents always stand, as
# a list with its prefix left off or unexpanded gives, and an empty one,
# as a stray colon or an empty list gives. A wrong path whose parent
# stands deeper, as a prefix one folder short leaves, still reads as a
# login. On a kernel with no stall readings it so warns every run and judges
# free memory alone. That is
# robustness, not a guard against the account, whose own processes can
# open the gate more cheaply by the stamp, and, given a rest, shut it
# by dating the stamp afresh. A folder may be
# /proc/pressure or a cgroup's, whose files end in .pressure; given
# one, any reading it can't make lets the sweep start, as before.
# Given a REST, it skips a run at once, room or not, while the last
# sweep ended less than that long ago, since a run judges for its whole
# 80 minutes while trees wait, and back to back on 5 December the sweep
# ran at every minute of the day. It rests only while the next quarter
# hour's run, a minute late, will find the stamp young enough to wait
# its whole wait, so the run after a rest reads the machine first; at
# the unit's numbers that ends a timer's rest at about 86 to 101
# minutes, whatever the REST past that, which then bounds only a run
# that starts late in a quarter: a timer's on waking, or held behind a
# sweep by hand until it ended, or the timer's unit started by hand.
# The rest is
# judged after the stamp's early exits, so a stamp missing, unreadable
# or ahead of the clock starts the sweep and never rests it. The rest's
# line names the unit that sweeps past it, pi-sweep-now, whose run
# gives no REST and so judges the room as any run does, rather than
# telling the timer's runs from a run by hand: systemd hands a timer's
# TRIGGER_UNIT on to the next start by hand of the unit it started. The
# timer's unit is ordered after pi-sweep-now, so its run waits for a
# hand's to end and then reads the stamp that run left.
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.

# A condition that ends 1 to 254 skips the run and leaves the unit
# unfailed, so a wait that fails itself, by a command or by bash, lets
# the sweep start rather than skip, as it did when this ran before it.
# Only a skip it chose, and being asked wrongly, end otherwise. Under a
# unit, which systemd marks with INVOCATION_ID, being asked wrongly lets
# the sweep start too, having said so in its journal, since 64 would skip
# every run unheard and only 255, outside docs/commands.md's table,
# fails a condition.
skipping=false
ended() {
  local status=$?
  if [ "$status" -eq 64 ]; then
    [ -z "${INVOCATION_ID:-}" ] || exit 0
    return
  fi
  "$skipping" || exit 0
}
trap ended EXIT

say_help() {
  cat << 'EOF'
pi-sweep-room  wait for room before the tree sweep

  Reads the kernel's memory and I/O stalls in each of
  PRESSURE's folders, apart by colons, and free memory
  every APART seconds, and ends once the machine has
  room. While the last sweep, by its STAMP, ended less
  than REST seconds ago, if given, it skips this run at
  once when the next quarter hour's run, a minute late,
  can still wait its whole WAIT. After WAIT seconds
  without room it skips this run when the next quarter
  hour's can still start before the hosts sweep, and
  else lets the sweep start. It ends at once when the
  last sweep, by its STAMP, ended too long ago to wait,
  and on a reading it can't make where one folder is
  given; given several, it judges the readings it can
  make, naming the folders it can't.
  The sweep's unit runs it before each sweep, with the
  arguments this shows:
    systemctl --user show pi-sweep -p ExecCondition
  and pi-sweep-now, a sweep started by hand, gives it
  no REST; its journal says what it did:
    systemctl --user start --no-block pi-sweep-now
    journalctl --user -u pi-sweep-now

EXAMPLES
  cd ~/.local/state/pi/agentic-harness.pi/work
  pi-sweep-room /proc/pressure /proc/meminfo 900 30 \
    sweep.lock.outside 5400

EXIT
  0   the sweep may start
  1   the sweep skips this run
  64  asked wrongly, but for 0 under a unit
EOF
}

for word in "$@"; do
  case $word in
  -h | --help)
    say_help
    exit 0
    ;;
  *) ;;
  esac
done
if [ "$#" -ne 5 ] && [ "$#" -ne 6 ]; then
  printf '%s\n' "pi-sweep-room takes PRESSURE MEMINFO WAIT APART STAMP [REST]" \
    "  try  pi-sweep-room --help" >&2
  exit 64
fi

# With a colon added, as read takes a last one as an end, not a field,
# so a list ending in one, or an empty one, keeps its empty folder.
IFS=: read -ra folders <<< "$1:"
meminfo=$2
most=$3
apart=$4
stamp=$5
rest=${6-0}
# Only up to nine digits with no leading zero pass, so arithmetic reads
# REST as the decimal `[` does, which takes it whole, and runs no
# command an array's index might hold. WAIT and APART are the unit's to
# give rightly, as a count that isn't one fails in bash and starts it.
case $rest in
'' | *[!0-9]* | 0?* | ??????????*)
  printf '%s\n' "pi-sweep-room takes REST in whole seconds, not $rest" \
    "  try  pi-sweep-room --help" >&2
  exit 64
  ;;
*) ;;
esac

# What keeps full's answers apart, a character no folder's path holds.
between=$'\x1f'

# The kernel's five-minute average of the share of time every task waited
# on `$1`, the worst of the folders given, or nothing when no folder
# given has a reading that is a number; then the folder it came from,
# the folders not there whose parent is, the paths with no parent, and
# those there whose reading can't be made, each list apart by commas,
# all apart by $between. A cgroup's child may be named io, so only a
# file is read by the bare name, and it is read from stdin, so a name
# holding = isn't taken for an awk variable. Only an absolute path
# below the root has a parent that says anything, and the root, which
# has no name, is named by its path.
full() {
  local folder name parent file stalled worst="" from="" absent="" astray="" unread=""
  for folder in "${folders[@]}"; do
    while [ "${#folder}" -gt 1 ] && [ "${folder%/}" != "$folder" ]; do
      folder=${folder%/}
    done
    name=${folder##*/}
    name=${name:-$folder}
    if [ ! -d "$folder" ]; then
      case $folder in
      /*/*) parent=${folder%/*} ;;
      *) parent="" ;;
      esac
      if [ -n "$parent" ] && [ -d "$parent" ]; then
        absent="$absent${absent:+, }$name"
      else
        astray="$astray${astray:+, }${folder:-an empty one}"
      fi
      continue
    fi
    file=$folder/$1.pressure
    [ ! -f "$folder/$1" ] || file=$folder/$1
    stalled=$(awk '/^full/ { split($4, a, "="); if (a[2] ~ /^[0-9]+(\.[0-9]+)?$/) print a[2] }' \
      2> /dev/null < "$file" || true)
    if [ -z "$stalled" ]; then
      unread="$unread${unread:+, }$name"
    elif [ -z "$worst" ] || past "$stalled" "$worst"; then
      worst=$stalled
      from=$name
    fi
  done
  printf '%s\n' "$worst$between$from$between$absent$between$astray$between$unread"
}

# Whether stderr is the journal's own stream, as JOURNAL_STREAM names it
# by device and inode: a command run from a terminal a unit started
# inherits the variable, but not the stream.
marked=false
if [ -n "${JOURNAL_STREAM:-}" ]; then
  stream=$(stat -Lc %d:%i "/proc/$$/fd/2" 2> /dev/null || true)
  [ "$stream" != "$JOURNAL_STREAM" ] || marked=true
fi

# Say `$1` on stderr, marked as a warning where that is the journal's
# own stream, which journald reads from its prefix (docs/commands.md).
warn() {
  if "$marked"; then
    printf '<4>%s\n' "$1" >&2
  else
    printf '%s\n' "$1" >&2
  fi
}

# What meminfo says of `$1` in kB, or nothing as above. MemAvailable may
# be 0, on a machine out of memory.
meminfo() {
  awk -v k="$1:" '$1 == k && $2 ~ /^[0-9]+$/ { print $2 }' "$meminfo" 2> /dev/null || true
}

# Whether `$1` is past `$2`, as decimals.
past() {
  awk -v a="$1" -v b="$2" 'BEGIN { exit !(a + 0 > b + 0) }'
}

# How many seconds ago the last whole sweep ended, by its stamp, or
# nothing when there's none, as before the first, when hosts sweep, or
# when it's dated ahead of the clock, which no wait can be judged by.
age() {
  local stamped now
  stamped=$(stat -c %Y "$stamp" 2> /dev/null || true)
  now=$(date +%s)
  case $stamped in
  '' | *[!0-9]*) ;;
  *) [ "$now" -lt "$stamped" ] || echo $((now - stamped)) ;;
  esac
}

# How many seconds are left to the next quarter hour, when the sweep's
# timer next runs it, by the local clock that timer keeps.
to_the_quarter() {
  local now minute second
  now=$(date '+%M %S')
  read -r minute second <<< "$now"
  echo $((900 - 10#$minute % 15 * 60 - 10#$second))
}

# The oldest the stamp may be while a sweep still waits.
latest=$((7200 - apart - 120))
ago=$(age)
if [ -z "$ago" ]; then
  echo "pi-sweep starts: no sweep has left a stamp it can read, so the hosts sweep meanwhile"
  exit 0
fi
if [ "$ago" -gt $((latest - most)) ]; then
  echo "pi-sweep starts: the last sweep ended $((ago / 60)) minutes ago, too long to wait"
  exit 0
fi
# A run judges for its whole 80 minutes while more trees wait than it
# can judge, and a quarter-hour timer then starts the next at once: on 5
# December twelve ran back to back, so a sweep ran at every minute of
# the day, up to 6 GB of memory. So a sweep rests REST seconds after the
# last one ended, but only while the next quarter hour's run, as old as
# it finds the stamp, can still wait its whole wait: a rest that ended
# past that would start the sweep on a stalled machine unread. A minute
# spare covers a timer firing late within the ten seconds' accuracy the
# unit gives it, a run slow to start, and a second ticking between the
# readings of the clock. That run may still skip when its wait runs
# out, as any run does while the next can start before the hosts, and
# the run after it then starts at once. The line names the unit that
# sweeps past the rest, still waiting for room, and --no-block, since
# a oneshot's start holds the terminal for the wait and the sweep.
left=$(to_the_quarter)
spare=60
if [ "$ago" -lt "$rest" ] && [ $((ago + left + spare)) -le $((latest - most)) ]; then
  echo "pi-sweep rests: the last sweep ended $((ago / 60)) minutes ago," \
    "within its rest of $((rest / 60)); to sweep past it:" \
    "systemctl --user start --no-block pi-sweep-now"
  skipping=true
  exit 1
fi

SECONDS=0
waited=false
warned=false
while :; do
  # Read apart from their parsing, so a failure of either isn't masked.
  reading=$(full memory)
  IFS=$between read -r memory memory_from absent astray memory_unread <<< "$reading"
  reading=$(full io)
  IFS=$between read -r io io_from absent astray io_unread <<< "$reading"
  available=$(meminfo MemAvailable)
  total=$(meminfo MemTotal)
  [ "$total" != 0 ] || total=""
  if [ "${#folders[@]}" -le 1 ]; then
    unread=""
    [ -n "$memory" ] || unread="$unread memory pressure,"
    [ -n "$io" ] || unread="$unread I/O pressure,"
    [ -n "$available" ] || unread="$unread available memory,"
    [ -n "$total" ] || unread="$unread memory in all,"
    if [ -n "$unread" ]; then
      said="the machine's${unread%,} couldn't be read"
      if [ -n "$astray" ]; then
        said="$said; no such path: $astray"
        warn "pi-sweep-room: a reading couldn't be made: $said"
      fi
      echo "pi-sweep starts: $said"
      exit 0
    fi
    free=$((available * 100 / total))
    said="memory stalled $memory%, I/O stalled $io% over five minutes, $free% of memory free"
  else
    # Whether a reading couldn't be made where it should have been, known
    # where it is, rather than read back from the line, which holds the
    # folders' names. A kind unread only as no folder is there isn't,
    # but a path with no parent is.
    blind=false
    [ -z "$memory_unread$io_unread$astray" ] || blind=true
    notes=""
    [ -z "$absent" ] || notes="$notes; not there: $absent"
    [ -z "$astray" ] || notes="$notes; no such path: $astray"
    [ -z "$memory_unread" ] || notes="$notes; no memory reading in $memory_unread"
    [ -z "$io_unread" ] || notes="$notes; no I/O reading in $io_unread"
    if [ -n "$memory" ]; then
      said="memory stalled $memory% in $memory_from"
    else
      said="memory stall unread"
      memory=0
    fi
    if [ -n "$io" ]; then
      said="$said, I/O stalled $io% in $io_from"
    else
      said="$said, I/O stall unread"
      io=0
    fi
    if [ -n "$available" ] && [ -n "$total" ]; then
      free=$((available * 100 / total))
      said="$said over five minutes, $free% of memory free$notes"
    else
      free=100
      said="$said over five minutes, free memory unread$notes"
      blind=true
    fi
    # Once a run, since a wait reads again every APART seconds.
    if "$blind" && ! "$warned"; then
      warn "pi-sweep-room: a reading couldn't be made: $said"
      warned=true
    fi
  fi
  if ! past "$memory" 3.5 && ! past "$io" 1.4 && [ "$free" -ge 25 ]; then
    if "$waited"; then
      echo "pi-sweep starts after waiting $SECONDS s for room: $said"
    else
      echo "pi-sweep starts: $said"
    fi
    exit 0
  fi
  # Read again before judging, since a sleep ages it, a suspend most.
  ago=$(age)
  if [ -z "$ago" ]; then
    echo "pi-sweep starts without room: the last sweep's stamp can't be read: $said"
    exit 0
  fi
  if [ "$ago" -ge "$latest" ]; then
    echo "pi-sweep starts without room: the last sweep ended $((ago / 60)) minutes ago," \
      "too long to wait more: $said"
    exit 0
  fi
  if [ "$SECONDS" -ge "$most" ]; then
    # As old as the next run, at the next quarter hour, finds it.
    left=$(to_the_quarter)
    if [ $((ago + left)) -lt "$latest" ]; then
      echo "pi-sweep skips this run without room after waiting $SECONDS s: $said"
      skipping=true
      exit 1
    fi
    echo "pi-sweep starts without room after waiting $SECONDS s: $said"
    exit 0
  fi
  if ! "$waited"; then
    echo "pi-sweep waits for room: $said (it starts at 3.5%, 1.4% and 25%)"
    waited=true
  fi
  # Counted too, so a clock stepped back ends the pass on time.
  slept=$SECONDS
  sleeps=0
  until [ $((SECONDS - slept)) -ge "$apart" ] || [ "$sleeps" -ge "$apart" ]; do
    sleep 1
    sleeps=$((sleeps + 1))
  done
done
