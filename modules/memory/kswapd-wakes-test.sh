# shellcheck shell=bash
# Proves what kswapd-wakes.sh says of events and how it holds an instance,
# with no kernel: a line's sizes, its most frequent wakers, names shown by
# their escapes, what no name can forge, its refusals, and its loop on a
# stand-in instance, whose pipe is a FIFO this feeds. The machine's own
# part (the kernel's instance, the unit and a pipe that is a regular file)
# is tests/vm/admin/kswapd-wakes.nix's.
# Usage: kswapd-wakes-test <kswapd-wakes.sh>, run in an empty folder.
set -euo pipefail
script=$1
here=${PWD}
shell=$(command -v bash)

# wrong <words>: say what is wrong and end.
wrong() { echo "$1" && exit 1; }

# says <want> <file>: the line a file of events makes is the one wanted.
says() {
  local got
  got=$("${shell}" "${script}" read "$2")
  [[ ${got} == "$1" ]] || wrong "$2 made '${got}', not '$1'"
}

# exits <code> <words...>: the script, given the words, ends with the code.
exits() {
  local want=$1 got=0
  shift
  "${shell}" "${script}" "$@" >/dev/null 2>&1 || got=$?
  [[ ${got} == "${want}" ]] || wrong "'$*' exited ${got}, not ${want}"
}

# wake <name> <order> <flags>: a wake as the kernel prints it.
wake() {
  printf '   %s-7   [003] ..... 1.5: mm_vmscan_wakeup_kswapd: nid=0 order=%s gfp_flags=%s\n' "$@"
}

opening="kswapd, for more than a page: "

# Its help opens with its name, and words it doesn't take are refused.
help=$("${shell}" "${script}" --help)
[[ ${help} == "kswapd-wakes  "* ]] || wrong "its help doesn't open with its name"
exits 64
exits 64 watch
exits 64 read
exits 64 run now
exits 64 clear now
exits 66 read "${here}/no-such-file"
# A spell that is no count of seconds is refused before anything is made.
got=0
KSWAPD_WAKES_INSTANCE=${here}/nowhere/instance KSWAPD_WAKES_EVERY=soon \
  "${shell}" "${script}" run >/dev/null 2>&1 || got=$?
[[ ${got} == 64 ]] || wrong "a spell of 'soon' exited ${got}, not 64"

# A file of events makes one line: each size's wakes, the wakers with the
# most frequent first, the runs, the runs that took nothing and the lines
# it couldn't read, here one of another event. A name holding a colon and
# a space is counted twice under its escapes; one holding a whole event's
# words adds no run; ten follows nine.
{
  wake cargo 7 'GFP_HIGHUSER_MOVABLE|__GFP_COMP'
  wake cargo 7 'GFP_HIGHUSER_MOVABLE|__GFP_COMP'
  wake cargo 7 'GFP_HIGHUSER_MOVABLE|__GFP_COMP'
  wake 'tmux: server' 2 GFP_KERNEL
  wake 'tmux: server' 2 GFP_KERNEL
  wake 'a: mm_vmscan_kswapd_wake: nid=0 order=9 b' 3 GFP_NOWAIT
  wake Chrome_ChildIOT 10 GFP_TRANSHUGE_LIGHT
  wake Chrome_ChildIOT 9 GFP_TRANSHUGE_LIGHT
  echo '   kswapd0-123   [001] ..... 2.5: mm_vmscan_kswapd_wake: nid=0 order=7'
  echo '   kswapd0-123   [001] ..... 2.6: mm_vmscan_kswapd_wake: nid=0 order=10'
  echo '   kswapd0-123   [001] ..... 2.7: mm_vmscan_kswapd_wake: nid=0 order=9'
  echo '   kswapd0-123   [001] ..... 2.8: mm_vmscan_kswapd_reclaim_fail: nid=0 failures=3'
  echo '   <idle>-0   [001] ..... 2.9: sched_switch: prev_comm=swapper next_comm=kswapd0'
} >events.txt
says "${opening}woken 2 for order 2, 1 for order 3, 3 for order 7, 1 for order 9, 1 for order 10; \
of them 3 for order 7 by cargo (GFP_HIGHUSER_MOVABLE|__GFP_COMP), \
2 for order 2 by tmux\\x3a\\x20server (GFP_KERNEL), \
1 for order 3 by a\\x3a\\x20mm_vmscan_kswapd_wake\\x3a\\x20nid\\x3d0\\x20order\\x3d9\\x20b \
(GFP_NOWAIT), \
1 for order 9 by Chrome_ChildIOT (GFP_TRANSHUGE_LIGHT), \
1 for order 10 by Chrome_ChildIOT (GFP_TRANSHUGE_LIGHT); \
ran 1 for order 7, 1 for order 9, 1 for order 10; 1 runs of any size took nothing; \
1 lines unread" events.txt
# Run by its file's name alone from its own folder, it still finds its
# counting beside it.
beside=$(cd "${script%/*}" && "${shell}" "${script##*/}" read "${here}/events.txt" 2>&1) || true
[[ ${beside} == "${opening}woken 2 for order 2,"* ]] || wrong "run from its own folder: ${beside}"

