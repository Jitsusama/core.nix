#!/usr/bin/env bash
# The test of roots-git.sh, root's git for update-to-main on NixOS. Run as
# root, it asks systemd-run for a scope with --scope and MemoryHigh 4G,
# MemoryMax 8G and MemorySwapMax 1G, and git runs once inside it, given
# every word as it was, its output and its answer passed on, the scope's
# mark left in nobody's environment. When systemd-run makes no scope and
# answers 1 itself, git still runs once, uncapped, its own answer passed
# on and the fallback said on stderr, so systemd-run's 1 never stands for
# git's. Run as anyone else, git runs as it is and systemd-run is never
# asked. git and systemd-run are stand-ins saying what they were asked;
# root is the uid the test runs as.
#
#   roots-git-test.sh ROOTS-GIT
set -euo pipefail

wrapper=$1
work=${PWD}/roots-git
mkdir -p "${work}/bin"
asked=${work}/asked

# git says what it was asked and whether the scope's mark reached it,
# prints its words, and answers what the test sets.
cat > "${work}/bin/git" << EOF
#!${BASH}
printf 'git %s mark=%s\n' "\$*" "\${UPDATE_TO_MAIN_GIT_IN_SCOPE:-none}" >> ${asked}
printf 'out:%s\n' "\$@"
[ "\$(cat ${work}/answer)" != hang ] || exec sleep infinity
exit "\$(cat ${work}/answer)"
EOF
# systemd-run says what it was asked, then runs what follows -- in the
# scope it made, or, when the test says it can't, answers 1 itself.
cat > "${work}/bin/systemd-run" << EOF
#!${BASH}
printf 'systemd-run %s\n' "\$*" >> ${asked}
[ "\$(cat ${work}/scope)" = made ] || exit 1
while [ "\$1" != -- ]; do shift; done
shift
exec "\$@"
EOF
chmod +x "${work}/bin/git" "${work}/bin/systemd-run"

# The wrapper as roots-git.nix makes it, root being the uid named, and
# its shebang this test's bash, as patchShebangs gives it in the build.
made() {
  sed -e "1s|.*|#!${BASH}|" -e "s|@git@|${work}/bin/git|g" -e "s|@systemdRun@|${work}/bin/systemd-run|g" \
    -e "s|@root@|$1|g" "${wrapper}" > "${work}/git-as-$1"
  chmod +x "${work}/git-as-$1"
  echo "${work}/git-as-$1"
}

fail() {
  echo "roots-git: $1" >&2
  echo "asked:" >&2
  cat "${asked}" >&2
  exit 1
}

# Runs the wrapper made for root $1, the scope $2 and git answering $3,
# with two words, one holding a space; keeps its output, errors and answer.
run() {
  : > "${asked}"
  echo "$2" > "${work}/scope"
  echo "$3" > "${work}/answer"
  wrapped=$(made "$1")
  answered=0
  "${wrapped}" fetch 'a b' > "${work}/out" 2> "${work}/err" || answered=$?
  gits=$(grep -c '^git ' "${asked}" || true)
  out=$(< "${work}/out")
  err=$(< "${work}/err")
}

me=$(id -u)

run "${me}" made 3
[[ ${answered} -eq 3 ]] || fail "in a scope, git's answer 3 came back as ${answered}"
grep -qx 'systemd-run --scope --quiet --collect -p MemoryHigh=4G -p MemoryMax=8G -p MemorySwapMax=1G -- .*/git-as-[0-9]* fetch a b' "${asked}" \
  || fail "root's git didn't ask for a scope capped at 4G high, 8G at most and 1G of swap"
[[ ${gits} -eq 1 ]] || fail "in a scope, git didn't run exactly once"
grep -qx 'git fetch a b mark=none' "${asked}" || fail "in a scope, git ran with other words or with the scope's mark"
[[ ${out} == $'out:fetch\nout:a b' ]] || fail "in a scope, git's output or its words didn't pass through: ${out}"
[[ -z ${err} ]] || fail "in a scope, the wrapper said something: ${err}"

for answer in 0 1; do
  run "${me}" refused "${answer}"
  [[ ${answered} -eq ${answer} ]] \
    || fail "with no scope made, git's answer ${answer} came back as ${answered}"
  [[ ${gits} -eq 1 ]] || fail "with no scope made, git didn't run exactly once"
  grep -qx 'git fetch a b mark=none' "${asked}" || fail "with no scope made, git ran with other words or the mark"
  [[ ${err} == *'made no scope for git (it answered 1), so git runs uncapped'* ]] \
    || fail "with no scope made, the wrapper didn't say git runs uncapped"
done

run $((me + 1)) made 2
[[ ${answered} -eq 2 ]] || fail "as anyone but root, git's answer 2 came back as ${answered}"
! grep -q '^systemd-run' "${asked}" || fail "as anyone but root, systemd-run was asked for a scope"
grep -qx 'git fetch a b mark=none' "${asked}" || fail "as anyone but root, git ran with other words"

# A TERM to the group the wrapper leads, as update-to-main sends at a stop
# or once a read has heard enough, ends git and leaves no marks folder.
: > "${asked}"
echo made > "${work}/scope"
echo hang > "${work}/answer"
mkdir -p "${work}/tmp"
wrapped=$(made "${me}")
set -m
TMPDIR=${work}/tmp "${wrapped}" fetch 'a b' > /dev/null 2>&1 &
group=$!
set +m
for ((look = 0; look < 400; look++)); do
  grep -q '^git ' "${asked}" && break
  sleep 0.05
done
grep -q '^git ' "${asked}" || fail "the hanging git never started"
kill -TERM -- "-${group}"
ended=0
wait "${group}" || ended=$?
[[ ${ended} -ne 0 ]] || fail "a TERM to the wrapper's group didn't end it"
left=$(ls -A "${work}/tmp")
[[ -z ${left} ]] || fail "a TERM to the wrapper's group left its marks folder: ${left}"

echo "roots-git: every case passed"
