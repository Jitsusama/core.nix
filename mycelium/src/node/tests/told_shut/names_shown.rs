//! What a node says to a machine it reaches of the sessions a
//! viewer's program told it are shown: asked on the node's socket
//! with `shows`, named over the link to the machine each runs on.
//!
//! Skiff's node dials a tern the test plays. The ask and the frame
//! are spelt here as they cross, so these cases name nothing that
//! came with them.

use super::*;

/// Tern as the test plays it, dialled by skiff's node: what skiff
/// says there, and tern's way to say.
struct Tern {
    _node: Running,
    socket: PathBuf,
    lines: tokio::io::Lines<BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>>,
    writing: tokio::io::WriteHalf<tokio::io::DuplexStream>,
}

/// What an end of this build says of itself as tern, as JSON.
fn terns_hello() -> Value {
    let realm = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    serde_json::to_value(realm.hello()).expect("a hello is JSON")
}

impl Tern {
    /// Skiff's node on a socket under `dir`, once it has dialled
    /// tern: tern has said nothing yet.
    async fn dialled_under(dir: &Path) -> Self {
        let socket = dir.join("skiff").join("work.sock");
        let (dialled, mut dials) = mpsc::unbounded_channel();
        let dials_tern = vec![Played(dialled)];
        let node = node_sharing(&Memory::default(), "skiff", dials_tern, None, &socket, None);
        let far = tokio::time::timeout(PATIENCE, dials.recv()).await;
        let far = far.expect("skiff dials tern").expect("its pipe");
        let (reading, writing) = tokio::io::split(far);
        Self {
            _node: node,
            socket,
            lines: BufReader::new(reading).lines(),
            writing,
        }
    }

    /// Skiff's node as [`Self::dialled_under`] runs it, once tern
    /// has opened its link as an end of this build does and said
    /// that `s-harbour` runs there.
    async fn linked_under(dir: &Path) -> Self {
        let mut tern = Self::dialled_under(dir).await;
        tern.opens(terns_hello()).await;
        tern.runs("s-harbour", "HARBOR").await;
        tern
    }

    /// Says `said`, a frame as its JSON, to skiff.
    async fn says(&mut self, said: Value) {
        let mut line = said.to_string();
        line.push('\n');
        let wrote = self.writing.write_all(line.as_bytes()).await;
        wrote.expect("tern speaks");
    }

    /// Opens tern's link with `hello`: who it is, that it holds no
    /// message and no session yet, and its machine.
    async fn opens(&mut self, hello: Value) {
        let mut machine = facts::measure("tern", &facts::Sources::nowhere());
        machine.state = Readiness::Ready;
        self.says(json!({"Hello": hello})).await;
        self.says(json!({"Have": {"messages": [], "living": []}}))
            .await;
        self.says(json!({"Machine": machine})).await;
    }

    /// Says that `session`, going by `address`, runs on tern, and
    /// returns once skiff's node lists it.
    async fn runs(&mut self, session: &'static str, address: &str) {
        let runs = serde_json::to_value(runs_on_tern(session, address));
        self.says(runs.expect("a frame is JSON")).await;
        listed(self.socket.clone(), session).await;
    }

    /// A program on skiff that has said hello to its node.
    async fn program(&self) -> Speaking {
        Speaking::greeted(&self.socket).await
    }

    /// The sessions skiff next names to tern as shown.
    async fn named(&mut self) -> Value {
        let named = async {
            loop {
                let line = self.lines.next_line().await.expect("skiff is read");
                let line = line.expect("skiff says before its link ends");
                let frame: Value = serde_json::from_str(&line).expect("a frame");
                if let Some(sessions) = frame.pointer("/Watched/sessions") {
                    break sessions.clone();
                }
            }
        };
        let named = tokio::time::timeout(PATIENCE, named).await;
        named.expect("skiff names what is shown in time")
    }

    /// What skiff says to tern next, of a naming of the sessions
    /// shown and the steer `program` asks now for HARBOR: the steer,
    /// where nothing was named ahead of it.
    async fn said_by_a_steer(&mut self, program: &mut Speaking) -> Value {
        let steer = json!({"text": "how goes it?", "from": "joel"});
        program
            .ask(json!({"id": 8, "ask": "steer", "address": "HARBOR", "steer": steer}))
            .await;
        let next = async {
            loop {
                let line = self.lines.next_line().await.expect("skiff is read");
                let line = line.expect("skiff says before its link ends");
                let frame: Value = serde_json::from_str(&line).expect("a frame");
                if frame.get("Watched").is_some() || frame.get("Steer").is_some() {
                    break frame;
                }
            }
        };
        let next = tokio::time::timeout(PATIENCE, next).await;
        next.expect("skiff asks tern the steer in time")
    }
}

