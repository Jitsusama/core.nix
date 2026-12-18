# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep-a-build-is-on and git-upkeep-once-free, over stand-ins for
# pgrep, for a bar and for the job.
#
# The first says a build is on where pgrep finds a cargo, a rustc or a
# nix build, each asked for as the Mac's builder tells them and as
# nixpkgs wraps them, which the machine's own pgrep finds a process so
# named by, where it finds a nix of root's, asked for by that account
# and the whole name, words the machine's own pgrep takes and leaves
# this account's nix out by, or where the lock is a link under three
# hours old whose holder runs; says none where pgrep finds none and
# the lock is absent, a file, old, dated ahead or a gone holder's;
# never opens what lies at the lock's name; says it can't tell where
# pgrep can't; says nothing of pgrep's own; and ends the same with
# nowhere to say it.
#
# The second runs the command it is given, and ends as it did, once
# every bar ends 1 at each of two asks, asking again after its wait
# where one doesn't, and runs nothing and exits 75 where one bars every
# try, can't tell, doesn't answer or doesn't end when told to, or where
# a try, the first among them, comes before it was due or over a wait
# late by a clock the test moves; runs again, at the next try still
# due, a command that left with 75, and not one that left so past the
# last try or after a TERM or a HUP sent to it, which reaches the
# command; it opens with the day; and each refuses a wrong call.
#
# Usage: git-upkeep-waits-for-a-free-machine.sh A_BUILD_IS_ON ONCE_FREE
set -euo pipefail

a_build_is_on=$1
once_free=$2
here=$(mktemp -d)
trap 'rm -rf -- "${here}"' EXIT
: >"${here}/said"

fail() {
	echo "FAILED: $*" >&2
	echo "it said:" >&2
	cat "${here}/said" >&2
	exit 1
}
says() {
	grep -qF -- "$1" "${here}/said" || fail "$2: it didn't say '$1'"
}

# A stand-in for pgrep, which notes what it was asked, a bar after
# each word, says a line of its own each way, which the command must
# keep out of what it says, and ends as the file named for the
# asking's number says, or 1 where there is none.
cat >"${here}/pgrep" <<EOF
#!${BASH}
echo "a line of pgrep's own"
echo "a complaint of pgrep's own" >&2
printf '%s|' "\$@" >>"${here}/pgrep-asked"
echo >>"${here}/pgrep-asked"
asked=\$(wc -l <"${here}/pgrep-asked")
[[ ! -e ${here}/pgrep-ends-\${asked} ]] || exit "\$(<"${here}/pgrep-ends-\${asked}")"
exit 1
EOF
chmod +x "${here}/pgrep"
export UPKEEP_PGREP=${here}/pgrep
lock=${here}/building

