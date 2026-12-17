# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails
# gives what fails its comparison.
# A room's launcher (run-as-worker.sh, $1), with stop-worker-runs.sh ($2)
# as its stopper, ends a stopped run (HBZALA b50583fe). A stand-in sudo
# takes no signal of the group, as root's takes none of the node's
# account, and starts the command in a session of its own, as use_pty
# does. The launcher is started as mycelium starts a run, leading a
# group of its own, which a stop is sent to: the terminate signal. Held:
# the run's words, output, input and exit pass as an exec's would; a
# run that ends at the terminate signal is gone at once, and one that
# says nothing and sets it aside is gone, with what it began, within
# mycelium's ten seconds; what a run left behind in a session its sudo
# began, or in its group of a session it shares, its parent gone, goes
# too, as does one left TERM-deaf by a run that ends at the signal, and
# one named with a line's end; a stop that falls as the run is forked,
# before its pid is known, or before sudo has started the command,
# still ends it, while a run in another group of a session it shares,
# as a sudo with no terminal begins none of its own, lives on with what
# it left; an interrupt sent to the launcher alone is sudo's to pass on,
# so the launcher outlasts it; a launcher that became sudo, as it was,
# leaves the run going, so the stand-in is the fault; what a run
# detached into a session of its own, deaf to the signal, its parent
# and sudo gone, is killed at the grace's end where the stopper is given
# the run's scope listing it, and lives on where it isn't; a run held
# in a scope of its own, made in the node's slice and bound to the
# node's unit, has the scope ended nine seconds into its stop and not
# before, its stopper hung, its launcher's group killed and its
# writer told to end, and the writer leaves once the scope is gone;
# and the stopper takes one pid alone, and a run's own scope after it.
set -o errexit
set -o nounset
set -o pipefail

launcher=$1
stopper=$2
here=${PWD}
fail() {
  echo "a room's run $1" >&2
  exit 1
}

mkdir -p bin
cat >bin/sudo <<'EOF'
[[ "${1-}" == -n && "${2-}" == -u && "${4-}" == -- ]] || exit 64
shift 4
trap : TERM INT HUP
setsid "$@" <&0 &
child=$!
while [[ -e "/proc/${child}" ]]; do
  wait "${child}" || true
done
ended=0
wait "${child}" || ended=$?
exit "${ended}"
EOF
# shellcheck disable=SC2016 # The stand-in's own words, read as written.
sed 's/^setsid "\$@"/"$@"/' bin/sudo >bin/bare-sudo
grep -q '^"$@" <&0 &$' bin/bare-sudo || fail "stand-in sudo has no setsid for its bare one to drop"
printf '%s\n' 'exec "$@"' >bin/level
printf 'exec %q %q "$@"\n' "${BASH}" "${stopper}" >bin/stop
# The journal's stand-in, as logger is called, keeping each line.
cat >bin/say <<EOF
printf '%s\\n' "\$*" >>"${here}/said"
EOF
# The launcher as nixos.nix, beside this, lays it, naming the stand-ins (sudo, or $2),
# and one that became sudo at its end, as it did before.
laid() {
  printf '%s\n' \
    "sudo=${here}/bin/${2:-sudo}" "level=${here}/bin/level" "cut=${here}/bin/level" \
    "treeCut=${here}/no-cut" "session=" "sessionLevel=" "besideOnly=0" "stops=${here}/no-stops" \
    "jq=false" "mv=false" "rm=false" "stopRuns=${here}/bin/stop" \
    "systemdRun=false" "cgroups=${here}/no-cgroups" "runtimes=${here}/no-runtimes" "sleep=sleep" \
    "say=${here}/bin/say" "trees=${here}/no-trees"
  cat -- "$1"
}
chmod +x bin/sudo bin/bare-sudo bin/level bin/stop bin/say
laid "${launcher}" >run
laid "${launcher}" bare-sudo >bare
# A sudo slow to start its command, which says when it has begun. It
# waits by its own builtin, its signals caught, so no stop cuts the wait
# short and the command begins only after the stop.
sed 's/^setsid /echo "$$" >sudo-began; rm -f held; mkfifo held; exec 9<>held; until ((SECONDS >= 2)); do read -rt 0.2 -u 9 || :; done; setsid /' \
  bin/sudo >bin/slow-sudo
