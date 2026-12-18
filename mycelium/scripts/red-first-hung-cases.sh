# shellcheck shell=bash
# The red-first check's cases of a run of the tests that ends with no
# result of a test: one that never ends, which is ended at the bound
# and said as hung, by cargo's word that it ran long, by the line a
# test program on one thread left open, or by no name at all; what
# is no such test, a build that says nothing for longer than the
# bound and a test that ran long and then ended; a signal that ends
# the check, which ends cargo with it; and a test that dies by a
# signal. Sourced by red-first-test.sh once its repository stands
# and it can keep a run's end.

: "${check:?Source red-first-hung-cases.sh from red-first-test.sh}" "${work:?}" "${failed:?}"

# A cargo that says what the file `says` holds, line by line, and then
# stays for good, with a program it started staying beside it, as a
# test that never ends does; it keeps both their numbers in `as`. A
# line `(a build)` has it say nothing for longer than the bound each
# case here names, `(a while)` for less than that, `(begun) NAME` has
# it say the line libtest on one thread leaves open as it begins a
# test, and `(ends)` ends it as a cargo whose tests failed. With a
# file `deaf` beside those, neither program ends when asked to.
export STAYS="${work}/stays"
mkdir "${STAYS}"
printf '#!%s\n' "${BASH}" > "${work}/staying-cargo"
cat >> "${work}/staying-cargo" << 'EOF'
[[ ! -e ${STAYS}/deaf ]] || trap '' TERM
echo "$$" > "${STAYS}/as"
echo "   Compiling stand-in v0.1.0 ($(pwd -P))"
while IFS= read -r line; do
  case ${line} in
    '(a build)') sleep 3 ;;
    '(a while)') sleep 1 ;;
    '(begun) '*) printf 'test %s ... ' "${line#* }" ;;
    '(ends)') exit 101 ;;
    *) echo "${line}" ;;
  esac
done < "${STAYS}/says"
sleep infinity &
echo "$!" >> "${STAYS}/as"
wait
EOF
chmod +x "${work}/staying-cargo"

# One run of the check over the change that adds `holds`, with that
# cargo saying the lines given, under a bound of `$1` seconds. A
# check that ends no such run would hold this suite for good, so the
# run is ended a minute on, its group with it, and then ends 124.
stays_run() {
  local bound=$1
  shift
  printf '%s\n' "$@" > "${STAYS}/says"
  got=0
  said=$(RED_FIRST_BOUND=${bound} RED_FIRST_CARGO="${work}/staying-cargo" \
    timeout -k 5 60 bash "${check}" main red 2>&1) || got=$?
}
# Whether the last run ended 2, nothing judged, on a last line that
# opens with the word, `names` and `how`, and whether neither program
# of its cargo stands: each is looked for until it is gone, thirty
# seconds at the most, and ended here where it isn't. Nothing waits
# those out but a program that stands, so a slow machine's seconds
# fail no case here.
hung() {
  local names=$1 how=$2 why=$3 pid tries
  if ((got != 2)) || [[ ${said} == *"red: "* ]]; then
    echo "FAIL ${why}: it exited ${got}, saying: ${said}" >&2
    failed=1
  fi
  last "Hung on main's code: ${names}. ${how}, so the run was ended, its process group" \
    "${why}, and its last line names it"
  while read -r pid; do
    for tries in {1..150} stays; do
      kill -0 "${pid}" 2> /dev/null || break
      sleep 0.2
    done
    [[ ${tries} == stays ]] || continue
    echo "FAIL ${why}, and nothing cargo ran is left standing: ${pid} stands" >&2
    kill -KILL "${pid}" 2> /dev/null
    failed=1
  done < "${STAYS}/as"
}

stays_run 1 "running 3 tests" "test tests::holds_and_more ... ok" \
  "test tests::slow has been running for over 60 seconds" \
  "test tests::holds has been running for over 60 seconds" "test tests::slow ... ok"
