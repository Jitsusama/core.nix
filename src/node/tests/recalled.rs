//! The tests of a recall: the search of what sessions wrote that the
//! person's own login asks a node, which hands it to this machine's
//! reader and answers only what it can vouch the shape of.

use super::*;

/// A node and what stops it, kept for as long as a test asks it.
type Node = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
);

/// Where skiff's node in `dir` listens, and beside which a test leaves
/// it a reader.
fn socket_in(dir: &Path) -> PathBuf {
    dir.join("skiff").join("work.sock")
}

/// Skiff's node in `dir`, and a client of it that has said hello and
/// asks as the person's own login, begun at 4242 by the kernel's word.
async fn skiff(dir: &Path) -> (Speaking, Node) {
    skiff_keeping(dir, &Memory::default()).await
}

/// [`skiff`], its node keeping what it knows in `store`.
async fn skiff_keeping(dir: &Path, store: &Memory) -> (Speaking, Node) {
    let socket = socket_in(dir);
    let dials = Vec::<Piped>::new();
    let node = node_sharing(store, "skiff", dials, None, &socket, None);
    // Ahead of the hello: when its asker began is read as the node
    // takes its connection up.
    asks_as_the_person(&socket);
    began(&socket, 4242);
    let client = Speaking::greeted(&socket).await;
    (client, node)
}

/// Has the kernel say, beside `socket`, that the asker, this process,
/// began at `ticks`.
fn began(socket: &Path, ticks: u64) {
    let pid = std::process::id();
    let stat = format!("{pid} (mycelium) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {ticks} 0 0\n");
    fs::write(procs_of(socket).join(pid.to_string()).join("stat"), stat)
        .expect("its stat is written");
}

/// Leaves skiff's node in `dir` a reader, before it starts: one that
/// keeps the ask it is handed as `asked` beside the socket and then
/// does `then`, a shell's words.
fn reader(dir: &Path, then: &str) {
    let asked = dir.join("skiff").join("asked");
    reader_doing(dir, &format!("cat > '{}'; {then}", asked.display()));
}

/// Leaves skiff's node in `dir` a reader, before it starts, that does
/// `script`, a shell's words, whole.
fn reader_doing(dir: &Path, script: &str) {
    let beside = dir.join("skiff");
    // This account's alone to enter, as the node asks of its socket's.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&beside)
        .expect("the node's folder");
    fs::write(beside.join("recalls-with"), script).expect("the reader is left");
}

/// Leaves skiff's node in `dir` a reader that says `answer`, a line.
fn reader_saying(dir: &Path, answer: &str) {
    let said = dir.join("skiff").join("answer");
    reader(dir, &format!("cat '{}'", said.display()));
    fs::write(said, format!("{answer}\n")).expect("its answer is left");
}

/// The ask the reader of skiff's node in `dir` was handed.
fn handed(dir: &Path) -> Value {
    let asked = fs::read_to_string(dir.join("skiff").join("asked")).expect("what it was handed");
    serde_json::from_str(&asked).expect("an ask is JSON")
}

/// A search of the session `id` for the word tide.
fn seeks(id: &str) -> Value {
    json!({"id": id, "all": ["tide"], "any": []})
}

/// The `nth` line a session's person wrote, `text`.
fn line(nth: u64, text: &str) -> Value {
    json!({"entry": format!("e{nth}"), "nth": nth, "who": "person", "text": text})
}

/// What the node `client` speaks to answers a recall of `sessions`, at
/// most 20 lines of each, within thirty seconds: the longest an ask
/// may wait, which a reader that answers uses none of.
async fn recalls(client: &mut Speaking, sessions: Value) -> Value {
    let ask = json!({"id": 2, "ask": "recall", "sessions": sessions, "most": 20, "within": 30_000});
    client.ask(ask).await;
    client.next().await
}

