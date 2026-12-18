//! The cases of the paths a yes stands by past a move of main: the
//! names alone, a page both moved, a path either took away, and
//! the word a yes that stood is kept under.

use std::fs;

use serde_json::json;

use super::super::tests::put;
use super::tests::{ONE, heard, met_as, moved, stands, stopped_as, told};
use super::*;
use crate::tests::{commit, git_in, scratch};

#[test]
fn a_head_may_stand_by_its_names_where_main_moved_none_of_them_nor_what_it_is_built_from() {
    let stands = stood;
    assert_eq!(
        [
            stands(&["a", "docs/b"], &["mycelium/c", "harness/d"]),
            // The crate's folder and its module's, beside the head's.
            stands(
                &["a", "mycelium/b"],
                &["mycelium/c", "modules/mycelium/d.nix"]
            ),
            // What met a head of the harness's is asked past names.
            stands(&["harness/a"], &["harness/scripts/merge-gate.sh"]),
            // A lock of another crate's, and one under no crate's head.
            stands(
                &["mycelium/b"],
                &["modules/mycelium/x/Cargo.lock", "tools/a/Cargo.lock"]
            ),
            stands(&["docs/b"], &["mycelium/Cargo.lock", "mycelium/Cargo.toml"]),
            // A folder named alike is no file under this program's.
            stands(
                &["mycelium-site/a", "tools/merge-net/b"],
                &["tools/merge-nets/c"]
            ),
        ],
        [true; 6],
        "a head under a main that moved none of its paths, nothing every check is \
         built from, no lock its crate is built from and no file of this program's \
         isn't read as one that may stand by its names"
    );
    assert_eq!(
        [
            stands(&["a", "mycelium/b"], &["c", "mycelium/b"]),
            stands(&["mycelium/b"], &["mycelium/Cargo.lock"]),
            stands(&["mycelium/b"], &["mycelium/spec/Cargo.lock"]),
            stands(&["mycelium/b"], &["Cargo.lock"]),
            stands(&["a"], &["flake.nix"]),
            stands(&["a"], &["c", "flake.lock"]),
            // Council of 17 December, F60: each list has a row, so
            // none can leave the names a yes stops at unseen.
            stands(&["a"], &["c", "darwin-modules.nix"]),
            stands(&["a"], &["c", "home-modules.nix"]),
            stands(&["a"], &["c", "nixos-modules.nix"]),
            stands(&["a"], &["c", "lib-outputs.nix"]),
            stands(&["a"], &["c", "tools/merge-net/src/main.rs"]),
            stands(&[], &["b"]),
        ],
        [false; 12],
        "a head main moved a path of, a crate's head main moved a lock of its crate \
         under, a head under a main that moved the flake's file, its lock, a list of \
         modules or the `lib` outputs the flake reads or this \
         program, or a head of no file, is read as one that may stand by its names"
    );
}

// Ready's gate for the crate reads its scripts from main for every
// head of the crate's, so a yes left standing past a move of one
// would land a head judged by a script main has since replaced.
#[test]
fn a_crates_head_is_weighed_again_where_main_moved_what_its_gate_is_made_of() {
    let past = |head: &str, main: &str| stood(&[head], &[main]);
    let stands = |main: &str| past("mycelium/src/b.rs", main);
    assert_eq!(
        [
            stands("mycelium/scripts/merge-gate.sh"),
            stands("mycelium/nix/counts.sh"),
            stands("mycelium/nix/checks/a.nix"),
            stands("mycelium/Cargo.toml"),
        ],
        [false; 4],
        "a crate's head under a main that moved a script of its gate, a file of its \
         Nix or the crate's Cargo.toml is read as one that may stand by its names"
    );
    assert_eq!(
        [
            // The pages' two scripts, which the gate neither runs nor
            // reads, a folder named alike and another's Cargo.toml.
            stands("mycelium/scripts/protocol-pages.sh"),
            stands("mycelium/scripts/protocol-pages-test.sh"),
            stands("mycelium/scripts-kept/a.sh"),
            stands("mycelium/spec/Cargo.toml"),
            // Under a head that moves nothing of the crate's.
            past("docs/b.md", "mycelium/nix/counts.sh"),
            past("docs/b.md", "mycelium/Cargo.toml"),
        ],
        [true; 6],
        "a crate's head under a main that moved a script the gate isn't made of, or a \
         head of no file of the crate's under one that moved its gate, isn't read as \
         one that may stand by its names"
    );
}

