# shellcheck shell=bash
# How a merge gate runs a head's lanes beside each other on a cloud
# room. lent-check-gate.sh and host-gate.sh source it after
# gate-objects.sh and gate-here.sh, whose store, gate_home, gate_said,
# gate_here and gate_tools it reads.
#
# Until 18 December 2026 a room's gate ran a head's lanes in turn: the
# unit tests the change reaches, then the process tests it reaches,
# then test:host. One head's gate took 2416 s that way on a room of 16
# cores (1334 s, 80 s and 869 s, and about 133 s for Biome, the counts
# and the rules), in an hour when main took about sixty merges, so a
# pass went stale before it could be handed on.
#
# So where the room has the cores, lent-check-gate.sh starts three
# lanes at once (gate_lanes):
#
# - `unit`: the unit tests the change reaches, which the head's own
#   scripts/lent-check-run.sh runs, and nothing else, where it is told
#   LENT_CHECK_LANE=unit;
# - `rest`: the rest of that check, told LENT_CHECK_LANE=rest: the
#   type check, knip, the process tests the change reaches, the rules
#   under tests/package and the load check;
# - `host`: host-gate.sh beside this file, started as a lane
#   (HARNESS_GATE_LANE): it decides whether test:host is owed as it
#   always does, runs it where it is, says which in the file named,
#   and writes no pass.
#
# Each lane is a run of gate_here's own, so each has a checkout and a
# temporary folder of its own, and under that folder a home and a
# runtime folder of its own (GATE_LANE_OWN): no lane reads or writes
# what another keeps under the account's. What the lanes ask together
# is held to the cores the gate has (gate_lanes_allot), a file of the
# unit tests or of the rest weighed at one core and a file of
# test:host at two, so the gate asks no more of its cores at once
# than there are: the rest takes four files, the unit tests a
# quarter of the cores and never fewer than four, test:host a file
# for each two of what that leaves, and the unit tests what
# test:host could not use, a file for each two cores at most. The
# unit tests are named a count only where the head's
# vitest.config.ts reads one (PI_UNIT_WORKERS), and run four where
# it doesn't, as every run of them had until then: on 17 December
# one gate's unit tests ran 1,300 s on four workers while twelve of
# the room's sixteen cores stood idle. A room of fewer than
# GATE_LANES_FEWEST_CORES runs them in turn, as before, and so does a
# head whose lent-check-run.sh names no lane, as one cut before this
# is: its check would run whole in each.
#
# The host lane is started first, and says the moment it starts
# test:host here on a runtime (gate_lane_starts). Only then is the
# rest lane told to leave test:host's own files to it
# (LENT_CHECK_HOSTED, which the head's lent-check-run.sh reads): the
# rest ran the host's whole suites among the process files a change
# reaches wherever the gate named a runtime, beside a test:host that
# ran them too, and one gate's rest took 1,904 s so on 18 December
# 2026 for 652 s of test:host. Where the host lane says none is owed,
# refuses, or takes a keeper's run, the rest lane is told nothing and
# runs them as before, and so it is for a head whose lent-check-run.sh
# doesn't name that word. Nothing is green by the rest lane alone:
# the host lane that said it starts ends 0 only where test:host does.
#
# The first lane to end other than 0 stops the others, so a head the
# type check refuses in a minute doesn't hold the room for the unit
# lane's twenty. A lane is stopped by its processes, read from /proc:
# the lanes stay in the gate's own process group, so whatever stops
# the gate by its group stops them as it always did, and a lane that
# hasn't gone GATE_LANE_STOPS_WITHIN_SECONDS after it was asked to is
# killed outright, its checkout left for a later run's sweep
# (gate_here_sweep).
#
# It changes nothing a gate lets by. Every lane must end 0, as each
# check had to in turn. Once they have, lent-check-gate.sh hands on to
# host-gate.sh as before, with the word that test:host passed beside
# the check at this commit on this runtime (HARNESS_GATE_HOSTED).
# host-gate.sh asks origin for main anew and decides again whether
# test:host is owed, and takes the word only for the commit and the
# runtime it would run on: where the lane found none owed and the last
# gate finds it is, as after a landing between the two, that gate runs
# test:host itself. The word is the account's to forge, as a pass is
# (gate-objects.sh).

