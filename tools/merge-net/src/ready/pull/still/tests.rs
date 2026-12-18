//! Cases of a yes GitHub holds: what it is kept past, and what has
//! its head weighed.

use std::fs;
use std::path::PathBuf;

use super::*;
use crate::ready::weighed::tests::put;
use crate::tests::{git_in, scratch};

/// What a file reads before either side moves it.
const LINES: &str = "1\n2\n3\n4\n5\n6\n7\n8\n";

/// The page of the head said yes to on 17 December, which main moved
/// before its merge, and a reader such a page would have.
const PAGE: &str = "mycelium/protocol/carrying-a-quest.md";
const READER: &str = "mycelium/tests/written.rs";

/// The harness's list of what its gate reads of main, and the one
/// script a case's list names.
const JUDGES: &str = "harness/scripts/judged-by-main.txt";
const SCRIPT: &str = "harness/scripts/merge-gate.sh";

/// A repository whose main held a list of judges that names one
/// script, that script and each of `first`, gained each of
/// `before` and was there when a yes was said, then gained each of
/// `after`, with a head cut before all of that which gained each of
/// `on_head`: the repository, the main of the yes, main as it is and
/// the head, whose branch is left checked out. Main writes a line
/// above what a file held and the head one below, so a file both
/// moved joins clean.
fn yes_then(
    name: &str,
    first: &[&str],
    [before, after]: [&[&str]; 2],
    on_head: &[&str],
) -> (PathBuf, String, String, String) {
    let repo = scratch(&format!("still-{name}"));
    put(&repo, JUDGES, &format!("{SCRIPT}\n"));
    put(&repo, SCRIPT, LINES);
    for file in first {
        put(&repo, file, LINES);
    }
    git_in(&repo, &["branch", "topic"]);
    let lay = |files: &[&str], words: &str| {
        for file in files {
            put(&repo, file, words);
        }
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    let mains = format!("main's\n{LINES}");
    let (at, is) = (lay(before, &mains), lay(after, &mains));
    git_in(&repo, &["checkout", "-q", "topic"]);
    let head = lay(on_head, &format!("{LINES}the head's\n"));
    (repo, at, is, head)
}

/// What [`past`] answers of the head of [`yes_then`] whose main
/// moved `after` since its yes, the yes's main named as a status
/// names one, with that main by its whole name.
fn past_of(
    name: &str,
    first: &[&str],
    after: &[&str],
    on_head: &[&str],
) -> (Result<Past, String>, String) {
    let (repo, at, is, head) = yes_then(name, first, [&[], after], on_head);
    let got = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    (got, at)
}

fn names(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| (*file).to_owned()).collect()
}

// As on 17 December: a head of the crate's, said yes to, whose page
// of the protocol main moved before the merge.
#[test]
fn a_yes_is_kept_where_main_has_since_moved_only_pages_of_the_heads() {
    let pages = [PAGE, "docs/net.md", "harness/extensions/notes/ask.md"];
    let (got, at) = past_of(
        "pages",
        &pages,
        &[
            PAGE,
            "docs/net.md",
            "harness/extensions/notes/ask.md",
            "flake.lock",
        ],
        &[
            PAGE,
            "docs/net.md",
            "harness/extensions/notes/ask.md",
            "mycelium/src/lib.rs",
        ],
    );
    let mut moved = names(&pages);
    moved.sort();
    let mut files = moved.clone();
    files.push("mycelium/src/lib.rs".to_owned());
    assert_eq!(
        got,
        Ok(Past {
            at,
            pages: moved,
            files
        }),
        "a head whose pages alone main moved since its yes, one of a crate and one of \
         the harness among them, with a lock that is none of the head's, had its yes \
         let go, or the pages, the yes's main or the head's paths weren't kept"
    );
}

#[test]
fn a_yes_is_kept_where_main_has_since_moved_no_path_of_the_heads_or_not_at_all() {
    let head = ["modules/b.nix", "tools/merge-net/src/main.rs"];
    let (moved, at) = past_of("apart", &[], &["modules/a.nix", "Cargo.lock"], &head);
    assert_eq!(
        moved.map(|past| (past.at, past.pages, past.files)),
        Ok((at, vec![], names(&head))),
        "a head none of whose paths main moved since its yes had the yes let go"
    );
    let (still, at) = past_of("unmoved", &[], &[], &head);
    assert_eq!(
        still.map(|past| (past.at, past.pages)),
        Ok((at, vec![])),
        "a head whose yes was said at the main that still is had the yes let go"
    );
}

