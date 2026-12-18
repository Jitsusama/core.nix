# shellcheck shell=bash
# red-here's test, over a stand-in crate and a workspace member. Judged
# against a branch that moved an old line after the change was cut, it
# names each mutant of a function no test reads as missed, the member's
# once though its workspace's Cargo.toml changed too, a moved file's as
# new, and one inside a binary's main, but none of the pinned function's;
# names a .rs file no crate holds, at the top or in a workspace with no
# package; reads no mutants.toml; leaves both binaries' mains whole out,
# never mutates a line the change didn't touch, and leaves the checkout
# as it was. It refuses a checkout with changes or a stray file, git's
# config hiding it or not; a missing or unknown commit, or one holding
# HEAD; a results folder inside the checkout; and a crate with no
# Cargo.toml or outside the checkout, before mutating any. It says a
# crate whose tests fail before any mutant judged nothing, one with no
# mutant on its lines so though an earlier run's lists are kept in its
# folder, and one whose mutant timed out by exiting 3; stops, keeping
# its results and the checkout as it was, when a crate's tests change a
# file, before the next crate; and passes a change with no Rust. A file
# no commit holds that the commit's list names is made in the clone
# alone, by a stand-in nix asked there, for the crate's tests to read,
# and one the commit holds is left its own; the tests' temporary folder
# is a short one, gone after, under a caller's too long for a socket;
# and a file nix can't make ends the run before any crate is judged.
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
unset XDG_CACHE_HOME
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
printf '%s\n' 'pub mod far;' 'pub fn kept(a: u32) -> u32 {' '    a + 1' '}' > ws/inner/src/lib.rs
# A file the change moves, whose lines are judged as the change's.
printf '%s\n' 'pub fn far_unread(a: u32) -> bool {' '    a > 7' '}' > ws/inner/src/far.rs
# A mutants config that would leave out every changed line, were it read.
mkdir -p pick/.cargo
printf '%s\n' 'exclude_globs = ["src/lib.rs"]' > pick/.cargo/mutants.toml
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

