//! A program of an account the machine's declaration names for
//! programs, which is neither the node's account nor the one its
//! sessions run as. The worker socket says a line for it under a
//! label of its own and keeps it a watch of what answers that
//! label; it is refused everything else, and a session that asks as
//! one is refused in words, since a session says under its own name.

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::super::super::worker::Holdings;
use super::super::super::worker::tests::{served, served_to};
use super::super::*;
use super::{NO_REALM, asked_by_its_account, says};

/// The process a case's client is said to be.
const PID: i32 = 4242;

/// How long a case waits on the node's next line before it fails
/// rather than hangs: each wait ends the moment the line comes, so
/// this only bounds a hang, by as long as a machine under load gives
/// the node's other cases.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a session that asks as a program is told.
const NO_SESSION: &str = "skiff says and watches nothing as a program for the account its \
                          sessions run as, so no session says as one: say it under the \
                          session's own name, with --from and that name";

/// The account a case's node runs as: this process's own.
fn own() -> u32 {
    rustix::process::geteuid().as_raw()
}

/// The account a case's sessions run as, which is no account of
/// this process.
fn sessions() -> u32 {
    own().wrapping_add(1)
}

/// An account that is neither, as a machine's programs run as one.
fn hub() -> u32 {
    own().wrapping_add(2)
}

/// Skiff's node over `dir`, whose declaration names `programs`
/// where a case gives any, sealed as a machine's is.
fn declaring(dir: &Path, store: &Memory, programs: Option<&Value>) -> Shared<Memory> {
    let mut skiff = asked_by_its_account(dir, store);
    let mut declared = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    if let Some(programs) = programs {
        declared["programs"] = programs.clone();
    }
    fs::write(&skiff.declared, declared.to_string()).expect("what skiff declares is written");
    let shut = fs::Permissions::from_mode(0o600);
    fs::set_permissions(&skiff.declared, shut).expect("it is its owner's alone");
    skiff.runs = Arc::new(runs_of(&dir.join("node.sock")));
    skiff
}

/// A client's end of a connection to a worker socket.
struct End(BufReader<UnixStream>);

impl End {
    /// The end of a program of the account [`hub`] on `skiff`.
    fn of_the_hub(skiff: &Shared<Memory>) -> Self {
        Self(BufReader::new(served_to(skiff, sessions(), (hub(), PID))))
    }

    /// Says `asked` as a line.
    async fn say(&mut self, asked: &Value) {
        let line = format!("{asked}\n");
        let said = self.0.get_mut().write_all(line.as_bytes());
        said.await.expect("the client asks");
    }

    /// The next line the node says.
    async fn next(&mut self) -> Value {
        let mut line = String::new();
        let read = tokio::time::timeout(PATIENCE, self.0.read_line(&mut line));
        read.await
            .expect("the node says a line in time")
            .expect("the node answers, or hangs up");
        serde_json::from_str(&line).expect("a line of JSON")
    }

    /// What the node answers `asked`.
    async fn ask(&mut self, asked: &Value) -> Value {
        self.say(asked).await;
        self.next().await
    }
}

/// A line to TERN01 that names no sender, said under `label`, with
/// each key of `beside` too.
fn line(label: &str, beside: &Value) -> Value {
    let mut send = json!({
        "from": "", "groups": ["peer.tern01"], "text": "run 7 ended", "program": label,
    });
    for (key, said) in beside.as_object().expect("keys to say beside it") {
        send[key] = said.clone();
    }
    json!({ "Send": send })
}

/// The first state the node says a new connection of the hub's that
/// asks the watch `watch` on `skiff`.
async fn first_state(skiff: &Shared<Memory>, watch: Value) -> Value {
    let mut again = End::of_the_hub(skiff);
    assert_eq!(again.ask(&watch).await, json!({"Ok": "Watching"}));
    again.next().await
}

/// The id of the line `answered` says was sent.
fn id_of(answered: &Value) -> String {
    let id = answered["Ok"]["Sent"]["id"].as_str();
    id.unwrap_or_else(|| panic!("the line is sent: {answered}"))
        .to_owned()
}

/// Has `skiff` hear a line OAR001 says to WREN01, in answer to `re`
/// where a case names one; its id, which ends on `tail`.
fn heard(skiff: &Shared<Memory>, store: &Memory, tail: &str, re: Option<&str>) -> String {
    let now = jiff::Timestamp::now();
    let id = format!("{}-OAR001-7-{tail}", now.as_millisecond());
    let mut body = json!({
        "v": 1, "id": id, "at": now.to_string(), "from": "OAR001",
        "to": ["@WREN01"], "text": "taken",
    });
    if let Some(re) = re {
        body["re"] = json!(re);
    }
    store.send_here(&id, body);
    skiff.changed(Change::Message(id.clone()));
    id
}

