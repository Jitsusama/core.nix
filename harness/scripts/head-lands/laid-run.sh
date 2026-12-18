#!/usr/bin/env bash
# One harness head, from pushed to ready's yes, as ONE run of the run
# road, on a run machine: lay.sh beside this lays it as a run folder's
# run.sh, its settings said before its text, and it runs there in that
# folder with no words. Its writer reads ./out/result.txt, whose first
# line opens GREEN, RED or NOT RUN, and merges its own head on GREEN.
#
#   HEAD_SHA=SHA BRANCH=NAME [HGATE_RUNTIME=PATH] bash laid-run.sh
#
# In turn, each step with a line in out/steps.txt and a log in out/:
#
#   clone   the repository, whole, as ./core, at origin's main
#   lists   that main's copy of waiting-lists.sh, beside this file
#           there, over what git makes of main and the head: three
#           of the repository's waiting lists, by the rules' own
#           scripts, before anything is built
#   tools   that main's changed-checks and merge-net built and put
#           first on the path; that main's copy of
#           scripts/hgate-run.sh taken, which is the gate
#   head    the branch checked out, held to the head and a clean tree
#   gate    the harness's whole gate at what git makes of main and the
#           head (hgate-run.sh told MAIN_SHA), in ./g1, and beside it
#   two     `nix-offload there --changed --here`, the checks the
#           change moved; both are waited for, so a writer hears of
#           both in one run, but for a gate that refuses the head
#           while the checks still build: those are stopped, since
#           the head that mends it is judged whole again, and its
#           writer hears in a minute what the checks took thirteen
#           to say. The two share the run's cores, a quarter told
#           to the checks and the rest to the gate, as said where
#           they are counted, below; the checks' builds are named
#           sixteen cores where the room told the run fewer
#   needs   `merge-net needs`; each VM test it names to run whole is
#           run whole, one after another
#   merged  only where origin's main has moved harness/ since the
#           gate's main: main's rules over what git makes of main and
#           the join (hgate-run.sh told MERGED=1 and that main), in a
#           folder of its own
#   ready   `merge-net ready HEAD`, told the gate's out and, where one
#           ran, the merged run's: the repository's own gate, which
#           writes its yes on the head where the host shows it
#
# Main lands a change a minute, so a gate's main is behind by its end.
# What that costs is paid here and not by the writer: where no merged
# run can weigh what main moved (both moved a path, or main moved a
# judge), or a gate's main moved a judge as it began, the gate runs
# again at what git makes of the head and main as it is by then, in
# ./g2 and then ./g3, twice at most, the checks built at the head
# standing; and where ready refuses and main has moved the folder
# again meanwhile, it is weighed and asked again, four asks at most.
# A join git can't make ends the run: only its writer mends that.
#
# So does a refusal for a held count the head itself raises past
# main's room, at the first one. On 18 December such a head was
# weighed four times in 72 minutes, refused each time for the same
# 32 lines against a room of 16. A weighing again is begun by main
# moving the folder, which says nothing of main's count: a fold that
# makes room lands anywhere in the repository, and may never come.
# The head's own fold is the one cure its writer holds, so the run
# says the count, the rise and the room and ends, and a writer who
# would wait for main's fold lays again once main counts few enough.
#
# So does a waiting list the head leaves other than what git makes
# of main and the head counts, before a lane begins. On 18 December
# a head took lines out of four files whose counts a list of the
# repository holds, and left the list: every lane passed, and the
# repository's gate refused it 26 minutes in, for a count git gives
# in seconds. waiting-lists.sh says which lists it reads and how; a
# list it can't read, and every end of it but a count that is off,
# is said in the steps and the run goes on as it did, so it refuses
# no head the run's end would pass.
#
# Each line of the steps is said in out/said.txt as well, which the
# road carries to the writer's seat as the run goes and the lay
# prints there: so the line of a refusal says ready's reason, where
# before it lay in the last ask's log alone, read at the run's end.
#
# It gates nothing the repository's gate doesn't: a yes another holder
# owes a head before the gate is its writer's to have, and nothing
# here asks anybody for one. Where ready's no is that no his-side
# reader has read the head yet, by ready's own words, the run asks
# ready again for fifteen minutes, since lay.sh told the writer at
# the lay to ask for that read while the run went: a read written
# meanwhile ends in a yes, where a run laid again would gate twenty
# minutes more. Any other no of his side ends the run at once, named
# in the result's first line, since no weighing again mends one.
# Where origin's main holds the head already, merged by another road
# as the run went, the run ends NOT RUN and says so.
#
# It ends 0 with GREEN where ready said yes, and 1 otherwise: RED
# where the head was judged and found wanting, NOT RUN where the
# machine or main's moves kept it from being judged, which is no
# word on the head. out/ holds each step's log, each gate's whole out
# as gateN/ and a merged run's as mergedN/, and rc.txt.
#
# Settings beside those, each a machine's or a test's to say:
# HEAD_LANDS_ORIGIN, the repository; HEAD_LANDS_PACKAGE, its folder
# the harness's gate judges, `harness` where unsaid; HEAD_LANDS_OWED,
# the seconds it asks ready again for a his-side read, 900 where
# unsaid, asked each fifteenth of them. What a run
# machine keeps (its tools' folders, its store's door, its account's
# git settings) is said by the machine that lays the run, in lines
# lay.sh writes ahead of this text, and nothing here names any.
set -uo pipefail
unset GIT_DIR GIT_WORK_TREE
export TZ=UTC
H=${HEAD_SHA:-}
BR=${BRANCH:-}
ORIGIN=${HEAD_LANDS_ORIGIN:-https://github.com/Jitsusama/core.nix.git}
PACKAGE=${HEAD_LANDS_PACKAGE:-harness}
# The most gates one run runs, and the most times it asks ready.
GATES=3
ASKS=4
OWED=${HEAD_LANDS_OWED:-900}
[[ -n $OWED && $OWED != *[!0123456789]* ]] || OWED=900
every=$((OWED / 15))
[[ $every -ge 1 ]] || every=1
here=$PWD
out=$here/out
mkdir -p "$out" || exit 1
: > "$out/steps.txt"
host=$(hostname 2> /dev/null) || host=unread

# A line of the steps, with the time it was said, and the same line
# in out/said.txt, which the road reads as the run goes: it appends
# each whole line there to a file at the writer's seat. So a line is
# one line of bytes any seat prints, under a thousand of them,
# whatever words of another program it holds, and is only added.
said() {
  local at line
  printf -v at '%(%FT%TZ)T' -1
  line=$(LC_ALL=C tr -cd '\040-\176' <<< "$*" | cut -c1-900)
  echo "$line, said $at" | tee -a "$out/said.txt" >> "$out/steps.txt"
}
# What a log holds is the head's to print, so no return or escape of
# its own reaches whoever reads the result, and each line is bounded.
plain() { tr -d '\000-\010\013-\037\177' | cut -c1-400; }
# Runs `$2…` as the step `$1`: its log, and a line of how it ended.
step() {
  local name=$1 began=$EPOCHSECONDS rc
  shift
  "$@" > "$out/$name.log" 2>&1 < /dev/null
  rc=$?
  said "$name rc=$rc in $((EPOCHSECONDS - began)) s"
  return "$rc"
}
# Ends the run: `$1` the first word of the result, `$2` why, and
# after them the steps and what each named log ends with.
ended() {
  local word=$1 why=$2 rc=1 log
  shift 2
  [[ $word != GREEN ]] || rc=0
  said "ended rc=$rc"
  {
    echo "$word: $why"
    echo "head-lands run for $H on $host"
    plain < "$out/steps.txt"
    for log in "$@"; do
      [[ -s $out/$log ]] || continue
      echo "-- the end of out/$log"
      tail -n 25 "$out/$log" | plain
    done
  } > "$out/result.txt"
  echo "rc=$rc" > "$out/rc.txt"
  cd "$here" && rm -rf core g[0-9] m[0-9]* lists
  exit "$rc"
}

[[ ${#H} == 40 && $H != *[!0123456789abcdef]* ]] ||
  ended "NOT RUN" "HEAD_SHA is '$H', no commit's whole id, so nothing was judged"
[[ $BR =~ ^[A-Za-z0-9_][A-Za-z0-9._/-]*$ ]] ||
  ended "NOT RUN" "BRANCH is '$BR', no branch's name, so nothing judged $H"

# The folder `$PACKAGE` as the commit `$1` holds it, in the clone,
# into `folder`: nothing where the commit holds none.
folder_at() { folder=$(git -C "$here/core" rev-parse --verify --quiet "$1:$PACKAGE") || folder=; }
# Origin's main as it is now, read into the clone and into `now`.
main_now() {
  git -C "$here/core" fetch --quiet --no-tags origin '+refs/heads/main:refs/remotes/origin/main' \
    >> "$out/clone.log" 2>&1
  now=$(git -C "$here/core" rev-parse --verify --quiet refs/remotes/origin/main)
}

step clone git clone --quiet "$ORIGIN" "$here/core" ||
  ended "NOT RUN" "the repository couldn't be cloned, which is the machine's or the host's and no word on the head" clone.log
cd "$here/core" || ended "NOT RUN" "the clone left no folder" clone.log
git checkout --quiet --detach refs/remotes/origin/main >> "$out/clone.log" 2>&1 ||
  ended "NOT RUN" "origin's main couldn't be checked out" clone.log
main=$(git rev-parse HEAD) || ended "NOT RUN" "origin's main couldn't be read in the clone" clone.log
# The waiting lists, before anything is built: main's own copy of the
# program, never the head's. It ends 1 only where a rule that passes
# at main fails at what git makes of main and the head, each count
# on a line of its log opening `lists: red: `, and the run ends
# there. A head origin's branch isn't at is refused below, unread.
lists() {
  local tip rc count line why=''
  local -a reds=()
  tip=$(git rev-parse --verify --quiet "refs/remotes/origin/$BR") || tip=
  [[ $tip == "$H" ]] || return 0
  if ! git cat-file blob "$main:$PACKAGE/scripts/head-lands/waiting-lists.sh" > "$here/waiting-lists.sh" 2>> "$out/clone.log"; then
    said "lists unread: origin's main $main holds no $PACKAGE/scripts/head-lands/waiting-lists.sh, so the run's end judges the waiting lists as it did"
    return 0
  fi
  step lists bash "$here/waiting-lists.sh" "$main" "$H" "$here/lists"
  rc=$?
  # What a line names is the tree's to print, so each is plain and bounded.
  grep -a '^lists: unread: ' "$out/lists.log" 2> /dev/null | LC_ALL=C tr -cd '\012\040-\176' | cut -c1-700 > "$out/lists.unread"
  grep -a '^lists: red: ' "$out/lists.log" 2> /dev/null | LC_ALL=C tr -cd '\012\040-\176' | cut -c1-700 > "$out/lists.red"
  mapfile -t reds < "$out/lists.red"
  if [[ $rc != 1 || ${#reds[@]} == 0 ]]; then
    [[ $rc == 0 ]] || said "lists unread: main's waiting-lists.sh ended $rc with no count named, which is no word on the head, so the run's end judges the waiting lists as it did"
    while IFS= read -r line; do said "lists ${line#lists: }"; done < "$out/lists.unread"
    return 0
  fi
  count=0
  for line in "${reds[@]:0:4}"; do
    count=$((count + 1))
    why+="${why:+; }($count) ${line#lists: red: }"
  done
  [[ ${#reds[@]} -le 4 ]] || why+="; and $((${#reds[@]} - 4)) more, each on a line below"
  said "lists refused the head before a lane began: $why"
  ended RED "the head leaves ${#reds[@]} count(s) of the repository's waiting lists other than what git makes of origin's main $main and the head counts, read before a lane began: $why. Write each as its line says, push and lay a run at that head" lists.log
}
lists
# Main's own tools, ahead of the machine's, which may be older.
if built=$(nix build --no-link --print-out-paths .#changed-checks .#merge-net 2> "$out/tools.log"); then
  for one in $built; do PATH=$one/bin:$PATH; done
  export PATH
  said "tools main's changed-checks and merge-net, built at $main"
else
  said "tools the machine's own: main's couldn't be built, out/tools.log says why"
fi
git cat-file blob "$main:$PACKAGE/scripts/hgate-run.sh" > "$here/hgate-run.sh" 2>> "$out/clone.log" ||
  ended "NOT RUN" "origin's main $main holds no $PACKAGE/scripts/hgate-run.sh, so there is no gate to run" clone.log
# The branch at the head, with nothing changed in its tree.
at_head() {
  local at dirty
  git checkout --quiet -b "$BR" --track "refs/remotes/origin/$BR" || return 1
  at=$(git rev-parse HEAD) || return 1
  dirty=$(git status --porcelain) || return 1
  [[ $at == "$H" && -z $dirty ]]
}
step head at_head ||
  ended RED "origin's $BR isn't at $H, or its tree isn't clean: push the head and lay a run at the one origin holds" head.log

# hgate-run.sh in the folder `$1`, its log `$2`, told `$3…` beside
# the head: its end is the run's own, and its out is copied to `$2`
# without `.log` once it ends.
kept_run() {
  local into=$1 log=$2 rc
  shift 2
  mkdir -p "$into"
  env HEAD_SHA="$H" BRANCH="$BR" NET='' MERGED='' HGATE_FOLDER="$into" HGATE_PACKAGE="$PACKAGE" \
    HGATE_ORIGIN="$ORIGIN" "$@" bash "$here/hgate-run.sh" > "$out/$log.log" 2>&1 < /dev/null
  rc=$?
  cp -r "$into/out" "$out/$log" 2> /dev/null
  return "$rc"
}
# The run's cores, shared between the two that run beside each other
# in them. A door holds a run to the cores it asked, which nproc
# says, and the kernel stalls every process of the run for the rest
# of each tenth of a second in which they took more. The gate's
# lanes and the checks' evaluations each sized themselves to the
# whole: on 18 December 2026, in runs held to 32 cores, the lanes
# kept about forty threads ready to run and sixteen evaluations
# thirty more, each run was stalled in every tenth of a second read,
# and a host that opens in 35 s took past the 90 s its test gives
# it, so one host case failed gate after gate. So the checks are
# told a quarter of the cores (CHANGED_CHECKS_CORES, of which
# changed-checks evaluates a chunk for each two) and the gate the
# rest (HARNESS_GATE_CORES, which its lanes are held to). A hold
# nproc can't say, or one of fewer than four cores, whose quarter is
# none, is shared by nobody: each is told nothing, as before.
hold=$(nproc 2> /dev/null) || hold=
checks_cores='' beside_checks=''
if [[ $hold =~ ^[1-9][0-9]*$ ]] && ((hold >= 4)); then
  checks_cores=$((hold / 4))
  beside_checks=$((hold - checks_cores))
fi
# The width of the checks' builds. A room tells a held run's nix how
# much it may build at once (NIX_CONFIG, its cores and max-jobs, the
# last of each being the one nix reads), from what the runs before it
# left of the machine and eight cores at least: a run let in to a
# full machine is told cores 4 and max-jobs 2, whatever it asked. On
# 18 December 2026 the checks of two runs told that took 1,281 and
# 1,438 s beside a gate of about 700 s, main moved under both, and
# each paid a whole run again; a run told sixteen cores of builds
# took 820 s, and one told 32 took 955 s. So a run told fewer than
# sixteen names its checks sixteen, four builds of four cores each:
# eight cores past the room's count on a full machine, for the build
# minutes, which the room's keeper has priced. A run told sixteen or
# more keeps it, a run told nothing is named nothing, and the gate
# keeps what the room told it, since the measure is of the checks.
CHECKS_BUILD_CORES=4
CHECKS_BUILDS_AT_ONCE=4
room_cores=$(sed -n 's/^ *cores *= *\([1-9][0-9]*\) *$/\1/p' <<< "${NIX_CONFIG-}" | tail -n 1)
room_builds=$(sed -n 's/^ *max-jobs *= *\([1-9][0-9]*\) *$/\1/p' <<< "${NIX_CONFIG-}" | tail -n 1)
checks_nix=''
if [[ -z $room_cores || -z $room_builds ]]; then
  said "builds: the room told nix no width, so the checks' builds are named none"
elif ((room_cores * room_builds < CHECKS_BUILD_CORES * CHECKS_BUILDS_AT_ONCE)); then
  named="cores $CHECKS_BUILD_CORES max-jobs $CHECKS_BUILDS_AT_ONCE"
  checks_nix="NIX_CONFIG=$NIX_CONFIG"$'\n'"cores = $CHECKS_BUILD_CORES"
  checks_nix+=$'\n'"max-jobs = $CHECKS_BUILDS_AT_ONCE"
  said "builds: the room told nix cores $room_cores max-jobs $room_builds," \
    "so the checks' builds are named $named"
else
  said "builds: the room told nix cores $room_cores max-jobs $room_builds," \
    "which the checks' builds keep"
fi
# The gate, as its run `$1`, at what git makes of the main `$2` and
# the head. Its end is the gate's own. It is told its share of the
# run's cores while the checks run beside it, and nothing once they
# have ended, when the cores are all its own.
gate() {
  local rc
  kept_run "$here/g$1" "gate$1" MAIN_SHA="$2" \
    ${beside_checks:+"HARNESS_GATE_CORES=$beside_checks"}
  rc=$?
  said "gate$1 rc=$rc at what git makes of main $2 and the head"
  return "$rc"
}
# What the gate's run `$1` says stopped it, on one line, into `why`.
stopped() {
  why=$(grep -a '^stopped: ' "$out/gate$1/result.txt" 2> /dev/null | tail -n 1 | plain) || why=
}
# Ends the process `$1` and all it started, the last started first.
fell() {
  local kids kid
  kids=$(pgrep -P "$1" 2> /dev/null) || kids=
  for kid in $kids; do fell "$kid"; done
  kill "$1" 2> /dev/null
}
# Ends the run for the gate's run `$gates`, which ended `$gated`
# other than 0 at the main `$gate_main`; `$1` opens why and `$2`,
# where there is one, closes it.
gate_failed() {
  local of="gate$gates"
  stopped "$gates"
  case $gated in
    94) ended RED "$1git makes no one tree of origin's main $gate_main and the head: take main in by one merge, mend what out/$of/conflict.txt names, push and lay a run at that head${2-}" "$of/result.txt" ;;
    96) ended "NOT RUN" "$1the gate judged nothing of the head in $gates run(s): $why" "$of/result.txt" ;;
    *) ended RED "$1the harness's gate ended $gated at what git makes of main $gate_main and the head${2-}" "$of/result.txt" "$of/check-failed.txt" "$of/test-host-failed.txt" ;;
  esac
}

gates=1
gate_main=$main
gate 1 "$gate_main" &
gating=$!
step two env ${checks_cores:+"CHANGED_CHECKS_CORES=$checks_cores"} \
  ${checks_nix:+"$checks_nix"} nix-offload there --changed --here &
checking=$!
wait "$gating"
gated=$?
# A gate that refuses the head while the checks still build ends the
# run there: the head that mends it is judged whole again.
if [[ $gated != 0 && $gated != 96 ]] && kill -0 "$checking" 2> /dev/null; then
  fell "$checking"
  wait "$checking"
  said "two stopped unwaited, the gate having refused the head"
  gate_failed "" "; the checks the change moved were stopped unwaited"
fi
wait "$checking"
two=$?
beside_checks=''
# A gate that judged nothing of the head, since main moved a judge as
# it began or the machine failed it, runs again on main as it now is.
while [[ $gated == 96 && $gates -lt $GATES ]]; do
  main_now || break
  gate_main=$now
  gates=$((gates + 1))
  gate "$gates" "$gate_main"
  gated=$?
done
# The checks the log `$1` says nix couldn't build, by their names on
# one line, into `failed`.
unbuilt() {
  failed=$(grep -ao "Cannot build '[^']*'" "$out/$1" 2> /dev/null |
    sed -e "s/'$//" -e 's/\.drv$//' -e 's/^.*\/[0-9a-z]*-//' | sort -u | tr '\n' ' ' | plain) || failed=
}
unbuilt two.log
if [[ $two != 0 && $gated != 0 ]]; then
  stopped "$gates"
  ended RED "the checks the change moved failed (two rc=$two: ${failed:-out/two.log names them}) and so did the gate (rc=$gated) $why" two.log "gate$gates/result.txt"
fi
[[ $two == 0 ]] ||
  ended RED "the checks the change moved failed (two rc=$two: ${failed:-out/two.log names them}); the harness's gate passed" two.log
[[ $gated == 0 ]] || gate_failed ""

step needs merge-net needs || ended RED "merge-net needs refused the head" needs.log
# The names on the lines under needs' own heading, until a line that
# opens with none. A line gives its leading names; where a note
# follows them the last is one main quarantines, built whole it keeps
# no pass, and ready says what that one owes.
awk '
  /run these VM tests whole before merging/ { on = 1; sub(/.*:/, ""); if (NF == 0) next }
  on && NF == 0 { on = 0 }
  on {
    if ($1 !~ /^[a-z0-9]+(-[a-z0-9]+)+$/) { on = 0; next }
    last = 0
    for (i = 1; i <= NF; i++) { if ($i !~ /^[a-z0-9]+(-[a-z0-9]+)+$/) break; last = i }
    for (i = 1; i <= last; i++) if (last == NF || i < last) print $i
  }' "$out/needs.log" > "$out/needs.names"
mapfile -t wholes < "$out/needs.names"
for name in "${wholes[@]}"; do
  step "vm-$name" nix-offload there --here . "checks.x86_64-linux.$name" ||
    ended RED "the VM test $name, which merge-net needs names to run whole, failed" "vm-$name.log"
done

# What ready's log `$1` says his side wants of the head, on one line
# into `owed`, nothing where its no is another's; and into `unread`
# whether that is a read nobody has written yet, which a reader the
# writer asked may write as the run waits. The words are merge-net's
# own (tools/merge-net/src/ready/pull/his_side.rs): where they
# change, a no of his side ends the run as any other no does.
his_side() {
  local line
  line=$(grep -a 'merge-net says no yes of [0-9a-f]* \(until a his-side reader has read\|while it would leave\)' \
    "$out/$1" 2> /dev/null | tail -n 1) || line=
  unread=
  [[ $line != *'until a his-side reader has read it:'*'GitHub holds no status named'* ]] || unread=1
  owed=$(plain <<< "$line" | cut -c1-300) || owed=
}

# Why ready refused, by its log `$1`, each on one line. Into `owes`,
# every held count the head itself raises past main's room: what the
# merge counts against the figure, the head's rise, main's own count
# and the room, with how many lines to fold and how low main's count
# must fall for the rise to fit; nothing where ready names no rise.
# Into `why`, those, or else how ready's refusal opens and the checks
# nix couldn't build. The words of a rise are merge-net's own
# (tools/merge-net/src/ready/merged/held.rs): where they change, a
# count is refused as any other no is, and weighed again as main moves.
refusal() {
  local rises name by at_main at_merge figure room
  rises=$(grep -aoE "[a-z0-9-]+ rises by [0-9]+ with this head, from [0-9]+ at origin's main to [0-9]+ at the merge, and that main[^:]* figure [0-9]+" "$out/$1" 2> /dev/null |
    sed -E "s/ rises by ([0-9]+) with this head, from ([0-9]+) at origin's main to ([0-9]+) at the merge.* figure ([0-9]+)\$/ \1 \2 \3 \4/" | sort -u) || rises=
  owes=
  while read -r name by at_main at_merge figure; do
    [[ -n $name ]] || continue
    room=$((figure > at_main ? figure - at_main : 0))
    owes+="${owes:+; }$name counts $at_merge at the merge against the held $figure: the head adds $by, main alone counts $at_main, room $room, so fold $((by - room)) of them or lay again once main counts $((figure > by ? figure - by : 0)) or under"
  done <<< "$rises"
  why=$owes
  [[ -z $why ]] || return 0
  why=$(grep -a '^merge-net: ' "$out/$1" 2> /dev/null | tail -n 1 | cut -c12-311 | plain) || why=
  unbuilt "$1"
  [[ -z $failed ]] || why+="${why:+ }(nix couldn't build ${failed% })"
}

asks=0
tried=0
weighed=0
owed_until=
while :; do
  main_now || ended "NOT RUN" "origin's main couldn't be read again before ready was asked" clone.log
  asked_at=$now
  if git -C "$here/core" merge-base --is-ancestor "$H" "$asked_at" 2> /dev/null; then
    ended "NOT RUN" "origin's main $asked_at holds the head already, merged by another road as this run went, so nothing is left to land and ready was asked no more"
  fi
  folder_at "$asked_at"
  theirs=$folder
  folder_at "$gate_main"
  merged_out=
  if [[ $theirs != "$folder" ]]; then
    # Main moved the folder since the gate's main: its rules over what
    # git makes of the two, or, where those can't weigh it, the gate
    # again at that main.
    weighed=$((weighed + 1))
    kept_run "$here/m$weighed" "merged$weighed" MAIN_SHA="$gate_main" MERGED=1
    rc=$?
    if [[ $rc == 0 ]]; then
      said "merged$weighed rc=0, main $asked_at having moved $PACKAGE/ since the gate's main $gate_main"
      merged_out=$here/m$weighed/out
    elif [[ $gates -lt $GATES ]]; then
      said "merged$weighed rc=$rc, which is no red: main's rules couldn't weigh what main $asked_at moved in $PACKAGE/ since the gate's main $gate_main, so the gate judges the head again at that main"
      gates=$((gates + 1))
      gate_main=$asked_at
      gate "$gates" "$gate_main"
      gated=$?
      [[ $gated == 0 ]] || gate_failed "main moved past the head as the run went, and "
      continue
    else
      said "merged$weighed rc=$rc, main $asked_at having moved $PACKAGE/ since the gate's main $gate_main, with no gate left to run"
      ended "NOT RUN" "main moved $PACKAGE/ past each of $gates gates as the run went, and no merged run could weigh the last move: lay a run again, which begins on main as it then is" "merged$weighed/result.txt"
    fi
  fi
  asks=$((asks + 1))
  if HARNESS_GATE_OUT=$here/g$gates/out HARNESS_MERGED_OUT=$merged_out \
    step "ready$asks" merge-net ready "$H"; then
    ended GREEN "ready's yes is written on $H, gated at what git makes of main $gate_main and the head; merge it within the hour the yes stands" "ready$asks.log"
  fi
  his_side "ready$asks.log"
  if [[ -n $unread ]]; then
    if [[ -z $owed_until ]]; then
      owed_until=$((EPOCHSECONDS + OWED))
      said "ready$asks said no yes only for want of a his-side reader's read, so ready is asked again each $every s for $OWED s, for one written meanwhile"
    fi
    [[ $EPOCHSECONDS -lt $owed_until ]] ||
      ended RED "the gate and the checks passed, and ready's one no is that no his-side reader has read the head, in the $OWED s this run asked again too: ask one to read $H, as the end of out/ready$asks.log says how, and once its yes is written lay a run at the same head with a fourth word, as 2" "ready$asks.log"
    sleep "$every"
    continue
  fi
  [[ -z $owed ]] ||
    ended RED "the gate and the checks passed, and ready's no is his side's, which no run laid again mends: $owed" "ready$asks.log"
  refusal "ready$asks.log"
  if [[ -n $owes ]]; then
    said "ready$asks refused for a count the head itself raises, so the run ends here: $owes"
    ended RED "the gate and the checks passed, and ready's no is a count the head itself raises, which the run weighs no more as main moves: $owes. Fold the lines in the head, push and lay a run at that head; or, once main's own count has fallen that far, lay a run at the same head with a fourth word, as 2" "ready$asks.log"
  fi
  tried=$((tried + 1))
  main_now || now=$asked_at
  folder_at "$now"
  if [[ $tried -ge $ASKS || $folder == "$theirs" ]]; then
    said "ready$asks refused${why:+: $why}"
    ended RED "merge-net ready refused the head${why:+: $why}; out/ready$asks.log says it whole" "ready$asks.log"
  fi
  said "ready$asks refused${why:+: $why}; main moved $PACKAGE/ again meanwhile, from $asked_at to $now, so it is weighed and asked again"
done
