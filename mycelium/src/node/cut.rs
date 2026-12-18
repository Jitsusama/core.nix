//! A start's own tree, cut for the zone it carries before it begins.
//!
//! The person's sprout from a zone of a many-zoned repository's checkout
//! on their own machine went to a room, where the zone isn't checked
//! out: its session was told the zone and began beside it, in a tree
//! with nothing of it. A session told to cut a tree of its own first
//! must find that repository's tools on the room, and a cold cut there
//! takes minutes. So a room declaring how to cut a tree
//! ([`crate::declared::Trees`]) cuts one for the zone a
//! start carries ([`crate::wire::Start::zone`]) before its command runs,
//! within the same launcher and as the same account as the command, and
//! the command begins in the zone's folder within it. A cut that fails
//! says why and leaves the command to begin where it would have, since a
//! session in the wrong folder can still cut a tree, where one that never
//! began can't. A start held strict that is at home for want of a
//! folder, naming none or one that isn't there, is one that doesn't:
//! it would have begun where its launcher did, the sessions' home,
//! which is no place of its work, so its command isn't run at all
//! (KP0L6A 855a6a07), at its first run or at one after a park. An
//! agent's start at home so is the other: a lane there works in no
//! tree and holds a seat's time, so it runs nothing either (KP0L6A
//! ac362be4). The person's own, and a relay taken as theirs, begins
//! where it would have, as above, unless its command's own words
//! resume a session: begun where it stood, pi would find the session's
//! log under another folder and ask, of a terminal nobody may be at,
//! whether to fork it there, so the seat would sit on that question.
//! Such a command isn't run either, whoever asked it, at its first run
//! or at one after a park (a lead's order of 9 December 2026). But a
//! session that itself began where it stood, its first cut having
//! failed, keeps its log under that folder, and must wake there: so
//! a run that begins with no tree has its hold marked, once, by
//! asking its node (`mycelium holds self stood`), and a run its
//! holder tells so (`MYCELIUM_STOOD`, [`crate::hold::stood`]) cuts
//! nothing and runs its command where it stands, a resume among them.
//! Once marked a hold cuts no tree again, for a command named afresh
//! either: nothing takes the mark back, since a taking back that
//! failed would leave a session begun in a tree to resume outside it
//! (a lead's ruling of 10 December 2026).
//!
//! Long because its tests, two thirds of it, each run a start's words
//! for real and read where its command began and what it said.

use std::path::{Component, Path};
use std::time::Duration;

use super::tree_again::Tree;
use crate::declared::Declared;
use crate::wire::Start;

pub(in crate::node) mod of;

/// How much longer a sprout carrying a zone waits for its session to be
/// present than one carrying none, since an agents' machine cuts its tree
/// before pi starts: a cold cut of a many-zoned repository's zone on a
/// machine took about three minutes.
const CUT_WITHIN: Duration = Duration::from_secs(180);

/// How long a sprout's start waits for its session to be present, given
/// it waits `patience` for one carrying no zone ([`CUT_WITHIN`]).
pub(super) fn waits_for(start: &Start, patience: Duration) -> Duration {
    if start.zone.is_some() {
        patience + CUT_WITHIN
    } else {
        patience
    }
}

/// The shell words that cut a tree and begin in it, given what they do
/// `$first` and what they do `$otherwise`, where the program fails or
/// prints no folder they enter: one cut and one close, so the two
/// kinds differ in those alone and what proves one's cut and command
/// proves the other's.
macro_rules! cuts_or {
    ($first:literal, $otherwise:literal) => {
        concat!(
            $first,
            "here=$(\"$1\" \"$2\" \"$3\" </dev/null) && [ \"${here#/}\" != \"$here\" ] \
             && cd -P -- \"$here\" || ",
            $otherwise,
            "; shift 3; exec \"$@\""
        )
    };
}

