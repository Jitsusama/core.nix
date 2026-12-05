//! Whether this merge-net is the one origin's main builds, asked by
//! `ready` before anything else. A lane lands its own change by what
//! `ready` says on its own machine, and `ready` holds a head to main's
//! rules only as far as the program asked knows them: on 4 December a
//! merge-net from before the rule that a change to the desktop's shell
//! runs its pace test answered `needs` with no, and nothing but the
//! machine's keeper knew the program was old. So the program knows what
//! it was built from (`build.rs` names each source file as git does),
//! and one main holds otherwise says which files and refuses.
//!
//! Only this crate's own files are held: the rules, the lists and what
//! `ready` refuses live here. A crate it reads (the terminal kit, the
//! quarantine list's reader) moving on main moves no rule, so it sends no
//! lane to build again.

use std::collections::BTreeMap;

use crate::git;
use crate::state::short;

/// What this program was built from, as `build.rs` wrote it: a line for
/// each file, `NAME PATH`, or nothing where git couldn't name them.
const BUILT_FROM: &str = include_str!(concat!(env!("OUT_DIR"), "/built-from.txt"));

/// The crate's folder in the repository.
const FOLDER: &str = "tools/merge-net/";

/// The files beside `src` the program is built from, as `build.rs` names
/// them too.
const BESIDE: [&str; 5] = [
    "Cargo.lock",
    "Cargo.toml",
    "build.rs",
    "lock-after.txt",
    "must-run.txt",
];

/// Whether `path`, from the crate's folder, is a file the program is
/// built from.
fn counts(path: &str) -> bool {
    path.starts_with("src/") || BESIDE.contains(&path)
}

/// The files main holds otherwise than the program was `built` from, by
/// `mains`, what `git ls-tree -r` says of the crate's folder on main:
/// those whose contents differ, those main no longer holds and those it
/// has gained, sorted.
pub fn moved(built: &str, mains: &str) -> Vec<String> {
    let built: BTreeMap<&str, &str> = built
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, path)| (path, name))
        .collect();
    let mains: BTreeMap<&str, &str> = mains
        .lines()
        .filter_map(|line| {
            let (said, path) = line.split_once('\t')?;
            let path = path.strip_prefix(FOLDER)?;
            let name = said.split(' ').nth(2)?;
            counts(path).then_some((path, name))
        })
        .collect();
    let mut moved: Vec<String> = built
        .iter()
        .filter(|(path, name)| mains.get(*path) != Some(*name))
        .map(|(path, _)| (*path).to_owned())
        .chain(
            mains
                .keys()
                .filter(|path| !built.contains_key(*path))
                .map(|path| (*path).to_owned()),
        )
        .collect();
    moved.sort();
    moved
}

/// Why a program `built` from these files doesn't speak for the main
/// `mains` lists, or nothing when it does. A main holding no merge-net
/// is another repository's, which no program is older than.
pub fn older(built: &str, mains: &str, main: &str) -> Option<String> {
    if mains.is_empty() {
        return None;
    }
    if built.is_empty() {
        return Some(format!(
            "this merge-net was built where git couldn't name its source, so it can't say it \
             is the one origin's main ({}) builds; build merge-net from main by its package \
             and ask again with that one",
            short(main)
        ));
    }
    let moved = moved(built, mains);
    let (first, rest) = moved.split_first()?;
    let others = match rest.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Some(format!(
        "this merge-net isn't the one origin's main ({}) builds: main holds {FOLDER}{first}{others} \
         otherwise, and an older merge-net answers by rules main has left; build merge-net \
         from main and ask again with that one",
        short(main)
    ))
}

/// [`older`], of this program against the main at `main`, asking git.
/// A main git can't list says nothing here: `ready` has just fetched it,
/// and what else fails with it says so.
pub fn older_than(main: &str) -> Option<String> {
    let mains = git(&["ls-tree", "-r", main, "--", FOLDER.trim_end_matches('/')]).ok()?;
    older(BUILT_FROM, &mains, main)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `git ls-tree -r` says of a file in the crate's folder.
    fn held(name: &str, path: &str) -> String {
        format!("100644 blob {name}\t{FOLDER}{path}\n")
    }

    #[test]
    fn a_program_built_from_mains_files_speaks() {
        let built = "aa src/main.rs\nbb must-run.txt\n";
        let mains = [
            held("aa", "src/main.rs"),
            held("bb", "must-run.txt"),
            // Neither is built into the program.
            held("cc", "package.nix"),
            held("dd", "tests/asked.rs"),
        ]
        .concat();
        assert_eq!(
            older(built, &mains, "main"),
            None,
            "a program built from what main holds was refused"
        );
    }

    #[test]
    fn each_file_main_holds_otherwise_is_named() {
        let built = "aa src/main.rs\nbb must-run.txt\ncc src/gone.rs\n";
        let mains = [
            held("aa", "src/main.rs"),
            held("b2", "must-run.txt"),
            held("ee", "src/new.rs"),
        ]
        .concat();
        assert_eq!(
            moved(built, &mains),
            ["must-run.txt", "src/gone.rs", "src/new.rs"],
            "a file main changed, dropped or gained wasn't named, or one it kept was"
        );
        let said = older(built, &mains, "0123456789abcdef").expect("an older program spoke");
        assert!(
            said.contains("tools/merge-net/must-run.txt and 2 more")
                && said.contains("0123456789ab")
                && said.contains("build merge-net from main"),
            "the refusal doesn't name the file, the count, main and the step: {said}"
        );
    }

    #[test]
    fn a_program_that_names_no_source_is_refused_and_another_repository_isnt() {
        let mains = held("aa", "src/main.rs");
        let said = older("", &mains, "main").expect("a program naming no source spoke");
        assert!(
            said.contains("couldn't name its source"),
            "the refusal doesn't say the build named nothing: {said}"
        );
        assert_eq!(
            older("", "", "main"),
            None,
            "a repository holding no merge-net refused the one asked"
        );
    }

    /// The listing is what git says of the files this test is built
    /// beside, so a build that names them otherwise than git does on main
    /// would refuse every head.
    #[test]
    fn the_build_names_each_file_as_git_does() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let listed: Vec<(&str, &str)> = BUILT_FROM
            .lines()
            .filter_map(|line| line.split_once(' '))
            .collect();
        for file in BESIDE
            .iter()
            .copied()
            .chain(["src/main.rs", "src/ready/built.rs"])
        {
            let named = crate::git_at(root, &["hash-object", "--no-filters", "--", file])
                .expect("git names a file of the crate");
            assert!(
                listed.contains(&(named.as_str(), file)),
                "{file} isn't listed as git names it, {named}: {BUILT_FROM}"
            );
        }
        assert!(
            listed.iter().all(|(_, path)| counts(path)),
            "the build lists a file ready doesn't hold main to: {BUILT_FROM}"
        );
    }
}
