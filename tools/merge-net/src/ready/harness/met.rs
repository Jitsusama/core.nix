//! Whether a move of origin's main under a weighing is one the
//! harness's gate could read another way.
//!
//! A yes weighed at one main stands past a move that left the head
//! alone (`ready/weighed/apart.rs`), and until 17 December a head of
//! the harness's stood past none: its gate reads main, so every move
//! had it weighed again. In the runs kept from 14 to 16 December 30
//! weighings were made again, 22 of them for a head of the harness's,
//! and under none of the 22 had main moved a path of `harness/`. On
//! 17 December a head of one test file was weighed five times in four
//! minutes and told to ask again; four of the six merges under it
//! moved the crate, a module and a page.
//!
//! That first reading stood a head past a move only where main's
//! `harness/` and the folder git makes of the two were the same
//! trees after it. On the night of 17 December main moved 70 times
//! in an hour, eight paths of `harness/` among one stretch's moves
//! and none that #13718's head moved, and that head was weighed
//! again three times over. So a head of the harness's now stands by
//! paths, as any head does (`ready/weighed/apart.rs`): past a main
//! that moved no path the head moves, where git merges the two with
//! no conflict. What the suite makes of the two together is said of
//! main after the merge. Two heads that share no path and no
//! conflict can so be red together, on main, and that is what this
//! gives up.
//!
//! Beside its own paths, a move is read here as one that meets the
//! head where any of these holds, and the head is then weighed
//! again:
//!
//! - Main moved an entry the gate refuses outright: the folder's name
//!   but for case, a `node_modules` at the top, the attributes above
//!   the folder.
//! - Main moved what the gate's reading takes from main for every
//!   head: a script or a list at the top of `harness/scripts/`, as
//!   the gate's own script, the rules a merged run runs and the two
//!   lists are (`harness.rs`, `merged.rs`, `by_rules.rs`,
//!   `stacked.rs`).
//! - Main moved what the package is installed from
//!   ([`INSTALLED_FROM`]): the gate reads the head's copy, and what
//!   lands is the head over an install its gate never ran.
//! - Main moved a path its list of what the gate judges by names, or
//!   that list can't say and main moved a path under `harness/`:
//!   main keeps none, it names no path, or a line of it names no
//!   file main holds. The count rules and their lists are stopped by
//!   that list alone, so one that reads nothing would pass each of
//!   them by unread. Each line of the list lies under the folder, so
//!   a main that moved none of it moved no judge the list could
//!   name; a stale line that lies outside it meets every move.
//!   Nothing is asked of a head so met, which is told that the mend
//!   is of main's list.
//! - The pass is read at a join in the head's place (`join.rs`) and
//!   the main that join was made with can't be read from its file.
//!   A join that names its main is asked no more than a pass read at
//!   the head: the weighing that passed answered for every move up
//!   to the main weighed, and asking from the join's main had one
//!   old move weigh the head again at every later one.
//!
//! The head is told which of them met it, and a line of
//! `through.jsonl` keeps a word for it, so the moves that still have
//! a harness head weighed again can be counted by their cause. What
//! couldn't be read is none of them: it is said as unread, and the
//! head is weighed again. That takes in a folder that couldn't be
//! asked for a join's file, which is so read as no folder without
//! one.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::stacked::Unlisted;
use super::{barred, join, stacked};
use crate::ready::plainly;

/// How a move of origin's main met the harness's gate's reading of a
/// head.
#[derive(Debug, PartialEq, Eq)]
pub enum Met {
    /// Main moved this entry, which the gate refuses of a head.
    Refused(String),
    /// Main moved this file, which the package is installed from.
    Installed(String),
    /// Main moved this file, which the gate reads from main for
    /// every head.
    Read(String),
    /// Main moved this path, which its list of judges names.
    Judge(String),
    /// Main's list of judges can't say whether it moved one.
    Unlisted(Unlisted),
    /// The pass is read at a join whose main couldn't be read.
    Joined,
}

