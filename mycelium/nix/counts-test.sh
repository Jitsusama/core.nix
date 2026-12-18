#!/usr/bin/env bash
# The cases of nix/counts.sh itself, each over a tree made for it, most
# with no git, as scripts/merge-gate.sh runs it, and a few in a repository,
# as the flake's check runs it: what it counts long, crowded and
# turning a linter off, each as core.nix's code-health (its measure.rs)
# counts it. A second argument names the bash to run it under, as a Mac's
# /bin/bash 3.2, which a gate there may run it with.
set -euo pipefail

usage="counts-test.sh COUNTS [BASH]"
counts=$(realpath "${1:?Name the counts: ${usage}}")
shell=${2:-bash}
failed=0
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
made=0
dir=""
git_dir=""

# A fresh tree for the next case, with no git unless it's made one.
tree() {
  made=$((made + 1))
  dir="${work}/${made}"
  git_dir="${dir}/none"
  mkdir -p "${dir}/nix"
}
# The tree made a repository, whose files are what git keeps or would.
repository() {
  git -C "${dir}" init -q
  git_dir="${dir}/.git"
}
# A file at `path` holding one line of `text`.
put() {
  mkdir -p "$(dirname "${dir}/$1")"
  printf '%s\n' "$2" > "${dir}/$1"
}
# A file at `path` of `count` lines, line `at` holding `text`.
lines() {
  mkdir -p "$(dirname "${dir}/$1")"
  awk -v count="$2" -v at="${3:-0}" -v text="${4:-}" \
    'BEGIN { for (n = 1; n <= count; n++) print (n == at ? text : "# line " n) }' \
    > "${dir}/$1"
}
# Whether the counts pass the tree or fail it, saying `words`.
expect() {
  local meant=$1 words=$2 why=$3 said code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" 2>&1) || code=$?
  local did=passes
  ((code == 0)) || did=fails
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}

tree
lines a.sh 800
expect passes "" "800 lines is not past the line"
tree
lines a.sh 801
expect fails "a.sh" "801 lines is"
tree
lines a=1.sh 801
expect fails "a=1.sh" "a file named as an assignment is read, not assigned"
tree
lines a.sh 801 40 "# Long because it reads one file whole."
expect passes "" "a reason in the first 40 lines says why"
tree
lines a.sh 801 41 "# Long because it reads one file whole."
expect fails "a.sh" "a reason past the first 40 lines doesn't"
tree
lines a.sh 801 1 "# It is Long because it reads one file."
expect fails "a.sh" "a reason must open a sentence"
tree
lines a.sh 801 1 "# It reads one file. Long because of that."
expect passes "" "a reason may open a later sentence"
tree
lines a.sh 801 1 $'# Long because\303\251'
expect fails "a.sh" "a letter past ASCII straight after isn't the words"
tree
lines a.sh 801 1 $'# Long because\302\240it reads one file.'
expect passes "" "a no-break space after the words ends them"
tree
lines a.sh 801 1 $'# Long because\342\200\246 it reads one file.'
expect passes "" "punctuation past ASCII after the words ends them, read as bytes"
tree
lines a.sh 801 1 $'# Long because\303\227 it reads one file.'
expect passes "" "a times sign after the words ends them, though its lead byte is a letter's"
tree
lines a.sh 801 1 $'# Long because\302\241 it reads one file.'
expect passes "" "Latin-1 punctuation after the words ends them"
tree
lines a.sh 801 1 $'# Long because\302\252'
expect fails "a.sh" "a Latin-1 letter after the words isn't the words"

