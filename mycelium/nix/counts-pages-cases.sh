# shellcheck shell=bash
# The cases of nix/counts.sh for the pages a person reads, sourced by
# counts-test.sh, which lends them its trees, what it puts in each,
# what it asks of the counts (`raised`, `led`, `against`) and the names
# it gave the comments that name a day. Their time words and their
# lines of prose past 72 characters are each held as a sum to main's
# pages, by the reader main's tree holds, nix/pages.sh beside the rule,
# whose own cases say what it counts. A head that adds one is told the
# sum both ways and each row main's pages lack, ending on what to
# write.

: "${counts:?Source counts-pages-cases.sh from counts-test.sh}" "${shell:?}" "${failed:?}"
: "${dir:?}" "${git_dir:?}" "${was:?}" "${day:?}" "${dated:?}"

paged() {
  trees
  mkdir "${was}/nix"
  cp "$(dirname "${counts}")/pages.sh" "${was}/nix/pages.sh"
}
wide="This line of a page's prose runs out past its seventy-two characters, and on."
words="time words on the pages"
word_way="adds a time word to a page of mycelium's, named above by file and line. A page says"
word_way+=" what stands: leave out «now», «still», «already» and «yet», say «once» or"
word_way+=" «after that» for «then», «not» for «no longer», «no more» and «any more», and"
word_way+=" what holds for «as before»."
long_way="adds a line of prose past 72 characters to a page of mycelium's, named above by file"
long_way+=" and line: wrap it at the last space at or before column 73. A table's row, a code"
long_way+=" block's line, a heading, and a line that holds a link or is one code span may run past."
paged
now_put protocol/a.md "It holds, and then it asks." "${wide}"
was_put protocol/a.md "It holds, and then it asks." "${wide}"
raised "" "pages that hold what main's hold raise nothing"
led "" "and end on no way out"
paged
now_put protocol/a.md "It holds." "It is held still."
was_put protocol/a.md "It holds."
raised "$(printf '%s\n' "${words}: 1 in all, main has 0" \
  "protocol/a.md:2: «still» in «It is held still.»")" \
  "a time word main's pages lack is said by its file and line, under both sums"
led "${word_way}" "and it ends on what to write in the word's place"
against fails "$(printf '%s\n' "protocol/a.md:2: «still» in «It is held still.»" \
  "counts.sh: this tree ${word_way}")" "and the run held to main's refuses it in those words"
paged
now_put protocol/a.md "It holds." "${wide}"
was_put protocol/a.md "It holds."
raised "$(printf '%s\n' "page lines past 72: 1 in all, main has 0" "protocol/a.md:2: ${wide}")" \
  "a line of prose past 72 that main's pages lack is said by its file and line"
led "${long_way}" "and it ends on where to wrap"
paged
now_put retries/a.md "It asks once, and then no more." "${wide}"
raised "$(printf '%s\n' "${words}: 2 in all, main has 0" \
  "retries/a.md:1: «then» in «asks once, and then no more.»" \
  "retries/a.md:1: «no more» in «once, and then no more.»" \
  "page lines past 72: 1 in all, main has 0" "retries/a.md:2: ${wide}")" \
  "a head that adds both is told both at once, the words first"
led "${word_way} It ${long_way}" "and it ends on both ways, each a sentence of its own"
against fails "counts.sh: this tree ${word_way} It ${long_way}" "as the run held to main's does"
paged
now_put protocol/b.md "Once it holds, it asks; it is held still." "  ${wide}"
was_put protocol/a.md "It is held still, and then it asks." "${wide}"
raised "" "a time word and a long line moved to another page, one word gone, raise nothing"
against passes "" "and pass, held to main's"
paged
now_put src/a.rs "// On 1 December 2026 it held."
now_put protocol/a.md "It is held still."
raised "$(printf '%s\n' "${day}: 1 in all, main has 0" \
  "src/a.rs:1: // On 1 December 2026 it held.")" \
  "a tree that adds a comment naming a day is told of it alone"
led "${dated}" "and ends on the comment's way out, its page left for the next ask"
trees
now_put protocol/a.md "It is held still." "${wide}"
raised "" "where main's tree holds no reader of the pages, no page is held to a sum"
against passes "" "nor is one by the run held to main's"
paged
now_put protocol/a.md "It holds."
was_put protocol/a.md "It holds."
chmod 000 "${dir}/protocol/a.md"
if [[ -r ${dir}/protocol/a.md ]]; then
  echo "counts-test: the unread page case is skipped, since this account reads a file shut to all"
else
  code=0
  said=$(cd "${dir}" &&
    GIT_DIR="${git_dir}" "${shell}" "${counts}" --name-raised "${was}" 2>&1) || code=$?
  if ((code == 0)) || [[ ${said} != *"pages.sh: can't read the pages"* ]]; then
    echo "FAIL a page that can't be read ends the ask above 0, saying so: it exits ${code}," \
      "saying: ${said}" >&2
    failed=1
  fi
fi
chmod 600 "${dir}/protocol/a.md"
