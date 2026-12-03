# shellcheck shell=bash
# red-here's test, over a stand-in crate and a workspace member. Judged
# against a branch that moved an old line after the change was cut, it
# names each mutant of a function no test reads as missed, the member's
# once though its workspace's Cargo.toml changed too, and none of the
# pinned function's; names a .rs file no crate holds; leaves both
# binaries' mains out, never mutates a line the change didn't touch, and
# leaves the checkout as it was. It refuses a checkout with changes or a
# stray file, git's config hiding it or not; a missing or unknown commit,
# or one already holding HEAD; a results folder inside the checkout; and
# a crate with no Cargo.toml or outside the checkout, before mutating
# any. It says a crate whose tests fail before any mutant judged nothing,
# and one with no mutant on its lines so; stops when a crate's tests
# leave the checkout changed; and passes a change with no Rust.
#
#   bash red-here-test.sh RED-HERE
set -euo pipefail
script=$1

fail() {
  printf '%s\n' "$1" "red-here said:" >&2
  sed 's/^/  /' "$here/said" >&2
  exit 1
}

here=$PWD
export HOME=$here/home CARGO_HOME=$here/home/cargo
mkdir -p "$HOME"
git init -q repo
cd repo
git config user.email test@example.invalid
git config user.name test
printf '%s\n' target/ Cargo.lock > .gitignore
mkdir -p pick/src ws/inner/src
printf '%s\n' '[package]' 'name = "pick"' 'version = "0.1.0"' 'edition = "2021"' > pick/Cargo.toml
# A line no test reads, there before the change, which red-here leaves be.
printf '%s\n' 'pub fn old(a: u32) -> u32 {' '    a + 1' '}' > pick/src/lib.rs
printf '%s\n' '[workspace]' 'members = ["inner"]' 'resolver = "2"' > ws/Cargo.toml
printf '%s\n' '[package]' 'name = "inner"' 'version = "0.1.0"' 'edition = "2021"' \
  > ws/inner/Cargo.toml
printf '%s\n' 'pub fn kept(a: u32) -> u32 {' '    a + 1' '}' > ws/inner/src/lib.rs
git add -A
git commit -qm base

# Main moves the old line after the change is cut, so a diff from main's
# tip, not their merge-base, would hold the change's older copy of it.
git checkout -qb side
printf '%s\n' 'pub fn old(a: u32) -> u32 {' '    a + 2' '}' > pick/src/lib.rs
git commit -qam 'main moves on'
git checkout -q -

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
mkdir -p pick/src/bin
printf '%s\n' 'fn main() -> Result<(), String> {' '    println!("{}", pick::double(1));' \
  '    Ok(())' '}' > pick/src/bin/other.rs
printf '%s\n' '' 'pub fn inner_unread(a: u32) -> bool {' '    a > 5' '}' >> ws/inner/src/lib.rs
printf '%s\n' '# the change was here' >> ws/Cargo.toml
printf '%s\n' 'fn main() {}' > loose.rs
git add -A
git commit -qm change

# Runs red-here with the words given, keeping what it said and its exit.
run() {
  status=0
  "$BASH" "$script" "$@" > "$here/said" 2>&1 || status=$?
}

said=$here/said

run side
[[ $status == 1 ]] || fail "red-here exited $status, not 1, on a change with a line no test reads"
grep -qE '^missed  pick/src/lib.rs:[0-9]+:[0-9]+: .*unread' "$said" ||
  fail "red-here didn't name the unread function's mutants as missed"
grep -qE '^missed  ws/inner/src/lib.rs:[0-9]+:[0-9]+: .*inner_unread' "$said" ||
  fail "red-here didn't name the workspace member's unread mutants as missed"
if grep -qE '^missed .*double' "$said"; then
  fail "red-here named the pinned function's mutant as missed"
fi
if grep -qE '\bold\b|\bkept\b' "$said"; then
  fail "red-here mutated a line the change didn't touch"
fi
if grep -qE 'replace main' "$said"; then fail "red-here tried a binary's main"; fi
grep -qE '^pick: [1-9][0-9]* caught, [1-9][0-9]* missed, 0 timed out' "$said" ||
  fail "red-here didn't count what it caught and missed in the crate"
twice=$(grep -c 'replace inner_unread -> bool with true' "$said" || true)
[[ $twice == 1 ]] || fail "red-here named a workspace member's mutant $twice times, not once"
grep -qxF "not mutated  loose.rs: no crate holds it" "$said" ||
  fail "red-here didn't name the .rs file no crate holds"
