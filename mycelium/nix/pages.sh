#!/usr/bin/env bash
# What is counted on the pages a person reads, for nix/counts.sh, which
# holds each count to main's as a sum that only falls and names what a
# head adds. The pages are README.md, RETRIES.md, PROTOCOL.md and each
# `.md` under protocol and retries, read from the folder this is run in.
#
#   pages.sh word | long
#
# Asked `word`, it says each time word, as `PATH:LINE: «WORD» in «WORDS»`,
# WORDS the word with the three before it and the three after it, or
# as many as its sentence has, so that a sentence laid beside one that
# holds a time word leaves that word's row as it was. A
# page says what stands, so a word that sets it against another time
# tells history: then, yet, now, still, already, as before, and no
# longer, no more and any more unless «than» follows, which is a bound;
# whatever their case, and whatever stands against them but a letter.
# A paragraph is read whole, so a line end parts no two words, and what
# it says between backticks or between « and », over a line end too, is
# the program's word or another's and none of the page's. A table's
# cells are read as prose is.
#
# Asked `long`, it says each line of prose past 72 characters, as
# `PATH:LINE: TEXT`: a line that can be wrapped. A table's row and a
# heading can't be, nor a line that is one word or one code span after
# its list mark, and a line that holds a link may run past.
#
# Neither reads a code block or a link's definition. The rows come in
# the order of path and line, those of one line as it reads. It ends 64 asked for anything else, and
# 2 where a page can't be read, since pages not read whole have no sum
# to hold. Bytes are read, whatever the machine's locale, and a
# character's later bytes are not counted in a line's width; it keeps
# to what a Mac's bash 3.2 and its awk do, since the merge gate runs
# main's copy of it with whatever the machine has.
set -euo pipefail

kind=${1:-}
if [[ $# != 1 || (${kind} != word && ${kind} != long) ]]; then
  echo "pages.sh: say word or long, not: $*" >&2
  exit 64
fi
export LC_ALL=C

# Each as ./PATH, so awk reads none as an assignment, as it would a=b.md.
under=()
for page in README.md RETRIES.md PROTOCOL.md protocol retries; do
  if [[ -e ${page} ]]; then under+=("./${page}"); fi
done
if ((${#under[@]} == 0)); then exit 0; fi

read -r -d '' reader << 'AWK' || true
BEGIN {
  quote = "\302\253"
  unquote = "\302\273"
  # A word that ends its sentence, a bracket or a mark after its stop or not.
  ends = "[.!?][])*_\"']*$"
}
# The time words of the paragraph read so far, which then ends.
function judged(    at, pair, hit, last, from, upto, near) {
  plain[held + 1] = plain[held + 2] = ""
  for (at = 1; at <= held; at++) {
    pair = plain[at] " " plain[at + 1]
    hit = plain[at] ~ /^(then|yet|now|still|already)$/ ? plain[at] : ""
    if (pair == "as before") hit = pair
    if (pair ~ /^(no longer|no more|any more)$/ && plain[at + 2] != "than") hit = pair
    if (hit == "") continue
    last = hit == pair ? at + 1 : at
    from = at
    while (from > 1 && from > at - 3 && said[from - 1] !~ ends) from--
    upto = last
    while (upto < held && upto < last + 3 && said[upto] !~ ends) upto++
    near = said[from]
    while (++from <= upto) near = near " " said[from]
    print file ":" line[at] ": " quote hit unquote " in " quote near unquote
  }
  held = coded = quoted = 0
}
FNR == 1 { judged(); fenced = 0; file = substr(FILENAME, 3) }
/^[ \t]*(```|~~~)/ { judged(); fenced = !fenced; next }
fenced || /^\[[^]]*\]:[ \t]/ { next }
/^[ \t]*$/ { judged(); next }
kind == "long" {
  wide = one = $0
  gsub(/[\200-\277]/, "", wide)
  sub(/^[ \t]*([-*+>]|[0-9]+[.)])?[ \t]*/, "", one)
  gsub(/`[^`]*`/, "`", one)
  if (length(wide) > 72 && one ~ /[ \t]/ && $0 !~ /^[ \t]*[|#]/ && !index($0, "](")) {
    print file ":" FNR ": " $0
  }
  next
}
# Each word of the line joins its paragraph: as it is said, for the
# words beside a time word, and plain, in small letters with what
# isn't a letter taken off its ends, to be told as one. A word that
# holds a backtick or either quote mark, or lies between two of them,
# is plain nothing.
{
  gsub(/\|/, " ")
  count = split($0, words)
  for (n = 1; n <= count; n++) {
    said[++held] = word = words[n]
    line[held] = FNR
    marks = gsub(/`/, "", word)
    opens = index(word, quote) > 0
    closes = index(word, unquote) > 0
    plain[held] = coded || quoted || marks || opens || closes ? "" : tolower(word)
    gsub(/^[^a-z]+|[^a-z]+$/, "", plain[held])
    if (marks % 2) coded = !coded
    if (opens != closes) quoted = opens
  }
}
END { judged() }
AWK

if ! found=$(find "${under[@]}" -type f -name '*.md' \
  -exec awk -v kind="${kind}" "${reader}" {} +); then
  echo "pages.sh: can't read the pages under ${PWD}, as said above, so nothing of them" \
    "is counted." >&2
  exit 2
fi
if [[ -n ${found} ]]; then sort -s -t : -k 1,1 -k 2,2n <<< "${found}"; fi
