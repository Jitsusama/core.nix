//! The cases of a join's word: which text is one, what a folder's is
//! held to in git, and what the commit made of it is.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{commit, git_in, scratch};

/// A whole name of no object.
const NAMED: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// Commits `text` as `file` in `repo`, with whatever else is staged,
/// and gives the commit: the file `w` that [`commit`] writes is left
/// as it was, so two sides made so share no change.
fn laid(repo: &Path, file: &str, text: &str) -> String {
    fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
    fs::write(repo.join(file), text).unwrap();
    git_in(repo, &["add", file]);
    git_in(repo, &["commit", "-qm", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository whose main moved one file of `harness/` and whose
/// head, cut before that, moved another: the repository, the commit
/// the head left main at, the head and main.
fn parted(name: &str) -> (PathBuf, [String; 3]) {
    let repo = scratch(name);
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    laid(&repo, "harness/mains.ts", "a\n");
    let left = laid(&repo, "harness/heads.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = laid(&repo, "harness/heads.ts", "b\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid(&repo, "harness/mains.ts", "b\n");
    (repo, [left, head, main])
}

/// A folder of this case's own, named for `case`, holding `text` as
/// a join's word where there is any.
fn folder(case: &str, text: Option<&str>) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "merge-net-joins-word-{case}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    if let Some(text) = text {
        fs::write(folder.join(FILE), text).unwrap();
    }
    folder
}

/// A join's word, as the run writes it of these three.
fn word(main: &str, head: &str, tree: &str) -> String {
    format!("main {main}\nhead {head}\ntree {tree}\n")
}

/// The tree git makes of `main` and `head` in `repo`.
fn tree_of(repo: &Path, main: &str, head: &str) -> String {
    let said = git_in(repo, &["merge-tree", "--write-tree", main, head]);
    said.lines().next().unwrap().to_owned()
}

/// What `text`, left in a folder of `case`'s, is read as for `head`
/// on `main` in `repo`.
fn asked(
    case: &str,
    repo: &Path,
    text: Option<&str>,
    head: &str,
    main: &str,
) -> Result<Option<Join>, Unjoined> {
    let folder = folder(case, text);
    let said = left_in(repo, &folder, head, main);
    fs::remove_dir_all(&folder).unwrap();
    said
}

/// Whether `said` gives no join for a fault of the word that holds
/// `of`: the kind is held with the words, so a refusal that changes
/// kind, and so what its head is told to do, fails its case (council
/// 000078, B).
fn faulted(said: &Result<Option<Join>, Unjoined>, of: &str) -> bool {
    matches!(said, Err(Unjoined::Word(why)) if why.contains(of))
}

/// Whether `said` gives no join for a word that names what git
/// doesn't make here, told with `of`: no fault of the word's alone,
/// so its head isn't told to take it out first (council 000079, C).
fn differs(said: &Result<Option<Join>, Unjoined>, of: &str) -> bool {
    matches!(said, Err(Unjoined::Differs(why)) if why.contains(of))
}

/// How a case's refusal is heard: its kind and a part of its words.
type Heard = fn(&Result<Option<Join>, Unjoined>, &str) -> bool;

/// Git by the join's pinned words with nothing asked of the
/// repository at `repo`, which the join itself never hands over
/// ([`evenly`]): built here alone, to show what that asking keeps
/// from happening (council 000079, E).
fn unasked(repo: &Path) -> std::process::Command {
    let mut git = as_the_run(repo);
    git.args(PINNED);
    git
}

#[test]
fn only_the_three_lines_a_run_writes_are_a_joins_word() {
    let good = word(NAMED, NAMED, NAMED);
    assert_eq!(
        read(&good),
        Some([NAMED, NAMED, NAMED]),
        "the three lines a run writes weren't read as a join's word"
    );
    let upper = NAMED.to_uppercase();
    for wrong in [
        String::new(),
        good.trim_end().to_owned(),
        format!("{good}\n"),
        format!("{good}rc=0\n"),
        format!("head {NAMED}\nmain {NAMED}\ntree {NAMED}\n"),
        format!("main {NAMED}\nhead {NAMED}\n"),
        word(&NAMED[..39], NAMED, NAMED),
        word(NAMED, &upper, NAMED),
        word(NAMED, NAMED, &format!("{NAMED} ")),
        good.replace('\n', "\r\n"),
        format!(" {good}"),
    ] {
        assert_eq!(
            read(&wrong),
            None,
            "{wrong:?} was read as a join's word, which a run writes no such"
        );
    }
}

#[test]
fn a_folder_with_no_word_of_a_join_names_none() {
    let (repo, [_, head, main]) = parted("join-none");
    let said = asked("none", &repo, None, &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(said, Ok(None), "a folder with no word of a join named one");
}

#[test]
fn a_join_git_makes_is_the_commit_a_run_made_of_it() {
    let (repo, [_, head, main]) = parted("join-made");
    let tree = tree_of(&repo, &main, &head);
    let text = word(&main, &head, &tree);
    let said = [
        asked("made-a", &repo, Some(&text), &head, &main),
        asked("made-b", &repo, Some(&text), &head, &main),
    ];
    let made = said[0].as_ref().unwrap().as_ref().unwrap().commit.clone();
    let shape = git_in(
        &repo,
        &[
            "log",
            "-1",
            "--format=%T %P %an <%ae> %at %cn <%ce> %ct %s",
            &made,
        ],
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        said[0], said[1],
        "a join made twice of the same three bore two names"
    );
    assert_eq!(
        said[0],
        Ok(Some(Join {
            main: main.clone(),
            commit: made.clone()
        })),
        "a join git makes wasn't named over its main"
    );
    assert_eq!(
        shape,
        format!(
            "{tree} {main} {head} hgate-run <hgate-run@localhost> 0 hgate-run \
             <hgate-run@localhost> 0 what git makes of main and the head"
        ),
        "the commit made of a join isn't the one a run makes of it: its tree, its \
         parents in order, who made it and when, and what it says"
    );
}

#[test]
fn a_join_over_an_older_main_stands_where_what_lands_is_what_it_made() {
    let (repo, [_, head, older]) = parted("join-older");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = commit(&repo, "d");
    let said = asked("older", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref()
            .is_ok_and(|join| join.as_ref().is_some_and(|join| join.main == older)),
        "a join over a main origin's has moved past, with what lands the same either \
         way, wasn't named over the main it was made with: {said:?}"
    );
}

#[test]
fn a_word_git_does_not_make_here_is_no_join_of_the_heads() {
    let (repo, [left, head, main]) = parted("join-wrong");
    let tree = tree_of(&repo, &main, &head);
    let heads = git_in(&repo, &["rev-parse", &format!("{head}^{{tree}}")]);
    git_in(&repo, &["checkout", "-q", "-b", "aside", &left]);
    let aside = commit(&repo, "e");
    git_in(&repo, &["checkout", "-q", "-b", "clash", &left]);
    let clash = laid(&repo, "harness/mains.ts", "c\n");
    let clashing = git_in(&repo, &["rev-parse", &format!("{clash}^{{tree}}")]);
    git_in(&repo, &["checkout", "-q", "--orphan", "lone"]);
    git_in(&repo, &["rm", "-rqf", "."]);
    let lone = laid(&repo, "harness/lone.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    let cases: [(&str, String, &String, Heard, &str); 8] = [
        // Council 000079, D: the join's own merge couldn't say, of
        // a head that shares no commit with main, which git joins
        // with nothing and leaves by neither a tree nor a conflict.
        // First, so that arm undone is seen here and not in a row
        // after.
        (
            "unrelated",
            word(&main, &lone, &tree),
            &lone,
            faulted,
            "wasn't held to git here: git merge-tree --write-tree",
        ),
        (
            "shape",
            "rc=0\n".to_owned(),
            &head,
            faulted,
            "isn't the three lines",
        ),
        (
            "other",
            word(&main, &aside, &tree),
            &head,
            faulted,
            "which isn't the one asked about",
        ),
        (
            "off",
            word(&aside, &head, &tree),
            &head,
            faulted,
            "which is none of origin's main's first parents",
        ),
        (
            "holds",
            word(&main, &left, &tree),
            &left,
            faulted,
            "which holds the head already",
        ),
        (
            "tree",
            word(&main, &head, &heads),
            &head,
            differs,
            "and the head here; where a run made the tree named",
        ),
        (
            "clash",
            word(&main, &clash, &clashing),
            &clash,
            differs,
            "the two conflict; where a run made the tree named",
        ),
        // Council 000078, B: a git that couldn't say is a refusal,
        // and no yes: the word's main is a whole name of no object,
        // which the first git asked of it leaves on.
        (
            "unheld",
            word(NAMED, &head, &tree),
            &head,
            faulted,
            "wasn't held to git here: git rev-list",
        ),
    ];
    let said: Vec<_> = cases
        .iter()
        .map(|(case, text, head, _, _)| asked(case, &repo, Some(text), head, &main))
        .collect();
    fs::remove_dir_all(&repo).unwrap();
    for (said, (case, _, _, heard, of)) in said.iter().zip(&cases) {
        assert!(
            heard(said, of),
            "the case {case} should hear «{of}» by the kind its row names, and heard: \
             {said:?}"
        );
    }
}

// Council 000079, A: one ask holds a word to git several times, and
// a repository whose own list of attributes couldn't be read was
// told as that by the join's merge and as a fault of the word, the
// word told out, by any git that met it first. Here the word's main
// is no object, so the first git asked leaves on, in a repository
// whose list is a folder: its head is told the list first. Council
// 000080, H and L: what the git said is kept after it, since the word
// may be at fault all the same, as this one is; and the second git
// of an ask, of a head that is no object, is told the same way.
#[test]
fn a_git_that_fails_in_a_repository_that_could_not_be_read_is_told_the_repository_first() {
    let (repo, [_, head, main]) = parted("join-unread");
    let tree = tree_of(&repo, &main, &head);
    let text = word(NAMED, &head, &tree);
    let plain = asked("unread-plain", &repo, Some(&text), &head, &main);
    fs::create_dir_all(repo.join(".git/info/attributes")).unwrap();
    let unread = asked("unread", &repo, Some(&text), &head, &main);
    let lost = word(&main, NAMED, &tree);
    let second = asked("unread-second", &repo, Some(&lost), NAMED, &main);
    fs::remove_dir(repo.join(".git/info/attributes")).unwrap();
    git_in(&repo, &["config", "merge.text.name", "x"]);
    let standing = asked("unread-set", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        faulted(&plain, "wasn't held to git here: git rev-list"),
        "the case's word isn't refused by the first git asked of it where the \
         repository reads, so it shows nothing of what is told where it doesn't: \
         {plain:?}"
    );
    let also = "; git failed on the join.txt as well, which is read again with this mended: git ";
    for (said, git) in [(&unread, "rev-list"), (&second, "merge-base")] {
        let after = format!("{also}{git}");
        assert!(
            matches!(said, Err(Unjoined::Unread(why))
                if why.starts_with("reading ") && why.contains(&after)),
            "a git {git} that failed in a repository whose list of attributes couldn't \
             be read was told as a fault of the join's word, or what it said was \
             thrown away: {said:?}"
        );
    }
    let after = format!("{also}rev-list");
    assert!(
        matches!(&standing, Err(Unjoined::Here(why))
            if why.starts_with("this tree's git sets merge.text.name,") && why.contains(&after)),
        "a git that failed in a repository no plain merge is made in was told as a \
         fault of the join's word, or what it said was thrown away: {standing:?}"
    );
}

#[test]
fn a_join_main_has_since_moved_a_file_of_is_laid_again() {
    let (repo, [_, head, older]) = parted("join-moved");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = laid(&repo, "harness/heads.ts", "c\n");
    let said = asked("moved", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        faulted(&said, "git makes no one tree of origin's main and the head"),
        "a join made before main moved a file of the head's wasn't told to be laid \
         again: {said:?}"
    );
}

#[test]
fn a_join_that_would_land_another_tree_than_the_head_is_laid_again() {
    // Main takes the head's own change by itself, the join is made
    // over that, and main then takes the change back: over the
    // join's main git keeps main's taking back, and over the commit
    // the head left main at it keeps the head's change.
    let (repo, [_, head, _]) = parted("join-lands-other");
    let older = laid(&repo, "harness/heads.ts", "b\n");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = laid(&repo, "harness/heads.ts", "a\n");
    let lands = [tree_of(&repo, &main, &head), {
        let join = commit_of(&repo, &tree, &older, &head).unwrap();
        tree_of(&repo, &main, &join)
    }];
    let said = asked("lands-other", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_ne!(
        lands[0], lands[1],
        "the case makes no two trees of main with the head and with the join"
    );
    assert!(
        faulted(&said, "isn't what it makes of origin's main and the head"),
        "a join whose landing is another tree than the head's wasn't refused as \
         that: {said:?}"
    );
}

#[test]
fn a_main_origins_main_took_in_by_a_side_is_none_of_its_first_parents() {
    let (repo, [left, head, _]) = parted("join-side");
    git_in(&repo, &["checkout", "-q", "-b", "side", &left]);
    let side = laid(&repo, "harness/sides.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    let within = git_in(&repo, &["merge-base", "--is-ancestor", &side, &main]);
    let tree = tree_of(&repo, &side, &head);
    let said = asked(
        "side",
        &repo,
        Some(&word(&side, &head, &tree)),
        &head,
        &main,
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(within, "", "the case's main doesn't hold its side");
    assert!(
        faulted(&said, "which is none of origin's main's first parents"),
        "a main origin's main holds by a side alone was taken for one of its first \
         parents: {said:?}"
    );
}

/// Nine lines of a file, the first and the last as given.
fn lines(first: &str, last: &str) -> String {
    format!("{first}\n2\n3\n4\n5\n6\n7\n8\n{last}\n")
}

/// A repository named for `name` whose head and main each moved
/// another line of the one file `harness/both.ts`: the repository,
/// the head and main.
fn one_file(name: &str) -> (PathBuf, [String; 2]) {
    let repo = scratch(name);
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    laid(&repo, "harness/both.ts", &lines("1", "9"));
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = laid(&repo, "harness/both.ts", &lines("1", "head"));
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid(&repo, "harness/both.ts", &lines("main", "9"));
    (repo, [head, main])
}

/// What a repository's git is set to and what its own list of
/// attributes holds, in a case of a program the join could start:
/// `PROGRAM` stands for one that leaves a trace.
type Named<'a> = (&'a [[&'a str; 2]], &'a str);

/// A repository of [`one_file`] named for `name` with `named` laid in
/// it, after the word of its join was taken: whether git as `words`
/// gives it started the program making the join, then what the join's
/// word is read as and whether that started the program. Nothing of
/// the case is left behind, so a caller asserts after.
fn started_by(
    name: &str,
    (sets, marks): Named<'_>,
    words: fn(&Path) -> std::process::Command,
) -> (bool, Result<Option<Join>, Unjoined>, bool) {
    let (repo, [head, main]) = one_file(name);
    let text = word(&main, &head, &tree_of(&repo, &main, &head));
    let trace = repo.with_extension("started");
    let program = format!("touch '{}'", trace.display());
    for &[key, value] in sets {
        git_in(&repo, &["config", key, &value.replace("PROGRAM", &program)]);
    }
    fs::create_dir_all(repo.join(".git/info")).unwrap();
    fs::write(repo.join(".git/info/attributes"), marks).unwrap();
    let merge = ["merge-tree", "--write-tree", &main, &head];
    let ran = words(&repo).args(merge).output();
    let before = ran.is_ok() && trace.exists();
    let _ = fs::remove_file(&trace);
    let said = asked(name, &repo, Some(&text), &head, &main);
    let after = trace.exists();
    let _ = fs::remove_file(&trace);
    fs::remove_dir_all(&repo).unwrap();
    (before, said, after)
}

// Council 000071, B (F2, F15): the join is merged by words that leave
// the repository's own list of attributes read. A clone that marks a
// file there for a driver its config names had that program started
// by `ready`, with no limit of time, before either plain merge after
// it refused. Council 000074, H: the join's own words are shown to
// start the program, so the refusal is seen to keep something from
// happening; G: the refusal names the one file to take the line out
// of, and isn't said as a fault of the join's word. Council 000077,
// A: the pin of `text` has git look that driver up among the
// repository's own, which the run's words never did, so a driver
// named `text` is started by the join's own merge and by nothing
// before it: what keeps it out is asked beside the merge.
#[test]
fn a_join_is_made_in_no_repository_whose_own_git_starts_a_program_no_pin_reaches() {
    // Council 000080, L: the words the rows are shown to start a
    // program by are built in this file, so they are held to the
    // ones the join is handed where nothing keeps it from them.
    let clean = scratch("join-words");
    let handed = evenly(&clean).map(|git| format!("{git:?}"));
    let copied = format!("{:?}", unasked(&clean));
    fs::remove_dir_all(&clean).unwrap();
    assert_eq!(
        handed,
        Ok(copied),
        "the words this file builds unasked aren't the ones the join is handed, so \
         the rows show nothing of the join's own merge"
    );
    let rows: [(&str, Named<'_>, &str); 2] = [
        (
            "join-named",
            (&[["merge.text.driver", "PROGRAM"]], ""),
            "this tree's git sets merge.text.driver,",
        ),
        (
            "join-marked",
            (&[["merge.probe.driver", "PROGRAM"]], "* merge=probe\n"),
            "this tree's repository marks how a file merges, or whether it is text, in line 1 ",
        ),
    ];
    for (name, named, opens) in rows {
        let (before, said, after) = started_by(name, named, unasked);
        assert!(
            before,
            "{name}: the join's own words started no program here, so the case shows \
             nothing of what its refusal keeps from happening"
        );
        assert_eq!(
            (
                after,
                matches!(&said, Err(Unjoined::Here(why)) if why.starts_with(opens)),
            ),
            (false, true),
            "{name}: a join was merged in a repository whose own git starts a program \
             no pin reaches, so the program was started; or its writer wasn't told, \
             apart from any fault of the join's word, what names it: {said:?}"
        );
    }
}

// Councils 000077, D, and 000078, C: a run's clone sets no key the
// join pins, so what makes git here join the two otherwise than the
// run did is this repository's own config. Main names a file anew and
// the head moves a line of it: a run joins the two, and a repository
// that has git find no renamed file makes no tree of them. Its head
// is told that cause and where to read what is set, and not only that
// the two conflict. Council 000079, C: it is told so apart from a
// fault of the word, which isn't the first thing taken out, and the
// command named reads every config the join's merge reads. Council
// 000080, I and G: the key lies in a file the repository's config
// includes, which a listing of that one file leaves out, beside a
// limit of the looking, which a search for the two keys' own name
// passes over; the command named is run here and names both.
#[test]
fn a_join_this_repositorys_config_makes_otherwise_is_told_what_has_it_so() {
    let repo = scratch("join-unrenamed");
    laid(&repo, "harness/old.ts", &lines("1", "9"));
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = laid(&repo, "harness/old.ts", &lines("1", "head"));
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["mv", "harness/old.ts", "harness/new.ts"]);
    git_in(&repo, &["commit", "-qm", "named anew"]);
    let main = git_in(&repo, &["rev-parse", "main"]);
    let text = word(&main, &head, &tree_of(&repo, &main, &head));
    let made = asked("unrenamed-made", &repo, Some(&text), &head, &main);
    fs::write(repo.join(".git/more"), "[merge]\n\trenames = false\n").unwrap();
    git_in(&repo, &["config", "include.path", "more"]);
    git_in(&repo, &["config", "diff.renameLimit", "7"]);
    git_in(&repo, &["config", "merge.directoryRenames", "conflict"]);
    git_in(&repo, &["config", "status.renames", "false"]);
    let said = asked("unrenamed", &repo, Some(&text), &head, &main);
    let mut read = READ[1..].to_vec();
    read.push(KEYS);
    let named = git_in(&repo, &read);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        made.as_ref().is_ok_and(Option::is_some),
        "the case's join isn't made where the repository sets nothing, so it shows \
         nothing of what a key set there changes: {made:?}"
    );
    let cause = "the two conflict; where a run made the tree named, its git isn't this one \
                 or a config git reads here has it merge otherwise, as by finding no \
                 renamed file or fewer of them, or by placing a file added to a renamed \
                 folder otherwise (merge.renames, diff.renames, merge.renameLimit, \
                 diff.renameLimit, merge.directoryRenames): git config --show-scope \
                 --show-origin --get-regexp '^(merge\\.(directory)?|diff\\.)rename' names \
                 each place that sets one, and the join reads all of them but the \
                 account's and the machine's (global, system)";
    assert!(
        differs(&said, cause),
        "a join a run made, in a repository whose own config has git find no renamed \
         file, was taken, or its head wasn't told what has git here make no tree of \
         the two and where to read it: {said:?}"
    );
    let finds = |ends: &str| named.lines().any(|line| line.ends_with(ends));
    assert!(
        finds("more\tmerge.renames false")
            && finds("diff.renamelimit 7")
            && finds("merge.directoryrenames conflict"),
        "the command the refusal names didn't name a key in a file the config \
         includes with that file, a limit of how many renamed files git looks for, \
         or where a file added to a renamed folder goes, so a head that ran it would \
         take a true word out: {named}"
    );
    // Council 000081, O: the refusal's last step turns on whether the
    // command names anything, so a key no merge reads isn't named.
    assert!(
        !named.contains("status.renames"),
        "the command the refusal names took a key no merge reads for a cause, so a \
         head that ran it would hunt a setting that changes nothing: {named}"
    );
}

/// Nine lines of the file `of`, the first and the last as given and
/// the rest its own, so git pairs it with no other file.
fn nine(of: &str, first: &str, last: &str) -> String {
    format!("{first}\n{of} 2\n{of} 3\n{of} 4\n{of} 5\n{of} 6\n{of} 7\n{of} 8\n{last}\n")
}

// Council 000081, R: the case above sets a limit that changes
// nothing, so nothing held that a limit makes git here join
// otherwise. Main names three files anew and moves a line of each,
// so none is found without looking, and the head moves another line
// of each: with nothing set git makes one tree of the two, and with
// a limit of one it looks for none and makes no tree.
#[test]
fn a_limit_on_renamed_files_this_repository_sets_makes_the_join_otherwise() {
    let repo = scratch("join-limited");
    let files = ["a", "b", "c"];
    for file in files {
        laid(&repo, &format!("harness/{file}.ts"), &nine(file, "1", "9"));
    }
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    for file in files {
        laid(
            &repo,
            &format!("harness/{file}.ts"),
            &nine(file, "1", "head"),
        );
    }
    git_in(&repo, &["checkout", "-q", "main"]);
    for file in files {
        let (old, new) = (
            format!("harness/{file}.ts"),
            format!("harness/new-{file}.ts"),
        );
        git_in(&repo, &["mv", &old, &new]);
        laid(&repo, &new, &nine(file, "main", "9"));
    }
    let head = git_in(&repo, &["rev-parse", "topic"]);
    let main = git_in(&repo, &["rev-parse", "main"]);
    let text = word(&main, &head, &tree_of(&repo, &main, &head));
    let made = asked("limited-made", &repo, Some(&text), &head, &main);
    git_in(&repo, &["config", "merge.renameLimit", "1"]);
    let said = asked("limited", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        made.as_ref().is_ok_and(Option::is_some),
        "the case's join isn't made where the repository sets nothing, so it shows \
         nothing of what a limit set there changes: {made:?}"
    );
    assert!(
        differs(&said, "the two conflict; where a run made the tree named"),
        "a join a run made, in a repository whose own config has git look for one \
         renamed file where three are, was taken, or its head wasn't told that a \
         config here may have git merge otherwise: {said:?}"
    );
}

// Council 000081, Q: a config git can't read stops the read of the
// repository and every git asked of the join's word alike. Told with
// the same line of git's a second time, as git failing «on the
// join.txt as well», it read as a fault of the file.
#[test]
fn a_config_git_cant_read_is_told_once_and_not_as_a_failure_on_the_joins_file() {
    let (repo, [_, head, main]) = parted("join-unconfigured");
    let text = word(&main, &head, &tree_of(&repo, &main, &head));
    fs::write(repo.join(".git/config"), "[core\n").unwrap();
    let said = asked("unconfigured", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    let fatal = "fatal: bad config line 1 in file .git/config";
    assert!(
        matches!(&said, Err(Unjoined::Unread(why))
            if why.matches(fatal).count() == 1 && !why.contains("as well")),
        "a repository whose config git can't read was told that one cause twice, the \
         second time as git failing on the join's file: {said:?}"
    );
}

// Councils 000071, B, 000074, B, and 000075, A and G: the run's own
// words leave two keys to the repository's config, the driver for a
// file nothing marks and whether a merge makes each file anew by its
// filters, and under either the join started a program of the
// clone's. The join is made with both pinned, so no value of either
// is read: each row shows the run's words start its program, and the
// join made here start none and make the tree the run named.
#[test]
fn a_join_starts_no_program_a_repository_names_for_every_file_and_makes_the_runs_tree() {
    const CLEAN: [&str; 2] = ["filter.probe.clean", "PROGRAM"];
    const SMUDGE: [&str; 2] = ["filter.probe.smudge", "PROGRAM"];
    const ANEW: [&str; 2] = ["merge.renormalize", "true"];
    let rows: [(&str, Named<'_>); 4] = [
        (
            "join-defaulted",
            (
                &[
                    ["merge.probe.driver", "PROGRAM"],
                    ["merge.default", "probe"],
                ],
                "",
            ),
        ),
        (
            "join-spaced",
            (
                &[
                    ["merge. text.driver", "PROGRAM"],
                    ["merge.default", " text"],
                ],
                "",
            ),
        ),
        (
            "join-renormalized",
            (&[CLEAN, SMUDGE, ANEW], "* filter=probe\n"),
        ),
        (
            "join-both",
            (
                &[
                    CLEAN,
                    SMUDGE,
                    ANEW,
                    ["merge.probe.driver", "PROGRAM"],
                    ["merge.default", "probe"],
                ],
                "* filter=probe\n",
            ),
        ),
    ];
    for (name, named) in rows {
        let (before, said, after) = started_by(name, named, as_the_run);
        assert!(
            before,
            "{name}: the run's own words started no program here, so the case shows \
             nothing of what the join's pins keep from happening"
        );
        assert_eq!(
            (after, said.as_ref().is_ok_and(Option::is_some)),
            (false, true),
            "{name}: a join started a program its repository names for every file, or \
             wasn't made as the tree the run named, which the pinned merge makes where \
             the run's repository set neither key: {said:?}"
        );
    }
}

#[test]
fn two_that_moved_one_file_apart_are_joined_as_git_joins_them() {
    let (repo, [head, main]) = one_file("join-one-file");
    let tree = tree_of(&repo, &main, &head);
    let said = asked(
        "one-file",
        &repo,
        Some(&word(&main, &head, &tree)),
        &head,
        &main,
    );
    let both = said.as_ref().ok().and_then(Option::as_ref).map(|join| {
        git_in(
            &repo,
            &["show", &format!("{}:harness/both.ts", join.commit)],
        )
    });
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        both,
        Some(lines("main", "head").trim_end().to_owned()),
        "the join of two that moved one file apart doesn't hold both moves: {said:?}"
    );
}
