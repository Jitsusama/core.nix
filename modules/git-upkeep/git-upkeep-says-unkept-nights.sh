# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep-unkept, over logs written here line for line as a Mac's
# starter (once-free.sh) and the job (upkeep.sh) write a night, and a
# stand-in for the program that says its line.
#
# It says nothing while a night of the last three the job ran
# finished, or it has run fewer than three; says its one line, and
# hands their count to the program as one word, where three such ended
# failed, barred at every try, barred or stopped part way, resting or
# with no last line; counts for nothing a night the starter passed by
# after a sleep or before it was due, and one opened under four hours
# ago that has said no end yet; never passes on a word the log holds;
# reads a long log's end alone and a short one whole; refuses a log
# that is a link, a folder or unreadable, a program that isn't one and
# a wrong call; and says so where the program fails.
#
# Usage: git-upkeep-says-unkept-nights.sh UNKEPT
set -euo pipefail

unkept=$1
here=$(mktemp -d)
trap 'rm -rf "${here}"' EXIT
log=${here}/git-upkeep.log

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
chmod +x "${here}/says"

# A night's lines, as each is written. A night is opened so many hours
# ago, by the clock this runs under.
began=$(date +%s)
last_line='in 1 s under 2 roots; repacked: 0 (none); needed nothing: 3; left to their own setting: 0'
opens() {
	local at
	at=$(date -d "@$((began - $1 * 3600))" '+%F %T')
	echo "git-upkeep: ${at}: asks whether it may start" >>"${log}"
}
finishes() {
	opens "$1"
	{
		echo "git-upkeep: found 3 repositories to keep and 0 to name in 1 s"
		echo "git-upkeep: repositories found: 3 ${last_line}"
	} >>"${log}"
}
fails() {
	opens "$1"
	echo "git-upkeep: failed run: repositories found: 3 ${last_line}" >>"${log}"
}
is_barred_all_night() {
	local try
	opens "$1"
	for try in 1 2 3 4 5 6 7 8; do
		echo "git-upkeep: waits 1200 s, since git-upkeep-a-build-is-on bars it at try ${try} of 9" >>"${log}"
	done
}
is_barred_part_way() {
	opens "$1"
	echo "git-upkeep: repositories found: 3 in 1 s under 2 roots; barred by a-call-is-on after 1 of them; repacked: 0 (none)" >>"${log}"
}
is_stopped() {
	opens "$1"
	echo "git-upkeep: repositories found: 3 in 1 s under 2 roots; stopped by TERM after 2 of them; repacked: 0 (none)" >>"${log}"
}
is_cut_short() {
	opens "$1"
	echo "git-upkeep: found 3 repositories to keep and 0 to name in 1 s" >>"${log}"
}
rests() {
	opens "$1"
	echo "git-upkeep: the last run failed 300 minutes ago and said what failed in its line, so this one rests" >>"${log}"
}
is_slept_through() {
	opens "$1"
	echo "git-upkeep: came to try 1 over 1200 s later than it was due by 03:09, as after a sleep, so nothing was run" >>"${log}"
}
is_started_early() {
	opens "$1"
	echo "git-upkeep: was started 60 s before it was due at 03:09, so nothing was run" >>"${log}"
}

# Reads the log, keeping what it said and how it ended, and ending it
# where it hangs, which fails the case that asked.
status=0
reads() {
	rm -f "${here}/told"
	status=0
	timeout 60 "${unkept}" "${log}" "${here}/says" >"${here}/said" 2>&1 || status=$?
}
ended() {
	[[ ${status} == "$1" ]] || fail "$2: it ended ${status}, not $1"
}
says() {
	grep -qF -- "$1" "${here}/said" || fail "$2: it didn't say '$1'"
}
the_line='git upkeep: no finished run in the last 3 nights it ran'
tells() {
	[[ -e ${here}/told && $(<"${here}/told") == "1"$'\n'"3" ]] || fail "$1: the program wasn't given the count of nights as its one word, once"
}
tells_nothing() {
	[[ ! -e ${here}/told ]] || fail "$1: the program was given '$(<"${here}/told")'"
}
fresh() {
	rm -rf "${log}"
}

# No log yet, as before the first night: nothing is said of it.
reads
ended 0 "no log"
says "no night is logged yet" "no log"
tells_nothing "no log"

# Three nights that finished.
finishes 80
finishes 56
finishes 32
reads
ended 0 "three finished nights"
says "3 of the last 3 nights it ran finished" "three finished nights"
tells_nothing "three finished nights"