# What this reads of the gate that sources it, each kept as that gate
# has it and named here so a reader, and shellcheck, find it: the
# commits judged and asked of and the folders the gate keeps
# (gate-objects.sh and gate-here.sh), the words a run here goes after
# (gate_tools_here), and the head as its writer named it
# (lent-check-gate.sh).
head_id=${head_id-} asked_id=${asked_id-} sha=${sha-}
gate_home=${gate_home-} gate_said=${gate_said-}
declare -a gate_tools

# The one word that puts the lanes back in turn: `beside` runs them at
# once where they fit, and any other word never does.
GATE_LANES=beside

# The fewest cores a room runs the lanes beside each other on: the
# unit lane's four workers, the rest's four and four files of
# test:host at two cores each, half of what a room of that size runs
# at once in turn.
GATE_LANES_FEWEST_CORES=16

# How many files the unit lane runs at once where no gate names a
# count, as vitest.config.ts caps it on any machine of eight cores or
# more (its MAX_WORKERS), and how many the rest of the check does: its
# process files, and the unit files among the rules, which that config
# caps the same.
GATE_LANE_UNIT_WORKERS=4
GATE_LANE_REST_WORKERS=4

# The cores a file of test:host is weighed at where the lanes' asks
# are summed: such a file starts hosts of its own, which is why
# host-gate.sh runs one for each two cores in turn. A file of the
# other two lanes is weighed at one. On 18 December 2026, in gates
# held to 32 cores, sixteen files of test:host kept 32 to 36 threads
# ready to run, twelve unit files twelve and the rest's four five.
GATE_LANE_HOST_FILE_CORES=2

# The one word that puts the unit lane's count back to four: `wider`
# has the gate name it more where the room has the cores and the
# head's config reads the count, and any other word never does. It
# stood at four for some hours of 18 December 2026: within the hour
# that twelve at once reached main, one host case timed out in
# test:host on four heads' gates, and each paid a whole gate again.
# The lanes then counted every file as one core, so twelve, four and
# sixteen filled a hold of 32 that test:host's sixteen filled alone,
# and the kernel stalled the run in seven of each ten tenths of a
# second. The sum (gate_lanes_allot) now holds what the lanes ask to
# the gate's cores under either word, so the wider lane asks nothing
# past them.
GATE_UNIT_WORKERS=wider

# The share of a gate's cores its unit lane claims before test:host
# takes its own, where the lane is named a count: a quarter. At four
# files the unit tests were the gate's length on a head that reaches
# every file, 1,156 and 1,182 s on 18 December 2026 beside a
# test:host of 709 s, and those runs met a main that had moved under
# them. test:host took 595 s at sixteen files and 850 s at eight, so
# it loses little by the files a quarter costs it: a gate given 36
# cores runs ten, four and eleven where it ran four, four and
# fourteen. A third would leave test:host three files on sixteen
# cores; a quarter leaves a room that small as it was.
GATE_LANE_UNIT_SHARE=4

# The one word that has the rest lane run test:host's files again
# beside it: `once` leaves them to a test:host the host lane started,
# and any other word never does.
GATE_HOST_FILES=once

# The most unit files a gate names at once, whatever the room: no
# room past 64 cores has run the lane wider.
GATE_LANE_UNIT_MOST=32

# How long a lane asked to stop is given before it is killed outright.
GATE_LANE_STOPS_WITHIN_SECONDS=30

# Where this gate, started as a lane, says what it did, and the word a
# gate was handed that test:host passed beside the check: the commit
# it ran at, a space, and the runtime it ran on. Both are
# taken out of the environment here, as gate-objects.sh takes a pass's
# folder, so no test a gate runs at the head starts a gate that reads
# either.
gate_lane_says=${HARNESS_GATE_LANE:-}
gate_hosted=${HARNESS_GATE_HOSTED:-}
unset HARNESS_GATE_LANE HARNESS_GATE_HOSTED

# The cores a gate was given of its room's, by whoever started it. A
# gate that came through a room's door is told what it asked the door
# for (gate-there-run.sh): the door lets other runs in by that, so it
# is all of the room such a gate's lanes may take, whatever the room
# has. A gate that a run starts beside other work in one hold is told
# its share of the hold (head-lands/laid-run.sh, which evaluates the
# checks a change moved beside it). No other gate is told a count.
gate_cores_asked=${HARNESS_GATE_CORES:-}
unset HARNESS_GATE_CORES

