//! The command a program named for its next start, at unasked ends:
//! named once while the program runs, it is what starts at each
//! unasked end after, and the hold's first command starts at none.
//!
//! The naming's file is taken as it is read, so the second of two
//! unasked ends finds none: what starts then is what the record kept
//! of the first. The named command says which of its starts it is, so
//! a case can tell its second from its first.

use super::super::super::watch;
use super::{Joined, WINDOW, again, exited, holding_sh, listed, runs_anew, socket};

#[tokio::test]
async fn a_command_named_as_it_ran_starts_at_each_of_two_unasked_ends() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    // Each start of the named command adds a line to a file of its own
    // and says how many it holds, times 21, then runs a line it reads.
    let starts = root.path().join("starts");
    let named = format!(
        concat!(
            r#"["sh","-c","echo . >> {0}; echo named $(($(wc -l < {0}) * 21)); "#,
            r#"read -r how; eval $how"]"#,
        ),
        starts.display()
    );
    window
        .types(&format!(
            "printf '%s' '{named}' > \"$MYCELIUM_AGAIN\"; exit 79\r"
        ))
        .await;
    let second = runs_anew(&dir, &mut changes, held.pid).await;
    window.sees("named 21").await;
    assert!(
        !again(&dir, &held.id).exists(),
        "the command named is taken once read, so none is named at the next end"
    );

    // Its second unasked end, by its own signal, with nothing named.
    window.types("kill -USR2 $$\r").await;
    runs_anew(&dir, &mut changes, second).await;
    window.sees("named 42").await;
    assert_eq!(
        listed(&dir)[0].command[..2],
        ["sh", "-c"],
        "the record says the named command, which is what started again"
    );
    window.types("exit 3\r").await;
    assert_eq!(exited(holder).await, Some(3), "the named command ran");
}