/// What skiff's node answers `program` saying it shows `keys`, as
/// its ask 7.
async fn shows(program: &mut Speaking, keys: Value) -> Value {
    program
        .ask(json!({"id": 7, "ask": "shows", "keys": keys}))
        .await;
    program.next().await
}

// A laptop's node is told hundreds of sessions' presences anew in
// half a minute, each a file it writes, most of them sessions no
// window shows. A machine paces a session nobody is shown by ten
// minutes once it knows what is shown, and nothing tells it. So a
// viewer's program says it here, and the node names each to the
// machine that runs it.
#[tokio::test]
async fn a_session_a_viewers_program_shows_is_named_to_the_machine_it_runs_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::linked_under(dir.path()).await;
    let mut program = tern.program().await;
    let keys = json!([
        "session:s-harbour",
        "session:s-nowhere",
        "session:s-harbour",
        "quest:QEST-1",
        4
    ]);
    let answered = shows(&mut program, keys).await;
    assert_eq!(
        (&answered["id"], &answered["shows"]),
        (&json!(7), &json!(2)),
        "the sessions it named are taken, once each, and nothing else it said: {answered}"
    );
    assert_eq!(
        tern.named().await,
        json!(["s-harbour"]),
        "tern is named the one that runs there, and none it doesn't run"
    );
}

#[tokio::test]
async fn a_program_that_shows_none_has_each_machine_told_none_is_shown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::linked_under(dir.path()).await;
    let mut program = tern.program().await;
    let answered = shows(&mut program, json!([])).await;
    assert_eq!(
        answered["shows"],
        json!(0),
        "an empty set is taken as one: {answered}"
    );
    assert_eq!(
        tern.named().await,
        json!([]),
        "so tern knows skiff's viewers say what they show, and show none of its sessions"
    );
}

#[tokio::test]
async fn a_link_that_comes_up_is_said_what_is_shown_and_each_session_as_it_is_heard() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::dialled_under(dir.path()).await;
    let mut program = tern.program().await;
    let answered = shows(&mut program, json!(["session:s-harbour"])).await;
    assert_eq!(
        answered["shows"],
        json!(1),
        "a session no machine has said yet is taken: {answered}"
    );
    tern.opens(terns_hello()).await;
    assert_eq!(
        tern.named().await,
        json!([]),
        "as its link comes up tern is said the set, an empty one too"
    );
    tern.runs("s-harbour", "HARBOR").await;
    assert_eq!(
        tern.named().await,
        json!(["s-harbour"]),
        "and the session shown is named once tern says it runs there"
    );
}

#[tokio::test]
async fn what_a_program_showed_is_named_no_more_once_its_connection_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::linked_under(dir.path()).await;
    tern.runs("s-quay", "QUAY01").await;
    let (mut first, mut second) = (tern.program().await, tern.program().await);
    let answered = shows(&mut first, json!(["session:s-harbour"])).await;
    assert_eq!(
        answered["shows"],
        json!(1),
        "the first's is taken: {answered}"
    );
    assert_eq!(tern.named().await, json!(["s-harbour"]), "the first's");
    let answered = shows(&mut second, json!(["session:s-quay"])).await;
    assert_eq!(
        answered["shows"],
        json!(1),
        "the second's is taken: {answered}"
    );
    assert_eq!(
        tern.named().await,
        json!(["s-harbour", "s-quay"]),
        "what two programs show is named together"
    );
    drop(first);
    assert_eq!(
        tern.named().await,
        json!(["s-quay"]),
        "a program that hung up shows nothing, and the other's stands"
    );
}

