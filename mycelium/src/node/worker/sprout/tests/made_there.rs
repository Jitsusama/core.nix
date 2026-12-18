//! A lane's own folder where its sessions run as another account than
//! the node's, as a worker's do. The node can't write that account's home,
//! so a lane asked for with no repository began in the home itself, beside
//! every other such lane of the machine. A machine that declares the
//! program that makes a sprout's own folder has it run within the lane's
//! launcher, as the session's account, before the lane's command, which
//! then begins in the folder made; where the program fails the command
//! begins where it would have, and says so.
//!
//! A worker's sprout with no repository on a room, 11 December 2026:
//! its lane began in `/home/worker`, and the folder the room's book
//! named for it was never made.

use std::process::{Command, Stdio};

use super::beside::{a_machine, fenced_by, sprouts};
use super::*;
use crate::declared::Kind;

/// Has `machine` run its sessions as another account than this node's,
/// and, where `own` is given, declare it beside its way to cut a tree
/// as the program that makes a sprout's own folder, written as its
/// image writes it.
pub(super) fn runs_apart(machine: &mut Shared<Memory>, own: Option<&Path>) {
    let node = rustix::process::geteuid().as_raw();
    machine.launches_as = Some(u32::MAX - 2 - node % 2);
    declares_own(machine, own);
}

/// Has `machine` declare `own`, where given, as [`runs_apart`] does.
fn declares_own(machine: &Shared<Memory>, own: Option<&Path>) {
    let mut said: Value =
        serde_json::from_slice(&fs::read(&machine.declared).expect("declared")).expect("JSON");
    if let Some(own) = own {
        said["trees"]["own"] = json!(own);
    }
    fs::write(&machine.declared, said.to_string()).expect("it declares again");
}

/// What a lane asked for with no repository is answered on `machine`.
pub(super) async fn sprouts_none(machine: &Shared<Memory>) -> Started {
    match sprouts(
        machine,
        json!({"words": ["plan the trip"], "folder": "none"}),
    )
    .await
    {
        Ok(started) => started,
        Err(why) => panic!("a lane with no repository begins: {why}"),
    }
}

/// The words the holder `given` keeps was told each run goes within.
pub(super) fn within(given: &Path) -> Vec<String> {
    let told = fs::read_to_string(given).expect("its words");
    // The holder is told them as one word of JSON.
    let within = told
        .lines()
        .skip_while(|word| *word != "--within")
        .nth(1)
        .expect("what it runs within");
    serde_json::from_str(within).expect("words")
}