// The programs of a machine that places no session have no session's name
// to say under, and as the sessions' account any session could say as them.
// So the machine declares the account they run as and its labels, and the
// worker socket says a line for a process of that account as the node's own
// socket says one for the node's: under the node's name, with the label
// beside it.
#[tokio::test]
async fn a_declared_accounts_program_says_a_line_a_finding_and_a_question_under_its_label() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([{"account": hub(), "labels": ["run-placer", "teller"]}]);
    let mut skiff = declaring(dir.path(), &store, Some(&rows));
    skiff.machine = "skiff-two".to_owned();
    let mut placer = End::of_the_hub(&skiff);

    for intent in [None, Some("finding"), Some("question")] {
        let beside = intent.map_or_else(|| json!({}), |intent| json!({ "intent": intent }));
        let answered = placer.ask(&line("run-placer", &beside)).await;

        let sent = &answered["Ok"]["Sent"];
        assert_eq!(sent["from"], "mycelium@skiff_two", "the node's own name");
        assert_eq!(sent["program"], "run-placer", "as its watchers hear it");
        let body = store.message(&id_of(&answered)).expect("the line is kept");
        assert_eq!(body["program"], "run-placer", "as it is kept: {body}");
        assert_eq!(body["to"], json!(["@TERN01"]), "{body}");
        assert_eq!(
            body.get("intent"),
            intent.map(|intent| json!(intent)).as_ref()
        );
        assert!(
            !mesh::stays_here(&body, |_| None),
            "each end says it on: {body}"
        );
        let said = mesh::message(&body).expect("a message");
        assert!(skiff.takes(&said), "the node takes it as one it said");
    }
}

// The account says under its own labels and no other, and nothing
// that stops a session: a line under a node's name is taken by
// every far end, and a hold or a word to the whole machine under it
// is the node's own account's to have said. Each refusal keeps
// nothing, and the connection is asked on after it.
#[tokio::test]
async fn a_declared_account_is_refused_any_label_not_its_own_and_any_other_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([
        {"account": hub(), "labels": ["run-placer"]},
        {"account": hub().wrapping_add(1), "labels": ["backup"]},
    ]);
    let skiff = declaring(dir.path(), &store, Some(&rows));
    let before = store.messages_put();
    let mut placer = End::of_the_hub(&skiff);
    let hub = hub();
    let not_its_own = format!(
        "skiff says and watches nothing as backup for account {hub}: its declaration gives \
         that account other labels, run-placer among them; ask under one of those"
    );
    let wider = "skiff says a declared account's line to a peer as an fyi, a finding or a \
                 question and to a group as an fyi or a finding, and this one is a hold, a \
                 pivot or for the whole machine: say it as one of those";
    let two = format!(
        "skiff's worker socket answers account {hub} two asks alone, a line under a label its \
         declaration gives it and a watch of what answers one: ask one of those"
    );
    let unlabelled = format!(
        "skiff says a line for account {hub} only under a label its declaration gives that \
         account; say it with --program and the label"
    );
    let mut bare = line("run-placer", &json!({}));
    bare["Send"]
        .as_object_mut()
        .expect("a send")
        .remove("program");

    let refused = [
        (line("backup", &json!({})), not_its_own.as_str()),
        (
            line("Run Placer", &json!({})),
            "a program's label is 1 to 32 of a-z, 0-9 and -, which \"Run Placer\" isn't; say \
             one that is",
        ),
        (bare, unlabelled.as_str()),
        (
            line("run-placer", &json!({"from": "WREN01"})),
            "a program's line names no sender, and this one names \"WREN01\": skiff's node \
             says it under its own name; say it with --program alone",
        ),
        (line("run-placer", &json!({"realm": "home"})), NO_REALM),
        (line("run-placer", &json!({"intent": "hold"})), wider),
        (line("run-placer", &json!({"intent": "pivot"})), wider),
        (line("run-placer", &json!({"groups": ["machine"]})), wider),
        (
            json!({"Watch": {"program": "backup"}}),
            not_its_own.as_str(),
        ),
        (json!({"Watch": {"session": "s-oar"}}), two.as_str()),
        (json!({"Presence": {"presence": {}}}), two.as_str()),
        (json!("run-placer"), two.as_str()),
    ];
    for (asked, why) in refused {
        let answered = placer.ask(&asked).await;
        assert_eq!(answered, json!({ "Err": why }), "asked {asked}");
    }

    assert_eq!(store.messages_put(), before, "nothing of any is kept");
    let answered = placer.ask(&line("run-placer", &json!({}))).await;
    assert_eq!(
        answered["Ok"]["Sent"]["program"], "run-placer",
        "{answered}"
    );
}