# The kernel gives a run that took nothing no size, so a spell of such
# runs alone is said, as of any size.
echo '   kswapd0-123   [001] ..... 2.8: mm_vmscan_kswapd_reclaim_fail: nid=0 failures=3' >fails.txt
says "${opening}1 runs of any size took nothing" fails.txt

# What a kernel that changed its events would bring: another event of
# its kind is a line unread, a wake with no size is of order ?, and one
# with no flags has none.
{
  echo '   cc-7   [003] ..... 1.5: mm_vmscan_direct_reclaim_begin: order=3 gfp_flags=GFP_KERNEL'
  echo '   a-7   [003] ..... 1.5: mm_vmscan_wakeup_kswapd: nid=0 gfp_flags=GFP_NOWAIT'
  echo '   b-7   [003] ..... 1.5: mm_vmscan_wakeup_kswapd: nid=0 order=3'
} >changed.txt
says "${opening}woken 1 for order 3, 1 for order ?; \
of them 1 for order 3 by b (), 1 for order ? by a (GFP_NOWAIT); 1 lines unread" changed.txt

# A line whose head isn't a program's, as one written into the instance
# by hand is, still counts by its event's words, under no name.
printf '   <...>-9   [000] ..... 3.5: tracing_mark_write: x: %s: nid=0 order=5 gfp_flags=%s\n' \
  mm_vmscan_wakeup_kswapd GFP_HAND >marked.txt
says "${opening}woken 1 for order 5; of them 1 for order 5 by ? (GFP_HAND)" marked.txt

# Bytes no text holds are shown by their escapes too: one past ASCII, a
# control byte and the escape that begins a colour.
printf '   \xff\x01\x1b[31m-7   [003] ..... 1.5: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
  mm_vmscan_wakeup_kswapd >bytes.txt
says "${opening}woken 1 for order 4; \
of them 1 for order 4 by \\xff\\x01\\x1b\\x5b31m (GFP_NOWAIT)" bytes.txt

# A name is bytes whatever the caller's locale: two bytes that are one
# letter to a UTF-8 locale are shown as the two they are.
printf '   caf\xc3\xa9-7   [003] ..... 1.5: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
  mm_vmscan_wakeup_kswapd >letter.txt
lettered=$(LC_ALL=C.UTF-8 "${shell}" "${script}" read letter.txt)
[[ ${lettered} == *" by caf\\xc3\\xa9 (GFP_NOWAIT)" ]] ||
  wrong "under a UTF-8 locale letter.txt made '${lettered}'"

# One wake as the kernel prints it where it has no name for the waker:
# its own word in the name's place, then the pid.
nameless() {
  printf '   <...>-%s   [003] ..... 1.6: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
    "$1" mm_vmscan_wakeup_kswapd
}

