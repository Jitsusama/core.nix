//! A start of a parked program that fails: what its holder keeps of
//! what it tried, and the command it falls back to.
//!
//! A hold named a bare `pi` its holder couldn't find once said the
//! system's error of no program in its window, its record kept the
//! command that could not run, nothing else on the machine said what
//! was tried, and the session stayed down until a hand named the
//! first command again. These hold a holder to
//! starting the command it held where that names the same session,
//! to keeping the program it tried and never the words, and to
//! parking as before where falling back would begin something new.
//!
//! The last cases hold a holder to saying a start that fails in the
//! journal, once, with what it tried, where and the system's error,
//! and once more only where it would read otherwise; and the entry
//! to its form where the system gives no number, and to standard
//! error where the journal won't take it.

use std::fs;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use super::super::super::environment::Given;
use super::super::super::journal::{Journal, StartFailed};
use super::super::super::outcome::unstarted::{self, AsHeld, Failed, Named};
use super::super::super::{name_next, wake, watch};
use super::super::{Ending, Holding, Timed};
use super::{
    Held, Joined, PATIENCE, SystemJournal, WINDOW, again, exited, hold, holding_a_sprout,
    holding_in, holding_sh, journal_under, journalled, listed, listed_parked, resumes_kept,
    runs_anew, socket, starts_again_as, steps_of,
};
use crate::timings::{self, Log};

// A hold begun by an arrival that lands parked.
mod lands_parked;

/// The session the commands of these cases name.
const SESSION: &str = "s-1";

/// A command that resumes [`SESSION`]: each of its starts adds a line
/// to `starts` and says `label` and how many lines that holds, times
/// 21, then runs a shell.
fn counted(label: &str, starts: &Path) -> Vec<String> {
    let says = format!(
        "echo . >> {0}; echo $0 $(($(wc -l < {0}) * 21)); exec sh",
        starts.display()
    );
    (["sh", "-c", &says, label, "--session", SESSION].map(str::to_owned)).to_vec()
}

/// A command that names [`SESSION`] and whose program isn't there.
fn unfound() -> Vec<String> {
    ["/no/such/pi", "--session", SESSION]
        .map(str::to_owned)
        .to_vec()
}

/// Holds [`counted`] as `held`, each start run inside `through`.
async fn holding_counted(
    root: &Path,
    through: Vec<String>,
) -> (PathBuf, Held, JoinHandle<std::io::Result<Option<i32>>>) {
    let command = counted("held", &root.join("starts"));
    holding_in(root, through, Given(Vec::new()), command, None).await
}

// The start that left a session down, as it should have gone: the
// command named can't start, so the one its record held starts in
// its place.
#[tokio::test]
async fn a_named_command_that_cant_start_falls_back_to_the_command_it_held() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, holder) = holding_counted(root.path(), Vec::new()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);

    window.types(&starts_again_as(&unfound())).await;
    runs_anew(&dir, &mut changes, held.pid).await;
    window.sees("held 42").await;
    window
        .sees(
            "It couldn't start /no/such/pi as it was named: No such file or directory \
             (os error 2). It starts as it was held before; what it tried is kept in ",
        )
        .await;
    assert_eq!(
        listed(&dir)[0].command,
        held.command,
        "wanted: its record put back to the command it held"
    );
    assert!(!again(&dir, &held.id).exists(), "the naming is spent");

    let file = unstarted::path(&dir, &held.id);
    window.sees(&file.display().to_string()).await;
    let tried = unstarted::read(&dir, &held.id).expect("what it tried is kept");
    assert_eq!(
        (tried.named, tried.program.as_str(), tried.words),
        (Some(Named::Again), "/no/such/pi", 3),
        "wanted: the program it ran and how many words, by its own naming: {tried:?}"
    );
    assert_eq!(
        (tried.failed, tried.errno, tried.as_held),
        (Failed::Program, Some(2), Some(AsHeld::Started)),
        "wanted: the program not found, and the command held started: {tried:?}"
    );
    assert!(tried.error.contains("No such file"), "{tried:?}");
    assert!(
        tried.build.is_some() && tried.at.parse::<jiff::Timestamp>().is_ok(),
        "wanted: the holder's own build and when: {tried:?}"
    );
    let said = fs::read_to_string(&file).expect("it reads");
    assert!(
        !said.contains(SESSION) && !said.contains("--session"),
        "wanted: never the words it started: {said}"
    );
    let logged = crate::lines::said_holding("couldn't start /no/such/pi as it was named");
    assert_eq!(logged.len(), 1, "wanted: one line in its log: {logged:?}");
    assert!(
        logged[0].contains("so it starts as it was held before; what it tried is kept in "),
        "{logged:?}"
    );

    window.types("exit 3\r").await;
    assert_eq!(exited(holder).await, Some(3), "the command it held ran");
    assert!(file.exists(), "what it tried outlives its holder");
}