#[test]
fn a_head_is_weighed_where_main_moved_a_path_of_its_that_is_no_page() {
    for (name, file, why) in [
        ("code", "modules/a.rs", "its name doesn't end in .md"),
        (
            "rules",
            "modules/guide/AGENTS.md",
            "a harness reads as rules",
        ),
        ("data", "docs/glossary.md", "a check reads it as data"),
        ("suite", "mycelium/tests/calls.md", "a folder named tests"),
    ] {
        let (got, _) = past_of(name, &[file, PAGE], &[file, PAGE], &[file, PAGE]);
        let said = got.expect_err(&format!(
            "a head that moves {file}, which main moved since its yes, kept the yes"
        ));
        assert!(
            said.starts_with(&format!(
                "main has since moved {file}, which the head moves too"
            )) && said.contains(why),
            "a yes let go for {file} doesn't say the path and that {why}: {said}"
        );
    }
}

#[test]
fn a_head_is_weighed_where_code_names_the_page_main_moved_on_either_side() {
    let reader = "const LINK_PAGE: &str = \"protocol/carrying-a-quest.md\";\n";
    let told = format!(
        "main has since moved {PAGE}, which the head moves too and is no page a yes is \
         kept past: {READER} names it at line 1, as code that reads it in would"
    );
    // Main held the reader as the yes was said.
    let (repo, at, _, head) = yes_then("read-main", &[PAGE], [&[], &[]], &[PAGE]);
    git_in(&repo, &["checkout", "-q", "main"]);
    put(&repo, READER, reader);
    let is = put(&repo, PAGE, &format!("main's\n{LINES}"));
    let mains = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    // The head brings the reader, and main holds none.
    let (repo, at, is, _) = yes_then("read-head", &[PAGE], [&[], &[PAGE]], &[PAGE]);
    let head = put(&repo, READER, reader);
    let heads = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        [mains, heads],
        [Err(told.clone()), Err(told)],
        "a page code names, on main or in what the head brings, was kept past, or the \
         head isn't told the file and line that name it"
    );
}

#[test]
fn a_head_is_weighed_where_git_doesnt_join_it_clean_or_main_took_its_page_away() {
    let (repo, at, is, _) = yes_then("clash", &[PAGE], [&[], &[PAGE]], &[]);
    let head = put(&repo, PAGE, &format!("the head's\n{LINES}"));
    let clash = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        clash,
        Err("git doesn't join the head and main as it is clean".to_owned()),
        "a page both sides wrote the same line of had its head's yes kept"
    );
    let (repo, at, _, head) = yes_then("gone", &[PAGE], [&[], &[]], &[PAGE]);
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["rm", "-q", PAGE]);
    git_in(&repo, &["commit", "-qm", "gone"]);
    let is = git_in(&repo, &["rev-parse", "HEAD"]);
    let gone = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    assert!(
        gone.as_ref()
            .is_err_and(|said| said.ends_with("kept past: main no longer holds it")),
        "a page main took away since the yes, which the head moves, was kept past: {gone:?}"
    );
}

#[test]
fn a_path_main_holds_as_the_heads_base_did_is_no_move_of_mains() {
    let code = "modules/a.rs";
    let (repo, at, _, head) = yes_then("back", &[code], [&[code], &[]], &[code]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let is = put(&repo, code, LINES);
    let got = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        got.map(|past| (past.pages, past.files)),
        Ok((vec![], names(&[code]))),
        "a path main moved before the yes and has since put back as the head's base \
         held it was read as a move of main's under the head"
    );
}

#[test]
fn a_yes_whose_main_git_cant_place_under_mains_has_its_head_weighed() {
    let (repo, _, is, head) = yes_then("unplaced", &[], [&[], &["a"]], &["b"]);
    let unknown = past(&repo, &head, &is, "0123456789ab");
    let beside = past(&repo, &head, &is, short(&head));
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        [unknown, beside],
        [
            Err("git holds no one commit of that name here".to_owned()),
            Err("origin's main doesn't come after the main it was said at".to_owned()),
        ],
        "a yes said at a main git doesn't hold, or at a commit main doesn't come after, \
         was kept, or its head isn't told which"
    );
}