# Asks whether a build is on, keeping what it said and how it ended,
# and ending it where it hangs, which fails the case that asked.
status=0
asks() {
	rm -f "${here}/pgrep-asked"
	status=0
	timeout 60 "${a_build_is_on}" "${lock}" >"${here}/said" 2>&1 || status=$?
}
# Waits until the machine's own pgrep finds the process numbered $2
# under the whole name $1, keeping what it last said in `named`: a
# stand-in bears its name only once it has become the copy, a moment
# after it is started. It asks every tenth of a second, and gives up
# after three hundred asks, long enough for a builder under load,
# leaving whoever asked to say what wasn't found.
named=
shows_as() {
	local name=${1//./\\.}
	for _ in {1..300}; do
		named=$(PATH=${PATH}:/usr/bin pgrep -x "${name}" 2>&1) || true
		[[ $'\n'${named}$'\n' != *$'\n'"$2"$'\n'* ]] || return 0
		sleep 0.1
	done
}
# Asks the same with nowhere for it to say anything.
asks_unheard() {
	rm -f "${here}/pgrep-asked"
	: >"${here}/said"
	status=0
	timeout 60 "${a_build_is_on}" "${lock}" >&- 2>&- || status=$?
}
ended() {
	[[ ${status} == "$1" ]] || fail "$2: it ended ${status}, not $1"
}

# No build: none of the four, and no lock. It says nothing, having
# asked once for each, the nix build's two words as one and root's nix
# by root's account and the whole name.
asks
ended 1 "no build"
[[ ! -s ${here}/said ]] || fail "with no build on it said something"
wanted=$'-x|\\.?cargo(-wrapped)?|\n-x|\\.?rustc(-wrapped)?|\n-f|nix build|\n-u|0|-x|nix|'
[[ $(<"${here}/pgrep-asked") == "${wanted}" ]] || fail "pgrep was asked '$(<"${here}/pgrep-asked")', not once each for a cargo, a rustc, a nix build and root's nix"

# Each of the four is a build, said by its name.
echo 0 >"${here}/pgrep-ends-1"
asks
ended 0 "a cargo"
says "git-upkeep-a-build-is-on: a cargo runs here" "a cargo"
rm -f "${here}/pgrep-ends-1"
echo 0 >"${here}/pgrep-ends-2"
asks
ended 0 "a rustc"
says "git-upkeep-a-build-is-on: a rustc runs here" "a rustc"
rm -f "${here}/pgrep-ends-2"
echo 0 >"${here}/pgrep-ends-4"
asks
ended 0 "root's nix"
[[ $(<"${here}/said") == "git-upkeep-a-build-is-on: root's nix runs here" ]] || fail "with root's nix found it said more or other than that"
# A sign it can't say is found all the same: with nowhere to write, it
# ends as it does with somewhere.
asks_unheard
ended 0 "root's nix, with nowhere to say so"
rm -f "${here}/pgrep-ends-4"
echo 0 >"${here}/pgrep-ends-3"
asks
ended 0 "a nix build"
says "a nix build runs here" "a nix build"

# A pgrep that can't say of one rules no build out, though it finds
# none of the others, and a build it does find is still one.
echo 3 >"${here}/pgrep-ends-1"
asks
ended 0 "a nix build beside a pgrep that can't say"
rm -f "${here}/pgrep-ends-3"
asks
ended 69 "a pgrep that can't say"
says "it can't tell whether a cargo runs here (pgrep exited 3)" "a pgrep that can't say"
rm -f "${here}/pgrep-ends-1"
# Of root's nix too, the last it asks for.
echo 2 >"${here}/pgrep-ends-4"
asks
ended 69 "a pgrep that can't say of root's nix"
says "it can't tell whether root's nix runs here (pgrep exited 2)" "a pgrep that can't say of root's nix"
asks_unheard
ended 69 "a pgrep that can't say, with nowhere to say so"
rm -f "${here}/pgrep-ends-4"

# The machine's own pgrep finds a process named as a cargo is, and as
# nixpkgs names the one it wraps: a copy of this shell under each name.
# A Mac's builder has its pgrep in /usr/bin and off its path.
for name in cargo .cargo-wrapped; do
	cp "${BASH}" "${here}/${name}"
	"${here}/${name}" -c 'while :; do sleep 1; done' &
	stands_in=$!
	shows_as "${name}" "${stands_in}"
	status=0
	PATH=${PATH}:/usr/bin UPKEEP_PGREP='' timeout 60 "${a_build_is_on}" "${lock}" >"${here}/said" 2>&1 || status=$?
	kill "${stands_in}" 2>/dev/null || true
	wait "${stands_in}" 2>/dev/null || true
	ended 0 "a process named ${name}, asked of the machine's own pgrep"
	says "a cargo runs here" "a process named ${name}"
done

# The machine's own pgrep takes the words root's nix is asked for by,
# and by them leaves out a nix that isn't root's: a copy of this shell
# under that name, which it finds by the name alone. Another nix of
# root's may well run beside this on a builder, so only this one's
# number is looked for, and an account that is root itself can't tell
# the two apart.
cp "${BASH}" "${here}/nix"
"${here}/nix" -c 'while :; do sleep 1; done' &
stands_in=$!
shows_as nix "${stands_in}"
status=0
roots=$(PATH=${PATH}:/usr/bin pgrep -u 0 -x nix 2>&1) || status=$?
kill "${stands_in}" 2>/dev/null || true
wait "${stands_in}" 2>/dev/null || true
{
	echo "asked for a nix by its name, looking for ${stands_in}: ${named}"
	echo "asked for root's nix: ${roots}"
} >"${here}/said"
[[ $'\n'${named}$'\n' == *$'\n'"${stands_in}"$'\n'* ]] || fail "the machine's own pgrep didn't find a process named nix by its name"
[[ ${status} == [01] ]] || fail "the machine's own pgrep ended ${status} asked for root's nix, not 0 or 1"
account=$(id -u)
if [[ ${account} != 0 && $'\n'${roots}$'\n' == *$'\n'"${stands_in}"$'\n'* ]]; then
	fail "the machine's own pgrep counted this account's nix as root's"
fi

# The lock held by a process that runs, this one, is a build.
ln -s "$$ keeps-up 0123abc" "${lock}"
asks
ended 0 "a lock a running process holds"
says "a build holds ${lock}" "a lock a running process holds"
[[ ! -e ${here}/pgrep-asked ]] || fail "pgrep was asked though the lock had answered"
# One over three hours old is nobody's, and so is one whose holder is
# gone: a process that has ended and been waited for.
touch -h -d '4 hours ago' "${lock}"
asks
ended 1 "a lock over three hours old"
# One dated ahead of the clock is nobody's either, or it would hold
# for as long as its date said.
touch -h -d '2 hours' "${lock}"
asks
ended 1 "a lock dated two hours ahead"
true &
gone=$!
wait "${gone}"
ln -sfn "${gone} keeps-up 0123abc" "${lock}"
asks
ended 1 "a lock whose holder is gone"
# Words that name no process hold it by its age alone.
ln -sfn "somebody builds" "${lock}"
asks
ended 0 "a lock that names no process"
# What lies there that is no link holds nothing, and is never opened: a
# pipe there would hold whoever opened it.
rm -f "${lock}"
mkfifo "${lock}"
asks
ended 1 "a pipe at the lock's name"
rm -f "${lock}"

# A wrong call is refused.
status=0
"${a_build_is_on}" one two >"${here}/said" 2>&1 || status=$?
ended 64 "two locks"
status=0
"${a_build_is_on}" --help >"${here}/said" 2>&1 || status=$?
ended 0 "--help"
says "Usage: git-upkeep-a-build-is-on [LOCK]" "--help"

# A bar that notes it was asked, moves the clock ahead by what the file
# named for the asking's number says, and ends as the file named for
# that number says, or 1; one that never answers, and one that doesn't
# end when told to either; a date whose clock is the machine's moved
# ahead by the seconds in a file, and to which the time of day the job
# is due is the second in another; and the command the job would run,
# which notes each run and with what, moves the clock ahead as a bar
# does, and ends as the file named for the run's number says, or 7.
cat >"${here}/bar" <<EOF
#!${BASH}
echo asked >>"${here}/bar-asked"
asked=\$(wc -l <"${here}/bar-asked")
[[ ! -e ${here}/bar-moves-\${asked} ]] || cp "${here}/bar-moves-\${asked}" "${here}/ahead"
[[ ! -e ${here}/bar-ends-\${asked} ]] || exit "\$(<"${here}/bar-ends-\${asked}")"
exit 1
EOF
printf '#!%s\nsleep infinity\n' "${BASH}" >"${here}/no-answer"
printf '#!%s\ntrap "" TERM\nwhile :; do sleep 1; done\n' "${BASH}" >"${here}/deaf"
cat >"${here}/date" <<EOF
#!${BASH}
case \$1 in
+%s) echo \$((\$(date +%s) + \$(<"${here}/ahead"))) ;;
-d) cat "${here}/due" ;;
*) exec date "\$@" ;;
esac
EOF
cat >"${here}/the-job" <<EOF
#!${BASH}
echo "\$*" >"${here}/the-job-ran"
echo ran >>"${here}/the-job-runs"
run=\$(wc -l <"${here}/the-job-runs")
[[ ! -e ${here}/job-moves-\${run} ]] || cp "${here}/job-moves-\${run}" "${here}/ahead"
[[ ! -e ${here}/job-ends-\${run} ]] || exit "\$(<"${here}/job-ends-\${run}")"
exit 7
EOF
chmod +x "${here}/bar" "${here}/no-answer" "${here}/deaf" "${here}/date" "${here}/the-job"
export UPKEEP_DATE=${here}/date UPKEEP_ASKS_APART=0