tree
put b=2.sh "# shellcheck disable=SC2086"
expect fails "b=2.sh: 1, listed 0" "a suppression in a file named as an assignment counts"
tree
put x.ts $'//\302\240biome-ignore lint: it reads a stream'
expect fails "x.ts: 1, listed 0" "a no-break space after the mark is whitespace"
tree
put x.ts 'const said = "// biome-ignore";'
expect passes "" "a mark inside a string is no comment"
tree
put x.rs '    #[allow(dead_code)]'
expect fails "x.rs: 1, listed 0" "an indented attribute counts"
tree
put x.rs '#[expect(dead_code, reason = "it waits on its caller")]'
expect fails "x.rs: 1, listed 0" "an expect with its reason counts, as an allow does"
tree
put x.rs '// #[allow(dead_code)]'
expect passes "" "an attribute in a comment doesn't"
tree
put "x y.ts" "export const a = 1;"
expect fails "paths hold a space" "a code file whose path a list can't name is refused"
tree
repository
put "x y.ts" "export const a = 1;"
expect fails "paths hold a space" "so is one git lists"
tree
repository
lines skipped.sh 801
put .gitignore "skipped.sh"
expect passes "" "in a repository, a file git ignores isn't counted"

tree
put x.ts "// biome-ignore lint: it reads a stream"
put nix/suppressions-waiting.txt "x.ts 1"
expect passes "" "a suppression listed at its count passes"
put nix/suppressions-waiting.txt "x.ts 2"
expect fails "x.ts 1 (listed 2)" "a count listed above what's found must fall"
put nix/suppressions-waiting.txt "x.ts many"
expect fails "aren't a file and a count above 0" "a count that isn't one is refused"

tree
lines a.sh 801
put nix/long-files-waiting.txt "a.sh"
expect passes "" "a long file listed passes"
put nix/long-files-waiting.txt "b.sh"
expect fails "no longer past the line" "a listed file that isn't long must come off"

tree
for ((n = 1; n <= 40; n++)); do
  put "crowd/${n}.md" "${n}"
done
expect passes "" "40 entries is not past the line"
put crowd/README.md $'# Crowd\n\nMany\nentries because each is a case.'
expect passes "" "a folder's note says why, its words joined across lines"
put crowd/README.md $'\303\227 \303\251Many entries because each is a case.'
expect fails "crowd" "a letter past ASCII just before the words isn't the words"
put crowd/README.md $'a \303\227Many entries because each is a case.'
expect passes "" "a times sign just before the words starts them"

# A folder whose name ends in a space, listed with it, which the gate would
# key as the trimmed name main may already list.
tree
for ((n = 1; n <= 41; n++)); do
  put "crowd /${n}.md" "${n}"
done
put nix/long-files-waiting.txt "crowd "
expect fails "begin or end with a space" "a list line with a space at an end is refused"

# A crowded folder named from a space outside ASCII and a hash, listed so:
# an entry to the counts, which read bytes whatever the locale, though a
# grep reading UTF-8 would take the line for a comment and the folder for
# one unlisted. A case runs only where grep reads its space as one under
# en_US.UTF-8, since elsewhere it would pass whether or not the counts read
# bytes, and a C library may class the no-break space as none. Where grep
# reads neither, for want of a UTF-8 locale or of multibyte classes, that
# fails here.
ran=0
for named in no-break=$'\302\240' ideographic=$'\343\200\200'; do
  spaced=$(LC_ALL=en_US.UTF-8 grep -c '^[[:space:]]' <<< "${named#*=}#" || true)
  if [[ ${spaced} != 1 ]]; then
    echo "counts-test: the ${named%%=*} case is skipped, since grep reads no" \
      "${named%%=*} space as one under en_US.UTF-8"
    continue
  fi
  ran=$((ran + 1))
  tree
  crowd="${named#*=}#crowd"
  for ((n = 1; n <= 41; n++)); do
    put "${crowd}/${n}.md" "${n}"
  done
  put nix/long-files-waiting.txt "${crowd}"
  LC_ALL=en_US.UTF-8 expect passes "" \
    "a line opening with a space outside ASCII (${named%%=*}) is an entry, whatever the locale"
done
if ((ran == 0)); then
  echo "FAIL the locale cases can't run: grep reads neither space as one under" \
    "en_US.UTF-8 (no UTF-8 locale, or a grep without multibyte classes)" >&2
  failed=1
fi

# Whether --name-lines says exactly `meant`, each line a suppression as
# `PATH LINE`, and compares nothing.
names() {
  local meant=$1 why=$2 said code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-lines 2>&1) || code=$?
  if ((code != 0)) || [[ ${said} != "${meant}" ]]; then
    echo "FAIL ${why}: it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
}