# Sets gate_lanes_cores, the cores the lanes' asks together are held
# to on a room of CORES: the room's, or what the gate was given of
# them where that is fewer.
gate_lanes_hold() {
  gate_lanes_cores=$1
  if [[ $gate_cores_asked =~ ^[1-9][0-9]*$ ]] && ((gate_cores_asked < gate_lanes_cores)); then
    gate_lanes_cores=$gate_cores_asked
  fi
}

# What a lane's run goes through, in its checkout, once gate_here has
# given it a temporary folder: a home and a runtime folder of its own
# under that folder, and no XDG folder of the gate's, so each falls
# under that home. pnpm keeps its store where it kept it, which under
# another home it would look for anew and fetch every package again.
GATE_LANE_OWN='store=$(pnpm store path 2> /dev/null) || store=
mkdir -p "$TMPDIR/home" "$TMPDIR/run" || exit 70
chmod 700 "$TMPDIR/run" || exit 70
export HOME=$TMPDIR/home XDG_RUNTIME_DIR=$TMPDIR/run
unset XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_CONFIG_HOME
if [[ $store =~ ^(/.*)/v[0-9]+$ ]]; then
  export pnpm_config_store_dir=${BASH_REMATCH[1]}
fi
exec "$@"'

# The words that run a command so, and the same where this gate is
# itself a lane, none otherwise: a gate asked in turn runs its check
# with the home it was given, as before.
gate_lane_own=(bash -c "$GATE_LANE_OWN" gate-lane-own)
gate_lane_mine=()
if [[ -n $gate_lane_says ]]; then gate_lane_mine=("${gate_lane_own[@]}"); fi

# gate_lane_done CODE WORDS...: where this gate was started as a lane,
# says WORDS in the file it was named and ends CODE; otherwise nothing.
# `unowed` where no test:host was owed, and `ran CODE RUNTIME` once it
# ran. A lane that ends having said nothing refused before either.
gate_lane_done() {
  local code=$1
  shift
  [[ -n $gate_lane_says ]] || return 0
  echo "$*" > "$gate_lane_says"
  exit "$code"
}

# gate_lane_starts WORDS...: where this gate was started as a lane,
# says WORDS, that test:host starts here and on which runtime, in a
# file beside the one it ends in, before the run is made; otherwise
# nothing. The gate that started the lanes waits for it, or for the
# lane's end, before it starts the check's two.
gate_lane_starts() {
  [[ -n $gate_lane_says ]] || return 0
  echo "$*" > "${gate_lane_says%.said}.starts"
}

# Sets gate_lane_unit, gate_lane_rest and gate_lane_host, the files
# each lane runs at once on CORES, so that what they ask together,
# a file of test:host weighed at GATE_LANE_HOST_FILE_CORES and any
# other at one, never passes CORES. CORES are a hold: where a room
# gives a run a share of its machine, the kernel stalls every process
# of the run for the rest of each tenth of a second in which they
# took more than the share, whatever stands idle on the machine. On
# 18 December the files were summed as one core each, so a gate
# given 32 of a machine's 96 ran twelve, four and sixteen, test:host
# alone asked the 32, the run was stalled in 7,270 of its 10,522
# tenths of a second, and a host that opens in 35 s took past the
# 90 s its test gives it, on gate after gate.
#
# The rest's is as named above, and the unit lane's four. test:host's
# is what those leave, a file for each two cores, at most what
# vitest.config.ts lets the machine run (MOST_PROCESS_WORKERS: sixteen
# from 64 cores, eight below). That config counts the machine's cores,
# and CORES are a run's share of them where the room gives it one, so
# the most is read from the machine's: a run given 32 of a machine's
# 96 ran sixteen files in turn, in 595 s where eight took 850 s on 18
# December. A count the gate's shell names (PI_HOST_WORKERS) holds
# the process files of both those lanes to it. Where the gate names
# the unit lane a count (gate_lane_widens), the lane claims its share
# of CORES first (GATE_LANE_UNIT_SHARE), test:host takes its files
# from what is then left, and the unit lane has what test:host could
# not use besides: a file for each two cores at most, and never past
# GATE_LANE_UNIT_MOST.
gate_lanes_allot() {
  local cores=$1 most=8 named=${PI_HOST_WORKERS:-} left machine claim
  machine=$(nproc --all 2> /dev/null) || machine=$cores
  [[ $machine =~ ^[1-9][0-9]*$ ]] || machine=$cores
  if ((machine >= 64)); then most=16; fi
  gate_lane_unit=$GATE_LANE_UNIT_WORKERS
  gate_lane_rest=$GATE_LANE_REST_WORKERS
  [[ $named =~ ^[1-9][0-9]*$ ]] || named=$most
  if ((gate_lane_rest > named)); then gate_lane_rest=$named; fi
  gate_lane_widens
  if [[ -n $gate_lane_wider ]]; then
    claim=$((cores / GATE_LANE_UNIT_SHARE))
    if ((claim > GATE_LANE_UNIT_MOST)); then claim=$GATE_LANE_UNIT_MOST; fi
    if ((claim > gate_lane_unit)); then gate_lane_unit=$claim; fi
  fi
  gate_lane_host=$(((cores - gate_lane_unit - gate_lane_rest) / GATE_LANE_HOST_FILE_CORES))
  if ((gate_lane_host > most)); then gate_lane_host=$most; fi
  if ((gate_lane_host > named)); then gate_lane_host=$named; fi
  if [[ -n $gate_lane_wider ]]; then
    left=$((cores - gate_lane_host * GATE_LANE_HOST_FILE_CORES - gate_lane_rest))
    if ((left > cores / 2)); then left=$((cores / 2)); fi
    if ((left > GATE_LANE_UNIT_MOST)); then left=$GATE_LANE_UNIT_MOST; fi
    if ((left > gate_lane_unit)); then gate_lane_unit=$left; fi
  fi
}

