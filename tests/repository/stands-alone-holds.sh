# shellcheck shell=bash
# Fails where a folder of a tree says more lines naming what builds on
# core.nix than its row holds. The names are patterns of PCRE2's, one a
# line of a file, since several are a common word but for their case or
# the marks beside them (stands-alone-holds.nix). A row is a folder from
# the tree's top and the most lines under it that may say one, as
# `folder:count`. A folder that says fewer passes with its row as it was:
# these names stand in hundreds of files that many hands change at once,
# and a row that had to match would fail each writer who took a line out
# until the row was lowered too. A folder with no row isn't judged. Every
# file's lines are read, hidden ones, ones an ignore file names and binary
# ones too, but those of the stands-alone checks' own files, which name
# the words and the files that say them. Only ripgrep's saying it searched
# passes: where it couldn't, as with a pattern it can't read, that fails
# as a line too many does. A row whose folder is gone fails until the row
# is deleted, and so does a line that isn't a row.
# usage: stands-alone-holds.sh <tree> <patterns> <rows>
set -euo pipefail

tree=$1
patterns=$2
rows=$3

if ! kept=$(LC_ALL=C sort "${rows}"); then
  echo "stands-alone-holds: the rows, ${rows}, couldn't be read."
  exit 1
fi

cd "${tree}"
# How ripgrep is asked for the lines that say a name.
said=(
  rg --pcre2 --hidden --no-ignore --text --sort path --file "${patterns}"
  --glob '!/tests/repository/stands-alone*'
)

failed=0
while IFS= read -r row; do
  if [[ -z ${row} ]]; then
    continue
  fi
  if [[ ! ${row} =~ ^([A-Za-z0-9._/\ -]+):([0-9]+)$ ]]; then
    echo "stands-alone-holds: \`${row}\` is no row: a row is a folder, a colon and a count."
    failed=1
    continue
  fi
  folder=${BASH_REMATCH[1]}
  held=${BASH_REMATCH[2]}
  if [[ ! -e ${folder} ]]; then
    echo "stands-alone-holds: ${folder} is gone, so its row goes too."
    failed=1
    continue
  fi
  # ripgrep answers 0 for a match, 1 for none and 2 when it can't search.
  status=0
  counts=$("${said[@]}" --count -- "./${folder}") || status=$?
  if [[ ${status} != 0 && ${status} != 1 ]]; then
    echo "stands-alone-holds: ripgrep couldn't search ${folder}, and answered ${status}."
    failed=1
    continue
  fi
  lines=0
  while IFS= read -r count; do
    lines=$((lines + ${count##*:}))
  done < <(printf '%s' "${counts}" | grep . || true)
  if ((lines > held)); then
    "${said[@]}" --line-number --no-heading -- "./${folder}" || true
    echo "${folder} names what builds on core.nix on ${lines} lines, and its row holds ${held}."
    echo "The lines above are all of them. A name of what builds on core belongs where"
    echo "it is built: say the new line in core's own words, or take it out. A row of"
    echo "tests/repository/stands-alone-holds-waiting/ is lowered as lines go, never raised."
    failed=1
  fi
done <<<"${kept}"
exit "${failed}"
