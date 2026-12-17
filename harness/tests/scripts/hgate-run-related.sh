#!/usr/bin/env bash
# pnpm, as hgate-run's tests stand it in on a kept machine whose merged
# run runs the tests that reach a path both moved. For an install it
# says its words in FAKE_PNPM and ends as FAKE_INSTALL says, as the
# kept machine's own stand-in does. For `exec vitest related` it
# says in FAKE_RELATED its words, the folder it ran in and the tree
# checked out there, whether the rules' stand-in had run by then, and
# what it was told of process files to run at once; prints a line of
# its own; and writes the report vitest's json reporter writes, at the
# path its words name.
#
# The checkout says what the tests did. Its `relates` file names each
# test file the report holds, a line each, `HOW PATH`: `passed` or
# `failed`, or `skipped` for a file no case of which ran, and its path
# in the package. With no such file one test passed,
# tests/a.test.ts. The one word `nothing` leaves a report of no file,
# and `unsaid` leaves no report. Its `related-ends` file is how the
# stand-in ends, 0 where there is none.
set -u
if [[ ${1-} != exec || ${2-} != vitest || ${3-} != related ]]; then
  echo "$*" > "${FAKE_PNPM:?}"
  exit "${FAKE_INSTALL:?}"
fi
tree=$(git rev-parse 'HEAD^{tree}')
after="before the rules"
[[ ! -e ${FAKE_RULES:?} ]] || after="after the rules"
{
  echo "$*"
  echo "in ${PWD##*/} over $tree $after"
  echo "workers ${PI_HOST_WORKERS-untold}"
} > "${FAKE_RELATED:?}"
echo "the stand-in's tests ran"
report=
for word in "$@"; do
  case $word in
    --outputFile.json=*) report=${word#*=} ;;
    *) ;;
  esac
done
ran="passed tests/a.test.ts"
[[ ! -f relates ]] || ran=$(< relates)
if [[ $ran != unsaid && -n $report ]]; then
  between=
  {
    printf '{"testResults":['
    [[ $ran == nothing ]] || while read -r how path; do
      whole=passed
      [[ $how != failed ]] || whole=failed
      printf '%s{"name":"%s/%s","status":"%s","assertionResults":[{"status":"%s"}]}' \
        "$between" "$PWD" "$path" "$whole" "$how"
      between=,
    done <<< "$ran"
    printf ']}\n'
  } > "$report"
fi
ends=0
[[ ! -f related-ends ]] || ends=$(< related-ends)
exit "$ends"
