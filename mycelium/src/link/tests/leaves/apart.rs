//! Whether a line says its sender was proved as it crosses a link
//! one of whose ends runs apart from its node. A node keeps what
//! it proved in its memory alone, and the end of a link another
//! machine dialled is a process of its own, as SSH starts it, that
//! holds none of that memory. So every link has one end that could
//! neither say the key for a line its node proved nor have its node
//! keep a line it took with the key, and a line proved where it was
//! said read as one nobody proved on every other machine.
//!
//! Such an end asks its node which lines it keeps as proved before
//! it sends the key, and says to its node which lines it took with
//! the key before it keeps one. Where its node takes no such word,
//! as a node from before the ask takes none, the line goes on, and
//! is kept, as one nobody proved. A node that answers nothing is
//! waited on once, and asked of no line for a minute after.

use super::*;

/// The key a node writes into a line whose sender it proved.
const KEY: &str = "from_proved";

/// Lays in `store` a line that says its sender was proved, the
/// `n`th, sent `ms_ago`; its id.
fn saying_proved(store: &Memory, ms_ago: i64, n: usize) -> String {
    let id = recent(ms_ago, "TIDE01", n);
    let mut body = json!({"id": id, "from": "TIDE01", "to": ["@WREN09"], "text": "a line"});
    body[KEY] = json!(true);
    store.send_here(&id, body);
    id
}

/// A stand-in for kestrel's node at `socket`, for as long as it is
/// held, and each ask it heard of a line's proof. It takes a link's
/// asks and keeps them, as a node does of its own end. Where it
/// `takes` such asks it answers that it keeps each line named as
/// proved, and notes each said taken so; where it takes none, it
/// refuses both as asks it can't read, as a node from before them
/// does; and where that is left unsaid it answers neither, as a
/// node that is stuck answers nothing. It hangs up on a client of
/// the daemon interface and refuses all else.
fn proving_node(
    socket: &std::path::Path,
    takes: Option<bool>,
) -> (tokio::task::JoinHandle<()>, mpsc::UnboundedReceiver<Value>) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel::<Value>();
    let node = tokio::spawn(async move {
        let mut asked = tokio::task::JoinSet::new();
        while let Ok((stream, _)) = listener.accept().await {
            let heard = heard.clone();
            asked.spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let ask: Value = serde_json::from_str(&line).unwrap_or_default();
                if ask["ask"] == "hello" {
                    return;
                }
                let carries = ask.get("Carry").is_some();
                let refused = json!({"Err": format!("not a request this node answers: {line}")});
                let of_proof = ask.get("Proved").or_else(|| ask.get("TookProved"));
                if of_proof.is_some() {
                    let _ = heard.send(ask.clone());
                }
                let reply = match (of_proof, takes) {
                    _ if carries => json!({"Ok": "Carrying"}),
                    (Some(_), None) => std::future::pending::<Value>().await,
                    (Some(read), Some(true)) if ask.get("Proved").is_some() => {
                        let named = read["lines"].as_array().into_iter().flatten();
                        let ids: Vec<&Value> = named.map(|line| &line[0]).collect();
                        json!({"Ok": {"Proved": ids}})
                    }
                    (Some(_), Some(true)) => json!({"Ok": "Noted"}),
                    _ => refused,
                };
                let _ = writing.write_all(format!("{reply}\n").as_bytes()).await;
                // A link's asks are kept until the node ends.
                while carries && matches!(lines.next_line().await, Ok(Some(_))) {}
            });
        }
    });
    (node, asks)
}

/// The id and the words the next ask `asks` heard names under
/// `kind`, of the one line it names, and the machine it says where
/// it says one.
fn next_named(asks: &mut mpsc::UnboundedReceiver<Value>, kind: &str) -> (String, String, Value) {
    let ask = asks.try_recv().unwrap_or_default();
    let said = &ask[kind];
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let named = &said["lines"][0];
    (text(&named[0]), text(&named[1]), said["machine"].clone())
}

/// Lays in `store` a line its node proved the sender of, the `n`th,
/// sent `ms_ago`, as the node of the machine it was said on keeps
/// one; its id.
fn proved_on(store: &Memory, ms_ago: i64, n: usize) -> String {
    let id = saying_proved(store, ms_ago, n);
    let said = store.message(&id).expect("the line is held");
    store::leaves::Marked::marks(store).prove(&id, &said);
    id
}

