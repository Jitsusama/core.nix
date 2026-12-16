//! Whether a held program is told that nobody is sure to watch its
//! start: a start the node began, which runs through the node's login
//! shell, is told so in `PI_STARTS_UNATTENDED`, and one a terminal
//! began is never told so, whatever the person's environment holds.
//!
//! pi reads the word as it starts: told so, it asks nothing a person
//! would have to answer, and where it would have asked it goes on as
//! its session was made or ends saying why. The word is written here
//! letter for letter, never by the holder's own name for it, since it
//! is pi's to read.

use super::super::super::environment::Given;
use super::{Joined, WINDOW, holding_sh_in, socket};

/// What the program held shows of the word once asked: the word's
/// value, or `unsaid` where it has none, before a number no key typed
/// holds, so what is typed is never read as what is shown.
const ASKED: &str = "echo \"[starts ${PI_STARTS_UNATTENDED-unsaid} $((6 * 7))]\"\r";

/// What the terminal joined to the hold in `dir` shows of the word:
/// the program's answer alone, with nothing it drew after.
async fn shown_of_the_word(dir: &std::path::Path, id: &str) -> String {
    let mut window = Joined::join(socket(dir, id), WINDOW, None);
    window.types(ASKED).await;
    window.sees(" 42]").await;
    let till = window.seen.rfind(" 42]").expect("its answer shown") + " 42]".len();
    let from = window.seen[..till]
        .rfind("[starts ")
        .expect("its answer whole");
    window.seen[from..till].to_owned()
}

#[tokio::test]
async fn a_start_the_node_began_is_told_that_nobody_watches_it() {
    let root = tempfile::tempdir().expect("a temporary folder");
    // What a node's start runs through, standing in for the person's
    // login shell: it runs the program it is given and says nothing.
    let shell = root.path().join("login-shell");
    crate::stand_in::program(&shell, "#!/bin/sh\nexec \"$@\"\n");
    let through = vec![shell.display().to_string()];
    let (dir, held, _holder) = holding_sh_in(root.path(), through, Given(Vec::new())).await;
    assert_eq!(
        shown_of_the_word(&dir, &held.id).await,
        "[starts 1 42]",
        "no terminal of the person's began it, so its program is told so"
    );
}

#[tokio::test]
async fn a_start_a_terminal_began_is_never_told_so_whatever_the_person_holds() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let person = Given(vec![("PI_STARTS_UNATTENDED", "1")]);
    let (dir, held, _holder) = holding_sh_in(root.path(), Vec::new(), person).await;
    assert_eq!(
        shown_of_the_word(&dir, &held.id).await,
        "[starts unsaid 42]",
        "a person began it at a terminal, so the word is the holder's to take away"
    );
}
