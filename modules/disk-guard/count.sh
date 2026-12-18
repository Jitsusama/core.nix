# shellcheck shell=bash
# The night's count of a machine's disks (count.nix), given each disk to
# count: the `disk-guard` on its path is asked of one disk after another.
# Each disk is asked whatever the count before it came to, and this fails
# where any count did; what ends the unit itself, as its span or its
# memory's most, ends the night with the disks after left unasked. The
# journal holds each disk's account as the command says it. Told to end,
# the count under way keeps what it read and ends by itself: the shell
# waits for it, then by its trap begins no disk after it.

failed=0
trap 'exit 1' TERM
for disk in "$@"; do
  disk-guard account --count "$disk" || failed=1
done
exit "$failed"