#[test]
fn no_yes_is_kept_where_github_holds_none_or_one_that_names_no_main() {
    for stood in [
        Stood::Unsent,
        Stood::Nothing,
        Stood::Unread("gh api: HTTP 502".to_owned()),
        Stood::Yes(None),
        // The net's own, on a head it landed: no ready weighed it.
        Stood::Own,
    ] {
        assert_eq!(
            stands(
                "0123456789abcdef0123456789abcdef01234567",
                "fedcba98",
                &stood
            ),
            None,
            "an ask that read {stood:?} at GitHub answered before its head was weighed"
        );
    }
}

#[test]
fn a_kept_yes_says_both_mains_and_the_pages_and_one_let_go_says_why() {
    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const AT: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const IS: &str = "aaaabbbbccccddddeeeeffff0000111122223333";
    let kept = |pages: &[&str], main: &str| {
        let past = Past {
            at: AT.to_owned(),
            pages: names(pages),
            files: vec![],
        };
        said(HEAD, main, &past)
    };
    let opens = "ready: the yes GitHub holds on 0123456789ab, said with main at fedcba987654, \
                 stands at origin's main (aaaabbbbcccc) with nothing weighed again: ";
    assert_eq!(
        kept(&["docs/net.md"], IS),
        format!(
            "{opens}of the paths the head moves main has since moved only docs/net.md, a \
             page no code names, which git joins clean and the run after the merge reads"
        ),
        "a yes kept past one page doesn't say its head, both mains and the page"
    );
    assert_eq!(
        kept(&["a.md", "b.md", "c.md", "d.md", "e.md"], IS),
        format!(
            "{opens}of the paths the head moves main has since moved only a.md, b.md, c.md \
             and 2 more, each a page no code names, which git joins clean and the run \
             after the merge reads"
        ),
        "a yes kept past five pages doesn't name three and count the rest"
    );
    assert_eq!(
        kept(&[], IS),
        format!(
            "{opens}main has since moved no path the head moves, and git joins the two \
             clean"
        ),
        "a yes kept past a main that moved none of the head's paths doesn't say so"
    );
    let unmoved = kept(&[], AT);
    assert!(
        unmoved.ends_with("(fedcba987654) with nothing weighed again: main stands where it did"),
        "a yes kept at the main it was said at doesn't say main stands where it did: {unmoved}"
    );
    assert_eq!(
        weighed(HEAD, "fedcba987654", IS, "git doesn't join\nthem"),
        "the yes GitHub holds on 0123456789ab, said with main at fedcba987654, isn't kept \
         at origin's main (aaaabbbbcccc) with nothing weighed, so the head is weighed: git \
         doesn't join them",
        "a yes let go doesn't say its head, both mains and why on one line"
    );
}

// As on 18 December: a yes said where the head landed at the figure
// of repeated lines was found kept 59 seconds on, main having taken
// nine more by other merges in no path of the head's, and nothing
// counted again.
#[test]
fn a_yes_kept_past_a_move_of_main_is_counted_again_and_let_go_where_the_head_crosses() {
    const AT: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const IS: &str = "aaaabbbbccccddddeeeeffff0000111122223333";
    let past = Past {
        at: AT.to_owned(),
        pages: vec![],
        files: names(&["modules/b.nix"]),
    };
    let asked = std::cell::Cell::new(0);
    let by = |main: &str, says: fn(String) -> Counted| {
        recounted(&past, "head", main, &|commit, main| {
            asked.set(asked.get() + 1);
            says(format!("{commit} at {main}"))
        })
    };
    let got = [
        by(AT, Counted::Crossed),
        by(IS, Counted::Crossed),
        by(IS, Counted::Stands),
        by(IS, Counted::Unmade),
    ];
    assert_eq!(
        (got, asked.get()),
        (
            [
                Ok(None),
                Err(format!("head at {IS}")),
                Ok(Some(format!("head at {IS}"))),
                Ok(Some(format!(
                    "head at {IS}; the yes stands uncounted, and the run on the main that \
                     holds the merge counts them"
                ))),
            ],
            3
        ),
        "the held counts weren't made again for a kept yes exactly where main had moved \
         since it was said, the head let go for a count it crosses, what a count that \
         stands says said with the yes, and a count that couldn't be made said with the \
         yes standing uncounted"
    );
}

