#!/usr/bin/env bash
# The counts that only fall, read as core.nix's code-health reads them each
# hour (its measure.rs), so the hour's figure and this check agree: a code
# file past 800 lines whose first 40 don't say "Long because", a folder of
# more than 40 entries whose README.md or AGENTS.md doesn't say "Many
# entries because", and each line that turns a linter off. Those there
# before the rule wait in nix/long-files-waiting.txt and
# nix/suppressions-waiting.txt, and this fails on one that isn't listed and
# on a line listed past what's found, so the lists only shrink. Run from
# the repository's root; scripts/merge-gate.sh runs main's copy over each
# head it merges, with whatever bash and awk the machine has, so this keeps
# to what a Mac's bash 3.2 and its awk do too.
#
#   counts.sh [--name-lines | --name-grown FOLDER | --name-raised FOLDER
#     | --against FOLDER]
#
# With --name-lines it compares nothing and says each line it reads as
# turning a linter off, as `PATH LINE`, so the gate can see which lines a
# new reader counts that main's doesn't. With --name-grown it compares
# nothing with the lists and says each code file past 800 lines that is
# longer than the file of its path under FOLDER, a copy of the tree as it
# was, as `PATH: N before, M after`, with 0 before where FOLDER has no
# such file: whether it says why or waits in a list is not asked, so the
# gate can keep every long file from growing and a new one from arriving.
# With --name-raised it reads the two lists alone, and a third, against
# those of FOLDER, main's tree as the gate writes it out: each line
# main's list lacks or counts lower, as `LIST: PATH N, main has M` for
# the long files and `rise PATH M N` for the suppressions, whose count
# the gate may let rise, with the long files' words for it after on
# its line, so the gate says a rise in this rule's words and writes
# none of its own, and each line the plain run would misread, as it
# stands, so the gate can keep the lists from rising. The third is
# tests/old-words.txt, how many words each file may hold that the crate
# is letting go: a case of tests/sources counts them, since only a
# reader of Rust tells a name from a comment, and holds each file to
# its line. This holds the lines' sum to main's and no line by itself,
# since a head that moves such a word from one file to another raises
# one line as it lowers another: where the sum is above main's it says
# both, as `LIST: N in all, main has M`, and after it each line main's
# list lacks or counts lower, as the long files' are said; where it is
# not, it says nothing of them. A line that is no path and a count
# above 0 is summed on neither side, main's or the head's, and main's
# is held at 0, so a head's line over it is named as risen; a path
# main's list names twice is summed once, as its last line. A fourth,
# tests/leaves-unjudged.txt, names the kinds of frame that bear a
# session's words past no judge of what leaves a machine, a kind a line,
# as a case of tests/sources classes them: it is read whole, as the long
# files' is, and each line main's list lacks is said the same way, so a
# head may take a kind off that list and never lay one on it.
# After the lists it holds one count that has none: the comment lines
# of the Rust under src, tests and benches that name a day, since a
# comment says why in the present and when a thing came about is its
# commit's to say. It counts them in both trees, the same way, so no
# figure is kept in a file for two heads to meet in, and holds the sum
# to FOLDER's, so a line moved or reworded adds none: where the sum is
# above main's it says both, as `comments that name a day: N in all,
# main has M`, and after it each such line that main's tree doesn't
# hold, as `PATH:LINE: TEXT`, a line main holds once and the tree
# twice named where it comes second. A comment line is one
# that opens with `//`, and it names a day by a month's name, whole or
# short, with a day before it or a year after it, or by a date in
# figures, as 2026-12-07, that stands alone; what lies between
# backticks is code and names none, nor does a time written out to its
# seconds. A comment after code on its line, and one between `/*` and
# `*/`, are not read. It is asked only of a tree that raises no list.
# Two more sums are held so, of the pages a person reads and of a tree
# that adds no such comment: their time words, as `time words on the
# pages`, and their lines of prose past 72 characters, as `page lines
# past 72`, each with the rows main's pages don't hold. What counts is
# said by nix/pages.sh, and it is FOLDER's copy that is run, main's
# own as this rule is, so no head's reader judges a head: a FOLDER
# with none holds no page to a sum.
# Under what it refuses it says the way out, as `way WORDS`, the words
# the gate ends its refusal of the head on: a raised list's, to fix
# the code rather than list it, a dated comment's, to say it in the
# present or put the day in the commit, or a page's, what to write in
# a time word's place or where to wrap. So the gate, which may grow no
# longer, writes none of them, and a rise alone is led by no way.
# With --against it first holds the lists to those of FOLDER, main's
# tree, as the gate does, and then runs as with nothing, so a writer
# meets before a push what the gate would refuse after it: each line
# --name-raised says, a rise in its words alone, and under them what
# the gate says of such a head, a comment that names a day and a
# page's rise each ending on its way. A count that rises in a tree whose
# nix/counts.sh is a file other than FOLDER's is said and not refused:
# the gate alone judges that rise, by building the tree's reader.
set -euo pipefail

