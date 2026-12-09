//! Whether this merge-net is the one origin's main builds, asked by
//! `ready` before anything but whether main holds the head already,
//! which git says and no rule. A writer lands its own change by what
//! `ready` says on its own machine, and `ready` holds a head to main's
//! rules only as far as the program asked knows them: on 4 December a
//! merge-net from before the rule that a change to the desktop's shell
//! runs its pace test answered `needs` with no, and nothing but the
//! machine's keeper knew the program was old. So the program knows what
//! it was built from (`build.rs` names each source file as git does),
//! and one main holds otherwise says which files, and has main's own built
//! and asked in its place (`handed.rs`), refusing where that can't be done.
//!
//! Only this crate's own files are held: the rules, the lists and what
//! `ready` refuses live here. The crates it reads (the terminal kit, the
//! quarantine list's reader, which crates read which) aren't, so one of
//! them moving on main sends no writer to build again, and what it changed
//! of an answer isn't held either.
//!
//! git is asked with `--full-tree`: the first round over this found that
//! `ls-tree` otherwise lists from the folder it is asked in, so `ready`
//! asked from a subfolder read main as holding no merge-net and let any
//! program speak.

use std::collections::BTreeMap;

use crate::git;
use crate::state::short;

/// What this program was built from, as `build.rs` wrote it: a line for
/// each file, `NAME PATH`, or nothing where git couldn't name them.
const BUILT_FROM: &str = include_str!(concat!(env!("OUT_DIR"), "/built-from.txt"));

/// The crate's folder in the repository.
pub(super) const FOLDER: &str = "tools/merge-net/";

/// The files beside `src` the program is built from, as `build.rs` names
/// them too.
const BESIDE: [&str; 6] = [
    "Cargo.lock",
    "Cargo.toml",
    "at-the-merge.txt",
    "build.rs",
    "lock-after.txt",
    "must-run.txt",
];

/// Whether `path`, from the crate's folder, is a file the program is
/// built from.
fn counts(path: &str) -> bool {
    path.starts_with("src/") || BESIDE.contains(&path)
}

/// The name git gives what this program was built from, which each
/// `needs` line keeps so `ready` hears only an answer this program gave,
/// or nothing where the build or git names none.
pub fn program() -> Option<String> {
    (!BUILT_FROM.is_empty())
        .then(|| crate::rules::heard::named_by_git(BUILT_FROM))
        .flatten()
}

/// The files main holds otherwise than the program was `built` from, by
/// `mains`, what `git ls-tree -r -z --full-tree` says of the crate's
/// folder on main: those whose contents differ, those main no longer
/// holds and those it has gained, sorted.
pub fn moved(built: &str, mains: &str) -> Vec<String> {
    let built: BTreeMap<&str, &str> = built
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, path)| (path, name))
        .collect();
    let mains: BTreeMap<&str, &str> = mains
        .split('\0')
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

/// The system nix names this machine by. It is said here rather than
/// read by nix from the machine, which takes an evaluation that isn't
/// pure, one main's flake could read the asker's files in.
pub(super) fn system() -> String {
    use std::env::consts::{ARCH, OS};
    let os = if OS == "macos" { "darwin" } else { OS };
    format!("{ARCH}-{os}")
}

/// The system every merge's checks are built for, and so the one on
/// which main's merge-net has run its tests before any ask.
const GATED: &str = "x86_64-linux";

/// What nix evaluates to the merge-net `main` holds, from the
/// repository at `root`, for `system`. For the system merges are gated
/// on it is built without its tests, which ran where the merge that put
/// it on main was gated: on 9 December they were 52 of the 73 seconds
/// the build took where the store held none of it, which each writer's
/// first ask after each merge of this crate waited out. For any other,
/// a Mac among them, the tests run as it builds, no gate having run
/// them there.
pub(super) fn expression(root: &str, main: &str, system: &str) -> String {
    let package = format!(
        "f.inputs.nixpkgs.legacyPackages.{system}.callPackage \
         (f.outPath + \"/{FOLDER}package.nix\") {{ }}"
    );
    let built = if system == GATED {
        format!("({package}).overrideAttrs (_: {{ doCheck = false; }})")
    } else {
        package
    };
    format!("let f = builtins.getFlake \"git+file://{root}?rev={main}\"; in {built}")
}

/// Whether the path `root` holds what nix would read as its own
/// language, written into an expression: a quote, a backslash, a
/// dollar or a line's end.
pub(super) fn unwritable(root: &str) -> bool {
    root.contains(['"', '\\', '$', '\n'])
}