#[tokio::test]
async fn only_the_persons_own_login_recalls_what_sessions_wrote() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = json!({"recalled": [{"id": "s-a", "lines": [line(4, "the tide turns")],
                                    "older": 0}], "unread": []});
    reader_saying(dir.path(), &said.to_string());
    let (mut client, _node) = skiff(dir.path()).await;

    asks_below(&socket_in(dir.path()), P7003);
    let refused = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message":
            "this asks from mycelium-pi-f3d9.scope, an agent's, so it can't recall what \
             sessions wrote: only the person's own login does"}),
        "an agent is told nothing a session wrote"
    );

    // Our council on the word (9 December 2026): a fenced session's
    // command that left its pi's line stands in the person's own
    // unit below no pi, and differs from the person's shell only in
    // the marks a fence leaves, here its bar on gaining privileges.
    asks_as_the_person(&socket_in(dir.path()));
    let asker = procs_of(&socket_in(dir.path())).join(std::process::id().to_string());
    fs::write(
        asker.join("status"),
        "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n",
    )
    .expect("its status is written");
    let refused = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"],
        json!({"code": "refused", "message":
            "this asker, judged a strictly fenced agent, can't recall what sessions wrote: \
             only the person's own login does"}),
        "nor is a fenced process that left its pi"
    );
    assert!(
        !dir.path().join("skiff").join("asked").exists(),
        "and the reader is handed nothing for either"
    );

    asks_as_the_person(&socket_in(dir.path()));
    let answered = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        answered["recalled"],
        json!([{"id": "s-a", "lines": [line(4, "the tide turns")], "older": 0}]),
        "the person is: {answered}"
    );
}

// Our council on the recall (9 December 2026): both judgements read
// the asker by its number as it is when it asks, so a process that
// took the number of a login that connected and went was answered
// what sessions wrote as that login.
#[tokio::test]
async fn a_recall_from_a_process_that_took_its_askers_number_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = json!({"recalled": [{"id": "s-a", "lines": [line(4, "the tide turns")],
                                    "older": 0}], "unread": []});
    reader_saying(dir.path(), &said.to_string());
    let (mut client, _node) = skiff(dir.path()).await;
    let socket = socket_in(dir.path());
    let answered = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        answered["unread"],
        json!([]),
        "the process that connected is answered: {answered}"
    );
    let asked = dir.path().join("skiff").join("asked");
    fs::remove_file(&asked).expect("what the reader was handed");

    let taken = json!({"code": "refused", "message":
        "the process that asked can't be told from one that took its number since"});
    began(&socket, 4243);
    let refused = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        refused["error"], taken,
        "one that began at another time is not"
    );

    // One the node read no start of as it took its connection up is
    // told so and what mends it, its start unread still or read since.
    let stat = procs_of(&socket).join(std::process::id().to_string());
    fs::remove_file(stat.join("stat")).expect("its stat is taken away");
    let mut late = Speaking::greeted(&socket).await;
    let unread = "when the process that asked began wasn't read as its connection was taken \
                  up, so it can't be told from one that took its number: connecting again \
                  mends it";
    for reads_now in [false, true] {
        if reads_now {
            began(&socket, 4242);
        }
        let refused = recalls(&mut late, json!([seeks("s-a")])).await;
        assert_eq!(
            refused["error"],
            json!({"code": "refused", "message": unread}),
            "nor is one whose start was never read, read now or not: {reads_now}"
        );
    }
    assert!(
        !asked.exists(),
        "and the reader is handed nothing for either"
    );
}