naming=""
was=""
case ${1:-} in
  "") ;;
  --name-lines) naming=lines ;;
  --name-grown | --name-raised | --against)
    naming=${1#--name-}
    naming=${naming#--}
    was=${2:-}
    if [[ ! -d ${was} ]]; then
      echo "counts.sh: $1 FOLDER compares with a copy of the tree as it" \
        "was, and ${was:-nothing} is no folder" >&2
      exit 64
    fi
    ;;
  *)
    echo "counts.sh: say nothing, --name-lines, --name-grown FOLDER," \
      "--name-raised FOLDER or --against FOLDER, not $1" >&2
    exit 64
    ;;
esac

# Bytes, whatever the machine's locale, so every awk reads a file alike
# and none stops at a byte its locale can't read. Rust's characters are
# matched as their UTF-8 bytes below.
export LC_ALL=C

long_list=nix/long-files-waiting.txt
suppression_list=nix/suppressions-waiting.txt
old_words_list=tests/old-words.txt
unjudged_list=tests/leaves-unjudged.txt

# Each line of a list against the list as it was, read as the lists are
# below: the long list's and the unjudged kinds' whole, as one path or
# one kind, and the suppressions' and
# the old words' as "path count". Such a line that isn't a path and a
# count above 0 is said as it stands, as is a line with a space at either
# end, which is read below as another path than the one it is keyed by
# here, and neither is added to the old words' sum. A list that is no
# file is read as empty, and each is given a last line, so the first is
# never taken for the second.
raised_rows() {
  local list before after whole rises summed
  for list in "${long_list}" "${suppression_list}" "${old_words_list}" "${unjudged_list}"; do
    before=""
    if [[ -f ${was}/${list} ]]; then before=$(< "${was}/${list}"); fi
    after=""
    if [[ -f ${list} ]]; then after=$(< "${list}"); fi
    whole=0
    if [[ ${list} == "${long_list}" || ${list} == "${unjudged_list}" ]]; then whole=1; fi
    rises=0
    if [[ ${list} == "${suppression_list}" ]]; then rises=1; fi
    summed=0
    if [[ ${list} == "${old_words_list}" ]]; then summed=1; fi
    awk -v list="${list}" -v whole="${whole}" -v rises="${rises}" -v summed="${summed}" '
      { line = $0; sub(/^[[:space:]]+/, ""); sub(/[[:space:]]+$/, "") }
      /^#/ || $0 == "" { next }
      whole { key = $0; n = 1 }
      !whole { key = $1; n = NF > 1 ? $2 : 1 }
      FNR == NR {
        if (summed) {
          if (NF != 2 || $2 !~ /^[1-9][0-9]*$/) n = 0
          before += n - was[key]
        }
        was[key] = n
        next
      }
      $0 != line { print list ": \"" line "\" begins or ends with a space"; next }
      !whole && (NF != 2 || $2 !~ /^[1-9][0-9]*$/) {
        print list ": \"" $0 "\" is not a path and a count above 0"
        next
      }
      { after += n }
      n + 0 > was[key] + 0 && summed {
        rose[++some] = list ": " key " " n ", main has " was[key] + 0
      }
      n + 0 > was[key] + 0 && !rises && !summed {
        print list ": " key " " n ", main has " was[key] + 0
      }
      n + 0 > was[key] + 0 && rises {
        print "rise " key " " was[key] + 0 " " n " " list ": " key " " n ", main has " was[key] + 0
      }
      END {
        if (summed && after > before) {
          print list ": " after " in all, main has " before + 0
          for (one = 1; one <= some; one++) print rose[one]
        }
      }
    ' <(printf '%s\n' "${before}") <(printf '%s\n' "${after}")
  done
}

# What grep takes for a comment line that may name a day, so awk reads
# a few thousand lines and not a million: one that opens with `//` and
# holds a figure before a month's first letters, a word that opens
# with them before a year, or a date in figures.
months='Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec'
may_name_a_day="^[[:space:]]*//.*([0-9] (${months})|(${months})[a-z]* [12][0-9]{3}"
may_name_a_day+="|[12][0-9]{3}-[01][0-9]-[0-3][0-9])"

# Each such line of the Rust under the tree at $1, as `PATH:LINE:TEXT`
# in the order of its path and line. Every file there is read, git or
# no git, so both trees are read alike. A grep that ends above 1, or a
# find that can't walk a folder, could not read: a tree not read whole
# has no sum to hold, so this says so and ends above what a refusal
# ends on, and the run with it.
may_be_dated() {
  local folder found under=()
  for folder in src tests benches; do
    if [[ -d $1/${folder} ]]; then under+=("${folder}"); fi
  done
  if ((${#under[@]} == 0)); then return 0; fi
  if ! found=$(cd "$1" && find "${under[@]}" -type f -name '*.rs' \
    -exec sh -c 'grep -a -H -n -E "$0" "$@"; [ "$?" -lt 2 ]' "${may_name_a_day}" {} +); then
    echo "counts.sh: can't read the Rust under $1 for its comments that name a day, as" \
      "said above, so its sum is unsaid." >&2
    return 2
  fi
  if [[ -n ${found} ]]; then sort -t : -k 1,1 -k 2,2n <<< "${found}"; fi
}

# The rows `PATH:LINE:TEXT` of the kind $2 in the tree at $1: with no
# kind its comment lines that may name a day, and else what main's
# reader of the pages counts as that kind, nothing where main has none.
reader=$(cd "${was:-.}" && pwd)/nix/pages.sh
counted() {
  if [[ -z $2 ]]; then
    may_be_dated "$1"
  elif [[ -f ${reader} ]]; then
    (cd "$1" && bash "${reader}" "$2")
  fi
}

# The rows of the kind $2 in this tree against those of the tree as it
# was, said only where this tree holds more: the sums under the name
# $1, then each row of this tree that no row of the other's, by its
# words alone, is left to stand for; with no kind, of the comment lines
# that name a day. They are left in `more`, this being asked outside
# any condition so that a tree it can't read ends the run.
more=""
more_rows() {
  local before after
  before=$(counted "${was}" "$2")
  after=$(counted . "$2")
  more=$(awk -v label="$1" -v kind="$2" '
    BEGIN {
      month = "(January|February|March|April|May|June|July|August|September|October"
      month = month "|November|December|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec)"
      day = "[^0-9A-Za-z][0-3]?[0-9] " month "[^A-Za-z]"
      year = "[^A-Za-z]" month " [12][0-9][0-9][0-9][^0-9A-Za-z]"
      figures = "[^0-9A-Za-z_/-][12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9][^0-9A-Za-z_-]"
    }
    function names_a_day(text) {
      gsub(/`[^`]*`/, "`", text)
      text = " " text " "
      return text ~ day || text ~ year || text ~ figures
    }
    {
      if (!match($0, /:[0-9]+:/)) next
      path = substr($0, 1, RSTART - 1)
      line = substr($0, RSTART + 1, RLENGTH - 2)
      text = substr($0, RSTART + RLENGTH)
      sub(/^[ \t]+/, "", text)
      sub(/[ \t\r]+$/, "", text)
      if (kind == "" && !names_a_day(text)) next
    }
    FNR == NR { was[text]++; before++; next }
    {
      after++
      if (was[text] > 0) was[text]--
      else added[++some] = path ":" line ": " text
    }
    END {
      if (after > before) {
        print label ": " after " in all, main has " before + 0
        for (one = 1; one <= some; one++) print added[one]
      }
    }
  ' <(printf '%s\n' "${before}") <(printf '%s\n' "${after}"))
}
# The comments that name a day so held, left in `dated`, and the
# pages' two sums, in `paged` with the way out of what rose.
dated=""
dated_rows() {
  more_rows "comments that name a day" ""
  dated=${more}
}
paged=""
paged_way=""
paged_rows() {
  local words
  more_rows "time words on the pages" word
  words=${more}
  more_rows "page lines past 72" long
  paged=${words}
  paged_way=${words:+${word_way}}
  if [[ -n ${words} && -n ${more} ]]; then
    paged+=$'\n'
    paged_way+=" It "
  fi
  paged+=${more}
  paged_way+=${more:+${long_way}}
}

# The way out of each refusal, as the gate and the run held to main's
# tree end on it.
shrinks="raises a list that only shrinks, above main's"
mend="fix the code the line names rather than listing it."
dated_way="adds a comment that names a day to the crate's Rust, above by its file and line:"
dated_way+=" say it in the present, or put the day in the commit."
word_way="adds a time word to a page of mycelium's, named above by file and line. A page says"
word_way+=" what stands: leave out «now», «still», «already» and «yet», say «once» or"
word_way+=" «after that» for «then», «not» for «no longer», «no more» and «any more», and"
word_way+=" what holds for «as before»."
long_way="adds a line of prose past 72 characters to a page of mycelium's, named above by file"
long_way+=" and line: wrap it at the last space at or before column 73. A table's row, a code"
long_way+=" block's line, a heading, and a line that holds a link or is one code span may run past."
if [[ ${naming} == raised ]]; then
  said=$(raised_rows)
  if [[ -n ${said} ]]; then printf '%s\n' "${said}"; fi
  raised=$(sed '/^$/d; /^rise /d' <<< "${said}")
  if [[ -n ${raised} ]]; then
    echo "way ${shrinks}: ${mend}"
    exit 0
  fi
  dated_rows
  if [[ -z ${dated} ]]; then paged_rows; fi
  if [[ -n ${dated} ]]; then printf '%s\n' "${dated}" "way ${dated_way}"; fi
  if [[ -n ${paged} ]]; then printf '%s\n' "${paged}" "way ${paged_way}"; fi
  exit 0
fi

# Held to main's lists as the gate holds a head, in the gate's words. A
# rise is refused where the tree's rule is main's own or the tree
# brings none, and left to the gate where it is a file other than
# main's, read whole on both sides.
failed=0
if [[ ${naming} == against ]]; then
  naming=""
  said="$(raised_rows)"
  raised="$(sed '/^$/d; /^rise /d' <<< "${said}")"
  if [[ -n ${raised} ]]; then
    printf '%s\n' "${raised}" "counts.sh: this tree ${shrinks}: ${mend}" >&2
    failed=1
  fi
  rises="$(sed -n 's/^rise [^ ]* [^ ]* [^ ]* //p' <<< "${said}")"
  if [[ -n ${rises} ]]; then
    printf '%s\n' "${rises}" >&2
    mains=""
    if [[ -f ${was}/nix/counts.sh ]]; then mains=$(< "${was}/nix/counts.sh"); fi
    if [[ -f nix/counts.sh && $(< nix/counts.sh) != "${mains}" ]]; then
      echo "counts.sh: this tree raises a count above main's and brings a" \
        "nix/counts.sh other than main's, so the gate alone judges the rise, by" \
        "building the tree's reader: it lets by the lines that reader counts in" \
        "a Rust file left as main has it, and no other." >&2
    else
      printf '%s\n' "counts.sh: this tree ${shrinks}, with main's own reader: ${mend}" >&2
      failed=1
    fi
  fi
  dated_rows
  if [[ -n ${dated} ]]; then
    printf '%s\n' "${dated}" "counts.sh: this tree ${dated_way}" >&2
    failed=1
  fi
  paged_rows
  if [[ -n ${paged} ]]; then
    printf '%s\n' "${paged}" "counts.sh: this tree ${paged_way}" >&2
    failed=1
  fi
fi

# The files git keeps or would keep, as nix/tree.sh reads them; in a copy
# of the tree with no git, every file but links, found as a Mac's find
# finds them too, since the gate may run there.
if git rev-parse --git-dir > /dev/null 2>&1; then
  listed="$(git -c core.quotePath=false ls-files --cached --others --exclude-standard)"
else
  listed="$(find . -type f | sed 's|^\./||')"
fi
sorted="$(sort <<< "${listed}")"

# The code files, by code-health's extensions, less what's generated.
code_pattern='\.(bash|c|cc|cjs|cpp|go|h|js|lua|mjs|nix|py|qml|rb|rs|sh|tf|ts|tsx)$'
coded="$(grep -E "${code_pattern}" <<< "${sorted}" \
  | grep -Ev '(^|/)node_modules/|\.min\.js$' || true)"

# A list names a file and its count apart by a space, and git quotes a
# path holding a tab, a newline, a quote or a backslash, so a code file
# whose path holds either can't be counted or listed.
unnamed="$(grep -E '[[:space:]]|^"' <<< "${coded}" || true)"
if [[ -n ${unnamed} ]]; then
  echo "These code files' paths hold a space or a character git quotes," \
    "so the lists can't name them:" >&2
  printf '%s\n' "${unnamed}" >&2
  echo "Rename them." >&2
  exit 1
fi

# Each as ./PATH, so awk reads none as an assignment, as it would a=b.sh.
code=()
while IFS= read -r file; do
  if [[ -n ${file} ]]; then
    code+=("./${file}")
  fi
done <<< "${coded}"
notes=()
while IFS= read -r file; do
  if [[ -n ${file} ]]; then
    notes+=("./${file}")
  fi
done <<< "$(grep -E '(^|/)(README|AGENTS)\.md$' <<< "${sorted}" || true)"

# Rust's own whitespace and letters, as measure.rs's trim_start, trim_end,
# split_whitespace and is_alphanumeric read them, for both programs below.
read -r -d '' characters << 'AWK' || true
BEGIN {
  # char::is_whitespace: ASCII's, then U+0085, U+00A0, U+1680, U+2000 to
  # U+200A, U+2028, U+2029, U+202F, U+205F and U+3000.
  space = "[\t\n\013\014\r ]|\302\205|\302\240|\341\232\200|\342\200\250|\342\200\251"
  space = space "|\342\200\257|\342\201\237|\343\200\200"
  for (n = 128; n <= 138; n++) {
    space = space "|\342\200" sprintf("%c", n)
  }
  for (n = 1; n < 128; n++) {
    ascii = ascii sprintf("%c", n)
  }
  # A UTF-8 character's later bytes.
  for (n = 128; n < 192; n++) {
    later = later sprintf("%c", n)
  }
  # What isn't a letter or digit in Latin-1 (U+0080 to U+00BF, then x and
  # its divide), and in general punctuation, U+2040 to U+206F.
  for (n = 128; n < 192; n++) {
    if (n != 170 && n != 178 && n != 179 && n != 181 && n != 185 && n != 186 \
      && n != 188 && n != 189 && n != 190) {
      latin = latin sprintf("%c", n)
    }
  }
  for (n = 128; n < 176; n++) {
    punctuation = punctuation sprintf("%c", n)
  }
}
function trim_start(text) {
  while (match(text, "^(" space ")")) {
    text = substr(text, RLENGTH + 1)
  }
  return text
}
function trim_end(text) {
  while (match(text, "(" space ")$")) {
    text = substr(text, 1, RSTART - 1)
  }
  return text
}
# Whether the character opening `text` is a letter or a digit. Past ASCII,
# Latin-1 and general punctuation are read exactly; every other character
# counts as one, as most that follow a word directly are.
function alphanumeric(text,    first, second) {
  first = substr(text, 1, 1)
  second = substr(text, 2, 1)
  if (first == "") {
    return 0
  }
  if (index(ascii, first)) {
    return first ~ /[[:alnum:]]/
  }
  if (match(text, "^(" space ")")) {
    return 0
  }
  if (first == "\302") {
    return !index(latin, second)
  }
  if (first == "\303") {
    return second != "\227" && second != "\267"
  }
  if (first == "\342" && second == "\200") {
    return 0
  }
  if (first == "\342" && second == "\201") {
    return !index(punctuation, substr(text, 3, 1))
  }
  return 1
}
# The last character of `text`, its later bytes and all.
function last(text,    at) {
  at = length(text)
  while (at > 1 && index(later, substr(text, at, 1))) {
    at--
  }
  return substr(text, at)
}
AWK

# Each code file past 800 lines as `length PATH LINES`, and again as
# `long PATH` where it doesn't say why, and each line turning a linter
# off, as `suppression PATH LINE`.
# A mark opens a comment only where no quote before it is left open, and
# the next is looked for past the whole of this one, as Rust's
# match_indices steps.
read -r -d '' measure << 'AWK' || true
function opens_sentence(line, words,    rest, at, offset, before, after) {
  rest = line
  offset = 0
  while ((at = index(rest, words)) > 0) {
    before = trim_end(substr(line, 1, offset + at - 1))
    after = substr(line, offset + at + length(words), 4)
    if ((before == "" || before ~ /[.:;!?]$/ || before ~ /^[#\/*!; -]*$/) \
      && !alphanumeric(after)) {
      return 1
    }
    offset += at + length(words) - 1
    rest = substr(line, offset + 1)
  }
  return 0
}
function quotes_open(before,    doubles, singles) {
  doubles = gsub(/"/, "", before)
  singles = gsub(/\047/, "", before)
  return doubles % 2 == 1 || singles % 2 == 1
}
function comment(line, mark, markers,    rest, at, offset, said, n, i, list) {
  n = split(markers, list, "|")
  rest = line
  offset = 0
  while ((at = index(rest, mark)) > 0) {
    said = trim_start(substr(line, offset + at + length(mark)))
    if (!quotes_open(substr(line, 1, offset + at - 1))) {
      for (i = 1; i <= n; i++) {
        if (index(said, list[i]) == 1) {
          return 1
        }
      }
    }
    offset += at + length(mark) - 1
    rest = substr(line, offset + 1)
  }
  return 0
}
function suppresses(path, line,    extension, trimmed, terraform) {
  extension = path
  sub(/^.*\./, "", extension)
  if (extension == "rs") {
    trimmed = trim_start(line)
    return index(trimmed, "#[allow(") == 1 || index(trimmed, "#![allow(") == 1 \
      || index(trimmed, "#[expect(") == 1 || index(trimmed, "#![expect(") == 1
  }
  if (extension == "py") {
    return comment(line, "#", "noqa|type: ignore|pyright: ignore|pylint: disable")
  }
  if (extension == "sh" || extension == "bash") {
    return comment(line, "#", "shellcheck disable")
  }
  if (extension == "qml") {
    return comment(line, "//", "qmllint disable")
  }
  if (extension ~ /^(js|mjs|cjs|ts|tsx)$/) {
    return comment(line, "//", \
      "biome-ignore|eslint-disable|@ts-ignore|@ts-expect-error|@ts-nocheck")
  }
  if (extension == "nix") {
    return comment(line, "#", "deadnix: skip")
  }
  if (extension == "tf") {
    terraform = "tflint-ignore|trivy:ignore|tfsec:ignore"
    return comment(line, "#", terraform) || comment(line, "//", terraform)
  }
  return 0
}
function ended() {
  if (file != "" && lines > 800) {
    print "length " file " " lines
    if (!said) {
      print "long " file
    }
  }
}
FNR == 1 {
  ended()
  file = substr(FILENAME, 3)
  lines = 0
  said = 0
}
{
  lines = FNR
  if (lengths) {
    next
  }
  if (FNR <= 40 && opens_sentence($0, "Long because")) {
    said = 1
  }
  if (suppresses(file, $0)) {
    print "suppression " file " " FNR
  }
}
END {
  ended()
}
AWK
# Asked which long files grew, only the lengths are read: reading each
# line for what it says of length or of a linter took the gate about
# seven seconds of this tree, on each tip a train is made of.
lengths=0
if [[ ${naming} == grown ]]; then lengths=1; fi
measured=""
if ((${#code[@]} > 0)); then
  measured="$(awk -v lengths="${lengths}" "${characters}
${measure}" "${code[@]}")"
fi
if [[ ${naming} == lines ]]; then
  sed -n 's/^suppression //p' <<< "${measured}" | sort -k 1,1 -k 2,2n
  exit 0
fi
# Each long file's lines as it was, counted as above: a last line with
# no newline is one, and a path that was no file had none.
if [[ ${naming} == grown ]]; then
  sed -n 's/^length //p' <<< "${measured}" | sort | awk -v was="${was}" '
    {
      before = 0
      path = was "/" $1
      while ((getline line < path) > 0) {
        before++
      }
      close(path)
      if ($2 > before) {
        print $1 ": " before " before, " $2 " after"
      }
    }'
  exit 0
fi

# Each folder of more than 40 entries, the files and folders right in it
# counted alike, as `crowded FOLDER`, the top one as `.`.
read -r -d '' entries << 'AWK' || true
{
  path = $0
  while (match(path, /\/[^\/]*$/)) {
    folder = substr(path, 1, RSTART - 1)
    inside[folder SUBSEP path] = 1
    path = folder
  }
  inside["." SUBSEP path] = 1
}
END {
  for (key in inside) {
    split(key, part, SUBSEP)
    count[part[1]]++
  }
  for (folder in count) {
    if (count[folder] > 40) {
      print "crowded " folder
    }
  }
}
AWK
crowded="$(awk "${entries}" <<< "${sorted}")"

# Each folder whose note says why, its words joined across lines and each
# whole, as `reasoned FOLDER`.
read -r -d '' mentions << 'AWK' || true
function said(text,    words, rest, at, offset, before, after) {
  words = "Many entries because"
  gsub("(" space ")+", " ", text)
  rest = text
  offset = 0
  while ((at = index(rest, words)) > 0) {
    before = last(substr(text, 1, offset + at - 1))
    after = substr(text, offset + at + length(words), 4)
    if (!(before == "_" || alphanumeric(before)) \
      && !(substr(after, 1, 1) == "_" || alphanumeric(after))) {
      return 1
    }
    offset += at + length(words) - 1
    rest = substr(text, offset + 1)
  }
  return 0
}
function ended(    folder) {
  if (file != "" && said(text)) {
    folder = file
    if (!sub(/\/[^\/]*$/, "", folder)) {
      folder = "."
    }
    print "reasoned " folder
  }
}
FNR == 1 {
  ended()
  file = substr(FILENAME, 3)
  text = ""
}
{
  text = text $0 "\n"
}
END {
  ended()
}
AWK
reasoned=""
if ((${#notes[@]} > 0)); then
  reasoned="$(awk "${characters}
${mentions}" "${notes[@]}" | sed -n 's/^reasoned //p')"
fi

# What's found now: long files and crowded folders, a path a line, and each
# file's suppressions, as `PATH COUNT`.
long_found="$(
  {
    sed -n 's/^long //p' <<< "${measured}"
    grep -Fvx -f <(printf '%s\n' "${reasoned}" | sed '/^$/d; s/^/crowded /') \
      <<< "${crowded}" | sed -n 's/^crowded //p' || true
  } | sed '/^$/d' | sort -u
)"
suppression_found="$(awk 'sub(/^suppression /, "") { sub(/ [0-9]+$/, ""); found[$0]++ }
  END { for (file in found) print file, found[file] }' <<< "${measured}" | sort)"

# A list's lines but its comments and blanks.
listed_lines() {
  if [[ -e $1 ]]; then
    grep -Ev '^[[:space:]]*(#|$)' "$1" || true
  fi
}

# A line with a space at either end would name another path than its
# trimmed form, which is how the gate keys it, so neither list may hold one.
long_lines="$(listed_lines "${long_list}")"
suppression_lines="$(listed_lines "${suppression_list}")"
padded="$(grep -E '^[[:space:]]|[[:space:]]$' <<< "${long_lines}"$'\n'"${suppression_lines}" \
  || true)"
if [[ -n ${padded} ]]; then
  echo "These lines of the lists begin or end with a space; write each without:" >&2
  printf '%s\n' "${padded}" >&2
  failed=1
fi
long_listed="$(listed_lines "${long_list}" | sort -u)"
unlisted="$(comm -23 <(printf '%s\n' "${long_found}") <(printf '%s\n' "${long_listed}"))"
if [[ -n ${unlisted} ]]; then
  echo "These are past 800 lines or 40 entries and don't say why:" >&2
  printf '%s\n' "${unlisted}" >&2
  echo "Split them, or say why in the file's opening comment (\"Long because\")" \
    "or the folder's README.md (\"Many entries because\")." >&2
  failed=1
fi
gone="$(comm -13 <(printf '%s\n' "${long_found}") <(printf '%s\n' "${long_listed}"))"
if [[ -n ${gone} ]]; then
  echo "These wait in ${long_list} but are no longer past the line or say why:" >&2
  printf '%s\n' "${gone}" >&2
  echo "Take their lines off the list." >&2
  failed=1
fi

suppression_listed="$(listed_lines "${suppression_list}")"
unread="$(grep -Evx '[^[:space:]]+[[:space:]]+[1-9][0-9]*' <<< "${suppression_listed}" || true)"
if [[ -n ${unread} ]]; then
  echo "These lines of ${suppression_list} aren't a file and a count above 0:" >&2
  printf '%s\n' "${unread}" >&2
  failed=1
fi
said_counts="$(
  awk 'FNR == NR { if (NF) found[$1] = $2; next }
    NF { listed[$1] = $2 }
    END {
      for (file in found) {
        if (found[file] > listed[file] + 0) {
          print "raised " file ": " found[file] ", listed " listed[file] + 0
        }
      }
      for (file in listed) {
        if (found[file] + 0 < listed[file] + 0) {
          print "fell " file " " found[file] + 0 " (listed " listed[file] ")"
        }
      }
    }' <(printf '%s\n' "${suppression_found}") <(printf '%s\n' "${suppression_listed}") | sort
)"
raised="$(sed -n 's/^raised //p' <<< "${said_counts}")"
if [[ -n ${raised} ]]; then
  echo "These turn a linter off more often than ${suppression_list} allows:" >&2
  printf '%s\n' "${raised}" >&2
  echo "Fix the code so the linter passes it, rather than turning the lint off." >&2
  failed=1
fi
fell="$(sed -n 's/^fell //p' <<< "${said_counts}")"
if [[ -n ${fell} ]]; then
  echo "These turn a linter off less often than ${suppression_list} says:" >&2
  printf '%s\n' "${fell}" >&2
  echo "Lower their counts, or take their lines off at 0." >&2
  failed=1
fi

exit "${failed}"
