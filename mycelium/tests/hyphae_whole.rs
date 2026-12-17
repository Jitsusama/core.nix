//! A document past what one answer holds, read by the command as a
//! process: asked of a worker socket and of a node's own a piece an
//! ask, printed whole, and the call a read cut short ends on run as it
//! is lettered. And a quest's attachments refused as a name no hypha
//! holds: said in the command's words, and the call those words end on
//! run as it is lettered.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// The quest whose plan is read.
const QUEST: &str = "QEST-20261116-KESTRL";

/// Its plan, by the name its hypha lists.
const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

/// What the plan says: thirty bytes, sent ten a piece.
const TEXT: &str = "lift here\nhover now\ndive fast\n";

/// The hash a stand-in says of it.
const HASH: &str = "h-one";

/// A socket at `path` that answers the one line each connection asks
/// as `answer` does, which is given how many were asked before it;
/// with every line asked of it, in order.
fn stand_in(
    path: &Path,
    answer: impl Fn(usize, &Value) -> Value + Send + 'static,
) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let heard = Arc::new(Mutex::new(Vec::new()));
    let asked = Arc::clone(&heard);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().map_while(Result::ok) {
            let mut line = String::new();
            let _ = BufReader::new(&stream).read_line(&mut line);
            let Ok(ask) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let before = {
                let mut asked = asked.lock().expect("what was asked");
                asked.push(ask.clone());
                asked.len() - 1
            };
            let _ = writeln!(stream, "{}", answer(before, &ask));
        }
    });
    heard
}

/// What a node answers `named`, an ask's own words for the plan: kept
/// as too long where no piece is asked for, and else the ten bytes
/// from where the piece begins, the first beside the quest's record.
fn in_pieces(named: &Value) -> Value {
    let record = json!({"id": QUEST, "title": "Kestrels Hover"});
    let Some(begins) = named["begins"].as_u64() else {
        return json!({"Ok": {"Hypha": {"record": record, "document": {"Kept": "Long"}}}});
    };
    let from = usize::try_from(begins).expect("a place in the text");
    let piece = json!({
        "text": &TEXT[from..from + 10], "begins": begins, "of": TEXT.len(), "hash": HASH,
    });
    let beside = if begins == 0 { record } else { Value::Null };
    json!({"Ok": {"Hypha": {"record": beside, "document": {"Piece": piece}}}})
}

/// The command run with `words` in the folder `home`, told what `told`
/// sets and no worker socket or realm but those.
fn ran(home: &Path, words: &[&str], told: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_REALM", "work");
    for (name, path) in told {
        command.env(name, path);
    }
    for name in ["HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"] {
        command.env(name, home);
    }
    command.args(words).stdin(Stdio::null());
    command.output().expect("mycelium runs")
}

// A session on a worker machine that asks for a plan past one answer
// is printed it whole. Its worker socket is asked for the plan, the
// command is told it is too long, and the socket is then asked a piece
// at a time by the same ask with where the piece begins and, past the
// first, the hash the first gave; the plan is printed whole.
#[test]
fn a_session_on_a_worker_machine_is_printed_a_long_document_whole() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    let heard = stand_in(&socket, |_, ask| in_pieces(&ask["Hyphae"]));

    let told: [(&str, &Path); 1] = [("MYCELIUM_WORKER_SOCKET", &socket)];
    let ran = ran(home.path(), &["hyphae", "show", QUEST, PLAN], &told);

    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed, TEXT, "the plan whole and nothing else: {ran:?}");
    assert!(ran.status.success(), "and the command ends well: {ran:?}");
    let named = |more: Value| {
        let mut named = json!({"quest": QUEST, "document": PLAN});
        for (key, value) in more.as_object().into_iter().flatten() {
            named[key] = value.clone();
        }
        json!({"Hyphae": named})
    };
    assert_eq!(
        *heard.lock().expect("what was asked"),
        [
            named(json!({})),
            named(json!({"begins": 0})),
            named(json!({"begins": 10, "hash": HASH})),
            named(json!({"begins": 20, "hash": HASH})),
        ],
        "asked whole once, then a piece an ask, each on a connection of its own"
    );
}