// A launcher is the program a start runs: where that can't start
// neither command does, the hold parks saying both, and what is kept
// names the launcher. A start of the command held leaves that
// standing, and a start of one named for it takes it away.
#[tokio::test]
async fn a_hold_whose_held_command_cant_start_either_parks_saying_both() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let launcher = root.path().join("launcher");
    fs::write(&launcher, "#!/bin/sh\nexec \"$@\"\n").expect("a launcher");
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).expect("it may run");
    }
    let through = vec![launcher.display().to_string()];
    let (dir, held, holder) = holding_counted(root.path(), through).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);

    let away = root.path().join("launcher.away");
    window
        .types(&format!(
            "mv {} {}; {}",
            launcher.display(),
            away.display(),
            starts_again_as(&counted("named", &root.path().join("starts")))
        ))
        .await;
    listed_parked(&dir, &mut changes, true).await;
    let program = launcher.display();
    window
        .sees(&format!(
            "It couldn't start {program} as it was named: No such file or directory \
             (os error 2). It couldn't start {program} as it was held before: No such file \
             or directory (os error 2). What it tried is kept in "
        ))
        .await;
    window.sees("A key or a message tries again.").await;
    assert!(!holder.is_finished(), "the holder keeps the session");
    assert_eq!(
        listed(&dir)[0].command,
        held.command,
        "wanted: its record put back to the command it held"
    );
    let tried = unstarted::read(&dir, &held.id).expect("what it tried is kept");
    assert_eq!(
        (tried.program.as_str(), tried.words, tried.as_held),
        (program.to_string().as_str(), 7, Some(AsHeld::Unstarted)),
        "wanted: the launcher as the program, its word counted: {tried:?}"
    );

    // The launcher back, a wake starts the command it held.
    fs::rename(&away, &launcher).expect("the launcher is back");
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    listed_parked(&dir, &mut changes, false).await;
    window.sees("held 42").await;
    assert!(
        unstarted::read(&dir, &held.id).is_some(),
        "what it tried stands through a start of the command held"
    );

    // A command named for it that starts takes it away.
    let before = listed(&dir)[0].pid;
    window
        .types(&starts_again_as(&counted(
            "named",
            &root.path().join("starts"),
        )))
        .await;
    runs_anew(&dir, &mut changes, before).await;
    window.sees("named 63").await;
    assert_eq!(
        unstarted::read(&dir, &held.id),
        None,
        "wanted: gone once a command named for it started"
    );
    window.types("exit 3\r").await;
    assert_eq!(exited(holder).await, Some(3), "the named command ran");
}

