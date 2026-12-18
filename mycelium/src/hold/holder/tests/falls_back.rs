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

use std::fs;
use std::path::{Path, PathBuf};

use tokio::task::JoinHandle;

use super::super::super::environment::Given;
use super::super::super::outcome::unstarted::{self, AsHeld, Failed, Named};
use super::super::super::{name_next, wake, watch};
use super::{
    Held, Joined, WINDOW, again, exited, holding_a_sprout, holding_in, holding_sh, listed,
    listed_parked, resumes_kept, runs_anew, socket, starts_again_as, steps_of,
};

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
