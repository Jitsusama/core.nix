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
# The job is run and waited for, not become: one that leaves with 75,
# as git-upkeep does where a bar met it part way through its
# repositories, is taken up again at the next try still due, as
# night-shift does on Linux, or a Mac that builds at night would end
# each night at its first build with most of its repositories unseen.
# Tries stay moments on the clock, EVERY seconds apart from DUE: a job
# that ran past some has those behind it, and one that leaves with 75
# past the last isn't taken up. A job resting behind a failure leaves
# with 75 as well, and says so again at each try, which costs a line.
# Any other end is the night's, and so is a 75 from a job this was
# told to stop: a TERM, an INT or a HUP sent here reaches the job as
# a TERM, since a job run this way has INT shut to it, and is never
# followed by another try.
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
# Runs COMMAND once no BAR bars it and exits as COMMAND last did;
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
and then runs nothing. A COMMAND that leaves with 75 is
run again at the next try still due. DUE is the time of
day, as HH:MM, its first try is due: a try that comes
over EVERY seconds late, as after a sleep, runs nothing.

Exits:
  N   COMMAND's own code, as it last ended
  64  it was called wrongly
  66  a BAR isn't a program
  75  a BAR barred it at every try, a try wasn't due,
      or COMMAND left with 75 and no try was left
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

# Runs the job and waits for it, leaving how it ended in ended. A
# signal sent here ends the wait and not the job, so it is passed on,
# noted in told, and the job waited for again until it has ended. One
# that comes before the job has started is passed on once it has.
job=
told=
ended=0
runs() {
	job=
	trap 'told=TERM; [[ -z ${job} ]] || kill -s TERM "${job}" 2>/dev/null || true' TERM
	trap 'told=INT; [[ -z ${job} ]] || kill -s TERM "${job}" 2>/dev/null || true' INT
	trap 'told=HUP; [[ -z ${job} ]] || kill -s TERM "${job}" 2>/dev/null || true' HUP
	"$@" &
	job=$!
	[[ -z ${told} ]] || kill -s TERM "${job}" 2>/dev/null || true
	while :; do
		ended=0
		wait "${job}" || ended=$?
		kill -0 "${job}" 2>/dev/null || break
	done
	trap - TERM INT HUP
}

due=$("${date}" -d "${due_at}" +%s)
# The longest a try may take past the wait before it: each BAR asked
# twice, and the seconds between the two asks.
a_try=$((2 * wait * ${#bars[@]} + apart))
try=1
more=
while :; do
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
	if [[ -z ${barred} ]]; then
		runs "$@"
		if ((ended != 75)) || [[ -n ${told} ]]; then
			exit "${ended}"
		fi
		more=" more"
		# The next try still due: the one after this, or after every
		# try whose moment the job ran past.
		now=$("${date}" +%s)
		next=$((try + 1))
		if ((every > 0 && (now - due) / every + 2 > next)); then
			next=$(((now - due) / every + 2))
		fi
		if ((next > tries)); then
			say "the job left with 75 at try ${try} and none of ${tries} is left, so it isn't taken up again"
			exit 75
		fi
		till=$((due + (next - 1) * every - now))
		((till > 0)) || till=0
		say "takes the job up again in ${till} s, at try ${next} of ${tries}, since it left with 75"
		sleep "${till}"
		try=${next}
		continue
	fi
	((try < tries)) || break
	say "waits ${every} s, since ${barred} bars it at try ${try} of ${tries}"
	# The wait between two tries: a bar is asked, not listened for.
	sleep "${every}"
	try=$((try + 1))
done
say "${barred} still bars it at the last of ${tries} tries, so nothing${more} was run"
exit 75