# Sets gate_lane_wider to 1 where the gate names the unit lane of
# head_id a count, and to nothing where the lane runs its four: the
# gate's word says wider, and the head's own vitest.config.ts names
# the variable a gate says the count in. A head cut before the config
# read it would run four whatever it was named, and its lane's line
# would say a count it never ran with.
gate_lane_widens() {
  local config
  gate_lane_wider=""
  [[ $GATE_UNIT_WORKERS == wider ]] || return 0
  config=$(stored cat-file blob "$head_id:vitest.config.ts" 2> /dev/null) || config=
  if [[ $config == *PI_UNIT_WORKERS* ]]; then gate_lane_wider=1; fi
}

# Sets gate_lane_left to 1 where the rest lane of head_id is told to
# leave test:host's files to test:host, and to nothing where it runs
# them itself: the gate's word says once, the host lane has said that
# test:host starts, and the head's own lent-check-run.sh names the
# variable it is told in. A head cut before that would run them
# whatever it was told, and its lane's line would say otherwise.
gate_lane_leaves() {
  local check
  gate_lane_left=""
  [[ $GATE_HOST_FILES == once && -e $gate_lanes_folder/host.starts ]] || return 0
  check=$(stored cat-file blob "$head_id:scripts/lent-check-run.sh" 2> /dev/null) || check=
  if [[ $check == *LENT_CHECK_HOSTED* ]]; then gate_lane_left=1; fi
}

# Sets gate_lanes_why to why the lanes of head_id run in turn on this
# room of CORES, or to nothing where they run beside each other.
gate_lanes_fit() {
  local room=$1 cores check
  gate_lanes_hold "$room"
  cores=$gate_lanes_cores
  gate_lanes_why=""
  if [[ $GATE_LANES != beside ]]; then
    gate_lanes_why="the gate's word for its lanes is $GATE_LANES (GATE_LANES in gate-lanes.sh)"
  elif ((cores < room && cores < GATE_LANES_FEWEST_CORES)); then
    gate_lanes_why="the gate was given $cores of this room's $room cores, and the lanes beside each other take $GATE_LANES_FEWEST_CORES"
  elif ((cores < GATE_LANES_FEWEST_CORES)); then
    gate_lanes_why="this room has $cores cores, and the lanes beside each other take $GATE_LANES_FEWEST_CORES"
  elif [[ ! -r /proc/$$/task/$$/children ]]; then
    gate_lanes_why="this machine's /proc names no process's children, which a lane is stopped by"
  else
    check=$(stored cat-file blob "$head_id:scripts/lent-check-run.sh" 2> /dev/null) || check=
    if [[ $check != *LENT_CHECK_LANE* ]]; then
      gate_lanes_why="its own scripts/lent-check-run.sh names no lane, as one cut before the lanes ran beside each other is, so the check would run whole in each"
    fi
  fi
}

