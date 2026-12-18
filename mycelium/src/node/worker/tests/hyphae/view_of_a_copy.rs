//! A quest's open view where the machine a worker hangs from gives
//! it no answer and no link here says its machine keeps copies: read
//! of this machine's own copy of the quest where its index holds
//! one, and else of the machines beside it as a record is, and said
//! as a copy is, with whose it is, who gave no answer and as of
//! when. The machine hung from is waited on two seconds, asked and
//! silent, before a copy is read, and its word stands where it comes
//! before a machine beside answers. The node counts each view it read
//! so and each it refused for want of a copy, and its list says them.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::OwnedReadHalf;
use tokio::task::JoinHandle;

use super::super::beside::carry;
use super::super::far::{OSPREY, SKIFF, asking, dialled, handed, hanging, heard, read_of, said};
use super::answered;
use super::viewed::{ASKED_OF_OSPREY, copy_read, view_of, view_said};

/// The view's ask of `quest`, as a machine beside is handed it: what
/// the machine hung from is asked, word for word.
fn view_asked(quest: &str) -> Value {
    json!({"Hypha": {
        "quest": quest, "document": "open", "by": "the worker's session in 5e551011",
    }})
}

/// What `link`, tern's, is next handed while `reading` waits on it,
/// held to be the ask of osprey's view; what `reading` was answered
/// fails it where that comes with the link handed nothing.
async fn asked_the_view(
    link: &mut Lines<BufReader<OwnedReadHalf>>,
    reading: &mut JoinHandle<Value>,
) -> Value {
    let next = tokio::select! {
        biased;
        next = heard(link) => Ok(next),
        read = reading => Err(read.expect("the reader's run")),
    };
    assert_eq!(
        next.as_ref().map(|next| &next["asked"]),
        Ok(&view_asked(OSPREY)),
        "tern, beside, is asked the view osprey would have been"
    );
    next.expect("tern's ask")
}

// Every machine of a realm reads what the realm holds: with the
// machine it hangs from out of reach and no machine laid to keep
// copies, a worker answers a view of a quest its own index holds
// from its own copy, and says whose copy that is.
#[tokio::test]
async fn a_view_its_lender_gives_no_answer_to_is_read_of_this_machines_own_copy() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut tern = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let view = tokio::select! {
        view = &mut read => view.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("its own copy is read, tern asked nothing: {asked}"),
    };
    let said = &view["Ok"]["Hypha"];
    assert_eq!(
        (&said["record"]["id"], &said["from"], &said["asked"]),
        (&json!(SKIFF), &json!("skiff"), &json!("osprey")),
        "skiff's own copy, said to be skiff's, osprey having given no answer: {view}"
    );
    assert!(
        said["document"]["Open"].is_object() && said["asOf"].is_string(),
        "a view, and as of when its copy last changed: {view}"
    );
}

// The same, of a quest the worker's index holds none of: the machines
// beside it are asked as they are for a record, and the first view
// one of them answers is read as that machine's copy.
#[tokio::test]
async fn a_view_of_a_quest_this_machine_holds_none_of_is_asked_of_the_machines_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut tern = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, view_of(OSPREY));
    let asked = asked_the_view(&mut tern.0, &mut read).await;
    let answer = view_said(OSPREY);
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer),
        "read as tern said it, said to be tern's copy, with who gave no answer and as of when"
    );
}

// Where none of them holds the quest the refusal says how many were
// asked, as a record's does, and that round is remembered: for a
// minute no machine beside is asked for the quest again.
#[tokio::test]
async fn a_view_no_machine_beside_answers_says_how_many_were_asked_and_asks_none_again_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut tern = dialled(&machine, &carry("tern")).await;

    let mut read = asking(&machine, view_of(OSPREY));
    let asked = asked_the_view(&mut tern.0, &mut read).await;
    let none = json!({"Err": "tern answers skiff for no such hypha"});
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": none})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: no link reaches osprey now; nor did any machine beside it \
             that a link here proves answer for it: 1 asked"
        )}),
        "why osprey said nothing, and how many beside were asked"
    );

    let mut read = asking(&machine, view_of(OSPREY));
    let refused = tokio::select! {
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("tern is asked for it no more yet: {asked}"),
    };
    assert_eq!(
        refused,
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: no link reaches osprey now; and no machine beside it is asked \
             for this hypha yet: none of those asked for it within the last minute held it. \
             Ask again once that minute is out"
        )}),
        "the round that found none is remembered"
    );
}

