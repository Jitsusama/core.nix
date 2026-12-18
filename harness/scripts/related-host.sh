#!/usr/bin/env bash
# Runs again, on the hosts' runtime, the test files a merged run's
# related tests found that ran no case, and writes what each did
# there into the report those tests left, as hgate-run.sh asks of
# main's copy in the package's folder of what git made of main and a
# head:
#
#   [HGATE_RUNTIME=PATH] [HGATE_RESULT=FILE] bash related-host.sh REPORT
#
# REPORT is the one vitest's json reporter wrote, and FILE the run's
# result, which is given a line `part related-host rc=N began T
# ended T` and under it the first three lines said here, wherever
# one was. The related tests
# run with no runtime, so a host's test that reaches a path both
# moved runs no case there, and the run left no line for a head whose
# every other test passed. On 18 December a head beside a change
# main made to lib/mesh/sense.ts was turned back so, 31 files of the
# hosts' reaching it, its whole gate green forty minutes before.
# Here those files run as host-gate.sh runs the whole of test:host on
# a room: on the runtime this machine's link names, else the one
# HGATE_RUNTIME names, brought where the machine doesn't hold it
# (hgate-run.sh finds it the same way, and is laid alone, so the two
# can share no file); with mycelium's client as host-attach.sh finds
# it; a case that failed asked once more; a missing pi failing its
# file rather than skipping it; and a file for each two cores, which
# vitest.config.ts caps, unless PI_HOST_WORKERS says how many.
#
# It ends as vitest did, having put what the report of that run says
# of each file in place of what REPORT said of it, and 0 with nothing
# said where REPORT can't be read or names no file that ran no case.
# A run that leaves no report of its own takes REPORT away, so nobody
# reads the first run's word for both. Where the room holds no
# runtime, or no mycelium, it runs none, leaves REPORT as it was and
# ends 0, having said why on a line opening `related-host: `: the
# files ran no case still, which is hgate-run.sh's to say.
set -u

report=${1:?related-host.sh REPORT}
again=${report%.json}-host.json
rm -f "$again"
began=$(date -u +%FT%TZ)

# Says a line, and keeps it for the result.
told=()
tell() {
  echo "related-host: $1"
  told+=("related-host: ${1:0:380}")
}

# Ends as asked, the result given what was said.
leave() {
  local ending one
  ending=$(date -u +%FT%TZ)
  if [[ -n ${HGATE_RESULT:-} && ${#told[@]} -gt 0 ]]; then
    echo "part related-host rc=$1 began $began ended $ending" >> "$HGATE_RESULT"
    for one in "${told[@]:0:3}"; do
      echo "${one//[[:cntrl:]]/}" >> "$HGATE_RESULT"
    done
  fi
  exit "$1"
}

# The files REPORT names no case of which passed or failed, one to a
# line, by the name vitest gave it.
listed=$(node -e '
  const said = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8"));
  for (const file of said.testResults) {
    const ended = (how) => file.assertionResults.some((one) => one.status === how);
    if (file.status !== "failed" && !ended("failed") && !ended("passed"))
      process.stdout.write(file.name + "\n");
  }' "$report" 2> /dev/null) || exit 0
[[ -n $listed ]] || exit 0
mapfile -t unrun <<< "$listed"
none="so the ${#unrun[@]} test file(s) that ran no case are run again on none"

named=${HGATE_RUNTIME:-}
runtime=$(readlink -f "${XDG_STATE_HOME:-$HOME/.local/state}/pi-host/runtime" 2> /dev/null)
if [[ -z $runtime || ! -e $runtime ]] && [[ -n $named ]]; then
  [[ -e $named ]] || nix-store -r "$named" > /dev/null 2>&1
  runtime=$named
fi
if [[ -z $runtime || ! -e $runtime ]]; then
  unbrought=
  [[ -z $named ]] || unbrought=", and $named couldn't be brought"
  tell "this machine's link names no runtime for the hosts$unbrought, $none"
  leave 0
fi

attach=
# shellcheck source=host-attach.sh
source "${BASH_SOURCE[0]%/*}/host-attach.sh"
if ! host_attach related-host; then
  tell "this room has no mycelium on its PATH, which the hosts' attach cases run, $none"
  leave 0
fi

cores=$(nproc 2> /dev/null) || cores=2
tell "${#unrun[@]} test file(s) that ran no case run again on the hosts' runtime $runtime"
env PI_HOST_REQUIRED=1 PI_HOST_RUNTIME="$runtime" MYCELIUM_BIN="$attach" PI_HOST_ASKS_TWICE=1 \
  PI_HOST_WORKERS="${PI_HOST_WORKERS:-$((cores / 2 > 0 ? cores / 2 : 1))}" \
  pnpm exec vitest run --project unit --project process \
  --reporter=default --reporter=json --outputFile.json="$again" "${unrun[@]}"
ended=$?

# What the second report says of a file stands in place of what the
# first said of it; a file it doesn't name is left as the first had it.
node -e '
  const { readFileSync, writeFileSync } = require("node:fs");
  const [first, second] = process.argv.slice(1).map((at) => JSON.parse(readFileSync(at, "utf8")));
  if (!Array.isArray(second.testResults)) process.exit(1);
  const ran = new Set(second.testResults.map((file) => file.name));
  first.testResults = first.testResults.filter((file) => !ran.has(file.name)).concat(second.testResults);
  writeFileSync(process.argv[1], JSON.stringify(first));' "$report" "$again" 2> /dev/null || {
  tell "the run on the hosts' runtime left no report of which files ran ($again), so ${report##*/} is taken away"
  rm -f "$report"
}
leave "$ended"
