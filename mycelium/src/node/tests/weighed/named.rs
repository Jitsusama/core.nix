//! The refusals of a carry that name the machine a session still
//! runs on, asked of a node that goes by another name than skiff.
//!
//! Every other case of these refusals asks skiff's node, so a name
//! written into the program would pass them all. Here the same node
//! answers as osprey, with its session listed there, and each of
//! the six is held whole, or by the parts that hold the name, to
//! say osprey.

use super::*;

/// How long a case waits for a word it holds the node to say.
const WITHIN: Duration = Duration::from_secs(30);

/// What the machine beside answers an arrival it won't let.
const AWAY: &str = r#"{"Err":"its launcher is away"}"#;

/// What opens each refusal of a carry to tern that osprey's node
/// makes for the session answering as `address`.
fn still_on_osprey(address: &str) -> String {
    format!("{address} isn't carried to tern, and still runs on osprey: ")
}

/// The node [`skiff_given_a_session_alone`] stands, answering as
/// osprey and listing its session there, beside the node as it was
/// made, which keeps the session's own connection open.
async fn osprey_given_a_session(dir: &Path, store: &Memory) -> (PlayedSession, Shared<Memory>) {
    let made = skiff_given_a_session_alone(dir, store).await;
    let mut osprey = Shared::clone(&made);
    osprey.machine = "osprey".to_owned();
    osprey.read_sessions();
    let on = listed(&osprey, "01b2").machine;
    assert_eq!(on, "osprey", "wanted its session listed on osprey");
    (made, osprey)
}

/// The next ask the stand-in for the machine beside was handed.
async fn asked(asks: &mut mpsc::UnboundedReceiver<Value>) -> Value {
    tokio::time::timeout(WITHIN, asks.recv())
        .await
        .expect("wanted the machine beside asked within its wait")
        .expect("wanted its stand-in still listening")
}

// The three a node says of the machine beside it: that machine said
// no; its yes was to another carry; and whether it is a machine
// beside couldn't be read.
#[tokio::test]
async fn a_node_of_another_name_says_its_own_name_of_a_carry_the_machine_beside_didnt_let() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_made, osprey) = osprey_given_a_session(dir.path(), &store).await;
    let mut asks = weighs_beside(&osprey, "tern", Some(AWAY)).await;
    let told = asked_of(&as_its_links_end(dir.path(), &osprey)).await;
    asked(&mut asks).await;
    assert_eq!(
        refused(&told),
        format!(
            "{}tern was asked first whether it would let its arrival, and didn't say it \
             would: its launcher is away",
            still_on_osprey("7WRKR1")
        ),
        "wanted tern's no said of a session that still runs on osprey"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_made, osprey) = osprey_given_a_session(dir.path(), &store).await;
    drop(weighs_beside(&osprey, "tern", Some(WEIGHED)).await);
    let session = listed(&osprey, "01b2");
    let let_by = Ask::of(&session, "7WRKR1", (QUEST, "tern"), ("7WRKR1", WHY));
    let other = Ask::of(&session, "7WRKR2", (QUEST, "tern"), ("7WRKR1", WHY));
    let mut first = Owing::default();
    let owed = osprey.let_first(let_by, &mut first);
    assert!(owed.is_err(), "wanted tern yet to be asked: {owed:?}");
    let yes = osprey.asks_first(&mut first).await;
    assert_eq!(yes, Ok(true), "wanted tern asked and saying yes");
    assert_eq!(
        osprey.let_first(other, &mut first),
        Err(format!(
            "{}tern was asked first whether it would let its arrival, and by its answer \
             the carry that would be made was another than the one it was asked of, so \
             its yes isn't taken for this one; a carry asked anew asks it anew",
            still_on_osprey("7WRKR2")
        )),
        "wanted a yes to another carry refused for a session that still runs on osprey"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_made, osprey) = osprey_given_a_session(dir.path(), &store).await;
    let state = dir.path().join("places").join("state");
    fs::write(state.join("siblings-unkept"), "").expect("the fault's mark");
    let session = listed(&osprey, "01b2");
    let weighed = osprey
        .weighed_there(&session, "7WRKR1", (QUEST, "tern"), ("7WRKR1", WHY))
        .await;
    let why = weighed.expect_err("wanted a carry it can't tell the machine of refused");
    let opens = format!("{}{}", still_on_osprey("7WRKR1"), unread("tern"));
    assert!(
        why.starts_with(&opens),
        "wanted it to open {opens:?}: {why}"
    );
}

// The two a node says of a session it doesn't carry itself: the
// session is gone from it; and the person stopped agents' starts,
// which holds the start that would carry the session on.
#[tokio::test]
async fn a_node_of_another_name_says_its_own_name_of_a_session_it_doesnt_carry_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_made, osprey) = osprey_given_a_session(dir.path(), &store).await;
    let gone = easing::Chosen {
        session: "s-gone".to_owned(),
        ..its_session_to_tern()
    };
    assert_eq!(
        osprey.carry_to_ease(&gone, None).await,
        Err("s-gone no longer runs on osprey, so it isn't carried".to_owned()),
        "wanted a session gone from osprey said so by its name"
    );
    osprey
        .starts
        .stop()
        .expect("the person stops agents' starts");
    assert_eq!(
        osprey.own_starts_as_an_agent("7WRKR1"),
        Err(
            "the person stopped agents starting sessions, or whether they did can't be \
             told, and the start that carries 7WRKR1 on is osprey's as an agent, so it \
             isn't carried and still runs on osprey"
                .to_owned()
        ),
        "wanted the person's stop said of a session that still runs on osprey"
    );
}

// The one a node says of its own record: the carries it keeps can't
// be read.
#[tokio::test]
async fn a_node_of_another_name_says_its_own_name_of_the_carries_it_cant_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_made, osprey) = osprey_given_a_session(dir.path(), &store).await;
    fs::create_dir_all(&osprey.carries).expect("a folder where its carries would be");
    let read = osprey.carried_lately(jiff::Timestamp::now()).await;
    let why = read.expect_err("wanted carries that are a folder unread");
    assert!(
        why.starts_with("the carries kept on osprey can't be read ("),
        "wanted the carries said as osprey's: {why}"
    );
    assert!(
        why.ends_with("), so what moved lately can't be told"),
        "wanted what follows from it said: {why}"
    );
}