# Starts the job behind the bars given, with three tries a second
# apart, as many seconds after it was due as LATE says, or none.
late=0
starts() {
	local now
	rm -f "${here}/the-job-ran" "${here}/the-job-runs" "${here}/bar-asked"
	now=$(date +%s)
	echo "$((now - late))" >"${here}/due"
	echo 0 >"${here}/ahead"
	status=0
	"${once_free}" 03:09 3 1 "$@" --then "${here}/the-job" one two >"${here}/said" 2>&1 || status=$?
}
bar_asked() {
	local times
	times=$(wc -l <"${here}/bar-asked")
	[[ ${times} == "$1" ]] || fail "$2: the bar was asked ${times} times, not $1"
}
passed_by() {
	ended 75 "$2"
	[[ ! -e ${here}/the-job-ran ]] || fail "$2: the job was run"
	says "$1" "$2"
}
job_ran() {
	local times=0
	[[ ! -e ${here}/the-job-runs ]] || times=$(wc -l <"${here}/the-job-runs")
	[[ ${times} == "$1" ]] || fail "$2: the job was run ${times} times, not $1"
}

# Nothing bars it: it runs the job, with its words and its exit,
# once, having asked each bar twice and said the day.
starts "${here}/bar" "${here}/bar"
ended 7 "with nothing barring it"
[[ $(<"${here}/the-job-ran") == "one two" ]] || fail "the job wasn't run with its own words"
job_ran 1 "with nothing barring it"
bar_asked 4 "two bars that each let it"
today=$(date +%F)
says "git-upkeep: ${today} " "with nothing barring it"