hung "tests::holds" \
  "Cargo said each had run for over 60 seconds, and none said a result in the 1 seconds after" \
  "a test that says no result for the bound after cargo said it ran long is hung"
if [[ ${said} != *$'\n'"hung: tests::holds"$'\n'* || ${said} == *"hung: tests::slow"* ]]; then
  echo "FAIL and it alone is said as hung, on a line of its own: ${said}" >&2
  failed=1
fi
stays_run 1 "running 1 test" "(begun) tests::holds"
hung "tests::holds" "Its test program had begun it and said nothing more for 1 seconds" \
  "a test a program on one thread began and never ended is hung"
touch "${STAYS}/deaf"
stays_run 1 "running 1 test"
hung "no test cargo names" \
  "A test program said nothing for 1 seconds, and no line of it says which test it stood in" \
  "a test program that says nothing for the bound is hung, and killed where it won't end"
if [[ ${said} != *"The run said last:"*"running 1 test"* ]]; then
  echo "FAIL and what the run said last stands above: ${said}" >&2
  failed=1
fi
rm "${STAYS}/deaf"

# What is no test hung: a build, which says nothing for minutes, as
# that of the doc tests after a test program that died and said no
# result, and a test that ran long and ended inside the bound. That
# bound is a minute and the test ends a second into it, so the run
# is no longer for it and a slow machine's seconds make no test hung.
stays_run 1 "running 1 test" "error: test failed, to rerun pass \`--lib\`" \
  "   Doc-tests stand-in" "(a build)" "test tests::holds ... FAILED" "(ends)"
if ((got != 0)) || [[ ${said} != *"red: holds"* ]]; then
  echo "FAIL a build that says nothing for longer than the bound is bounded by nothing: it" \
    "exited ${got}, saying: ${said}" >&2
  failed=1
fi
stays_run 60 "running 1 test" "test tests::holds has been running for over 60 seconds" \
  "(a while)" "test tests::holds ... FAILED" "(ends)"
if ((got != 0)) || [[ ${said} != *"red: holds"* ]]; then
  echo "FAIL a test that ran long and ended inside the bound is judged as any is: it exited" \
    "${got}, saying: ${said}" >&2
  failed=1
fi

# Cargo stands in a group of its own, so a signal sent to the check
# reaches it only by the check's hand. The check is given thirty
# seconds to reach its cargo, and is asked to end as soon as it has.
printf '%s\n' "running 1 test" > "${STAYS}/says"
rm "${STAYS}/as"
RED_FIRST_CARGO="${work}/staying-cargo" bash "${check}" main red > "${STAYS}/said" 2>&1 &
asking=$!
for tries in {1..150} never; do
  stands=$(wc -l 2> /dev/null < "${STAYS}/as") || stands=0
  ((stands < 2)) || break
  sleep 0.2
done
kill -TERM "${asking}"
got=0
wait "${asking}" || got=$?
said=$(< "${STAYS}/said")
if [[ ${tries} == never ]] || ((got != 143)); then
  echo "FAIL a check ended by a signal as cargo runs ends as that signal: cargo began" \
    "${tries}, and it exited ${got}, saying: ${said}" >&2
  failed=1
fi
said+=$'\n'"Hung on main's code: none. No bound was met, so the run was ended, its process group"
got=2
hung none "No bound was met" "a check ended by a signal ends its cargo with it"

# A test that dies by a signal is no compiler breaking on its
# threads, though cargo says both in the same words: it is built
# once, and nothing is said of the compiler.
git checkout -q -b aborts main
add_test holds '#[test]'
touch aborts
commit 'test(src): hold it where the test dies by a signal'
echo 'plain weak holds' > src/lib.rs
commit 'fix(src): make it hold'
RED_FIRST_THREADS=4 kept_run "${work}/tree" main aborts
kept 2 "said no test's result" built-for "--lib"$'\n'"every target" \
  "a test that dies by a signal is built once for each run of it"
if [[ ${said} == *"the compiler broke"* ]]; then
  echo "FAIL and isn't laid to the compiler: ${said}" >&2
  failed=1
fi