tree
put b.py "$(printf '%s\n' 'x = 1' 'y = 2  # noqa: E501' 'z = 3  # noqa: F401')"
put a.ts "$(printf '%s\n' '// @ts-ignore' 'let a = 1;')"
lines c.sh 801
put nix/suppressions-waiting.txt "b.py 1"
names $'a.ts 1\nb.py 2\nb.py 3' \
  "each line turning a linter off is named by its file and line, and nothing is compared"
tree
put a.ts "let a = 1;"
names "" "a tree turning nothing off names nothing"

# What the gate holds a head's long files to: each code file past 800
# lines that is longer than the file of its name in another tree, as
# main has it, named with both lengths, whether or not it says why or
# waits in the list, and nothing compared with the lists.
was=""
# A file at `path` of `count` lines in the tree as it was.
was_lines() {
  mkdir -p "$(dirname "${was}/$1")"
  awk -v count="$2" 'BEGIN { for (n = 1; n <= count; n++) print "# line " n }' > "${was}/$1"
}
# A fresh tree and, beside it, the tree as it was.
trees() {
  tree
  was="${work}/was-${made}"
  mkdir "${was}"
}
# Whether --name-grown says exactly `meant` of the tree against the one
# as it was.
grown() {
  local meant=$1 why=$2 said code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-grown "${was}" 2>&1) ||
    code=$?
  if ((code != 0)) || [[ ${said} != "${meant}" ]]; then
    echo "FAIL ${why}: it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
}
trees
lines a.sh 801
was_lines a.sh 801
lines b.rs 900
was_lines b.rs 1000
lines c.sh 800
was_lines c.sh 700
lines d.md 900
was_lines d.md 100
put nix/long-files-waiting.txt "$(printf '%s\n' a.sh b.rs)"
grown "" "a long file no longer than it was, a file that grew to 800 and a page that grew name none"
expect passes "" "and the counts pass that tree"
trees
lines a.sh 802
was_lines a.sh 801
grown "a.sh: 801 before, 802 after" "a long file a line longer than it was is named with both lengths"
trees
lines a.sh 801
was_lines a.sh 800
grown "a.sh: 800 before, 801 after" "so is one that crossed the line"
trees
lines a.sh 801
grown "a.sh: 0 before, 801 after" "and a new one, as 0 before"
trees
lines a.sh 801
mkdir "${was}/a.sh"
grown "a.sh: 0 before, 801 after" "a folder of its name was no file, so 0 before"
trees
lines a.sh 900 40 "# Long because it reads one file whole."
was_lines a.sh 850
lines deep/b.nix 1200
was_lines deep/b.nix 1199
put nix/long-files-waiting.txt "deep/b.nix"
grown $'a.sh: 850 before, 900 after\ndeep/b.nix: 1199 before, 1200 after' \
  "one that says why and one that waits in the list are held as any, each named, in order"
expect passes "" "though the counts pass that tree"
trees
lines a.sh 801
printf '%s' "$(< "${dir}/a.sh")" > "${dir}/a.sh"
was_lines a.sh 801
grown "" "a last line that ends in no newline is a line, so losing the newline grows nothing"
trees
lines a.sh 802
was_lines a.sh 802
printf '%s' "$(< "${was}/a.sh")" > "${was}/a.sh"
grown "" "nor does gaining it"
trees
lines a=1.sh 802
was_lines a=1.sh 801
grown "a=1.sh: 801 before, 802 after" "a long file named as an assignment is read, not assigned"
trees
repository
lines skipped.sh 801
put .gitignore "skipped.sh"
grown "" "in a repository, a long file git ignores isn't named"
for wrongly in "" "${work}/no-such-folder"; do
  code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-grown ${wrongly:+"${wrongly}"} 2>&1) ||
    code=$?
  if [[ ${code} != 64 || ${said} != *"--name-grown FOLDER"* ]]; then
    echo "FAIL --name-grown with no folder to compare with is refused as asked wrongly:" \
      "it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
done