#[tokio::test]
async fn a_recall_is_answered_from_what_this_machines_reader_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // The reader says more than the shape holds, in a line, a session
    // and the answer; and answers a session nobody asked of.
    let said = json!({
        "recalled": [
            {"id": "s-b", "lines": [], "older": "more", "folder": "/home"},
            {"id": "s-a", "older": 3, "lines": [
                {"entry": "e7", "nth": 7, "who": "model", "text": "high tide at six",
                 "path": "/home/log"},
                line(9, "tide tables"),
            ]},
            {"id": "s-other", "lines": [line(1, "another's tide")], "older": 0},
        ],
        "unread": ["s-b"], "took": 12, "folder": "/home",
    });
    reader_saying(dir.path(), &said.to_string());
    let (mut client, _node) = skiff(dir.path()).await;

    // Neither number is the one an ask that says none is given.
    let sessions = json!([seeks("s-a"), {"id": "s-b", "any": ["ebb", "flood"]}, seeks("s-c")]);
    let ask = json!({"id": 2, "ask": "recall", "sessions": sessions, "most": 7, "within": 30_000});
    client.ask(ask).await;
    let answered = client.next().await;
    assert_eq!(
        answered["recalled"],
        json!([
            {"id": "s-a", "older": 3, "lines": [
                {"entry": "e7", "nth": 7, "who": "model", "text": "high tide at six"},
                line(9, "tide tables"),
            ]},
            {"id": "s-b", "lines": [], "older": "more"},
        ]),
        "each session asked of, in the order asked, with the fields of the shape alone: {answered}"
    );
    assert_eq!(
        answered["unread"],
        json!(["s-c"]),
        "and the one the reader recalled nothing of is unread, whatever it said was"
    );
    let mut named: Vec<&str> = (answered.as_object())
        .map(|answer| answer.keys().map(String::as_str).collect())
        .unwrap_or_default();
    named.sort_unstable();
    assert_eq!(
        named,
        ["id", "recalled", "took", "unread"],
        "and nothing else the reader said is in the answer: {answered}"
    );
    assert_eq!(
        handed(dir.path()),
        json!({"ask": "recall", "most": 7, "within": 30_000, "sessions": [
            {"id": "s-a", "all": ["tide"], "any": []},
            {"id": "s-b", "all": [], "any": ["ebb", "flood"]},
            {"id": "s-c", "all": ["tide"], "any": []},
        ]}),
        "the reader is handed the ask as the node read it"
    );
}

#[tokio::test]
async fn a_session_another_machine_runs_is_not_asked_of_this_machines_reader() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // The reader would answer each, were it asked of each.
    let said = json!({"recalled": [
        {"id": "s-far", "lines": [line(1, "a far tide")], "older": 0},
        {"id": "s-near", "lines": [line(3, "this shore's tide")], "older": 0},
        {"id": "s-a", "lines": [line(2, "a near tide")], "older": 0},
    ], "unread": []});
    reader_saying(dir.path(), &said.to_string());
    let store = Memory::default();
    let (mut client, _node) = skiff_keeping(dir.path(), &store).await;
    // Once the node has started, as a link carries it, since a session
    // of a machine no link claims as the node starts is let go.
    let at = jiff::Timestamp::now().to_string();
    let far = json!({"session": "s-far", "addresses": ["FARAWY"], "groups": [],
                     "busy": true, "state": "working", "at": at});
    store
        .put_presence("s-far", "tern", &far)
        .expect("tern's session is kept");
    listed(socket_in(dir.path()), "s-far").await;
    // And one of this machine's own, kept as a session here is.
    let near = json!({"session": "s-near", "addresses": ["NEARBY"], "groups": [],
                      "busy": true, "state": "working", "at": at});
    store.start_here("s-near", near, true);
    listed(socket_in(dir.path()), "s-near").await;

    // An ask that says no number of lines.
    let sessions = json!([seeks("s-far"), seeks("s-near"), seeks("s-a")]);
    let ask = json!({"id": 2, "ask": "recall", "sessions": sessions, "within": 30_000});
    client.ask(ask).await;
    let answered = client.next().await;
    assert_eq!(
        answered["recalled"],
        json!([
            {"id": "s-near", "lines": [line(3, "this shore's tide")], "older": 0},
            {"id": "s-a", "lines": [line(2, "a near tide")], "older": 0},
        ]),
        "this machine's session and the one no machine is known to run are this reader's: {answered}"
    );
    assert_eq!(
        answered["unread"],
        json!(["s-far"]),
        "and tern's, which no link reaches, is unread"
    );
    assert_eq!(
        handed(dir.path()),
        json!({"ask": "recall", "most": 20, "within": 30_000, "sessions": [
            {"id": "s-near", "all": ["tide"], "any": []},
            {"id": "s-a", "all": ["tide"], "any": []},
        ]}),
        "of which the reader is handed nothing, and the lines an ask that says none is given"
    );
}

