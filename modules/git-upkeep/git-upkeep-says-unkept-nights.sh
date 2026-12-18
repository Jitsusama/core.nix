# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep-unkept, over logs of nights the starter (once-free.sh) and
# the job (upkeep.sh) said themselves, so that the reader is held to
# their words and not to a copy of them, and a stand-in for the program
# that says its line.
#
# Each kind of night is said once by the real programs: one that
# finished, one that failed, one resting behind a failure, one barred
# at every try, one the starter refused for a bar that is no program
# and one it refused as called wrongly, one it passed by after a sleep
# and one started before it was due, and one the starter took up
# again after the job left behind a bar. A night is then that
# kind's lines under an opening so many minutes old. Three kinds the
# programs don't say on demand are theirs with one clause set in: a
# run barred part way, one stopped, and one cut short with no last
# line.
#
# It says nothing while a night of the last three the job ran
# finished, or it has run fewer than three; says its one line, and
# hands their count to the program as one word, where three ended
# without a finished run, of any kind, and the newest opened within
# the last day; counts for nothing a night passed by, and one opened
# under four hours ago that has said no end yet; holds a night that
# said a failure unfinished whichever side of a good last line it
# lies; never passes on a word the log holds; keeps a night's opening
# in view however much the night said and behind a run of NUL bytes,
# and reads no further back than eight mebibytes; tells the program
# even where its own line can't be written; hands the word «unread»
# where the log is a link, a folder, a pipe or unreadable; refuses a
# program that isn't one and a wrong call; and says so where the
# program fails. On a Mac the program
# that says the line is asked for each wrong call too, which says
# nothing into the Mac's log.
#
# Usage: git-upkeep-says-unkept-nights.sh UNKEPT ONCE_FREE UPKEEP GIT [SAYS_UNKEPT]
set -euo pipefail

unkept=$1
once_free=$2
upkeep=$3
git=$4
says_unkept=${5:-}
here=$(mktemp -d)
trap 'rm -rf "${here}"' EXIT
log=${here}/git-upkeep.log
export HOME=${here}/home
mkdir -p "${HOME}" "${here}/roots"

fail() {
	echo "FAILED: $*" >&2
	echo "it said:" >&2
	cat "${here}/said" >&2
	exit 1
}

# A stand-in for the program that says the line, which notes how many
# words it was given and each, and fails where told to.
cat >"${here}/says" <<EOF
#!${BASH}
printf '%s\n' "\$#" "\$@" >>"${here}/told"
[[ ! -e ${here}/says-fails ]] || exit 3
EOF
# The starter's clock, which says when a night is due as the case
# wants it: now, long past as after a sleep, or still ahead.
cat >"${here}/date" <<EOF
#!${BASH}
if [[ \$1 == -d ]]; then
	case \${NIGHT_DUE} in
	past) echo 0 ;;
	ahead) echo 9999999999 ;;
	*) exec date +%s ;;
	esac
else
	exec date "\$@"
fi
EOF
# A bar that always bars.
printf '#!%s\nexit 0\n' "${BASH}" >"${here}/bars"
chmod +x "${here}/says" "${here}/date" "${here}/bars"
export UPKEEP_DATE=${here}/date UPKEEP_ASKS_APART=0