pub fn main(a: u32) -> u32 {
    a + 4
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
printf '%s\n' 'fn main() -> Result<(), String> {' '    if std::env::args().count() > 3 {' \
  '        return Err("too many".to_string());' '    }' '    Ok(())' '}' > pick/src/bin/other.rs
git mv ws/inner/src/far.rs ws/inner/src/near.rs
printf '%s\n' 'pub mod near;' 'pub fn kept(a: u32) -> u32 {' '    a + 1' '}' '' \
  'pub fn inner_unread(a: u32) -> bool {' '    a > 5' '}' > ws/inner/src/lib.rs
printf '%s\n' '# the change was here' >> ws/Cargo.toml
printf '%s\n' 'fn main() {}' > loose.rs
printf '%s\n' 'fn main() {}' > ws/stray.rs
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
if grep -qE 'src/(main\.rs|bin/).*: replace main' "$said"; then
  fail "red-here tried a binary's main whole"
fi
grep -qE '^missed  pick/src/lib.rs:[0-9]+:[0-9]+: replace main -> u32 with' "$said" ||
  fail "red-here left out a library function named main"
# Listed by a glob, since a check's bash has no compgen: asked that,
# this found nothing whatever red-here left.
shopt -s nullglob
clones=("$HOME"/.cache/red-here/run.*)
shopt -u nullglob
((${#clones[@]} == 0)) || fail "red-here left its clone behind: ${clones[*]}"
grep -qE '^missed  pick/src/bin/other\.rs:[0-9]+:[0-9]+: replace > with .* in main$' "$said" ||
  fail "red-here left out a mutant inside a binary's main"
far=$(grep -c '^missed  ws/inner/src/near.rs:[0-9]*:[0-9]*: replace far_unread -> bool with true' \
  "$said" || true)
[[ $far == 1 ]] || fail "red-here named a moved file's mutant $far times, not once"
grep -qE '^pick: [1-9][0-9]* caught, [1-9][0-9]* missed, 0 timed out' "$said" ||
  fail "red-here didn't count what it caught and missed in the crate"
twice=$(grep -c 'replace inner_unread -> bool with true' "$said" || true)
[[ $twice == 1 ]] || fail "red-here named a workspace member's mutant $twice times, not once"
grep -qxF "not mutated  loose.rs: no crate holds it" "$said" ||
  fail "red-here didn't name the .rs file no crate holds"
grep -qxF "not mutated  ws/stray.rs: no crate holds it" "$said" ||
  fail "red-here didn't name the .rs file in a workspace with no package"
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
grep -qF "this checkout has changes" "$said" ||
  fail "red-here didn't say why it refused the checkout"
git checkout -q -- pick/src/lib.rs

# git's own config hiding untracked files hides them from red-here too.
git config status.showUntrackedFiles no
touch pick/src/stray.rs
run side
[[ $status == 66 ]] || fail "red-here exited $status, not 66, beside a file no commit holds"
grep -qF "pick/src/stray.rs" "$said" || fail "red-here didn't name the file no commit holds"
rm pick/src/stray.rs

RED_HERE_OUT=$PWD/inside run side
[[ $status == 64 ]] || fail "red-here exited $status, not 64, keeping results in the checkout"
grep -qF "outside the checkout it judges" "$said" ||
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

# A commit after HEAD holds it too, though it isn't HEAD.
git branch -q ahead
git checkout -q ahead
git commit -q --allow-empty -m ahead
git checkout -q -
run ahead
[[ $status == 64 ]] || fail "red-here exited $status, not 64, judged against a commit after HEAD"
grep -qF "no change to judge" "$said" ||
  fail "red-here didn't say a commit after HEAD leaves no change to judge"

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
run HEAD~1 pick ws/inner
[[ $status == 70 ]] || fail "red-here exited $status, not 70, when a crate's tests changed a file"
grep -qF "the run in pick changed tracked files in its clone" "$said" ||
  fail "red-here didn't stop at the crate whose tests changed a file, before the next"
kept=$(sed -n 's/^  what the run said and found is kept in //p' "$said")
[[ -n $kept && -s $kept/said ]] || fail "red-here didn't keep what the stopped run said"
# Its lists, kept for the case of a later run over the same folder.
mkdir -p "$here/kept"
cp -R "$kept" "$here/kept/pick"
if grep -qE '^ws/inner:' "$said"; then
  fail "red-here judged the next crate after a crate's tests changed a file"
fi
stamp=$(< pick/stamp.txt)
[[ $stamp == kept ]] || fail "red-here's run changed the checkout's own file, to $stamp"
git reset -q --hard HEAD~1

cat >> pick/src/lib.rs << 'EOF'

pub fn count_to(n: u32) -> u32 {
    let mut i = 0;
    while i < n {
        i += 1;
    }
    i
}

#[cfg(test)]
mod counts {
    #[test]
    fn counts_to_three() {
        assert_eq!(super::count_to(3), 3, "counting to three didn't end at three");
    }
}
EOF
git commit -qam 'a loop'
export CARGO_MUTANTS_MINIMUM_TEST_TIMEOUT=10
run HEAD~1
unset CARGO_MUTANTS_MINIMUM_TEST_TIMEOUT
[[ $status == 3 ]] || fail "red-here exited $status, not 3, where a mutant timed out"
grep -qE '^timed out  pick/src/lib.rs:[0-9]+:[0-9]+: .*count_to' "$said" ||
  fail "red-here didn't name the mutant that timed out"
git reset -q --hard HEAD~1

# The stopped run's lists are still kept, and aren't this run's.
printf '%s\n' '// a note, which nothing can mutate' >> pick/src/lib.rs
git commit -qam 'a note'
RED_HERE_OUT=$here/kept run HEAD~1
[[ $status == 0 ]] || fail "red-here exited $status, not 0, on a change with no mutant"
grep -qxF "pick: no mutant on the lines the change touches" "$said" ||
  fail "red-here didn't say the crate has no mutant on the change's lines"

# A stand-in nix, which makes the words only where it's asked from a tree
# holding what they're made of, as the clone does, and says where that was.
mkdir -p "$here/bin"
printf '%s\n' 'made of words' > "$here/words.json"
cat > "$here/bin/nix" << EOF
#!$BASH
printf '%s\n' "\$PWD" > "$here/asked"
if [[ "\$*" == 'eval --impure --raw --expr (import ./words.nix).file' && -e words.nix ]]; then
  printf '%s' "$here/words.json"
else
  printf '%s\n' "error: the stand-in nix can't evaluate \$*" >&2
  exit 1
fi
EOF
chmod +x "$here/bin/nix"

# The crate's tests read a file no commit holds, which the commit's list
# says how to make, and bind a socket in their temporary folder, under a
# caller's whose own path is past what a socket's may be. The list names
# a file the commit holds too, which nix is never asked for.
mkdir -p tools/red-here
printf '%s\n' '{ file = ./words.json; }' > words.nix
printf '%s\n' '# What red-here makes in its clone.' '' \
  'made/words.json (import ./words.nix).file' \
  'pick/Cargo.toml (import ./never.nix).file' > tools/red-here/made.txt
cat >> pick/src/lib.rs << 'EOF'

pub fn worded() -> &'static str {
    include_str!("../../made/words.json").trim()
}

#[cfg(test)]
mod made {
    #[test]
    fn reads_the_words_and_listens() {
        assert_eq!(super::worded(), "made of words", "the words weren't the made ones");
        let folder = std::env::temp_dir();
        if let Some(notes) = std::env::var_os("RED_HERE_TEST_NOTES") {
            std::fs::write(notes, folder.display().to_string()).expect("the folder is noted");
        }
        let socket = folder.join(format!("stand-in-{}.sock", std::process::id()));
        std::os::unix::net::UnixListener::bind(&socket).expect("the stand-in listens");
        let _ = std::fs::remove_file(socket);
    }
}
EOF
git add -A
git commit -qm 'words no commit holds, and a socket'
long=$here/$(printf 'a-long-folder-%.0s' 1 2 3 4 5 6 7 8 9)
mkdir -p "$long"
RED_HERE_TEST_NOTES=$here/noted TMPDIR=$long PATH=$here/bin:$PATH run HEAD~1
[[ $status == 0 ]] ||
  fail "red-here exited $status, not 0, where the tests read a made file and bind a socket"
grep -qE '^pick: [1-9][0-9]* caught, 0 missed' "$said" ||
  fail "red-here didn't judge the crate whose tests read a file it makes"
asked=$(< "$here/asked")
[[ $asked == "$HOME"/.cache/red-here/run.*/tree ]] ||
  fail "red-here asked nix for the file in $asked, not at the top of its clone"
[[ ! -e made ]] || fail "red-here made the file in the checkout, not in its clone alone"
left=$(git status --porcelain --untracked-files=normal)
[[ -z $left ]] || fail "red-here left the checkout changed after making a file: $left"
noted=$(< "$here/noted")
[[ $noted != "$long"* ]] ||
  fail "red-here's tests kept the caller's temporary folder, too long for a socket"
[[ ! -e $noted ]] || fail "red-here left its tests' temporary folder behind: $noted"

# A file nix can't make ends the run, before the crate's own hour.
printf '%s\n' 'made/other.json (import ./other.nix).file' >> tools/red-here/made.txt
git commit -qam 'a file nix cannot make'
PATH=$here/bin:$PATH run HEAD~2
[[ $status == 69 ]] || fail "red-here exited $status, not 69, where nix can't make a file"
grep -qF "can't make made/other.json" "$said" ||
  fail "red-here didn't name the file it couldn't make"
grep -qF "the stand-in nix can't evaluate" "$said" ||
  fail "red-here didn't say why nix couldn't make the file"
if grep -qE '^pick:' "$said"; then
  fail "red-here judged a crate without a file its commit's list names"
fi
git reset -q --hard HEAD~1

printf '%s\n' 'notes' > notes.txt
git add notes.txt
git commit -qm notes
run HEAD~1
[[ $status == 0 ]] || fail "red-here exited $status, not 0, on a change with no Rust"
grep -qxF "red-here: the change touches no Rust crate, so nothing was mutated" "$said" ||
  fail "red-here didn't say a change with no Rust has nothing to mutate"