# A file at `path` of the tree as it was, holding each line after it.
was_put() {
  local path=$1
  shift
  mkdir -p "$(dirname "${was}/${path}")"
  printf '%s\n' "$@" > "${was}/${path}"
}
# The same of the tree itself.
now_put() {
  local path=$1
  shift
  mkdir -p "$(dirname "${dir}/${path}")"
  printf '%s\n' "$@" > "${dir}/${path}"
}
# Whether --name-raised says exactly `meant` of the tree's lists against
# those of the one as it was, the way out it says after them left in
# `way`, each line of it.
way=""
raised() {
  local meant=$1 why=$2 said code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-raised "${was}" 2>&1) ||
    code=$?
  way=$(sed -n 's/^way //p' <<< "${said}")
  said=$(sed '/^way /d' <<< "${said}")
  if ((code != 0)) || [[ ${said} != "${meant}" ]]; then
    echo "FAIL ${why}: it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
}
# Whether the last of those ended on the way out `meant`, for the gate
# to say of the head, and on no other.
led() {
  if [[ ${way} != "$1" ]]; then
    echo "FAIL $2: it ends on: ${way}" >&2
    failed=1
  fi
}
listed="raises a list that only shrinks, above main's: fix the code the line names rather"
listed+=" than listing it."
dated="adds a comment that names a day to the crate's Rust, above by its file and line: say"
dated+=" it in the present, or put the day in the commit."
long=nix/long-files-waiting.txt
suppressed=nix/suppressions-waiting.txt
trees
raised "" "with no list in either tree, none is raised"
led "" "and what raises nothing ends on no way out"
trees
now_put "${long}" "# Waiting." "" a.sh
was_put "${long}" "# Waiting, as it was." a.sh b.sh
now_put "${suppressed}" "a.rs 2" "b.rs 1"
was_put "${suppressed}" "a.rs 2" "b.rs 3" "c.rs 1"
lines c.sh 900
raised "" "lists with no line theirs as they were lack, and no count above theirs, raise none"
trees
now_put "${long}" a.sh b.sh src/deep
was_put "${long}" a.sh
raised "$(printf '%s\n' "${long}: b.sh 1, main has 0" "${long}: src/deep 1, main has 0")" \
  "each line the long list gained is named, a file or a folder"
led "${listed}" "and a raised list ends on its way out, once, for the gate to say of the head"
trees
now_put "${suppressed}" "a.rs 3" "b.rs 1"
was_put "${suppressed}" "a.rs 2" "b.rs 1"
raised "rise a.rs 2 3 ${suppressed}: a.rs 3, main has 2" \
  "a suppression count above what it was is said as a rise, both counts, then the gate's words"
led "" "and a rise alone ends on no way out, being the gate's to judge"
trees
now_put "${suppressed}" "new.rs 1"
raised "rise new.rs 0 1 ${suppressed}: new.rs 1, main has 0" \
  "a list that wasn't there was empty, so its every line is a rise from 0"
trees
now_put "${long}" a.sh
mkdir -p "${was}/${long}"
raised "${long}: a.sh 1, main has 0" "as is a list that was a folder"
trees
now_put "${long}" a.sh
now_put "${suppressed}" "a.rs 2"
was_put "${suppressed}" "a.rs 1"
risen="rise a.rs 1 2 ${suppressed}: a.rs 2, main has 1"
raised "$(printf '%s\n' "${long}: a.sh 1, main has 0" "${risen}")" \
  "both lists are read, the long one first"
# The words the crate is letting go, counted by the file: their sum
# may not rise, so a head that moves some from one file to another
# passes and one that adds one anywhere is said, with each line that
# rose or arrived, and none as a rise the gate may let by.
old_words=tests/old-words.txt
trees
mkdir "${dir}/tests"
now_put "${old_words}" "# Only falls." "src/a.rs 2" "src/b.rs 7"
was_put "${old_words}" "src/a.rs 3" "src/b.rs 7" "src/c.rs 1"
raised "" "a file's old words at or under what they were, and a line gone, raise nothing"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 1" "src/b.rs 8" "src/d.rs 1"
was_put "${old_words}" "src/a.rs 3" "src/b.rs 7"
raised "" "old words moved to another file and to a new one, their sum as it was, raise nothing"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 1" "src/b.rs 8" "src/d.rs 2"
was_put "${old_words}" "src/a.rs 3" "src/b.rs 7"
raised "$(printf '%s\n' "${old_words}: 11 in all, main has 10" \
  "${old_words}: src/b.rs 8, main has 7" "${old_words}: src/d.rs 2, main has 0")" \
  "a sum of old words one above what it was is said, with each line that rose or arrived"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs" "src/b.rs 0" " src/c.rs 9"
