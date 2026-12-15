#!/usr/bin/env bash
# Keeps, in the file named second, when this machine's system first met
# the commit named first: one line, «COMMIT SECONDS» and a line end, the
# seconds since 1970 of the first run that found no whole line of that
# commit there. A run that finds one leaves the line and its file as
# they are, so the moment stays the first one through every later
# activation. A whole line is one the node's reader takes
# (mycelium/src/facts/built_from.rs), seconds of digits alone, above
# nought and few enough to count, and no earlier than the floor.
#
# The floor, named third, is the second the commit was made. No system
# first meets a commit before it was made, so a clock that reads earlier
# is wrong, as one can be at a boot before anything has set it, and a
# moment taken from it would be kept for as long as the commit runs.
# Such a run writes nothing and fails; the next activation tries again.
#
# The commit is one as git writes it, forty of 0-9 and a-f: the node's
# reader takes no other, so any other first word would keep a line
# nothing reads.
#
# The folder is the run's own, and root runs it at a switch and a boot.
# In a folder that is a link, another account's or shared under a sticky
# mark, root's write, its change of mode and its removal of what a cut
# run left would land where an account chose. Such a folder is refused
# as it stands, before anything in it is read or changed.
#
# The line is written to a file beside it and renamed over it, so a
# reader meets the old line or the new one and never half of either; its
# data is synced first and its folder after, so a power cut leaves no
# empty file where a line stood. A file a run cut short left beside the
# line is removed. The folder and the line are made for anyone to read:
# the node that reads the line runs as an account, not as root. Its help
# takes the shape every command of ours does (docs/commands.md), by
# hand.
case "${1:-}" in
-h | --help)
  cat <<'HELP'
mycelium-system-since  keep when a system met its commit

  Writes into FILE one line, COMMIT and the seconds
  since 1970, the first time it finds no whole line of
  COMMIT there, and leaves a whole line as it is. A
  clock that reads before FLOOR, the second the commit
  was made, writes nothing. FILE's folder is this run's
  own: one that is a link, another account's or shared
  under a sticky mark is refused as it stands. A
  system's activation runs it.

USAGE
  mycelium-system-since COMMIT FILE [FLOOR]

EXIT
  0   the line is kept
  1   the line couldn't be written, the clock reads
      before FLOOR, or FILE's folder isn't its own
  64  fewer words than COMMIT and FILE, a COMMIT
      that isn't forty of 0-9 and a-f, or a FLOOR
      that is no count
HELP
  exit 0
  ;;
*) ;;
esac

floor=${3:-0}
case "$floor" in
"" | *[!0-9]* | ???????????????????*) set -- ;;
*) ;;
esac
case "${1:-}" in
*[!0-9a-f]*) set -- ;;
????????????????????????????????????????) ;;
*) set -- ;;
esac
if [ "$#" -lt 2 ]; then
  {
    echo "mycelium-system-since: it takes COMMIT FILE [FLOOR], COMMIT the forty"
    echo "of 0-9 and a-f git writes and FLOOR a count of seconds"
  } >&2
  exit 64
fi
commit=$1
file=$2
folder=$(dirname "$file")

mend="name a FILE in a folder this account made for it"
if [ -L "$folder" ]; then
  echo "mycelium-system-since: $folder is a link, and the line is kept only in a" \
    "folder of its own: $mend" >&2
  exit 1
fi
if [ -e "$folder" ] && [ ! -O "$folder" ]; then
  echo "mycelium-system-since: $folder is another account's, not the one this" \
    "runs as: $mend" >&2
  exit 1
fi
if [ -k "$folder" ]; then
  echo "mycelium-system-since: $folder bears a sticky mark, so other accounts" \
    "write in it: $mend" >&2
  exit 1
fi

held=""
when=""
if [ -f "$file" ]; then
  read -r held when < "$file" || true
fi
kept=no
case "$when" in
"" | *[!0-9]* | 0* | ???????????????????*) ;;
*)
  if [ "$held" = "$commit" ] && [ "$when" -ge "$floor" ] &&
    printf '%s %s\n' "$commit" "$when" | cmp -s - "$file"; then
    kept=yes
  fi
  ;;
esac

now=$(date +%s)
if [ "$kept" = no ] && [ "$now" -lt "$floor" ]; then
  echo "mycelium-system-since: the clock reads $now, before $floor, when $commit was made" >&2
  exit 1
fi

mkdir -p "$folder"
chmod 0755 "$folder"
if [ "$kept" = yes ]; then
  chmod 0644 "$file"
  exit 0
fi

rm -f "$folder"/.since.*
fresh=$(mktemp "$folder/.since.XXXXXX")
trap 'rm -f "$fresh"' EXIT
printf '%s %s\n' "$commit" "$now" > "$fresh"
chmod 0644 "$fresh"
sync "$fresh"
mv -fT "$fresh" "$file"
sync "$folder"