/// The shell words that cut a tree and begin in it: given the cut's
/// program, the tree's name and the zone, then the command, they run the
/// program, enter the folder it printed and run the command there; or,
/// where it fails or prints none, say so and run the command where they
/// began, unless one of the command's own words is `--session` or
/// opens `--session=`, which resumes a session: then they say so last
/// and end badly, running no command. Only a whole word is read, so a
/// script that holds the word, as a carried session's arrival does, is
/// run as any other; nor is `--session-id`, which begins a session.
/// The folder is entered where it ends, never by a link on the
/// way, as a sprout's is, and the zone is said as given, never read for
/// escapes as some `echo`s do. The program reads nothing from the
/// session's terminal, where nobody may be to answer what it asks, and
/// only a whole folder it prints is entered, never one found through
/// `CDPATH`. Told their hold is marked as begun with no tree, in a
/// `MYCELIUM_STOOD` that isn't empty, they run no program and enter
/// nothing: the command is run where they began, whatever its words.
/// And where they run a command with no tree cut, they first ask
/// `mycelium holds self stood`, by their path, once, reading and
/// saying nothing of it: an ask that fails leaves the run as it was.
const CUTS_AND_ENTERS: &str = cuts_or!(
    "[ -z \"${MYCELIUM_STOOD:-}\" ] || { shift 3; exec \"$@\"; }; ",
    "{ for word in \"$@\"; do case $word in --session | --session=*) printf 'mycelium: no \
     tree was cut for %s, so the session it resumes begins nowhere\\n' \"$3\" >&2; exit 1 ;; \
     esac; done; printf 'mycelium: no tree was cut for %s, so it begins in %s\\n' \"$3\" \
     \"$PWD\" >&2; mycelium holds self stood </dev/null >/dev/null 2>&1 || :; }"
);

/// As [`CUTS_AND_ENTERS`], for a start with nowhere else to begin:
/// where the program fails or prints no folder they enter, they say so
/// last and end badly, running no command. They heed no mark: at
/// home such a start runs nothing, whatever its hold is told.
const CUTS_OR_ENDS: &str = cuts_or!(
    "",
    "{ printf 'mycelium: no tree was cut for %s, so it begins nowhere\\n' \"$3\" >&2; exit 1; }"
);

/// The words each run of a start carrying `zone` goes `within`, as
/// `declared` has it: a launcher's, then, where the machine declares how
/// to cut a tree and `zone` is one ([`is_a_zone`]), the words that cut a
/// tree of its own and begin in it ([`CUTS_AND_ENTERS`]): named
/// afresh, or by the name `kept` where the node begins again a
/// session that ran in a tree ([`super::tree_again`]), so the cut
/// takes up the tree that stands. No other word names a tree, and
/// nothing else writes the cut's words. It answers beside them the
/// tree they cut, for the node to keep with the lines of its holds
/// ([`super::tree_again`]). Every run goes within them, the first and
/// each after a park, so the command pi names for its next begins in the
/// tree too, the cut taking up the tree it cut before by its name. Only
/// a start `launched` within this machine's launcher cuts one, so the cut
/// runs in the fence that launcher keeps; any other, one pi fences
/// itself among them, runs its first words in none. One with `nowhere`
/// else to begin, held strict or an agent's and at home for want of a
/// folder, runs no command where no tree is cut ([`CUTS_OR_ENDS`]), at
/// any run of it; any other begins where it would have, but for a run
/// of it that resumes a session ([`CUTS_AND_ENTERS`]). One whose tree
/// isn't cut, held strict and naming a sprout's own folder, goes
/// within the words that make that folder, where the launcher runs it
/// as another account (`runs_as`) and this machine declares how
/// ([`within_own`]). Last it answers the folder those words make,
/// named within its sessions' home as the start names it, where they
/// make one: what the start's asker is answered it begins in.
pub(super) fn within_as_declared(
    declared: Option<&Declared>,
    (start, nowhere): (&Start, bool),
    (within, launched, runs_as): (Vec<String>, bool, Option<u32>),
    kept: Option<&str>,
) -> (Vec<String>, Option<Tree>, Option<std::path::PathBuf>) {
    let Some((cut, zone, of)) = cuts_for(declared, start.zone.as_deref(), launched) else {
        let (within, own) = within_own(declared, start, runs_as, within);
        return (within, None, own.map(Path::to_owned));
    };
    let name = kept.map_or_else(crate::sprout::sprout_id, str::to_owned);
    let words = [CUTS_AND_ENTERS, CUTS_OR_ENDS][usize::from(nowhere)];
    let cutting = cut_by(words, (cut, &name, zone), &[]);
    let within = within.into_iter().chain(cutting).collect();
    (within, Some(of.named(name)), None)
}