# A waker the kernel has no name for is said by its pid, which the line
# still holds: two such wakers are two, and one of them twice is counted
# as one. A program that names itself pid and a number, and one whose
# name only opens with the kernel's word, are shown by their escapes, so
# no name reads as a pid.
{
  nameless 9
  nameless 4242
  nameless 4242
  wake 'pid 9' 4 GFP_NOWAIT
  wake '<...>-5' 4 GFP_NOWAIT
} >forgotten.txt
says "${opening}woken 5 for order 4; \
of them 2 for order 4 by pid 4242 (GFP_NOWAIT), \
1 for order 4 by \\x3c...\\x3e-5 (GFP_NOWAIT), 1 for order 4 by pid 9 (GFP_NOWAIT), \
1 for order 4 by pid\\x209 (GFP_NOWAIT)" forgotten.txt

# The kernel learns a name after the wake, so a program's first wake
# often comes with none and its next with one: both are said under the
# name, once. A pid no later line names stays a pid, and a name that came
# before is not handed to a later wake with none.
{
  nameless 4242
  nameless 4242
  printf '   cargo-4242   [003] ..... 1.7: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
    mm_vmscan_wakeup_kswapd
  printf '   rustc-4242   [003] ..... 1.8: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
    mm_vmscan_wakeup_kswapd
  printf '   make-99   [003] ..... 1.8: %s: nid=0 order=4 gfp_flags=GFP_NOWAIT\n' \
    mm_vmscan_wakeup_kswapd
  nameless 99
  nameless 8
} >learned.txt
says "${opening}woken 7 for order 4; \
of them 3 for order 4 by cargo (GFP_NOWAIT), 1 for order 4 by make (GFP_NOWAIT), \
1 for order 4 by pid 8 (GFP_NOWAIT), 1 for order 4 by pid 99 (GFP_NOWAIT), \
1 for order 4 by rustc (GFP_NOWAIT)" learned.txt

# Thirty-two pids with no name are said apart in a spell and the rest as
# one, so programs started by the hundred leave a named waker its place:
# forty wake once each before one wakes five times.
{
  for n in $(seq 101 140); do
    nameless "${n}"
  done
  for n in 1 2 3 4 5; do
    wake cargo 4 GFP_NOWAIT
  done
} >crowd.txt
says "${opening}woken 45 for order 4; \
of them 8 for order 4 by other pids (GFP_NOWAIT), 5 for order 4 by cargo (GFP_NOWAIT), \
1 for order 4 by pid 101 (GFP_NOWAIT), 1 for order 4 by pid 102 (GFP_NOWAIT), \
1 for order 4 by pid 103 (GFP_NOWAIT), 1 for order 4 by pid 104 (GFP_NOWAIT), \
1 for order 4 by pid 105 (GFP_NOWAIT), 1 for order 4 by pid 106 (GFP_NOWAIT), \
and 26 more under other names" crowd.txt

# A name holding a line break is cut there: what came before the break
# is a line unread.
wake $'ab\ncd' 4 GFP_NOWAIT >broken.txt
says "${opening}woken 1 for order 4; \
of them 1 for order 4 by cd (GFP_NOWAIT); 1 lines unread" broken.txt

# The eight most frequent are named, however late they came: nine programs
# wake once each before one wakes fifty times, and that one is said first.
{
  for n in 1 2 3 4 5 6 7 8 9; do
    wake "n${n}" 7 GFP_NOWAIT
  done
  for _ in {1..50}; do
    wake dd 8 GFP_HIGHUSER_MOVABLE
  done
} >late.txt
late=$("${shell}" "${script}" read late.txt)
first="woken 9 for order 7, 50 for order 8; of them 50 for order 8 by dd (GFP_HIGHUSER_MOVABLE)"
[[ ${late} == "${opening}${first}, 1 for order 7 by n1 (GFP_NOWAIT),"* ]] ||
  wrong "the most frequent waker isn't said first: ${late}"
[[ ${late} == *"1 for order 7 by n7 (GFP_NOWAIT), and 2 more under other names" ]] ||
  wrong "the wakes past the eight named aren't counted: ${late}"

