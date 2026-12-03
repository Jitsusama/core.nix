# shellcheck shell=bash
# red-here's test: over a stand-in crate whose change adds a function its
# test pins, one no test reads, and a main, it names each mutant of the
# unread one as missed and none of the pinned one's, leaves main out, and
# never mutates a line the change didn't touch. It refuses a checkout with
# changes and a call with no commit, and passes a change with no Rust.
#
#   bash red-here-test.sh RED-HERE
set -euo pipefail
script=$1

fail() {
  printf '%s\n' "$1" "red-here said:" >&2
  sed 's/^/  /' said >&2
  exit 1
}

export HOME=$PWD/home CARGO_HOME=$PWD/home/cargo
mkdir -p "$HOME"
git init -q repo
cd repo
git config user.email test@example.invalid
git config user.name test
mkdir -p pick/src
printf '%s\n' '[package]' 'name = "pick"' 'version = "0.1.0"' 'edition = "2021"' > pick/Cargo.toml
# A line no test reads, there before the change, which red-here leaves be.
printf '%s\n' 'pub fn old(a: u32) -> u32 {' '    a + 1' '}' > pick/src/lib.rs
git add -A
git commit -qm base

cat >> pick/src/lib.rs << 'EOF'

pub fn double(a: u32) -> u32 {
    a * 2
}

pub fn unread(a: u32) -> bool {
    a > 3
}

#[cfg(test)]
mod tests {
    #[test]
    fn double_is_twice() {
        assert_eq!(super::double(3), 6, "three doubled wasn't six");
    }
}
EOF
printf '%s\n' 'fn main() {' '    println!("{}", pick::double(2));' '}' > pick/src/main.rs
git add -A
git commit -qm change

# Runs red-here with the words given, keeping what it said and its exit.
run() {
  status=0
  "$BASH" "$script" "$@" > ../said 2>&1 || status=$?
}

run HEAD~1
cd ..
[ "$status" = 1 ] || fail "red-here exited $status, not 1, on a change with a line no test reads"
grep -q '^missed  pick/src/lib.rs:[0-9]*:[0-9]*: .*unread' said ||
  fail "red-here didn't name the unread function's mutants as missed"
if grep -q '^missed .*double' said; then
  fail "red-here named the pinned function's mutant as missed"
fi
if grep -q '^missed .*\bold\b' said; then fail "red-here mutated a line the change didn't touch"; fi
if grep -q 'replace main' said; then fail "red-here tried the binary's main"; fi
grep -qE '^pick: [1-9][0-9]* caught, [1-9][0-9]* missed, 0 timed out' said ||
  fail "red-here didn't count what it caught and missed in the crate"
cd repo

printf '%s\n' '// unsaved' >> pick/src/lib.rs
run HEAD~1
cd ..
[ "$status" = 66 ] || fail "red-here exited $status, not 66, in a checkout with changes"
grep -qF "this one has changes" said || fail "red-here didn't say why it refused the checkout"
cd repo
git checkout -q -- pick/src/lib.rs

run
cd ..
[ "$status" = 64 ] || fail "red-here exited $status, not 64, named no commit"
cd repo

printf '%s\n' 'notes' > notes.txt
git add notes.txt
git commit -qm notes
run HEAD~1
cd ..
[ "$status" = 0 ] || fail "red-here exited $status, not 0, on a change with no Rust"
grep -qxF "red-here: the change touches no Rust crate, so nothing was mutated" said ||
  fail "red-here didn't say a change with no Rust has nothing to mutate"
