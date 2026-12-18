# shellcheck shell=bash # writeShellApplication gives it bash.
# Whether git-upkeep has gone three nights without a finished run, on a
# machine whose nights only a log tells of, as a Mac: launchd keeps
# what the night's agent says in LOG and nothing reads it, so a job
# that failed, was barred or was cut short every night would go on
# unkept and unsaid. This reads the log once a day, after the night,
# and says one line where the last three nights the job ran all ended
# without a finished run and the last of them was last night.
#
# A night is what the log holds from one «asks whether it may start»,
# which git-upkeep-once-free opens each with, to the next. It finished
# where the job's last line is there and tells of no failure, no stop
# and no bar. It was passed by, and counts for nothing, where the
# starter says it came after a sleep or before it was due: a Mac asleep
# or off through its nights has gone unkept by nobody's fault, and says
# so itself. A night opened under four hours ago may still be under
# way and isn't counted yet. Every other night the job ran and didn't
# finish: refused, barred at each try, failed, stopped, or ended with
# no line.
#
# It speaks on the morning after a night the job ran, and of that
# night: where the newest night it ran is over a day old, the nights
# since were passed by, nothing is new, and it says nothing more, or a
# Mac asleep for a month would say the same three nights each morning.
#
# What it says is a count and nothing the log holds: an agent's fenced
# command may come to write where a log lies, and a reader that passed
# its words on would say whatever was planted there. It reads the
# log's last eight mebibytes, so that a night that said a great deal
# pushes no opening out of what is read, and has grep keep the lines
# it judges by, so that reading that much stays the work of a moment.
# The NUL bytes a crash can leave at a log's end are taken out first,
# or the opening laid after them would begin no line.
#
# Usage: git-upkeep-unkept LOG [SAYS]
# SAYS is a program given one word, as the one that says a line of its
# own as an error into a Mac's log (says-unkept.c), which health
# follows there: the count of those nights, or «unread» where LOG is
# there and can't be read. It is handed no line, so that it can say
# none but its own.
# Exits 0 where a night of the last three it ran finished, it has run
# fewer than three or the newest is over a day old, 1 where none
# finished, having said so, 64 when called wrongly, 66 where SAYS isn't
# a program and 69 where the log can't be read or SAYS failed.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-unkept says when git-upkeep goes unfinished.

Usage: git-upkeep-unkept LOG [SAYS]

It reads LOG, which a machine's starter keeps of each
night's git-upkeep, and counts the last three nights the
job ran. A night passed by after a sleep counts for
nothing. Where none of the three finished and the newest
is under a day old, it says so in one line and hands
their count to SAYS, a program, as its one word. Where
LOG can't be read, SAYS is handed the word unread.

Exits:
  0   a night finished, fewer than three were run, or
      the newest it ran is over a day old
  1   none of the last three finished, and it said so
  64  it was called wrongly
  66  SAYS isn't a program
  69  the log can't be read, or SAYS failed
HELP
	exit 0
fi

