//! Whether a VM test's pass at a head behind main carries to the merge.
//!
//! A VM test passes only at the head merged, so a head behind main whose
//! `needs` named one took main in and ran it again, and main had moved
//! once more by the time the runs ended: on 7 December a change to the
//! terminal kit spent 16 minutes on `needs` and 17 on its two VM tests
//! at a head that held main, and was refused for being behind it again.
//!
//! Nix says exactly what a VM test is built from. Where a test's
//! derivation at what the head lands as is the very one at the head,
//! it is the same build: nothing main moved reaches it, and its pass at
//! the head stands, which `ready` asks for as of any head (`own.rs`).
//! Where they differ the test is named, and its pass at the head
//! stands all the same while the head is no more than ninety minutes
//! behind main (`STANDS_FOR`): a test of 26 minutes can't pass at the
//! main of the minute while main moves every seven, and on 7 December
//! two changes nearly every crate reads were refused for it through
//! two hours of runs. The net runs the test after the merge and holds
//! a merge it fails at. Past ninety minutes the test runs again at a
//! head that holds main, as before.
//!
//! The derivations are asked of nix in one evaluation a commit, each
//! stopped at five minutes as the builds at the merge are at theirs
//! (`merged.rs`). Whatever nix doesn't say plainly carries nothing, and
//! a nix that was stopped, killed or never ran says to ask again, since
//! it says nothing of the tests.
//!
//! Only the tests `needs` named are asked of: those the change moved
//! from its own base. One that main has since made read the change is
//! not among them, and the net is the first to run it, after the merge,
//! as it is for a head whose `needs` named none.

use std::path::Path;
use std::process::Output;

use super::merged::{Nix, STOPPED, UNRUN, lands_as, stopped_within};
use crate::SYSTEM;
use crate::gated::{Heard, Named};
use crate::state::short;

/// Why a VM test's pass doesn't carry, or a head isn't weighed at the
/// merge at all.
#[derive(Clone, Debug, PartialEq)]
pub struct Uncarried {
    /// What whoever asked is told.
    pub why: String,
    /// Whether nothing is known of the tests, as nix was stopped,
    /// killed or never ran: the ask is made again, where otherwise the
    /// head takes main in.
    pub again: bool,
}

impl Uncarried {
    /// A head that takes main in, for `why`.
    pub fn owed(why: String) -> Self {
        Self { why, again: false }
    }

    /// Say it to whoever asked, and whether that ends the ask: it does
    /// where asking again is the cure, so that is the last thing said.
    pub fn ends_the_ask(&self) -> bool {
        if self.again {
            eprintln!("merge-net: {}", self.why);
        } else {
            eprintln!(
                "merge-net: what main moved isn't weighed at the merge, as {}",
                self.why
            );
        }
        self.again
    }
}

/// Whether a VM test stands before the merge that no pass `ready`
/// asks for speaks for, of a change whose `needs` was `heard` so: any
/// at all where it wasn't heard or its line keeps no names this
/// program can hold, and one it named where the head is `behind` main,
/// whose pass there saw none of main's moves, unless each is `carried`:
/// built at the merge as the head builds it (`carries`), which is
/// asked only then. A head that holds main is what lands, and `ready`
/// asks for each one's pass at the head either way (`own.rs`). Where
/// `carried` couldn't say, nothing is known, and that is given on.
pub fn owes_vm(
    heard: Option<&Heard>,
    behind: bool,
    carried: &dyn Fn(&Named) -> Result<bool, Uncarried>,
) -> Result<bool, Uncarried> {
    let Some(named) = heard.and_then(|heard| heard.named.as_ref()) else {
        return Ok(true);
    };
    let any = !named.whole.is_empty() || !named.subtests.is_empty();
    if behind && any {
        carried(named).map(|carried| !carried)
    } else {
        Ok(false)
    }
}

/// Whether the pass at `commit` of each VM test `named` carries to what
/// it lands on `main` as, saying which way it went, or why nothing is
/// known of it.
pub fn carries(commit: &str, main: &str, named: &Named) -> Result<bool, Uncarried> {
    eprintln!(
        "merge-net: asking nix whether each VM test merge-net needs named is built at the \
         merge as it is at {}, here",
        short(commit)
    );
    carried(commit, at_the_merge(commit, main, named))
}

