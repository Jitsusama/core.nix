# shellcheck shell=bash # writeShellApplication gives it bash.
# Whether git-upkeep has gone three nights without a finished run, on a
# machine whose nights only a log tells of, as a Mac: launchd keeps
# what the night's agent says in LOG and nothing reads it, so a job
# that failed, was barred or was cut short every night would go on
# unkept and unsaid. This reads the log once a day, after the night,
# and says one line where the last three nights the job ran all ended
# without a finished run.
#
# A night is what the log holds from one «asks whether it may start»,
# which git-upkeep-once-free opens each with, to the next. It finished
# where the job's last line is there and tells of no failure, no stop
# and no bar. It was passed by, and counts for nothing, where the
# starter says it came after a sleep or before it was due: a Mac asleep
# or off through its nights has gone unkept by nobody's fault, and says
# so itself. A night opened under four hours ago may still be under
# way and isn't counted yet. Every other night the job ran and didn't
# finish: barred at each try, failed, stopped, or ended with no line.
#
# What it says is a count and nothing the log holds: an agent's fenced
# command may come to write where a log lies, and a reader that passed
# its words on would say whatever was planted there. It reads the
# log's last mebibyte, several nights of it, and no more.
#
# Usage: git-upkeep-unkept LOG [SAYS]
# SAYS is a program given the count of those nights as its one word,
# as the one that says the same line as an error into a Mac's own log
# (says-unkept.c), which health follows there: it is handed no line,
# so that it can say none but its own.
# Exits 0 where a night of the last three it ran finished, or it has
# run fewer than three, 1 where none did, having said so, 64 when called
# wrongly, 66 where SAYS isn't a program and 69 where the log can't be
# read or SAYS failed. Only its test sets UPKEEP_DATE, the date it
# reads the clock by.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-unkept says when git-upkeep's nights go unfinished.

Usage: git-upkeep-unkept LOG [SAYS]

It reads LOG, which a machine's starter keeps of each
night's git-upkeep, and counts the last three nights the
job ran. A night passed by after a sleep counts for
nothing. Where none of the three finished it says so in
one line, and hands their count to SAYS, a program, as
its one word.

Exits:
  0   a night finished, or fewer than three were run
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
date=${UPKEEP_DATE:-date}
# The nights it judges by, the bytes of the log it reads, and how long
# after its opening a night may still be under way.
nights=3
reads=$((1024 * 1024))
under_way=$((4 * 60 * 60))

today=$("${date}" '+%F %T')
if [[ ! -e ${log} && ! -L ${log} ]]; then
	echo "${today}: no night is logged yet"
	exit 0
fi
if [[ -L ${log} || ! -f ${log} || ! -r ${log} ]]; then
	echo "git-upkeep-unkept: the log is no file it can read, so nothing is known of the nights" >&2
	exit 69
fi
now=$("${date}" +%s)

# Each night's end, oldest first: finished, unfinished, passed or
# under-way. The lines before the first opening it reads are a night
# whose opening lies further back, and aren't judged; the first of
# them may be a part of a line, which opens no night, since an
# opening is matched from its line's start.
ends=()
end=
opened=
closes() {
	[[ -n ${opened} ]] || return 0
	if [[ -z ${end} ]] && ((now - opened < under_way)); then
		end=under-way
	fi
	ends+=("${end:-unfinished}")
}
opening='^git-upkeep: ([0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}): asks whether it may start$'
passed='^git-upkeep: (came to try [0-9]+ over [0-9]+ s later than it was due|was started [0-9]+ s before it was due)'
# The job's last line where nothing stopped or barred it: what
# follows the roots is then what it repacked.
finished='^git-upkeep: repositories found: [0-9]+ in [0-9]+ s under [0-9]+ roots; repacked: '
while IFS= read -r line; do
	if [[ ${line} =~ ${opening} ]]; then
		closes
		end=
		opened=$("${date}" -d "${BASH_REMATCH[1]}" +%s 2>/dev/null) || opened=0
		continue
	fi
	[[ -n ${opened} ]] || continue
	# A night passed by stays so, and one that said a failure stays
	# unfinished whatever else it said.
	if [[ ${line} =~ ${passed} ]]; then
		end=passed
	elif [[ ${end} != passed && ${line} == "git-upkeep: failed run: "* ]]; then
		end=unfinished
	elif [[ -z ${end} && ${line} =~ ${finished} ]]; then
		end=finished
	fi
done < <(tail -c "${reads}" -- "${log}" | tr -d '\0' || true)
closes

# The last nights it ran, newest first, as many as it judges by.
ran=0
kept=0
for ((night = ${#ends[@]} - 1; night >= 0 && ran < nights; night--)); do
	case ${ends[night]} in
	finished)
		ran=$((ran + 1))
		kept=$((kept + 1))
		;;
	unfinished) ran=$((ran + 1)) ;;
	*) ;;
	esac
done
if ((ran < nights)); then
	echo "${today}: it has run ${ran} nights so far, ${kept} of them finished"
	exit 0
fi
if ((kept > 0)); then
	echo "${today}: ${kept} of the last ${nights} nights it ran finished"
	exit 0
fi
# The words says-unkept.c says too, which a check holds the two to.
echo "${today}: git upkeep: no finished run in the last ${nights} nights it ran"
if [[ -n ${says} ]]; then
	"${says}" "${nights}" || {
		echo "git-upkeep-unkept: the program that says it failed, so only this log holds it" >&2
		exit 69
	}
fi
exit 1
