#!/usr/bin/env bash
# The cases of nix/pages.sh, each over pages made for it: what it counts
# as a time word and as a line of prose past 72 characters, and what it
# passes by. A second argument names the bash to run it under, as a
# Mac's /bin/bash 3.2, which a gate there may run it with.
set -euo pipefail

usage="pages-test.sh PAGES [BASH]"
pages=$(realpath "${1:?Name the reader of the pages: ${usage}}")
shell=${2:-bash}
failed=0
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
made=0
dir=""

# Fresh pages for the next case: a file at `path` holding each line
# after it.
page() {
  local path=$1
  shift
  made=$((made + 1))
  dir="${work}/${made}"
  mkdir -p "$(dirname "${dir}/${path}")"
  printf '%s\n' "$@" > "${dir}/${path}"
}
# One more file beside the last.
beside() {
  local path=$1
  shift
  mkdir -p "$(dirname "${dir}/${path}")"
  printf '%s\n' "$@" > "${dir}/${path}"
}
# Whether the reader, asked `kind` of the last pages, says exactly
# `meant` and ends 0.
says() {
  local kind=$1 meant=$2 why=$3 said code=0
  said=$(cd "${dir}" && "${shell}" "${pages}" "${kind}" 2>&1) || code=$?
  if ((code != 0)) || [[ ${said} != "${meant}" ]]; then
    echo "FAIL ${why}: it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
}

# Each time word, whatever its case and whatever stands against it,
# with the three words either side of it, or as many as its sentence
# has.
page protocol/a.md "A node says it, then it holds." "Now it is still held, and already" \
  "nothing is said yet."
says word "$(printf '%s\n' \
  "protocol/a.md:1: «then» in «node says it, then it holds.»" \
  "protocol/a.md:2: «now» in «Now it is still»" \
  "protocol/a.md:2: «still» in «Now it is still held, and already»" \
  "protocol/a.md:2: «already» in «still held, and already nothing is said»" \
  "protocol/a.md:3: «yet» in «nothing is said yet.»")" \
  "each single time word is said by its file and line, with the words beside it"
page protocol/a.md "It is held no longer, and asks no more; it" \
  "answers as before and waits not any" "more for (Then) or *still*."
says word "$(printf '%s\n' \
  "protocol/a.md:1: «no longer» in «It is held no longer, and asks no»" \
  "protocol/a.md:1: «no more» in «longer, and asks no more; it answers as»" \
  "protocol/a.md:2: «as before» in «more; it answers as before and waits not»" \
  "protocol/a.md:2: «any more» in «and waits not any more for (Then) or»" \
  "protocol/a.md:3: «then» in «any more for (Then) or *still*.»" \
  "protocol/a.md:3: «still» in «for (Then) or *still*.»")" \
  "each pair is one time word, a line end between its two words or not, named where it opens"
page protocol/a.md "It asks no more than 3, waits no longer than a minute and holds not" \
  "any more than it may. Nowhere is thence stillness; nothing is before."
says word "" "a bound is no time word, nor is a word that only holds one"
# What a paragraph quotes is the program's word or another's.
page protocol/a.md "The log says \`it is still held\` and \`now" \
  "then\`, and the page «is as before" "and yet» true." "" "It says \`still\`."
says word "" "a word between backticks or between the quote marks, over a line end too, is none"
page protocol/a.md "The log says \`it is" "" "still held."
says word "protocol/a.md:3: «still» in «still held.»" \
  "a backtick left open ends with its paragraph, so the next is read"
page protocol/a.md "It holds. It asks then (it must)." "It ends."
says word "protocol/a.md:1: «then» in «It asks then (it must).»" \
  "the words beside a time word stop where its sentence does, a bracket after the stop or not"
page protocol/a.md "It holds." "" '```' "now and then" '```' "    ~~~sh" "still" "    ~~~" \
  "[then]: now.md" "It stands."
says word "" "a code block and a link's definition are not read"
page retries/a.md "| What | Bound |" "| --- | --- |" "| A dial, then a wait | no more than 3 |"
says word "retries/a.md:3: «then» in «--- A dial, then a wait no»" \
  "a table's cells are read as prose is, its bars aside"
# The pages: the three at the top and each under the two folders.
page README.md "Now."
beside RETRIES.md "Now."
beside PROTOCOL.md "Now."
beside protocol/the-socket/a.md "Now."
beside retries/README.md "Now."
beside AGENTS.md "Now."
beside tests/README.md "Now."
beside protocol/a.txt "Now."
says word "$(printf '%s: «now» in «Now.»\n' PROTOCOL.md:1 README.md:1 RETRIES.md:1 \
  protocol/the-socket/a.md:1 retries/README.md:1)" \
  "the pages are the three at the top and each .md under protocol and retries, in their order"
page src/a.md "Now."
says word "" "a tree with no page says nothing"
says long "" "of either kind"

# A line of prose past 72 characters, and what may run past.
wide="This line of a page's prose is seventy-two characters wide, as it may be"
page protocol/a.md "${wide}" "${wide}." "  ${wide}"
says long "$(printf '%s\n' "protocol/a.md:2: ${wide}." "protocol/a.md:3:   ${wide}")" \
  "a line of 73 characters is long and one of 72 is not, the space it opens on counted"
page protocol/a.md \
  "«This» line of a page's prose is seventy-two characters wide, as it is é"
says long "" "a character of more bytes than one is one character"
link="see [A Link](a-link.md#a-link) and the words that follow it out past the seventy-two"
page protocol/a.md \
  "| a table's row | that runs on and on past the seventy-two characters of prose |" \
  "# A Heading That Runs on and on and on Past the Seventy-Two Characters of Prose" \
  "${link}" "[a]: https://example.com/a/link/that/runs/on/and/on/past/seventy-two/characters" \
  "- \`a code span, with spaces in it, that runs past the seventy-two characters\`" \
  "1. a-single-word-with-no-space-in-it-that-runs-on-past-the-seventy-two-characters" \
  '```' "a line of a code block that runs on and on past the seventy-two characters of prose" '```'
says long "" "a table's row, a heading, a line with a link, one code span and a code line run past"
spanned="- \`a code span\` and then the words that follow it out, past the seventy-two wide"
page protocol/a.md "${spanned}"
says long "protocol/a.md:1: ${spanned}" "a line with a code span and words beside it is prose"
says word "protocol/a.md:1: «then» in «code span\` and then the words that»" \
  "and its time word is read"

# Asked wrongly, and of a page it can't read.
wrongly() {
  local said code=0
  said=$(cd "${dir}" && "${shell}" "${pages}" "$@" 2>&1) || code=$?
  if [[ ${code} != 64 || ${said} != *"say word or long"* ]]; then
    echo "FAIL asked «$*» it is refused as asked wrongly: it exits ${code}, saying: ${said}" >&2
    failed=1
  fi
}
wrongly
wrongly words
wrongly word long
page protocol/a.md "Now."
chmod 000 "${dir}/protocol/a.md"
if [[ -r ${dir}/protocol/a.md ]]; then
  echo "pages-test: the unread page case is skipped, since this account reads a file shut to all"
else
  code=0
  said=$(cd "${dir}" && "${shell}" "${pages}" word 2>&1) || code=$?
  if [[ ${code} != 2 || ${said} != *"pages.sh: can't read the pages"* ]]; then
    echo "FAIL a page that can't be read ends it 2, saying so: it exits ${code}," \
      "saying: ${said}" >&2
    failed=1
  fi
fi
chmod 600 "${dir}/protocol/a.md"

if ((failed == 0)); then
  echo "pages-test: every case holds"
fi
exit "${failed}"