#[tokio::test]
async fn an_ask_that_says_no_wait_gives_its_reader_ten_seconds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // One that never answers, so the wait is read off how the node
    // says it ended, however long the reader took to start.
    reader_doing(dir.path(), "cat > /dev/null; sleep 600");
    let (mut client, _node) = skiff(dir.path()).await;

    let ask = json!({"id": 2, "ask": "recall", "sessions": [seeks("s-a")]});
    client.ask(ask).await;
    let within = Duration::from_secs(10);
    let answered = tokio::time::timeout(within + PATIENCE, client.lines.next_line())
        .await
        .expect("the node answers once its reader's time is up")
        .expect("the node is read")
        .expect("the node answers");
    let answered: Value = serde_json::from_str(&answered).expect("an answer is JSON");
    assert_eq!(answered["unread"], json!(["s-a"]), "{answered}");
    let said = "a recall's reader answered nothing: /bin/sh said nothing within 10000 milliseconds";
    assert!(
        (crate::lines::said().iter()).any(|line| line.contains(said)),
        "and the log says how long an ask that says no wait is given: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_given_no_reader_answers_each_session_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut client, _node) = skiff(dir.path()).await;

    let answered = recalls(&mut client, json!([seeks("s-a"), seeks("s-b")])).await;
    assert_eq!(
        (&answered["recalled"], &answered["unread"]),
        (&json!([]), &json!(["s-a", "s-b"])),
        "nothing is recalled and each is unread: {answered}"
    );
}

