# shellcheck shell=bash
# Holds each windowed patch's form for pi 1.10 to the patch it was made
# from: the two say the same thing at their top and add and remove the
# same text in the same files, so they differ only in what stands around
# a change and where a hunk says it lies. The tests run on both builds see
# a form left behind only where one of them asserts what changed; a
# comment, a message or a guard no test reaches would pass them, and a
# repository that takes the 1.10 forms would run the older patch unsaid.
# Every patch has both forms and the 1.10 build applies each of its own,
# so one added in one place alone fails too.
# The order of a file's changes is not held: where the lines beside a
# change repeat its own, as closing braces do, a patch may say the same
# change a line up or down, and the two forms of one patch do. Where in
# its file a change lands is held by each build, which applies its form
# exactly, and by the tests run on it.
# Where pi 1.10 comes to need a change core's pi doesn't, this fails, and
# is then the place to say which patch may differ and why.
# Takes the folder of the patches for core's own pi, the folder of their
# forms for pi 1.10, and the names of the patches the 1.10 build applies.
set -euo pipefail
ours=$1
theirs=$2
shift 2
applied=" $* "
read=$(mktemp -d)

# says PATCH: what the patch says it is for, all that stands above its
# first file.
says() {
  awk '/^--- / { exit } { print }' "$1"
}

# changes PATCH: each line the patch removes from or adds to a file, under
# that file's name, in an order that doesn't depend on where a hunk was
# cut. A hunk's own counts say which lines are its body, so a removed line
# that itself opens with dashes is read as one, and the lines around a
# change and where a hunk lies are left out.
changes() {
  awk '
    old > 0 || new > 0 {
      mark = substr($0, 1, 1)
      if (mark == "-") { old--; print file "\t" $0 }
      else if (mark == "+") { new--; print file "\t" $0 }
      else if (mark != "\\") { old--; new-- }
      next
    }
    /^@@ / {
      old = split($2, count, ",") > 1 ? count[2] : 1
      new = split($3, count, ",") > 1 ? count[2] : 1
      next
    }
    /^\+\+\+ / { file = $2 }
  ' "$1" | sort
}

failed=0
for patch in "$theirs"/*.patch; do
  name=${patch##*/}
  if [ ! -f "$ours/$name" ]; then
    echo "$name is kept for pi 1.10 and not for core's pi" >&2
    failed=1
  fi
  case "$applied" in
    *" $name "*) ;;
    *)
      echo "$name is kept for pi 1.10 and the 1.10 build doesn't apply it" >&2
      failed=1
      ;;
  esac
done
for patch in "$ours"/*.patch; do
  name=${patch##*/}
  if [ ! -f "$theirs/$name" ]; then
    echo "$name is kept for core's pi and not for pi 1.10" >&2
    failed=1
    continue
  fi
  says "$ours/$name" >"$read/says-ours"
  says "$theirs/$name" >"$read/says-theirs"
  if ! diff "$read/says-ours" "$read/says-theirs" >&2; then
    echo "$name says one thing at its top for core's pi (<) and another for pi 1.10 (>)" >&2
    failed=1
  fi
  changes "$ours/$name" >"$read/changes-ours"
  changes "$theirs/$name" >"$read/changes-theirs"
  if [ ! -s "$read/changes-ours" ]; then
    echo "$name changes nothing this can read, so its forms can't be held together" >&2
    failed=1
  fi
  if ! diff "$read/changes-ours" "$read/changes-theirs" >&2; then
    echo "$name adds or removes one thing for core's pi (<) and another for pi 1.10 (>)" >&2
    failed=1
  fi
done
exit "$failed"
