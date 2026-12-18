# shellcheck shell=bash
# Holds each windowed patch's form for pi 1.10 to the patch it was made
# from: the two say the same thing at their top and add and remove the
# same text, wherever each piece falls, so they differ only in what stands
# around a change and where a hunk says it lies. The tests run on both
# builds see a form left behind only where one of them asserts what
# changed; a comment, a message or a guard no test reaches would pass
# them, and a repository that takes the 1.10 forms would run the older
# patch unsaid. Every patch has both forms, so one added here alone fails
# too.
# Takes the folder of the patches for core's own pi and the folder of their
# forms for pi 1.10.
set -euo pipefail
ours=$1
theirs=$2
read=$(mktemp -d)

# says PATCH: what the patch says it is for, all that stands above its
# first file.
says() {
  sed '/^--- a\//,$d' "$1"
}

# changes PATCH: what the patch adds and removes, in an order that doesn't
# depend on where each hunk was cut.
changes() {
  sed -n '/^--- a\//,$p' "$1" | grep -E '^[+-]' | grep -vE '^(---|\+\+\+) ' | sort
}

failed=0
for patch in "$theirs"/*.patch; do
  name=${patch##*/}
  if [ ! -f "$ours/$name" ]; then
    echo "$name is kept for pi 1.10 and not for core's pi" >&2
    failed=1
  fi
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
  if ! diff "$read/changes-ours" "$read/changes-theirs" >&2; then
    echo "$name adds or removes one thing for core's pi (<) and another for pi 1.10 (>)" >&2
    failed=1
  fi
done
exit "$failed"