// A note of the gate's folders is a page: the gate neither runs it
// nor is ruled by it, and reads it only of the tree it judges, as
// it reads the note of every folder of the crate's.
#[test]
fn a_crates_head_stands_past_a_note_of_its_gates_folders_and_not_past_a_script_beside_it() {
    let head = ["mycelium/src/b.rs"];
    let notes = [
        "mycelium/scripts/README.md",
        "mycelium/nix/README.md",
        "mycelium/nix/checks/README.md",
    ];
    assert_eq!(
        notes.map(|note| stood(&head, &[note])),
        [true; 3],
        "a crate's head under a main that moved only a note of its gate's folders isn't \
         read as one that may stand by its names"
    );
    assert_eq!(
        [
            stood(&head, &[notes[0], "mycelium/nix/counts.sh"]),
            stood(&head, &[notes[1], "mycelium/scripts/merge-gate.sh"]),
            // A page of another name there, and a file named alike.
            stood(&head, &["mycelium/nix/notes.md"]),
            stood(&head, &["mycelium/scripts/README.md.sh"]),
        ],
        [false; 4],
        "a crate's head under a main that moved a file of its gate beside a note, or a \
         file there that is no folder's note, is read as one that may stand by its names"
    );
}

// Council 000050, F1, F14 and F23: the lock's stop held for one
// crate of the tree's hundred and more, so a head of another stood
// past a main that replaced the lock it is built from.
#[test]
fn a_head_is_weighed_again_where_main_moved_what_a_file_of_its_own_is_built_from() {
    let past = |head: &str, main: &str| stood(&[head], &[main]);
    let deep = "modules/mycelium/x/src/deep/a.rs";
    assert_eq!(
        [
            past("modules/net/src/x.rs", "modules/net/Cargo.lock"),
            past("modules/net/src/x.rs", "modules/net/Cargo.toml"),
            past(deep, "modules/mycelium/x/Cargo.lock"),
            past("docs/b.md", "Cargo.lock"),
            past("docs/b.md", "Cargo.toml"),
        ],
        [false; 5],
        "a head under a main that moved a Cargo.toml or Cargo.lock in a folder above a \
         file of its own is read as one that may stand by its names"
    );
    assert_eq!(
        [
            // Another crate's, a folder named alike, a name that only
            // ends so, and a crate's below the head's file.
            past("modules/net/src/x.rs", "modules/daemon/Cargo.lock"),
            past("modules/network/x.rs", "modules/net/Cargo.toml"),
            past("modules/net/x.rs", "modules/net/NoCargo.lock"),
            past("modules/net/x.rs", "modules/net/deep/Cargo.toml"),
        ],
        [true; 4],
        "a head under a main that moved what no file of its own is built from isn't \
         read as one that may stand by its names"
    );
}

// The keeper's merge lets a yes stand past a page both moved; a
// rules file is held by a size's ceiling two heads can cross
// together, and the harness's suite reads and counts its pages.
#[test]
fn a_page_both_moved_stops_no_yes_by_its_name_and_a_rules_file_or_a_harness_page_does() {
    let both = |file: &str| stood(&[file, "c"], &[file]);
    assert_eq!(
        [
            both("docs/net.md"),
            both("README.md"),
            // By its name alone: its tree says it lies in a crate.
            both("mycelium/protocol/a.md"),
            pages_of_both(&["a.md".to_owned()], &["b".to_owned(), "a.md".to_owned()]) == ["a.md"],
        ],
        [true; 4],
        "a head under a main that moved a page of its own, and no other file of its \
         own, isn't read as one that may stand by its names, or the page isn't named"
    );
    assert_eq!(
        [
            both("AGENTS.md"),
            both("modules/a/AGENTS.md"),
            both("skills/x/SKILL.md"),
            both("harness/README.md"),
            both("docs/a.mdx"),
            both("docs/a.MD"),
            both("md"),
            both("c"),
            // Council 000054, F2, F9, F15 and F19: the glossary is
            // read as data by three checks, and the size's ceiling
            // is held over these names in either case.
            both("docs/glossary.md"),
            both("CLAUDE.md"),
            both("modules/a/AGENTS.override.md"),
            both("modules/a/agents.md"),
        ],
        [false; 12],
        "a head under a main that moved a rules file, a page of the harness's, a note \
         a check reads as data or a file that is no page, each the head's own, is \
         read as one that may stand"
    );
}