// A machine's own node is asked the same by its own asks: for the
// plan, and then for each piece by the ask a piece has of its own.
#[test]
fn a_machines_node_is_asked_for_a_long_document_by_the_ask_for_a_piece() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let heard = stand_in(&socket, |_, ask| {
        let named = ask.get("Hypha").or_else(|| ask.get("HyphaPiece"));
        in_pieces(named.unwrap_or(&Value::Null))
    });

    let at = socket.to_str().expect("a path in letters");
    let words = [
        "--realm", "work", "--socket", at, "hyphae", "show", QUEST, PLAN,
    ];
    let ran = ran(home.path(), &words, &[]);

    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed, TEXT, "the plan whole and nothing else: {ran:?}");
    let piece = |begins: u64, hash: Option<&str>| {
        let mut named = json!({"quest": QUEST, "document": PLAN, "begins": begins});
        if let Some(hash) = hash {
            named["hash"] = json!(hash);
        }
        json!({"HyphaPiece": named})
    };
    assert_eq!(
        *heard.lock().expect("what was asked"),
        [
            json!({"Hypha": {"quest": QUEST, "document": PLAN}}),
            piece(0, None),
            piece(10, Some(HASH)),
            piece(20, Some(HASH)),
        ],
        "the plan asked for, then each piece by its own ask"
    );
}

// A refusal that names a call is held to it. A plan written under
// each of a read's three beginnings ends the read on the call that
// reads it again; that call is run as it is lettered, from where it
// was said, a session on a worker machine, and prints the plan.
#[test]
fn the_call_a_read_cut_short_ends_on_reads_the_document_whole_as_lettered() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    let written = format!(
        "{PLAN} of {QUEST} was written since its first piece was read, so no piece of the \
         older text is sent: ask again with `begins` 0 and no `hash`"
    );
    // The first seven asks are of a plan written under its read: asked
    // whole, then three beginnings of a first piece and a refusal.
    let heard = stand_in(&socket, move |before, ask| {
        let named = &ask["Hyphae"];
        let past = named["begins"].as_u64().is_some_and(|begins| begins > 0);
        if before < 7 && past {
            return json!({"Err": written});
        }
        in_pieces(named)
    });
    let told: [(&str, &Path); 1] = [("MYCELIUM_WORKER_SOCKET", &socket)];

    let cut = ran(home.path(), &["hyphae", "show", QUEST, PLAN], &told);

    let said = String::from_utf8_lossy(&cut.stderr);
    assert!(!cut.status.success(), "a read cut short fails: {cut:?}");
    assert!(
        cut.stdout.is_empty(),
        "and prints none of the plan: {cut:?}"
    );
    assert!(
        said.contains("was written three times while it was read, so none of it is printed"),
        "saying why: {said}"
    );
    let ticked: Vec<&str> = said.split('`').collect();
    let [_, call, rest] = ticked.as_slice() else {
        panic!("one call between backticks, which the words end on: {said}");
    };
    assert_eq!(
        rest.trim_end(),
        " reads it again from its start",
        "what the call does"
    );
    let mut words = call.split(' ');
    assert_eq!(words.next(), Some("mycelium"), "a call of the command");
    let words: Vec<&str> = words.collect();
    assert_eq!(
        heard.lock().expect("what was asked").len(),
        7,
        "seven asks so far"
    );

    let again = ran(home.path(), &words, &told);

    let printed = String::from_utf8_lossy(&again.stdout);
    assert_eq!(
        printed, TEXT,
        "the call as lettered prints the plan: {again:?}"
    );
}

/// What a node answers an ask for a name that is no document of a
/// quest, and a node from before attachments were read an ask for
/// them.
const UNNAMED: &str = "the hypha's record names no such document";