grep -q 'SECONDS >= 2' bin/slow-sudo || fail "stand-in sudo has no start for the check to slow"
chmod +x bin/slow-sudo
sed "s|^sudo=.*|sudo=${here}/bin/slow-sudo|" run >slow
# The launcher stopped once it has forked its run, before it knows the
# pid.
# shellcheck disable=SC2016 # The launcher's own words, read as written.
sed 's/^  ran=\$!$/  kill -s TERM "$$"; ran=$!/' run >forked
grep -q 'kill -s TERM "\$\$"; ran=' forked || fail "launcher has no fork for the check to stop at"
# shellcheck disable=SC2016 # The launcher's own words, read as written.
sed 's/^alongside "\${sudo:?}" -n -u worker/exec "${sudo:?}" -n -u worker/' "${launcher}" >became-sudo.sh
laid became-sudo.sh >became
# shellcheck disable=SC2016 # The same words, as the control has them.
grep -q '^exec "${sudo:?}" -n -u worker' became || fail "launcher has no last line for the control to change"

# Whether process $1 is gone, its zombie included, within $2 tenths of
# a second.
gone() {
  local looks=$2 state=''
  while ((looks > 0)); do
    state=''
    { read -r state <"/proc/$1/stat"; } 2>/dev/null || return 0
    [[ "${state##*) }" != Z* ]] || return 0
    sleep 0.1
    looks=$((looks - 1))
  done
  return 1
}
# Waits until file $1 names a pid, for at most five seconds.
named() {
  local looks=50
  until [[ -s "$1" ]]; do
    ((looks > 0)) || fail "never began: $1 was never written"
    sleep 0.1
    looks=$((looks - 1))
  done
  cat -- "$1"
}
# Starts launcher $1 leading a group of its own, with the words after,
# as this script's own child, its pid in `leader`, which is its group's.
leader=''
begin() {
  setsid "${BASH}" "$@" </dev/null >/dev/null 2>&1 &
  leader=$!
}

# The words, output, input and exit pass as an exec's would.
status=0
# shellcheck disable=SC2016 # The run's own words, for its shell.
out=$("${BASH}" run -- sh -c 'echo "out $1"; echo err >&2; exit 3' sh 'two words' 2>err) || status=$?
[[ "${out}" == "out two words" ]] || fail "said ${out:-nothing}, not its output"
[[ "$(<err)" == err ]] || fail "said $(<err) on stderr, not its error"
((status == 3)) || fail "ended ${status}, not its exit 3"
[[ "$(echo given | "${BASH}" run -- cat)" == given ]] || fail "wasn't given its input"

# A run that ends at the terminate signal is gone at once.
rm -f pid
begin run -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
kill -s TERM -- "-${leader}"
gone "${command}" 20 || fail "that ends at the terminate signal lived two seconds past its stop"
gone "${leader}" 20 || fail "launcher lived two seconds past its run's end"
status=0
wait "${leader}" || status=$?
((status == 143)) || fail "launcher ended ${status}, not as its run did, 143"

# A silent run setting the signal aside is gone, with what it began,
# within mycelium's ten seconds; and what one left in its session, its
# parent gone, goes too.
rm -f pid child left
begin run -- sh -c '
  trap "" TERM
  (sh -c "echo \$\$ >left; exec sleep 300" &)
  sleep 300 &
  echo $! >child
  echo $$ >pid
  wait
'
command=$(named pid)
child=$(named child)
left=$(named left)
kill -s TERM -- "-${leader}"
gone "${command}" 100 || fail "that sets the terminate signal aside lived ten seconds past its stop"
gone "${child}" 10 || fail "'s child lived on past its stop"
gone "${left}" 10 || fail "left something in its session that lived on past its stop"
gone "${leader}" 20 || fail "launcher lived on past its stopped run"

# What a run that ends at the signal leaves in its session, setting the
# signal aside, is killed within the grace, its sudo and parent gone.
rm -f pid deaf
begin run -- sh -c '
  sh -c "trap \"\" TERM; echo \$\$ >deaf; exec sleep 300" &
  echo $$ >pid
  exec sleep 300
