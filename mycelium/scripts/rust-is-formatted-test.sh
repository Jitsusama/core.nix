#!/usr/bin/env bash
# rust-is-formatted.sh's cases, run in a crate of their own with a
# stand-in for rustfmt that keeps the words it is given and, told to
# lay files out, writes to each: a crate with a link under src, tests
# or benches is refused before rustfmt is run, asking and laying out
# alike, each link named, so nothing is read or written through one,
# in a line whose every word holds of a link that leads inside the
# crate or nowhere too, an escape in a link's name shown and not
# handed on; a crate with none has its Rust asked, or laid out, as
# the script's own words say; and words the script doesn't take end
# 2.
#
#   rust-is-formatted-test.sh RUN
set -euo pipefail

usage="rust-is-formatted-test.sh RUN"
run=$(realpath "${1:?Name the run: ${usage}}")
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
crate="${work}/held in/the crate"
far="${work}/far"
kept="${work}/kept"
failed=0

# The stand-in: each run's words on a line of their own, a mark laid
# at the end of every file named where the words say to write, and
# the end a case ordered.
mkdir -p "${work}/bin" "${crate}/scripts" "${crate}/src/deep" "${crate}/tests" \
  "${crate}/benches" "${far}/folder"
printf '#!%s\n' "${BASH}" > "${work}/bin/rustfmt"
cat >> "${work}/bin/rustfmt" << 'STAND_IN'
echo "$*" >> "${KEPT}"
if [[ " $* " == *" --emit files "* ]]; then
  for word in "$@"; do
    if [[ -f ${word} ]]; then echo "// laid" >> "${word}"; fi
  done
fi
exit "${ENDS}"
STAND_IN
chmod +x "${work}/bin/rustfmt"
cp "${run}" "${crate}/scripts/rust-is-formatted.sh"
echo 'pub mod deep;' > "${crate}/src/lib.rs"
echo 'pub fn lent() {}' > "${crate}/src/deep/mod.rs"
echo '#[test] fn holds() {}' > "${crate}/tests/held.rs"
echo 'fn main() {}' > "${crate}/benches/timed.rs"
echo 'pub fn away() {}' > "${far}/away.rs"
echo 'pub fn within() {}' > "${far}/folder/within.rs"

# The script run from another folder with the words given, the
# stand-in ending as `ends` says: `code` and `said` are how it ended
# and what it said, and ${kept} holds what rustfmt was given.
ends=0
asked() {
  rm -f "${kept}"
  code=0
  said=$(cd "${work}" && PATH="${work}/bin:${PATH}" KEPT=${kept} ENDS=${ends} \
    bash "${crate}/scripts/rust-is-formatted.sh" "$@" 2>&1) || code=$?
}
# What a case wanted and didn't get, with how the run ended.
fail() {
  echo "FAIL $1: it ended ${code}, saying: ${said}" >&2
  failed=1
}

# A crate with no link: every file is asked, the library by its
# roots and the tests and benches each by name, and a no from rustfmt
# is the script's no once both were asked.
both="--edition 2024 --check src/lib.rs src/deep/mod.rs
--edition 2024 --check tests/held.rs benches/timed.rs"
asked
[[ ${code} == 0 ]] || fail "a crate laid out ends 0"
[[ $(< "${kept}") == "${both}" ]] || fail "every file is asked, the tests and benches by name"
ends=1
asked
[[ ${code} == 1 ]] || fail "a place rustfmt would lay out otherwise ends 1"
[[ $(< "${kept}") == "${both}" ]] || fail "and the tests and benches are asked all the same"
ends=0
asked --check
[[ ${code} == 2 ]] || fail "a word that isn't --lay ends 2"
[[ ! -e ${kept} ]] || fail "and rustfmt isn't run"
asked --lay more
[[ ${code} == 2 ]] || fail "a second word ends 2"
asked ""
[[ ${code} == 2 ]] || fail "an empty word ends 2"

# A link to a file, under tests and under benches: refused, asking
# and laying out alike, each named, rustfmt not run and the file it
# leads to as it was.
ln -s "${far}/away.rs" "${crate}/tests/far.rs"
ln -s "${far}/away.rs" "${crate}/benches/far.rs"
names="error: these are links, which rust-is-formatted.sh can't read:"
names+=" benches/far.rs, tests/far.rs. "
asked
[[ ${code} == 1 ]] || fail "a link under tests ends the asking 1"
[[ ${said} == "${names}"* ]] || fail "with each link named, opening as rustfmt's errors do"
[[ ! -e ${kept} ]] || fail "and rustfmt not run"
asked --lay
[[ ${code} == 1 ]] || fail "a link under tests ends the laying out 1"
[[ ! -e ${kept} ]] || fail "and rustfmt not run to lay out"
[[ $(< "${far}/away.rs") != *"// laid"* ]] || fail "so the file the link leads to is as it was"
rm "${crate}/tests/far.rs" "${crate}/benches/far.rs"

# The line whole, for a link that leads to a file the crate holds
# and one that leads nowhere: nothing it says is untrue of either.
ln -s ../src/lib.rs "${crate}/tests/near.rs"
ln -s nowhere.rs "${crate}/benches/gone.rs"
whole="error: these are links, which rust-is-formatted.sh can't read: benches/gone.rs,"
whole+=" tests/near.rs. rustfmt follows a link and, laying out, writes where it leads. Put"
whole+=" the Rust itself where each lies, or take it out, and run this again."
asked
[[ ${said} == "${whole}" ]] || fail "links that lead inside the crate and nowhere are told the line"
[[ ! -e ${kept} ]] || fail "and rustfmt is not run for them"
rm "${crate}/tests/near.rs" "${crate}/benches/gone.rs"

# A link whose name holds an escape: the name is said as cat -v shows
# it, so no terminal and no log is handed the escape itself.
marked="${crate}/tests/"$'\e[31mred.rs'
ln -s "${far}/away.rs" "${marked}"
asked
[[ ${said} == *"can't read: tests/^[[31mred.rs. "* ]] || fail "an escape in a link's name is shown"
[[ ${said} != *$'\e'* ]] || fail "and is never said as it lies"
rm "${marked}"

# A link to a folder under src, which the library's roots would be
# read through.
ln -s "${far}/folder" "${crate}/src/far"
asked --lay
[[ ${code} == 1 ]] || fail "a link to a folder under src ends 1"
[[ ${said} == *"can't read: src/far. "* ]] || fail "and is named"
[[ $(< "${far}/folder/within.rs") != *"// laid"* ]] || fail "so no file in that folder is written"
rm "${crate}/src/far"

# With the links gone, laying out writes each file the asking asks.
asked --lay
[[ ${code} == 0 ]] || fail "a crate with no link is laid out, ending 0"
[[ $(< "${kept}") == "${both//--check/--emit files}" ]] || fail "by the same files, told to write"
[[ $(< "${crate}/tests/held.rs") == *"// laid"* ]] || fail "each of them written where it lies"
exit "${failed}"
