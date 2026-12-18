#!/usr/bin/env bash
# merge-net's stand-in, on the path of a machine in laid-run.sh's
# cases. It writes down its words and the two folders it was named, a
# line each ask, in $FAKE_SAID/merge-net, and says yes to `needs`.
# Its ready says and ends as the case has the ask of its number say
# and end (FAKE_READY_SAYS_<n>, FAKE_READY_ENDS_<n>), and as the case
# has every ask do (FAKE_SAYS, FAKE_MERGE_NET) where it names none for
# that one; it does what the case has that ask do (FAKE_READY_DOES_<n>,
# a landing on main, as an ask main moves under); and it stays
# FAKE_STAYS seconds before it ends.
set -u
said=${FAKE_SAID:?}
echo "$* gate=${HARNESS_GATE_OUT:-} merged=${HARNESS_MERGED_OUT:-}" >> "$said/merge-net"
[[ ${1:-} != needs ]] || exit 0
count=$(grep -c '^ready ' "$said/merge-net") || exit 1
says=FAKE_READY_SAYS_$count
ends=FAKE_READY_ENDS_$count
does=FAKE_READY_DOES_$count
echo "${!says:-${FAKE_SAYS:-}}"
if [[ -n ${!does:-} ]]; then
  bash -c "${!does}" < /dev/null > /dev/null 2>&1 || exit 1
fi
# An ask that takes its time, as the case has it: its seconds pass here.
sleep "${FAKE_STAYS:-0}"
exit "${!ends:-${FAKE_MERGE_NET:-0}}"