# Past the names it counts apart, a wake still counts by its size, and a
# program first seen past them is not named, however often it wakes: the
# one way a spell's heaviest waker can go unnamed, which the line says.
for n in {1..300}; do
  wake "p${n}" 5 GFP_NOWAIT
done >many.txt
for _ in {1..50}; do
  wake late 5 GFP_NOWAIT
done >>many.txt
many=$("${shell}" "${script}" read many.txt)
[[ ${many} == "${opening}woken 350 for order 5; of them "*", and 342 more under other names, \
94 of them past the 256 counted apart" ]] ||
  wrong "three hundred names aren't counted by their size: ${many}"
[[ ${many} != *" by late "* ]] || wrong "a name past those counted apart was named: ${many}"

# Only the kernel's own line for dropped events adds to them: one with
# more after it or before it is a line unread, and one a program's name
# made is that program's wake.
{
  echo 'CPU:2 [LOST 37 EVENTS]'
  echo 'CPU:2 [LOST 5 EVENTS] and more'
  echo 'xCPU:2 [LOST 5 EVENTS]'
  wake '[LOST 9 EVENTS]' 4 GFP_NOWAIT
  wake 'CPU:1 [LOST 9 E' 4 GFP_NOWAIT
} >dropped.txt
says "${opening}woken 2 for order 4; \
of them 1 for order 4 by CPU\\x3a1\\x20\\x5bLOST\\x209\\x20E (GFP_NOWAIT), \
1 for order 4 by \\x5bLOST\\x209\\x20EVENTS\\x5d (GFP_NOWAIT); \
37 events lost to a full buffer; 2 lines unread" dropped.txt
echo 'CPU:0 [LOST EVENTS]' >uncounted.txt
says "${opening}at least 1 events lost to a full buffer" uncounted.txt

# Nothing says nothing.
: >none.txt
says "" none.txt

