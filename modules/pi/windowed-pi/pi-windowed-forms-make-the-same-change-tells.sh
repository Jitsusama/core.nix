# shellcheck shell=bash
# Shows that pi-windowed-forms-make-the-same-change.sh fails on each
# difference it is there to tell, since a check that passes whatever it is
# given reads the same as one that holds. Each case copies the patches as
# they are kept, plants one difference and expects the script to fail; a
# copy with nothing planted has to pass, so a case fails for what was
# planted in it.
# Takes the script, the folder of the patches for core's own pi and the
# folder of their forms for pi 1.10.
set -euo pipefail
tells=$1
ours=$2
theirs=$3
lab=$(mktemp -d)
one=pi-windowed-forks-nothing-unattended.patch
applied=()
for patch in "$theirs"/*.patch; do
  applied+=("${patch##*/}")
done
missed=0

# planted CASE: a copy of both folders for CASE, to plant a difference in.
planted() {
  mkdir -p "$lab/$1/ours" "$lab/$1/theirs"
  cp "$ours"/*.patch "$lab/$1/ours/"
  cp "$theirs"/*.patch "$lab/$1/theirs/"
  chmod -R u+w "$lab/$1"
}

# fails CASE [APPLIED...]: says so where the script passes CASE's copy.
fails() {
  local which=$1
  shift
  if bash "$tells" "$lab/$which/ours" "$lab/$which/theirs" "$@" 2>/dev/null; then
    echo "the forms check passes where $which" >&2
    missed=1
  fi
}

planted nothing-differs
bash "$tells" "$lab/nothing-differs/ours" "$lab/nothing-differs/theirs" "${applied[@]}"

planted an-added-line-differs
sed -i '0,/^+[^+]/s/^+\([^+]\)/+planted \1/' "$lab/an-added-line-differs/ours/$one"
fails an-added-line-differs "${applied[@]}"

planted a-change-lands-in-another-file
sed -i '0,/^+++ b\//s/^+++ b\/\(.*\)/+++ b\/\1.planted/' \
  "$lab/a-change-lands-in-another-file/theirs/$one"
fails a-change-lands-in-another-file "${applied[@]}"

planted the-top-differs
sed -i '1s/^/planted /' "$lab/the-top-differs/theirs/$one"
fails the-top-differs "${applied[@]}"

planted a-form-is-missing
rm "$lab/a-form-is-missing/theirs/$one"
fails a-form-is-missing "${applied[@]}"

planted a-form-has-no-patch
cp "$theirs/$one" "$lab/a-form-has-no-patch/theirs/pi-windowed-planted.patch"
fails a-form-has-no-patch "${applied[@]}" pi-windowed-planted.patch

planted a-form-is-not-applied
fails a-form-is-not-applied "${applied[@]:1}"

exit "$missed"
