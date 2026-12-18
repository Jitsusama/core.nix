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
# bars it. Where each lets it, all are asked once more five seconds
# on, since a build between two of its steps shows for a moment as
# none, and the job starts only where each lets it again. Where one
# bars it, every BAR is asked again EVERY seconds later, TRIES times in
# all, and a night barred at each leaves with 75 and runs nothing. A
# wait costs nothing, so the tries may fill the night.
#
# DUE is the time of day its starter was told to start it. launchd
# starts at a Mac's waking what came due in its sleep, and a Mac's
# clock runs on through a sleep its waits don't: so a try, the first
# among them, that comes a whole wait later than it was due by DUE,
# however long every BAR took to answer, is in Joel's day by then, and
# leaves the same way. So does a start before DUE, which is a hand's.
#
# It opens with the day and the time, since the log launchd keeps for
# it holds no other, and before it refuses anything, since that line
# is what makes a night of a start for the reader of that log.
#
# Usage: git-upkeep-once-free DUE TRIES EVERY BAR... --then COMMAND...
# Becomes COMMAND once no BAR bars it, so it exits as COMMAND does;
# else 75, 64 when called wrongly and 66 when a BAR isn't a program.
# Only its test sets UPKEEP_BAR_WAIT, the seconds a BAR is given,
# UPKEEP_ASKS_APART, the seconds between the two asks that let it
# start, and UPKEEP_DATE, the date it reads the clock by.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-once-free runs a command once nothing bars it.

Usage: git-upkeep-once-free DUE TRIES EVERY BAR...
                            --then COMMAND...

It asks each BAR, a program that ends 1 where nothing
bars the job, as a-call-is-on does where no call is on,
and once more five seconds on. Where one bars it, it asks
them all again EVERY seconds later, TRIES times in all,
and then runs nothing. DUE is the time of day, as HH:MM,
its first try is due: a try that comes over EVERY
seconds late, as after a sleep, runs nothing.

Exits:
  N   COMMAND's own code, since it becomes COMMAND
  64  it was called wrongly
  66  a BAR isn't a program
  75  a BAR barred it at every try, or a try wasn't due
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

# The night's opening, before anything is refused: a start that goes
# wrong is then a night its reader counts as one that didn't finish
# (unkept.sh), and not one that never was.
date=${UPKEEP_DATE:-date}
now=$("${date}" '+%F %T')
say "${now}: asks whether it may start"

(($# >= 3)) || wrongly "give it DUE, TRIES, EVERY, each BAR, --then and a command"
due_at=$1
tries=$2
every=$3
shift 3
[[ ${due_at} =~ ^([01][0-9]|2[0-3]):[0-5][0-9]$ ]] || wrongly "DUE is a time of day as HH:MM, not ${due_at@Q}"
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
apart=${UPKEEP_ASKS_APART:-5}
[[ ${apart} =~ ^[0-9]+$ ]] || wrongly "UPKEEP_ASKS_APART is a whole number, not ${apart@Q}"
for bar in "${bars[@]}"; do
	[[ ! -x ${bar} ]] || continue
	echo "git-upkeep-once-free: ${bar} isn't a program, so nothing was run" >&2
	exit 66
done

# Which BAR bars the job now, in barred, or nothing where each lets it.
# One that doesn't end at its time's TERM is killed five seconds on.
barred=
asks_the_bars() {
	local bar status
	barred=
	for bar in "${bars[@]}"; do
		status=0
		timeout --kill-after=5 "${wait}" "${bar}" || status=$?
		case ${status} in
		1) continue ;;
		0) barred=${bar##*/} ;;
		124 | 137) barred="${bar##*/}, which didn't answer in ${wait} s," ;;
		*) barred="${bar##*/}, which ended ${status}," ;;
		esac
		return 0
	done
}

due=$("${date}" -d "${due_at}" +%s)
# The longest a try may take past the wait before it: each BAR asked
# twice, and the seconds between the two asks.
a_try=$((2 * wait * ${#bars[@]} + apart))
for ((try = 1; try <= tries; try++)); do
	now=$("${date}" +%s)
	if ((now < due)); then
		say "was started $((due - now)) s before it was due at ${due_at}, so nothing was run"
		exit 75
	fi
	if ((now - due > try * (every + a_try))); then
		say "came to try ${try} over ${every} s later than it was due by ${due_at}, as after a sleep, so nothing was run"
		exit 75
	fi
	asks_the_bars
	if [[ -z ${barred} ]] && ((${#bars[@]} > 0)); then
		# The moment between two steps of a build, in which it shows as
		# none, is over by the second ask.
		sleep "${apart}"
		asks_the_bars
	fi
	[[ -n ${barred} ]] || exec "$@"
	((try < tries)) || break
	say "waits ${every} s, since ${barred} bars it at try ${try} of ${tries}"
	# The wait between two tries: a bar is asked, not listened for.
	sleep "${every}"
done
say "${barred} still bars it at the last of ${tries} tries, so nothing was run"
exit 75