#[tokio::test]
async fn a_recall_past_what_one_ask_may_hold_is_refused_saying_which() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), r#"{"recalled": [], "unread": []}"#);
    let (mut client, _node) = skiff(dir.path()).await;
    let many: Vec<Value> = (0..65).map(|nth| seeks(&format!("s-{nth}"))).collect();
    let words = |words: &[&str]| json!([{"id": "s-a", "all": words}]);
    let long = "x".repeat(65);
    let asks = [
        (json!({"sessions": []}), "a recall names no session"),
        (
            json!({"sessions": many}),
            "a recall names 65 sessions, and one ask may name 64",
        ),
        (
            json!({"sessions": [seeks("../s-a")]}),
            "a recall's session 1 goes by no id: one is letters, digits, `-` and `_`, 96 at most",
        ),
        (
            json!({"sessions": [seeks(&"s".repeat(97))]}),
            "a recall's session 1 goes by no id: one is letters, digits, `-` and `_`, 96 at most",
        ),
        (
            json!({"sessions": [seeks("s-a"), seeks("s-a")]}),
            "a recall names s-a twice",
        ),
        (
            json!({"sessions": [{"id": "s-a"}]}),
            "a recall names no word to find in s-a",
        ),
        (
            json!({"sessions": [{"id": "s-a", "all": ["a", "b", "c", "d", "e"],
                                  "any": ["f", "g", "h", "i"]}]}),
            "a recall names 9 words to find in s-a, and a session may be asked 8",
        ),
        (
            json!({"sessions": words(&[&long])}),
            "a recall's word for s-a is longer than 64 characters",
        ),
        (
            json!({"sessions": words(&["high\ntide"])}),
            "a recall's word for s-a isn't one printable line",
        ),
        (
            json!({"sessions": words(&["high\u{2028}tide"])}),
            "a recall's word for s-a isn't one printable line",
        ),
        (
            json!({"sessions": words(&[""])}),
            "a recall's word for s-a is empty",
        ),
        (
            json!({"sessions": [{"id": "s-a", "all": "tide"}]}),
            "a recall's `all` for s-a isn't a list of words",
        ),
        (
            json!({"sessions": [seeks("s-a")], "most": 21}),
            "a recall asks for 21 lines a session, and may ask for 1 to 20",
        ),
        (
            json!({"sessions": [seeks("s-a")], "most": 0}),
            "a recall asks for 0 lines a session, and may ask for 1 to 20",
        ),
        (
            json!({"sessions": [seeks("s-a")], "within": 30_001}),
            "a recall waits 30001 milliseconds, and may wait 1 to 30000",
        ),
        (
            json!({"sessions": [seeks("s-a")], "within": 0}),
            "a recall waits 0 milliseconds, and may wait 1 to 30000",
        ),
    ];
    for (mut ask, why) in asks {
        ask["id"] = json!(2);
        ask["ask"] = json!("recall");
        client.ask(ask.clone()).await;
        assert_eq!(
            client.next().await["error"],
            json!({"code": "refused", "message": why}),
            "{ask} is refused"
        );
    }
    assert!(
        !dir.path().join("skiff").join("asked").exists(),
        "and the reader is handed none of them"
    );
    // The bounds themselves are let by, so the refusals above are of
    // what passes them.
    let most: Vec<Value> = (0..64).map(|nth| seeks(&format!("s-{nth}"))).collect();
    // A word's length is counted in characters, these of two bytes.
    let (wide, at_most) = ("\u{e9}".repeat(64), ["a", "b", "c", "d", "e", "f", "g"]);
    for sessions in [
        json!(most),
        json!([{"id": "s".repeat(96), "all": at_most, "any": [wide]}]),
    ] {
        let ask = json!({"id": 3, "ask": "recall", "sessions": sessions, "most": 1,
                         "within": 30_000});
        client.ask(ask.clone()).await;
        let answered = client.next().await;
        assert_eq!(
            answered["recalled"],
            json!([]),
            "{ask} is asked: {answered}"
        );
    }
}

#[tokio::test]
async fn a_session_its_reader_answers_out_of_shape_is_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let entry = |lines: Value, older: Value| json!({"lines": lines, "older": older});
    let who = json!({"entry": "e1", "nth": 1, "who": "nobody", "text": "tide"});
    let unnamed = json!({"entry": "", "nth": 1, "who": "model", "text": "tide"});
    let uncounted = json!({"entry": "e1", "nth": "first", "who": "model", "text": "tide"});
    let pathed = json!({"entry": "../e1", "nth": 1, "who": "model", "text": "tide"});
    let many: Vec<Value> = (0..3).map(|nth| line(nth, "tide")).collect();
    // Each out of shape in one way; the last two are in it, at its edge.
    let said = [
        ("s-who", entry(json!([who]), json!(0))),
        ("s-unnamed", entry(json!([unnamed]), json!(0))),
        ("s-uncounted", entry(json!([uncounted]), json!(0))),
        (
            "s-two-lines",
            entry(json!([line(1, "high\ntide")]), json!(0)),
        ),
        ("s-tabbed", entry(json!([line(1, "high\ttide")]), json!(0))),
        (
            "s-parted",
            entry(json!([line(1, "high\u{2028}tide")]), json!(0)),
        ),
        ("s-pathed", entry(json!([pathed]), json!(0))),
        (
            "s-long",
            entry(json!([line(1, &"t".repeat(401))]), json!(0)),
        ),
        ("s-many", entry(json!(many), json!(0))),
        ("s-no-lines", json!({"older": 0})),
        ("s-no-older", json!({"lines": [line(1, "tide")]})),
        ("s-older", entry(json!([line(1, "tide")]), json!("some"))),
        (
            "s-wide",
            entry(json!([line(1, &"t".repeat(400))]), json!(0)),
        ),
        (
            "s-two",
            entry(json!([line(1, "tide"), line(2, "tide")]), json!("more")),
        ),
    ];
    let recalled: Vec<Value> = said
        .iter()
        .map(|(id, entry)| {
            let mut entry = entry.clone();
            entry["id"] = json!(id);
            entry
        })
        .collect();
    // And one answered twice is read as it was first answered.
    let again = json!({"id": "s-two", "lines": [], "older": 9});
    let all = [recalled.clone(), vec![again]].concat();
    reader_saying(
        dir.path(),
        &json!({"recalled": all, "unread": []}).to_string(),
    );
    let (mut client, _node) = skiff(dir.path()).await;

    let sessions: Vec<Value> = said.iter().map(|(id, _)| seeks(id)).collect();
    let ask = json!({"id": 2, "ask": "recall", "sessions": sessions, "most": 2, "within": 30_000});
    client.ask(ask).await;
    let answered = client.next().await;
    assert_eq!(
        answered["recalled"],
        json!(recalled[12..]),
        "only the two in shape are recalled: {answered}"
    );
    let unread: Vec<&str> = said[..12].iter().map(|(id, _)| *id).collect();
    assert_eq!(
        answered["unread"],
        json!(unread),
        "and each other is unread"
    );
}