'
command=$(named pid)
deaf=$(named deaf)
kill -s TERM -- "-${leader}"
gone "${command}" 20 || fail "that ends at the terminate signal lived on past its stop"
gone "${deaf}" 100 || fail "left something deaf to the signal that lived ten seconds past its stop"
gone "${leader}" 20 || fail "launcher lived on past its stopped run"

# A run that names itself with a line's end is still found and told the
# signal. gawk writes the name at one write, as a shell, writing a line
# at a time, wouldn't, and then waits on a pipe no one opens.
rm -f pid never
mkfifo never
begin run -- gawk 'BEGIN {
  printf "a\nb" >"/proc/self/comm"
  close("/proc/self/comm")
  print PROCINFO["pid"] >"pid"
  close("pid")
  getline <"never"
}'
command=$(named pid)
[[ "$(</proc/"${command}"/comm)" == $'a\nb' ]] || fail "named itself other than with a line's end, so it proves nothing"
kill -s TERM -- "-${leader}"
gone "${command}" 50 || fail "named with a line's end lived five seconds past its stop"
gone "${leader}" 20 || fail "launcher lived on past its run named with a line's end"

# A stop before sudo has started the command still ends it, once begun.
rm -f pid sudo-began
begin slow -- sh -c 'echo $$ >pid; exec sleep 300'
named sudo-began >/dev/null
kill -s TERM -- "-${leader}"
command=$(named pid)
gone "${command}" 50 || fail "begun after its stop lived five seconds on"
gone "${leader}" 20 || fail "launcher lived on past its run begun after the stop"

# A stop as the run is forked, before its pid is known, still ends it.
rm -f pid
begin forked -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
gone "${command}" 50 || fail "stopped as it was forked lived five seconds on"
gone "${leader}" 20 || fail "launcher lived on past its run stopped as it was forked"

# Two runs whose sudo begins no session, as one with no terminal, share
# their caller's session, each leading a group of its own as mycelium
# starts them, and each leaves something behind, its parent gone: the
# one stopped goes with what it left, and the other lives on with its
# own (1OGSE7 a0877ea5).
rm -f mine mine-left other other-left launchers
cat >two <<'EOF'
set -m
"${BASH}" bare -- sh -c '
  (sh -c "trap \"\" TERM; echo \$\$ >mine-left; exec sleep 300" &)
  trap "" TERM; echo $$ >mine; exec sleep 300' &
echo "$!" >launchers
"${BASH}" bare -- sh -c '
  (sh -c "trap \"\" TERM; echo \$\$ >other-left; exec sleep 300" &)
  trap "" TERM; echo $$ >other; exec sleep 300' &
wait
EOF
setsid "${BASH}" two </dev/null >/dev/null 2>&1 &
holder=$!
mine=$(named mine)
mineLeft=$(named mine-left)
other=$(named other)
otherLeft=$(named other-left)
stopped=$(named launchers)
kill -s TERM -- "-${stopped}"
gone "${mine}" 100 || fail "sharing a session lived ten seconds past its stop"
gone "${mineLeft}" 10 || fail "sharing a session left something that lived on past its stop"
gone "${stopped}" 20 || fail "launcher sharing a session lived on past its stopped run"
! gone "${other}" 1 || fail "sharing a session with one stopped was stopped with it"
! gone "${otherLeft}" 1 || fail "sharing a session with one stopped lost what it left to that stop"
kill -s KILL "${other}" "${otherLeft}"
gone "${holder}" 50 || fail "beside one stopped left its caller going once both ended"

# An interrupt to the launcher alone is sudo's to pass on: it outlasts
# it, and a stop after still ends the run.
rm -f pid
begin run -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
kill -s INT "${leader}"
! gone "${leader}" 10 || fail "launcher ended at an interrupt, leaving its run unheld"
kill -s TERM -- "-${leader}"
gone "${command}" 20 || fail "lived on past a stop after an interrupt"

# The control: a launcher that became sudo leaves its run going.
rm -f pid
begin became -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
kill -s TERM -- "-${leader}"
! gone "${command}" 20 || fail "stand-in let a launcher that became sudo stop its run, so it proves nothing"
kill -s KILL "${command}"