# The folder the lanes under way say how they ended in, each lane's
# process, and when each began.
gate_lanes_folder=""
declare -A gate_lane_pid=()
declare -A gate_lane_began=()

# Whether the process PID still runs: a child that has ended and isn't
# yet waited for is there still, as a zombie, and runs nothing.
gate_lane_runs() {
  local stat
  { stat=$(< "/proc/$1/stat"); } 2> /dev/null || return 1
  [[ ${stat##*) } != Z* ]]
}

# Adds the pid of every process under PID to the array gate_lane_kids.
gate_lane_kids=()
gate_lane_under() {
  local pid=$1 kids kid
  kids=$(cat "/proc/$pid/task/"*/children 2> /dev/null) || kids=
  for kid in $kids; do
    gate_lane_kids+=("$kid")
    gate_lane_under "$kid"
  done
}

# Asks each lane's process after the signal HOW, and every process
# under it, to end.
gate_lanes_signal() {
  local how=$1 pid
  shift
  for pid in "$@"; do
    gate_lane_kids=()
    gate_lane_under "$pid"
    kill "-$how" "$pid" ${gate_lane_kids[@]+"${gate_lane_kids[@]}"} 2> /dev/null || true
  done
}

# Stops the lanes whose processes are named, and waits until each has
# ended: asked first, and killed outright where one still runs
# GATE_LANE_STOPS_WITHIN_SECONDS on.
gate_lanes_stop() {
  local pid waited=0 left=("$@") still
  [[ $# -gt 0 ]] || return 0
  gate_lanes_signal TERM "$@"
  while [[ ${#left[@]} -gt 0 ]] && ((waited < GATE_LANE_STOPS_WITHIN_SECONDS * 5)); do
    still=()
    for pid in "${left[@]}"; do
      # A look in a loop, five times a second, for a lane's end.
      if gate_lane_runs "$pid"; then still+=("$pid"); fi
    done
    left=(${still[@]+"${still[@]}"})
    [[ ${#left[@]} -eq 0 ]] || sleep 0.2
    waited=$((waited + 1))
  done
  if [[ ${#left[@]} -gt 0 ]]; then gate_lanes_signal KILL "${left[@]}"; fi
  for pid in "$@"; do wait "$pid" 2> /dev/null || true; done
}

# Stops whatever lanes still run and takes their folder away. The gate
# calls it from its EXIT trap, so a gate that is stopped leaves no lane
# running and no checkout of one.
gate_lanes_clear() {
  local pids=()
  if [[ ${#gate_lane_pid[@]} -gt 0 ]]; then pids=("${gate_lane_pid[@]}"); fi
  gate_lanes_stop ${pids[@]+"${pids[@]}"}
  gate_lane_pid=()
  [[ -z $gate_lanes_folder ]] || rm -rf "$gate_lanes_folder"
  gate_lanes_folder=""
}

# gate_lane_start NAME WORDS...: starts WORDS as the lane NAME, beside
# this shell. Once they end it says in the lanes' folder how: their
# exit, the seconds they took and the machine's load over the last
# minute. A lane asked to stop ends 143 having said nothing, its
# checkout and scratch gone with it.
gate_lane_start() {
  local name=$1
  shift
  gate_lane_began[$name]=$SECONDS
  (
    trap 'gate_here_clear' EXIT
    trap 'exit 143' TERM INT HUP
    began=$SECONDS
    ended=0
    "$@" || ended=$?
    load=$(cut -d' ' -f1 /proc/loadavg 2> /dev/null) || load=unread
    echo "$ended $((SECONDS - began)) $load" > "$gate_lanes_folder/$name.ended"
    exit "$ended"
  ) &
  gate_lane_pid[$name]=$!
}

# host-gate.sh, started as the lane that runs test:host where it is
# owed, PI_HOST_WORKERS files at once: what it says of itself goes to
# the lanes' folder, and what test:host said where it always did.
gate_lane_host_gate() {
  env HARNESS_GATE_LANE="$gate_lanes_folder/host.said" PI_HOST_WORKERS="$gate_lane_host" \
    bash "$(dirname "${BASH_SOURCE[0]}")/host-gate.sh" "$asked_id" \
    > "$gate_lanes_folder/host.log" 2>&1
}

# gate_lanes SAID BASE CORES: runs the lanes of head_id beside each
# other on this room of CORES, against BASE, all the check says to
# SAID, and comes back once every lane has ended 0: gate_held is then
# what the check's two lanes held against the base between them, as
# read_held reads each, and HARNESS_GATE_HOSTED is in the environment
# where test:host passed. Where a lane ended otherwise it says which,
# with the end of what that lane said, and ends the gate 1. It is
# lent-check-gate.sh's alone to call, whose read_held, sha and
# asked_id it reads.
gate_lanes() {
  local said=$1 base=$2 room=$3 cores rest_said=${1%.log}-rest.log
  local hosted=$gate_said/$asked_id.test-host.log
  local name pid code took load failed="" began=$SECONDS
  local live=(unit rest host) still word=() first second ran_on how left
  local -A ended=() seconds=() loads=() at_once=()
  if ! gate_lanes_folder=$(mktemp -d "$gate_home/lanes.XXXXXX"); then
    echo "lent-check-gate: no folder could be made under $gate_home for the lanes to say how they ended in, so nothing was checked." >&2
    exit 1
  fi
  gate_lanes_hold "$room"
  cores=$gate_lanes_cores
  if ((cores < room)); then
    echo "lent-check-gate: this room has $room cores, and the gate was given $cores of them, which what its lanes ask together is held to"
  fi
  gate_lanes_allot "$cores"
  at_once=([unit]=$gate_lane_unit [rest]=$gate_lane_rest [host]=$gate_lane_host)
  echo "lent-check-gate: its lanes run beside each other on $cores cores: the unit tests it reaches $gate_lane_unit files at once, the rest of the check $gate_lane_rest, and test:host $gate_lane_host where it is owed"
  rm -f "$rest_said" "$hosted"
  # The host lane first, and its first word or its end: whether
  # test:host starts here, which takes a few seconds to tell.
  gate_lane_start host gate_lane_host_gate
  until [[ -e $gate_lanes_folder/host.starts || -e $gate_lanes_folder/host.said ||
    -e $gate_lanes_folder/host.ended ]] || ! gate_lane_runs "${gate_lane_pid[host]}"; do
    sleep 0.1
  done
  gate_lane_leaves
  gate_lane_start unit gate_here "$said" ${gate_tools[@]+"${gate_tools[@]}"} \
    env -u PI_UNIT_WORKERS -u LENT_CHECK_HOSTED LENT_CHECK_INSIDE=1 LENT_CHECK_LANE=unit \
    ${gate_lane_wider:+"PI_UNIT_WORKERS=$gate_lane_unit"} \
    "${gate_lane_own[@]}" bash scripts/lent-check-run.sh "$base"
  gate_lane_start rest gate_here "$rest_said" ${gate_tools[@]+"${gate_tools[@]}"} \
    env -u PI_UNIT_WORKERS -u LENT_CHECK_HOSTED LENT_CHECK_INSIDE=1 LENT_CHECK_LANE=rest \
    PI_HOST_WORKERS="$gate_lane_rest" ${gate_lane_left:+"LENT_CHECK_HOSTED=1"} \
    "${gate_lane_own[@]}" bash scripts/lent-check-run.sh "$base"

  # Each lane as it ends; the first to end other than 0 stops the rest.
  while [[ ${#live[@]} -gt 0 ]]; do
    wait -n 2> /dev/null || true
    still=()
    for name in "${live[@]}"; do
      pid=${gate_lane_pid[$name]}
      if [[ ! -e $gate_lanes_folder/$name.ended ]] && gate_lane_runs "$pid"; then
        still+=("$name")
        continue
      fi
      code=0
      wait "$pid" 2> /dev/null || code=$?
      unset "gate_lane_pid[$name]"
      took=$((SECONDS - gate_lane_began[$name]))
      load=unread
      if [[ -e $gate_lanes_folder/$name.ended ]]; then
        read -r code took load < "$gate_lanes_folder/$name.ended" || true
      fi
      ended[$name]=$code
      seconds[$name]=$took
      loads[$name]=$load
      [[ $code == 0 || -n $failed ]] || failed=$name
    done
    live=(${still[@]+"${still[@]}"})
    if [[ -n $failed && ${#live[@]} -gt 0 ]]; then
      gate_lanes_stop "${gate_lane_pid[@]}"
      for name in "${live[@]}"; do
        unset "gate_lane_pid[$name]"
        ended[$name]=stopped
        seconds[$name]=$((SECONDS - gate_lane_began[$name]))
      done
      live=()
    fi
  done

  # What the host lane said it did, where it said: `unowed`, or `ran`,
  # how test:host ended and the runtime it ran on.
  if [[ -e $gate_lanes_folder/host.said ]]; then
    read -r -a word < "$gate_lanes_folder/host.said" || true
  fi
  for name in unit rest host; do
    if [[ ${ended[$name]} == stopped ]]; then
      echo "lent-check-gate: lane $name, ${at_once[$name]} at once: stopped after ${seconds[$name]} s, since lane $failed had failed"
    elif [[ $name == host && ${word[0]-} == unowed ]]; then
      echo "lent-check-gate: lane host: no test:host was owed, which took ${seconds[$name]} s to tell"
    elif [[ $name == host && ${word[0]-} != ran ]]; then
      echo "lent-check-gate: lane host: host-gate ended ${ended[$name]} in ${seconds[$name]} s before any test:host ran"
    else
      # What the rest lane said it left to test:host, where it was
      # told to: how many files, and under which folders, as the
      # first such line of its words says.
      left=""
      if [[ $name == rest && -n $gate_lane_left ]]; then
        left=$(sed -n '/^lent-check-run: \([0-9][0-9]*\) process files this change reaches are left to test:host, which its gate runs beside this lane: \(.*\)$/{s//\1 files left to test:host: \2/p;q;}' "$rest_said" 2> /dev/null) || left=
        left=", ${left:-an unread count of files left to test:host}"
      fi
      echo "lent-check-gate: lane $name, ${at_once[$name]} at once: ended ${ended[$name]} in ${seconds[$name]} s, load ${loads[$name]}$left"
    fi
  done
  echo "lent-check-gate: the lanes took $((SECONDS - began)) s beside each other"

  # The end of what the lane that failed said, before the rest's words
  # join the unit lane's in the one file a refusal names.
  case $failed in
    unit) gate_here_said "$said" >&2 ;;
    rest) gate_here_said "$rest_said" >&2 ;;
    host)
      if [[ ${word[0]-} == ran ]]; then
        gate_here_failed "$hosted" >&2
        gate_here_twice "$hosted" "$sha" >&2 || true
      else
        gate_here_said "$gate_lanes_folder/host.log" >&2
      fi
      ;;
    *) ;;
  esac
  gate_held=""
  if [[ -z $failed ]]; then
    read_held "$said"
    first=$gate_held
    gate_held=""
    read_held "$rest_said"
    second=$gate_held
    # Nothing was held only where neither lane ran the base's own
    # checkout, and a lane that said neither leaves the word unsaid.
    gate_held=""
    if [[ $first == nothing && $second == nothing ]]; then
      gate_held=nothing
    elif [[ -n $first && -n $second ]]; then
      gate_held=run
    fi
  fi
  if [[ -e $rest_said ]]; then
    {
      echo "lent-check-gate: the rest of the check, run beside the unit tests, said:"
      cat "$rest_said"
    } >> "$said"
    rm -f "$rest_said"
  fi
  gate_lanes_clear

  case $failed in
    "") ;;
    host)
      if [[ ${word[0]-} == ran ]]; then
        ran_on=${word[2]-}
        how=${word[1]-}
        echo "lent-check-gate: test:host, run here beside the check at $sha on ${ran_on:-a runtime the lane left unnamed}, ended ${how:-${ended[host]}}, so it doesn't merge." >&2
        echo "All it said is in $hosted." >&2
      else
        echo "lent-check-gate: host-gate, started beside the check, refused $sha before any test:host ran, so it doesn't merge; above says why." >&2
      fi
      exit 1
      ;;
    *)
      name="unit tests"
      [[ $failed == unit ]] || name="rest, past its unit tests,"
      echo "lent-check-gate: the check's $name run here at $sha against $base ended ${ended[$failed]}, so it doesn't merge." >&2
      echo "All it said is in $said." >&2
      exit 1
      ;;
  esac
  if [[ ${word[0]-} == ran && ${word[1]-} == 0 && -n ${word[2]-} ]]; then
    export HARNESS_GATE_HOSTED="$asked_id ${word[2]}"
  fi
}
