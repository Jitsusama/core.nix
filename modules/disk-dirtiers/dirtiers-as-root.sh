# shellcheck shell=bash
# Counts, for a few minutes, who dirties the pages the disk later writes,
# and leaves /run/disk-dirtiers/last.json for any account to read: pages by
# cgroup and command name, most first (dirtiers.py lays it). The tracer
# (dirtied.bt) reads the kernel's word that a page was dirtied and nothing
# of the page, so no file's name, argument or content is in what is left.
# Beside it a second tracer (index.bt) counts who makes Btrfs rewrite its
# index, which no page's dirtying says, and the file holds that too where
# that tracer ran its span: a kernel it can't trace costs the file only that,
# and one lacking a single probe of it only that probe's counts.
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

# timeout interrupts the tracer once the span is up, and the tracer prints
# its counts as it ends; 124 is timeout's word that it did so. A tracer that
# ended by itself traced no span, and one still there a minute on is killed.
# The index's tracer runs the same span beside it, and is waited for after.
timeout --signal=INT --kill-after=60 "$span" \
  bpftrace -q -o "$work/index" "$index" &
indexing=$!
status=0
timeout --signal=INT --kill-after=60 "$span" \
  bpftrace -q -o "$work/counts" "$trace" || status=$?
indexed=0
wait "$indexing" || indexed=$?
if [ "$status" -ne 124 ]; then
  printf '%s\n' "x no count was left" \
    "  the tracer ended with $status before its $span seconds were up" >&2
  exit 1
fi

# The index's counts are laid only where its tracer ran the span: one that
# couldn't start, as on a kernel with no Btrfs to trace, leaves the file as
# it was before there was an index to count, and its reason in the journal.
set -- "$work/before" "$work/counts" "$span"
if [ "$indexed" -eq 124 ] && [ -f "$work/index" ]; then
  set -- "$@" "$work/index"
else
  printf '%s\n' "! the index's makers weren't counted" \
    "  its tracer ended with $indexed before its $span seconds were up" >&2
fi

# Laid beside the file and moved over it, so a reader finds a whole one.
"$lay" lay /sys/fs/cgroup "$@" > "$work/last.json"
chmod 0644 "$work/last.json"
mv "$work/last.json" "$left/last.json"