#[test]
fn a_kept_yes_is_let_go_where_main_has_since_moved_one_of_merge_nets_own_lists() {
    let list = "a list merge-net judges a head by";
    let gate = "which says how a merge gate is asked";
    for (name, file, what) in [
        ("must", "tools/merge-net/must-run.txt", list),
        (
            "out",
            "tools/merge-net/quarantine/vm-a.json",
            "an entry of the tests main keeps out",
        ),
        ("gate", ".pi/merge-gate.json", gate),
        ("gate-yes", ".pi/merge-gate-yes.json", gate),
    ] {
        let (got, _) = past_of(name, &[], &[file, "modules/a.nix"], &["modules/b.nix"]);
        assert_eq!(
            got,
            Err(format!("main has since moved {file}, {what}")),
            "a head none of whose paths main moved kept its yes past a move of {file}, \
             or isn't told which list of merge-net's it was"
        );
    }
}

/// The list of the person's side, as a case's main keeps it.
const SIDE: &str = "tools/merge-net/his-side.txt";

/// What [`past`] answers of a head that moves `on_head`, whose main
/// kept the list of the person's side as `then` when its yes was
/// said and keeps it as `now`.
fn past_a_list(name: &str, [then, now]: [&str; 2], on_head: &[&str]) -> Result<Past, String> {
    let (repo, ..) = yes_then(name, &[], [&[], &[]], on_head);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let at = put(&repo, SIDE, then);
    let is = put(&repo, SIDE, now);
    let got = past(&repo, &head, &is, short(&at));
    let _ = fs::remove_dir_all(&repo);
    got
}

#[test]
fn a_kept_yes_is_let_go_where_main_added_a_line_to_its_his_side_list_that_names_the_heads() {
    let held = "modules/a.nix\n";
    for (name, added, file) in [
        ("side-file", "modules/b.nix", "modules/b.nix"),
        ("side-folder", "harness/ask/ ~", "harness/ask/panel.ts"),
    ] {
        let now = format!("{held}{added}\n");
        let got = past_a_list(name, [held, &now], &["docs/a.md", file]);
        assert_eq!(
            got,
            Err(format!(
                "main has since added a line to {SIDE} that names {file}, which the head \
                 moves"
            )),
            "a head that moves {file} kept its yes past a main that has since listed it \
             on the person's side by the line {added}, or isn't told the file"
        );
    }
}

#[test]
fn a_kept_yes_stands_past_a_move_of_the_his_side_list_that_adds_no_line_naming_the_heads() {
    let head = ["modules/b.nix", "harness/ask/tests/panel.test.ts"];
    for (name, then, now) in [
        // A line for a path the head doesn't move.
        (
            "side-apart",
            "modules/a.nix\n",
            "modules/a.nix\nmodules/c.nix\n",
        ),
        // A line that named the head's path, struck.
        (
            "side-struck",
            "modules/a.nix\nmodules/b.nix\n",
            "modules/a.nix\n",
        ),
        // A mark struck from a line that stood.
        ("side-mark", "modules/b.nix ~\n", "modules/b.nix\n"),
        // A folder, of which the head moves a test alone.
        (
            "side-test",
            "modules/a.nix\n",
            "modules/a.nix\nharness/ask/\n",
        ),
    ] {
        assert_eq!(
            past_a_list(name, [then, now], &head).map(|past| past.pages),
            Ok(vec![]),
            "a yes was let go for a move of the list of the person's side, from {then:?} \
             to {now:?}, that added no line naming a path the head moves"
        );
    }
}

#[test]
fn a_kept_yes_is_let_go_where_main_has_since_moved_a_path_its_list_of_judges_names() {
    let (got, _) = past_of("judge", &[], &[SCRIPT, "docs/a.md"], &["modules/b.nix"]);
    assert_eq!(
        got,
        Err(format!(
            "main has since moved {SCRIPT}, which the harness's gate judges by"
        )),
        "a head that moves nothing of the harness's kept its yes past a move of a script \
         main's list of judges names, or isn't told the script"
    );
}