// Falling back to a command that names no session, or another, would
// begin something new, so such a hold parks as it did, its record
// keeping the command named, and says the program it tried.
#[tokio::test]
async fn a_named_command_that_cant_start_over_one_naming_no_session_parks_and_says_why() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window
        .types(concat!(
            r#"printf '%s' '["no-such-program-anywhere"]'"#,
            " > \"$MYCELIUM_AGAIN\"; exit 75\r",
        ))
        .await;
    listed_parked(&dir, &mut changes, true).await;

    let waking = wake(&dir, &held.id);
    fs::write(&waking, b"{}").expect("the wake is written");
    window
        .sees("It couldn't start no-such-program-anywhere again: No such file or directory")
        .await;
    window.sees("What it tried is kept in ").await;
    window.sees("A key or a message tries again.").await;
    assert!(!waking.exists(), "the wake is spent though nothing started");
    assert!(!holder.is_finished(), "the holder keeps the session");
    let one = listed(&dir).into_iter().next().expect("it is listed");
    assert!(one.parked, "it is still listed as parked");
    assert_eq!(
        one.command,
        ["no-such-program-anywhere"],
        "what was named is kept"
    );
    let tried = unstarted::read(&dir, &held.id).expect("what it tried is kept");
    assert_eq!(
        (
            tried.named,
            tried.program.as_str(),
            tried.words,
            tried.as_held
        ),
        (Some(Named::Again), "no-such-program-anywhere", 1, None),
        "wanted: what it tried, and no word of a fall-back: {tried:?}"
    );

    // A command named again starts at the next wake.
    fs::write(
        again(&dir, &held.id),
        br#"["sh","-c","echo mended $((6 * 7)); read -r _; exit 5"]"#,
    )
    .expect("a command is named again");
    fs::write(&waking, b"{}").expect("the wake is written again");
    listed_parked(&dir, &mut changes, false).await;
    window.sees("mended 42").await;
    assert_eq!(
        unstarted::read(&dir, &held.id),
        None,
        "wanted: gone once a command named for it started"
    );
    window.types("\r").await;
    let ended = exited(holder).await;
    assert_eq!(ended, Some(5), "the mended command ran");
    let kept = resumes_kept(root.path(), 2).await;
    let failed: Vec<Option<&str>> = kept.iter().map(|one| one.failed.as_deref()).collect();
    assert_eq!(
        failed,
        [Some("start"), None],
        "the wake that couldn't start is kept as failed there, before the one \
         that did: {kept:?}"
    );
    assert_eq!(steps_of(&kept[0]), ["start"], "{kept:?}");
}

// A sprout's first command holds its seed and names no session: run
// a second time it would begin the sprout's work again, so a hold
// never falls back to it.
#[tokio::test]
async fn a_sprouts_first_command_is_never_started_again_in_a_named_ones_place() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, holder) = holding_a_sprout(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    name_next(&dir, &held.id, &unfound()).expect("a command is named for it");
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;
    window.types("x").await;
    window
        .sees("It couldn't start /no/such/pi again: No such file or directory")
        .await;
    assert!(!holder.is_finished(), "the holder keeps the session");
    let one = listed(&dir).into_iter().next().expect("it is listed");
    assert!(
        one.parked,
        "wanted: parked, the first command not run again"
    );
    assert_eq!(one.command, unfound(), "what was named is kept");
    let tried = unstarted::read(&dir, &held.id).expect("what it tried is kept");
    assert_eq!(
        (tried.named, tried.as_held),
        (Some(Named::Next), None),
        "wanted: named from outside, and no fall-back: {tried:?}"
    );
}