# A kind of night, said by the real programs into its own file and
# held to the word that makes it that kind. The nights that run the
# job are a minute's tries apart, which they never wait out, so that a
# second passing between the starter's two looks at its clock isn't
# read as a sleep.
says_a_night() {
	local kind=$1 due=$2 holds=$3
	shift 3
	NIGHT_DUE=${due} timeout 300 "${once_free}" 03:09 "$@" >"${here}/${kind}.night" 2>&1 || true
	head -n 1 "${here}/${kind}.night" >"${here}/said"
	grep -qE '^git-upkeep: [0-9]{4}-[0-9]{2}-[0-9]{2} [0-9:]{8}: asks whether it may start$' "${here}/said" ||
		fail "the starter didn't open a ${kind} night with its line"
	cp "${here}/${kind}.night" "${here}/said"
	grep -qF -- "${holds}" "${here}/said" || fail "the real programs' ${kind} night doesn't say '${holds}'"
}
the_job=("${upkeep}" "${git}")
ln -s "${here}/roots" "${here}/through-a-link"
says_a_night finished now '; repacked: ' 1 60 --then "${the_job[@]}" "${here}/state" --keep "${here}/roots" 1
says_a_night failed now 'git-upkeep: failed run: ' 1 60 --then "${the_job[@]}" "${here}/state-failed" --keep "${here}/through-a-link" 1
says_a_night resting now 'so this one rests' 1 60 --then "${the_job[@]}" "${here}/state-failed" --keep "${here}/roots" 1
says_a_night barred now 'still bars it at the last of 2 tries' 2 0 "${here}/bars" --then false
says_a_night refused now "isn't a program" 1 0 "${here}/no-bar" --then false
says_a_night miscalled now '--help says more' none 0 --then false
says_a_night slept past 'as after a sleep' 1 0 --then false
says_a_night early ahead 'before it was due' 1 0 --then false
# The three the programs don't say on demand: the finished night's own
# lines, with the clause a bar or a stop sets in after the roots, or
# with the last line left off.
last_line=$(grep -F '; repacked: ' "${here}/finished.night")
sed 's/ roots; repacked: / roots; barred by a-call-is-on after 0 of them; repacked: /' "${here}/finished.night" >"${here}/barred-part-way.night"
sed 's/ roots; repacked: / roots; stopped by TERM after 0 of them; repacked: /' "${here}/finished.night" >"${here}/stopped.night"
grep -vF '; repacked: ' "${here}/finished.night" >"${here}/cut-short.night"
for kind in barred-part-way stopped; do
	! grep -qF ' roots; repacked: ' "${here}/${kind}.night" || fail "the ${kind} night still holds a finished last line"
done
# A night the real starter took up again: a job that says a barred
# run's last line and leaves with 75, as the job does behind a bar met
# part way, and is the real job at its next run. Its tries are a
# second apart and many, so that a slow run leaves one to take it up
# at, and a minute is allowed each, so that none is read as a sleep.
cat >"${here}/barred-then-the-job" <<EOF
#!${BASH}
if [[ ! -e ${here}/left-once ]]; then
	: >"${here}/left-once"
	grep -F 'barred by' "${here}/barred-part-way.night"
	exit 75
fi
exec "\$@"
EOF
chmod +x "${here}/barred-then-the-job"
UPKEEP_ASKS_APART=60 says_a_night taken-up now 'takes the job up again' 30 1 --then "${here}/barred-then-the-job" "${the_job[@]}" "${here}/state" --keep "${here}/roots" 1
grep -qF ' roots; repacked: ' "${here}/taken-up.night" || fail "the night taken up again doesn't end on a finished last line"

# A night of a kind, opened so many minutes ago by the clock this runs
# under.
began=$(date +%s)
night() {
	local at
	at=$(date -d "@$((began - $2 * 60))" '+%F %T')
	sed -E "1s/^(git-upkeep: )[-0-9]{10} [0-9:]{8}(: asks)/\1${at}\2/" "${here}/$1.night" >>"${log}"
}
# Nights two days back, a day back and last night, by the hour.
nights() {
	night "$1" $((56 * 60))
	night "$2" $((32 * 60))
	night "$3" $((8 * 60))
}

# Reads the log, keeping what it said and how it ended, and ending it
# where it hangs, which fails the case that asked.
status=0
reads() {
	rm -f "${here}/told"
	status=0
	timeout 120 "${unkept}" "${log}" "${here}/says" >"${here}/said" 2>&1 || status=$?
}
ended() {
	[[ ${status} == "$1" ]] || fail "$2: it ended ${status}, not $1"
}
says() {
	grep -qF -- "$1" "${here}/said" || fail "$2: it didn't say '$1'"
}
the_line='git upkeep: no finished run in the last 3 nights it ran'
tells() {
	[[ -e ${here}/told && $(<"${here}/told") == "1"$'\n'"$1" ]] || fail "$2: the program wasn't given '$1' as its one word, once"
}
tells_nothing() {
	[[ ! -e ${here}/told ]] || fail "$1: the program was given '$(<"${here}/told")'"
}
unkept_and_told() {
	reads
	ended 1 "$1"
	tells 3 "$1"
}
quiet() {
	reads
	ended 0 "$1"
	says "$2" "$1"
	tells_nothing "$1"
}
fresh() {
	rm -rf "${log}"
}