was_put "${old_words}" "src/a.rs 1" "src/b.rs 1" "src/c.rs 1"
raised "$(printf '%s\n' "${old_words}: \"src/a.rs\" is not a path and a count above 0" \
  "${old_words}: \"src/b.rs 0\" is not a path and a count above 0" \
  "${old_words}: \" src/c.rs 9\" begins or ends with a space")" \
  "a line of old words that is no path and count, or is spaced, is said as it stands and summed nowhere"
# Main's own lines are summed as the head's are: one that is no path
# and a count above 0 adds nothing to what a head may hold, and takes
# nothing from it.
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 3"
was_put "${old_words}" "src/a.rs 2" "src/b.rs" "src/c.rs two"
raised "$(printf '%s\n' "${old_words}: 3 in all, main has 2" "${old_words}: src/a.rs 3, main has 2")" \
  "a line of main's with no count, or none that is a number, lets a head no word by"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 5"
was_put "${old_words}" "src/a.rs 5" "src/b.rs -2"
raised "" "a count of main's under 0 lowers nothing, so a head that adds no word is told nothing"
# A line of main's is held at what it is summed as, so the line that
# rose is named beside the sum: at 0 where it has no count, and once,
# as its last, where main's list names its path twice.
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 1"
was_put "${old_words}" "src/a.rs"
raised "$(printf '%s\n' "${old_words}: 1 in all, main has 0" "${old_words}: src/a.rs 1, main has 0")" \
  "a line of main's with no count is held at 0, so the head's line over it is named as risen"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 3"
was_put "${old_words}" "src/a.rs 2" "src/a.rs 2"
raised "$(printf '%s\n' "${old_words}: 3 in all, main has 2" "${old_words}: src/a.rs 3, main has 2")" \
  "a path main's list names twice is summed once, so a head may not hold its words twice over"
trees
mkdir "${dir}/tests"
now_put "${long}" a.sh
now_put "${suppressed}" "a.rs 2"
was_put "${suppressed}" "a.rs 1"
now_put "${old_words}" "src/a.rs 1"
raised "$(printf '%s\n' "${long}: a.sh 1, main has 0" "${risen}" \
  "${old_words}: 1 in all, main has 0" "${old_words}: src/a.rs 1, main has 0")" \
  "the three lists are read, the old words last, and a list that wasn't there was empty"
# The kinds of frame that bear a session's words past no judge of what
# leaves a machine, a kind a line: the list only shrinks, so each line
# main's lacks is said as a long file's is, and a kind gone is not.
unjudged=tests/leaves-unjudged.txt
trees
mkdir "${dir}/tests"
now_put "${unjudged}" "# Only shrinks." Message Run
was_put "${unjudged}" "# Only shrinks, as it was." Message Presence Run
raised "" "a kind gone from those that pass no judge, and none come, raises nothing"
trees
mkdir "${dir}/tests"
now_put "${unjudged}" Message Told Run
was_put "${unjudged}" Message Run
raised "${unjudged}: Told 1, main has 0" \
  "a kind laid among those that pass no judge is named, as a long file listed is"
trees
mkdir "${dir}/tests"
now_put "${unjudged}" Message
raised "${unjudged}: Message 1, main has 0" \
  "a list of such kinds that wasn't there was empty, so its every line is named"
trees
mkdir "${dir}/tests"
now_put "${long}" a.sh
now_put "${old_words}" "src/a.rs 1"
now_put "${unjudged}" Told
raised "$(printf '%s\n' "${long}: a.sh 1, main has 0" \
  "${old_words}: 1 in all, main has 0" "${old_words}: src/a.rs 1, main has 0" \
  "${unjudged}: Told 1, main has 0")" \
  "the four lists are read, the kinds that pass no judge last"
