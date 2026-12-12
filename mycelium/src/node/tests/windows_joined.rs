//! The tests of the window a join from a terminal here says it is in,
//! of a session on another machine: the node lists that session in it
//! for as long as the join's connection stands, and in no other way,
//! since a window is gone to on this machine and nothing a far machine
//! says could name one here.

use tokio::net::UnixStream;

use super::*;

/// A kitty window of the person's here, by its id within the socket
/// kitty is told things on, and the app id its opener gave it.
fn kitty(id: &str) -> Value {
    json!({"terminal": "kitty", "id": id, "within": "unix:@kitty-41", "app_id": "portal-1"})
}

/// A session tern's link carried, held there as `held`.
fn on_tern(id: &str, address: &str, held: &str) -> Value {
    json!({"session": id, "addresses": [address], "groups": [],
           "at": "2026-12-09T22:00:00Z", "heldAs": held})
}

/// Skiff's node at `socket`, alone, with tern's sessions `far` carried
/// to it and listed, asked from the person's own login.
async fn skiff_listing_tern(
    socket: &Path,
    store: &Memory,
    far: &[(&'static str, &str, &str)],
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
) {
    let node = alone(store, "skiff", socket);
    for (id, address, held) in far {
        store
            .put_presence(id, "tern", &on_tern(id, address, held))
            .expect("tern's session is kept");
        listed(socket.to_owned(), id).await;
    }
    asks_as_the_person(socket);
    node
}

/// A join of hold `held` on tern from window `window`, told to the node
/// at `socket`: its connection, kept open while the join stands, and
/// the node's answer.
async fn joined(socket: &Path, held: &str, window: &Value) -> (UnixStream, Value) {
    let ask = json!({"Joined": {"on": "tern", "held": held, "window": window}});
    said_joined(socket, &ask).await
}

/// `ask` said to the node at `socket` on a connection of its own: the
/// connection, kept open, and the node's first line back.
async fn said_joined(socket: &Path, ask: &Value) -> (UnixStream, Value) {
    let mut stream = UnixStream::connect(socket)
        .await
        .expect("the join connects");
    let mut line = ask.to_string().into_bytes();
    line.push(b'\n');
    stream.write_all(&line).await.expect("the ask is written");
    let mut answer = String::new();
    BufReader::new(&mut stream)
        .read_line(&mut answer)
        .await
        .expect("the node answers");
    (stream, serde_json::from_str(&answer).unwrap_or(Value::Null))
}

/// The window session `id` is listed in, as written, once the node at
/// `socket` lists it as `holds` says.
async fn window_once(socket: &Path, id: &'static str, holds: fn(&Session) -> bool) -> Value {
    let session = listed_as(socket.to_owned(), id, holds).await;
    serde_json::to_value(&session).expect("it writes")["window"].clone()
}

fn in_a_window(session: &Session) -> bool {
    session.window.is_some()
}

fn in_none(session: &Session) -> bool {
    session.window.is_none()
}

/// What a window listed says, but for when it was joined.
fn unclocked(mut window: Value) -> Value {
    if let Some(said) = window.as_object_mut() {
        said.remove("joined_at");
    }
    window
}

// KP0L6A's dafc194f, 9 December 2026: a portal showing a cloud room's
// cell sent the talk line to nobody, since the node listed no session
// of another machine in any window here.
#[tokio::test]
async fn a_join_here_puts_a_session_elsewhere_in_its_window_while_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let _node = skiff_listing_tern(&socket, &store, &[("s-far", "FARAWY", "5e55")]).await;

    let (join, answer) = joined(&socket, "5e55", &kitty("7")).await;
    assert_eq!(answer, json!({"Ok": "Joined"}), "the join is heard");
    let window = window_once(&socket, "s-far", in_a_window).await;
    assert_eq!(
        unclocked(window.clone()),
        kitty("7"),
        "in the window the join is"
    );
    let at = window["joined_at"]
        .as_str()
        .expect("said when it was joined");
    assert!(at.parse::<jiff::Timestamp>().is_ok(), "{at}");

    drop(join);
    assert_eq!(
        window_once(&socket, "s-far", in_none).await,
        Value::Null,
        "and in none once the join's connection closes"
    );
}

// A row of 10 December 2026: a node read what a join said after it
// was heard as lines of text, so one line that was no text ended
// the join's window while its connection still stood. Megabytes are
// said, far past what a socket holds unread, so the write ends only
// once the node has read through that first line. They are said
// twice, and the window looked at after each, so the window stands
// while the node goes on reading and not only at its first line.
#[tokio::test]
async fn a_join_that_says_bytes_of_no_text_keeps_its_window_while_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let _node = skiff_listing_tern(&socket, &store, &[("s-far", "FARAWY", "5e55")]).await;

    let (mut join, answer) = joined(&socket, "5e55", &kitty("7")).await;
    assert_eq!(answer, json!({"Ok": "Joined"}), "the join is heard");
    window_once(&socket, "s-far", in_a_window).await;
    let mut said = Vec::new();
    for _ in 0..4096 {
        said.resize(said.len() + 1023, 0xff);
        said.push(b'\n');
    }
    for time in ["first", "second"] {
        join.write_all(&said)
            .await
            .expect("the node reads past what a socket holds unread");
        assert_eq!(
            unclocked(window_once(&socket, "s-far", in_a_window).await),
            kitty("7"),
            "still in the window the join is, said to the {time} time"
        );
    }

    drop(join);
    assert_eq!(
        window_once(&socket, "s-far", in_none).await,
        Value::Null,
        "and in none once the join's connection closes"
    );
}

