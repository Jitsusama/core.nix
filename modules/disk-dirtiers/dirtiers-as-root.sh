# shellcheck shell=bash
# Counts, for a few minutes, who dirties the pages the disk later writes,
# and leaves /run/disk-dirtiers/last.json for any account to read: pages by
# cgroup and command name, most first (dirtiers.py lays it). The tracer
# (dirtied.bt) reads the kernel's word that a page was dirtied and nothing
# of the page, so no file's name, argument or content is in what is left.
# Beside it a second trace (index.bt) counts who makes Btrfs rewrite its
# index, which no page's dirtying says, and the file holds that too where
# that trace ran its span: a kernel it can't trace costs the file only that,
# and one lacking a single probe of it only that probe's counts. One tracer
# runs both, and where it can't, one runs the pages' alone.
# disk-dirtiers.service runs it as root, on its timer or when an
# administrator starts it, and it ends by itself.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
disk-dirtiers-as-root  count who dirties the disk's pages

  disk-dirtiers.service runs it as root for a few
  minutes, writing /run/disk-dirtiers/last.json.
  People start the unit, and read the file.

EXAMPLES
  systemctl start disk-dirtiers.service

EXIT
  0   counted, and the file is left
  1   the tracer or the cgroup tree failed it
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 0 ]; then
  printf '%s\n' "disk-dirtiers-as-root takes no words" \
    "  try  disk-dirtiers-as-root --help" >&2
  exit 64
fi

# What its unit gives it (nixos.nix): the program that names the cgroups and
# lays the file, the two traces, the seconds to count for, and the folder
# systemd makes for it and names to it (RuntimeDirectory), which only root
# writes.
lay=${LAY:?}
trace=${DIRTIED:?}
index=${INDEX:?}
span=${SPAN:?}
left=${RUNTIME_DIRECTORY:?}

work=$(mktemp -d "$left/count.XXXXXX")
trap 'rm -rf "$work"' EXIT

# Named before the count, so a cgroup that ends during it still has a name.
"$lay" names /sys/fs/cgroup > "$work/before"

# One tracer runs both traces. Each tracer started holds its own compiler
# and its own maps, and two side by side peaked at 349 MiB in a test
# machine where one that runs both, its maps sized as index.bt says, peaks
# at 256. It prints the pages' counts first as it ends, and
# after them a line made here that no process can know, so the two kinds
# are told apart by where they stand and never by how a line reads: a
# command may name itself to read as a count of the other kind.
mark=$(cat /proc/sys/kernel/random/uuid)
{
  cat "$index" "$trace"
  printf 'END { print(@dirtied); clear(@dirtied); printf("%s\\n"); }\n' "$mark"
} > "$work/both.bt"

# timeout interrupts the tracer once the span is up, and the tracer prints
# its counts as it ends; 124 is timeout's word that it did so. A tracer that
# ended by itself traced no span, and one still there a minute on is killed.
status=0
timeout --signal=INT --kill-after=60 "$span" \
  bpftrace -q -o "$work/both" "$work/both.bt" || status=$?

# What stands before the line is the pages' counts, and what stands after
# it the index's; csplit fails where the line isn't there.
if [ "$status" -eq 124 ] \
  && csplit -s -f "$work/part" "$work/both" "/^$mark\$/" 2> /dev/null; then
  mv "$work/part00" "$work/counts"
  tail -n +2 "$work/part01" > "$work/index"
  set -- "$work/before" "$work/counts" "$span" "$work/index"
else
  # The index's trace can't run everywhere, as on a kernel with no Btrfs to
  # trace, and then the tracer of both runs nothing. The pages are counted
  # alone there, for a span of their own, which leaves the file as it was
  # before there was an index to count, and the reason in the journal.
  printf '%s\n' "! the index's makers weren't counted" \
    "  the tracer of both didn't count its $span seconds whole: it ended with $status" >&2
  status=0
  timeout --signal=INT --kill-after=60 "$span" \
    bpftrace -q -o "$work/counts" "$trace" || status=$?
  if [ "$status" -ne 124 ]; then
    printf '%s\n' "x no count was left" \
      "  the tracer ended with $status before its $span seconds were up" >&2
    exit 1
  fi
  set -- "$work/before" "$work/counts" "$span"
fi

# Laid beside the file and moved over it, so a reader finds a whole one.
"$lay" lay /sys/fs/cgroup "$@" > "$work/last.json"
chmod 0644 "$work/last.json"
mv "$work/last.json" "$left/last.json"