// Council 000054, F2, F15 and F20: a page in a crate is one its
// build compiles in or its suite reads and counts, so two heads
// that each pass alone can fail joined.
#[test]
fn a_page_both_moved_that_lies_in_a_crate_has_the_head_weighed_again() {
    // Council 000064, F5: a page outside any crate is shared too,
    // ahead of the one in a crate, so the stop names which it is.
    let shared = |name: &str, page: &str| {
        let files = ["modules/net/Cargo.toml", "docs/a.md", page];
        let (on_main, on_head) = (
            |repo: &Path| {
                above(repo, "docs/a.md");
                above(repo, page)
            },
            |repo: &Path| {
                below(repo, "docs/a.md");
                below(repo, page)
            },
        );
        crossed(name, &files, &on_main, &on_head)
    };
    let (inside, deep, beside) = (
        shared("apart-crate-page", "modules/net/good.md"),
        shared("apart-crate-deep", "modules/net/tests/a/calls.md"),
        shared("apart-crate-beside", "modules/network/good.md"),
    );
    let stopped = |page: &str| {
        let read = "which lies in a crate, whose build or suite may read it";
        let why = format!("both moved the page {page}, {read}");
        (true, (None, stopped_as(&why)))
    };
    assert_eq!(
        [inside, deep],
        [
            stopped("modules/net/good.md"),
            stopped("modules/net/tests/a/calls.md")
        ],
        "the case's two don't merge, a yes stood past a page both moved that lies \
         under a crate's Cargo.toml, or the head wasn't told which page"
    );
    let said = beside.1.0.unwrap_or_default();
    assert!(
        beside.0
            && said.contains("the pages docs/a.md and modules/network/good.md, and none of these"),
        "a page both moved in a folder named like a crate's had the head weighed \
         again: {said}"
    );
}

// Council 000054, F4 and F17: main's file would land built from a
// lock its checks never met, as the head's would the other way. A
// manifest the head moves is asked after apart (`manifests.rs`).
#[test]
fn a_head_that_moves_a_crates_lock_is_weighed_again_past_that_crates_files() {
    let past = |head: &str, main: &str| stood(&[head], &[main]);
    assert_eq!(
        [
            past("modules/net/Cargo.lock", "modules/net/src/y.rs"),
            past("modules/net/Cargo.lock", "modules/net/deep/a.rs"),
            past("Cargo.lock", "docs/b.md"),
            // Another crate's file, and one above the head's crate.
            past("modules/net/Cargo.lock", "modules/network/x.rs"),
            past("modules/net/deep/Cargo.lock", "modules/net/x.rs"),
        ],
        [false, false, false, true, true],
        "a head that moves a Cargo.lock isn't weighed again past a main that moved a \
         file under its folder, or is past one that moved another's"
    );
    let got = told("apart-builder", &["docs/b.md"], &["modules/net/Cargo.lock"]);
    let them = "it, a file under the folder of a Cargo.lock the head moves";
    assert_eq!(
        got,
        stands(ONE.0, them, ""),
        "the yes of a head that moves a crate's lock doesn't say main moved no file \
         under that lock's folder"
    );
}

/// Whether a head that moves `head` may stand past a main that moved
/// `main`, by their names alone.
fn stood(head: &[&str], main: &[&str]) -> bool {
    let names = |files: &[&str]| -> Vec<String> {
        let owned = files.iter().map(|file| (*file).to_owned());
        owned.collect()
    };
    stopped_by(&names(head), &names(main)).is_none()
}

/// What a file of [`crossed`]'s holds at its base, under its name.
const LINES: &str = "1\n2\n3\n4\n5\n6\n7\n8\n";

