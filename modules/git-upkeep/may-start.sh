# shellcheck shell=bash # writeShellApplication gives it bash.
# Whether the night's git-upkeep may start, asked once night-shift has
# given it the turn, and the run itself where it may: only while no
# call of Joel's is on and the pool's balance isn't at work. The disk's
# owner asked for both bars on 16 December 2026: a call
# would hear a repack beside it, and the balance reads and writes the
# disk the job would, 62.9 GB read and 40.4 written in 13 minutes on 10
# December.
#
# A_CALL_IS_ON is the calls module's test, which exits 0 when a call is on here or
# on another of Joel's machines, 1 when none is, and anything else when
# it can't tell. Only 1 lets the job start, and it is given 30 seconds
# to answer. UNIT is the balance's unit: systemctl is asked
# whether the machine's systemd lists it active or on its way to or
# from it, as a oneshot at work is. A name no unit bears lists nothing,
# as a unit at rest does; where systemctl can't be asked, the job
# waits.
#
# A try that may not start runs nothing and exits 75, which the job's
# unit counts as no failure and night-shift as no success, so the next
# try, twenty minutes on, asks again. The look only stops a start: a
# run at work when a call or the balance begins isn't stopped by this,
# and is held by its own bounds.
#
# Usage: git-upkeep-may-start A_CALL_IS_ON UNIT --then COMMAND...
# Becomes COMMAND where the job may start, so it exits as COMMAND does;
# else 75, 64 when called wrongly and 66 when A_CALL_IS_ON isn't a
# program. Only its test sets UPKEEP_SYSTEMCTL, the systemctl it asks,
# and UPKEEP_CALL_WAIT, the seconds the call's test is given.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-may-start runs a command where git-upkeep may.

Usage: git-upkeep-may-start A_CALL_IS_ON UNIT
                            --then COMMAND...

It runs COMMAND only while no call is on, as A_CALL_IS_ON
says by exiting 1, and the machine's systemd doesn't list
UNIT, the disk's balance, at work. Otherwise it runs
nothing, says why, and a later try asks again.

Exits:
  N   COMMAND's own code, since it becomes COMMAND
  64  it was called wrongly
  66  A_CALL_IS_ON isn't a program
  75  a call is on or can't be ruled out, or UNIT is
      at work or can't be asked about
HELP
	exit 0
fi

if (($# < 4)) || [[ $3 != --then ]]; then
	echo "git-upkeep-may-start: give it A_CALL_IS_ON, UNIT, --then and a command; git-upkeep-may-start --help says more" >&2
	exit 64
fi
call=$1
unit=$2
shift 3
if [[ ! -x ${call} ]]; then
	echo "git-upkeep-may-start: ${call} isn't a program, so nothing was run" >&2
	exit 66
fi

waits() {
	echo "git-upkeep: waits, since $*"
	exit 75
}

wait=${UPKEEP_CALL_WAIT:-30}
said=0
timeout "${wait}" "${call}" || said=$?
case ${said} in
1) ;;
0) waits "a call is on" ;;
124) waits "a call can't be ruled out (${call##*/} didn't answer in ${wait} s)" ;;
*) waits "a call can't be ruled out (${call##*/} exited ${said})" ;;
esac

asked=0
listed=$("${UPKEEP_SYSTEMCTL:-systemctl}" --system list-units --all --plain --no-legend \
	--state=active,activating,deactivating,reloading -- "${unit}" 2>/dev/null) || asked=$?
((asked == 0)) || waits "it can't tell whether ${unit} is at work (systemctl exited ${asked})"
[[ -z ${listed} ]] || waits "${unit} is at work, the disk's balance, which reads and writes the disk this job would"

exec "$@"