/// Holds `sh` as [`holding_sh`] does, its program starting in
/// `folder`, apart from the `root` that holds all else of the case.
async fn holding_sh_starting_in(
    root: &Path,
    folder: &Path,
) -> (PathBuf, Held, JoinHandle<std::io::Result<Option<i32>>>) {
    let (dir, folder) = (root.join("held"), folder.to_owned());
    let journal = root.join("journal");
    let log = Log::at(root.join(timings::FOLDER));
    let (told, ready) = oneshot::channel();
    let holder = {
        let dir = dir.clone();
        tokio::spawn(async move {
            let holding = Holding {
                dir: &dir,
                realm: "harbour",
                id: "trial1",
                command: &["sh".to_owned()],
                through: &[],
                folder: &folder,
                environment: &Given(Vec::new()),
                journal: &SystemJournal::at(&journal),
                ending: Ending::Unsignalled,
                node: None,
                never_joined: false,
                timed: Some(Timed {
                    log: &log,
                    machine: "kestrel",
                }),
            };
            hold(&holding, |held| {
                let _ = told.send(held.clone());
                Ok(())
            })
            .await
        })
    };
    let held = ready.await.expect("the holder says it holds");
    (dir, held, holder)
}

/// The entry the journal takes of the one start of `program` in
/// `folder` that failed with the system's `error` and its number,
/// `failed` saying which of the two it was laid to.
fn start_failed(program: &str, folder: &str, failed: &str, (error, errno): (&str, i32)) -> String {
    let entered = match failed {
        "folder" => ", which the account holding it can't enter",
        _ => "",
    };
    format!(
        "MESSAGE=held trial1 in harbour: {program} couldn't start in {folder}{entered}: \
         {error} (os error {errno}), so it is parked until a key or a message tries again\n\
         PRIORITY=3\n\
         SYSLOG_IDENTIFIER=mycelium\n\
         MYCELIUM_HELD=trial1\n\
         MYCELIUM_REALM=harbour\n\
         MYCELIUM_PROGRAM={program}\n\
         MYCELIUM_FOLDER={folder}\n\
         MYCELIUM_PARKED=unstarted\n\
         MYCELIUM_FAILED={failed}\n\
         ERRNO={errno}\n"
    )
}

/// Each entry `journal` takes, once there are at least `count`.
async fn journalled_at_least(journal: &UnixDatagram, count: usize) -> Vec<String> {
    let mut look = tokio::time::interval(Duration::from_millis(20));
    let mut said = Vec::new();
    let all = tokio::time::timeout(PATIENCE, async {
        loop {
            said.extend(journalled(journal));
            if said.len() >= count {
                return;
            }
            look.tick().await;
        }
    })
    .await;
    assert!(all.is_ok(), "the journal never held {count}: {said:?}");
    said
}

// A program quits to start again at once, as one taking a new
// harness does, and the folder it starts in is gone. The journal
// holds the start that failed beside the run's end, with the
// folder and the system's own error, the folder's name kept to its
// line. A wake that fails the same way says nothing more, one whose
// error is another says once more, and a start that succeeds says
// nothing.
#[tokio::test]
async fn a_program_that_quit_to_start_again_whose_folder_is_gone_journals_why_once() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let journal = journal_under(root.path());
    let folder = root.path().join("work\nPRIORITY=0");
    fs::create_dir(&folder).expect("a folder to start in");
    let (dir, held, holder) = holding_sh_starting_in(root.path(), &folder).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("cd /; echo moved $((6 * 7))\r").await;
    window.sees("moved 42").await;
    fs::remove_dir(&folder).expect("the folder goes");

    window
        .types("printf '{}' > \"$MYCELIUM_WAKE\"; exit 75\r")
        .await;
    listed_parked(&dir, &mut changes, true).await;
    let said = journalled(&journal);
    let [ended, failed] = &said[..] else {
        panic!("wanted: its run's end, then the start that failed: {said:?}");
    };
    assert!(
        ended.contains(") quit with its wake written, to start again at once (exit 75)\n"),
        "{ended:?}"
    );
    let entered = format!("{}/work\\nPRIORITY=0", root.path().display());
    let unfound = ("No such file or directory", 2);
    assert_eq!(
        *failed,
        start_failed("sh", &entered, "folder", unfound),
        "wanted: the program, the folder on its own line and the system's error"
    );

    let waking = wake(&dir, &held.id);
    fs::write(&waking, b"{}").expect("the wake is written");
    resumes_kept(root.path(), 1).await;
    assert_eq!(
        journalled(&journal),
        Vec::<String>::new(),
        "wanted: nothing more of a wake that fails the same way"
    );

    fs::write(&folder, b"").expect("a file where the folder was");
    fs::write(&waking, b"{}").expect("the wake is written again");
    resumes_kept(root.path(), 2).await;
    assert_eq!(
        journalled(&journal),
        [start_failed(
            "sh",
            &entered,
            "folder",
            ("Not a directory", 20)
        )],
        "wanted: once more, the error being another"
    );

    fs::remove_file(&folder).expect("the file goes");
    fs::create_dir(&folder).expect("the folder is back");
    fs::write(&waking, b"{}").expect("the wake is written a third time");
    listed_parked(&dir, &mut changes, false).await;
    assert_eq!(
        journalled(&journal),
        Vec::<String>::new(),
        "wanted: nothing of a start that succeeds"
    );
    window.types("exit 3\r").await;
    assert_eq!(exited(holder).await, Some(3), "the command it held ran");
}