# No log yet, as before the first night: nothing is said of it.
quiet "no log" "no night is logged yet"

# Three nights that finished.
nights finished finished finished
quiet "three finished nights" "3 of the last 3 nights it ran finished"

# Three that didn't, each another way, the first of them the log's
# first line: the line is said once, and the count given as one word.
fresh
nights failed barred cut-short
unkept_and_told "a failed night, a barred one and one cut short"
lines=$(wc -l <"${here}/said")
[[ ${lines} == 1 ]] || fail "it said more than its one line"
says ": ${the_line}" "a failed night, a barred one and one cut short"
fresh
nights barred-part-way stopped resting
unkept_and_told "a night barred part way, one stopped and one resting"
fresh
nights refused miscalled refused
unkept_and_told "three nights the starter refused"

# A finished night before three that weren't is too old to count, and
# one after them is a night kept.
fresh
night finished $((80 * 60))
nights failed barred cut-short
unkept_and_told "a finished night four nights back"
night finished $((5 * 60))
quiet "a finished night after three that weren't" "1 of the last 3 nights it ran finished"

# A night barred part way that the starter took up again, and that
# then finished, is a night kept.
fresh
nights failed barred taken-up
quiet "a night taken up again that finished" "1 of the last 3 nights it ran finished"

# A night passed by after a sleep, or started before it was due,
# counts for nothing: three nights it ran among them are still three,
# and two with either between them are too few.
fresh
night failed $((128 * 60))
night slept $((104 * 60))
night failed $((80 * 60))
night early $((56 * 60))
night failed $((8 * 60))
unkept_and_told "three failed nights among two passed by"
for passed in slept early; do
	fresh
	nights failed "${passed}" failed
	quiet "two failed nights and one ${passed}" "it has run 2 nights so far, 0 of them finished"
done

# A night that has said no end is under way for four hours from its
# opening and not counted, and unfinished from then on; one that
# already said it failed is counted at once.
for unended in cut-short barred; do
	fresh
	night failed $((56 * 60))
	night failed $((32 * 60))
	night "${unended}" 230
	quiet "two failed nights and a ${unended} one under four hours old" "it has run 2 nights so far"
	fresh
	night failed $((56 * 60))
	night failed $((32 * 60))
	night "${unended}" 250
	unkept_and_told "two failed nights and a ${unended} one over four hours old"
done
fresh
night failed $((56 * 60))
night failed $((32 * 60))
night failed 60
unkept_and_told "a night that failed an hour ago"

# It speaks of last night: where the newest night it ran opened over
# a day ago, the nights since were passed by and nothing is new.
fresh
night failed $((73 * 60))
night failed $((49 * 60))
night failed $((25 * 60))
quiet "three failed nights, the newest over a day old" "the newest over a day ago"
night slept 60
quiet "three failed nights and then one slept through" "the newest over a day ago"
fresh
night failed $((71 * 60))
night failed $((47 * 60))
night failed $((23 * 60))
unkept_and_told "three failed nights, the newest under a day old"

# A night that said a failure stays unfinished whichever side of a
# good last line it lies, the job's own order first: its last line,
# and then that the line couldn't be kept. Nothing the log holds is
# passed on.
fresh
for at in 56 32 8; do
	night finished $((at * 60))
	echo "git-upkeep: failed run: couldn't keep the line in '/planted/by/a stranger'" >>"${log}"
done
unkept_and_told "a good last line and then a failure"
! grep -q planted "${here}/said" "${here}/told" || fail "it passed on a word the log holds"
fresh
for at in 56 32 8; do
	night failed $((at * 60))
	echo "${last_line}" >>"${log}"
done
unkept_and_told "a failure and then a good last line"