impl Met {
    /// The word a line of `through.jsonl` keeps for it.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Refused(_) => "met-refused",
            Self::Installed(_) => "met-install",
            Self::Read(_) => "met-read",
            Self::Judge(_) => "met-judge",
            Self::Unlisted(why) => why.word(),
            Self::Joined => "met-join",
        }
    }

    /// What a head is told beside how it was met, where the weighing
    /// made again asks nothing of it: a list that can't say is as it
    /// is at the next main, so the head is met again until main's
    /// list is mended, and no change to the head cures that.
    pub fn cure(&self) -> Option<&'static str> {
        matches!(self, Self::Unlisted(_)).then_some(
            "Nothing is asked of this head: main's moves have a harness head weighed \
             again, each one under harness/ at the least, until a head that mends that \
             list lands on origin's main, and any session that reads this may put that \
             head up",
        )
    }

    /// How a head is told of it: each says what main moved, and why
    /// that meets the head.
    pub fn said(&self) -> String {
        match self {
            Self::Refused(file) => format!(
                "main moved {}, which the harness's gate refuses beside a head's own move \
                 of it",
                plainly(file)
            ),
            Self::Installed(file) => format!(
                "main moved {}, which the harness is installed from",
                plainly(file)
            ),
            Self::Read(file) => format!(
                "main moved {}, which the harness's gate reads from main for every head",
                plainly(file)
            ),
            Self::Unlisted(why) => why.said(),
            Self::Judge(file) => {
                format!("main moved {}, which its gate judges by", plainly(file))
            }
            Self::Joined => "the gate's pass is read at a join, and the main that join was \
                             made with couldn't be read from its file, so what main moved \
                             since it can't be told"
                .to_owned(),
        }
    }
}

/// What the package is installed from: its manifest and lock, and
/// the two files pnpm reads its settings from, which say what is
/// overridden and which builds run.
const INSTALLED_FROM: [&str; 4] = [
    "harness/package.json",
    "harness/pnpm-lock.yaml",
    "harness/pnpm-workspace.yaml",
    "harness/.npmrc",
];

/// Whether the gate's reading takes `file` from main whatever head
/// it reads: a script or a list at the top of the gate's folder of
/// scripts, however its kind is cased.
fn read_from_main(file: &str) -> bool {
    file.strip_prefix("harness/scripts/").is_some_and(|name| {
        let kind = Path::new(name).extension();
        let read = |as_kind: &str| kind.is_some_and(|kind| kind.eq_ignore_ascii_case(as_kind));
        !name.contains('/') && (read("sh") || read("txt"))
    })
}

/// What the join's file in `folder` holds: nothing where the folder
/// holds none, its pass then being one read at the head.
fn join_in(folder: &Path) -> Result<Option<String>, String> {
    // A folder that can't be asked is not one without the file.
    match fs::read_to_string(folder.join(join::FILE)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "whether {} holds a join's file wasn't read: {error}",
            plainly(&folder.display().to_string())
        )),
    }
}