/// What the last six of `words`, `sh -c WORDS own OWN NAME`, do when
/// run from `began` as an account whose home is `home`, with `pwd -P`
/// in place of the lane's own command: whether they ended well, and
/// what they said on each stream.
fn own_then_began(words: &[String], home: &Path, began: &Path) -> (bool, String, String) {
    let mut running = Command::new(&words[words.len() - 6]);
    let out = crate::stand_in::in_no_hold(&mut running)
        .args(&words[words.len() - 5..])
        .args(["pwd", "-P"])
        .env("HOME", home)
        .current_dir(began)
        .stdin(Stdio::null())
        .output()
        .expect("it runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim_end().to_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// The trial above: the node named a folder for the lane that nothing
// made. Here the machine declares what makes one, so the launcher's words
// end with the words that run it for this sprout, by its name, and the
// lane's command begins in the folder it printed.
#[tokio::test]
async fn a_machine_that_declares_how_has_a_lanes_own_folder_made_within_its_launcher() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    runs_apart(&mut machine, Some(&own));
    let home = fs::canonicalize(dir.path().join("worker")).expect("the sessions' home");
    let started = sprouts_none(&machine).await;
    assert_eq!(
        fs::read_dir(&home).expect("read").count(),
        0,
        "the node itself makes nothing in a home it can't write: {started:?}"
    );
    let words = within(&given);
    let last: Vec<&str> = words
        .iter()
        .rev()
        .take(6)
        .rev()
        .map(String::as_str)
        .collect();
    let [shell, flag, _, word, program, name] = last[..] else {
        panic!("the launcher's words end with six of its own folder's: {words:?}");
    };
    assert_eq!(
        (shell, flag, word, Path::new(program)),
        ("sh", "-c", "own", own.as_path()),
        "a shell runs the program declared, said by its place: {words:?}"
    );
    assert!(
        crate::sprout::is_sprout_id(name),
        "for this sprout, by a name the node made: {words:?}"
    );
    // The program as a worker's image has it: it makes the folder so named
    // under its account's home and prints it alone.
    crate::stand_in::program(
        &own,
        "#!/bin/sh\nmkdir -p \"$HOME/.local/state/mycelium-sprouts/$1\" || exit 1\n\
         printf '%s\\n' \"$HOME/.local/state/mycelium-sprouts/$1\"\n",
    );
    let (well, began, said) = own_then_began(&words, &home, &home);
    assert!(
        well && said.is_empty(),
        "the command ran, nothing said: {said}"
    );
    assert_eq!(
        Path::new(&began),
        home.join(crate::sprout::OWN_ROOT).join(name),
        "and began in the folder made for it"
    );
    // A second run of it, as after a park, begins in the same folder.
    let (well, again, _) = own_then_began(&words, &home, &home);
    assert!(
        well && again == began,
        "each run of it begins there: {again}"
    );
}

// A program that fails, or prints no folder the words can enter, must
// not cost the lane its start: its command runs where it would have,
// its sessions' home, and the session's error output says no folder
// was made and where it begins.
#[tokio::test]
async fn an_own_folder_that_isnt_made_leaves_the_lane_to_begin_where_it_would_have() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    runs_apart(&mut machine, Some(&own));
    let home = fs::canonicalize(dir.path().join("worker")).expect("the sessions' home");
    sprouts_none(&machine).await;
    let words = within(&given);
    assert_eq!(
        words.iter().rev().nth(2).map(String::as_str),
        Some("own"),
        "the launcher's words end with those of its own folder: {words:?}"
    );
    let name = words.last().expect("the sprout's name");
    for (failing, text) in [
        (
            "ends non-zero",
            "#!/bin/sh\necho 'a link stands there' >&2\nexit 3\n",
        ),
        ("prints nothing", "#!/bin/sh\nexit 0\n"),
        (
            "prints a folder from where it stands",
            "#!/bin/sh\necho .local\n",
        ),
        (
            "prints a folder that isn't there",
            "#!/bin/sh\necho /nowhere/at/all\n",
        ),
    ] {
        crate::stand_in::program(&own, text);
        fs::create_dir_all(home.join(".local")).expect("a folder under home");
        let (well, began, said) = own_then_began(&words, &home, &home);
        assert!(
            well,
            "a program that {failing} leaves the command to run: {said}"
        );
        assert_eq!(Path::new(&began), home, "where it would have, {failing}");
        let line = format!(
            "mycelium: no folder of its own was made for {name}, so it begins in {}\n",
            home.display()
        );
        assert!(
            said.ends_with(&line),
            "and a program that {failing} has it said so: {said}"
        );
    }
    crate::stand_in::program(&own, "#!/bin/sh\necho 'a link stands there' >&2\nexit 3\n");
    let (_, _, said) = own_then_began(&words, &home, &home);
    assert!(
        said.starts_with("a link stands there\n"),
        "what the program said of its failing is kept before it: {said}"
    );
}

// A machine that declares no such program is as it was: the lane's
// launcher is given no words of an own folder, and the lane begins in
// its sessions' home with nothing made.
#[tokio::test]
async fn a_machine_that_declares_none_begins_the_lane_in_its_sessions_home_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, cut) = a_machine(dir.path(), "skiff");
    runs_apart(&mut machine, None);
    let home = dir.path().join("worker");
    let started = sprouts_none(&machine).await;
    assert_eq!(started.folder, home, "in its sessions' home");
    assert_eq!(
        fs::read_dir(&home).expect("read").count(),
        0,
        "and nothing is made there"
    );
    let words = within(&given);
    assert!(
        !words.iter().any(|word| word == "own"),
        "its launcher's words hold none of an own folder's: {words:?}"
    );
    assert!(
        !words.iter().any(|word| Path::new(word) == cut),
        "nor cut a tree for a lane that names no zone: {words:?}"
    );
}

