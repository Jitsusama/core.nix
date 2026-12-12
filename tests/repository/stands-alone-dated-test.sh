# shellcheck shell=bash
# Shows stands-alone-dated.sh refusing, which core's own tree does only
# once a row's day has passed: over a planted tree of two files it passes
# rows that fit on their day and before it, and no rows at all, and fails
# a row the day after its day, naming the head it waited on and no row
# still within its day, a file that says more than its row, one that says
# fewer, one that says none, a path that is absent, one that is a folder,
# a row's day the calendar doesn't hold, a row of fewer fields, and a day
# to judge by that is no day. Given a pattern that reads a word past
# inside a longer name, it counts only the lines that say the word
# outside it, before the name on a line or after it, and in a file whose
# bytes are no text; given one ripgrep can't read, it says it couldn't
# search and counts none.
# usage: stands-alone-dated-test.sh <script>
set -euo pipefail

script=$1
work=$(mktemp -d)
mkdir -p "${work}/tree/deep"
printf 'a plum here\nno fruit\n' >"${work}/tree/one.txt"
printf 'Plum and PLUM\nplum\n' >"${work}/tree/deep/two.txt"
printf 'no fruit at all\n' >"${work}/tree/bare.txt"
printf 'a sour-plum here\na Sour-Plum, then a plum\n' >"${work}/tree/sense.txt"
printf 'a plum, then a sour-plum\n' >"${work}/tree/before.txt"
printf 'a plum \xff\x00 here\nsour-plum \xff\n' >"${work}/tree/bytes.txt"
# What the script is asked to find: the word, until a case asks otherwise.
asked=(plum)

# ruled <status wanted> <the day judged by> <what the rows are> <words it says>
# over the rows in ${work}/rows; a pass says nothing, and no words are asked.
ruled() {
  local status=0
  bash "${script}" "${work}/tree" "${work}/rows" "$2" "${asked[@]}" >"${work}/said" 2>&1 || status=$?
  if [[ ${status} != "$1" ]]; then
    echo "stands-alone-dated.sh answered ${status} for $3, where $1 was wanted, saying:"
    cat "${work}/said"
    exit 1
  fi
  if [[ -n $4 ]] && ! grep --quiet --fixed-strings -- "$4" "${work}/said"; then
    echo "stands-alone-dated.sh said nothing of \"$4\" for $3, saying:"
    cat "${work}/said"
    exit 1
  fi
}

fits=$'2026-12-12\t1\tthe naming head\tone.txt\n2026-12-13\t2\tstep two\tdeep/two.txt\n'
printf '%s' "${fits}" >"${work}/rows"
ruled 0 2026-12-11 "rows that fit, before their days" ""
ruled 0 2026-12-12 "rows that fit, one on its day" ""
ruled 1 2026-12-13 "a row the day after its day" "a day now past: the naming head"
if grep --quiet --fixed-strings 'deep/two.txt' "${work}/said"; then
  echo "stands-alone-dated.sh named a row still within its day, saying:"
  cat "${work}/said"
  exit 1
fi
ruled 1 2027-01-01 "rows a year's turn after their days" "deep/two.txt was to say none by"
: >"${work}/rows"
ruled 0 2026-12-13 "no rows at all" ""
printf '2026-12-13\t1\tstep two\tdeep/two.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a file that says more than its row" "a row is never raised"
printf '2026-12-13\t3\tstep two\tdeep/two.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a file that says fewer than its row" "lower its row"
printf '2026-12-13\t1\tstep two\tbare.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a file that says none" "no longer: delete its row"
printf '2026-12-13\t1\tstep two\tabsent.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a path that is absent" "absent.txt is no file of the tree"
printf '2026-12-13\t2\tstep two\tdeep\n' >"${work}/rows"
ruled 1 2026-12-12 "a path that is a folder" "deep is no file of the tree"
printf '2026-02-30\t1\tstep two\tone.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a row's day the calendar doesn't hold" "no day of the calendar"
printf '2026-12-13\t1\tone.txt\n' >"${work}/rows"
ruled 1 2026-12-12 "a row of fewer fields" "a row isn't a day"
printf '%s' "${fits}" >"${work}/rows"
ruled 1 12-12-2026 "a day to judge by that is no day" "no day of the calendar to judge"
printf '2026-12-13\t2\tstep two\tsense.txt\n' >"${work}/rows"
ruled 0 2026-12-12 "a longer name counted as the word, by the word alone" ""
asked=('(?<!\Qsour-\E)\Qplum\E')
ruled 1 2026-12-12 "a word read past inside a longer name" "on 1 lines now: lower its row"
printf '2026-12-13\t1\tstep two\tsense.txt\n' >"${work}/rows"
ruled 0 2026-12-12 "a word beside the longer name that holds it" ""
printf '2026-12-13\t1\tstep two\tbefore.txt\n' >"${work}/rows"
ruled 0 2026-12-12 "a word before the longer name that holds it" ""
printf '2026-12-13\t1\tstep two\tbytes.txt\n' >"${work}/rows"
ruled 0 2026-12-12 "a word in a file whose bytes are no text" ""
asked=('(')
ruled 1 2026-12-12 "a pattern ripgrep can't read" "ripgrep couldn't search bytes.txt"