wrongly() {
	echo "git-upkeep-unkept: $*; git-upkeep-unkept --help says more" >&2
	exit 64
}
(($# >= 1 && $# <= 2)) || wrongly "give it LOG and at most one SAYS"
log=$1
says=${2:-}
if [[ -n ${says} && ! -x ${says} ]]; then
	echo "git-upkeep-unkept: ${says//[^[:print:]]/?} isn't a program, so nothing was read" >&2
	exit 66
fi
# The nights it judges by, the bytes of the log it reads, how long
# after its opening a night may still be under way, and how old the
# newest night it ran may be and still be news.
nights=3
reads=$((8 * 1024 * 1024))
under_way=$((4 * 60 * 60))
news=$((24 * 60 * 60))

# Hands SAYS its one word, before this says the same to its own log,
# so that a line that can't be written there costs the machine's log
# nothing.
told=0
tells() {
	[[ -n ${says} ]] || return 0
	"${says}" "$1" || told=$?
}
untold() {
	((told == 0)) || {
		echo "git-upkeep-unkept: the program that says it failed, so only this log holds it" >&2
		exit 69
	}
}

today=$(date '+%F %T')
# A log that is there and can't be read, said through SAYS in the
# words says-unkept.c says for that word, which a check holds the two
# to.
unread() {
	tells unread
	echo "${today}: git upkeep: the log of its nights can't be read" >&2
	untold
	exit 69
}
if [[ ! -e ${log} && ! -L ${log} ]]; then
	echo "${today}: no night is logged yet"
	exit 0
fi
if [[ -L ${log} || ! -f ${log} || ! -r ${log} ]]; then
	unread
fi
now=$(date +%s)

# Each night's end, oldest first: finished, unfinished, passed or
# under-way, and beside it when it opened. The lines before the first
# opening it reads are a night whose opening lies further back, and
# aren't judged.
ends=()
opens=()
end=
opened=
closes() {
	[[ -n ${opened} ]] || return 0
	if [[ -z ${end} ]] && ((now - opened < under_way)); then
		end=under-way
	fi
	ends+=("${end:-unfinished}")
	opens+=("${opened}")
}
# The lines it judges by, which are all grep hands on: a night's
# opening, the two ways a starter passes one by, a failed run, and the
# job's last line.
judged='^git-upkeep: ([0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}: asks whether it may start$|came to try [0-9]|was started [0-9]|failed run: |repositories found: [0-9])'
opening='^git-upkeep: ([0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}): asks whether it may start$'
passed='^git-upkeep: (came to try [0-9]+ over [0-9]+ s later than it was due|was started [0-9]+ s before it was due)'
# The job's last line where nothing stopped or barred it: what
# follows the roots is then what it repacked.
finished='^git-upkeep: repositories found: [0-9]+ in [0-9]+ s under [0-9]+ roots; repacked: '
# A read that fails part way is a log it can't read, and no line found
# is none: grep's own end of 1 says only that. The wrapper sets
# pipefail too; it is said here since this line rests on it, or a tail
# that failed would pass for an empty log.
set -o pipefail
lines=$(tail -c "${reads}" -- "${log}" | tr -d '\0' | { grep -a -E -- "${judged}" || (($? == 1)); }) || unread
while IFS= read -r line; do
	if [[ ${line} =~ ${opening} ]]; then
		closes
		end=
		opened=$(date -d "${BASH_REMATCH[1]}" +%s 2>/dev/null) || opened=0
		continue
	fi
	[[ -n ${opened} ]] || continue
	# A night passed by stays so, and one that said a failure stays
	# unfinished whatever else it said, before it or after.
	if [[ ${line} =~ ${passed} ]]; then
		end=passed
	elif [[ ${end} != passed && ${line} == "git-upkeep: failed run: "* ]]; then
		end=unfinished
	elif [[ -z ${end} && ${line} =~ ${finished} ]]; then
		end=finished
	fi
done <<<"${lines}"
closes

# The last nights it ran, newest first, as many as it judges by, and
# when the newest of them opened.
ran=0
kept=0
newest=
for ((night = ${#ends[@]} - 1; night >= 0 && ran < nights; night--)); do
	case ${ends[night]} in
	finished)
		ran=$((ran + 1))
		kept=$((kept + 1))
		;;
	unfinished) ran=$((ran + 1)) ;;
	*) continue ;;
	esac
	[[ -n ${newest} ]] || newest=${opens[night]}
done
if ((ran < nights)); then
	echo "${today}: it has run ${ran} nights so far, ${kept} of them finished"
	exit 0
fi
if ((kept > 0)); then
	echo "${today}: ${kept} of the last ${nights} nights it ran finished"
	exit 0
fi
if ((now - newest > news)); then
	echo "${today}: none of the last ${nights} nights it ran finished, the newest over a day ago, too old to be news"
	exit 0
fi
# The words says-unkept.c says too, which a check holds the two to.
tells "${nights}"
echo "${today}: git upkeep: no finished run in the last ${nights} nights it ran"
untold
exit 1