/// Whether a start carrying `zone` has its tree cut, as
/// [`within_as_declared`] cuts one, so it needs none of the folders its
/// asker named: the cut gives it the one it works in.
pub(super) fn cuts_a_tree(
    declared: Option<&Declared>,
    zone: Option<&Path>,
    launched: bool,
) -> bool {
    cuts_for(declared, zone, launched).is_some()
}

/// The program `declared` cuts a tree with, the word it is given and
/// what that asks a tree of ([`of::of`]), where it cuts one.
fn cuts_for<'a>(
    declared: Option<&'a Declared>,
    zone: Option<&'a Path>,
    launched: bool,
) -> Option<(&'a Path, &'a Path, of::CutOf)> {
    let trees = declared.and_then(|declared| declared.trees.as_ref())?;
    let of = zone.and_then(of::of)?;
    launched.then_some((of::program(trees, &of)?, zone?, of))
}

/// `command`, begun in a tree called `name` that `cut` cuts for `zone`
/// ([`CUTS_AND_ENTERS`]), through `sh` on the account's own path.
#[cfg(test)]
pub(super) fn begun_in_a_tree_cut(
    cut: &Path,
    name: &str,
    zone: &Path,
    command: &[String],
) -> Vec<String> {
    cut_by(CUTS_AND_ENTERS, (cut, name, zone), command)
}

/// `command` behind the shell `words` that cut a tree called `name` by
/// `cut` for `zone`, through `sh` on the account's own path.
fn cut_by(words: &str, (cut, name, zone): (&Path, &str, &Path), command: &[String]) -> Vec<String> {
    ["sh", "-c", words, "cut"]
        .into_iter()
        .map(str::to_owned)
        .chain([
            cut.display().to_string(),
            name.to_owned(),
            zone.display().to_string(),
        ])
        .chain(command.iter().cloned())
        .collect()
}

/// The shell words that make a sprout's own folder and begin in it:
/// given the program that makes one and the sprout's name, then the
/// command, they run the program, enter the folder it printed where
/// that is a whole path, and run the command there; or, where it
/// fails or prints none, say so and run the command where they began,
/// which is where it began before a machine declared the program. The
/// program reads nothing from the session's terminal. The folder is
/// entered where it ends: a link in what the program printed is
/// followed, so it is the program that must make each part itself
/// and follow none.
const OWN_AND_ENTERS: &str = "here=$(\"$1\" \"$2\" </dev/null) && [ \"${here#/}\" != \"$here\" ] \
     && cd -P -- \"$here\" || printf 'mycelium: no folder of its own was made for %s, so it \
     begins in %s\\n' \"$2\" \"$PWD\" >&2; shift 2; exec \"$@\"";

/// The words a start asked for no repository goes `within`, where a
/// launcher runs it as another account than this node's (`runs_as`),
/// whose home this node can't write: that launcher's, then, where the
/// machine declares a program that makes a sprout's own folder
/// ([`crate::declared::Trees::own`]), the words that run it for the
/// sprout whose own folder `start` names, held strict
/// ([`crate::sprout::own_id`]), and begin in the folder it makes
/// ([`OWN_AND_ENTERS`]). They are `sh -c WORDS own PROGRAM NAME`, the
/// shape of a cut's with `own` for `cut`, since a launcher that runs
/// its sessions afresh reads them by their place and makes the folder
/// itself. A machine that declares none, a start that names no folder
/// of its own, and one this node's own account runs, whose folder the
/// node makes, go within the launcher's words alone, as before.
/// Beside the words it answers the folder `start` names, where they
/// make it: the one the program is to make, which the node can't
/// look at, so it is answered whether or not the program then makes
/// it.
pub(super) fn within_own<'a>(
    declared: Option<&Declared>,
    start: &'a Start,
    runs_as: Option<u32>,
    within: Vec<String>,
) -> (Vec<String>, Option<&'a Path>) {
    let folder = start.folder.as_deref().filter(|_| start.strict);
    let named = folder.and_then(crate::sprout::own_id);
    let own = declared
        .and_then(|declared| declared.trees.as_ref())
        .and_then(|trees| trees.own.as_deref());
    let node = rustix::process::geteuid().as_raw();
    match (own, named, runs_as) {
        (Some(own), Some(named), Some(theirs)) if theirs != node => {
            let within = within
                .into_iter()
                .chain(["sh", "-c", OWN_AND_ENTERS, "own"].map(str::to_owned))
                .chain([own.display().to_string(), named.to_owned()])
                .collect();
            (within, folder)
        }
        _ => (within, None),
    }
}

