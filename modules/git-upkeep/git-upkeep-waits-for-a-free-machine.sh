# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep-a-build-is-on and git-upkeep-once-free, over stand-ins for
# pgrep, for a bar and for the job.
#
# The first says a build is on where pgrep finds a cargo, a rustc or a
# nix build, each asked for as the Mac's builder tells them, at either
# of its two asks, or where the lock is a link under three hours old
# whose holder runs; says none where pgrep finds none and the lock is
# absent, a file, old or a gone holder's; never opens what lies at the
# lock's name; and says it can't tell where pgrep can't.
#
# The second becomes the command it is given, with its own exit, once
# every bar ends 1, asking again after its wait where one doesn't, and
# runs nothing and exits 75 where one bars every try, can't tell or
# doesn't answer, or where a try comes later than it was due; it opens
# with the day; and each refuses a wrong call.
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

# A stand-in for pgrep, which notes what it was asked and ends as the
# file named for the asking's number says, or 1 where there is none.
cat >"${here}/pgrep" <<EOF
#!${BASH}
echo "\$*" >>"${here}/pgrep-asked"
asked=\$(wc -l <"${here}/pgrep-asked")
[[ ! -e ${here}/pgrep-ends-\${asked} ]] || exit "\$(<"${here}/pgrep-ends-\${asked}")"
exit 1
EOF
chmod +x "${here}/pgrep"
export UPKEEP_PGREP=${here}/pgrep UPKEEP_ASKS_APART=1
lock=${here}/building

# Asks whether a build is on, keeping what it said and how it ended.
status=0
asks() {
	rm -f "${here}/pgrep-asked"
	status=0
	"${a_build_is_on}" "${lock}" >"${here}/said" 2>&1 || status=$?
}
ended() {
	[[ ${status} == "$1" ]] || fail "$2: it ended ${status}, not $1"
}

# No build: none of the three at either ask, and no lock. It says
# nothing, having asked for each as the builder tells it, twice.
began=${SECONDS}
asks
ended 1 "no build"
[[ ! -s ${here}/said ]] || fail "with no build on it said something"
wanted=$'-x cargo\n-x rustc\n-f nix build\n-x cargo\n-x rustc\n-f nix build'
[[ $(<"${here}/pgrep-asked") == "${wanted}" ]] || fail "pgrep was asked '$(<"${here}/pgrep-asked")', not for a cargo, a rustc and a nix build, twice"
((SECONDS - began >= 1)) || fail "its two asks came less than their second apart"

# A rustc at the second ask only, between two steps at the first.
echo 0 >"${here}/pgrep-ends-5"
asks
ended 0 "a rustc at the second ask"
says "git-upkeep-a-build-is-on: a rustc runs here" "a rustc at the second ask"
rm -f "${here}/pgrep-ends-5"
echo 0 >"${here}/pgrep-ends-3"
asks
ended 0 "a nix build"
says "a nix build runs here" "a nix build"
rm -f "${here}/pgrep-ends-3"

# A pgrep that can't say rules no build out, though a later ask finds
# none.
echo 3 >"${here}/pgrep-ends-1"
asks
ended 69 "a pgrep that can't say"
says "it can't tell whether a cargo runs here (pgrep exited 3)" "a pgrep that can't say"
rm -f "${here}/pgrep-ends-1"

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
UPKEEP_ASKS_APART=soon "${a_build_is_on}" >"${here}/said" 2>&1 || status=$?
ended 64 "a wait that is no count"
status=0
"${a_build_is_on}" --help >"${here}/said" 2>&1 || status=$?
ended 0 "--help"
says "Usage: git-upkeep-a-build-is-on [LOCK]" "--help"

# A bar that notes it was asked and ends as the file named for the
# asking's number says, or 1; one that never answers; and the command
# the job would run, which notes that it ran, with what and under
# which process.
cat >"${here}/bar" <<EOF
#!${BASH}
echo asked >>"${here}/bar-asked"
asked=\$(wc -l <"${here}/bar-asked")
[[ ! -e ${here}/bar-ends-\${asked} ]] || exit "\$(<"${here}/bar-ends-\${asked}")"
exit 1
EOF
printf '#!%s\nsleep infinity\n' "${BASH}" >"${here}/no-answer"
cat >"${here}/the-job" <<EOF
#!${BASH}
echo "\$*" >"${here}/the-job-ran"
echo "\${PPID}" >"${here}/the-job-ran-under"
exit 7
EOF
chmod +x "${here}/bar" "${here}/no-answer" "${here}/the-job"

# Starts the job behind the bars given, with three tries a second
# apart.
starts() {
	rm -f "${here}/the-job-ran" "${here}/bar-asked"
	status=0
	"${once_free}" 3 1 "$@" --then "${here}/the-job" one two >"${here}/said" 2>&1 || status=$?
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

# Nothing bars it: it becomes the job, with its words and its exit,
# having asked each bar once and said the day.
starts "${here}/bar" "${here}/bar"
ended 7 "with nothing barring it"
[[ $(<"${here}/the-job-ran") == "one two" ]] || fail "the job wasn't run with its own words"
[[ $(<"${here}/the-job-ran-under") == "$$" ]] || fail "the job ran under another process than the one that started git-upkeep-once-free"
bar_asked 2 "two bars that each let it"
today=$(date +%F)
says "git-upkeep: ${today} " "with nothing barring it"

# With no bar at all it becomes the job as well.
starts
ended 7 "with no bar"

# Barred at the first try and free at the second: it waits and runs.
echo 0 >"${here}/bar-ends-1"
starts "${here}/bar"
ended 7 "barred at the first try only"
says "waits 1 s, since bar bars it at try 1 of 3" "barred at the first try only"
bar_asked 2 "a bar met at the first try only"

# Barred at every try, by one that says so, can't tell or doesn't
# answer: it runs nothing.
echo 0 >"${here}/bar-ends-2"
echo 2 >"${here}/bar-ends-3"
starts "${here}/bar"
passed_by "bar, which ended 2, still bars it at the last of 3 tries, so nothing was run" "barred at every try"
bar_asked 3 "a bar met at each of three tries"
rm -f "${here}"/bar-ends-*
status=0
UPKEEP_BAR_WAIT=1 "${once_free}" 1 0 "${here}/no-answer" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
passed_by "no-answer, which didn't answer in 1 s, still bars it at the last of 1 tries" "a bar that doesn't answer"

# A try that comes over a wait later than it was due, as after a
# machine's sleep, runs nothing: here the bar takes two seconds where
# it was given none, with no wait between tries.
printf '#!%s\nsleep 2\nexit 0\n' "${BASH}" >"${here}/slow-bar"
chmod +x "${here}/slow-bar"
status=0
UPKEEP_BAR_WAIT=0 "${once_free}" 3 0 "${here}/bar" "${here}/slow-bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
passed_by "later than it was due" "a try that comes late"

# A wrong call is refused, and a bar that isn't there is said.
status=0
"${once_free}" 3 1 "${here}/bar" "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "without --then"
status=0
"${once_free}" 0 1 "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "no try at all"
status=0
"${once_free}" 3 soon "${here}/bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 64 "a wait that is no count"
status=0
"${once_free}" 3 1 "${here}/no-such-bar" --then "${here}/the-job" >"${here}/said" 2>&1 || status=$?
ended 66 "a bar that isn't there"
[[ ! -e ${here}/the-job-ran ]] || fail "the job was run on a wrong call"
status=0
"${once_free}" --help >"${here}/said" 2>&1 || status=$?
ended 0 "--help"
says "Usage: git-upkeep-once-free TRIES EVERY BAR..." "--help"