/// What `carries` makes of what nix `said` of the tests at `commit`,
/// saying which way it went: nothing where each is built the same, or
/// the line for a pass that stands though one isn't. Only a nix that
/// said nothing is given on as that: a test built otherwise at a head
/// long behind main is owed, as it was.
fn carried(commit: &str, said: Result<Option<String>, Uncarried>) -> Result<bool, Uncarried> {
    match said {
        Ok(None) => {
            eprintln!(
                "merge-net: each VM test merge-net needs named is built at the merge as it \
                 is at {}, so its pass there stands",
                short(commit)
            );
            Ok(true)
        }
        Ok(Some(stands)) => {
            eprintln!("merge-net: {stands}");
            Ok(true)
        }
        Err(unsaid) if unsaid.again => Err(unsaid),
        Err(Uncarried { why, .. }) => {
            eprintln!("merge-net: {why}");
            Ok(false)
        }
    }
}

/// Whether each VM test `named` builds, at what `commit` lands on `main`
/// as, as the derivation it is at `commit`, or its pass stands though
/// one doesn't, with the line that says so: why not, where neither
/// holds or nix didn't say.
fn at_the_merge(commit: &str, main: &str, named: &Named) -> Result<Option<String>, Uncarried> {
    let top = crate::git(&["rev-parse", "--show-toplevel"]).map_err(Uncarried::owed)?;
    let nix = || stopped_within(WITHIN);
    let now = crate::state::now();
    at_the_merge_by(&nix, (Path::new("."), &top), (commit, main), named, now)
}

/// How long a VM test's pass at a head stands for though main has
/// since moved what the test is built from, in seconds, from the first
/// merge main made that the head lacks. On 7 December the desktop's
/// pace test took 26 minutes and a merge's build is allowed an hour.
const STANDS_FOR: u64 = 90 * 60;

/// When main made the first merge `commit` lacks, in seconds since the
/// epoch, in the repository at `repo`: none where git didn't say.
fn parted_at(repo: &Path, commit: &str, main: &str) -> Option<u64> {
    let since = format!("{commit}..{main}");
    let asked = ["log", "--first-parent", "--reverse", "--format=%ct", &since];
    let said = crate::git_at(repo, &asked).ok()?;
    said.lines().next()?.trim().parse().ok()
}

/// What comes of a head `commit` whose VM tests main's moves reach, as
/// `moved` says, `behind` main by so many seconds: each pass stands,
/// with the line that says so, while that is within `STANDS_FOR`, and
/// is owed past it, or where git didn't say.
fn stands(commit: &str, moved: &str, behind: Option<u64>) -> Result<Option<String>, Uncarried> {
    let (head, within) = (short(commit), STANDS_FOR / 60);
    let by = |seconds: u64| {
        format!(
            "{moved}; {head} is {} minutes behind origin's main, counted from the first \
             merge it lacks",
            seconds / 60
        )
    };
    match behind {
        Some(seconds) if seconds <= STANDS_FOR => Ok(Some(format!(
            "{}, within the {within} a VM test's pass at the head stands for, so each one's \
             pass there stands, and the net runs them after the merge",
            by(seconds)
        ))),
        Some(seconds) => Err(Uncarried::owed(format!(
            "{}, past the {within} a VM test's pass at the head stands for, so each passes \
             only at a head that holds main",
            by(seconds)
        ))),
        None => Err(Uncarried::owed(format!(
            "{moved}, and git didn't say how long {head} has been behind origin's main, so \
             each passes only at a head that holds main"
        ))),
    }
}

/// How long nix may take to say a commit's derivations, in seconds. On
/// 7 December it took 8 for two VM tests, and the net's own evaluations
/// take about 16, so one past five minutes waits on something that
/// isn't coming.
const WITHIN: &str = "300";