#[tokio::test]
async fn a_reader_that_fails_or_says_no_answer_leaves_its_sessions_unread() {
    // A session, a word, a line found and a reader's line that no
    // other line of the node's log could hold.
    let found = json!({"id": "s-unlogged", "lines": [line(1, "unlogged-found")], "older": 0});
    let good = json!({"recalled": [&found], "unread": []}).to_string();
    let sought = json!([{"id": "s-unlogged", "all": ["unlogged-word"], "any": []}]);
    // What each does once it has read its ask, and how the log says
    // it failed.
    let readers = [
        (
            format!("printf '%s\\n' '{good}'; exit 3"),
            "/bin/sh ended as exit status: 3",
        ),
        (
            "echo unlogged-line".to_owned(),
            "/bin/sh said a line that is no JSON",
        ),
        (
            "echo '[]'".to_owned(),
            "/bin/sh said a line in no answer's shape",
        ),
        ("true".to_owned(), "the reader said nothing"),
        (
            "printf '\\377\\n'".to_owned(),
            "the reader's answer is no text",
        ),
        // Letters of two bytes, so the most that is read of it ends
        // part way into one: its length is judged before its text.
        (
            "yes \u{e9} | tr -d '\\n' | head -c 9000000; echo".to_owned(),
            "the reader's answer ran past 8388608 bytes",
        ),
    ];
    let of_recalls = || -> Vec<String> {
        let said = crate::lines::said();
        (said.into_iter())
            .filter(|line| line.contains("a recall's reader"))
            .collect()
    };
    for (then, why) in &readers {
        let dir = tempfile::tempdir().expect("a temporary folder");
        reader(dir.path(), then);
        let (mut client, _node) = skiff(dir.path()).await;
        let answered = recalls(&mut client, sought.clone()).await;
        assert_eq!(
            (&answered["recalled"], &answered["unread"]),
            (&json!([]), &json!(["s-unlogged"])),
            "a reader that does {then:?} answers nothing: {answered}"
        );
        let said = format!("a recall's reader answered nothing: {why}");
        assert!(
            of_recalls().iter().any(|line| line.contains(&said)),
            "and the log says how it failed, {why:?}: {:?}",
            of_recalls()
        );
    }
    let said = of_recalls();
    assert_eq!(said.len(), readers.len(), "once for each: {said:?}");
    // The same answer from a reader that ends well is recalled, so the
    // first above is unread for how its reader ended. What it prints
    // past its one line changes nothing: two lines; more than a pipe
    // holds, which only a reader whose output is read on can print
    // and end well; and nothing, from a process it left holding its
    // output as it ended, which is not waited for.
    let past = [
        "",
        "; echo unlogged-line; echo '[]'",
        "; head -c 300000 /dev/zero | tr '\\0' a",
        "; sleep 600 & exit 0",
    ];
    for then in past {
        let dir = tempfile::tempdir().expect("a temporary folder");
        reader(dir.path(), &format!("printf '%s\\n' '{good}'{then}"));
        let (mut client, _node) = skiff(dir.path()).await;
        let answered = recalls(&mut client, sought.clone()).await;
        assert_eq!(
            answered["recalled"],
            json!([&found]),
            "a reader that then does {then:?} is recalled: {answered}"
        );
    }
    assert_eq!(of_recalls(), said, "and the log says nothing of those");
    let all = crate::lines::said();
    assert!(
        !all.iter().any(|line| line.contains("unlogged")),
        "and no line of the log, of one that failed or one recalled, holds a word asked, \
         the session named, a line found or what a reader said: {all:?}"
    );
}