/// A [`Case`] in a repository whose main held `files`, each its
/// name above [`LINES`], and a list of judges that names itself:
/// `on_main` moves main, and `on_head` makes the head on a branch
/// cut before that, each giving its commit.
fn cut(
    name: &str,
    files: &[&str],
    on_main: &dyn Fn(&Path) -> String,
    on_head: &dyn Fn(&Path) -> String,
) -> Case {
    let repo = scratch(name);
    let list = "harness/scripts/judged-by-main.txt";
    let listed = put(&repo, list, "harness/scripts/*.txt\n");
    let at = files.iter().fold(listed, |_, file| {
        put(&repo, file, &format!("{file}\n{LINES}"))
    });
    git_in(&repo, &["branch", "topic"]);
    let is = on_main(&repo);
    git_in(&repo, &["checkout", "-q", "topic"]);
    let head = on_head(&repo);
    (repo, at, is, head)
}

/// Whether git merges the two, and what is heard, of the head and
/// the main's move of a [`cut`].
fn crossed(
    name: &str,
    files: &[&str],
    on_main: &dyn Fn(&Path) -> String,
    on_head: &dyn Fn(&Path) -> String,
) -> (bool, (Option<String>, Vec<String>)) {
    let (repo, at, is, head) = cut(name, files, on_main, on_head);
    let merges = crate::earlier::merged_tree(&repo, &is, &head).is_some();
    let got = heard(&Past::of_in(&repo, &head), &at, &is);
    let _ = fs::remove_dir_all(&repo);
    (merges, got)
}

/// `file` of [`crossed`]'s with a line of main's laid above it, and
/// with one of the head's below: the two merge with no conflict.
fn above(repo: &Path, file: &str) -> String {
    put(repo, file, &format!("main's\n{file}\n{LINES}"))
}

fn below(repo: &Path, file: &str) -> String {
    put(repo, file, &format!("{file}\n{LINES}the head's\n"))
}

#[test]
fn a_yes_that_stands_past_a_page_both_moved_names_the_page_and_what_reads_it_joined() {
    let one = crossed(
        "apart-page",
        &["docs/net.md"],
        &|repo| above(repo, "docs/net.md"),
        &|repo| {
            put(repo, "c", "the head's\n");
            below(repo, "docs/net.md")
        },
    );
    let two = crossed(
        "apart-pages",
        &["docs/a.md", "README.md"],
        &|repo| {
            above(repo, "docs/a.md");
            above(repo, "README.md")
        },
        &|repo| {
            below(repo, "docs/a.md");
            below(repo, "README.md")
        },
    );
    // Council 000054, F13: a head of pages alone, each moved by
    // main, is told main moved its files, not "only" some of them.
    let alone = crossed(
        "apart-page-alone",
        &["docs/b.md"],
        &|repo| above(repo, "docs/b.md"),
        &|repo| below(repo, "docs/b.md"),
    );
    let built = "a Cargo.toml or Cargo.lock in a folder above";
    let unmoved = "flake.nix, a list of modules or the `lib` outputs the flake reads, \
                   flake.lock, a file of merge-net's own. No file either moved names a \
                   path the other took away, \
                   and git merges the two with no conflict";
    let stands = "so the yes stands, said for AT, the main that was weighed; what the two \
                  make together";
    let said = |moved: &str, among: &str, joined: &str| {
        let line = format!(
            "origin's main moved from AT to IS while this was weighed. {moved}, {unmoved}, \
             {among} among them, {stands}, the joined {joined} in it, is the net's to \
             judge after the merge"
        );
        (true, (Some(line), vec![]))
    };
    let some = format!(
        "Of the 2 files the head moves it moved only the page docs/net.md, and it moved \
         none of these: {built} one of the head's files"
    );
    let both = format!(
        "It moved the 2 files the head moves, the pages README.md and docs/a.md, and none \
         of these: {built} one of them"
    );
    let whole = format!(
        "It moved the one file the head moves, the page docs/b.md, and none of these: \
         {built} it"
    );
    assert_eq!(
        [one, two, alone],
        [
            said(&some, "that page", "page"),
            said(&both, "those pages", "pages"),
            said(&whole, "that page", "page"),
        ],
        "a yes didn't stand past a page both moved that git merges, or its line doesn't \
         name each page main moved, say whether those are every file of the head's, and \
         say the net reads them joined after the merge"
    );
}