// Where the node's own account runs its sessions the node makes the
// folder itself, before anything stands in it, and the program a
// machine declares is run by nothing.
#[tokio::test]
async fn a_node_whose_own_account_runs_its_sessions_makes_the_folder_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    declares_own(&machine, Some(&own));
    let home = dir.path().join("worker");
    let started = sprouts_none(&machine).await;
    assert!(
        started
            .folder
            .starts_with(home.join(crate::sprout::OWN_ROOT))
            && started.folder.is_dir(),
        "the node made its folder: {started:?}"
    );
    let words = within(&given);
    assert!(
        !words.iter().any(|word| Path::new(word) == own),
        "and its launcher's words name no program to make one: {words:?}"
    );
}

/// Has the hold `5e551011` of `machine` be one its node said it
/// started strict, so a lane it sprouts is strict.
fn holds_strict(machine: &Shared<Memory>) {
    let said = machine.held.join("5e551011.fenced");
    fs::remove_file(said).expect("its fence is said no more");
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
}

// A strict lane's launcher makes its own folder as any lane's does,
// so the lane begins there and never in its sessions' home, which
// its fence won't let it write. The folder isn't there to name before
// that launcher runs, and a strict lane refused the home for want of
// it leaves a strict cell no way to start one with no repository.
#[tokio::test]
async fn a_strict_lanes_own_folder_is_made_within_its_launcher_as_any_lanes_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    runs_apart(&mut machine, Some(&own));
    holds_strict(&machine);
    let started = sprouts_none(&machine).await;
    let words = within(&given);
    let [.., program, name] = &words[..] else {
        panic!("its launcher's words end with a program and the sprout's name: {words:?}");
    };
    assert_eq!(
        Path::new(program),
        own,
        "the program the machine declares makes its folder: {words:?}"
    );
    let made = dir.path().join("worker").join(crate::sprout::OWN_ROOT);
    assert_eq!(
        started.folder,
        made.join(name),
        "it is answered the folder that program makes, by its name: {started:?}"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "and it is begun in the strict fence"
    );
}

// Where the machine declares no program that makes a lane's own
// folder, nothing stands between a strict lane and its sessions'
// home, which its fence won't let it write, so it is refused that
// home, with nothing started.
#[tokio::test]
async fn a_strict_lane_no_program_makes_a_folder_for_is_refused_its_sessions_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    runs_apart(&mut machine, None);
    holds_strict(&machine);
    let asked = json!({"words": ["plan the trip"], "folder": "none"});
    let refused = match sprouts(&machine, asked).await {
        Ok(started) => panic!(
            "a strict lane with no folder made for it begins nowhere: it began in {}",
            started.folder.display()
        ),
        Err(why) => why,
    };
    assert!(
        refused.contains("skiff would begin this start at home"),
        "it is refused its sessions' home, which its fence won't let it write: {refused}"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// The asker of such a lane is answered the folder its launcher makes
// for it, whole, under its sessions' home and by the name the
// launcher's words carry, as it is where the node makes the folder
// itself. Until 11 December 2026 it was answered the home the lane's
// holder stands in, so `mycelium sprout` said the machine makes no
// folder for work with no repository of a lane that began in one.
#[tokio::test]
async fn a_lane_whose_own_folder_its_launcher_makes_is_answered_that_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    runs_apart(&mut machine, Some(&own));
    let home = dir.path().join("worker");
    let started = sprouts_none(&machine).await;
    let words = within(&given);
    let name = words.last().expect("the sprout's name");
    assert_eq!(
        started.folder,
        home.join(crate::sprout::OWN_ROOT).join(name),
        "the folder its launcher makes, by the name its words carry: {started:?}"
    );
    assert_eq!(
        fs::read_dir(&home).expect("read").count(),
        0,
        "which the node itself still doesn't make"
    );
}