/// Whether `words` is the 64 hex a node keeps a line's words by.
fn is_a_digest(words: &str) -> bool {
    words.len() == 64 && words.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Skiff dialled kestrel, so kestrel's end runs apart from kestrel's
// node, which alone tells kestrel's sessions who sent a line. The
// end says to that node that it took the line as proved, naming
// skiff and the line by its id and its words, and keeps the line
// with the key once the node took its word. Under a node that
// takes none it keeps the line without the key, so no file says a
// key its node would strike.
#[tokio::test(start_paused = true)]
async fn an_end_apart_keeps_a_line_as_proved_only_once_its_node_took_its_word() {
    for takes in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        let (_node, mut asks) = proving_node(&socket, Some(takes));
        let id = proved_on(&skiff, 3_000, 0);
        apart_since(&skiff, &kestrel, 60_000);
        let _link = dialled_by_skiff(dir.path(), socket, (&kestrel, &skiff));
        until(&kestrel, |store| store.message(&id).is_some()).await;

        let arrived = kestrel.message(&id).expect("it arrived");
        assert_eq!(
            arrived.get(KEY) == Some(&json!(true)),
            takes,
            "kept with the key only where its node took the word: {arrived}"
        );
        let (named, words, machine) = next_named(&mut asks, "TookProved");
        assert_eq!(
            (named, machine, is_a_digest(&words)),
            (id, json!("skiff"), true),
            "its node was told of the line before it was kept, by {words}"
        );
    }
}

// Kestrel's sessions said a line that kestrel's node proved, and
// kestrel's end of the link skiff dialled holds none of that node's
// memory. It asks the node of the line as it sends it, at a
// catch-up and as the line's change is told, and sends the key
// where the node keeps the line as proved in those words. Under a
// node that answers no such ask the line crosses without the key.
#[tokio::test(start_paused = true)]
async fn an_end_apart_sends_a_line_as_proved_only_where_its_node_keeps_it_so() {
    for keeps in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        let (_node, mut asks) = proving_node(&socket, Some(keeps));
        let before = saying_proved(&kestrel, 3_000, 0);
        apart_since(&skiff, &kestrel, 60_000);
        let _link = dialled_by_skiff(dir.path(), socket, (&kestrel, &skiff));
        until(&skiff, |store| store.message(&before).is_some()).await;
        let live = saying_proved(&kestrel, 0, 1);
        until(&skiff, |store| store.message(&live).is_some()).await;

        for (id, road) in [(&before, "a catch-up"), (&live, "a change told")] {
            let arrived = skiff.message(id).expect("it arrived");
            assert_eq!(
                arrived.get(KEY) == Some(&json!(true)),
                keeps,
                "{road} sent the key only where the node keeps the line: {arrived}"
            );
            let (named, words, _) = next_named(&mut asks, "Proved");
            assert_eq!(
                (&named, is_a_digest(&words)),
                (id, true),
                "{road} asked the node of the line it sent, by {words}"
            );
        }
    }
}

// A node that takes an ask and answers nothing would hold its end
// for the whole of its wait at every line that says the key, and a
// link hears nothing else meanwhile. So the end waits on such a
// node once, keeps each line as one nobody proved, and says to it
// no word of a line for the minute after: two lines cost one wait.
// Past the minute it says the next line's word to it again.
#[tokio::test(start_paused = true)]
async fn an_end_apart_says_no_word_for_a_minute_to_a_node_that_answered_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let (_node, mut asks) = proving_node(&socket, None);
    let lines = [proved_on(&skiff, 3_000, 0), proved_on(&skiff, 2_000, 1)];
    apart_since(&skiff, &kestrel, 60_000);
    let _link = dialled_by_skiff(dir.path(), socket, (&kestrel, &skiff));
    until(&kestrel, |store| {
        lines.iter().all(|id| store.message(id).is_some())
    })
    .await;

    for id in &lines {
        let arrived = kestrel.message(id).expect("it arrived");
        assert_eq!(
            arrived.get(KEY),
            None,
            "a line its node took no word of was kept as proved: {arrived}"
        );
    }
    let said = std::iter::from_fn(|| asks.try_recv().ok()).count();
    assert_eq!(
        said, 1,
        "the node that answered nothing was told of one line"
    );

    // Past the minute an end says no word to a node that answered
    // none, by the paused clock.
    tokio::time::sleep(Duration::from_secs(61)).await;
    let later = proved_on(&skiff, 0, 2);
    until(&kestrel, |store| store.message(&later).is_some()).await;
    let said = std::iter::from_fn(|| asks.try_recv().ok()).count();
    assert_eq!(said, 1, "past the minute the node is told of the next line");
}