// Council 000054, F12 and F18: a yes stands past a page both moved
// on git's answer alone, so that answer is the plain merge's,
// whatever the head's own attributes say of how a page merges.
// Council 000058, F2: nor do the asker's default or its own list of
// attributes steer it, and under each the asker's own git joins the
// two, so the clash is this program's own word.
#[test]
fn a_page_both_moved_that_git_cant_join_has_the_head_weighed_again_whatever_its_attributes() {
    let page = "docs/net.md";
    let clash = |repo: &Path| put(repo, page, &format!("the head's\n{page}\n{LINES}"));
    let joined = |repo: &Path| {
        let head = clash(repo);
        git_in(repo, &["merge-tree", "--write-tree", "main", &head]);
        head
    };
    let by_tree = |repo: &Path| {
        put(repo, ".gitattributes", "*.md merge=union\n");
        joined(repo)
    };
    let by_default = |repo: &Path| {
        git_in(repo, &["config", "merge.default", "union"]);
        joined(repo)
    };
    let by_list = |repo: &Path| {
        let listed = repo.join(".git/listed");
        fs::write(&listed, "*.md merge=union\n").unwrap();
        let listed = listed.to_str().unwrap();
        git_in(repo, &["config", "core.attributesFile", listed]);
        joined(repo)
    };
    let on_main = |repo: &Path| above(repo, page);
    assert_eq!(
        [
            crossed("apart-page-clash", &[page], &on_main, &clash),
            crossed("apart-page-union", &[page], &on_main, &by_tree),
            crossed("apart-page-default", &[page], &on_main, &by_default),
            crossed("apart-page-listed", &[page], &on_main, &by_list),
        ],
        [(); 4].map(|()| (false, (None, stopped_as(CLASH)))),
        "a yes stood past a page the head and main both wrote the first line of, or \
         the head's attributes, the asker's default or its own list of them had git \
         join the two where the plain merge clashes"
    );
}

// On 9 November a script was renamed under a list that named it, by
// two changes that shared no path, and main broke (`ready/mod.rs`).
// Git merges such a pair with no conflict, whichever side took the
// path away.
#[test]
fn a_file_one_moved_that_names_a_path_the_other_took_away_has_the_head_weighed_again() {
    let takes = |repo: &Path| {
        git_in(repo, &["rm", "-q", "run.sh"]);
        commit(repo, "the script goes")
    };
    let names = |repo: &Path| put(repo, "list.txt", "run.sh\n");
    let files = ["run.sh", "list.txt"];
    // Council 000054, F23: the file that was read to find the stop
    // is the one the head is told.
    let naming = "list.txt, which one of the two moved, names a path the other took away \
                  or renamed";
    assert_eq!(
        [
            crossed("apart-gone-head", &files, &names, &takes),
            crossed("apart-gone-main", &files, &takes, &names),
        ],
        [(); 2].map(|()| (true, (None, stopped_as(naming)))),
        "the case's two don't merge, a yes stood though a file one side moved names \
         a path the other took away, which lands a name of nothing, or the head \
         wasn't told which file"
    );
    // Council 000054, F7: a path taken away that no moved file names
    // stops no yes.
    let plain = |repo: &Path| put(repo, "c", "the head's\n");
    let unnamed = crossed("apart-gone-unnamed", &files, &takes, &plain);
    assert!(
        unnamed.0 && unnamed.1.0.is_some() && unnamed.1.1.is_empty(),
        "a yes didn't stand past a main that took away a path no file the head moved \
         names: {unnamed:?}"
    );
}

// Council 000054, F7: a file git can't show is no empty file, so
// what it names is unread and said so. An ask's last weighing is
// told to ask again by the next line, and not that it is weighed
// again.
#[test]
fn a_move_git_cant_show_a_file_of_is_told_as_unread_and_not_as_weighed_again_at_an_asks_last() {
    // Main takes a path away, so each file the head moved is read
    // for its name.
    let on_main = |repo: &Path| {
        git_in(repo, &["rm", "-q", "old.sh"]);
        commit(repo, "main takes a script away")
    };
    let marked = |repo: &Path| put(repo, "a\u{fffd}.txt", "the head's\n");
    let unshown = crossed("apart-gone-unshown", &["old.sh"], &on_main, &marked).1;
    begun(true);
    let ending = crossed("apart-gone-last", &["old.sh"], &on_main, &marked).1;
    begun(false);
    let unread = "whether main's move from AT to IS left the head alone couldn't be read";
    let told = |got: &(Option<String>, Vec<String>), then: &str| {
        let begins = format!("{unread}{then}: ");
        got.0.is_none() && got.1.iter().any(|line| line.starts_with(&begins))
    };
    assert!(
        told(&unshown, ", so the head is weighed again") && told(&ending, ""),
        "a file of the head's that git can't show was read as one that names nothing, \
         or an ask's last weighing told the head it is weighed again: {unshown:?}, \
         {ending:?}"
    );
}