trees
now_put "${suppressed}" "a.rs" "b.rs 0" "c.rs 1 2" "d.rs two"
was_put "${suppressed}" "a.rs 1" "b.rs 1" "c.rs 1" "d.rs 1"
unread="is not a path and a count above 0"
raised "$(printf "${suppressed}: \"%s\" ${unread}\n" "a.rs" "b.rs 0" "c.rs 1 2" "d.rs two")" \
  "a suppression line that isn't a path and a count above 0 is said as it stands, though listed"
trees
now_put "${long}" "a.sh " " b.sh"
was_put "${long}" a.sh b.sh
now_put "${suppressed}" " a.rs 1"
was_put "${suppressed}" "a.rs 1"
spaced="begins or ends with a space"
raised "$(printf '%s\n' "${long}: \"a.sh \" ${spaced}" "${long}: \" b.sh\" ${spaced}" \
  "${suppressed}: \" a.rs 1\" ${spaced}")" \
  "a line with a space at either end is said as it stands, in either list"
trees
now_put "${long}" "a.sh"
was_put "${long}" " a.sh " "# b.sh"
raised "" "a line that was listed with spaces about it was listed"
# The comment lines of the crate's Rust that name a day, held as a sum
# to main's tree itself, no figure kept in a list: a head that adds
# one is told the sum both ways and each such line main's tree lacks,
# by its file and line, and one that moves or rewords what main holds
# is told nothing.
day="comments that name a day"
trees
now_put src/a.rs "// It reads one file." "fn a() {}"
was_put src/a.rs "// It reads one file." "fn a() {}"
raised "" "Rust whose comments name no day raises nothing"
trees
now_put src/a.rs "fn a() {}" "    // KP0L6A ruled on 8 December 2026: one file."
was_put src/a.rs "fn a() {}"
raised "$(printf '%s\n' "${day}: 1 in all, main has 0" \
  "src/a.rs:2: // KP0L6A ruled on 8 December 2026: one file.")" \
  "a comment line naming a day that main lacks is said by its file and line, under both sums"
led "${dated}" "and it ends on the way out of a dated comment, not a list's"
trees
now_put src/a.rs "// On 1 December 2026 it held."
now_put "${long}" a.sh
raised "${long}: a.sh 1, main has 0" "a tree that raises a list is told of the list alone"
led "${listed}" "and ends on the list's way out, its dated comment left for the next ask"
# A Rust file that can't be read is no file without a day in it: the
# ask ends above 0 and says which reading failed, in either tree, so
# the gate refuses on what went unsaid. An account that reads a file
# shut to all, as root does, can't show it, and says so.
unsaid="counts.sh: can't read the Rust"
for shut in "the tree" "main's tree"; do
  trees
  now_put src/a.rs "fn a() {}"
  was_put src/a.rs "fn a() {}"
  unread="${dir}/src/shut.rs"
  if [[ ${shut} == main* ]]; then unread="${was}/src/shut.rs"; fi
  printf '%s\n' "// On 2 December 2026 it fell." > "${unread}"
  chmod 000 "${unread}"
  if [[ -r ${unread} ]]; then
    echo "counts-test: the unread file case is skipped, since this account reads a file" \
      "shut to all"
  else
    code=0
    said=$(cd "${dir}" &&
      GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-raised "${was}" 2>&1) || code=$?
    if ((code == 0)) || [[ ${said} != *"${unsaid}"*"comments that name a day"* ]]; then
      echo "FAIL a Rust file in ${shut} that can't be read ends the ask above 0, saying" \
        "so: it exits ${code}, saying: ${said}" >&2
      failed=1
    fi
  fi
  chmod 600 "${unread}"
done
# What names a day: a month's name with a day before it or a year
# after it, the month whole or as its short form, and a date in
# figures standing alone. What is code names none, in a string, between
# backticks or as part of a longer word.
trees
now_put src/shapes.rs \
  "//! Until 8 December a node read it twice." \
  "/// A ruling of 10 Dec 2026, a term for a Mac." \
  "    // On 3 March 2025 it stalled." \
  "// December 2026 found it held." \
  "// Our council (2026-12-07): a machine is kept off." \
  "// Joel, Sun 22 Nov: spread the load." \
  'let said = "on 8 December 2026";' \
  "/// The day, as \`2026-12-16\`." \
  "/// The instant, as 2026-12-12T14:00:00Z." \
  "// Its lines said \`committed 1 Jan\` of a build." \
  "// At most 3 may wait while 2 Marches pass." \
  "// Of 12 Decoded lines, Decides 2026 reads none." \
  "// A path as 2026-11-14T22-23-37-209Z_id.jsonl is one." \
  "// Build 12026-12-07 and v2026-12-07 are no days."