/// As [`at_the_merge`], of the repository `at.0`, whose checkout `nix`
/// reads at `at.1`, for the commit `of.0` and the main `of.1`, asked
/// at `now`, in seconds since the epoch.
fn at_the_merge_by(
    nix: Nix,
    at: (&Path, &str),
    of: (&str, &str),
    named: &Named,
    now: u64,
) -> Result<Option<String>, Uncarried> {
    let ((repo, top), (commit, main)) = (at, of);
    let lands = lands_as(repo, main, commit).map_err(Uncarried::owed)?;
    let tests = tests(named);
    let drvs_at = |rev: &str| drvs(nix, top, rev, &tests);
    let Err(moved) = same(&tests, &drvs_at(commit)?, &drvs_at(&lands)?) else {
        return Ok(None);
    };
    let behind = parted_at(repo, commit, main).map(|at| now.saturating_sub(at));
    stands(commit, &moved, behind)
}

/// The VM tests `named` holds, whole or by subtests, each once.
fn tests(named: &Named) -> Vec<&str> {
    let mut tests: Vec<&str> = named
        .whole
        .iter()
        .chain(&named.subtests)
        .map(String::as_str)
        .collect();
    tests.sort_unstable();
    tests.dedup();
    tests
}

/// What nix is given to say the derivation of each of `tests`, in their
/// order, at `rev`, a commit of the checkout at `top`.
fn drv_args(top: &str, rev: &str, tests: &[&str]) -> Vec<String> {
    let names: Vec<String> = tests.iter().map(|test| format!("\"{test}\"")).collect();
    vec![
        "eval".to_owned(),
        "--json".to_owned(),
        format!("git+file://{top}?rev={rev}#checks.{SYSTEM}"),
        "--apply".to_owned(),
        format!(
            "checks: map (name: checks.${{name}}.drvPath) [ {} ]",
            names.join(" ")
        ),
    ]
}

/// The derivation of each of `tests` at `rev`, in their order, as `nix`
/// says them. A name nix wouldn't read as one is refused unasked, since
/// each is written into what nix evaluates.
fn drvs(nix: Nix, top: &str, rev: &str, tests: &[&str]) -> Result<Vec<String>, Uncarried> {
    let plain = |name: &str| {
        let letters = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        !name.is_empty() && name.chars().all(letters)
    };
    if let Some(odd) = tests.iter().find(|test| !plain(test)) {
        return Err(Uncarried::owed(format!(
            "merge-net needs named the VM test {odd:?}, which nix can't be handed as a name"
        )));
    }
    let unsaid = |why: &str| {
        format!(
            "nix didn't say how {} builds the VM tests merge-net needs named: {why}",
            short(rev)
        )
    };
    let said = listed(nix, &drv_args(top, rev, tests), (WITHIN, OR), &unsaid)?;
    let stored = |drv: &String| {
        let path = Path::new(drv);
        path.starts_with("/nix/store") && path.extension().is_some_and(|kind| kind == "drv")
    };
    if said.len() != tests.len() || !said.iter().all(stored) {
        return Err(Uncarried::owed(unsaid(
            "its answer isn't a derivation for each",
        )));
    }
    Ok(said)
}

/// The list of words `nix` says, `given` what to evaluate under a
/// limit of `bound.0` seconds, or why it said none, worded by
/// `unsaid`. A nix that was stopped, killed or never ran says nothing,
/// so the ask is made again, and `bound.1` names the other way out.
pub(super) fn listed(
    nix: Nix,
    given: &[String],
    bound: (&str, &str),
    unsaid: &dyn Fn(&str) -> String,
) -> Result<Vec<String>, Uncarried> {
    let (within, or) = bound;
    let ran = nix().args(given).output().map_err(|error| Uncarried {
        why: unsaid(&format!(
            "it didn't run here ({error}), {AGAIN} once nix runs{or}"
        )),
        again: true,
    })?;
    if !ran.status.success() {
        let (why, again) = ended(&ran, within, or);
        return Err(Uncarried {
            why: unsaid(&why),
            again,
        });
    }
    serde_json::from_slice(&ran.stdout)
        .map_err(|error| Uncarried::owed(unsaid(&format!("its answer doesn't read: {error}"))))
}

/// What a nix that said nothing of the tests leaves its writer to do.
const AGAIN: &str = "which says nothing of them: ask merge-net ready again";

/// The way out where asking again ends the same each time: a head
/// that holds main is asked for its tests' passes there, and nix for
/// nothing.
const OR: &str = ", or take origin's main in and pass each VM test at that head, which asks \
                  nix nothing";

