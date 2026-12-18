# shellcheck shell=bash
# The red-first check's cases of how it is laid: it reads Rust by a file
# kept beside it and runs cargo by another, and where either file is
# not there whole it judges nothing and says so in words of its own,
# with none of bash's among them. Sourced by red-first-test.sh once its
# repository stands.

: "${check:?Source red-first-laid-cases.sh from red-first-test.sh}" "${work:?}" "${failed:?}"

# The check stands in a folder of its own, where each case lays what it
# asks of as the reader of Rust beside it; `whole` is the reader the
# check under test reads.
whole=$(dirname "${check}")/red-first-reads-rust.sh
watched=$(dirname "${check}")/red-first-bound.sh
mkdir "${work}/alone" && cp "${check}" "${work}/alone/red-first.sh"
alone() {
  local said got=0
  said=$(bash "${work}/alone/red-first.sh" main main 2>&1) || got=$?
  if ((got != 2)) ||
    [[ ${said} != "Can't judge: "*"aren't both beside this file"*"then run this again." ]]; then
    echo "FAIL $1: it exited ${got}, saying: ${said}" >&2
    failed=1
  fi
}
alone "a check laid with neither file beside it says so in words of its own"
cp "${watched}" "${work}/alone/red-first-bound.sh"
alone "a check laid without its reader of Rust is laid with no reader"
mkdir "${work}/alone/red-first-reads-rust.sh"
alone "a folder of its reader's name is no reader"
rmdir "${work}/alone/red-first-reads-rust.sh"
# Cut off as its first function opens, it is no script to bash.
sed -n '1,/^rust_reader() {$/p' "${whole}" > "${work}/alone/red-first-reads-rust.sh"
alone "a reader cut short inside a function is no reader"
# Whole but for one function the check asks of it, it is a script, and
# no reader.
for lacked in rust_reader words_of tests_of weighed apart_said nul_in; do
  sed "/^${lacked}() {\$/,/^}\$/d" "${whole}" > "${work}/alone/red-first-reads-rust.sh"
  alone "a reader that lacks ${lacked} is no reader"
done
# Whole, with a last line that ends the shell reading it, it would end
# the check at 0 with nothing judged and nothing said.
cp "${whole}" "${work}/alone/red-first-reads-rust.sh"
echo exit >> "${work}/alone/red-first-reads-rust.sh"
alone "a reader that ends the shell reading it is no reader"
: > "${work}/alone/red-first-reads-rust.sh"
alone "a reader that holds nothing is no reader"
# With its reader whole, it is held the same way to the file it runs
# cargo by: one that isn't there, or lacks a function the check asks
# of it, is no run of cargo, and nothing is run without it.
cp "${whole}" "${work}/alone/red-first-reads-rust.sh"
rm "${work}/alone/red-first-bound.sh"
alone "a check laid without the file it runs cargo by says so in words of its own"
for lacked in run bounded hung_ends; do
  sed "/^${lacked}() {\$/,/^}\$/d" "${watched}" > "${work}/alone/red-first-bound.sh"
  alone "a file to run cargo by that lacks ${lacked} is none"
done