# Three that didn't, each another way, the first of them the log's
# first line: the line is said, and given whole as one word.
fresh
fails 80
is_barred_all_night 56
is_cut_short 32
reads
ended 1 "a failed night, a barred one and one cut short"
tells "a failed night, a barred one and one cut short"
lines=$(wc -l <"${here}/said")
[[ ${lines} == 1 ]] || fail "it said more than its one line"
says ": ${the_line}" "a failed night, a barred one and one cut short"

# A finished night before those three is too old to count, and one
# after them is a night kept.
fresh
finishes 104
fails 80
is_barred_all_night 56
is_cut_short 32
reads
ended 1 "a finished night four nights back"
tells "a finished night four nights back"
finishes 8
reads
ended 0 "a finished night after three that weren't"
says "1 of the last 3 nights it ran finished" "a finished night after three that weren't"
tells_nothing "a finished night after three that weren't"

# Barred or stopped part way, and a night that rested behind a failure.
fresh
is_barred_part_way 80
is_stopped 56
rests 32
reads
ended 1 "a night barred part way, one stopped and one resting"
tells "a night barred part way, one stopped and one resting"

# A night passed by after a sleep, or started before it was due,
# counts for nothing: three nights it ran among them are still three,
# and two are too few.
fresh
fails 128
is_slept_through 104
fails 80
is_started_early 56
fails 32
reads
ended 1 "three failed nights among two passed by"
tells "three failed nights among two passed by"
fresh
fails 104
fails 80
is_slept_through 56
is_slept_through 32
reads
ended 0 "two failed nights and two slept through"
says "it has run 2 nights so far, 0 of them finished" "two failed nights and two slept through"
tells_nothing "two failed nights and two slept through"

# A night opened an hour ago with no end yet is under way and not
# counted; one that already said it failed is.
fresh
fails 73
fails 49
is_cut_short 1
reads
ended 0 "two failed nights and one under way"
tells_nothing "two failed nights and one under way"
fresh
fails 97
fails 73
fails 49
is_cut_short 1
reads
ended 1 "three failed nights and one under way"
tells "three failed nights and one under way"
fresh
fails 73
fails 49
fails 1
reads
ended 1 "a night that failed an hour ago"
tells "a night that failed an hour ago"

# A night that said a failure stays unfinished though a good last line
# follows, and nothing the log holds is passed on.
fresh
fails 80
echo "git-upkeep: repositories found: 3 ${last_line}" >>"${log}"
fails 56
echo "git-upkeep: failed run: couldn't keep the line in '/planted/by/a stranger'" >>"${log}"
fails 32
reads
ended 1 "a failure with a good line after it"
tells "a failure with a good line after it"
! grep -q planted "${here}/said" "${here}/told" || fail "it passed on a word the log holds"

# A long log is read at its end alone: a night whose opening lies
# before what is read isn't judged, though its good last line is read,
# so the two failed nights after it are two it ran and no more.
fresh
opens 104
for filler in {1..12000}; do
	printf 'git-upkeep: git said: %0100d\n' "${filler}"
done >>"${log}"
echo "git-upkeep: repositories found: 3 ${last_line}" >>"${log}"
fails 80
fails 56
reads
ended 0 "a log past a mebibyte"
says "it has run 2 nights so far, 0 of them finished" "a log past a mebibyte"
fails 32
reads
ended 1 "a log past a mebibyte with a third failed night"
tells "a log past a mebibyte with a third failed night"

# With no program it still says its line and ends the same.
status=0
timeout 60 "${unkept}" "${log}" >"${here}/said" 2>&1 || status=$?
ended 1 "no program"
says ": ${the_line}" "no program"

# A program that fails is said, since only this log then holds it.
touch "${here}/says-fails"
reads
ended 69 "a program that fails"
says "the program that says it failed" "a program that fails"
rm "${here}/says-fails"

# What it won't read: a link at the log's name, a folder there, and a
# file it can't read, where the account isn't one that reads every file.
mv "${log}" "${here}/kept"
ln -s "${here}/kept" "${log}"
reads
ended 69 "a link at the log's name"
tells_nothing "a link at the log's name"
fresh
mkdir "${log}"
reads
ended 69 "a folder at the log's name"
fresh
account=$(id -u)
if [[ ${account} != 0 ]]; then
	cp "${here}/kept" "${log}"
	chmod 000 "${log}"
	reads
	ended 69 "a log it can't read"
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
