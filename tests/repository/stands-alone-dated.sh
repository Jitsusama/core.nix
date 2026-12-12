# shellcheck shell=bash
# Fails unless each file on a dated list says some words on as many lines
# as its row holds, and no row's day has passed. A row is a file that still
# names what builds on core.nix, taken in with a day it says none by and
# the head that brings that: a file saying more than its row fails, one
# saying fewer fails until its row is lowered, one that says none, or is
# no file of the tree, fails until its row is deleted, and a row whose day
# is before the day given fails naming the head it waited on. It holds a
# count for each file and not the lines themselves, so one such line put
# in a listed file as another is taken out passes. The day is given, as
# the rows are, by what runs this, which Nix writes from a folder of them
# (stands-alone.nix); a row that isn't four fields is refused all the same.
# Each word is given as a pattern of PCRE2's, so what gives it can have a
# word read past inside a longer name of something else, and says a plain
# word letter for letter itself.
# usage: stands-alone-dated.sh <tree> <rows> <day> <pattern>...
# A row is `<day>\t<lines>\t<head>\t<path>`, each day as YYYY-MM-DD.
set -euo pipefail

tree=$1
rows=$2
today=$3
shift 3
words=()
for word in "$@"; do
  words+=(-e "${word}")
done

# A day in YYYY-MM-DD form sorts as a word does, and is one of the
# calendar where `date` reads it back as itself: `real` is how it reads
# $1, or nothing where it reads no day in it.
form='^[0-9]{4}-[0-9]{2}-[0-9]{2}$'
read_day() {
  real=$(date --utc --date="$1" +%F 2>/dev/null) || real=""
}

read_day "${today}"
if [[ ! ${today} =~ ${form} || ${real} != "${today}" ]]; then
  echo "stands-alone-dated: ${today} is no day of the calendar to judge the rows by."
  exit 1
fi
if ! listed=$(<"${rows}"); then
  echo "stands-alone-dated: the rows, ${rows}, couldn't be read."
  exit 1
fi

cd "${tree}"
wrong=0
while IFS=$'\t' read -r by lines head path; do
  if [[ -z ${by}${lines}${head}${path} ]]; then
    continue
  fi
  if [[ ! ${lines} =~ ^[1-9][0-9]*$ || -z ${head} || -z ${path} ]]; then
    echo "stands-alone-dated: a row isn't a day, lines above 0, a head and a path: ${by} ${lines}"
    exit 1
  fi
  read_day "${by}"
  if [[ ! ${by} =~ ${form} || ${real} != "${by}" ]]; then
    echo "${path} is to say none by ${by}, which is no day of the calendar."
    wrong=1
    continue
  fi
  if [[ ! -f ${path} ]]; then
    echo "${path} is no file of the tree: delete its row."
    wrong=1
    continue
  fi
  # ripgrep answers 0 for a match, 1 for none and 2 when it can't search.
  status=0
  says=$(rg --ignore-case --pcre2 --count --text "${words[@]}" -- "${path}") ||
    status=$?
  if [[ ${status} != 0 && ${status} != 1 ]]; then
    echo "stands-alone-dated: ripgrep couldn't search ${path}, and answered ${status}."
    exit 1
  fi
  says=${says:-0}
  if ((says > lines)); then
    echo "${path} names what builds on core.nix on ${says} lines, where its row holds"
    echo "${lines}: a row is never raised, so the lines go where they are built."
    wrong=1
  elif ((says == 0)); then
    echo "${path} names what builds on core.nix no longer: delete its row."
    wrong=1
  elif ((says < lines)); then
    echo "${path} names what builds on core.nix on ${says} lines now: lower its row"
    echo "from ${lines}."
    wrong=1
  fi
  if [[ ${by} < ${today} ]]; then
    echo "${path} was to say none by ${by}, a day now past: ${head}"
    echo "takes its lines out, so land that, or take them out here."
    wrong=1
  fi
done <<<"${listed}"
exit "${wrong}"