#[tokio::test]
async fn more_keys_than_a_node_takes_are_refused_whole_and_what_was_shown_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::linked_under(dir.path()).await;
    let mut program = tern.program().await;
    let answered = shows(&mut program, json!(["session:s-harbour"])).await;
    assert_eq!(answered["shows"], json!(1), "one is taken: {answered}");
    assert_eq!(tern.named().await, json!(["s-harbour"]), "and named");
    // Counted as said: only one of them names a session.
    let mut many = vec![json!("quest:QEST-1"); 256];
    many.push(json!("session:s-other"));
    let refused = shows(&mut program, Value::Array(many)).await;
    let message = refused["error"]["message"].as_str().unwrap_or_default();
    assert_eq!(
        (
            refused["error"]["code"].as_str(),
            message.starts_with("skiff")
        ),
        (Some("refused"), true),
        "257 keys are refused, the machine named first: {refused}"
    );
    assert!(
        message.len() < 240 && message.contains("names 257") && message.contains("takes 256"),
        "in a line a row can hold, with how many it said and how many are taken: {message}"
    );
    assert!(
        message.ends_with("; say 256 or fewer."),
        "which ends on what its sayer does next: {message}"
    );
    tern.runs("s-quay", "QUAY01").await;
    let answered = shows(&mut program, json!(["session:s-harbour", "session:s-quay"])).await;
    assert_eq!(
        answered["shows"],
        json!(2),
        "as many as 256 are taken: {answered}"
    );
    assert_eq!(
        tern.named().await,
        json!(["s-harbour", "s-quay"]),
        "the next set named is the next one taken: the refused one took nothing back"
    );
}

// A machine says more sessions than it runs: one it passes on for
// another machine, and one whose own word names another. Naming
// either to it would have it pace a session it doesn't tell, so
// only a session it says as its own is named to it.
#[tokio::test]
async fn a_session_a_machine_only_passes_on_is_not_named_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::dialled_under(dir.path()).await;
    tern.opens(terns_hello()).await;
    let passed_on = |session: &str, field: &str| {
        let presence = json!({
            "session": session, "addresses": [], "groups": [], "busy": true,
            "state": "working", "at": jiff::Timestamp::now().to_string(), field: "wren",
        });
        let frame = link::Frame::presence(session.to_owned(), presence);
        serde_json::to_value(frame).expect("a frame is JSON")
    };
    tern.says(passed_on("s-relayed", "relayedFrom")).await;
    tern.says(passed_on("s-wrens", "machine")).await;
    tern.runs("s-harbour", "HARBOR").await;
    let mut program = tern.program().await;
    let keys = json!(["session:s-relayed", "session:s-wrens", "session:s-harbour"]);
    let answered = shows(&mut program, keys).await;
    assert_eq!(answered["shows"], json!(3), "each is taken: {answered}");
    assert_eq!(
        tern.named().await,
        json!(["s-harbour"]),
        "tern is named the one it says as its own, and neither it only passed on"
    );
}

// An end from before this says no number in its hello, and takes a
// frame naming more than eight as one to drop whole with a line in
// its log. It is said nothing, so it goes on as it did.
#[tokio::test]
async fn a_machine_whose_hello_says_no_number_is_named_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::dialled_under(dir.path()).await;
    let mut hello = terns_hello();
    assert_eq!(
        hello["watched_most"],
        json!(64),
        "an end of this build says how many names it takes: {hello}"
    );
    hello
        .as_object_mut()
        .expect("a hello's fields")
        .remove("watched_most");
    tern.opens(hello).await;
    tern.runs("s-harbour", "HARBOR").await;
    asks_as_the_person(&tern.socket);
    let mut program = tern.program().await;
    let answered = shows(&mut program, json!(["session:s-harbour"])).await;
    assert_eq!(answered["shows"], json!(1), "the node takes it: {answered}");
    let next = tern.said_by_a_steer(&mut program).await;
    assert!(
        next.get("Steer").is_some(),
        "tern is asked the steer and was named no session before it: {next}"
    );
}

// A frame has the machine that hears it judge anew every session it
// tells, so one is said only where the names differ from those said
// last: a second window onto the same session moves nothing.
#[tokio::test]
async fn a_second_program_showing_what_is_named_has_nothing_said_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut tern = Tern::linked_under(dir.path()).await;
    asks_as_the_person(&tern.socket);
    let (mut first, mut second) = (tern.program().await, tern.program().await);
    let answered = shows(&mut first, json!(["session:s-harbour"])).await;
    assert_eq!(
        answered["shows"],
        json!(1),
        "the first's is taken: {answered}"
    );
    assert_eq!(tern.named().await, json!(["s-harbour"]), "and named");
    let keys = json!(["session:s-harbour", "session:s-nowhere"]);
    let answered = shows(&mut second, keys).await;
    assert_eq!(
        answered["shows"],
        json!(2),
        "the second's is taken: {answered}"
    );
    let next = tern.said_by_a_steer(&mut second).await;
    assert!(
        next.get("Steer").is_some(),
        "tern is asked the steer and was named nothing again before it: {next}"
    );
}