raised "$(printf '%s\n' "${day}: 6 in all, main has 0" \
  "src/shapes.rs:1: //! Until 8 December a node read it twice." \
  "src/shapes.rs:2: /// A ruling of 10 Dec 2026, a term for a Mac." \
  "src/shapes.rs:3: // On 3 March 2025 it stalled." \
  "src/shapes.rs:4: // December 2026 found it held." \
  "src/shapes.rs:5: // Our council (2026-12-07): a machine is kept off." \
  "src/shapes.rs:6: // Joel, Sun 22 Nov: spread the load.")" \
  "a day is any month's, short or whole, with or without its year, or one in figures; code is none"
trees
now_put tests/a.rs "// On 1 December 2026 it held."
now_put benches/deep/b.rs "// On 2 December 2026 it held."
now_put scripts/c.rs "// On 3 December 2026 it held."
now_put src/d.sh "// On 4 December 2026 it held."
now_put src/README.md "// On 5 December 2026 it held."
raised "$(printf '%s\n' "${day}: 2 in all, main has 0" \
  "benches/deep/b.rs:1: // On 2 December 2026 it held." \
  "tests/a.rs:1: // On 1 December 2026 it held.")" \
  "only Rust under src, tests and benches is read, in the order of its paths"
trees
now_put src/a.rs "fn a() {}"
now_put src/b.rs "fn b() {}" "        // On 1 December 2026 it held."
was_put src/a.rs "// On 1 December 2026 it held." "fn a() {}"
raised "" "a dated line moved to another file, at another depth, adds none"
trees
now_put src/a.rs "// On 1 December 2026 it held fast."
was_put src/a.rs "// On 1 December 2026 it held." "// On 2 December 2026 it fell."
raised "" "a dated line reworded where another goes leaves the sum under main's, and nothing is said"
trees
now_put src/a.rs "// On 2 December 2026 it held."
now_put src/b.rs "// On 3 December 2026 it held."
was_put src/a.rs "// On 1 December 2026 it held."
raised "$(printf '%s\n' "${day}: 2 in all, main has 1" \
  "src/a.rs:1: // On 2 December 2026 it held." \
  "src/b.rs:1: // On 3 December 2026 it held.")" \
  "where the sum rises, each dated line main's tree doesn't hold is named, a reworded one too"
trees
now_put src/a.rs "// On 1 December 2026 it held."
now_put src/b.rs "// On 1 December 2026 it held."
was_put src/a.rs "// On 1 December 2026 it held."
raised "$(printf '%s\n' "${day}: 2 in all, main has 1" \
  "src/b.rs:1: // On 1 December 2026 it held.")" \
  "a dated line main holds once and the tree twice is one added, named where it comes second"
for asked in --name-raised --against; do
  for wrongly in "" "${work}/no-such-folder"; do
    code=0
    said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" "${asked}" \
      ${wrongly:+"${wrongly}"} 2>&1) || code=$?
    if [[ ${code} != 64 || ${said} != *"${asked} FOLDER"* ]]; then
      echo "FAIL ${asked} with no folder to compare with is refused as asked wrongly:" \
        "it exits ${code}, saying: ${said}" >&2
      failed=1
    fi
  done
done
code=0