# What a run detached into a session of its own, deaf to the signal,
# its parent and sudo gone, is found by no pass over /proc, and is
# killed at the grace's end where it is in the run's scope, as the
# kernel lists it in the scope's cgroup.procs (KP0L6A 33a35675): the
# stopper given that scope ends it, and the control, given none, leaves
# it going. The scope here is a folder of the test's, its list written
# by hand, since the test can make no control group.
scope=${here}/cg/user.slice/mycelium-run-0123456789abcdef0123456789abcdef.scope
mkdir -p "${scope}"
sh -c 'exit 0' &
sudoGone=$!
wait "${sudoGone}" || true
rm -f detached
setsid -f sh -c 'trap "" TERM; echo $$ >detached; exec sleep 300' </dev/null >/dev/null 2>&1
detached=$(named detached)
printf '%s\n' "${detached}" >"${scope}/cgroup.procs"
grace=1 "${BASH}" "${stopper}" "${sudoGone}" "${scope}" 2>/dev/null ||
  fail "stopper given a scope ended in error"
gone "${detached}" 30 || fail "detached into a session of its own lived on past a stop given its scope"
rm -f detached
setsid -f sh -c 'trap "" TERM; echo $$ >detached; exec sleep 300' </dev/null >/dev/null 2>&1
detached=$(named detached)
printf '%s\n' "${detached}" >"${scope}/cgroup.procs"
grace=1 "${BASH}" "${stopper}" "${sudoGone}" 2>/dev/null ||
  fail "stopper given no scope ended in error"
! gone "${detached}" 20 || fail "stopper found a detached run with no scope given, so the scope case proves nothing"
kill -s KILL "${detached}"

# A run held in a scope of its own is made by its manager in the
# node's slice, bound to the node's unit, and has the scope ended nine
# seconds into its stop, not before, even where the stopper hangs,
# mycelium kills the launcher's group first, as a loaded room may see,
# and the terminate signal reaches the writer and its sleep, as the
# node's stop tells it to all in the node's control group: the writer
# of the scope's cgroup.kill leads a group of its own and sets those
# signals aside (HBZALA dfcead5f; 1OGSE7 da93d453); and the writer
# leaves once the scope is gone, so no sleeper outlasts a stop that
# ended sooner. The manager's socket is a file here, the run's control
# group a line of the test's and its scope a folder systemd-run's
# stand-in makes, since the test can make no control group;
# cgroup.kill is only written. Each case's writer naps into a file of
# the case's own, so no writer left from one is read as the next's.
# The run's words hold what systemd-run would otherwise rewrite or
# take as its own: a variable, a specifier, a backslash, an empty word
# and a word opening with a dash.
slices=/user.slice/user-${UID}.slice/user@${UID}.service/app.slice
printf '0::%s/node.service\n' "${slices}" >self-cgroup
mkdir -p "rt/${UID}/systemd"
: >"rt/${UID}/systemd/private"
cat >bin/systemd-run <<EOF
# Where one is asked to, the scope is made only once the writer has
# looked twice and found none, as a manager slow to make it may, or
# four seconds on, within the five the test waits for the run, so a
# writer that left at its first look leaves the scope made and unended
# rather than the run never begun.
printf '%s\\n' "XDG_RUNTIME_DIR=\${XDG_RUNTIME_DIR-}" "\$@" >"${here}/systemd-run-said"
if [[ -e "${here}/make-late" ]]; then
  looked=0
  waits=40
  until ((looked >= 2 || waits == 0)); do
    sleep 0.1
    waits=\$((waits - 1))
    looked=0
    [[ ! -s "\${naps}" ]] || looked=\$(wc -l <"\${naps}")
  done
fi
for word in "\$@"; do
  shift
  case "\${word}" in
    --unit=*) unit=\${word#--unit=} ;;
    --) break ;;
  esac
