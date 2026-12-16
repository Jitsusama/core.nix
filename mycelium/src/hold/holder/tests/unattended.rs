//! Whether a held program is told that nobody is sure to watch its
//! start, in `PI_STARTS_UNATTENDED`. Only a start of a command that
//! resumes a session is ever told. Such a start is told where the
//! node began its hold, which then runs through the person's login
//! shell, and where a word sent to a parked program woke it, whoever
//! began the hold. It is never told where a terminal began the hold,
//! nor where a key typed in a joined window woke it, and no other
//! start is told, whatever the person's environment holds.
//!
//! pi reads the word as it starts: told so, it asks nothing a person
//! would have to answer, and where it would have asked it goes on as
//! its session was made or ends saying why. The word is written here
//! letter for letter, never by the holder's own name for it, since it
//! is pi's to read.

use std::path::Path;

use super::super::super::environment::Given;
use super::super::super::{wake, watch};
use super::{Joined, WINDOW, holding_in, listed_parked, socket};

/// What the program held shows of the word once asked: the word's
/// value, or `unsaid` where it has none, before a number no key typed
/// holds, so what is typed is never read as what is shown.
const ASKED: &str = "echo \"[starts ${PI_STARTS_UNATTENDED-unsaid} $((6 * 7))]\"\r";

/// What `window` shows of the word, asked now: the program's answer
/// alone, with nothing it drew before or after.
async fn shown_of_the_word(window: &mut Joined) -> String {
    window.seen.clear();
    window.types(ASKED).await;
    window.sees(" 42]").await;
    let till = window.seen.rfind(" 42]").expect("its answer shown") + " 42]".len();
    let from = window.seen[..till]
        .rfind("[starts ")
        .expect("its answer whole");
    window.seen[from..till].to_owned()
}

/// A shell to type into whose command resumes a session, as a pi's
/// does: the words after the script are the shell's own to pass over.
fn resuming() -> Vec<String> {
    ["sh", "-c", "exec sh", "sh", "--session", "trial"]
        .map(str::to_owned)
        .to_vec()
}

/// The words a node's start runs through, the person's login shell
/// stood in for: the real script that runs once the profile has, under
/// a shell at `shell` that reads no profile and runs it.
fn through_a_login_shell(shell: &Path) -> Vec<String> {
    crate::stand_in::program(shell, "#!/bin/sh\nshift\nexec /bin/sh -c \"$@\"\n");
    let mut through = crate::hold::start::login_shell("harbour", None);
    let flags = through.iter().position(|word| word == "-lic");
    through[flags.expect("the login shell's flags") - 1] = shell.display().to_string();
    through
}

#[tokio::test]
async fn a_resume_the_node_began_is_told_that_nobody_watches_it() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let through = through_a_login_shell(&root.path().join("login-shell"));
    // The person's own says otherwise, so the answer is the holder's
    // whatever the environment these tests run in holds.
    let person = Given(vec![("PI_STARTS_UNATTENDED", "0")]);
    let (dir, held, _holder) = holding_in(root.path(), through, person, resuming(), None).await;
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    assert_eq!(
        shown_of_the_word(&mut window).await,
        "[starts 1 42]",
        "no terminal of the person's began it, so its program is told so"
    );
}

#[tokio::test]
async fn a_start_that_resumes_no_session_is_never_told_so() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let through = through_a_login_shell(&root.path().join("login-shell"));
    let person = Given(vec![("PI_STARTS_UNATTENDED", "1")]);
    let plain = vec!["sh".to_owned()];
    let (dir, held, _holder) = holding_in(root.path(), through, person, plain, None).await;
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    assert_eq!(
        shown_of_the_word(&mut window).await,
        "[starts unsaid 42]",
        "a shell resumes nothing, so the word is kept from all it starts"
    );
}

#[tokio::test]
async fn a_resume_a_terminal_began_is_never_told_so_whatever_the_person_holds() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let person = Given(vec![("PI_STARTS_UNATTENDED", "1")]);
    let (dir, held, _holder) = holding_in(root.path(), Vec::new(), person, resuming(), None).await;
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    assert_eq!(
        shown_of_the_word(&mut window).await,
        "[starts unsaid 42]",
        "a person began it at a terminal, so the word is the holder's to take away"
    );
}

#[tokio::test]
async fn a_resume_a_key_woke_is_not_told_so_though_the_node_began_its_hold() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let through = through_a_login_shell(&root.path().join("login-shell"));
    let person = Given(vec![("PI_STARTS_UNATTENDED", "1")]);
    let (dir, held, _holder) = holding_in(root.path(), through, person, resuming(), None).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;

    // The key that wakes it is not the program's to read.
    window.types("x").await;
    listed_parked(&dir, &mut changes, false).await;
    assert_eq!(
        shown_of_the_word(&mut window).await,
        "[starts unsaid 42]",
        "whoever typed the key is at its window, so this start is watched"
    );
}

#[tokio::test]
async fn a_resume_a_word_woke_is_told_so_though_a_terminal_began_its_hold() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let person = Given(vec![("PI_STARTS_UNATTENDED", "0")]);
    let (dir, held, _holder) = holding_in(root.path(), Vec::new(), person, resuming(), None).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.types("exit 75\r").await;
    listed_parked(&dir, &mut changes, true).await;

    std::fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    listed_parked(&dir, &mut changes, false).await;
    assert_eq!(
        shown_of_the_word(&mut window).await,
        "[starts 1 42]",
        "a word woke it, which nobody need be there to send"
    );
}