// Council 000054, F23: what is read of the files comes after what
// met the gate, so a file git can't show keeps no harness head
// from hearing how it was met, nor that move from being counted.
#[test]
fn a_harness_head_main_met_is_told_how_ahead_of_a_file_git_cant_show() {
    let package = "harness/package.json";
    let on_main = |repo: &Path| {
        git_in(repo, &["rm", "-q", "old.txt"]);
        put(repo, package, "{}\n")
    };
    let on_head = |repo: &Path| put(repo, "harness/a\u{fffd}.ts", "the head's\n");
    let got = crossed("apart-met-unshown", &["old.txt"], &on_main, &on_head);
    let how = format!("main moved {package}, which the harness is installed from");
    assert_eq!(
        got,
        (true, (None, met_as(&how))),
        "a harness head main met was told a file couldn't be read, and not how its \
         gate was met"
    );
}

// Council 000050, F4 and F9. Git follows a file's rename and lands
// main's line inside the folder, under a gate that never read it;
// and where the asker's git is told to follow a folder's rename, it
// lands a file main added there too, with no conflict.
#[test]
fn a_file_that_would_land_in_the_harness_by_a_rename_has_the_head_weighed_again() {
    let taken = crossed(
        "apart-taken",
        &["w.ts"],
        &|repo| above(repo, "w.ts"),
        &|repo| {
            git_in(repo, &["mv", "w.ts", "harness/w.ts"]);
            commit(repo, "the head takes a file into the harness")
        },
    );
    let carried = crossed(
        "apart-carried",
        &["tools/x/a.ts", "tools/x/b.ts"],
        &|repo| {
            git_in(repo, &["config", "merge.directoryRenames", "true"]);
            put(repo, "tools/x/new.ts", "main's\n")
        },
        &|repo| {
            git_in(repo, &["mv", "tools/x", "harness/x"]);
            let head = commit(repo, "the head takes a folder into the harness");
            // Council 000054, F8: the asker's own git, told to follow
            // the rename, merges the two, so the clash is this
            // program's own word.
            git_in(repo, &["merge-tree", "--write-tree", "main", &head]);
            head
        },
    );
    assert_eq!(
        [taken, carried],
        [
            (
                true,
                (None, stopped_as("moved w.ts, which the head moves too"))
            ),
            (false, (None, stopped_as(CLASH)))
        ],
        "a yes stood past a main that moved a file the head takes into the harness, or \
         git was left to carry a file main added into the harness by a folder's \
         rename and call the two merged"
    );
}

// Git follows the rename and merges the two with no conflict, so
// only the names tell that main moved the file the head moves. It
// is a page, which both may move under a yes that stands; one that
// either took away is none, since the head's lines would land
// under a name its yes never said.
#[test]
fn a_path_main_renamed_under_a_head_that_moves_it_has_the_head_weighed_again() {
    let repo = scratch("apart-renamed");
    let lines = "1\n2\n3\n4\n5\n6\n7\n8\n";
    put(&repo, "page.md", lines);
    git_in(&repo, &["branch", "topic"]);
    let at = put(&repo, "c", "main's\n");
    git_in(&repo, &["mv", "page.md", "elsewhere.md"]);
    let is = commit(&repo, "main renames the page");
    git_in(&repo, &["checkout", "-q", "topic"]);
    let head = put(&repo, "page.md", &format!("{lines}the head's\n"));
    let merges = crate::earlier::merged_tree(&repo, &is, &head).is_some();
    let got = heard(&Past::of_in(&repo, &head), &at, &is);
    let _ = fs::remove_dir_all(&repo);
    let both = "both moved page.md, which one of the two took away or renamed";
    assert_eq!(
        (merges, got),
        (true, (None, stopped_as(both))),
        "the case's two don't merge, a yes stood past a main that renamed the file \
         the head moves, or the head wasn't told which file"
    );
}