left=$(git status --porcelain --untracked-files=normal)
[[ -z $left ]] || fail "red-here left the checkout changed: $left"

run side pick nowhere
[[ $status == 64 ]] || fail "red-here exited $status, not 64, naming a crate that isn't one"
grep -qF "finds no Cargo.toml in nowhere" "$said" ||
  fail "red-here didn't say which crate isn't one"
if grep -qE '^pick:' "$said"; then
  fail "red-here mutated a crate before finding the next isn't one"
fi

printf '%s\n' '// unsaved' >> pick/src/lib.rs
run side
[[ $status == 66 ]] || fail "red-here exited $status, not 66, in a checkout with changes"
grep -qF "this one has changes" "$said" || fail "red-here didn't say why it refused the checkout"
git checkout -q -- pick/src/lib.rs

# git's own config hiding untracked files hides them from red-here too.
git config status.showUntrackedFiles no
touch pick/src/stray.rs
run side
[[ $status == 66 ]] || fail "red-here exited $status, not 66, beside a file no commit holds"
rm pick/src/stray.rs

RED_HERE_OUT=$PWD/inside run side
[[ $status == 64 ]] || fail "red-here exited $status, not 64, keeping results in the checkout"
grep -qF "outside the checkout it mutates" "$said" ||
  fail "red-here didn't say its results folder is in the checkout"
rmdir inside

mkdir -p ../far/src
printf '%s\n' '[package]' 'name = "far"' 'version = "0.1.0"' 'edition = "2021"' > ../far/Cargo.toml
run side ../far
[[ $status == 64 ]] || fail "red-here exited $status, not 64, naming a crate outside the checkout"
grep -qF "and ../far isn't" "$said" || fail "red-here didn't say the crate is outside the checkout"

run HEAD
[[ $status == 64 ]] || fail "red-here exited $status, not 64, judged against a commit holding HEAD"
grep -qF "no change to judge" "$said" || fail "red-here didn't say there's no change to judge"

run
[[ $status == 64 ]] || fail "red-here exited $status, not 64, named no commit"
run no-such-commit
[[ $status == 64 ]] || fail "red-here exited $status, not 64, named an unknown commit"
grep -qF "can't find the commit no-such-commit" "$said" ||
  fail "red-here didn't say the commit is unknown"

cat >> pick/src/lib.rs << 'EOF'

pub fn triple(a: u32) -> u32 {
    a * 3
}

#[cfg(test)]
mod red {
    #[test]
    fn fails() {
        assert_eq!(super::double(1), 3, "one doubled wasn't three");
    }
}
EOF
git commit -qam 'a test that fails'
run HEAD~1
[[ $status == 69 ]] || fail "red-here exited $status, not 69, where the crate's tests fail"
grep -qF "exited 4 in pick, so nothing was judged" "$said" ||
  fail "red-here didn't say a crate whose tests fail judged nothing"
git reset -q --hard HEAD~1

printf '%s\n' 'kept' > pick/stamp.txt
cat >> pick/src/lib.rs << 'EOF'

pub fn triple(a: u32) -> u32 {
    a * 3
}

#[cfg(test)]
mod stamps {
    #[test]
    fn stamps() {
        let stamp = concat!(env!("CARGO_MANIFEST_DIR"), "/stamp.txt");
        std::fs::write(stamp, "run").expect("the stamp can be written");
        assert_eq!(super::double(2), 4, "two doubled wasn't four");
    }
}
EOF
git add -A
git commit -qm 'a test that writes a tracked file'
run HEAD~1
[[ $status == 70 ]] || fail "red-here exited $status, not 70, when a crate's tests changed a file"
grep -qF "left the checkout changed" "$said" ||
  fail "red-here didn't say the checkout was left changed"
git reset -q --hard HEAD~1

printf '%s\n' '// a note, which nothing can mutate' >> pick/src/lib.rs
git commit -qam 'a note'
run HEAD~1
[[ $status == 0 ]] || fail "red-here exited $status, not 0, on a change with no mutant"
grep -qxF "pick: no mutant on the lines the change touches" "$said" ||
  fail "red-here didn't say the crate has no mutant on the change's lines"

printf '%s\n' 'notes' > notes.txt
git add notes.txt
git commit -qm notes
run HEAD~1
[[ $status == 0 ]] || fail "red-here exited $status, not 0, on a change with no Rust"
grep -qxF "red-here: the change touches no Rust crate, so nothing was mutated" "$said" ||
  fail "red-here didn't say a change with no Rust has nothing to mutate"