/// How a nix that `ran` under a limit of `within` seconds and failed
/// ended, for whoever asked, and whether the ask is made again. One
/// stopped at its limit, ended by a signal or never run says nothing
/// of what it was asked, so each says to ask again rather than take
/// main in, and names `or`, the other way out. One that ended by
/// itself gives its last line, each mark a terminal obeys a space,
/// since the tree's own text can write what nix says.
fn ended(ran: &Output, within: &str, or: &str) -> (String, bool) {
    match ran.status.code() {
        Some(code) if STOPPED.contains(&code) => (
            format!("it was stopped, not done within {within} seconds, {AGAIN}{or}"),
            true,
        ),
        Some(code) if UNRUN.contains(&code) => (
            format!("it didn't run here, {AGAIN} once nix runs{or}"),
            true,
        ),
        None => (format!("it was ended by a signal, {AGAIN}{or}"), true),
        Some(_) => {
            let words = String::from_utf8_lossy(&ran.stderr);
            let last = words.lines().rev().find(|line| !line.trim().is_empty());
            let plain = |letter: char| if letter.is_control() { ' ' } else { letter };
            let said = last.map_or_else(
                || "it failed with no word".to_owned(),
                |line| line.trim().chars().map(plain).collect(),
            );
            (said, false)
        }
    }
}