// A question asks an answer of each session that hears it, and one
// said to a group asks it of every session in that group at once,
// which no session is let do. A program says under a node's name,
// so it is held to the same: its question goes to peers by address,
// and what it says to a group is an fyi or a finding.
#[tokio::test]
async fn a_declared_accounts_question_goes_to_peers_by_address_and_to_no_group() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([{"account": hub(), "labels": ["run-placer"]}]);
    let skiff = declaring(dir.path(), &store, Some(&rows));
    let before = store.messages_put();
    let mut placer = End::of_the_hub(&skiff);
    let to_a_group = "skiff says a declared account's question to peers by address alone, and \
                      this one names the group #quest/4uhc5q: put it to each peer by address, \
                      or say it to the group as an fyi or a finding";

    for groups in [
        json!(["quest.4uhc5q"]),
        json!(["peer.tern01", "quest.4uhc5q"]),
    ] {
        let asked = line(
            "run-placer",
            &json!({"intent": "question", "groups": groups}),
        );
        let answered = placer.ask(&asked).await;
        assert_eq!(answered, json!({ "Err": to_a_group }), "asked {asked}");
    }
    assert_eq!(store.messages_put(), before, "nothing of either is kept");

    let said = [
        json!({"intent": "finding", "groups": ["quest.4uhc5q"]}),
        json!({"intent": "fyi", "groups": ["quest.4uhc5q"]}),
        json!({"groups": ["quest.4uhc5q"]}),
        json!({"intent": "question", "groups": ["peer.tern01", "peer.oar001"]}),
    ];
    for beside in said {
        let answered = placer.ask(&line("run-placer", &beside)).await;
        assert_eq!(
            answered["Ok"]["Sent"]["program"], "run-placer",
            "said {beside}: {answered}"
        );
    }
}

// A session's line is said under its own name, which its presence
// vouches for. Asked as a program's at the worker socket it is
// refused in words that say so, a watch of a label too, whatever
// the machine declares; and a machine that declares no programs
// answers an account that is not its sessions' as it did before the
// key, and has nothing to say of it on its log.
#[tokio::test]
async fn a_session_asks_nothing_as_a_program_and_a_node_that_declares_none_answers_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = declaring(dir.path(), &store, None);
    let before = store.messages_put();
    let holdings = Holdings::default();

    let asks = [
        line("run-placer", &json!({})),
        json!({"Watch": {"program": "run-placer"}}),
        json!({"Watch": {"session": "s-oar", "program": "run-placer"}}),
    ];
    for asked in asks {
        let mut session = End(BufReader::new(served(&skiff, &holdings)));
        let answered = session.ask(&asked).await;
        assert_eq!(answered, json!({ "Err": NO_SESSION }), "asked {asked}");
    }

    let mut stranger = End::of_the_hub(&skiff);
    let alone = json!({"Err": "the worker socket answers only its worker's account"});
    assert_eq!(
        stranger.next().await,
        alone,
        "an account it declares nothing for"
    );
    assert_eq!(store.messages_put(), before, "nothing of any is kept");
    let said = crate::lines::said_holding("programs run as");
    assert_eq!(said, [""; 0], "the log says nothing of none declared");
}

// A row that names the account sessions run as would let any session
// say as the program, so it is left out: a process of that account
// is a session's still, and is refused as one. The log says the row
// once, however many connections read the declaration after.
#[tokio::test]
async fn a_row_of_the_sessions_account_is_left_out_and_said_on_the_log_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([
        {"account": sessions(), "labels": ["run-placer"]},
        {"account": hub(), "labels": ["teller"]},
    ]);
    let skiff = declaring(dir.path(), &store, Some(&rows));

    let session = served_to(&skiff, sessions(), (sessions(), PID));
    let mut session = End(BufReader::new(session));
    let answered = session.ask(&line("run-placer", &json!({}))).await;
    assert_eq!(answered, json!({ "Err": NO_SESSION }));
    for _ in 0..2 {
        let mut teller = End::of_the_hub(&skiff);
        let answered = teller.ask(&line("teller", &json!({}))).await;
        assert_eq!(answered["Ok"]["Sent"]["program"], "teller", "{answered}");
    }

    let said = crate::lines::said_holding("programs run as");
    let left_out = format!(
        "the accounts that programs run as, as this machine declares them: row 1 of \
         \"programs\" is left out: it names account {}, which this machine's sessions run as, \
         and no session says as a program",
        sessions()
    );
    assert_eq!(said, [left_out], "once, and of that row alone");
}