# With no bar at all it runs the job as well.
starts
ended 7 "with no bar"

# A job that leaves with 75, as one a bar met part way, is taken up
# again at the next try still due, the bars asked anew, and its next
# end is the night's. Tries are moments on the clock, here a thousand
# seconds apart, and each job moves the clock to four seconds short
# of the try it is to be taken up at, which are the seconds each case
# then waits: fewer, and a slow machine would run it past that try.
starts_far_apart() {
	local tries=$1
	shift
	rm -f "${here}/the-job-ran" "${here}/the-job-runs" "${here}/bar-asked"
	date +%s >"${here}/due"
	echo 0 >"${here}/ahead"
	status=0
	"${once_free}" 03:09 "${tries}" 1000 "$@" --then "${here}/the-job" one two >"${here}/said" 2>&1 || status=$?
}
echo 75 >"${here}/job-ends-1"
echo 996 >"${here}/job-moves-1"
starts_far_apart 3 "${here}/bar"
ended 7 "a job that left with 75 once"
says "at try 2 of 3, since it left with 75" "a job that left with 75 once"
job_ran 2 "a job that left with 75 once"
bar_asked 4 "a job taken up again"
# A bar that holds the try after it says that nothing more was run.
echo 0 >"${here}/bar-ends-3"
starts_far_apart 2 "${here}/bar"
ended 75 "a job that left with 75 and was barred after"
says "bar still bars it at the last of 2 tries, so nothing more was run" "a job that left with 75 and was barred after"
job_ran 1 "a job that left with 75 and was barred after"
rm -f "${here}/bar-ends-3"
# One that ran past the second try is taken up at the third, and one
# that ran past the third not at all.
echo 1996 >"${here}/job-moves-1"
starts_far_apart 3
ended 7 "a job that ran past the second try"
says "at try 3 of 3, since it left with 75" "a job that ran past the second try"
job_ran 2 "a job that ran past the second try"
echo 2500 >"${here}/job-moves-1"
starts_far_apart 3
ended 75 "a job that ran past the last try"
says "the job left with 75 at try 1 and none of 3 is left, so it isn't taken up again" "a job that ran past the last try"
job_ran 1 "a job that ran past the last try"
# One that leaves so at every try is run at each, and no more: the
# second run's clock allows for the seconds the first wait took.
echo 996 >"${here}/job-moves-1"
echo 75 >"${here}/job-ends-2"
echo 1992 >"${here}/job-moves-2"
echo 75 >"${here}/job-ends-3"
starts_far_apart 3
ended 75 "a job that left with 75 at every try"
says "the job left with 75 at try 3 and none of 3 is left" "a job that left with 75 at every try"
job_ran 3 "a job that left with 75 at every try"
rm -f "${here}"/job-moves-* "${here}"/job-ends-*

# A TERM or a HUP sent to it reaches the job, and a job that then
# leaves with 75 isn't taken up again: a job that says it started and
# under which number, notes the TERM it gets and leaves with 75. The
# starter is given a minute, so that one that passes nothing on fails
# its case and holds nothing up, and the job it left is then ended;
# what times it passes a signal to the starter alone, not to the job.
cat >"${here}/the-long-job" <<EOF
#!${BASH}
trap 'echo told >>"${here}/the-long-job-told"; exit 75' TERM
echo \$\$ >"${here}/the-long-job-is"
echo ran >>"${here}/the-job-runs"
while :; do sleep 0.1; done
EOF
chmod +x "${here}/the-long-job"
for signal in TERM HUP; do
	rm -f "${here}/the-job-runs" "${here}/the-long-job-told" "${here}/the-long-job-is"
	date +%s >"${here}/due"
	echo 0 >"${here}/ahead"
	timeout --foreground 60 "${once_free}" 03:09 3 1 --then "${here}/the-long-job" >"${here}/said" 2>&1 &
	starter=$!
	# Until the job says it runs: every tenth of a second, and for
	# thirty seconds at most, after which the case fails by its count.
	for _ in {1..300}; do
		[[ ! -e ${here}/the-job-runs ]] || break
		sleep 0.1
	done
	kill -s "${signal}" "${starter}"
	status=0
	wait "${starter}" || status=$?
	kill "$(<"${here}/the-long-job-is")" 2>/dev/null || true
	ended 75 "a ${signal} sent while the job ran"
	[[ -e ${here}/the-long-job-told ]] || fail "a ${signal} sent to it didn't reach the job"
	job_ran 1 "a ${signal} sent while the job ran"
