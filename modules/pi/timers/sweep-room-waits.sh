# shellcheck shell=bash
# Runs the sweep's room check, the program it's given, over readings of
# the machine written here, and passes when it lets a sweep start at once
# on a quiet machine or one it can't read, and on one stalled on memory or
# I/O or short of memory waits, then lets it start as soon as the stall
# clears, each time ending 0 and saying why. A wait that runs out skips
# the run, ending 1, unless the run at the next quarter hour might find
# the last sweep too long ago to wait on, when it starts as before.
# Given a rest, it skips at once while the last sweep ended less than
# that long ago, only while the next quarter hour's run could still wait
# its whole wait, naming the unit that sweeps past it.
set -u
program=$1
here=$(mktemp -d)
failed=0
# Only a unit's run marks itself so, and the cases below run none but
# where they say.
unset INVOCATION_ID JOURNAL_STREAM

# Set the local clock, by its offset from UTC, `$1` seconds short of the
# top of an hour, now, and so `$1` modulo 900 seconds short of the next
# quarter hour. A POSIX offset needs no zone files, and the stamp's age,
# by seconds since the epoch, stays as it is.
clock() {
  local offset
  offset=$((($(date +%s) + $1) % 3600))
  TZ=$(printf 'TST+00:%02d:%02d' $((offset / 60)) $((offset % 60)))
  export TZ
}

# Write the machine's readings: memory and I/O stalled for the last five
# minutes, and memory available and in all, in kB.
machine() {
  printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/memory.new"
  printf 'full avg10=0.00 avg60=0.00 avg300=%s total=0\n' "$1" >> "$here/memory.new"
  printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/io.new"
  printf 'full avg10=0.00 avg60=0.00 avg300=%s total=0\n' "$2" >> "$here/io.new"
  printf 'MemTotal: %s kB\nMemFree: 1 kB\nMemAvailable: %s kB\n' "$4" "$3" > "$here/meminfo.new"
  mv "$here/memory.new" "$here/memory"
  mv "$here/io.new" "$here/io"
  mv "$here/meminfo.new" "$here/meminfo"
}

# Fail `$1` unless the check's complaint, in err, has the line `$2`.
says() {
  local complaint
  if ! grep -qxF -- "$2" "$here/err"; then
    complaint=$(cat "$here/err") || complaint="(its complaint couldn't be read)"
    printf 'on %s the room check complained\n  %s\nnot\n  %s\n' \
      "$1" "$complaint" "$2" >&2
    failed=1
  fi
}

# Fail `$1` if the check complained, in err, at all.
unsaid() {
  local complaint
  if [ -s "$here/err" ]; then
    complaint=$(cat "$here/err") || complaint="(its complaint couldn't be read)"
    printf 'on %s the room check complained\n  %s\n' "$1" "$complaint" >&2
    failed=1
  fi
}

# Wait up to ten seconds for a check run in the background to say its
# first line, in `$1`, emptied before it started, and fail `$2` if it
# says nothing by then, rather than judge a line it never said. Its
# first line comes before any sleep, so ten seconds is load, not a wait.
first() {
  local tries=100
  while [ ! -s "$1" ] && [ "$tries" -gt 0 ]; do
    sleep 0.1
    tries=$((tries - 1))
  done
  if [ ! -s "$1" ]; then
    echo "on $2 the room check said nothing in ten seconds" >&2
    failed=1
  fi
}

# Judge what the check said, `$1`, and how it ended, `$2`, against `$3`,
# as `$4`, and against ending `$5`, 0 if none is given.
judge() {
  echo "$4: $1 (ended $2)"
  if [ "$2" -ne "${5:-0}" ]; then
    echo "on $4 the room check ended $2, not ${5:-0}" >&2
    failed=1
  fi
  if [ "$1" != "$3" ]; then
    printf 'on %s the room check said\n  %s\nnot\n  %s\n' "$4" "$1" "$3" >&2
    failed=1
  fi
}