/// Refuses where one of `tests` is another derivation at the merge than
/// at the head, naming each that is.
fn same(tests: &[&str], at_head: &[String], at_merge: &[String]) -> Result<(), String> {
    let both = at_head.iter().zip(at_merge);
    let moved: Vec<&str> = tests
        .iter()
        .zip(both)
        .filter(|(_, (head, merge))| head != merge)
        .map(|(test, _)| *test)
        .collect();
    if moved.is_empty() {
        return Ok(());
    }
    Err(format!(
        "what main moved reaches what these VM tests are built from: {}",
        moved.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    fn named(whole: &[&str], subtests: &[&str]) -> Named {
        let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Named {
            whole: owned(whole),
            subtests: owned(subtests),
        }
    }

    /// A nix that runs `script` in its place.
    fn stand_in(script: &str) -> impl Fn() -> Command {
        move || {
            let mut shell = Command::new("sh");
            shell.args(["-c", script, "nix"]);
            shell
        }
    }

    #[test]
    fn a_pass_carries_where_the_merge_builds_each_test_as_the_head_does() {
        use crate::ready::merged::tests::apart;
        let (repo, main, head) = apart("carried", ("m", "main's\n"), ("h", "the head's\n"));
        // A nix that gives one derivation at the commit named and
        // another at any other: the flake asked of is its third word.
        let apart_at = |rev: &str| {
            format!(
                "case \"$3\" in *rev={rev}#*) echo '[\"/nix/store/a.drv\"]';; \
                 *) echo '[\"/nix/store/b.drv\"]';; esac"
            )
        };
        let carried = |script: &str, commit: &str| {
            let top = repo.display().to_string();
            let named = named(&["vm-a"], &[]);
            // Asked long after main's merge, so no pass stands by its age.
            let nix = stand_in(script);
            at_the_merge_by(&nix, (&repo, &top), (commit, &main), &named, u64::MAX)
        };
        let same = "echo '[\"/nix/store/a.drv\"]'";
        assert_eq!(
            carried(same, &head),
            Ok(None),
            "a test the merge builds as the head does carried no pass"
        );
        let moved = carried(&apart_at(&head), &head);
        assert!(
            moved.as_ref().is_err_and(|said| !said.again
                && said.why.contains("are built from: vm-a; ")
                && said
                    .why
                    .ends_with("so each passes only at a head that holds main")),
            "a test built otherwise away from the head carried its pass, so nix wasn't \
             asked of what the head lands as: {moved:?}"
        );
        assert_eq!(
            carried(&apart_at(&main), &head),
            Ok(None),
            "nix was asked of main, which isn't what the head lands as"
        );
        // Asked as main's merge is made, the pass stands by its age.
        let (named, top) = (named(&["vm-a"], &[]), repo.display().to_string());
        let (moved, now) = (apart_at(&head), crate::state::now());
        let nix = stand_in(&moved);
        let fresh = at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, now);
        assert!(
            matches!(&fresh, Ok(Some(said)) if said.contains("is 0 minutes behind origin's main")),
            "a pass at a head that main moved under as it was asked didn't stand, so git \
             wasn't asked when main made the first merge the head lacks: {fresh:?}"
        );
        let unmerged = carried(same, "no-such-commit");
        assert!(
            unmerged.is_err(),
            "a head git couldn't merge into main carried a pass: {unmerged:?}"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn each_vm_test_needs_named_is_asked_of_once_whole_or_by_subtests() {
        assert_eq!(
            tests(&named(&["vm-b", "vm-a"], &["vm-c", "vm-a"])),
            ["vm-a", "vm-b", "vm-c"],
            "the VM tests asked of aren't each one needs named, once"
        );
    }

    #[test]
    fn nix_is_asked_each_tests_derivation_at_the_commit_in_one_evaluation() {
        assert_eq!(
            drv_args("/a tree", "c1", &["vm-a", "vm-b"]),
            [
                "eval",
                "--json",
                "git+file:///a tree?rev=c1#checks.x86_64-linux",
                "--apply",
                "checks: map (name: checks.${name}.drvPath) [ \"vm-a\" \"vm-b\" ]",
            ],
            "what nix is asked for the VM tests' derivations isn't what reads them"
        );
    }

    #[test]
    fn what_nix_doesnt_say_plainly_carries_nothing() {
        let two = &["vm-a", "vm-b"][..];
        let both = r#"echo '["/nix/store/a-vm-a.drv","/nix/store/b-vm-b.drv"]'"#;
        assert_eq!(
            drvs(&stand_in(both), "/a", "c1", two),
            Ok(vec![
                "/nix/store/a-vm-a.drv".to_owned(),
                "/nix/store/b-vm-b.drv".to_owned()
            ]),
            "the derivations nix said weren't read"
        );
        // What nix does, what was asked, and some of why nothing is read.
        let unsaid = [
            (
                "fails",
                "echo evaluating >&2; echo 'error: no vm-b' >&2; exit 1",
                two,
                "error: no vm-b",
            ),
            ("fails-silent", "exit 1", two, "it failed with no word"),
            (
                "marks",
                "printf 'error: \\033[31mred\\n' >&2; exit 1",
                two,
                "error:  [31mred",
            ),
            (
                "stopped",
                "exit 124",
                two,
                "stopped, not done within 300 seconds, which says nothing of them: ask \
                 merge-net ready again, or take origin's main in and pass each VM test at \
                 that head, which asks nix nothing",
            ),
            ("killed-late", "exit 137", two, "stopped, not done within"),
            (
                "unrun",
                "exit 127",
                two,
                "didn't run here, which says nothing",
            ),
            (
                "killed",
                "kill -9 $$",
                two,
                "ended by a signal, which says nothing",
            ),
            (
                "one-short",
                r#"echo '["/nix/store/a-vm-a.drv"]'"#,
                two,
                "a derivation for each",
            ),
            (
                "no-path",
                r#"echo '["/nix/store/a.drv","vm-b"]'"#,
                two,
                "a derivation for each",
            ),
            (
                "off-store",
                r#"echo '["/nix/store/a.drv","/tmp/b.drv"]'"#,
                two,
                "a derivation for each",
            ),
            ("no-json", "echo /nix/store/a.drv", two, "doesn't read"),
            (
                "odd-name",
                both,
                &["vm-a", "vm\" b"][..],
                "can't be handed as a name",
            ),
            (
                "no-name",
                both,
                &["vm-a", ""][..],
                "can't be handed as a name",
            ),
        ];
        // Only a nix that was stopped, killed or never ran has the ask
        // made again: of any other, main taken in is the cure.
        let again = ["stopped", "killed-late", "unrun", "killed"];
        for (name, script, tests, why) in unsaid {
            let said = drvs(&stand_in(script), "/a", "c1", tests);
            assert!(
                said.as_ref().is_err_and(|said| said.why.contains(why)),
                "{name}: an answer nix didn't give plainly was read, or not said: {said:?}"
            );
            assert_eq!(
                said.is_err_and(|said| said.again),
                again.contains(&name),
                "{name}: whether the ask is made again was misread"
            );
        }
        let unstarted = drvs(&|| Command::new("/no/such/timeout"), "/a", "c1", two);
        assert!(
            unstarted
                .as_ref()
                .is_err_and(|said| said.again && said.why.contains("didn't run here (")),
            "a nix that couldn't be started wasn't told to be asked again: {unstarted:?}"
        );
    }

    #[test]
    fn only_a_nix_that_said_nothing_is_given_on_as_that() {
        let unsaid = Uncarried {
            why: "nix was stopped: ask again".to_owned(),
            again: true,
        };
        let moved = Uncarried::owed("main reached vm-a".to_owned());
        assert_eq!(
            (
                carried("c1", Ok(None)),
                carried("c1", Ok(Some("vm-a's pass stands".to_owned()))),
                carried("c1", Err(moved)),
                carried("c1", Err(unsaid.clone()))
            ),
            (Ok(true), Ok(true), Ok(false), Err(unsaid)),
            "tests built the same, or whose pass stands, carried no pass, one built \
             otherwise wasn't owed, or a nix that said nothing was read as either"
        );
    }

    #[test]
    fn a_head_is_behind_main_from_the_first_merge_main_made_that_it_lacks() {
        use crate::ready::merged::tests::apart;
        use crate::tests::git_in;
        let (repo, first, head) = apart("lacked", ("m", "main's\n"), ("h", "the head's\n"));
        // Git made at the time said, which only its environment sets.
        let made = |when: &str, arguments: &[&str]| {
            let mut git = Command::new("git");
            let git = git.arg("-C").arg(&repo).args(["-c", "user.name=t"]);
            let git = git.args(["-c", "user.email=t@t"]).args(arguments);
            let git = git.env("GIT_CONFIG_GLOBAL", "/dev/null");
            let ran = git.env("GIT_COMMITTER_DATE", when).output().unwrap();
            assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
        };
        // A side branch and two more of main's own, each made long before.
        let empty = ["commit", "-q", "--allow-empty", "-m", "empty"];
        git_in(&repo, &["checkout", "-q", "-b", "side", &first]);
        made("1700000000 +0000", &empty);
        git_in(&repo, &["checkout", "-q", "main"]);
        made("1700001000 +0000", &empty);
        made("1700002000 +0000", &["merge", "-q", "-m", "merge", "side"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let at = git_in(&repo, &["show", "-s", "--format=%ct", &first]);
        assert_eq!(
            parted_at(&repo, &head, &main).map(|at| at.to_string()),
            Some(at),
            "a head wasn't behind main from when main made the first merge it lacks, on \
             main's own line"
        );
        git_in(&repo, &["checkout", "-q", "head"]);
        git_in(&repo, &["merge", "-q", "-m", "main in", &main]);
        assert_eq!(
            (
                parted_at(&repo, "HEAD", &main),
                parted_at(&repo, &head, "none")
            ),
            (None, None),
            "a head that holds main, or a main git doesn't hold, was said to be behind"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_pass_stands_ninety_minutes_behind_main_and_is_owed_past_that() {
        // 7 December: a test of 26 minutes never passed at the main of
        // the minute for a change nearly every crate reads.
        let moved = "main reaches vm-a";
        let came = |behind: Option<u64>| match stands("c1", moved, behind) {
            Ok(Some(said)) => (true, said),
            Ok(None) => (true, String::new()),
            Err(Uncarried { why, again }) => (again, format!("owed: {why}")),
        };
        let (within, past, unsaid) = (
            came(Some(STANDS_FOR)),
            came(Some(STANDS_FOR + 60)),
            came(None),
        );
        assert_eq!(
            within,
            (
                true,
                "main reaches vm-a; c1 is 90 minutes behind origin's main, counted from the \
                 first merge it lacks, within the 90 a VM test's pass at the head stands \
                 for, so each one's pass there stands, and the net runs them after the merge"
                    .to_owned()
            ),
            "a pass ninety minutes behind main didn't stand, or wasn't said to"
        );
        assert!(
            !past.0 && past.1.starts_with("owed: ") && past.1.contains("is 91 minutes behind"),
            "a pass more than ninety minutes behind main stood, or sent its writer to ask \
             again: {past:?}"
        );
        assert!(
            !unsaid.0 && unsaid.1.starts_with("owed: ") && unsaid.1.contains("git didn't say"),
            "a pass stood where git didn't say how far behind main its head is: {unsaid:?}"
        );
    }

    #[test]
    fn only_a_nix_that_said_nothing_ends_the_ask_on_asking_again() {
        let unsaid = Uncarried {
            why: "nix was stopped: ask again".to_owned(),
            again: true,
        };
        assert_eq!(
            (
                unsaid.ends_the_ask(),
                Uncarried::owed("a manifest moved".to_owned()).ends_the_ask()
            ),
            (true, false),
            "a head sent to take main in ended its ask there, or one to ask again went on"
        );
    }

    #[test]
    fn a_test_built_otherwise_at_the_merge_is_named_and_carries_no_pass() {
        let drvs = |names: &[&str]| -> Vec<String> {
            names
                .iter()
                .map(|name| format!("/nix/store/{name}.drv"))
                .collect()
        };
        let tests = ["vm-a", "vm-b", "vm-c"];
        assert_eq!(
            same(&tests, &drvs(&["a", "b", "c"]), &drvs(&["a", "b", "c"])),
            Ok(()),
            "VM tests built the same at the merge as at the head carried no pass"
        );
        let moved = same(&tests, &drvs(&["a", "b", "c"]), &drvs(&["a", "x", "y"]));
        assert_eq!(
            moved,
            Err(
                "what main moved reaches what these VM tests are built from: vm-b, vm-c".to_owned()
            ),
            "a VM test built otherwise at the merge wasn't named, or one built the same was"
        );
    }

    #[test]
    fn a_vm_test_stands_before_the_merge_unless_needs_was_heard_to_name_none() {
        let heard = |named: Option<Named>| Heard {
            head: "h".to_owned(),
            named,
        };
        // What is owed behind main where the merge builds a named test
        // otherwise, behind main where each is carried, and on main,
        // where each named test's pass at the head is asked for.
        let owed = [
            ("never heard", None, (true, true, true)),
            (
                "heard with no names kept",
                Some(heard(None)),
                (true, true, true),
            ),
            (
                "heard to name one whole",
                Some(heard(Some(named(&["vm-a"], &[])))),
                (true, false, false),
            ),
            (
                "heard to name subtests",
                Some(heard(Some(named(&[], &["vm-b"])))),
                (true, false, false),
            ),
            (
                "heard to name none",
                Some(heard(Some(named(&[], &[])))),
                (false, false, false),
            ),
        ];
        for (name, heard, owes) in owed {
            // Nix is asked only of a head behind main, and of names.
            let asked = std::cell::Cell::new(0);
            let carried = |carried: bool| {
                let asked = &asked;
                move |named: &Named| {
                    asked.set(asked.get() + 1);
                    assert!(
                        !named.whole.is_empty() || !named.subtests.is_empty(),
                        "{name}: nix was asked of no VM test"
                    );
                    Ok(carried)
                }
            };
            let unasked = |_: &Named| panic!("{name}: nix was asked of a head on main");
            assert_eq!(
                (
                    owes_vm(heard.as_ref(), true, &carried(false)),
                    owes_vm(heard.as_ref(), true, &carried(true)),
                    owes_vm(heard.as_ref(), false, &unasked)
                ),
                (Ok(owes.0), Ok(owes.1), Ok(owes.2)),
                "whether a VM test stands before the merge of a head behind main, of one \
                 whose tests the merge builds the same, and of one on main, was misread \
                 for a needs {name}"
            );
            assert_eq!(
                asked.get(),
                if owes.0 == owes.1 { 0 } else { 2 },
                "{name}: nix was asked where no VM test was named, or not asked where one was"
            );
        }
        let unsaid = Uncarried {
            why: "nix was stopped".to_owned(),
            again: true,
        };
        let one = heard(Some(named(&["vm-a"], &[])));
        assert_eq!(
            owes_vm(Some(&one), true, &|_| Err(unsaid.clone())),
            Err(unsaid.clone()),
            "a nix that said nothing of a named VM test was read as saying it is owed or not"
        );
    }
}