# A night that said a great deal keeps its opening in view: two
# mebibytes of git's words after last night's opening hide nothing.
fresh
night failed $((56 * 60))
night failed $((32 * 60))
night cut-short $((8 * 60))
yes "git-upkeep: git said: $(printf '%0100d' 0)" 2>/dev/null | head -n 20000 >>"${log}" || true
unkept_and_told "a loud night"

# A run of NUL bytes, as a crash can leave at a log's end, hides no
# opening laid after it.
fresh
night failed $((56 * 60))
night failed $((32 * 60))
head -c 4096 /dev/zero >>"${log}"
night failed $((8 * 60))
unkept_and_told "a night opened after a run of NUL bytes"

# And it reads no further back than eight mebibytes: a night whose
# opening lies before that isn't judged, so the two after it are two.
fresh
night failed $((56 * 60))
yes "git-upkeep: git said: $(printf '%0100d' 0)" 2>/dev/null | head -n 80000 >>"${log}" || true
night failed $((32 * 60))
night failed $((8 * 60))
quiet "a night opened over eight mebibytes back" "it has run 2 nights so far"

# With no program it still says its line and ends the same.
fresh
nights failed failed failed
status=0
timeout 120 "${unkept}" "${log}" >"${here}/said" 2>&1 || status=$?
ended 1 "no program"
says ": ${the_line}" "no program"

# The program is told even where this can't write its own line, as
# with nowhere left to write it.
rm -f "${here}/told"
status=0
timeout 120 "${unkept}" "${log}" "${here}/says" >&- 2>&- || status=$?
: >"${here}/said"
[[ ${status} != 0 ]] || fail "a line it can't write: it ended 0"
tells 3 "a line it can't write"

# A program that fails is said, since only this log then holds it.
touch "${here}/says-fails"
reads
ended 69 "a program that fails"
says "the program that says it failed" "a program that fails"
rm "${here}/says-fails"

# What it won't read, and says so through the program: a link at the
# log's name, a folder there, a pipe there, which a reader that opened
# it would wait on for good, and a file it can't read, where the
# account isn't one that reads every file.
mv "${log}" "${here}/kept"
ln -s "${here}/kept" "${log}"
reads
ended 69 "a link at the log's name"
tells unread "a link at the log's name"
says "git upkeep: the log of its nights can't be read" "a link at the log's name"
fresh
mkdir "${log}"
reads
ended 69 "a folder at the log's name"
tells unread "a folder at the log's name"
fresh
mkfifo "${log}"
reads
ended 69 "a pipe at the log's name"
tells unread "a pipe at the log's name"
fresh
account=$(id -u)
if [[ ${account} != 0 ]]; then
	cp "${here}/kept" "${log}"
	chmod 000 "${log}"
	reads
	ended 69 "a log it can't read"
	tells unread "a log it can't read"
	fresh
fi

# Wrong calls, a program that isn't one, and its help.
status=0
timeout 60 "${unkept}" >"${here}/said" 2>&1 || status=$?
ended 64 "no word"
status=0
timeout 60 "${unkept}" "${log}" "${here}/says" more >"${here}/said" 2>&1 || status=$?
ended 64 "three words"
status=0
timeout 60 "${unkept}" "${log}" "${here}/no-program" >"${here}/said" 2>&1 || status=$?
ended 66 "a program that isn't one"
status=0
timeout 60 "${unkept}" --help >"${here}/said" 2>&1 || status=$?
ended 0 "--help"
says "Usage: git-upkeep-unkept LOG [SAYS]" "--help"

# On a Mac, the program that says the line refuses each wrong call,
# which says nothing into the Mac's log; its two good calls say an
# error there and are asked by hand, never by a check.
if [[ -n ${says_unkept} ]]; then
	: >"${here}/said"
	refuses() {
		status=0
		timeout 60 "${says_unkept}" "$@" >/dev/null 2>&1 || status=$?
		ended 64 "the program that says the line, given '$*'"
	}
	refuses
	refuses 3 3
	refuses 0
	refuses 100
	refuses 3x
	refuses ' 3'
	refuses -1
	refuses Unread
	refuses ''
fi