# Expect the check, waiting at most `$1` seconds, a second apart, to end
# `$4`, or 0, and say `$2`, as `$3`, with a sweep that ended a minute ago.
# A wait its clock ticks past during its last reading says a second more.
expect() {
  local said status
  touch -d '1 minute ago' "$here/stamp"
  said=$("$program" "$here" "$here/meminfo" "$1" 1 "$here/stamp")
  status=$?
  said=${said//"waiting $(($1 + 1)) s"/"waiting $1 s"}
  judge "$said" "$status" "$2" "$3" "${4:-0}"
}

quiet="memory stalled 0.00%, I/O stalled 0.00% over five minutes, 62% of memory free"
marks="(it starts at 3.5%, 1.4% and 25%)"

machine 0.00 0.00 40000000 64000000
expect 0 "pi-sweep starts: $quiet" "a quiet machine"
machine 3.50 1.40 16000000 64000000
expect 0 "pi-sweep starts: memory stalled 3.50%, I/O stalled 1.40% over five minutes, \
25% of memory free" "a machine at each mark"

memory="memory stalled 3.51%, I/O stalled 0.00% over five minutes, 62% of memory free"
machine 3.51 0.00 40000000 64000000
expect 0 "pi-sweep skips this run without room after waiting 0 s: $memory" \
  "memory stalled past its mark" 1
io="memory stalled 0.00%, I/O stalled 1.41% over five minutes, 62% of memory free"
machine 0.00 1.41 40000000 64000000
expect 0 "pi-sweep skips this run without room after waiting 0 s: $io" \
  "I/O stalled past its mark" 1
short="memory stalled 0.00%, I/O stalled 0.00% over five minutes, 24% of memory free"
machine 0.00 0.00 15990000 64000000
expect 0 "pi-sweep skips this run without room after waiting 0 s: $short" \
  "memory a point short" 1
none="memory stalled 0.00%, I/O stalled 0.00% over five minutes, 0% of memory free"
machine 0.00 0.00 0 64000000
expect 0 "pi-sweep skips this run without room after waiting 0 s: $none" \
  "no memory available" 1
machine 3.51 0.00 40000000 64000000
expect 2 "pi-sweep waits for room: $memory $marks
pi-sweep skips this run without room after waiting 2 s: $memory" \
  "a stall that outlasts the wait" 1

# Stalls are read in each folder given, a cgroup's as /proc's, and the
# worst is judged, wherever it comes in the list, naming the folder it
# came from, whatever a folder it isn't given says: here the machine's own
# I/O reads 9% stalled, as the background's capped reads leave it. A
# folder that isn't there is named as such, one whose memory or I/O
# reading can't be made is named for that reading, and a reading no
# folder has, free memory's too, is left out of the judging, the rest
# judged still. A folder there without a reading, one not there whose
# parent isn't either, given alone too, one not named by an absolute
# path below the root, an empty one, and free memory unread, are warned
# of once a run; an absolute folder not there whose parent is never, nor
# every such folder. Each case sets every slice it reads.
slice() {
  mkdir -p "$here/$1"
  printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/$1/memory.pressure"
  printf 'full avg10=0.00 avg60=0.00 avg300=%s total=0\n' "$2" >> "$here/$1/memory.pressure"
  printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/$1/io.pressure"
  printf 'full avg10=0.00 avg60=0.00 avg300=%s total=0\n' "$3" >> "$here/$1/io.pressure"
}
# Leave the slice `$2`'s reading of `$1`, memory or io, with no full line.
unfull() {
  printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/$2/$1.pressure"
}
# Run the check over the folders `$1`, waiting at most `$2` seconds, or
# none, a second apart, as a unit does, whose stderr is the journal's
# stream the variable names, here a file kept to judge; and say what it
# said as `expect` does.
over() {
  local said status stream wait=${2:-0}
  touch -d '1 minute ago' "$here/stamp"
  : > "$here/err"
  stream=$(stat -c %d:%i "$here/err")
  said=$(JOURNAL_STREAM=$stream "$program" "$1" "$here/meminfo" "$wait" 1 "$here/stamp" \
    2> "$here/err")
  status=$?
  echo "${said//"waiting $((wait + 1)) s"/"waiting $wait s"}"
  return "$status"
}
# Judge that the last run said on stderr only `$1` warnings, as `$2`.
heard() {
  local lines warnings
  lines=$(wc -l < "$here/err")
  warnings=$(grep -c "^<4>pi-sweep-room: a reading couldn't be made: " "$here/err")
  if [ "$lines" -ne "$1" ] || [ "$warnings" -ne "$1" ]; then
    printf 'on %s the room check warned %s times in %s lines, not %s\n' \
      "$2" "$warnings" "$lines" "$1" >&2
    failed=1
  fi
}
skip="pi-sweep skips this run without room after waiting 0 s:"
machine 0.00 9.00 40000000 64000000
slice apps 0.00 0.20
slice agents 0.00 1.41
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free" "the last slice of two stalled past its mark" 1
heard 0 "the last slice of two stalled past its mark"
slice apps 10.00 1.41
slice agents 9.00 0.20
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 10.00% in apps, I/O stalled 1.41% in apps \
over five minutes, 62% of memory free" "the first slice of two stalled past its marks" 1
slice apps 0.00 0.20
slice agents 3.51 0.90
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 3.51% in agents, I/O stalled 0.90% in agents \
over five minutes, 62% of memory free" "a slice's memory stalled past its mark" 1
slice apps 0.00 0.20
slice agents 0.00 0.90
said=$(over "$here/apps:$here/gone:$here/lost:$here/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in apps, I/O stalled 0.90% in agents over five minutes, \
62% of memory free; not there: gone, lost" "slices under their marks, two not there"
heard 0 "slices under their marks, two not there"
said=$(over "$here/gone")
judge "$said" "$?" \
  "pi-sweep starts: the machine's memory pressure, I/O pressure couldn't be read" \
  "the one folder given not there"
heard 0 "the one folder given not there"
said=$(over "$here/gone:$here/lost")
judge "$said" "$?" "pi-sweep starts: \
memory stall unread, I/O stall unread over five minutes, 62% of memory free; \
not there: gone, lost" "no folder given there"
heard 0 "no folder given there"
machine 0.00 9.00 15990000 64000000
unthere="memory stall unread, I/O stall unread over five minutes, 24% of memory free; \
not there: gone, lost"
said=$(over "$here/gone:$here/lost" 2)
judge "$said" "$?" "pi-sweep waits for room: $unthere $marks
pi-sweep skips this run without room after waiting 2 s: $unthere" \
  "no folder given there, on a machine short of memory through a wait" 1
heard 0 "no folder given there, on a machine short of memory through a wait"
machine 0.00 9.00 40000000 64000000
slice apps 0.00 0.20
said=$(over "$here/apps:$here/nowhere/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in apps, I/O stalled 0.20% in apps over five minutes, \
62% of memory free; no such path: $here/nowhere/agents" "a folder whose parent isn't there"
heard 1 "a folder whose parent isn't there"
said=$(over "$here/gone:$here/nowhere/apps:$here/nowhere/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stall unread, I/O stall unread over five minutes, 62% of memory free; \
not there: gone; no such path: $here/nowhere/apps, $here/nowhere/agents" \
  "a folder not there beside two whose parent isn't"
heard 1 "a folder not there beside two whose parent isn't"
slice apps 0.00 0.20
appsonly="memory stalled 0.00% in apps, I/O stalled 0.20% in apps over five minutes, \
62% of memory free"
said=$(over "$here/apps::$here/apps")
judge "$said" "$?" "pi-sweep starts: $appsonly; no such path: an empty one" \
  "an empty folder among several"
heard 1 "an empty folder among several"
said=$(over "$here/apps:")
judge "$said" "$?" "pi-sweep starts: $appsonly; no such path: an empty one" \
  "a list ending in a colon"
heard 1 "a list ending in a colon"
said=$(over "")
judge "$said" "$?" "pi-sweep starts: the machine's memory pressure, I/O pressure \
couldn't be read; no such path: an empty one" "an empty list"
heard 1 "an empty list"
lone="the machine's memory pressure, I/O pressure couldn't be read; \
no such path: $here/nowhere/apps"
said=$(over "$here/nowhere/apps")
judge "$said" "$?" "pi-sweep starts: $lone" "the one folder given, whose parent isn't there"
heard 1 "the one folder given, whose parent isn't there"
said=$(cat "$here/err")
judge "$said" 0 "<4>pi-sweep-room: a reading couldn't be made: $lone" \
  "the warning of the one folder given, whose parent isn't there"
# A folder not named by an absolute path below the root has a parent
# that always stands, so one not there is a wrong path, as is one whose
# parent is missing, named without the slashes it ends in; a folder
# there is read however it is named, one holding = too.
slice apps 0.00 0.20
slice a=b 0.00 0.30
said=$(cd "$here" && over "apps:a=b:gone//:nowhere/agents:/pi-sweep-room-gone" < /dev/null)
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in apps, I/O stalled 0.30% in a=b over five minutes, 62% of memory free; \
no such path: gone, nowhere/agents, /pi-sweep-room-gone" "folders named but by an absolute path"
heard 1 "folders named but by an absolute path"
said=$(over "/:$here/apps//:$here/nowhere/agents//")
judge "$said" "$?" "pi-sweep starts: $appsonly; no such path: $here/nowhere/agents; \
no memory reading in /; no I/O reading in /" "the root and folders ending in slashes"
heard 1 "the root and folders ending in slashes"
slice agents 0.00 1.41
said=$(over "$here/agents:$here/nowhere/apps")
judge "$said" "$?" "$skip memory stalled 0.00% in agents, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free; no such path: $here/nowhere/apps" \
  "a stalled slice beside a path whose parent isn't there" 1
heard 1 "a stalled slice beside a path whose parent isn't there"
machine 0.00 9.00 15990000 64000000
astray="memory stall unread, I/O stall unread over five minutes, 24% of memory free; \
no such path: $here/nowhere/apps, $here/nowhere/agents"
said=$(over "$here/nowhere/apps:$here/nowhere/agents" 2)
judge "$said" "$?" "pi-sweep waits for room: $astray $marks
pi-sweep skips this run without room after waiting 2 s: $astray" \
  "every folder's parent not there, on a machine short of memory through a wait" 1
heard 1 "every folder's parent not there, on a machine short of memory through a wait"
slice bare 0.00 0.00
unfull memory bare
unfull io bare
machine 0.00 9.00 15990000 64000000
blind="memory stall unread, I/O stall unread over five minutes, 24% of memory free; \
not there: gone; no memory reading in bare; no I/O reading in bare"
said=$(over "$here/gone:$here/bare" 2)
judge "$said" "$?" "pi-sweep waits for room: $blind $marks
pi-sweep skips this run without room after waiting 2 s: $blind" \
  "a slice without readings, on a machine short of memory through a wait" 1
heard 1 "a slice without readings, on a machine short of memory through a wait"
machine 0.00 9.00 40000000 64000000
slice apps 0.00 0.20
slice agents 0.00 0.20
rm "$here/agents/io.pressure"
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in apps, I/O stalled 0.20% in apps over five minutes, \
62% of memory free; no I/O reading in agents" "a slice without its I/O file"
heard 1 "a slice without its I/O file"
slice apps 0.00 0.20
slice agents 0.00 1.41
unfull io apps
printf 'full avg10=0.00 avg60=0.00 avg300=x total=0\n' >> "$here/apps/io.pressure"
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free; no I/O reading in apps" \
  "a stalled slice beside one whose I/O reading isn't a number" 1
heard 1 "a stalled slice beside one whose I/O reading isn't a number"
slice apps 0.00 0.20
slice agents 3.51 0.90
unfull io agents
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 3.51% in agents, I/O stalled 0.20% in apps \
over five minutes, 62% of memory free; no I/O reading in agents" \
  "a slice stalled on memory whose I/O reading has no full line" 1
heard 1 "a slice stalled on memory whose I/O reading has no full line"
slice apps 0.00 1.41
slice agents 0.00 0.20
unfull io agents
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in apps \
over five minutes, 62% of memory free; no I/O reading in agents" \
  "a stalled slice beside one whose I/O reading has no full line" 1
slice apps 0.00 0.20
slice agents 0.00 0.20
unfull io agents
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in apps, I/O stalled 0.20% in apps over five minutes, \
62% of memory free; no I/O reading in agents" "a slice whose I/O reading has no full line"
heard 1 "a slice whose I/O reading has no full line"
slice apps 10.00 0.20
slice agents 0.00 0.20
unfull io apps
unfull io agents
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 10.00% in apps, I/O stall unread \
over five minutes, 62% of memory free; no I/O reading in apps, agents" \
  "a memory stall where no slice has an I/O reading" 1
heard 1 "a memory stall where no slice has an I/O reading"
slice apps 0.00 0.20
slice agents 0.00 1.41
unfull memory apps
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in agents, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free; no memory reading in apps" \
  "a stalled slice beside one whose memory reading has no full line" 1
heard 1 "a stalled slice beside one whose memory reading has no full line"
slice apps 0.00 1.41
slice agents 0.00 0.20
unfull memory apps
unfull memory agents
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stall unread, I/O stalled 1.41% in apps \
over five minutes, 62% of memory free; no memory reading in apps, agents" \
  "an I/O stall where no slice has a memory reading" 1
slice apps 0.00 0.20
slice agents 0.00 0.20
unfull memory apps
unfull io agents
said=$(over "$here/apps:$here/gone:$here/agents")
judge "$said" "$?" "pi-sweep starts: \
memory stalled 0.00% in agents, I/O stalled 0.20% in apps over five minutes, \
62% of memory free; not there: gone; no memory reading in apps; no I/O reading in agents" \
  "a slice not there beside two each without a reading"
heard 1 "a slice not there beside two each without a reading"
slice apps 0.00 0.20
slice agents 3.51 1.41
mkdir "$here/agents/io" "$here/agents/memory"
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 3.51% in agents, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free" "a slice with children named io and memory" 1
heard 0 "a slice with children named io and memory"
rmdir "$here/agents/io" "$here/agents/memory"
slice apps 0.00 0.20
slice agents 0.00 1.41
said=$(over "$here/apps/:$here/agents/")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, 62% of memory free" "slices given with a trailing slash" 1
printf 'MemTotal: 64000000 kB\n' > "$here/meminfo"
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, free memory unread" \
  "a stalled slice on a machine whose free memory can't be read" 1
heard 1 "a stalled slice on a machine whose free memory can't be read"
slice apps 0.00 0.20
slice agents 0.00 0.20
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "pi-sweep starts: memory stalled 0.00% in apps, \
I/O stalled 0.20% in apps over five minutes, free memory unread" \
  "quiet slices on a machine whose free memory can't be read"
heard 1 "quiet slices on a machine whose free memory can't be read"
slice agents 0.00 1.41
machine 0.00 9.00 40000000 0
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, free memory unread" \
  "a stalled slice on a machine with no memory in all" 1
heard 1 "a stalled slice on a machine with no memory in all"
machine 0.00 9.00 'a[1]' 64000000
said=$(over "$here/apps:$here/agents")
judge "$said" "$?" "$skip memory stalled 0.00% in apps, I/O stalled 1.41% in agents \
over five minutes, free memory unread" \
  "a stalled slice on a machine whose free memory isn't a number" 1
heard 1 "a stalled slice on a machine whose free memory isn't a number"
machine 0.00 9.00 40000000 64000000
# Where stderr isn't the journal's stream, by hand or from a terminal a
# unit started, whose variable names another, the warning carries no mark.
slice bare 0.00 0.00
unfull memory bare
unfull io bare
blind="pi-sweep-room: a reading couldn't be made: \
memory stall unread, I/O stall unread over five minutes, 62% of memory free; \
not there: gone; no memory reading in bare; no I/O reading in bare"
touch -d '1 minute ago' "$here/stamp"
"$program" "$here/gone:$here/bare" "$here/meminfo" 0 1 "$here/stamp" > /dev/null 2> "$here/err"
status=$?
said=$(cat "$here/err")
judge "$said" "$status" "$blind" "a warning by hand"
other=$(stat -c %d:%i "$here/stamp")
JOURNAL_STREAM=$other "$program" "$here/gone:$here/bare" "$here/meminfo" 0 1 "$here/stamp" \
  > /dev/null 2> "$here/err"
status=$?
said=$(cat "$here/err")
judge "$said" "$status" "$blind" "a warning where the variable names another stream"

# A stalled machine whose last sweep ended too long ago for a wait, or
# that has no stamp, starts the sweep at once. A wait of 15 minutes a
# second apart ends two minutes and a second short of two hours, so a
# stamp 104 minutes old is already too old.
machine 3.51 0.00 40000000 64000000
touch -d '104 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 1 "$here/stamp")
judge "$said" "$?" "pi-sweep starts: the last sweep ended 104 minutes ago, too long to wait" \
  "a stamp a wait would outlast"
said=$("$program" "$here" "$here/meminfo" 900 1 "$here/none")
judge "$said" "$?" \
  "pi-sweep starts: no sweep has left a stamp it can read, so the hosts sweep meanwhile" \
  "no stamp"
# A stamp ahead of the clock can't say how long the hosts will wait.
touch -d '10 minutes' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 0 1 "$here/stamp")
judge "$said" "$?" \
  "pi-sweep starts: no sweep has left a stamp it can read, so the hosts sweep meanwhile" \
  "a stamp ahead of the clock"
# Its last pass counts too: readings 30 s apart over a minute's wait end
# 3 minutes 30 s short of two hours, so a stamp 6995 s old, which a
# check a second apart would still wait on, is too old.
touch -d '6995 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 60 30 "$here/stamp")
judge "$said" "$?" "pi-sweep starts: the last sweep ended 116 minutes ago, too long to wait" \
  "a stamp its last pass would outlast"
# A wait that runs out skips the run when the run at the next quarter
# hour finds the stamp young enough to start: a second apart, under
# 7079 s, two minutes and a second short of two hours. A stamp's age and
# the time to the quarter add to the same sum as a wait goes on, so each
# case below sets the clock with a few seconds either side of its mark.
# A stamp 105 minutes old, on a run started by hand 200 s before a
# quarter hour, skips: that run finds it 6500 s old. The top of the hour
# is 1100 s on, by which a reading of the hour would start it without
# room, 15 minutes before it must.
clock 1100
touch -d '105 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp")
status=$?
said=${said//"waiting 3 s"/"waiting 2 s"}
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep skips this run without room after waiting 2 s: $memory" \
  "a stamp the next quarter hour starts on" 1
# The same stamp at a run 800 s before a quarter hour starts: that run
# would find it 7100 s old, too late to start before the hosts.
clock 800
touch -d '105 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp")
status=$?
said=${said//"waiting 3 s"/"waiting 2 s"}
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep starts without room after waiting 2 s: $memory" \
  "a stamp the next quarter hour finds too old"
# A wait that spans a quarter hour lets that quarter's timer pass while
# it runs, so the next run is the quarter after: a ten-second wait begun
# 5 s before a quarter, on a stamp 6176 s old, starts, as that run would
# find it 7081 s old, though a quarter after it began it would be 7076.
clock 5
touch -d '6176 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 10 1 "$here/stamp")
status=$?
said=${said//"waiting 11 s"/"waiting 10 s"}
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep starts without room after waiting 10 s: $memory" \
  "a wait that spans a quarter hour"
# A run given a rest skips at once, room or not, while the last ended
# less than that long ago, and sweeps once it's that long; but never
# past the point where the next quarter hour's run, a minute late, could
# no longer wait its whole wait, a second apart at most 7077 s, so while
# the stamp's age at that quarter is at most 7017 s. A rest of two
# hours, on a stamp 105 minutes old, 800 s before a quarter hour, so
# lets a quiet machine sweep. A rest's line names the unit that sweeps
# past it, which gives no rest, and a unit's run rests as one by hand.
machine 0.00 0.00 40000000 64000000
resting="pi-sweep rests: the last sweep ended"
now="to sweep past it: systemctl --user start --no-block pi-sweep-now"
clock 600
touch -d '30 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp" 5400)
judge "$said" "$?" "$resting 30 minutes ago, within its rest of 90; $now" \
  "a sweep within its rest" 1
said=$(INVOCATION_ID=0 "$program" "$here" "$here/meminfo" 2 1 "$here/stamp" 5400)
judge "$said" "$?" "$resting 30 minutes ago, within its rest of 90; $now" \
  "a unit's run within its rest" 1
said=$(INVOCATION_ID=0 "$program" "$here" "$here/meminfo" 2 1 "$here/stamp")
judge "$said" "$?" "pi-sweep starts: $quiet" "a sweep past its rest by hand"
touch -d '91 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp" 5400)
judge "$said" "$?" "pi-sweep starts: $quiet" "a sweep past its rest"
clock 1100
touch -d '105 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp" 7200)
judge "$said" "$?" "$resting 105 minutes ago, within its rest of 120; $now" \
  "a long rest the next quarter hour still waits on" 1
clock 800
touch -d '105 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 2 1 "$here/stamp" 7200)
judge "$said" "$?" "pi-sweep starts: $quiet" "a long rest the next wait would outlast"
# At the unit's own numbers, 900 30 and a rest of 5400, a wait must start
# by 6150 s, so a rest holds while the stamp is at most 6090 s old at the
# next quarter. A stamp 88 minutes old rests 800 s before a quarter hour,
# as the next run finds it 6080 s old; 850 s before, that run, a minute
# late, might find it past 6150 s and start unread, so this one goes on.
clock 800
touch -d '5280 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400)
judge "$said" "$?" "$resting 88 minutes ago, within its rest of 90; $now" \
  "a rest the next quarter hour still waits after" 1
clock 850
touch -d '5280 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400)
judge "$said" "$?" "pi-sweep starts: $quiet" "a rest the next quarter hour couldn't wait after"
# The timer's own runs come on the quarter hour, a full 900 s before the
# next, so they rest only while the stamp is at most 5190 s old: one
# 5160 s old rests, and one 5220 s old, which the next run would find
# 6120 s old and so past 6150 s if it started 31 s late, goes on, which
# pins the minute spare between 30 s and 90 s. Each sets the clock
# afresh, so a slow case before it leaves its mark where it was, and a
# second ticking between the clock and the stamp, or between the
# check's two reads of the clock, only makes a stamp rest more: 5160 s
# rests however slow, saying 86 minutes for 59 s of it, and 5220 s goes
# on unless 30 s pass, as does a spare past 90 s.
clock 900
touch -d '5160 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400)
judge "$said" "$?" "$resting 86 minutes ago, within its rest of 90; $now" \
  "a timer's rest the next run still waits after" 1
clock 900
touch -d '5220 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400)
judge "$said" "$?" "pi-sweep starts: $quiet" \
  "a timer's rest the next run, a minute late, couldn't wait after"
# And the run after a rest, a minute late on a stalled machine, finds
# the stamp 6120 s old and waits for room rather than starting unread;
# one 6160 s old is too old to wait on.
machine 3.51 0.00 40000000 64000000
touch -d '6120 seconds ago' "$here/stamp"
: > "$here/said"
"$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400 > "$here/said" &
waiting=$!
first "$here/said" "the run after a rest"
kill "$waiting"
wait "$waiting"
said=$(head -n 1 "$here/said")
judge "$said" 0 "pi-sweep waits for room: $memory $marks" \
  "the run after a rest"
touch -d '6160 seconds ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400)
judge "$said" "$?" "pi-sweep starts: the last sweep ended 102 minutes ago, too long to wait" \
  "the run after a rest a little too late"
machine 0.00 0.00 40000000 64000000
# A rest never holds a stamp too old to wait on, nor one it can't read:
# a rest of two hours on a stamp 104 minutes old starts the sweep by
# the stamp's own exit, before the rest is judged.
clock 800
touch -d '104 minutes ago' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 7200)
judge "$said" "$?" "pi-sweep starts: the last sweep ended 104 minutes ago, too long to wait" \
  "a rest longer than the stamp can wait on"
# A rest judged before these exits would still say the same, but with
# bash's complaint of a number it can't compare, so nothing is said there.
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/none" 5400 2> "$here/err")
judge "$said" "$?" \
  "pi-sweep starts: no sweep has left a stamp it can read, so the hosts sweep meanwhile" \
  "a rest with no stamp"
unsaid "a rest with no stamp"
touch -d '10 minutes' "$here/stamp"
said=$("$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 5400 2> "$here/err")
judge "$said" "$?" \
  "pi-sweep starts: no sweep has left a stamp it can read, so the hosts sweep meanwhile" \
  "a rest with a stamp ahead of the clock"
unsaid "a rest with a stamp ahead of the clock"
# A rest that isn't a whole number, is empty or starts with a zero,
# which arithmetic would read in octal, is asked wrongly, and says so;
# under a unit it lets the sweep start, as any wrong asking does.
touch -d '1 minute ago' "$here/stamp"
"$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 90m > /dev/null 2> "$here/err"
judge "" "$?" "" "a rest that isn't a number" 64
says "a rest that isn't a number" "pi-sweep-room takes REST in whole seconds, not 90m"
"$program" "$here" "$here/meminfo" 900 30 "$here/stamp" "" > /dev/null 2> "$here/err"
judge "" "$?" "" "an empty rest" 64
says "an empty rest" "pi-sweep-room takes REST in whole seconds, not "
"$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 0900 > /dev/null 2> "$here/err"
judge "" "$?" "" "a rest with a leading zero" 64
says "a rest with a leading zero" "pi-sweep-room takes REST in whole seconds, not 0900"
# Nor one of ten digits or more, past any rest a sweep could want, as
# one too long for `[` would complain and not rest.
"$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 1000000000 > /dev/null 2> "$here/err"
judge "" "$?" "" "a rest too long" 64
says "a rest too long" "pi-sweep-room takes REST in whole seconds, not 1000000000"
INVOCATION_ID=0 "$program" "$here" "$here/meminfo" 900 30 "$here/stamp" 90m \
  > /dev/null 2> "$here/err"
judge "" "$?" "" "a unit's rest that isn't a number"
says "a unit's rest that isn't a number" "pi-sweep-room takes REST in whole seconds, not 90m"
unset TZ
# A wait that can't say what it did lets the sweep start rather than skip.
touch -d '1 minute ago' "$here/stamp"
"$program" "$here" "$here/meminfo" 0 1 "$here/stamp" >&- 2> /dev/null
judge "" "$?" "" "a wait that can't write"
# And so does one that fails in bash itself, on a count that isn't one.
"$program" "$here" "$here/meminfo" 0 x "$here/stamp" > /dev/null 2>&1
judge "" "$?" "" "a wait that fails in bash"
# Being asked wrongly still says so, and under a unit lets the sweep
# start rather than skip every run unheard.
"$program" "$here" > /dev/null 2>&1
judge "" "$?" "" "a wait asked wrongly" 64
INVOCATION_ID=0 "$program" "$here" > /dev/null 2> "$here/said"
judge "" "$?" "" "a unit's wait asked wrongly"
if ! grep -q 'pi-sweep-room takes' "$here/said"; then
  echo "a unit's wait asked wrongly didn't say so" >&2
  failed=1
fi

# A stall that clears two seconds into a wait of up to a minute starts the
# sweep then, not when the wait runs out.
machine 3.51 0.00 40000000 64000000
touch "$here/stamp"
"$program" "$here" "$here/meminfo" 60 1 "$here/stamp" > "$here/said" &
waiting=$!
sleep 2
machine 0.00 0.00 40000000 64000000
SECONDS=0
wait "$waiting"
status=$?
said=$(cat "$here/said")
waited="pi-sweep waits for room: $memory $marks"$'\n'"pi-sweep starts after waiting "
# Bash counts its seconds by the wall clock's, so a wait read a moment
# past its third reading may count a second more.
case $said in
"$waited"[234]" s for room: $quiet")
  judge "$said" "$status" "$said" "a stall that clears"
  ;;
*) judge "$said" "$status" "a wait of 2 to 4 s, then a start on the quiet reading" \
  "a stall that clears" ;;
esac
if [ "$SECONDS" -gt 10 ]; then
  echo "a stall that cleared still held the sweep $SECONDS more seconds" >&2
  failed=1
fi

# A stamp that ages past the wait's end during it, as when the machine
# sleeps, starts the sweep at the next reading, not when the wait runs out.
machine 3.51 0.00 40000000 64000000
touch -d '1 minute ago' "$here/stamp"
"$program" "$here" "$here/meminfo" 60 1 "$here/stamp" > "$here/said" &
waiting=$!
sleep 2
touch -d '118 minutes ago' "$here/stamp"
SECONDS=0
wait "$waiting"
status=$?
said=$(cat "$here/said")
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep starts without room: the last sweep ended 118 minutes ago, too long to wait more: \
$memory" "a stamp that ages during a wait"
if [ "$SECONDS" -gt 10 ]; then
  echo "a stamp too old to wait for still held the sweep $SECONDS more seconds" >&2
  failed=1
fi

# A stamp that ages past the wait's end during its last sleep starts the
# sweep, read as it is then, rather than skipping by the age it had. A
# one-second wait sleeps once, between its two readings, so the stamp
# ages once it says it waits; one whose clock ticked a second before its
# first reading ends at once, unslept, so it is run again.
machine 3.51 0.00 40000000 64000000
for _ in 1 2; do
  touch -d '1 minute ago' "$here/stamp"
  : > "$here/said"
  "$program" "$here" "$here/meminfo" 1 1 "$here/stamp" > "$here/said" &
  waiting=$!
  for _ in $(seq 100); do
    ! grep -q 'waits for room' "$here/said" || break
    kill -0 "$waiting" 2> /dev/null || break
    sleep 0.01
  done
  touch -d '118 minutes ago' "$here/stamp"
  wait "$waiting"
  status=$?
  said=$(cat "$here/said")
  case $said in "pi-sweep waits for room: "*) break ;; *) ;; esac
done
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep starts without room: the last sweep ended 118 minutes ago, too long to wait more: \
$memory" "a stamp that ages in the last sleep"

# A stamp that goes during a wait starts the sweep at the next reading.
touch -d '1 minute ago' "$here/stamp"
"$program" "$here" "$here/meminfo" 60 1 "$here/stamp" > "$here/said" &
waiting=$!
sleep 2
rm "$here/stamp"
SECONDS=0
wait "$waiting"
status=$?
said=$(cat "$here/said")
judge "$said" "$status" "pi-sweep waits for room: $memory $marks
pi-sweep starts without room: the last sweep's stamp can't be read: $memory" \
  "a stamp that goes during a wait"
if [ "$SECONDS" -gt 10 ]; then
  echo "a stamp that went still held the sweep $SECONDS more seconds" >&2
  failed=1
fi

for gone in memory io meminfo; do
  machine 0.00 0.00 40000000 64000000
  rm "$here/$gone"
  case $gone in
  memory) unread="memory pressure" ;;
  io) unread="I/O pressure" ;;
  *) unread="available memory, memory in all" ;;
  esac
  expect 0 "pi-sweep starts: the machine's $unread couldn't be read" \
    "a machine whose $gone can't be read"
done
machine 0.00 0.00 40000000 64000000
printf 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n' > "$here/io"
expect 0 "pi-sweep starts: the machine's I/O pressure couldn't be read" \
  "an I/O reading with no full line"
machine 0.00 0.00 40000000 0
expect 0 "pi-sweep starts: the machine's memory in all couldn't be read" \
  "a machine with no memory in all"
machine 0.00 x 40000000 64000000
expect 0 "pi-sweep starts: the machine's I/O pressure couldn't be read" \
  "an I/O stall that isn't a number"
# Bash reads a value in arithmetic as an expression, so a reading that
# isn't a number must never get that far.
machine 0.00 0.00 'a[1]' 64000000
expect 0 "pi-sweep starts: the machine's available memory couldn't be read" \
  "memory that isn't a number"
rm -r "$here"
exit "$failed"