#[test]
fn a_list_of_judges_that_cant_say_lets_go_the_yes_of_a_harness_head_alone() {
    // Main moved a file of the harness's and took its list away.
    let unlisted = |name: &str, on_head: &[&str]| {
        let (repo, at, _, head) = yes_then(name, &[], [&[], &["harness/src/a.ts"]], on_head);
        git_in(&repo, &["checkout", "-q", "main"]);
        git_in(&repo, &["rm", "-q", JUDGES]);
        git_in(&repo, &["commit", "-qm", "no list"]);
        let is = git_in(&repo, &["rev-parse", "HEAD"]);
        let got = past(&repo, &head, &is, short(&at));
        let _ = fs::remove_dir_all(&repo);
        got
    };
    let harness = unlisted("unlisted", &["harness/src/b.ts"]);
    assert!(
        harness
            .as_ref()
            .is_err_and(|said| said.starts_with(&format!("main keeps no {JUDGES}, "))),
        "a head of the harness's kept its yes past a main that keeps no list of judges \
         and moved a file under the folder, or isn't told so: {harness:?}"
    );
    assert_eq!(
        unlisted("unlisted-apart", &["modules/b.nix"]).map(|past| past.pages),
        Ok(vec![]),
        "a head that moves nothing of the harness's, which holds no pass of its gate, \
         had its yes let go for a list of judges that can't say"
    );
}

#[test]
fn a_kept_yes_stands_past_a_rule_main_moved_and_a_file_beside_one_of_its_lists() {
    let beside = [
        "tests/rules/held-counts.nix",
        "tools/merge-net/quarantine/README.md",
        "tools/merge-net/quarantine/old/vm-a.json",
        "tools/merge-net/src/main.rs",
        ".pi/settings.json",
        "harness/src/a.ts",
    ];
    let (got, _) = past_of("beside", &[], &beside, &["modules/b.nix"]);
    assert_eq!(
        got.map(|past| past.pages),
        Ok(vec![]),
        "a yes was let go for a rule under tests/rules, a file that is no list of \
         merge-net's, or a file of the harness's that main's list of judges doesn't name"
    );
}

/// What the gates of mycelium's crate are made of, as the tree keeps
/// it: five scripts, the rule the counts are read by and the list of
/// the checks left to the writers' gate.
fn gates_parts() -> Vec<String> {
    let scripts = ["merge-gate", "writers-gate", "writers-gate-address"];
    let rest = [
        "writers-gate-watched",
        "writers-gate-held",
        "writers-gate-left",
    ];
    let kept = |name: &&str| format!("mycelium/scripts/{name}.sh");
    let mut made_of: Vec<String> = scripts.iter().chain(&rest).map(kept).collect();
    made_of.push("mycelium/nix/counts.sh".to_owned());
    made_of.push("tools/merge-net/left-to-the-gate.txt".to_owned());
    made_of
}

#[test]
fn a_kept_yes_of_a_mycelium_head_is_let_go_where_main_moved_what_its_gates_are_made_of() {
    let heads = ["mycelium/src/b.rs", "modules/mycelium/b.nix"];
    let made_of = gates_parts();
    assert_eq!(
        made_of.len(),
        8,
        "the gates' parts aren't the eight the tree keeps"
    );
    for (nth, file) in made_of.iter().map(String::as_str).enumerate() {
        let on_head = heads[nth % heads.len()];
        let name = format!("crate-{nth}");
        let (got, _) = past_of(&name, &[], &[file, "modules/a.nix"], &[on_head]);
        assert_eq!(
            got,
            Err(format!(
                "main has since moved {file}, which a gate of the crate under mycelium/ \
                 is made of"
            )),
            "a head that moves {on_head} kept its yes past a move of {file}, which its \
             crate's gates are made of, or isn't told the file"
        );
    }
}

#[test]
fn what_myceliums_gates_are_made_of_lets_go_no_other_heads_yes_nor_does_a_file_beside_it() {
    let made_of = gates_parts();
    let made_of: Vec<&str> = made_of.iter().map(String::as_str).collect();
    let (apart, _) = past_of("crate-apart", &[], &made_of, &["modules/b.nix"]);
    let near = ["modules/mycelium-built-from/b.nix"];
    let (near, _) = past_of("crate-near", &[], &made_of, &near);
    let beside = [
        "mycelium/scripts/writers-gate-test.sh",
        "mycelium/scripts/red-first.sh",
        "mycelium/src/a.rs",
        "tools/merge-net/left-to-the-net.txt",
    ];
    let (within, _) = past_of("crate-beside", &[], &beside, &["mycelium/src/b.rs"]);
    assert_eq!(
        [apart, near, within].map(|got| got.map(|past| past.pages)),
        [Ok(vec![]), Ok(vec![]), Ok(vec![])],
        "a head that moves no path under mycelium/ or modules/mycelium/ had its yes let \
         go for what the crate's gates are made of, or a head of the crate's for a file \
         that is no part of them"
    );
}