/// Whether `zone` names a zone a cut may be given: a path within the
/// checkout, of plain parts, none of which reads as an option or holds a
/// control character.
pub(super) fn is_a_zone(zone: &Path) -> bool {
    // Spelled as its parts are, so the cut is given what was judged.
    let spelled = zone.components().collect::<std::path::PathBuf>();
    zone.components().next().is_some()
        && spelled.as_os_str() == zone.as_os_str()
        && zone.components().all(|part| {
            let Component::Normal(part) = part else {
                return false;
            };
            // Plain words alone, so the cut never meets a glob, a
            // pathspec's magic or a shell's quoting.
            part.to_str().is_some_and(|part| {
                !part.starts_with('-')
                    && part
                        .chars()
                        .all(|one| one.is_ascii_alphanumeric() || matches!(one, '-' | '_' | '.'))
            })
        })
}
#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    use super::*;
    use crate::stand_in::in_no_hold;

    /// What a start with nowhere else to begin says last where no tree
    /// is cut for its zone.
    const NOWHERE: &str = "mycelium: no tree was cut for areas/rows, so it begins nowhere";

    /// What `command`, begun in a tree `cut` cuts, said on stdout and
    /// stderr, run from `began`.
    fn ran(began: &Path, cut: &Path, command: &[&str]) -> (String, String) {
        let command: Vec<String> = command.iter().map(|&word| word.to_owned()).collect();
        let words =
            begun_in_a_tree_cut(cut, "sprout-1-0a1b2c3d", Path::new("areas/rows"), &command);
        let (program, arguments) = words.split_first().expect("a program");
        let out = in_no_hold(Command::new(program).args(arguments))
            .current_dir(began)
            .output()
            .expect("it runs");
        assert!(out.status.success(), "the command's own end: {out:?}");
        (
            String::from_utf8(out.stdout).expect("text"),
            String::from_utf8(out.stderr).expect("text"),
        )
    }

    /// As [`ran`], for a start with nowhere else to begin: whether its
    /// words ended well too.
    fn ran_or_ended(began: &Path, cut: &Path, command: &[&str]) -> (bool, String, String) {
        let command: Vec<String> = command.iter().map(|&word| word.to_owned()).collect();
        let zone = Path::new("areas/rows");
        let words = cut_by(CUTS_OR_ENDS, (cut, "sprout-1-0a1b2c3d", zone), &command);
        let (program, arguments) = words.split_first().expect("a program");
        let out = in_no_hold(Command::new(program).args(arguments))
            .current_dir(began)
            .output()
            .expect("it runs");
        (
            out.status.success(),
            String::from_utf8(out.stdout).expect("text"),
            String::from_utf8(out.stderr).expect("text"),
        )
    }

    #[test]
    fn a_start_carrying_a_zone_begins_in_the_tree_cut_for_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let cut = began.join("cut");
        crate::stand_in::program(
            &cut,
            "#!/bin/sh\nmkdir -p \"$PWD/w-$1/src/$2\" && echo \"$PWD/w-$1/src/$2\"\n",
        );
        let (out, err) = ran(
            &began,
            &cut,
            &["sh", "-c", "pwd; echo \"$1\"", "pi", "the words"],
        );
        assert_eq!(
            out,
            format!(
                "{}\nthe words\n",
                began.join("w-sprout-1-0a1b2c3d/src/areas/rows").display()
            ),
            "it begins in the zone's folder within the tree, its own words whole: {err}"
        );
        assert_eq!(err, "", "saying nothing more");
        // One with nowhere else to begin begins there alike.
        let (well, out, err) = ran_or_ended(
            &began,
            &cut,
            &["sh", "-c", "pwd; echo \"$1\"", "pi", "the words"],
        );
        assert_eq!(
            (well, out, err),
            (
                true,
                format!(
                    "{}\nthe words\n",
                    began.join("w-sprout-1-0a1b2c3d/src/areas/rows").display()
                ),
                String::new()
            ),
            "one with nowhere else begins in its tree too, its words whole"
        );
    }

    // A session sprouted begins where its folder was judged, never by a
    // name that leads elsewhere, so a tree printed by way of a link is
    // entered where the link ends.
    #[test]
    fn a_tree_printed_through_a_link_is_entered_where_it_ends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        fs::create_dir_all(began.join("trees/w-sprout-1-0a1b2c3d/src/areas/rows")).expect("a tree");
        std::os::unix::fs::symlink(began.join("trees"), began.join("linked")).expect("a link");
        let cut = began.join("cut");
        crate::stand_in::program(&cut, "#!/bin/sh\necho \"$PWD/linked/w-$1/src/$2\"\n");
        let (out, err) = ran(&began, &cut, &["sh", "-c", "echo \"$PWD\""]);
        assert_eq!(
            out,
            format!(
                "{}\n",
                began
                    .join("trees/w-sprout-1-0a1b2c3d/src/areas/rows")
                    .display()
            ),
            "where the link leads, not by it: {err}"
        );
    }

    #[test]
    fn a_cut_that_fails_says_why_and_begins_where_it_would_have() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        for (named, cutting) in [
            (
                "failing",
                "#!/bin/sh\necho 'no room for a tree' >&2\nexit 3\n",
            ),
            ("printing nothing", "#!/bin/sh\nexit 0\n"),
            ("printing no folder", "#!/bin/sh\necho /nowhere/at/all\n"),
            (
                "printing a folder not whole",
                "#!/bin/sh\nmkdir -p relative && echo relative\n",
            ),
        ] {
            let cut = began.join(named.replace(' ', "-"));
            crate::stand_in::program(&cut, cutting);
            let (out, err) = ran(&began, &cut, &["pwd"]);
            assert_eq!(
                out,
                format!("{}\n", began.display()),
                "{named}: where it began"
            );
            assert!(
                err.contains("areas/rows") && err.contains("no tree was cut"),
                "{named}: saying none was cut for its zone: {err}"
            );
            let (well, out, err) = ran_or_ended(&began, &cut, &["pwd"]);
            assert_eq!(
                (well, out.as_str(), err.lines().next_back()),
                (false, "", Some(NOWHERE)),
                "{named}: one with nowhere else runs nothing, saying so last: {err}"
            );
        }
        let missing = began.join("never-installed");
        let (out, err) = ran(&began, &missing, &["pwd"]);
        assert_eq!(
            out,
            format!("{}\n", began.display()),
            "a cut that isn't there"
        );
        assert!(err.contains("no tree was cut"), "{err}");
        let (well, out, err) = ran_or_ended(&began, &missing, &["pwd"]);
        assert_eq!(
            (well, out.as_str(), err.lines().next_back()),
            (false, "", Some(NOWHERE)),
            "nor does one with nowhere else, where the cut isn't there: {err}"
        );
    }

    /// As [`ran`], for a command that may run nothing: whether its
    /// words ended well too.
    fn ran_or_not(began: &Path, cut: &Path, command: &[&str]) -> (bool, String, String) {
        let command: Vec<String> = command.iter().map(|&word| word.to_owned()).collect();
        let words =
            begun_in_a_tree_cut(cut, "sprout-1-0a1b2c3d", Path::new("areas/rows"), &command);
        let (program, arguments) = words.split_first().expect("a program");
        let out = in_no_hold(Command::new(program).args(arguments))
            .current_dir(began)
            .output()
            .expect("it runs");
        (
            out.status.success(),
            String::from_utf8(out.stdout).expect("text"),
            String::from_utf8(out.stderr).expect("text"),
        )
    }

    /// What a command that resumes a session says last where no tree
    /// is cut for its zone.
    const RESUMES_NOWHERE: &str =
        "mycelium: no tree was cut for areas/rows, so the session it resumes begins nowhere";

    // A lead's order of 9 December 2026: a command that resumes a
    // session ran where it stood when its tree's cut failed, at its
    // first run or at one after a park. Pi found the session's log
    // under another folder there and asked, of a terminal nobody was
    // at, whether to fork it into this one, so the seat sat on that
    // question. It runs nothing and says why last, whoever asked it.
    #[test]
    fn a_resume_whose_tree_isnt_cut_runs_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let cut = began.join("cut");
        crate::stand_in::program(&cut, "#!/bin/sh\necho 'no room for a tree' >&2\nexit 3\n");
        for resuming in [
            ["sh", "-c", "echo ran", "pi", "--session", "s-1"].as_slice(),
            ["sh", "-c", "echo ran", "pi", "--session=s-1"].as_slice(),
            [
                "sh",
                "-c",
                "echo ran",
                "pi",
                "--model",
                "m",
                "--session",
                "s-1",
            ]
            .as_slice(),
        ] {
            let (well, out, err) = ran_or_not(&began, &cut, resuming);
            assert_eq!(
                (well, out.as_str(), err.lines().next_back()),
                (false, "", Some(RESUMES_NOWHERE)),
                "{resuming:?} runs nothing, saying so last: {err}"
            );
        }
    }

    // What stays as it was: a resume whose tree is cut begins in it, a
    // command that resumes nothing begins where it stood when the cut
    // fails, and so does one whose script only holds the word, as a
    // carried session's arrival does, which lays its own folder.
    #[test]
    fn a_resume_begins_in_its_tree_and_a_scripts_words_resume_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let cut = began.join("cut");
        crate::stand_in::program(
            &cut,
            "#!/bin/sh\nmkdir -p \"$PWD/w-$1/src/$2\" && echo \"$PWD/w-$1/src/$2\"\n",
        );
        let resuming = ["sh", "-c", "pwd", "pi", "--session", "s-1"];
        let (well, out, err) = ran_or_not(&began, &cut, &resuming);
        assert_eq!(
            (well, out, err),
            (
                true,
                format!(
                    "{}\n",
                    began.join("w-sprout-1-0a1b2c3d/src/areas/rows").display()
                ),
                String::new()
            ),
            "a resume whose tree is cut begins in it"
        );
        let failing = began.join("failing");
        crate::stand_in::program(&failing, "#!/bin/sh\nexit 3\n");
        for fresh in [
            ["sh", "-c", "pwd", "pi"].as_slice(),
            [
                "sh",
                "-c",
                "pwd; : exec pi --session \"$1\"",
                "pi-carry",
                "s-1",
            ]
            .as_slice(),
            ["sh", "-c", "pwd", "pi", "--session-id", "s-1"].as_slice(),
        ] {
            let (well, out, err) = ran_or_not(&began, &failing, fresh);
            assert_eq!(
                (well, out),
                (true, format!("{}\n", began.display())),
                "{fresh:?} begins where it stood: {err}"
            );
            assert!(
                err.contains("so it begins in") && !err.contains("nowhere"),
                "{fresh:?} says where it begins: {err}"
            );
        }
    }

    /// What `words` did, run from `began` as their holder runs them:
    /// told its hold is marked as begun with no tree as `stood` says,
    /// where it says anything, with a stand-in `mycelium` first on
    /// their path that keeps each ask of it, a line each ([`asked`]),
    /// then says a word on each stream and fails, as a node that
    /// refuses does: the words are to show none of it.
    fn held(began: &Path, words: &[String], stood: Option<&str>) -> (bool, String, String) {
        let bin = began.join("bin");
        fs::create_dir_all(&bin).expect("a folder of programs");
        crate::stand_in::program(
            &bin.join("mycelium"),
            &format!(
                "#!/bin/sh\necho \"$*\" >> '{}'\necho {STAND_IN_SAID}\n\
                 echo {STAND_IN_SAID} >&2\nexit 1\n",
                began.join("asked").display()
            ),
        );
        let path = std::env::var("PATH").unwrap_or_default();
        let (program, arguments) = words.split_first().expect("a program");
        let mut running = Command::new(program);
        in_no_hold(running.args(arguments))
            .current_dir(began)
            .env("PATH", format!("{}:{path}", bin.display()));
        if let Some(stood) = stood {
            running.env("MYCELIUM_STOOD", stood);
        }
        let out = running.output().expect("it runs");
        (
            out.status.success(),
            String::from_utf8(out.stdout).expect("text"),
            String::from_utf8(out.stderr).expect("text"),
        )
    }

    /// What the stand-in `mycelium` of [`held`] says on each stream.
    const STAND_IN_SAID: &str = "stand-in-refuses";

    /// What the stand-in `mycelium` of [`held`] was asked in `began`.
    fn asked(began: &Path) -> String {
        fs::read_to_string(began.join("asked")).unwrap_or_default()
    }

    /// `command`, begun in a tree `cut` cuts, as [`ran`] words it.
    fn cutting(cut: &Path, command: &[&str]) -> Vec<String> {
        let command: Vec<String> = command.iter().map(|&word| word.to_owned()).collect();
        begun_in_a_tree_cut(cut, "sprout-1-0a1b2c3d", Path::new("areas/rows"), &command)
    }

    /// A command that resumes a session and says where it runs.
    const RESUMES: [&str; 6] = ["sh", "-c", "pwd", "pi", "--session", "s-1"];

    // A lead's ruling of 10 December 2026: a start whose first cut
    // failed began where it stood, and once a resume was refused a
    // failed cut its session ended at its first wake, the cut failing
    // still. The words can't mark the hold themselves: on a room they
    // run as an account that may not write the folder of holds. So a
    // run that begins with no tree asks its node to, once, as a
    // session there asks to be marked parked. A resume that is
    // refused and a run that enters its tree ask nothing.
    #[test]
    fn a_run_begun_with_no_tree_asks_its_node_once_to_mark_its_hold() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let failing = began.join("failing");
        crate::stand_in::program(&failing, "#!/bin/sh\nexit 3\n");
        let (well, out, err) = held(&began, &cutting(&failing, &["pwd"]), None);
        assert_eq!(
            (well, out),
            (true, format!("{}\n", began.display())),
            "it begins where it stood: {err}"
        );
        assert!(
            !err.contains(STAND_IN_SAID),
            "and shows nothing its ask said, which failed: {err}"
        );
        assert_eq!(
            asked(&began),
            "holds self stood\n",
            "and asks its node once to mark its hold"
        );
        let (well, out, err) = held(&began, &cutting(&failing, &RESUMES), None);
        assert_eq!(
            (well, out.as_str(), err.lines().next_back()),
            (false, "", Some(RESUMES_NOWHERE)),
            "a resume in a hold not marked is refused as before: {err}"
        );
        let cut = began.join("cut");
        crate::stand_in::program(
            &cut,
            "#!/bin/sh\nmkdir -p \"$PWD/w-$1/src/$2\" && echo \"$PWD/w-$1/src/$2\"\n",
        );
        let (well, _, err) = held(&began, &cutting(&cut, &["pwd"]), None);
        assert!(well, "a run whose tree is cut begins: {err}");
        assert_eq!(
            asked(&began),
            "holds self stood\n",
            "a refused resume and a run in its tree ask nothing more"
        );
    }

    // And a run told its hold is marked so cuts nothing and runs its
    // command where it stands, a resume among them: its session began
    // here, so pi finds its log under this folder and asks nothing,
    // where in a tree cut since it would ask whether to fork it.
    #[test]
    fn a_run_of_a_hold_marked_as_begun_with_no_tree_cuts_nothing_and_runs_where_it_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let cut = began.join("cut");
        crate::stand_in::program(
            &cut,
            "#!/bin/sh\n: > \"$PWD/cut-ran\"\nmkdir -p \"$PWD/w-$1/src/$2\" && echo \
             \"$PWD/w-$1/src/$2\"\n",
        );
        let failing = began.join("failing");
        crate::stand_in::program(&failing, "#!/bin/sh\n: > \"$PWD/cut-ran\"\nexit 3\n");
        for (cut, named) in [(&cut, "would cut"), (&failing, "would fail")] {
            for command in [RESUMES.as_slice(), ["pwd"].as_slice()] {
                let (well, out, err) = held(&began, &cutting(cut, command), Some("1"));
                assert_eq!(
                    (well, out, err),
                    (true, format!("{}\n", began.display()), String::new()),
                    "{command:?}, whose cut {named}, runs where it stands and says nothing"
                );
            }
        }
        assert!(!began.join("cut-ran").exists(), "no cut is run");
        assert_eq!(asked(&began), "", "and nothing is asked of its node");
    }

    // What stays as it was: a start with nowhere else to begin heeds
    // no mark, since at home it may run nothing whatever its hold is
    // told; and a mark said empty is none.
    #[test]
    fn one_with_nowhere_else_to_begin_heeds_no_mark_and_an_empty_mark_is_none() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let failing = began.join("failing");
        crate::stand_in::program(&failing, "#!/bin/sh\nexit 3\n");
        let zone = Path::new("areas/rows");
        let ends = cut_by(
            CUTS_OR_ENDS,
            (&failing, "sprout-1-0a1b2c3d", zone),
            &["pwd".to_owned()],
        );
        let (well, out, err) = held(&began, &ends, Some("1"));
        assert_eq!(
            (well, out.as_str(), err.lines().next_back()),
            (false, "", Some(NOWHERE)),
            "one with nowhere else runs nothing, marked or not: {err}"
        );
        let (well, out, err) = held(&began, &cutting(&failing, &RESUMES), Some(""));
        assert_eq!(
            (well, out.as_str(), err.lines().next_back()),
            (false, "", Some(RESUMES_NOWHERE)),
            "a resume told an empty mark is refused as one told none: {err}"
        );
        assert_eq!(asked(&began), "", "and neither asks anything of its node");
    }

    // A cut that asks something on its terminal would hold the session
    // back with nobody there to answer, so it reads nothing there.
    #[test]
    fn a_cut_reads_nothing_from_the_sessions_terminal() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let began = dir.path().canonicalize().expect("it resolves");
        let cut = began.join("cut");
        crate::stand_in::program(
            &cut,
            "#!/bin/sh\nif read -r said; then echo \"asked, read $said\" >&2; exit 1; fi\n\
             mkdir -p \"$PWD/w-$1/src/$2\" && echo \"$PWD/w-$1/src/$2\"\n",
        );
        let words = begun_in_a_tree_cut(
            &cut,
            "sprout-1-0a1b2c3d",
            Path::new("areas/rows"),
            &["pwd".to_owned()],
        );
        let (program, arguments) = words.split_first().expect("a program");
        let mut running = in_no_hold(Command::new(program).args(arguments))
            .current_dir(&began)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("it runs");
        // A run that ended before anything was typed has its terminal
        // closed, which is no answer read either.
        let _typed =
            std::io::Write::write_all(&mut running.stdin.take().expect("its terminal"), b"yes\n");
        let out = running.wait_with_output().expect("it ends");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!(
                "{}\n",
                began.join("w-sprout-1-0a1b2c3d/src/areas/rows").display()
            ),
            "the cut was given nothing to read: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn a_start_carrying_a_zone_runs_its_own_command_last() {
        let command = [
            "sh".to_owned(),
            "-c".to_owned(),
            "guard".to_owned(),
            "pi".to_owned(),
        ];
        let words = begun_in_a_tree_cut(
            Path::new("/nix/store/cut/bin/cut"),
            "sprout-1-0a1b2c3d",
            Path::new("areas/rows"),
            &command,
        );
        assert_eq!(words.first().map(String::as_str), Some("sh"), "{words:?}");
        assert!(
            words.ends_with(&command)
                && words.contains(&"/nix/store/cut/bin/cut".to_owned())
                && words.contains(&"areas/rows".to_owned()),
            "the cut and its zone, then the start's own command: {words:?}"
        );
    }

    #[test]
    fn a_zone_is_a_path_within_the_checkout_of_plain_parts() {
        for zone in ["areas/rows", "home/someone/harbour", "a"] {
            assert!(is_a_zone(Path::new(zone)), "{zone}");
        }
        for zone in [
            "",
            "/etc",
            "../outside",
            "areas/../..",
            "./areas",
            "-n",
            "areas/--force",
            "two\nlines",
            "areas/*",
            "areas/r?ws",
            "areas/[rs]ows",
            ":(glob)areas",
            "!areas",
            "areas/ro ws",
            "areas\\rows",
            "areas/./rows",
            "areas//rows",
            "areas/rows/",
        ] {
            assert!(!is_a_zone(&PathBuf::from(zone)), "{zone:?} is no zone");
        }
    }

    #[test]
    fn a_sprout_carrying_a_zone_waits_minutes_longer_for_its_cut() {
        let patience = Duration::from_secs(120);
        let unzoned: Start =
            serde_json::from_str(r#"{"work":{},"command":["pi"]}"#).expect("a start");
        assert_eq!(
            waits_for(&unzoned, patience),
            patience,
            "one with no zone as ever"
        );
        let zoned = Start {
            zone: Some(PathBuf::from("areas/rows")),
            ..unzoned
        };
        assert!(
            waits_for(&zoned, patience) >= patience + Duration::from_secs(180),
            "a cold cut on a room takes about three minutes"
        );
    }
}