/// How a writer gets the merge-net `main` builds without moving its
/// tree, given the repository's `root`: the build `handed.rs` makes
/// itself where it can, for `system`. A root nix or a shell would read
/// as its own is given no command to paste.
fn step(root: &str, main: &str, system: &str) -> String {
    if unwritable(root) || root.contains('\'') {
        return "no command to build main's is printed, as this checkout's path holds a quote, \
                backslash, dollar or line's end"
            .to_owned();
    }
    format!(
        "build main's with nix build --expr '{}' and ask again with its \
         result/bin/merge-net, asking merge-net needs with it first",
        expression(root, main, system)
    )
}

/// Why a program `built` from these files doesn't speak for the main
/// `mains` lists, or nothing when it does, with the `step` that ends it.
pub fn older(built: &str, mains: &str, main: &str, step: &str) -> Option<String> {
    if built.is_empty() {
        return Some(format!(
            "this merge-net was built where git couldn't name its source, so it can't say it \
             is the one origin's main ({}) builds; {step}",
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
         otherwise, and an older merge-net answers by rules main has left; {step}",
        short(main)
    ))
}

/// [`older`], of a program `built` from these files against the main at
/// `main`, asking `git` from whatever folder it runs in. A main holding
/// no merge-net is another repository's, which no program is older
/// than; one that holds it and lists nothing of it refuses, since only
/// a listing gone wrong reads so.
fn older_by(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    built: &str,
    main: &str,
) -> Option<String> {
    let folder = FOLDER.trim_end_matches('/');
    if git(&["cat-file", "-e", &format!("{main}:{folder}")]).is_err() {
        return None;
    }
    let root = git(&["rev-parse", "--show-toplevel"]).unwrap_or_else(|_| "REPOSITORY".to_owned());
    let step = step(&root, main, &system());
    let listed = git(&["ls-tree", "-r", "-z", "--full-tree", main, "--", folder]);
    match listed {
        Ok(mains) if mains.split('\0').any(|line| line.contains('\t')) => {
            older(built, &mains, main, &step)
        }
        Ok(_) | Err(_) => Some(format!(
            "git listed nothing of the merge-net origin's main ({}) holds, so this one can't \
             be held to it; ask again from the repository, or {step}",
            short(main)
        )),
    }
}

/// [`older_by`], of this program, asking git where `ready` was asked.
pub fn older_than(main: &str) -> Option<String> {
    older_by(&git, BUILT_FROM, main)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `git ls-tree -r -z` says of a file in the crate's folder.
    fn held(name: &str, path: &str) -> String {
        format!("100644 blob {name}\t{FOLDER}{path}\0")
    }

    const STEP: &str = "build main's and ask again";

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
            older(built, &mains, "main", STEP),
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
        let said = older(built, &mains, "0123456789abcdef", STEP).expect("an older program spoke");
        assert!(
            said.contains("tools/merge-net/must-run.txt and 2 more")
                && said.contains("0123456789ab")
                && said.contains(STEP),
            "the refusal doesn't name the file, the count, main and the step: {said}"
        );
    }

    #[test]
    fn a_program_that_names_no_source_is_refused() {
        let mains = held("aa", "src/main.rs");
        let said = older("", &mains, "main", STEP).expect("a program naming no source spoke");
        assert!(
            said.contains("couldn't name its source") && said.contains(STEP),
            "the refusal doesn't say the build named nothing, or the step: {said}"
        );
    }

    // A round over this found the tests ran in no gate on a Mac, so
    // the build at the ask is the one run of them there.
    #[test]
    fn mains_is_built_without_its_tests_only_where_merges_are_gated() {
        let package = "f.inputs.nixpkgs.legacyPackages.SYSTEM.callPackage \
                       (f.outPath + \"/tools/merge-net/package.nix\") { }";
        let from = "let f = builtins.getFlake \"git+file:///repo?rev=abc\"; in ";
        for (system, tested) in [
            ("x86_64-linux", false),
            ("aarch64-linux", true),
            ("aarch64-darwin", true),
            ("x86_64-darwin", true),
        ] {
            let package = package.replace("SYSTEM", system);
            let wanted = if tested {
                format!("{from}{package}")
            } else {
                format!("{from}({package}).overrideAttrs (_: {{ doCheck = false; }})")
            };
            assert_eq!(
                expression("/repo", "abc", system),
                wanted,
                "for {system}, nix isn't given main's package with its tests as wanted"
            );
        }
        let said = step("/repo", "abc", GATED);
        assert!(
            said.contains(&expression("/repo", "abc", GATED)),
            "the step printed isn't the build the hand-over makes: {said}"
        );
    }

    #[test]
    fn the_step_builds_mains_package_from_the_repository_as_it_is() {
        let said = step("/repo", "0123456789abcdef", "a-system");
        for part in [
            "git+file:///repo?rev=0123456789abcdef",
            "/tools/merge-net/package.nix",
            "result/bin/merge-net",
            "merge-net needs",
            "legacyPackages.a-system.callPackage",
        ] {
            assert!(said.contains(part), "the step lacks {part:?}: {said}");
        }
        assert!(
            !said.contains("--impure"),
            "the step builds impurely, where main's flake could read the asker's files: {said}"
        );
        for root in ["/re'po", "/re\"po", "/re$po", "/re\\po", "/re\npo"] {
            let said = step(root, "0123456789abcdef", "a-system");
            assert!(
                !said.contains("nix build") && !said.contains(root),
                "a path a shell or nix reads as its own is in a command to paste: {said}"
            );
        }
    }

    /// A repository whose main holds a merge-net of one source file,
    /// with the name git gives that file.
    fn repository(name: &str) -> (std::path::PathBuf, String) {
        let repo = std::env::temp_dir().join(format!("merge-net-{name}-{}", std::process::id()));
        let source = repo.join(FOLDER).join("src");
        std::fs::create_dir_all(&source).unwrap();
        crate::tests::git_in(&repo, &["init", "-q", "-b", "main"]);
        std::fs::write(source.join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(repo.join("w"), "w\n").unwrap();
        crate::tests::git_in(&repo, &["add", "."]);
        crate::tests::git_in(&repo, &["commit", "-qm", "w"]);
        let named = crate::tests::git_in(&repo, &["rev-parse", "main:tools/merge-net/src/main.rs"]);
        (repo, named)
    }

    // Round 1 of #8124: asked from a subfolder, the listing came back
    // empty and any program spoke.
    #[test]
    fn an_older_program_is_refused_from_any_folder_of_the_repository() {
        let (repo, named) = repository("built-folders");
        let current = format!("{named} src/main.rs\n");
        // As git names the folder, which may be reached by a link.
        let root = crate::tests::git_in(&repo, &["rev-parse", "--show-toplevel"]);
        for folder in ["", "tools", "tools/merge-net/src"] {
            let at = repo.join(folder);
            let git = |arguments: &[&str]| crate::git_at(&at, arguments);
            let said = older_by(&git, "00 src/main.rs\n", "main")
                .unwrap_or_else(|| panic!("an older program spoke, asked from {folder:?}"));
            assert!(
                said.contains("tools/merge-net/src/main.rs")
                    && said.contains(&format!("git+file://{root}?rev=main")),
                "asked from {folder:?}, the refusal lacks the file or the step: {said}"
            );
            assert_eq!(
                older_by(&git, &current, "main"),
                None,
                "asked from {folder:?}, the program main builds was refused"
            );
        }
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn another_repository_refuses_no_program_and_an_empty_listing_refuses_any() {
        let (repo, _) = repository("built-other");
        crate::tests::git_in(&repo, &["rm", "-rq", "tools"]);
        crate::tests::git_in(&repo, &["commit", "-qm", "no merge-net"]);
        let git = |arguments: &[&str]| crate::git_at(&repo, arguments);
        assert_eq!(
            older_by(&git, "", "main"),
            None,
            "a repository holding no merge-net refused the one asked"
        );
        // A git that finds the folder on main and then lists nothing.
        let lists_nothing = |arguments: &[&str]| match arguments[0] {
            "ls-tree" => Ok(String::new()),
            _ => crate::git_at(&repo, &["rev-parse", "--show-toplevel"]),
        };
        let said = older_by(&lists_nothing, "aa src/main.rs\n", "main")
            .expect("a main whose merge-net listed empty let a program speak");
        assert!(
            said.contains("listed nothing"),
            "the refusal doesn't say the listing was empty: {said}"
        );
        // And one whose listing fails outright.
        let fails = |arguments: &[&str]| match arguments[0] {
            "ls-tree" => Err("git: not a tree".to_owned()),
            _ => crate::git_at(&repo, &["rev-parse", "--show-toplevel"]),
        };
        let said = older_by(&fails, "aa src/main.rs\n", "main")
            .expect("a main whose merge-net git couldn't list let a program speak");
        assert!(
            said.contains("listed nothing"),
            "the refusal doesn't say the listing failed: {said}"
        );
        std::fs::remove_dir_all(&repo).unwrap();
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
