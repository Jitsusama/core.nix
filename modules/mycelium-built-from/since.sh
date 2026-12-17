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
# Such a run writes nothing and fails; the next run tries again, a
# boot's unit or daemon after its activation and a switch's
# activation after that.
#
# The commit is one as git writes it, forty of 0-9 and a-f: the node's
# reader takes no other, so any other first word would keep a line
# nothing reads.
#
# The folder is the run's own, and root runs it at a switch and a boot.
# In a folder that is a link, another account's or one other accounts
# may write in, under a sticky mark or under none, root's write, its
# change of mode and its removal of what a cut run left would land
# where an account chose. Such a folder is refused as it stands, before
# anything in it is read or changed, and so is a line that is a link,
# which the mode the line is given would follow. The tests read the
# folder as it stands when the run begins: one swapped while it runs
# is for whoever may write beside it, which on a machine is root.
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
  own: one that is a link, another account's or one
  other accounts may write in is refused as it stands,
  as is a FILE that is a link. A system's activation
  runs it, and a unit or a daemon once more in each boot.

USAGE
  mycelium-system-since COMMIT FILE [FLOOR]

EXIT
  0   the line is kept
  1   the line couldn't be written, the clock reads
      before FLOOR, FILE's folder isn't its own, or
      FILE is a link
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

# Each refusal ends on what its asker does: a machine's keeper, whose
# FILE the module names, mends the folder; a hand names another.
mend="or name a FILE in a folder this account made for it"
if [ -L "$folder" ]; then
  echo "mycelium-system-since: $folder is a link, and the line is kept only in a" \
    "folder of its own: mount what it leads to there in its place, $mend" >&2
  exit 1
fi
if [ -e "$folder" ] && [ ! -O "$folder" ]; then
  echo "mycelium-system-since: $folder is another account's, not the one this" \
    "runs as: give it to this account, $mend" >&2
  exit 1
fi
if [ -e "$folder" ]; then
  mode=$(stat -c %a "$folder")
  # The last two figures are the group's leave and every other
  # account's; 2, 3, 6 and 7 are the ones that write.
  case "$mode" in
  *[2367]? | *[2367])
    echo "mycelium-system-since: $folder is one other accounts may write in:" \
      "take their leave to write there away, $mend" >&2
    exit 1
    ;;
  *) ;;
  esac
fi
if [ -L "$file" ]; then
  echo "mycelium-system-since: $file is a link, and the line is kept only in a" \
    "file of its own: remove the link" >&2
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

# A folder above the line's that isn't there yet, as /var/lib on a
# Mac, is made by this run too, and by the mask it was started under:
# one that let other accounts write there would let them put another
# folder in the line's place.
umask 022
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
