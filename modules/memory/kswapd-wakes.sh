# shellcheck shell=bash
# Says what kswapd was woken for when it is more than a page, and by which
# program, from the kernel's own vmscan events read in a tracing instance
# of its own (nixos.nix says why). Making the instance needs root, so
# kswapd-wakes.service runs it.
#
#   kswapd-wakes run          hold the instance and say its lines
#   kswapd-wakes read FILE    say the line FILE's events make, then end
#   kswapd-wakes clear        remove the instance, if nothing holds it
#
# A line is said at most once each spell of seconds, and only for a spell
# in which an event came: how often kswapd was woken for each size of
# block; of those, the eight most frequent by program and the kernel's
# flags; how often it ran for each size; how many runs took nothing; how
# many events the kernel dropped because this fell behind; and how many
# lines it couldn't read. A run that took nothing has no size in the
# kernel's event, so those are runs of any size. The sizes are the kernel's orders: order 7 is
# 128 pages together.
#
# A program's name is its own word for itself, and the kernel's memory of
# it when the line is read, a moment after the wake. The kernel learns a
# waker's name at a switch of tasks after the wake and keeps only so many,
# so it may have none when this reads the line, and prints `<...>`. Such a
# wake is said by the name a later line of its spell gives its pid, and
# else by the pid: `by pid 4242`. That is a thread's number, which may be
# gone when the line is read. Thirty-two such pids are said apart in a
# spell and the rest as `other pids`. A name is shown by its escapes, so
# none reads as either. A wake made in an interrupt is said by the task it
# interrupted. The kernel pads a name with blanks and prints it raw, so a
# name's own leading blanks are lost, and one holding a line break is cut
# there: what came before the break is a line unread. The kernel keeps its
# memory of names by watching every switch of tasks while any event is on,
# so this adds that watch to the machine and turns on none of the kernel's
# own events.
#
# This holds the instance and gawk counts its events (kswapd-wakes.awk):
# bash reads a pipe a byte at a time, four calls of the kernel for each,
# which on a slow machine put a line a minute behind its wakes.
#
# Its help and refusals take the shape every command of ours does
# (docs/commands.md), by hand. KSWAPD_WAKES_INSTANCE puts the instance
# elsewhere and KSWAPD_WAKES_EVERY sets the spell: the tests set them, and
# for the service only its unit can, which is root's to write.
set -euo pipefail
# Names are bytes, whatever a program put in its own: every pattern and
# length here and in the counting reads them so.
export LC_ALL=C

refuse() {
  printf '%s\n' "kswapd-wakes $1" "  try  kswapd-wakes --help" >&2
  exit 64
}

# Another holder has the instance: nothing was changed.
busy() {
  printf '%s\n' "kswapd-wakes: $1" >&2
  exit 75
}