#[tokio::test]
async fn a_reader_that_answers_before_it_reads_its_ask_is_recalled() {
    // Eight words of 64 characters of four bytes each, of 64 sessions.
    let words: Vec<String> = (0..8)
        .map(|nth| format!("{nth}{}", "\u{1f30a}".repeat(63)))
        .collect();
    let sessions: Vec<Value> = (0..64)
        .map(|nth| json!({"id": format!("s{nth}"), "all": words, "any": []}))
        .collect();
    assert!(
        json!(sessions).to_string().len() > 100_000,
        "the ask is past what a pipe holds"
    );
    // Each prints more than a pipe holds and only then reads its
    // ask, itself longer than a pipe holds: within its one line, and
    // past it. Neither end waits on the other only where the ask is
    // handed as the answer is read and what follows it is dropped.
    let within = r#"printf '%s' '{"recalled": [{"id": "s0", "lines": [], "older": 0}], "pad": "'
head -c 300000 /dev/zero | tr '\0' a
printf '%s\n' '"}'
cat > /dev/null"#;
    let past = r#"printf '%s\n' '{"recalled": [{"id": "s0", "lines": [], "older": 0}]}'
head -c 300000 /dev/zero | tr '\0' a
cat > /dev/null"#;
    for script in [within, past] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        reader_doing(dir.path(), script);
        let (mut client, _node) = skiff(dir.path()).await;
        let answered = recalls(&mut client, json!(sessions)).await;
        assert_eq!(
            answered["recalled"],
            json!([{"id": "s0", "lines": [], "older": 0}]),
            "{answered}"
        );
        let unread = answered["unread"].as_array().map(Vec::len);
        assert_eq!(
            unread,
            Some(63),
            "and the rest it said nothing of: {answered}"
        );
    }
    // One whose line is too long before it has read that ask is
    // said as that, and not waited on as one that said nothing.
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_doing(
        dir.path(),
        "head -c 9000000 /dev/zero | tr '\\0' a; echo; cat > /dev/null",
    );
    let (mut client, _node) = skiff(dir.path()).await;
    let answered = recalls(&mut client, json!(sessions)).await;
    assert_eq!(answered["recalled"], json!([]), "{answered}");
    let said = "a recall's reader answered nothing: the reader's answer ran past 8388608 bytes";
    assert!(
        (crate::lines::said().iter()).any(|line| line.contains(said)),
        "and the log says how it failed: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_reader_slower_than_its_ask_waits_is_ended_and_its_sessions_unread() {
    /// Asks a reader that does `says` once it has read its ask, and
    /// then stays, and holds the log to `how` it was slow.
    async fn stays(says: &str, how: &str) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let beside = dir.path().join("skiff");
        // It says which processes it is before it reads its ask, so
        // the test knows them however soon it is ended.
        let script = format!(
            "echo $$ > '{at}/pid'; sleep 600 & echo $! > '{at}/child'; cat > /dev/null; {says}wait",
            at = beside.display()
        );
        reader_doing(dir.path(), &script);
        let (mut client, _node) = skiff(dir.path()).await;

        // The most an ask may say, and as long as any wait here,
        // since this one must start and say which it is, and the
        // second answer, before its time is up. The node answers no
        // sooner, so the test waits that and then as long as for
        // any answer.
        let within = Duration::from_secs(30);
        let ask = json!({"id": 2, "ask": "recall", "sessions": [seeks("s-a")], "within": 30_000});
        client.ask(ask).await;
        let answered = tokio::time::timeout(within + PATIENCE, client.lines.next_line())
            .await
            .expect("the node answers once its reader's time is up")
            .expect("the node is read")
            .expect("the node answers");
        let answered: Value = serde_json::from_str(&answered).expect("an answer is JSON");
        assert_eq!(
            (&answered["recalled"], &answered["unread"]),
            (&json!([]), &json!(["s-a"])),
            "a reader that has {how} in time answers nothing: {answered}"
        );
        let said =
            format!("a recall's reader answered nothing: /bin/sh {how} within 30000 milliseconds");
        assert!(
            (crate::lines::said().iter()).any(|line| line.contains(&said)),
            "and the log says so: {:?}",
            crate::lines::said()
        );
        for kept in ["pid", "child"] {
            let ran: i32 = fs::read_to_string(beside.join(kept))
                .expect("the reader said which processes it is")
                .trim()
                .parse()
                .expect("a process");
            let ran = rustix::process::Pid::from_raw(ran).expect("a process's number");
            // Nothing tells the test when the node has ended it, so it
            // looks again every few milliseconds.
            tokio::time::timeout(PATIENCE, async {
                while rustix::process::test_kill_process(ran).is_ok() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .expect("the reader and what it started are ended, not left running");
        }
    }
    let good = r#"{"recalled": [{"id": "s-a", "lines": [], "older": 0}], "unread": []}"#;
    // One that says nothing, and one that answers and then stays:
    // each has started a process of its own that holds its output.
    // Asked at once, so the test waits one ask's time for both.
    let answers = format!("printf '%s\\n' '{good}'; ");
    tokio::join!(
        stays("", "said nothing"),
        stays(&answers, "answered and had not ended"),
    );
}

#[tokio::test]
async fn an_answer_past_a_mebibyte_of_text_is_cut_saying_more_and_the_rest_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Each line 400 characters of three bytes: 24,000 bytes a session,
    // so 43 sessions fit whole under 1,048,576 and 13 lines of the 44th.
    let text = "\u{20ac}".repeat(400);
    let lines: Vec<Value> = (0..20).map(|nth| line(nth, &text)).collect();
    let ids: Vec<String> = (10..74).map(|nth| format!("s-{nth}")).collect();
    let recalled: Vec<Value> = ids
        .iter()
        .map(|id| json!({"id": id, "lines": lines, "older": 0}))
        .collect();
    reader_saying(
        dir.path(),
        &json!({"recalled": recalled, "unread": []}).to_string(),
    );
    let (mut client, _node) = skiff(dir.path()).await;

    let sessions: Vec<Value> = ids.iter().map(|id| seeks(id)).collect();
    let answered = recalls(&mut client, json!(sessions)).await;
    let told = answered["recalled"].as_array().expect("what is recalled");
    assert_eq!(
        (told.len(), &told[42], &told[43]),
        (
            44,
            &recalled[42],
            &json!({"id": "s-53", "lines": lines[..13], "older": "more"})
        ),
        "43 sessions whole, then the lines of the next that fit, said to hold more"
    );
    assert_eq!(
        answered["unread"],
        json!(ids[44..]),
        "and each session after it is unread"
    );
}
