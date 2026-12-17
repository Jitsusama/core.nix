# shellcheck shell=bash # writeShellApplication gives it bash.
# Starts the night's git-upkeep on a machine with no night-shift to try
# it again, as a Mac, once nothing bars it: launchd starts this once a
# night, and a night that began behind a call or a build would
# otherwise be passed by whole, night after night where builds run at
# that hour, which is how repositories went unkept before.
#
# Each BAR is a program asked as git-upkeep asks one given to --unless:
# only one that ends 1 lets the job start, as a-call-is-on does where
# no call is on, and one that ends otherwise, or not in thirty seconds,
# bars it. Where one bars it, every BAR is asked again EVERY seconds
# later, TRIES times in all, and a night barred at each leaves with 75
# and runs nothing. A wait costs nothing, so the tries may fill the
# night. A Mac's clock runs on through its sleep and its waits don't,
# so a try that comes a whole wait later than it was due, however long
# every BAR took to answer, is in Joel's day by then, and leaves the
# same way.
#
# It opens with the day and the time, since the log launchd keeps for
# it holds no other.
#
# Usage: git-upkeep-once-free TRIES EVERY BAR... --then COMMAND...
# Becomes COMMAND once no BAR bars it, so it exits as COMMAND does;
# else 75, 64 when called wrongly and 66 when a BAR isn't a program.
# Only its test sets UPKEEP_BAR_WAIT, the seconds a BAR is given.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-once-free runs a command once nothing bars it.

Usage: git-upkeep-once-free TRIES EVERY BAR...
                            --then COMMAND...

It asks each BAR, a program that ends 1 where nothing
bars the job, as a-call-is-on does where no call is on.
Where one bars it, it asks them all again EVERY seconds
later, TRIES times in all, and then runs nothing.

Exits:
  N   COMMAND's own code, since it becomes COMMAND
  64  it was called wrongly
  66  a BAR isn't a program
  75  a BAR barred it at every try
HELP
	exit 0
fi

say() {
	echo "git-upkeep: $*"
}
wrongly() {
	echo "git-upkeep-once-free: $*; git-upkeep-once-free --help says more" >&2
	exit 64
}

(($# >= 2)) || wrongly "give it TRIES, EVERY, each BAR, --then and a command"
tries=$1
every=$2
shift 2
[[ ${tries} =~ ^[1-9][0-9]*$ ]] || wrongly "TRIES is a count of one or more, not ${tries@Q}"
[[ ${every} =~ ^[0-9]+$ ]] || wrongly "EVERY is a count of seconds, not ${every@Q}"
bars=()
while (($# > 0)) && [[ $1 != --then ]]; do
	bars+=("$1")
	shift
done
(($# >= 2)) || wrongly "give it --then and a command after the last BAR"
shift
wait=${UPKEEP_BAR_WAIT:-30}
[[ ${wait} =~ ^[0-9]+$ ]] || wrongly "UPKEEP_BAR_WAIT is a whole number, not ${wait@Q}"
for bar in "${bars[@]}"; do
	[[ ! -x ${bar} ]] || continue
	echo "git-upkeep-once-free: ${bar} isn't a program, so nothing was run" >&2
	exit 66
done

began=$(date +%s)
now=$(date '+%F %T')
say "${now}: asks whether it may start"
barred=
for ((try = 1; try <= tries; try++)); do
	now=$(date +%s)
	if ((now - began > try * every + try * wait * ${#bars[@]})); then
		say "came to try ${try} over ${every} s later than it was due, as after a sleep, so nothing was run"
		exit 75
	fi
	barred=
	for bar in "${bars[@]}"; do
		status=0
		timeout "${wait}" "${bar}" || status=$?
		case ${status} in
		1) continue ;;
		0) barred=${bar##*/} ;;
		124) barred="${bar##*/}, which didn't answer in ${wait} s," ;;
		*) barred="${bar##*/}, which ended ${status}," ;;
		esac
		break
	done
	[[ -n ${barred} ]] || exec "$@"
	((try < tries)) || break
	say "waits ${every} s, since ${barred} bars it at try ${try} of ${tries}"
	# The wait between two tries: a bar is asked, not listened for.
	sleep "${every}"
done
say "${barred} still bars it at the last of ${tries} tries, so nothing was run"
exit 75
