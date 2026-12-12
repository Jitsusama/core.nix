# shellcheck shell=bash
# Fails unless stands-alone, run over a planted tree where it is to fail,
# named each of a file's first lines: a build that failed for one line
# alone would hide every other it read past. It reads what the failed
# build said, as Nix's testBuildFailure keeps it, and says the first line
# the build didn't name (stands-alone.nix).
# usage: stands-alone-refuses.sh <failed build> <tree> <file> <lines>
set -euo pipefail

said=$1/testBuildFailure.log
tree=$2
file=$3
lines=$4

for ((line = 1; line <= lines; line++)); do
  if ! grep --quiet --fixed-strings -- "${file}:${line}:" "${said}"; then
    echo "stands-alone read past line ${line} of ${file}, which names what it refuses:"
    sed --quiet "${line}p" "${tree}/${file}"
    exit 1
  fi
done