done
mkdir -p "${here}/cg${slices}/\${unit}"
: >"${here}/cg${slices}/\${unit}/cgroup.kill"
echo "${here}/cg${slices}/\${unit}" >"${here}/scope-made"
exec "\$@"
EOF
# shellcheck disable=SC2016 # The stand-in's own words, read as written.
printf '%s\n' 'printf "%s\n" "$@" >stopper-said; trap "" TERM; echo $$ >stopper; exec sleep 30' >bin/hung-stop
# The writer's sleep, which says its group, the writer's, and how long
# it sleeps, each time.
cat >bin/nap <<EOF
#!${BASH}
stat=\$(</proc/\$\$/stat)
read -r _ _ group _ <<<"\${stat##*) }"
echo "\${group} \$*" >>"\${naps:?}"
exec sleep "\$@"
EOF
chmod +x bin/systemd-run bin/hung-stop bin/nap
export naps=${here}/naps
# shellcheck disable=SC2016 # The launcher's own words, read as written.
sed -e 's|^heldIn=\$(<"/proc/self/cgroup")$|heldIn=$(<self-cgroup)|' \
  -e 's|-S "\${manager}/systemd/private"|-f "${manager}/systemd/private"|' \
  -e "s|^systemdRun=.*|systemdRun=${here}/bin/systemd-run|" -e "s|^cgroups=.*|cgroups=${here}/cg|" \
  -e "s|^runtimes=.*|runtimes=${here}/rt|" -e "s|^stopRuns=.*|stopRuns=${here}/bin/hung-stop|" \
  -e "s|^sleep=.*|sleep=${here}/bin/nap|" run >scoped
# shellcheck disable=SC2016 # The launcher's own words, read as written.
grep -q '^heldIn=$(<self-cgroup)$' scoped || fail "launcher has no control group for the check to stand in for"
# shellcheck disable=SC2016 # The launcher's own words, read as written.
grep -q -- '-f "${manager}/systemd/private"' scoped || fail "launcher has no socket for the check to stand in for"
rm -f pid stopper scope-made "${naps}"
# shellcheck disable=SC2016 # The run's own words, given as written.
begin scoped -- sh -c 'echo $$ >pid; exec sleep 300' '${x}' %h 'a\b' '' -n
command=$(named pid)
made=$(named scope-made)
# Its words exactly, each property after its -p and all before the
# run's, with the manager's runtime folder given and no expansion of the
# run's words, whose $$ systemd-run would otherwise make $.
# shellcheck disable=SC2016 # The run's own words, given as written.
printf '%s\n' "XDG_RUNTIME_DIR=${here}/rt/${UID}" --user --scope --quiet --collect --expand-environment=no --slice=app.slice \
  "--unit=${made##*/}" -p TimeoutStopSec=15s -p BindsTo=node.service -p Before=node.service -- \
  "${here}/bin/sudo" -n -u worker -- "${here}/bin/level" sh -c 'echo $$ >pid; exec sleep 300' '${x}' %h 'a\b' '' -n >systemd-run-meant
cmp -s systemd-run-said systemd-run-meant || fail "'s scope is made with $(tr '\n' ' ' <systemd-run-said), not $(tr '\n' ' ' <systemd-run-meant)"
kill -s TERM -- "-${leader}"
hung=$(named stopper)
writer=$(named "${naps}")
writer=${writer%%[ $'\n']*}
((writer != leader)) || fail "'s scope writer is in its launcher's group, so mycelium's kill ends it"
kill -s KILL -- "-${leader}"
wait "${leader}" 2>/dev/null || true
kill -s TERM -- "-${writer}"
kill -s HUP -- "-${writer}"
[[ ! -s "${made}/cgroup.kill" ]] || fail "'s scope was ended at once, before its stopper's grace"
sleep 5
[[ ! -s "${made}/cgroup.kill" ]] || fail "'s scope was ended five seconds into its stop, before its stopper's grace"
sleep 3
[[ ! -s "${made}/cgroup.kill" ]] || fail "'s scope was ended eight seconds into its stop, before its stopper's grace"
looks=70
until [[ "$(<"${made}/cgroup.kill")" == 1 ]]; do
  ((looks > 0)) || fail "'s scope stood fifteen seconds past a stop whose launcher's group was killed and whose writer was told to end"
  sleep 0.1
  looks=$((looks - 1))