// The woken one beside it: the program named isn't there. The
// program is a session's word, so the entry holds it as it is kept,
// cut and with no line break, and never the words after it. Woken
// again it says nothing more. A start that succeeds between two
// failures makes the second a new outage, said though it reads as
// the first did.
#[tokio::test]
async fn a_woken_program_that_isnt_there_journals_why_once_and_anew_after_a_start() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let journal = journal_under(root.path());
    let (dir, held, holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let named = format!("no\nPRIORITY=0/{}pi", "such/".repeat(60));
    let absent = [named.as_str(), "--session", SESSION];
    let absent = serde_json::to_string(&absent).expect("a command");
    fs::write(again(&dir, &held.id), &absent).expect("a command is named");
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;
    let said = journalled(&journal);
    assert!(
        matches!(&said[..], [parked] if parked.contains(") parked (exit 75)\n")),
        "wanted: its park alone: {said:?}"
    );

    let waking = wake(&dir, &held.id);
    fs::write(&waking, b"{}").expect("the wake is written");
    resumes_kept(root.path(), 1).await;
    let program: String = named.chars().filter(|c| *c != '\n').take(200).collect();
    let folder = root.path().display().to_string();
    let unfound = ("No such file or directory", 2);
    let failed = start_failed(&program, &folder, "program", unfound);
    assert_eq!(
        journalled(&journal),
        [failed.as_str()],
        "wanted: the program as it is kept, where it would have begun and the error"
    );
    assert!(
        !failed.contains(SESSION) && !failed.contains("--session"),
        "and never the words it started"
    );

    fs::write(&waking, b"{}").expect("the wake is written again");
    resumes_kept(root.path(), 2).await;
    assert_eq!(
        journalled(&journal),
        Vec::<String>::new(),
        "wanted: nothing more of a wake that fails the same way"
    );

    // A command that starts, names the one that isn't there and quits
    // to start again at once.
    let naming = format!(
        "printf '%s' '{absent}' > \"$MYCELIUM_AGAIN\"; printf '{{}}' > \"$MYCELIUM_WAKE\"; \
         exit 75"
    );
    let starts = serde_json::to_vec(&["sh", "-c", naming.as_str()]).expect("a command");
    fs::write(again(&dir, &held.id), starts).expect("a command is named again");
    fs::write(&waking, b"{}").expect("the wake is written a third time");
    let said = journalled_at_least(&journal, 2).await;
    let [ended, anew] = &said[..] else {
        panic!("wanted: the run's end, then the start that failed: {said:?}");
    };
    assert!(
        ended.contains("to start again at once (exit 75)\n"),
        "{ended:?}"
    );
    assert_eq!(
        *anew, failed,
        "wanted: said anew, a start having succeeded since"
    );
    assert!(!holder.is_finished(), "the holder keeps the session");
}