# A stand-in for the kernel's instances: mkdir makes one with its events
# (the newest of the three only where no file says this kernel lacks it),
# every option the script sets standing the other way and a FIFO for its
# pipe, and where a file asks it tells its caller to stop first; rmdir
# takes one away unless a file in it says something holds it
# open, or that the kernel refuses for another reason; gawk is the real
# one, which where a file asks stays a second after its counting ends.
instance=${here}/instances/kswapd-wakes
events=${instance}/events/vmscan
mkdir -p "${here}/instances" "${here}/bin"
real=$(command -v mkdir)
real=${real%/*}
cat >"${here}/bin/mkdir" <<EOF
#!${shell}
[[ \$1 == "${instance}" ]] || exec ${real}/mkdir "\$@"
[[ ! -e ${here}/stop-at-mkdir ]] || kill -TERM "\${PPID}"
${real}/mkdir "\$1" || exit 1
${real}/mkdir -p "\$1/options" "${events}/mm_vmscan_wakeup_kswapd" "${events}/mm_vmscan_kswapd_wake"
[[ -e ${here}/older-kernel ]] || ${real}/mkdir "${events}/mm_vmscan_kswapd_reclaim_fail"
for event in "${events}"/*; do
  echo 0 >"\${event}/enable"
done
for option in raw hex bin latency-format record-tgid verbose fields stacktrace userstacktrace; do
  echo 1 >"\$1/options/\${option}"
done
echo 0 >"\$1/options/irq-info"
echo 0 >"\$1/options/context-info"
${real}/mkfifo "\$1/trace_pipe"
EOF
cat >"${here}/bin/rmdir" <<EOF
#!${shell}
[[ \$1 == "${instance}" ]] || exec ${real}/rmdir "\$@"
if [[ -e \$1/held ]]; then
  echo "rmdir: failed to remove '\$1': Device or resource busy" >&2
  exit 1
fi
if [[ -e \$1/refused ]]; then
  echo "rmdir: failed to remove '\$1': Operation not permitted" >&2
  exit 1
fi
${real}/rm -r "\$1"
EOF
counts=$(command -v gawk)
cat >"${here}/bin/gawk" <<EOF
#!${shell}
[[ -e ${here}/slow-end ]] || exec ${counts} "\$@"
got=0
${counts} "\$@" || got=\$?
sleep 1
exit "\${got}"
EOF
chmod +x "${here}/bin/mkdir" "${here}/bin/rmdir" "${here}/bin/gawk"
export KSWAPD_WAKES_INSTANCE=${instance}
# The script with the stand-in's mkdir and rmdir before the real ones.
held=(env "PATH=${here}/bin:${PATH}" "${shell}" "${script}")

# until_said <words> <file>: the file holds the words within ten seconds.
until_said() {
  local tries
  for tries in {1..100}; do
    ! grep -qF -- "$1" "$2" || return 0
    sleep 0.1
  done
  wrong "after ${tries} looks $2 doesn't say '$1': $(<"$2")"
}

# starts <spell> <said> <errors>: the script holding the stand-in, its
# pipe open for this to write at 7. Opened to read as well, which waits
# for no reader: a holder whose reader never came is then told by the
# wait for its next line, in that wait's words.
starts() {
  : >"$2"
  KSWAPD_WAKES_EVERY=$1 "${held[@]}" run >"$2" 2>"$3" &
  holder=$!
  until_said "watching ${instance}" "$2"
  exec 7<>"${instance}/trace_pipe"
}

# ended <words>: the holder's code once it has ended, which it must within
# ten seconds.
ended() {
  local tries
  for tries in {1..100}; do
    kill -0 "${holder}" 2>/dev/null || break
    sleep 0.1
  done
  ! kill -0 "${holder}" 2>/dev/null || wrong "after ${tries} looks it still ran, $1"
  got=0
  wait "${holder}" || got=$?
}

# A holder that ended early is said by the failed write, not by this
# test's own death on a closed pipe.
trap '' PIPE

# It takes an instance a failed stop left, sets the shape of line it reads
# and the two sized events to sizes over a page, and says a spell's wakes
# when the spell ends, with no later event to bring the line.
"${here}/bin/mkdir" "${instance}"
touch "${instance}/left"
starts 2 said.txt errors.txt
[[ ! -e ${instance}/left ]] || wrong "it kept the instance a failed stop left"
[[ $(<"${instance}/buffer_size_kb") == 64 ]] || wrong "it left the buffer's size as it was made"
for option in raw hex bin latency-format record-tgid verbose fields stacktrace userstacktrace; do
  [[ $(<"${instance}/options/${option}") == 0 ]] || wrong "it left ${option} on"
done
for option in irq-info context-info; do
  [[ $(<"${instance}/options/${option}") == 1 ]] || wrong "it left ${option} off"
done
[[ $(<"${events}/mm_vmscan_wakeup_kswapd/filter") == "order > 0" ]] || wrong "wakes are unfiltered"
[[ $(<"${events}/mm_vmscan_kswapd_wake/filter") == "order > 0" ]] || wrong "runs are unfiltered"
for event in mm_vmscan_wakeup_kswapd mm_vmscan_kswapd_wake mm_vmscan_kswapd_reclaim_fail; do
  [[ $(<"${events}/${event}/enable") == 1 ]] || wrong "${event} is off"
done
grep -qF "doesn't say a run" said.txt && wrong "it said this kernel lacks an event it has"
grep -qF "a name is its program's own word" said.txt ||
  wrong "it didn't say whose word a name is: $(<said.txt)"
# Two wakes with nothing after them. A spell's end can fall between the
# two, so they are counted over every line said.
wake cargo 7 GFP_NOWAIT >two.txt
wake cargo 7 GFP_NOWAIT >>two.txt
printf '%s\n' "$(<two.txt)" >&7
until_said "for order 7 by cargo (GFP_NOWAIT)" said.txt
for _ in {1..100}; do
  both=0
  grep -oE 'woken [0-9]+ for order 7;' said.txt >both.txt || true
  while read -r _ some _; do
    both=$((both + some))
  done <both.txt
  ((both < 2)) || break
  sleep 0.1
done
((both == 2)) || wrong "two wakes with nothing after them were said as ${both}: $(<said.txt)"

# since_start: the hundredths of a second since the machine started, which
# no setting of the clock moves.
since_start() {
  local up
  read -r up _ </proc/uptime
  echo "$((10#${up/./}))"
}

# Wakes that keep coming, each sooner than a spell after the last, are
# still said a spell at a time: no wait for a line runs out here, so it
# is the clock's turning that brings the line. And a spell at a time is
# all: two lines are a spell apart at the least, so the time the wakes
# took holds one line for each whole spell in it and one more, however
# long a loaded machine made that time. A line at each turn of the
# clock's second would be four or more in these five seconds, not three.
steady_from=$(since_start)
for _ in {1..10}; do
  wake steady 8 GFP_NOWAIT >&7
  # A quarter of the spell, so that no wait runs out between two.
  sleep 0.5
done
# Counted before the time is read, so a line said between the two is in
# the time and not in the count.
steady=$(grep -cF "by steady (GFP_NOWAIT)" said.txt || true)
steady_for=$(($(since_start) - steady_from))
((steady > 0)) ||
  wrong "wakes that kept coming went unsaid while they came: $(<said.txt)"
((steady <= steady_for / 200 + 1)) ||
  wrong "wakes that kept coming for ${steady_for} hundredths of a second under a spell of two \
seconds were said in ${steady} lines, oftener than once a spell: $(<said.txt)"

# A line the time limit falls inside is one event, with its own size.
printf '   rust-analyzer-7   [003] ..... 1.5: mm_vmscan_wakeup_kswapd: nid=0 ord' >&7
# Longer than the spell, so the wait's end falls inside the line.
sleep 3
printf 'er=9 gfp_flags=GFP_NOWAIT\n' >&7
until_said "woken 1 for order 9; of them 1 for order 9 by rust-analyzer (GFP_NOWAIT)" said.txt
! grep -qF 'order ?' said.txt || wrong "half a line was read as a line: $(<said.txt)"

# A refusal to take the instance away that isn't for a holder is said in
# rmdir's own words, as a failure.
touch "${instance}/refused"
got=0
"${held[@]}" clear >/dev/null 2>refused.txt || got=$?
[[ ${got} == 1 ]] || wrong "a clearing the kernel refused exited ${got}, not 1"
grep -qF "Operation not permitted" refused.txt || wrong "a refused clearing said '$(<refused.txt)'"
rm "${instance}/refused"

# While it holds the instance, a second holder and a clearing are refused
# as busy and change nothing.
touch "${instance}/held"
got=0
"${held[@]}" run >/dev/null 2>&1 || got=$?
[[ ${got} == 75 ]] || wrong "a second holder exited ${got}, not 75"
got=0
"${held[@]}" clear >/dev/null 2>&1 || got=$?
[[ ${got} == 75 ]] || wrong "a clearing of a held instance exited ${got}, not 75"
[[ $(<"${events}/mm_vmscan_wakeup_kswapd/enable") == 1 ]] ||
  wrong "a refused clearing turned an event off"

# The pipe closing ends it with its own word and the code for a failure,
# the wakes of the spell it was in said first.
wake last 3 GFP_NOWAIT >&7
exec 7>&-
ended "its pipe closed"
[[ ${got} == 1 ]] || wrong "with its pipe closed it exited ${got}, not 1"
grep -qF "kswapd-wakes lost the kernel's pipe of events" errors.txt ||
  wrong "with its pipe closed it said '$(<errors.txt)'"
grep -qF "woken 1 for order 3; of them 1 for order 3 by last (GFP_NOWAIT)" said.txt ||
  wrong "its pipe closed with a wake unsaid: $(<said.txt)"

# With nothing holding it, a clearing removes the instance, and a second
# finds nothing to do.
rm "${instance}/held"
"${held[@]}" clear
[[ ! -e ${instance} ]] || wrong "a clearing left the instance"
"${held[@]}" clear

# Told to stop inside a spell, it says that spell's wakes and ends well.
starts 600 stopped.txt stopped-errors.txt
wake cargo 6 GFP_NOWAIT >&7
# Nothing says when cat has handed the line on; a second is ample.
sleep 1
kill -TERM "${holder}"
ended "told to stop"
exec 7>&-
[[ ${got} == 0 ]] || wrong "told to stop it exited ${got}, not 0: $(<stopped-errors.txt)"
grep -qF "woken 1 for order 6; of them 1 for order 6 by cargo (GFP_NOWAIT)" stopped.txt ||
  wrong "told to stop it left a wake unsaid: $(<stopped.txt)"
"${held[@]}" clear

# Told to stop a second time while it waits for its counting's last
# word, it still ends well with the spell said: the stand-in's gawk
# stays a second after its counting ends, and the second stop falls in
# that second.
touch "${here}/slow-end"
starts 600 twice.txt twice-errors.txt
wake cargo 6 GFP_NOWAIT >&7
# Nothing says when cat has handed the line on; a second is ample.
sleep 1
kill -TERM "${holder}"
# Inside the second the stand-in's gawk stays.
sleep 0.3
kill -TERM "${holder}"
ended "told to stop twice"
exec 7>&-
rm "${here}/slow-end"
[[ ${got} == 0 ]] || wrong "told to stop twice it exited ${got}, not 0: $(<twice-errors.txt)"
grep -qF "woken 1 for order 6; of them 1 for order 6 by cargo (GFP_NOWAIT)" twice.txt ||
  wrong "told to stop twice it left a wake unsaid: $(<twice.txt)"
"${held[@]}" clear

# A stop that comes before its reader has started still ends it well, and
# leaves no reader waiting on a pipe nothing will feed.
touch "${here}/stop-at-mkdir"
KSWAPD_WAKES_EVERY=600 "${held[@]}" run >early.txt 2>early-errors.txt &
holder=$!
ended "told to stop before its reader started"
[[ ${got} == 0 ]] || wrong "told to stop early it exited ${got}, not 0: $(<early-errors.txt)"
rm "${here}/stop-at-mkdir"
"${held[@]}" clear

# Its counting ended by anything else, it ends at once as a failure and
# waits for no wake.
starts 600 killed.txt killed-errors.txt
# The counting is looked for until it is there: started, it may not yet
# have become gawk.
killed=""
for _ in {1..100}; do
  for stat in /proc/[0-9]*/stat; do
    read -r pid name _ parent _ <"${stat}" 2>/dev/null || continue
    [[ ${parent} == "${holder}" && ${name} == "(gawk)" ]] || continue
    kill -KILL "${pid}" && killed=${pid}
  done
  [[ -z ${killed} ]] || break
  sleep 0.1
done
[[ -n ${killed} ]] || wrong "the holder has no counting to kill"
ended "its counting killed"
[[ ${got} == 1 ]] || wrong "with its counting killed it exited ${got}, not 1"
grep -qF "its counting ended with 137" killed-errors.txt ||
  wrong "with its counting killed it said '$(<killed-errors.txt)'"
# Its reader went with it, while its pipe is still open here: left, it
# would hold the instance open until the next wake. A second is given
# for the reader's end to show.
sleep 1
for words in /proc/[0-9]*/cmdline; do
  ! grep -qF "${instance}/trace_pipe" "${words}" 2>/dev/null ||
    wrong "with its counting killed it left its reader running"
done
exec 7>&-
"${held[@]}" clear

# A kernel without the newest event is still watched for the other two,
# and the line that opens the watch says what it won't hear.
touch "${here}/older-kernel"
starts 600 older.txt older-errors.txt
grep -qF "this kernel doesn't say a run that took nothing" older.txt ||
  wrong "on a kernel without the newest event it said '$(<older.txt)'"
for event in mm_vmscan_wakeup_kswapd mm_vmscan_kswapd_wake; do
  [[ $(<"${events}/${event}/enable") == 1 ]] || wrong "${event} is off on the older kernel"
done
kill -TERM "${holder}"
ended "told to stop on the older kernel"
exec 7>&-
[[ ${got} == 0 ]] || wrong "on the older kernel it exited ${got}, not 0: $(<older-errors.txt)"
"${held[@]}" clear