/// A case of [`moved`]'s: the repository, the main weighed, the
/// main that is and the head.
pub(super) type Case = (PathBuf, String, String, String);

/// Whether the head of `case` is said to stand past its main's
/// move, what an ask that came to `answer` then answers, and the
/// line it keeps.
pub(super) fn kept(case: &Case, answer: ExitCode) -> (bool, ExitCode, Option<serde_json::Value>) {
    let (repo, at, is, head) = case;
    let state = repo.join(format!("state-{answer:?}"));
    let past = Past::of_in(repo, head);
    let said = past.said(at, is, &|_| {}).is_some();
    let answer = past.kept_in(&state, answer);
    let line = fs::read_to_string(state.join("through.jsonl")).unwrap_or_default();
    (said, answer, serde_json::from_str(&line).ok())
}

// Council 000300, F15, F18 and F24: a red main is traced to it.
#[test]
fn a_yes_that_stood_past_a_move_is_kept_as_a_line_and_a_no_is_not() {
    let case = moved("apart-kept", &[], &["docs/b.md", "e"], &["c"]);
    let (yes, no) = (
        kept(&case, ExitCode::SUCCESS),
        kept(&case, ExitCode::FAILURE),
    );
    let (repo, at, is, head) = case;
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        no,
        (true, ExitCode::FAILURE, None),
        "a no said after main's move left the head alone was kept as a yes that stood"
    );
    let line = yes.2.unwrap_or_default();
    assert_eq!(
        (
            yes.0,
            yes.1,
            &line["head"],
            &line["main"],
            &line["weighed_at"]
        ),
        (
            true,
            ExitCode::SUCCESS,
            &json!(head),
            &json!(is),
            &json!(at)
        ),
        "a yes that stood past a move isn't kept with its head and both mains: {line}"
    );
    assert_eq!(
        (&line["on"], &line["moved"]),
        (&json!("yes"), &json!("docs/b.md, e")),
        "the line doesn't say it was a yes that stood, or what main moved: {line}"
    );
}

// Council 000054, F5 and F10: nothing read the joined page of such
// a yes before the merge, so a page's check that is red on main is
// laid beside these lines first.
#[test]
fn a_yes_that_stood_past_a_page_both_moved_is_kept_under_a_word_of_its_own() {
    let page = "docs/a.md";
    let on = |name: &str, own: &str| {
        let on_head = |repo: &Path| {
            put(repo, own, "the head's\n");
            below(repo, page)
        };
        let case = cut(name, &[page], &|repo| above(repo, page), &on_head);
        let yes = kept(&case, ExitCode::SUCCESS);
        let _ = fs::remove_dir_all(&case.0);
        (yes.0, yes.2.map(|line| line["on"].clone()))
    };
    assert_eq!(
        [
            on("apart-kept-page", "c"),
            on("apart-kept-gated-page", "harness/b.ts"),
        ],
        [
            (true, Some(json!("yes-page"))),
            (true, Some(json!("yes-harness-page"))),
        ],
        "a yes that stood past a page both moved isn't kept under a word of its own, \
         or a harness head's isn't under one that says both"
    );
}

// The suite's red on main after a merge is laid beside these lines.
#[test]
fn a_harness_heads_yes_that_stood_is_kept_under_a_word_of_its_own_and_a_no_is_not() {
    let case = moved(
        "apart-kept-gated",
        &[],
        &["harness/c.ts"],
        &["harness/b.ts"],
    );
    let (yes, no) = (
        kept(&case, ExitCode::SUCCESS),
        kept(&case, ExitCode::FAILURE),
    );
    let _ = fs::remove_dir_all(&case.0);
    let line = yes.2.unwrap_or_default();
    assert_eq!(
        (yes.0, &line["on"], &line["moved"], no),
        (
            true,
            &json!("yes-harness"),
            &json!("harness/c.ts"),
            (true, ExitCode::FAILURE, None)
        ),
        "a harness head's yes that stood past a move isn't kept under its own word \
         with what main moved, or a no said after it was kept as one: {line}"
    );
}