// The same, where osprey's link stands and it says nothing: a copy
// is read once osprey, asked, has been silent two seconds, and
// osprey's own word is the one taken where it comes inside them or
// before a machine beside answers.
#[tokio::test]
async fn a_lender_asked_and_silent_two_seconds_has_a_copy_read_and_its_later_word_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry("tern")).await;

    // Short of the two seconds osprey's word is taken, and as no
    // copy's: it answers at one.
    let mut read = asking(&machine, view_of(OSPREY));
    let ospreys = handed(&mut osprey.0, &mut read).await;
    // The reader's own thread holds the clock still, so the wait is
    // let run by hand and by no sleep.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(1)).await;
    tokio::time::resume();
    let answer = view_said(OSPREY);
    let early = json!({"ask": ospreys["ask"], "reply": answer});
    said(&mut osprey.1, &early).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "osprey's own word, inside the two seconds"
    );

    // At two, tern is asked what osprey was, and its copy is read.
    let mut read = asking(&machine, view_of(OSPREY));
    let ospreys = handed(&mut osprey.0, &mut read).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    let terns = handed(&mut tern.0, &mut read).await;
    assert_eq!(
        terns["asked"], ospreys["asked"],
        "tern is asked what osprey was"
    );
    said(&mut tern.1, &json!({"ask": terns["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer),
        "tern's copy, osprey having said nothing for the while"
    );

    // And osprey's word stands where it comes before tern's.
    let mut read = asking(&machine, view_of(OSPREY));
    let ospreys = handed(&mut osprey.0, &mut read).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    let _unanswered = handed(&mut tern.0, &mut read).await;
    let late = json!({"ask": ospreys["ask"], "reply": answer});
    said(&mut osprey.1, &late).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "osprey's own word, though tern was asked meanwhile, and as no copy's"
    );
}

// The first time the machine a worker hangs from is out of reach is
// its own proof, read with no trial: the node counts each view it
// read from a copy, by the machine whose copy it was, and each it
// refused for want of one, by why, and says both on the first page
// of its list, where it has counted any.
#[tokio::test]
async fn a_node_lists_how_many_views_it_read_from_a_copy_and_refused_for_want_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let list = || answered(&machine, json!({"Hyphae": {}}));
    let none = list().await;
    let page = &none["Ok"]["Hyphae"];
    assert!(
        page["records"].is_array() && page.get("copies").is_none(),
        "a list, and no count where none was counted: {none}"
    );

    let own = asking(&machine, view_of(SKIFF));
    let own = own.await.expect("the reader's run");
    assert_eq!(own["Ok"]["Hypha"]["from"], "skiff", "its own copy: {own}");
    // Tern's word of osprey's quest, a view asked for each: to ask
    // again, its copy, and that it holds none, which is remembered.
    let mut tern = dialled(&machine, &carry("tern")).await;
    let words = [
        json!({"Err": "tern asks as many as it may; ask again"}),
        view_said(OSPREY),
        json!({"Err": "tern answers skiff for no such hypha"}),
    ];
    for word in words {
        let mut read = asking(&machine, view_of(OSPREY));
        let asked = asked_the_view(&mut tern.0, &mut read).await;
        said(&mut tern.1, &json!({"ask": asked["ask"], "reply": word})).await;
        let read = read.await.expect("the reader's run");
        assert!(read.is_object(), "answered or refused: {read}");
    }
    let lately = asking(&machine, view_of(OSPREY));
    let lately = lately.await.expect("the reader's run");
    assert!(lately["Err"].is_string(), "none asked again: {lately}");

    let counted = list().await;
    assert_eq!(
        counted["Ok"]["Hyphae"]["copies"],
        json!({
            "read": {"skiff": 1, "tern": 1},
            "refused": {"askAgain": 1, "askedLately": 1, "noneHeld": 1},
        }),
        "each view read from a copy by whose it was, each refused by why: {counted}"
    );
    let after = answered(&machine, json!({"Hyphae": {"after": SKIFF}})).await;
    let page = &after["Ok"]["Hyphae"];
    assert!(
        page["records"].is_array() && page.get("copies").is_none(),
        "said on the first page alone: {after}"
    );
}
