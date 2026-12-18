#!/usr/bin/env bash
# hgate-run.sh's stand-in, as the main of a machine in laid-run.sh's
# cases holds it. It writes down the main it was told and whether it
# was told to weigh a merged tree, a line each run, in $FAKE_SAID/gate,
# the cores it was told are its own, or `untold`, in
# $FAKE_SAID/gate-cores, and what nix was told for it, on one line,
# in $FAKE_SAID/gate-nix;
# leaves a result in its folder's out; does what the case has the run
# of its number do (FAKE_GATE_DOES_<n>, a landing on main, as a run
# main moves under); and ends as the case says that run ends
# (FAKE_GATE_ENDS_<n>), 0 where it says nothing.
set -u
folder=${HGATE_FOLDER:?}
said=${FAKE_SAID:?}
mkdir -p "$folder/out" || exit 1
echo "main ${MAIN_SHA:-none} merged ${MERGED:-no}" >> "$said/gate"
echo "${HARNESS_GATE_CORES:-untold}" >> "$said/gate-cores"
echo "${NIX_CONFIG:-untold}" | paste -s -d ';' >> "$said/gate-nix"
count=$(wc -l < "$said/gate") || exit 1
count=$((count))
echo "stopped: the stand-in's run $count" > "$folder/out/result.txt"
does=FAKE_GATE_DOES_$count
if [[ -n ${!does:-} ]]; then
  bash -c "${!does}" < /dev/null || exit 1
fi
ends=FAKE_GATE_ENDS_$count
exit "${!ends:-0}"