done
# Nine naps of a second each came before the write, so it fell within
# mycelium's ten seconds however the machine was loaded.
[[ "$(sed 's/^[0-9]* //' "${naps}" | tr '\n' ' ')" == '1 1 1 1 1 1 1 1 1 ' ]] || fail "'s scope writer slept $(sed 's/^[0-9]* //' "${naps}" | tr '\n' ' ')before its write, not nine seconds"
# The scope the launcher gave its stopper is one the stopper takes.
status=0
"${BASH}" "${stopper}" "${sudoGone}" "$(sed -n 2p stopper-said)" 2>/dev/null || status=$?
((status == 0)) || fail "'s stopper refused the scope its launcher gave it, ending ${status}"
kill -s KILL "${command}" "${hung}"
# A stop that falls while the scope is still being made still has the
# scope ended once it is made: the writer, finding no scope yet, looks
# again while sudo's start, systemd-run, is still there. The stop is
# told to the launcher alone, since one told to its group ends a real
# systemd-run, which then makes no scope and begins nothing.
export naps=${here}/naps-late
rm -f pid stopper stopper-said scope-made "${naps}" systemd-run-said
: >make-late
begin scoped -- sh -c 'echo $$ >pid; exec sleep 300'
named systemd-run-said >/dev/null
kill -s TERM "${leader}"
command=$(named pid)
made=$(named scope-made)
hung=$(named stopper)
looks=150
until [[ "$(<"${made}/cgroup.kill")" == 1 ]]; do
  ((looks > 0)) || fail "'s scope, made once its stop fell, stood fifteen seconds past it"
  sleep 0.1
  looks=$((looks - 1))
done
rm -f make-late
kill -s KILL -- "-${leader}" "${command}" "${hung}"
wait "${leader}" 2>/dev/null || true
# With its stopper done within the grace, the launcher ends the scope
# itself, at once, and ends.
sed "s|^stopRuns=.*|stopRuns=${here}/bin/stop|" scoped >stops
export naps=${here}/naps-held
rm -f pid scope-made said
begin stops -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
made=$(named scope-made)
kill -s TERM -- "-${leader}"
gone "${leader}" 50 || fail "'s launcher stood five seconds past a stop its stopper ended"
[[ "$(<"${made}/cgroup.kill")" == 1 ]] || fail "'s launcher ended without ending its scope"
gone "${command}" 10 || fail "held in a scope lived on past a stop its stopper ended"
[[ ! -s said ]] || fail "'s launcher said $(<said) of a scope it ended"
rm -r -- "${made}"
export naps=${here}/naps-left
rm -f pid stopper scope-made "${naps}"
begin scoped -- sh -c 'echo $$ >pid; exec sleep 300'
command=$(named pid)
made=$(named scope-made)
kill -s TERM -- "-${leader}"
hung=$(named stopper)
writer=$(named "${naps}")
writer=${writer%%[ $'\n']*}
kill -s KILL -- "-${leader}"
wait "${leader}" 2>/dev/null || true
rm -r -- "${made}"
gone "${writer}" 25 || fail "'s scope writer stood on past its scope's end"
kill -s KILL "${command}" "${hung}"
# A scope that refuses its end is said to the journal. Root writes past
# a file's rights, so this case needs an account.
if ((UID != 0)); then
  export naps=${here}/naps-refused
  rm -f pid scope-made said "${naps}"
  begin stops -- sh -c 'echo $$ >pid; exec sleep 300'
  command=$(named pid)
  made=$(named scope-made)
  chmod 0444 "${made}/cgroup.kill"
  kill -s TERM -- "-${leader}"
  gone "${leader}" 50 || fail "'s launcher stood five seconds past a stop whose scope refused its end"
  [[ "$(<said)" == "-t run-as-worker -- could not end ${made}" ]] || fail "'s launcher said $(<said) of a scope that refused its end"
  gone "${command}" 10 || fail "in a scope that refused its end lived on past a stop its stopper ended"
  rm -r -- "${made}"