# The plain run held to main's tree: what --name-raised names is what
# the gate refuses a head for, so a writer meets it here, before a push,
# in the gate's words. Each tree below passes the plain run by itself,
# so main's tree alone is what tells.
against() {
  local meant=$1 words=$2 why=$3 said code=0
  said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --against "${was}" 2>&1) ||
    code=$?
  local did=passes
  ((code == 0)) || did=fails
  if [[ ${did} != "${meant}" || ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ${did}, saying: ${said}" >&2
    failed=1
  fi
}
shrinks="counts.sh: this tree raises a list that only shrinks, above main's"
mend="fix the code the line names rather than listing it."
trees
lines a.sh 801
now_put "${long}" a.sh
was_put "${long}" a.sh
against passes "" "a tree whose lists stand as main's passes, held to main's"
trees
lines a.sh 801
lines b.sh 801
now_put "${long}" a.sh b.sh
was_put "${long}" a.sh
expect passes "" "a long file listed passes the plain run, which reads nothing of main's"
against fails "$(printf '%s\n' "${long}: b.sh 1, main has 0" "${shrinks}: ${mend}")" \
  "a line main's long list lacks is refused in the gate's words, though the tree lists it"
trees
mkdir "${dir}/tests"
now_put "${old_words}" "src/a.rs 3"
was_put "${old_words}" "src/a.rs 2"
against fails "$(printf '%s\n' "${old_words}: 3 in all, main has 2" \
  "${old_words}: src/a.rs 3, main has 2" "${shrinks}: ${mend}")" \
  "old words whose sum is above main's are refused, with each line that rose"
trees
now_put src/a.rs "// On 1 December 2026 it held." "// On 2 December 2026 it fell."
was_put src/a.rs "// On 1 December 2026 it held."
expect passes "" "a comment that names a day passes the plain run, which reads nothing of main's"
against fails "$(printf '%s\n' "comments that name a day: 2 in all, main has 1" \
  "src/a.rs:2: // On 2 December 2026 it fell." "counts.sh: this tree ${dated}")" \
  "a comment naming a day that main lacks is refused by its file and line, ending on the way"
trees
now_put src/b.rs "// On 1 December 2026 it held."
was_put src/a.rs "// On 1 December 2026 it held."
against passes "" "and one only moved passes, held to main's"
# The pages a person reads, whose time words and long lines are held
# as sums to main's pages: cases of their own, in a file of their own,
# and then those of the pages' reader, under this bash and this awk.
# shellcheck source=nix/counts-pages-cases.sh
source "$(dirname "${BASH_SOURCE[0]}")/counts-pages-cases.sh"
"${shell}" "$(dirname "${BASH_SOURCE[0]}")/pages-test.sh" "$(dirname "${counts}")/pages.sh" \
  "${shell}" || failed=1
# A suppression's count above main's: refused where the tree's reader
# is main's own, as the gate refuses it, and where the tree brings no
# reader; said and left to the gate where the tree brings another,
# since the gate alone builds that reader to judge the rise.
risen_ts() {
  trees
  now_put a.ts "// @ts-ignore" "// @ts-ignore"
  now_put "${suppressed}" "a.ts 2"
  was_put "${suppressed}" "a.ts 1"
}
said_risen="${suppressed}: a.ts 2, main has 1"
risen_ts
now_put nix/counts.sh "# The reader."
was_put nix/counts.sh "# The reader."
expect passes "" "a count the tree's own list allows passes the plain run"
against fails "$(printf '%s\n' "${said_risen}" "${shrinks}, with main's own reader: ${mend}")" \
  "a count above main's is refused where the tree's reader is main's own"
risen_ts
against fails "$(printf '%s\n' "${said_risen}" "${shrinks}, with main's own reader: ${mend}")" \
  "and where the tree brings no reader"
risen_ts
now_put nix/counts.sh "# A sharper reader."
was_put nix/counts.sh "# The reader."
left="counts.sh: this tree raises a count above main's"
against passes "$(printf '%s\n' "${said_risen}" "${left}")" \
  "a count above main's is said and left to the gate where the tree brings another reader"

tree
put a.ts "// @ts-ignore"
said=$(cd "${dir}" && GIT_DIR="${git_dir}" "${shell}" "${counts}" --name 2>&1) || code=$?
if [[ ${code:-0} != 64 || ${said} != *"not --name"* ]]; then
  echo "FAIL any other word is refused as asked wrongly: it exits ${code:-0}, saying: ${said}" >&2
  failed=1
fi

if ((failed == 0)); then
  echo "counts-test: every case holds"
fi
exit "${failed}"