#[tokio::test]
async fn a_hosted_conversation_elsewhere_is_put_in_the_window_that_joins_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let _node = alone(&store, "skiff", &socket);
    let hosted = json!({"session": "s-far", "addresses": ["FARAWY"], "groups": [],
                        "at": "2026-12-09T22:00:00Z",
                        "hosted": {"host": "work-attended", "conversation": "c-01a1"}});
    store
        .put_presence("s-far", "tern", &hosted)
        .expect("tern's session is kept");
    listed(socket.clone(), "s-far").await;
    asks_as_the_person(&socket);

    let ask = json!({"Joined": {"on": "tern", "host": "work-attended",
                                "conversation": "c-01a1", "window": kitty("7")}});
    let (_join, answer) = said_joined(&socket, &ask).await;
    assert_eq!(answer, json!({"Ok": "Joined"}), "the join is heard");
    assert_eq!(
        unclocked(window_once(&socket, "s-far", in_a_window).await),
        kitty("7")
    );
}

#[tokio::test]
async fn of_two_joins_in_one_window_only_the_newer_puts_its_session_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let far = [("s-far", "FARAWY", "5e55"), ("s-wren", "WRENNY", "6f66")];
    let _node = skiff_listing_tern(&socket, &store, &far).await;

    let (_older, _) = joined(&socket, "5e55", &kitty("7")).await;
    window_once(&socket, "s-far", in_a_window).await;
    let (newer, answer) = joined(&socket, "6f66", &kitty("7")).await;
    assert_eq!(answer, json!({"Ok": "Joined"}), "the second join is heard");
    assert_eq!(
        unclocked(window_once(&socket, "s-wren", in_a_window).await),
        kitty("7"),
        "the newer join's session is in the window"
    );
    assert_eq!(
        window_once(&socket, "s-far", in_none).await,
        Value::Null,
        "and the older's is in none, as one window shows one session"
    );

    drop(newer);
    assert_eq!(
        unclocked(window_once(&socket, "s-far", in_a_window).await),
        kitty("7"),
        "the older is in it again once the newer has gone"
    );
}

#[tokio::test]
async fn an_agents_join_puts_no_session_in_any_window() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let _node = skiff_listing_tern(&socket, &store, &[("s-far", "FARAWY", "5e55")]).await;
    asks_below(&socket, P7003);

    let (_join, answer) = joined(&socket, "5e55", &kitty("7")).await;
    let refused = answer["Err"].as_str().unwrap_or_default().to_owned();
    assert!(refused.contains("an agent's"), "{answer}");
    let session = listed(socket.clone(), "s-far").await;
    assert_eq!(
        session.window, None,
        "an agent names no window of the person's"
    );
}

#[tokio::test]
async fn a_join_past_the_most_a_node_keeps_or_naming_too_much_is_refused_in_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let _node = skiff_listing_tern(&socket, &store, &[("s-far", "FARAWY", "5e55")]).await;

    let long = "7".repeat(usize::from(u16::MAX) + 1);
    let (_join, answer) = joined(&socket, "5e55", &kitty(&long)).await;
    let refused = answer["Err"].as_str().unwrap_or_default().to_owned();
    assert!(
        refused.contains("too long"),
        "a window no holder would take: {answer}"
    );

    let mut kept = Vec::new();
    for each in 0..256 {
        let (join, answer) = joined(&socket, "5e55", &kitty(&each.to_string())).await;
        assert_eq!(answer, json!({"Ok": "Joined"}), "join {each} is heard");
        kept.push(join);
    }
    let (_join, answer) = joined(&socket, "5e55", &kitty("256")).await;
    let refused = answer["Err"].as_str().unwrap_or_default().to_owned();
    assert!(
        refused.contains("256"),
        "the most it keeps is said: {answer}"
    );
}

// A join of a conversation a pi host on this machine holds says
// its own too, for the node to count who views it (12 December
// 2026). It puts no session in a window, since a session here
// keeps the window its holder or its own presence says; so in a
// window where a join of a session elsewhere stands it takes that
// window from nobody, though it came later.
#[tokio::test]
async fn a_join_of_a_conversation_hosted_here_takes_no_window_from_a_session_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let far = [("s-far", "FARAWY", "5e55"), ("s-wren", "WRENNY", "6f66")];
    let _node = skiff_listing_tern(&socket, &store, &far).await;
    let (_far, _) = joined(&socket, "5e55", &kitty("7")).await;
    window_once(&socket, "s-far", in_a_window).await;

    let ask = json!({"Joined": {"on": "skiff", "host": "work-attended",
                                "conversation": "c-01h1", "window": kitty("7")}});
    let (_here, answer) = said_joined(&socket, &ask).await;
    assert_eq!(answer, json!({"Ok": "Joined"}), "the join here is heard");
    // A join after it, placed: the sessions were judged with both.
    let (_wren, _) = joined(&socket, "6f66", &kitty("8")).await;
    window_once(&socket, "s-wren", in_a_window).await;

    let session = listed(socket.clone(), "s-far").await;
    let window = serde_json::to_value(&session).expect("it writes")["window"].clone();
    assert_eq!(
        unclocked(window),
        kitty("7"),
        "the session elsewhere keeps the window its join said"
    );
}