// Where the command its record held can't start either, one entry
// names both tries, each with its own error: a line that named one
// would read as if one was tried.
#[tokio::test]
async fn a_hold_whose_held_command_cant_start_either_journals_both_tries_in_one_entry() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let journal = journal_under(root.path());
    let launcher = root.path().join("launcher");
    fs::write(&launcher, "#!/bin/sh\nexec \"$@\"\n").expect("a launcher");
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).expect("it may run");
    }
    let through = vec![launcher.display().to_string()];
    let (dir, held, holder) = holding_counted(root.path(), through).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window
        .types(&format!(
            "rm {}; {}",
            launcher.display(),
            starts_again_as(&counted("named", &root.path().join("starts")))
        ))
        .await;
    listed_parked(&dir, &mut changes, true).await;
    let said = journalled(&journal);
    let [_ended, failed] = &said[..] else {
        panic!("wanted: its run's end, then the start that failed: {said:?}");
    };
    let (program, folder) = (launcher.display(), root.path().display());
    assert_eq!(
        *failed,
        format!(
            "MESSAGE=held trial1 in harbour: {program} couldn't start in {folder} as it was \
             named: No such file or directory (os error 2); nor could {program} as it was \
             held before: No such file or directory (os error 2), so it is parked until a \
             key or a message tries again\n\
             PRIORITY=3\n\
             SYSLOG_IDENTIFIER=mycelium\n\
             MYCELIUM_HELD=trial1\n\
             MYCELIUM_REALM=harbour\n\
             MYCELIUM_PROGRAM={program}\n\
             MYCELIUM_FOLDER={folder}\n\
             MYCELIUM_PARKED=unstarted\n\
             MYCELIUM_FAILED=program\n\
             ERRNO=2\n\
             MYCELIUM_AS_HELD={program}\n"
        ),
        "wanted: both tries in the one entry"
    );
    assert!(!holder.is_finished(), "the holder keeps the session");
}

/// A start of `pi` in `/work` that failed for hold `id`, the system
/// saying `error` of it and giving the number `errno`, if any.
fn failing(id: &str, error: &str, errno: Option<i32>) -> StartFailed {
    StartFailed {
        id: id.to_owned(),
        realm: "harbour".to_owned(),
        folder: "/work".to_owned(),
        program: "pi".to_owned(),
        error: error.to_owned(),
        errno,
        failed: Failed::Program,
        as_held: None,
    }
}

// The system gives no number for some failures. The entry's error
// is the words kept of the failure, and it holds no field for a
// number, each other field as with one.
#[test]
fn a_failed_start_the_system_numbers_none_is_journalled_with_no_errno() {
    let entry = failing("trial1", "the terminal took no child", None).entry();
    assert!(
        entry.starts_with(
            "MESSAGE=held trial1 in harbour: pi couldn't start in /work: the terminal took \
             no child, so it is parked until a key or a message tries again\nPRIORITY=3\n"
        ),
        "wanted: the words kept as its error: {entry:?}"
    );
    assert!(
        entry.ends_with("MYCELIUM_PARKED=unstarted\nMYCELIUM_FAILED=program\n"),
        "wanted: which failed as its last field: {entry:?}"
    );
    assert!(!entry.contains("ERRNO"), "wanted: no number: {entry:?}");
}

// A journal that won't take the entry leaves standard error, which
// is told the entry's line and none of its fields.
#[test]
fn a_failed_start_its_journal_wont_take_is_said_on_standard_error() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let unheard = SystemJournal::at(&root.path().join("no-journal"));
    let unfound = "No such file or directory (os error 2)";
    unheard.start_failed(&failing("trial7", unfound, Some(2)));
    assert_eq!(
        crate::lines::said_holding("trial7"),
        [
            "mycelium: held trial7 in harbour: pi couldn't start in /work: No such file or \
             directory (os error 2), so it is parked until a key or a message tries again"
        ],
        "wanted: its line alone, where the journal can't be told"
    );
}
