# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep-may-start, over stand-ins for core's test of a call and
# for systemctl: it becomes the command it is given, with that
# command's own exit, only where the call's test says no call is on and
# systemctl, asked for the units at work, lists none by the balance's
# name; it runs nothing
# and exits 75, saying why, where a call is on, where the test can't
# tell or doesn't answer, where the unit is at work and where systemctl
# can't be asked; and it refuses a wrong call.
#
# Usage: git-upkeep-waits-out-a-call-and-the-balance.sh MAY_START
set -euo pipefail

may_start=$1
here=$(mktemp -d)
: >"${here}/said"

fail() {
	echo "FAILED: $*" >&2
	echo "git-upkeep-may-start said:" >&2
	cat "${here}/said" >&2
	exit 1
}

# A stand-in for core's test of a call, which exits as the file beside
# it says, and one that never answers.
cat >"${here}/a-call-is-on" <<EOF
#!${BASH}
exit "\$(<"${here}/call-exits")"
EOF
cat >"${here}/no-answer" <<EOF
#!${BASH}
sleep infinity
EOF
# A stand-in for systemctl, which notes what it was asked, lists what
# the file beside it holds and exits as the other says.
cat >"${here}/systemctl" <<EOF
#!${BASH}
echo "\$*" >"${here}/systemctl-asked"
cat "${here}/units-at-work"
exit "\$(<"${here}/systemctl-exits")"
EOF
# The command the job would run, which notes that it ran, with what
# and under which process.
cat >"${here}/the-job" <<EOF
#!${BASH}
echo "\$*" >"${here}/the-job-ran"
echo "\${PPID}" >"${here}/the-job-ran-under"
exit 7
EOF
chmod +x "${here}/a-call-is-on" "${here}/no-answer" "${here}/systemctl" "${here}/the-job"
export UPKEEP_SYSTEMCTL=${here}/systemctl

# Runs it with the call's test exiting as told, the unit at work or not
# and systemctl exiting as told, keeping what it said and how it ended.
status=0
run() {
	echo "$1" >"${here}/call-exits"
	echo -n "$2" >"${here}/units-at-work"
	echo "$3" >"${here}/systemctl-exits"
	rm -f "${here}/the-job-ran" "${here}/systemctl-asked"
	status=0
	"${may_start}" "${here}/a-call-is-on" the-balance.service --then "${here}/the-job" one two >"${here}/said" 2>&1 || status=$?
}
waited() {
	[[ ${status} == 75 ]] || fail "$2: it ended ${status}, not 75"
	[[ ! -e ${here}/the-job-ran ]] || fail "$2: the job was run"
	grep -qF -- "$1" "${here}/said" || fail "$2: it didn't say '$1'"
}

# No call and the balance at rest: it becomes the job, with its words
# and its exit, having asked the machine's systemd of that unit.
run 1 "" 0
[[ ${status} == 7 ]] || fail "with no call and the balance at rest it ended ${status}, not the job's own 7"
[[ $(<"${here}/the-job-ran") == "one two" ]] || fail "the job wasn't run with its own words"
asked=$(<"${here}/systemctl-asked")
[[ ${asked} == "--system list-units --all --plain --no-legend --state=active,activating,deactivating,reloading -- the-balance.service" ]] ||
	fail "systemctl was asked '${asked}', not for the machine's units by that name that are at work or on their way to or from it"
# It became the job, so night-shift's stop reaches the job itself: the
# job ran under this test, not under a process left waiting on it.
[[ $(<"${here}/the-job-ran-under") == "$$" ]] || fail "the job ran under another process than the one that started git-upkeep-may-start"

# A call on, a test that can't tell and one that doesn't answer each
# hold the job.
run 0 "" 0
waited "since a call is on" "a call on"
run 2 "" 0
waited "a call can't be ruled out (a-call-is-on exited 2)" "a test that can't tell"
status=0
UPKEEP_CALL_WAIT=1 "${may_start}" "${here}/no-answer" the-balance.service --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
waited "a call can't be ruled out (no-answer didn't answer in 1 s)" "a test that doesn't answer"

# The balance at work holds the job, and so does a systemctl that
# can't be asked.
run 1 "the-balance.service loaded activating start Give chunks back" 0
waited "the-balance.service is at work" "the balance at work"
run 1 "" 1
waited "it can't tell whether the-balance.service is at work (systemctl exited 1)" "a systemctl that can't be asked"

# A wrong call is refused, and a call's test that isn't there is said.
status=0
"${may_start}" "${here}/a-call-is-on" the-balance.service "${here}/the-job" >"${here}/said" 2>&1 || status=$?
[[ ${status} == 64 ]] || fail "without --then it ended ${status}, not 64"
status=0
"${may_start}" "${here}/no-such-test" the-balance.service --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
[[ ${status} == 66 ]] || fail "with a call's test that isn't there it ended ${status}, not 66"
[[ ! -e ${here}/the-job-ran ]] || fail "the job was run on a wrong call"
status=0
"${may_start}" --help >"${here}/said" 2>&1 || status=$?
[[ ${status} == 0 ]] || fail "--help ended ${status}, not 0"
grep -qF "Usage: git-upkeep-may-start A_CALL_IS_ON UNIT" "${here}/said" || fail "--help didn't say how it is called"

rm -rf "${here}"