instance=${KSWAPD_WAKES_INSTANCE:-/sys/kernel/tracing/instances/kswapd-wakes}
every=${KSWAPD_WAKES_EVERY:-10}
asked=mm_vmscan_wakeup_kswapd
ran=mm_vmscan_kswapd_wake
failed=mm_vmscan_kswapd_reclaim_fail
# The counting's program: beside this file, unless the command was built
# with its place (kswapd-wakes.nix).
here=${BASH_SOURCE[0]%/*}
[[ ${here} != "${BASH_SOURCE[0]}" ]] || here=.
counting=${counting:-${here}/kswapd-wakes.awk}

# The counting, which reads a file of events named after it, or with none
# the events it is given.
count=(
  gawk -v "asked=${asked}" -v "ran=${ran}" -v "failed=${failed}" -v "every=${every}"
  --file "${counting}" --
)

# Takes the instance away, or ends. The kernel removes one whole, its
# events with it, and refuses while anything holds it open: then nothing
# of it was changed, which is said in the words given. Any other refusal
# is said in rmdir's own.
remove() {
  local reason status=0
  reason=$(rmdir "${instance}" 2>&1) || status=$?
  ((status != 0)) || return 0
  if [[ ${reason} == *"Device or resource busy"* ]]; then
    busy "$1"
  fi
  printf '%s\n' "kswapd-wakes: ${reason}" >&2
  exit 1
}

clear() {
  [[ -d ${instance} ]] || return 0
  remove "something holds ${instance}, so nothing was changed"
}

# Ends the reader, if it still runs. bash forgets a coprocess's number
# once it has ended, so none another process has since taken is told.
end_reader() {
  [[ -z ${EVENTS_PID:-} ]] || kill "${EVENTS_PID}" 2>/dev/null || true
}

lost() {
  printf '%s\n' "kswapd-wakes lost the kernel's pipe of events" >&2
  exit 1
}

hold() {
  local event option unsaid="" status=0 again seen=0
  [[ ${every} =~ ^[1-9][0-9]*$ ]] || refuse "takes a spell of whole seconds, not '${every}'"
  # Told to stop, it ends the reader, so the counting reads the events'
  # end and says the spell it was in. Set before anything is made: a
  # stop that came once the reader ran, with this unset, would leave the
  # reader holding the instance open; and the first process of a unit
  # that runs among its own alone is deaf to a stop it has no word for.
  stops=0
  trap 'stops=$((stops + 1)); end_reader' TERM INT
  # A stop that failed leaves the instance, which a start takes away and
  # makes anew; one another holder has open can't be taken away.
  if [[ -d ${instance} ]]; then
    remove "something else holds ${instance}"
  fi
  mkdir "${instance}"
  echo 64 >"${instance}/buffer_size_kb"
  # An instance is made with the shape of line the machine's own tracing
  # has at that moment: set the parts the counting reads, where the kernel
  # has them, and take no stack with an event, whose lines the counting
  # could only call unread.
  for option in raw hex bin latency-format record-tgid verbose fields \
    stacktrace userstacktrace; do
    [[ ! -e ${instance}/options/${option} ]] || echo 0 >"${instance}/options/${option}"
  done
  for option in irq-info context-info; do
    [[ ! -e ${instance}/options/${option} ]] || echo 1 >"${instance}/options/${option}"
  done
  for event in "${asked}" "${ran}"; do
    echo 'order > 0' >"${instance}/events/vmscan/${event}/filter"
    echo 1 >"${instance}/events/vmscan/${event}/enable"
  done
  # The newest of the three: a kernel without it still says who woke
  # kswapd and for what size.
  if [[ -e ${instance}/events/vmscan/${failed}/enable ]]; then
    echo 1 >"${instance}/events/vmscan/${failed}/enable"
  else
    unsaid="; this kernel doesn't say a run that took nothing"
  fi
  # The kernel's pipe of events is a regular file to its readers, on which
  # a wait's time limit does nothing: read straight from it, a burst would
  # be said only when the next wake came, hours on. So cat stands between,
  # and the counting's wait for a line ends with the spell.
  coproc EVENTS { exec cat "${instance}/trace_pipe"; }
  # The reader's pipe under a number a job in the background can take;
  # a reader that has already ended has left none, and where a stop
  # ended it that is the stop's doing and no loss.
  { exec {events}<&"${EVENTS[0]:--}"; } 2>/dev/null || {
    ((stops == 0)) || exit 0
    lost
  }
  "${count[@]}" <&"${events}" &
  counter=$!
  exec {events}<&-
  # Said once a stop can be taken, so that whoever waits for this line
  # may then tell it to stop. A name in its lines is what a program calls
  # itself, which any program may choose: said here for the journal's
  # reader, who has no other word of it.
  printf 'kswapd-wakes: watching %s, a line each %s s in which a wake came%s%s\n' \
    "${instance}" "${every}" "; a name is its program's own word" "${unsaid}"
  # A stop that came before the reader had started found none to end.
  ((stops == 0)) || end_reader
  wait "${counter}" || status=$?
  # A wait a stop cut short gives the signal's number, not the counting's
  # end, which bash keeps for a second wait: one that finds nothing kept
  # says the first had the counting's own.
  while ((stops > seen && status > 128)); do
    seen=${stops}
    again=0
    wait "${counter}" 2>/dev/null || again=$?
    ((again != 127)) || break
    status=${again}
  done
  # The counting ended by itself: the reader, which would learn of it
  # only at the next wake, goes with it.
  end_reader
  if ((status != 0)); then
    printf '%s\n' "kswapd-wakes: its counting ended with ${status}" >&2
    exit 1
  fi
  ((stops == 0)) || exit 0
  lost
}

case ${1:-} in
  -h | --help)
    cat <<'EOF'
kswapd-wakes  says what kswapd was woken for, over a page

EXAMPLES
  kswapd-wakes run        hold a tracing instance, and say
                          a line each spell a wake came in
  kswapd-wakes read FILE  say the line FILE's events make
  kswapd-wakes clear      remove the instance

EXIT
  0   done
  1   the kernel refused the instance or an event,
      or its events ended
  64  asked wrongly
  66  FILE isn't there
  75  something else holds the instance
EOF
    ;;
  run)
    [[ $# -eq 1 ]] || refuse "run takes no more words"
    hold
    ;;
  read)
    [[ $# -eq 2 ]] || refuse "read takes one file of events"
    if [[ ! -r $2 ]]; then
      printf '%s\n' "kswapd-wakes can't read $2" >&2
      exit 66
    fi
    "${count[@]}" "$2"
    ;;
  clear)
    [[ $# -eq 1 ]] || refuse "clear takes no more words"
    clear
    ;;
  "") refuse "takes run, read FILE or clear" ;;
  *) refuse "has no $1: it takes run, read FILE or clear" ;;
esac