// A label is one account's alone. The node's own account could say
// any label at the node's own socket, so a line under the run
// placer's label proved nothing of who said it. It says none under
// a label a row names, and every other as it did.
#[tokio::test]
async fn the_nodes_own_socket_says_no_line_under_a_label_a_row_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([{"account": hub(), "labels": ["teller"]}]);
    let skiff = declaring(dir.path(), &store, Some(&rows));
    let before = store.messages_put();

    let refused = says(&skiff, &json!({"program": "teller"})).err();

    let why = format!(
        "skiff says no line as teller for its node's account: its declaration names that \
         label in a row of account {}; say it under a label no row of its \"programs\" names",
        hub()
    );
    assert_eq!(refused, Some(why));
    assert_eq!(store.messages_put(), before, "nothing of it is kept");
    let other = says(&skiff, &json!({"program": "backup"}));
    assert!(other.is_ok(), "a label no row names is said: {other:?}");
}

// Nobody answers to a node's name, so a program is answered by the
// line it said: a watch of its label hears each line kept here that
// names, in `re`, a line this node said under that label, wherever
// the answer is sent, and nothing else: no answer to another
// label's line or to a session's, and no line that answers nothing.
// Its first state holds the latest of those after its marker.
#[tokio::test]
async fn a_watch_of_a_label_hears_what_answers_its_lines_and_nothing_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let rows = json!([{"account": hub(), "labels": ["run-placer", "teller"]}]);
    let skiff = declaring(dir.path(), &store, Some(&rows));
    let mut placer = End::of_the_hub(&skiff);
    let question = json!({"intent": "question"});
    let asked = id_of(&placer.ask(&line("run-placer", &question)).await);
    let tellers = id_of(&placer.ask(&line("teller", &question)).await);
    let sessions_own = heard(&skiff, &store, "0", None);
    let kept = |id: &str| store.message(id).expect("the line is kept");

    let mut watch = End::of_the_hub(&skiff);
    let all_of_it = json!({"Watch": {"program": "run-placer", "recent": 10}});
    assert_eq!(watch.ask(&all_of_it).await, json!({"Ok": "Watching"}));
    let none = json!({"MessagesChanged": {"messages": []}});
    assert_eq!(watch.next().await, none, "nothing answers it yet");

    let first = heard(&skiff, &store, "a", Some(&asked));
    let heard_first = json!({"Message": {"message": kept(&first)}});
    assert_eq!(
        watch.next().await,
        heard_first,
        "as the mesh's file holds it"
    );
    let to_the_teller = heard(&skiff, &store, "b", Some(&tellers));
    heard(&skiff, &store, "c", Some(&sessions_own));
    heard(&skiff, &store, "d", None);
    let second = heard(&skiff, &store, "e", Some(&asked));
    let heard_second = json!({"Message": {"message": kept(&second)}});
    assert_eq!(watch.next().await, heard_second, "none between is its own");

    let both = first_state(&skiff, all_of_it).await;
    let all = json!({"MessagesChanged": {"messages": [kept(&first), kept(&second)]}});
    assert_eq!(both, all, "the answers to its lines, oldest first");
    let latest = json!({"MessagesChanged": {"messages": [kept(&second)]}});
    let last = json!({"Watch": {"program": "run-placer", "recent": 1}});
    assert_eq!(
        first_state(&skiff, last).await,
        latest,
        "the latest it asks for"
    );
    let after = json!({"Watch": {"program": "run-placer", "since": &first}});
    assert_eq!(
        first_state(&skiff, after).await,
        latest,
        "those after its marker"
    );
    let tellers_own = json!({"MessagesChanged": {"messages": [kept(&to_the_teller)]}});
    let of_the_teller = json!({"Watch": {"program": "teller", "recent": 10}});
    let teller = first_state(&skiff, of_the_teller).await;
    assert_eq!(teller, tellers_own, "each label hears its own");
}
