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
//! Where they differ the test is named, and runs again at a head that
//! holds main, as before.
//!
//! The derivations are asked of nix in one evaluation a commit, each
//! stopped at five minutes as the builds at the merge are at fifteen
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
use crate::gated::Named;
use crate::state::short;

/// Whether each VM test `named` builds, at what `commit` lands on `main`
/// as, as the derivation it is at `commit`: why not, where one doesn't
/// or nix didn't say.
pub fn at_the_merge(commit: &str, main: &str, named: &Named) -> Result<(), String> {
    let top = crate::git(&["rev-parse", "--show-toplevel"])?;
    let nix = || stopped_within(WITHIN);
    at_the_merge_by(&nix, (Path::new("."), &top), (commit, main), named)
}

/// How long nix may take to say a commit's derivations, in seconds. On
/// 7 December it took 8 for two VM tests, and the net's own evaluations
/// take about 16, so one past five minutes waits on something that
/// isn't coming.
const WITHIN: &str = "300";

/// As [`at_the_merge`], of the repository `at.0`, whose checkout `nix`
/// reads at `at.1`, for the commit `of.0` and the main `of.1`.
fn at_the_merge_by(
    nix: Nix,
    at: (&Path, &str),
    of: (&str, &str),
    named: &Named,
) -> Result<(), String> {
    let ((repo, top), (commit, main)) = (at, of);
    let lands = lands_as(repo, main, commit)?;
    let tests = tests(named);
    let drvs_at = |rev: &str| drvs(nix, top, rev, &tests);
    same(&tests, &drvs_at(commit)?, &drvs_at(&lands)?)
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
fn drvs(nix: Nix, top: &str, rev: &str, tests: &[&str]) -> Result<Vec<String>, String> {
    let plain = |name: &str| {
        let letters = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        !name.is_empty() && name.chars().all(letters)
    };
    if let Some(odd) = tests.iter().find(|test| !plain(test)) {
        return Err(format!(
            "merge-net needs named the VM test {odd:?}, which nix can't be handed as a name"
        ));
    }
    let unsaid = |why: &str| {
        format!(
            "nix didn't say how {} builds the VM tests merge-net needs named: {why}",
            short(rev)
        )
    };
    let ran = nix()
        .args(drv_args(top, rev, tests))
        .output()
        .map_err(|error| unsaid(&format!("it didn't run: {error}")))?;
    if !ran.status.success() {
        return Err(unsaid(&ended(&ran)));
    }
    let said: Vec<String> = serde_json::from_slice(&ran.stdout)
        .map_err(|error| unsaid(&format!("its answer doesn't read: {error}")))?;
    let stored = |drv: &String| {
        let path = Path::new(drv);
        path.starts_with("/nix/store") && path.extension().is_some_and(|kind| kind == "drv")
    };
    if said.len() != tests.len() || !said.iter().all(stored) {
        return Err(unsaid("its answer isn't a derivation for each"));
    }
    Ok(said)
}

/// How a nix that `ran` and failed ended, for whoever asked. One
/// stopped at its limit, ended by a signal or never run says nothing of
/// the tests, so each says to ask again rather than take main in. One
/// that ended by itself gives its last line, each mark a terminal obeys
/// a space, since the tree's own text can write what nix says.
fn ended(ran: &Output) -> String {
    let again = "which says nothing of them: ask merge-net ready again";
    match ran.status.code() {
        Some(code) if STOPPED.contains(&code) => {
            format!("it was stopped, not done within {WITHIN} seconds, {again}")
        }
        Some(code) if UNRUN.contains(&code) => {
            format!("it didn't run here, {again} once nix runs")
        }
        None => format!("it was ended by a signal, {again}"),
        Some(_) => {
            let words = String::from_utf8_lossy(&ran.stderr);
            let last = words.lines().rev().find(|line| !line.trim().is_empty());
            let plain = |letter: char| if letter.is_control() { ' ' } else { letter };
            last.map_or_else(
                || "it failed with no word".to_owned(),
                |line| line.trim().chars().map(plain).collect(),
            )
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
        "what main moved reaches what these VM tests are built from, so each passes only at \
         a head that holds main: {}",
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
            at_the_merge_by(&stand_in(script), (&repo, &top), (commit, &main), &named)
        };
        let same = "echo '[\"/nix/store/a.drv\"]'";
        assert_eq!(
            carried(same, &head),
            Ok(()),
            "a test the merge builds as the head does carried no pass"
        );
        let moved = carried(&apart_at(&head), &head);
        assert!(
            moved
                .as_ref()
                .is_err_and(|said| said.ends_with("holds main: vm-a")),
            "a test built otherwise away from the head carried its pass, so nix wasn't \
             asked of what the head lands as: {moved:?}"
        );
        assert_eq!(
            carried(&apart_at(&main), &head),
            Ok(()),
            "nix was asked of main, which isn't what the head lands as"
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
                "stopped, not done within 300 seconds, which says nothing of them: ask",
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
        for (name, script, tests, why) in unsaid {
            let said = drvs(&stand_in(script), "/a", "c1", tests);
            assert!(
                said.as_ref().is_err_and(|said| said.contains(why)),
                "{name}: an answer nix didn't give plainly was read, or not said: {said:?}"
            );
        }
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
                "what main moved reaches what these VM tests are built from, so each passes \
                 only at a head that holds main: vm-b, vm-c"
                    .to_owned()
            ),
            "a VM test built otherwise at the merge wasn't named, or one built the same was"
        );
    }
}
