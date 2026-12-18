# shellcheck shell=bash
# Fails where a folder of a tree says more lines naming what builds on
# core.nix than its row holds. The names are patterns of PCRE2's, one a
# line of a file, since several are a common word but for their case or
# the marks beside them (stands-alone-holds.nix). A row is a folder from
# the tree's top and the most lines under it that may say one, as
# `folder:count`. A folder that says fewer passes with its row as it was:
# these names stand in hundreds of files that many hands change at once,
# and a row that had to match would fail each writer who took a line out
# until the row was lowered too. A file under no row may say none, so a
# new folder starts clean and a row is never a way in. Every
# file's lines are read, hidden ones, ones an ignore file names and binary
# ones too, but those of the stands-alone checks' own files, which name
# the words and the files that say them. Only ripgrep's saying it searched
# passes: where it couldn't, as with a pattern it can't read, that fails
# as a line too many does. A row whose folder is gone fails until the row
# is deleted, and so does a line that isn't a row.
#
# A name read apart from the rest has rows of its own, so the folder that
# keeps the rows is said, for a refusal to name the list it judged by;
# after it a sentence more for the way out of a refusal, or none, as a
# name that is a plain word too wants one; and after that the files such
# a name isn't read in, each as a glob of ripgrep's: a file one matches is
# read past, as the checks' own are.
# usage: stands-alone-holds.sh <tree> <patterns> <rows> [<list> [<more> [<past>...]]]
set -euo pipefail

tree=$1
patterns=$2
rows=$3
list=${4:-tests/repository/stands-alone-holds-waiting/}
more=${5:-}

if ! kept=$(LC_ALL=C sort "${rows}"); then
  echo "stands-alone-holds: the rows, ${rows}, couldn't be read."
  exit 1
fi

cd "${tree}"
# How ripgrep is asked for the lines that say a name. The tree is the
# build's copy, which holds no folder of git's own; a run by hand is
# given such a copy too, as `git archive` writes one, since a checkout's
# own folder of git's names where it was cut and lies under no row.
said=(
  rg --pcre2 --hidden --no-ignore --text --file "${patterns}"
  --glob '!/tests/repository/stands-alone*'
)
for past in "${@:6}"; do
  said+=(--glob "!${past}")
done

# The tree is searched once, for each file that says a name and on how
# many lines: a search a row took minutes over core's tree as its rows
# grew. ripgrep isn't asked to sort it, which would keep it to one core:
# the files are sorted here, and the lines printed for a failure by
# ripgrep. It answers 0 for a match, 1 for none and 2 when it can't
# search.
status=0
counts=$("${said[@]}" --count -- .) || status=$?
if [[ ${status} != 0 && ${status} != 1 ]]; then
  echo "stands-alone-holds: ripgrep couldn't search the tree, and answered ${status}."
  exit 1
fi
# Each such file as `path:lines`, its path from the tree's top.
files=()
while IFS= read -r count; do
  files+=("${count#./}")
done < <(printf '%s' "${counts}" | grep . | LC_ALL=C sort || true)

failed=0
folders=()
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
  folders+=("${folder}")
  if [[ ! -e ${folder} ]]; then
    echo "stands-alone-holds: ${folder} is gone, so its row goes too."
    failed=1
    continue
  fi
  lines=0
  for file in "${files[@]}"; do
    path=${file%:*}
    if [[ ${path} == "${folder}" || ${path} == "${folder}"/* ]]; then
      lines=$((lines + ${file##*:}))
    fi
  done
  if ((lines > held)); then
    "${said[@]}" --sort path --line-number --no-heading --with-filename -- "./${folder}" || true
    echo "${folder} names a repository that builds on core.nix on ${lines} lines (the word"
    echo "is in each line above), and its row holds ${held}."
    echo "The lines above are all of them. Say the new line by what the thing is, in"
    echo "core's own words, or move it to where what builds on core keeps its own notes."
    if [[ -n ${more} ]]; then
      echo "${more}"
    fi
    echo "A row of ${list} is lowered as lines go, never raised."
    failed=1
  fi
done <<<"${kept}"

# Every file that says a name, less those under a row, which were judged
# above.
unheld=0
for file in "${files[@]}"; do
  path=${file%:*}
  for folder in "${folders[@]}"; do
    if [[ ${path} == "${folder}" || ${path} == "${folder}"/* ]]; then
      continue 2
    fi
  done
  "${said[@]}" --line-number --no-heading --with-filename -- "./${path}" || true
  unheld=1
done
if ((unheld == 1)); then
  echo "The lines above name a repository that builds on core.nix under no row of"
  echo "${list} (the word is in each), and a folder with no"
  echo "row may say none. Say each line by what the thing is, in core's own words, or"
  echo "move it to where what builds on core keeps its own notes."
  if [[ -n ${more} ]]; then
    echo "${more}"
  fi
  echo "A row is never added for a new line."
  failed=1
fi
exit "${failed}"