/// How origin's main, which `moved` those files from `at` to `is` in
/// the repository at `repo`, met the harness's gate's reading of the
/// head at `commit`, whose pass lies in the folder `gate` where one
/// is named: nothing where it met none of it, and what git or the
/// folder said where one of them didn't say. The head's own paths
/// are its asker's to hold to main's.
pub fn by_main(
    repo: &Path,
    commit: &str,
    (at, is): (&str, &str),
    moved: &[String],
    gate: Option<&Path>,
) -> Result<Option<Met>, String> {
    let refused = |file: &&String| barred(is, std::slice::from_ref(*file)).is_some();
    if let Some(file) = moved.iter().find(refused) {
        return Ok(Some(Met::Refused(file.clone())));
    }
    let installed = |file: &&String| INSTALLED_FROM.contains(&file.as_str());
    if let Some(file) = moved.iter().find(installed) {
        return Ok(Some(Met::Installed(file.clone())));
    }
    if let Some(file) = moved.iter().find(|file| read_from_main(file)) {
        return Ok(Some(Met::Read(file.clone())));
    }
    match stacked::moved_a_judge(repo, at, is)? {
        Ok(Some(file)) => return Ok(Some(Met::Judge(file))),
        Err(why) if why.may_hide(moved) => return Ok(Some(Met::Unlisted(why))),
        Ok(None) | Err(_) => {}
    }
    let Some(text) = gate.map(join_in).transpose()?.flatten() else {
        return Ok(None);
    };
    // A join is of this head, with a main the one weighed holds: a
    // file that names another of either, or none git knows, is read
    // as naming no main.
    let known =
        |main: &&str| crate::git_at(repo, &["merge-base", "--is-ancestor", *main, at]).is_ok();
    let named = join::read(&text).filter(|[_, whose, _]| *whose == commit);
    let held = named.map(|[main, ..]| main).filter(known);
    Ok(held.is_none().then_some(Met::Joined))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::super::tests::lay;
    use super::*;
    use crate::tests::{commit, git_in, scratch};

    /// What a file of the case's reads where it was first laid.
    const LINES: &str = "one\ntwo\nthree\nfour\nfive\nsix\n";

    /// A repository whose main holds a gate's script, a list naming
    /// it and `judge.txt` beside the folder, a page and `w.ts`, and a
    /// head cut there that moves a file of the harness's and takes
    /// `w.ts` into the folder: the repository, main and the head.
    fn gated(name: &str) -> (PathBuf, String, String) {
        let repo = scratch(name);
        fs::create_dir_all(repo.join("harness/scripts")).unwrap();
        lay(&repo, "harness/scripts/merge-gate.sh", "true\n");
        let list = "harness/scripts/*.sh\njudge.txt\n";
        lay(&repo, "harness/scripts/judged-by-main.txt", list);
        lay(&repo, "judge.txt", LINES);
        lay(&repo, "page.md", LINES);
        let main = lay(&repo, "w.ts", LINES);
        git_in(&repo, &["checkout", "-q", "-b", "topic"]);
        lay(&repo, "harness/b.ts", "a\n");
        git_in(&repo, &["mv", "w.ts", "harness/w.ts"]);
        let head = commit(&repo, "the head");
        git_in(&repo, &["checkout", "-q", "main"]);
        (repo, main, head)
    }

    /// What [`by_main`] says of [`gated`]'s head once its main laid
    /// `words` as `file`, with no folder named.
    fn met_by(name: &str, file: &str, words: &str) -> Result<Option<Met>, String> {
        let (repo, at, head) = gated(name);
        let is = lay(&repo, file, words);
        let said = by_main(&repo, &head, (&at, &is), &[file.to_owned()], None);
        let _ = fs::remove_dir_all(&repo);
        said
    }

    // As on the night of 17 December: main moved paths of the folder
    // the head never touched.
    #[test]
    fn a_main_that_moved_what_no_head_is_read_by_meets_nothing_of_a_harness_heads_gate() {
        for (name, file) in [
            ("met-page", "page.md"),
            ("met-file", "harness/c.ts"),
            ("met-config", "harness/vitest.config.ts"),
            ("met-measure", "harness/scripts/measure.ts"),
        ] {
            assert_eq!(
                met_by(name, file, "another\n"),
                Ok(None),
                "a main that moved {file} was read as meeting the harness's gate, so a \
                 head of the harness's is weighed again at moves that reach no head"
            );
        }
    }

    // Each by its own name, and by the one that holds it: a later
    // narrowing mustn't lose one, nor one stand in for another.
    #[test]
    fn a_main_that_moved_what_the_gate_reads_or_refuses_meets_a_harness_head_and_says_how() {
        let more = format!("{LINES}seven\n");
        let read = |file: &str| Met::Read(file.to_owned());
        let installed = |file: &str| Met::Installed(file.to_owned());
        for (name, file, how) in [
            (
                "met-both",
                "harness/scripts/both-moved-by-rules.txt",
                read("harness/scripts/both-moved-by-rules.txt"),
            ),
            (
                "met-gate",
                "harness/scripts/merge-gate.sh",
                read("harness/scripts/merge-gate.sh"),
            ),
            (
                "met-list",
                "harness/scripts/judged-by-main.txt",
                read("harness/scripts/judged-by-main.txt"),
            ),
            (
                "met-cased",
                "harness/scripts/Gate.SH",
                read("harness/scripts/Gate.SH"),
            ),
            (
                "met-package",
                "harness/package.json",
                installed("harness/package.json"),
            ),
            (
                "met-lock",
                "harness/pnpm-lock.yaml",
                installed("harness/pnpm-lock.yaml"),
            ),
            (
                "met-workspace",
                "harness/pnpm-workspace.yaml",
                installed("harness/pnpm-workspace.yaml"),
            ),
            ("met-npmrc", "harness/.npmrc", installed("harness/.npmrc")),
            ("met-judge", "judge.txt", Met::Judge("judge.txt".to_owned())),
            (
                "met-attributes",
                ".gitattributes",
                Met::Refused(".gitattributes".to_owned()),
            ),
        ] {
            assert_eq!(
                met_by(name, file, &more),
                Ok(Some(how)),
                "a main that moved {file} left a harness head's gate alone, or met it \
                 another way than the one that holds that move"
            );
        }
    }

    // The count rules and their lists are stopped by main's list of
    // judges alone, so a list that reads nothing mustn't pass them
    // by. Council 000054, F16 and F22: each line of the list lies
    // under the folder, so a main that moved a page alone moved no
    // judge such a list could name, and a head of the harness's,
    // the one that mends the list among them, stands past it.
    #[test]
    fn a_main_whose_list_of_judges_cant_say_meets_a_harness_head_where_it_may_hide_a_judge() {
        let list = "harness/scripts/judged-by-main.txt";
        let (within, astray) = ("harness/gone.txt", "gone.txt");
        let holding = |line: &str| format!("harness/scripts/*.sh\n{line}\n");
        let stale = |line: &str| Some(Unlisted::Stale(line.to_owned()));
        let (inside, page) = ("harness/c.ts", "page.md");
        for (name, text, file, why) in [
            ("met-unkept", None, inside, Some(Unlisted::Unkept)),
            (
                "met-pathless",
                Some("# none\n".to_owned()),
                inside,
                Some(Unlisted::Pathless),
            ),
            ("met-stale", Some(holding(within)), inside, stale(within)),
            // A stale line outside the folder may mean any file.
            ("met-astray", Some(holding(astray)), page, stale(astray)),
            ("met-unkept-page", None, page, None),
            ("met-pathless-page", Some("# none\n".to_owned()), page, None),
            ("met-stale-page", Some(holding(within)), page, None),
        ] {
            let (repo, _, head) = gated(name);
            let at = if let Some(text) = text {
                lay(&repo, list, &text)
            } else {
                git_in(&repo, &["rm", "-q", list]);
                commit(&repo, "main keeps no list")
            };
            let is = lay(&repo, file, "another\n");
            let said = by_main(&repo, &head, (&at, &is), &[file.to_owned()], None);
            let _ = fs::remove_dir_all(&repo);
            assert_eq!(
                said,
                Ok(why.map(Met::Unlisted)),
                "a harness head stood past a main that moved {file} under a list of \
                 judges that can't say what it moved ({name}), so a count rule main \
                 moved goes by unread, or was met by a move that list could name no \
                 judge among"
            );
        }
    }

    #[test]
    fn each_way_a_move_meets_the_gate_is_said_and_kept_by_a_word_of_its_own() {
        let file = || "a/b".to_owned();
        let untold = "so what its gate judges by, and whether main moved it, can't be told";
        let each = [
            Met::Refused(file()),
            Met::Installed(file()),
            Met::Read(file()),
            Met::Judge(file()),
            Met::Unlisted(Unlisted::Unkept),
            Met::Unlisted(Unlisted::Pathless),
            Met::Unlisted(Unlisted::Stale(file())),
            Met::Joined,
        ];
        assert_eq!(
            each.each_ref().map(|met| (met.word(), met.said())),
            [
                (
                    "met-refused",
                    "main moved a/b, which the harness's gate refuses beside a head's own \
                     move of it"
                        .to_owned()
                ),
                (
                    "met-install",
                    "main moved a/b, which the harness is installed from".to_owned()
                ),
                (
                    "met-read",
                    "main moved a/b, which the harness's gate reads from main for every \
                     head"
                        .to_owned()
                ),
                (
                    "met-judge",
                    "main moved a/b, which its gate judges by".to_owned()
                ),
                (
                    "met-unkept",
                    format!("main keeps no harness/scripts/judged-by-main.txt, {untold}")
                ),
                (
                    "met-pathless",
                    format!("main's harness/scripts/judged-by-main.txt names no path, {untold}")
                ),
                (
                    "met-stale",
                    "main's harness/scripts/judged-by-main.txt holds the line a/b, which \
                     names no file main holds, so a file its gate judges by may have \
                     moved unread"
                        .to_owned()
                ),
                (
                    "met-join",
                    "the gate's pass is read at a join, and the main that join was made \
                     with couldn't be read from its file, so what main moved since it \
                     can't be told"
                        .to_owned()
                ),
            ],
            "a way main's move met the harness's gate isn't said as ruled, or two \
             causes are kept by one word"
        );
        // Council 000054, F3 and F11: a list that can't say is as it
        // is at the next main, so no weighing asks anything of the
        // head, and it is told what cures the meeting.
        assert_eq!(
            each.each_ref().map(|met| met.cure().is_some()),
            [false, false, false, false, true, true, true, false],
            "a head met by a list that can't say isn't told what cures it, or one \
             met another way is"
        );
    }

    // The join's main, then the main weighed, then the main that is:
    // main moved a path of the head's before the weighing, and only
    // a page after it. The weighing that passed answered for the
    // first, so it is no move this one is asked of.
    #[test]
    fn a_pass_read_at_a_join_is_asked_no_more_than_one_read_at_the_head() {
        let (repo, joined, head) = gated("met-since");
        let early = lay(&repo, "other.md", "another\n");
        let at = lay(&repo, "w.ts", "main's\n");
        let is = lay(&repo, "page.md", "another\n");
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let asked = |from: &str, of: &str, (at, is): (&str, &str)| {
            let tree = "0".repeat(40);
            let text = format!("main {from}\nhead {of}\ntree {tree}\n");
            fs::write(folder.join(join::FILE), text).unwrap();
            let moved = crate::touched_in(&repo, at, is).unwrap();
            by_main(&repo, &head, (at, is), &moved, Some(&folder))
        };
        let said = [
            asked(&joined, &head, (&joined, &early)),
            // A path of the head's moved before the main weighed.
            asked(&joined, &head, (&at, &is)),
            // The file names another head, and a main the one
            // weighed doesn't hold.
            asked(&joined, &joined, (&at, &is)),
            asked(&is, &head, (&at, &is)),
        ];
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            said,
            [
                Ok(None),
                Ok(None),
                Ok(Some(Met::Joined)),
                Ok(Some(Met::Joined)),
            ],
            "a pass read at a join was held to a move of main from before the main \
             weighed, which weighs the head again at every later move, or a join's file \
             that names no main the one weighed holds stood past a move"
        );
    }

    #[test]
    fn a_join_that_cant_be_read_or_a_move_git_cant_read_stands_past_no_move() {
        let (repo, at, head) = gated("met-join");
        let is = lay(&repo, "page.md", "another\n");
        let moved = ["page.md".to_owned()];
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let asked =
            |gate: &Path, main: &str| by_main(&repo, &head, (&at, main), &moved, Some(gate));
        let bare = asked(&folder, &is);
        fs::write(folder.join(join::FILE), "").unwrap();
        let joined = asked(&folder, &is);
        // A file is no folder, so whether it holds one can't be asked.
        let unasked = asked(&repo.join("page.md"), &is);
        let unread = asked(&folder, "no-commit");
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (bare, joined, unread.is_err()),
            (Ok(None), Ok(Some(Met::Joined)), true),
            "a folder with no join's file was read as a join's, a join whose file names \
             no main stood past a move of main, or a main git couldn't read was read \
             as one that met nothing"
        );
        assert!(
            unasked
                .as_ref()
                .is_err_and(|why| why.contains("holds a join's file wasn't read: ")),
            "a folder that couldn't be asked for a join's file was read as one without \
             it: {unasked:?}"
        );
    }
}