done

# Barred at the first try and free at the second: it waits and runs.
echo 0 >"${here}/bar-ends-1"
starts "${here}/bar"
ended 7 "barred at the first try only"
says "waits 1 s, since bar bars it at try 1 of 3" "barred at the first try only"
bar_asked 3 "a bar met at the first try only"

# Free at a try's first ask and barred at its second, as by a build
# between two of its steps: that try doesn't start it, the next does.
rm -f "${here}/bar-ends-1"
echo 0 >"${here}/bar-ends-2"
starts "${here}/bar"
ended 7 "barred at the first try's second ask only"
says "waits 1 s, since bar bars it at try 1 of 3" "barred at the first try's second ask only"
bar_asked 4 "a bar met at the first try's second ask only"

# Barred at every try, by one that says so, can't tell, doesn't
# answer or doesn't end when its time is up: it runs nothing.
echo 0 >"${here}/bar-ends-1"
echo 0 >"${here}/bar-ends-2"
echo 2 >"${here}/bar-ends-3"
starts "${here}/bar"
passed_by "bar, which ended 2, still bars it at the last of 3 tries, so nothing was run" "barred at every try"
bar_asked 3 "a bar met at each of three tries"
rm -f "${here}"/bar-ends-*
status=0
for bar in no-answer deaf; do
	date +%s >"${here}/due"
	status=0
	UPKEEP_BAR_WAIT=1 timeout 60 "${once_free}" 03:09 1 0 "${here}/${bar}" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
	passed_by "${bar}, which didn't answer in 1 s, still bars it at the last of 1 tries" "the bar ${bar}"
done

# A try is held to the clock, since a machine's sleep stops its waits
# and not its clock. With a bar given a thousand seconds, asked twice,
# and a second between tries, the first try may come 2,001 seconds
# after the job was due and the second 4,002: the first at 1,500 runs
# the job and at 2,500 runs nothing, and so does a start before it was
# due, which only a hand makes.
export UPKEEP_BAR_WAIT=1000
late=1500 starts "${here}/bar"
ended 7 "a first try 1,500 s after it was due"
late=2500 starts "${here}/bar"
passed_by "came to try 1 over 1 s later than it was due by 03:09, as after a sleep, so nothing was run" "a first try 2,500 s after it was due"
[[ ! -e ${here}/bar-asked ]] || fail "a bar was asked at a try that came late"
late=-600 starts "${here}/bar"
passed_by "before it was due at 03:09, so nothing was run" "a start ten minutes before it was due"
# The second try, after a first the bar held and a clock it moved
# ahead: by 3,000 seconds it runs the job, by 5,000 it runs nothing.
echo 0 >"${here}/bar-ends-1"
echo 3000 >"${here}/bar-moves-1"
starts "${here}/bar"
ended 7 "a second try 3,000 s after the job was due"
echo 5000 >"${here}/bar-moves-1"
starts "${here}/bar"
passed_by "came to try 2 over 1 s later than it was due by 03:09" "a second try 5,000 s after the job was due"
bar_asked 1 "a second try that came late"
rm -f "${here}"/bar-ends-* "${here}"/bar-moves-*
unset UPKEEP_BAR_WAIT

# A wrong call is refused, and a bar that isn't there is said.
status=0
"${once_free}" 03:09 3 1 "${here}/bar" "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "without --then"
status=0
"${once_free}" 03:09 0 1 "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "no try at all"
status=0
"${once_free}" 03:09 3 soon "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "a wait that is no count"
for due in 3:09 24:00 03:60 soon; do
	status=0
	"${once_free}" "${due}" 3 1 "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
	ended 64 "${due} as the time it is due"
done
status=0
UPKEEP_ASKS_APART=soon "${once_free}" 03:09 3 1 "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "a wait between two asks that is no count"
status=0
"${once_free}" 03:09 3 1 "${here}/no-such-bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 66 "a bar that isn't there"
[[ ! -e ${here}/the-job-ran ]] || fail "the job was run on a wrong call"
status=0
"${once_free}" --help >"${here}/said" 2>&1 || status=$?
ended 0 "--help"
says "Usage: git-upkeep-once-free DUE TRIES EVERY BAR..." "--help"