/// The one call `said`, a refusal, names between backticks, as the
/// words after `mycelium`, and what follows it.
fn call_in(said: &str) -> (Vec<&str>, &str) {
    let ticked: Vec<&str> = said.split('`').collect();
    let [_, call, rest] = ticked.as_slice() else {
        panic!("wanted one call between backticks, which the words end on: {said}");
    };
    let mut words = call.split(' ');
    assert_eq!(
        words.next(),
        Some("mycelium"),
        "wanted a call of the command: {said}"
    );
    (words.collect(), rest.trim_end())
}

// A node from before a quest's attachments were listed refuses their
// list as a name no hypha holds. The command says that in words of
// its own, since no node that lists them refuses the list so, and
// ends on the read of what the quest leaves open.
#[test]
fn a_list_of_attachments_a_node_from_before_refuses_is_said_in_the_commands_words() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    // As a worker machine's node from before says it, asking no machine.
    let unnamed_so = "no quest's hypha names a document so";
    let _heard = stand_in(&socket, move |_, _| json!({"Err": unnamed_so}));
    let told: [(&str, &Path); 1] = [("MYCELIUM_WORKER_SOCKET", &socket)];

    let words = ["hyphae", "show", QUEST, "attachments"];
    let refused = ran(home.path(), &words, &told);

    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(
        !refused.status.success(),
        "wanted the read to fail: {refused:?}"
    );
    assert!(
        said.contains(&format!("{QUEST}'s attachments are not listed")),
        "wanted it to say what is not listed: {said}"
    );
    assert!(
        said.contains("as a node from before a hypha's attachments were listed answers"),
        "wanted it to say a node is from before: {said}"
    );
    let (call, rest) = call_in(&said);
    assert_eq!(
        (call.as_slice(), rest),
        (
            ["hyphae", "show", QUEST, "--open"].as_slice(),
            " reads what the hypha leaves open"
        ),
        "wanted it to end on the read of the hypha's open view"
    );
}

// An attachment refused as a name no hypha holds may be one the quest
// doesn't hold, or asked of a node from before one was read by name.
// The command says both and ends on the call that lists the quest's
// attachments; that call is run as it is lettered, from where it was
// said, a session on a worker machine, and prints the list.
#[test]
fn the_call_an_unnamed_attachment_ends_on_lists_the_attachments_as_lettered() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("worker.sock");
    let list = "{\"name\":\"attachments/NOTES.md\",\"bytes\":7}\n{\"unsaid\":0,\"past\":0}\n";
    let _heard = stand_in(&socket, move |_, ask| {
        if ask["Hyphae"]["document"] != "attachments" {
            return json!({"Err": UNNAMED});
        }
        let record = json!({"id": QUEST, "title": "Kestrels Hover"});
        json!({"Ok": {"Hypha": {"record": record, "document": {"Said": list}}}})
    });
    let told: [(&str, &Path); 1] = [("MYCELIUM_WORKER_SOCKET", &socket)];
    let absent = "attachments/ABSENT.md";

    let refused = ran(home.path(), &["hyphae", "show", QUEST, absent], &told);

    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(
        !refused.status.success(),
        "wanted the read to fail: {refused:?}"
    );
    assert!(
        said.contains(&format!("{absent} of {QUEST} is not printed")),
        "wanted it to say what is not printed: {said}"
    );
    let either = format!(
        "either {QUEST} holds no attachment so named or a node asked is from before an \
         attachment was read by name"
    );
    assert!(said.contains(&either), "wanted it to say both: {said}");
    let (call, rest) = call_in(&said);
    assert_eq!(
        rest, " lists the attachments it holds, or says that a node is from before",
        "wanted what the call does said after it"
    );

    let again = ran(home.path(), &call, &told);

    let printed = String::from_utf8_lossy(&again.stdout);
    assert_eq!(
        printed, list,
        "wanted the call as lettered to print the list: {again:?}"
    );
}
