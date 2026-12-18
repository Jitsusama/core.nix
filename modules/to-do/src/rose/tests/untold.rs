//! What rose/untold.rs holds: a row of the folder's back for a
//! raising alone, where nobody could tell its session his done, says
//! so on its rising, through a start too, and the journal is told of
//! each such return once, however often its row leaves now and comes
//! back under that raising; one whose session could be told says none.

use super::*;

/// The folder's to-do back under now for a raising after his done,
/// its record saying whether nobody could be told that done.
fn back(untold: bool) -> Value {
    let mut word = json!({"said": "done", "at": 5, "anew": true});
    if untold {
        word["untold"] = json!(true);
    }
    with(row("Q:a", "now"), "/joel", word)
}

#[test]
fn a_row_back_where_nobody_could_tell_its_session_his_done_says_so_and_the_journal_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rose.json");
    let book = Rose::keeping(Some(path.clone()), unwoken());
    stamped(&book, &[done(row("Q:a", "done"))], 0);
    let (told, lines) = stamped(&book, &[back(true)], 1);
    let rose = told[0]["rose"].clone();
    assert_eq!(
        (&rose["why"], &rose["untold"], lines),
        (
            &json!("again"),
            &json!(true),
            vec![
                "<5>the to-do a of Q waits on the person again though the person marked it \
                 done: the session SKIFF1 raised it anew, and the to-do daemon had no way \
                 to tell that session the done, so the done stands no longer"
                    .to_owned()
            ]
        ),
        "its rising says nobody could be told his done, and the journal is told of the \
         return: {rose}"
    );
    let (again, lines) = stamped(&book, &[back(true)], 2);
    let started = Rose::keeping(Some(path), unwoken());
    let (after, started_lines) = stamped(&started, &[back(true)], 3_600);
    assert_eq!(
        (&again[0]["rose"], lines, &after[0]["rose"], started_lines),
        (&rose, Vec::new(), &rose, Vec::new()),
        "told again as it stands, and through a start of the daemon, it bears the same \
         rising and the journal is told nothing more"
    );
    stamped(
        &started,
        &[with(back(true), "/state", json!("later"))],
        3_601,
    );
    let (ready, lines) = stamped(&started, &[back(true)], 3_602);
    assert_eq!(
        (
            ready[0]["rose"]["at"] == rose["at"],
            &ready[0]["rose"]["untold"],
            lines
        ),
        (false, &json!(true), Vec::new()),
        "not ready for a while and then ready, it rises again under the raising it was \
         back for: no new return, so the journal is told nothing more: {}",
        ready[0]["rose"]
    );
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[done(row("Q:a", "done"))], 0);
    let (told, lines) = stamped(&book, &[back(false)], 1);
    assert_eq!(
        (
            &told[0]["rose"]["why"],
            told[0]["rose"].get("untold"),
            lines
        ),
        (&json!("again"), None, Vec::new()),
        "one whose session could be told, and took his done, says none of it"
    );
}