fi
# A launcher in a session's scope makes none of its own and says
# nothing, since the session's scope already holds it.
printf '0::%s/mycelium-pi-0123456789abcdef.scope\n' "${slices}" >self-cgroup
rm -f systemd-run-said said
"${BASH}" stops -- true 2>err || fail "in a session's scope ended in error"
[[ ! -s err ]] || fail "in a session's scope said $(<err)"
[[ ! -e systemd-run-said ]] || fail "in a session's scope made a scope of its own"
[[ ! -s said ]] || fail "in a session's scope said $(<said) to the journal"
# A scope its manager refuses fails the run, which never begins.
printf '0::%s/node.service\n' "${slices}" >self-cgroup
printf '%s\n' 'echo "Failed to start transient scope unit: Access denied" >&2' 'exit 1' >bin/refusing-run
chmod +x bin/refusing-run
sed "s|^systemdRun=.*|systemdRun=${here}/bin/refusing-run|" stops >refused
rm -f ran
status=0
"${BASH}" refused -- sh -c ': >ran' 2>err || status=$?
((status != 0)) || fail "ended 0 where its scope was refused"
[[ ! -e ran ]] || fail "began where its scope was refused"
# A launcher in a unit of no user manager's, as a system unit is, runs
# unscoped, since the scope it would make could name no node's unit
# (HBZALA 1be41044).
# So does one in another account's manager, or in a path that only
# holds this one's. It says so, and its run still ends at its stop.
for where in /system.slice "/user.slice/user-$((UID + 1)).slice/user@$((UID + 1)).service/app.slice" \
  "/x${slices}"; do
  printf '0::%s/node.service\n' "${where}" >self-cgroup
  rm -f pid systemd-run-said said
  "${BASH}" stops -- true 2>err || fail "in ${where} ended in error"
  [[ "$(<err)" == "run-as-worker: ${where}/node.service is in no unit of this account's user manager, so the run goes unscoped" ]] ||
    fail "in ${where} said $(<err), not that it goes unscoped"
  [[ "$(<said)" == "-t run-as-worker -- ${where}/node.service is in no unit of this account's user manager, so the run goes unscoped" ]] ||
    fail "in ${where} said $(<said) to the journal, not that it goes unscoped"
  begin stops -- sh -c 'echo $$ >pid; exec sleep 300'
  command=$(named pid)
  [[ ! -e systemd-run-said ]] || fail "made a scope from ${where}, whose unit its manager doesn't hold"
  kill -s TERM -- "-${leader}"
  gone "${command}" 100 || fail "unscoped in ${where} lived on past its stop"
  wait "${leader}" 2>/dev/null || true
done

# The stopper takes one pid alone, and a run's own scope after it; each
# case names a pid already reaped, so one let through ends nothing.
status=0
"${BASH}" "${stopper}" 2>/dev/null || status=$?
((status == 64)) || fail "stopper given no pid ended ${status}, not 64"
status=0
"${BASH}" "${stopper}" "${sudoGone}" 2 2>/dev/null || status=$?
((status == 64)) || fail "stopper given a second word no scope ended ${status}, not 64"
for wrong in "${here}/cg/user.slice/other.scope" "${here}/cg/../mycelium-run-0123456789abcdef0123456789abcdef.scope" \
  "${scope}/x" "cg/mycelium-run-0123456789abcdef0123456789abcdef.scope" \
  "${here}/cg/./mycelium-run-0123456789abcdef0123456789abcdef.scope" \
  "${here}/cg/mycelium-run-0123456789abcdef0123456789abcde.scope" \
  "${here}/cg/mycelium-run-0123456789abcdef0123456789abcdef0.scope" \
  "${here}/cg/mycelium-run-0123456789ABCDEF0123456789abcdef.scope" \
  "${here}/cg//mycelium-run-0123456789abcdef0123456789abcdef.scope"; do
  status=0
  "${BASH}" "${stopper}" "${sudoGone}" "${wrong}" 2>/dev/null || status=$?
  ((status == 64)) || fail "stopper given the scope ${wrong} ended ${status}, not 64"
done
status=0
"${BASH}" "${stopper}" "${sudoGone}" "${scope}" 3 2>/dev/null || status=$?
((status == 64)) || fail "stopper given three words ended ${status}, not 64"
status=0
"${BASH}" "${stopper}" '1;x' 2>/dev/null || status=$?
((status == 64)) || fail "stopper given no number ended ${status}, not 64"
echo "a room's run ends at its stop"
