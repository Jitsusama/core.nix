//! A session a room tells this node of, living on a room it links
//! itself and this node doesn't: a row of the list a person reads, said
//! as the room told it, and nothing else. Nothing that judges holds it,
//! it stands for no session this node or a link of its own knows, and
//! its going notes no end.

use super::*;

/// A dial of a machine the test plays, reached as a worker is or as
/// one that is none: each dial hands the test the far half of its
/// pipe.
#[derive(Clone)]
struct PlayedDial {
    name: &'static str,
    worker: bool,
    dialled: mpsc::UnboundedSender<tokio::io::DuplexStream>,
}

impl Dial for PlayedDial {
    fn describe(&self) -> String {
        format!("a pipe to a {} the test plays", self.name)
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let (near, far) = tokio::io::duplex(1 << 16);
        let _ = self.dialled.send(far);
        std::future::ready(Ok(Connection {
            worker: self.worker,
            ..piped(near)
        }))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        words.to_vec()
    }

    fn machine(&self) -> Option<String> {
        Some(self.name.to_owned())
    }
}

/// A room the test plays: what it says to skiff, once it opens.
pub(super) struct PlayedMachine {
    name: &'static str,
    dials: mpsc::UnboundedReceiver<tokio::io::DuplexStream>,
    writing: Option<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
}

impl PlayedMachine {
    /// Opens its link as the room would, saying it links each of
    /// `links` itself: who it is, and that none of its own lives yet.
    pub(super) async fn opens(&mut self, links: &[&str]) {
        let far = tokio::time::timeout(PATIENCE, self.dials.recv())
            .await
            .expect("skiff dials the room")
            .expect("its pipe");
        let (reading, writing) = tokio::io::split(far);
        // Read to its end, so nothing skiff says waits on the test.
        tokio::spawn(async move {
            let mut said = BufReader::new(reading).lines();
            while let Ok(Some(_)) = said.next_line().await {}
        });
        self.writing = Some(writing);
        let realm = Realm {
            name: "work".to_owned(),
            machine: self.name.to_owned(),
        };
        let opens = [
            link::Frame::Hello(realm.hello()),
            link::Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
            self.links(links),
        ];
        self.says(&opens).await;
    }

    /// Its machine, saying it links each of `links` itself.
    pub(super) fn links(&self, links: &[&str]) -> link::Frame {
        let mut machine = facts::measure(self.name, &facts::Sources::nowhere());
        machine.state = Readiness::Ready;
        machine.links = links.iter().map(|&one| one.to_owned()).collect();
        link::Frame::Machine(Box::new(machine))
    }

    /// Says each of `frames` to skiff.
    pub(super) async fn says(&mut self, frames: &[link::Frame]) {
        let writing = self.writing.as_mut().expect("the room opened its link");
        says(writing, frames).await;
    }

    /// Says each of `frames` to skiff in one write, so no turn of
    /// skiff's falls between them: its link takes them off the pipe
    /// together, as it takes what a room said while it was busy.
    pub(super) async fn breathes(&mut self, frames: &[link::Frame]) {
        let writing = self.writing.as_mut().expect("the room opened its link");
        let mut breath = Vec::new();
        for frame in frames {
            serde_json::to_writer(&mut breath, frame).expect("a frame is written");
            breath.push(b'\n');
        }
        writing.write_all(&breath).await.expect("the room speaks");
    }

    /// Ends its link, as a room that stops does.
    pub(super) async fn stops(&mut self) {
        let mut writing = self.writing.take().expect("the room opened its link");
        writing.shutdown().await.expect("its end closes");
    }
}

/// Skiff's node, nobody's worker, dialling each of `machines` as a worker,
/// with each of `book` a worker in its book, and the rooms to play.
pub(super) fn home(
    dir: &Path,
    store: &Memory,
    machines: &[&'static str],
    book: &[&str],
) -> (Home, Vec<PlayedMachine>) {
    let machines: Vec<_> = machines.iter().map(|&name| (name, true)).collect();
    home_of(dir, store, &machines, book)
}

/// Skiff's node as [`home`] runs it, dialling each of `machines` as a
/// worker or as one that is none, as each says.
pub(super) fn home_of(
    dir: &Path,
    store: &Memory,
    machines: &[(&'static str, bool)],
    book: &[&str],
) -> (Home, Vec<PlayedMachine>) {
    home_given(dir, store, machines, book, |_| ())
}

/// Skiff's node as [`home_of`] runs it, what it is given changed by
/// `change` first.
pub(super) fn home_given(
    dir: &Path,
    store: &Memory,
    machines: &[(&'static str, bool)],
    book: &[&str],
    change: impl FnOnce(&mut Given),
) -> (Home, Vec<PlayedMachine>) {
    for worker in book {
        store.mark_worker(worker, true);
    }
    let socket = dir.join("skiff").join("work.sock");
    let (dials, played_machines): (Vec<_>, Vec<_>) = machines
        .iter()
        .map(|&(name, worker)| {
            let (dialled, dials) = mpsc::unbounded_channel();
            let machine = PlayedMachine {
                name,
                dials,
                writing: None,
            };
            let played = PlayedDial {
                name,
                worker,
                dialled,
            };
            (played, machine)
        })
        .unzip();
    let mut given = given_beside(&socket, None, None);
    change(&mut given);
    let node = node_given(store, "skiff", dials, &socket, given);
    let home = Home {
        _node: node,
        socket,
    };
    (home, played_machines)
}

/// Skiff's node as [`home`] runs it.
pub(super) struct Home {
    _node: Running,
    socket: PathBuf,
}

impl Home {
    /// Every session the node holds, as each client that judges asks.
    pub(super) async fn holds(&self) -> Vec<Session> {
        let socket = self.socket.clone();
        let asked = tokio::task::spawn_blocking(move || held_at(&socket));
        asked.await.expect("the client asks")
    }

    /// What the node answers `line`, a client's line written as its
    /// text, so a word a node from before it never took is refused
    /// here as that node refuses it.
    pub(super) async fn answers(&self, line: &'static str) -> Value {
        let socket = self.socket.clone();
        let asked = tokio::task::spawn_blocking(move || answered_at(&socket, line));
        asked.await.expect("the client asks")
    }

    /// Every session a list holds now ([`listed_at`]).
    pub(super) async fn lists(&self) -> Vec<Session> {
        let socket = self.socket.clone();
        let asked = tokio::task::spawn_blocking(move || listed_at(&socket));
        asked.await.expect("the list asks")
    }

    /// Session `id` once a list holds it.
    pub(super) async fn lists_one(&self, id: &'static str) -> Session {
        listed_one(self.socket.clone(), id).await
    }

    /// Returns once a list holds no session `id`.
    pub(super) async fn lists_no_more(&self, id: &'static str) {
        let socket = self.socket.clone();
        let gone = tokio::task::spawn_blocking(move || {
            while listed_at(&socket).iter().any(|one| one.id == id) {
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        tokio::time::timeout(PATIENCE, gone)
            .await
            .expect("the node lists it no more in time")
            .expect("the list asks");
    }
}

/// Session `id` once a list of the node at `socket` holds it.
async fn listed_one(socket: PathBuf, id: &'static str) -> Session {
    // Nothing tells a list when a row comes or goes, so it asks again
    // every few milliseconds until it has.
    let found = tokio::task::spawn_blocking(move || {
        loop {
            let all = listed_at(&socket);
            if let Some(one) = all.into_iter().find(|one| one.id == id) {
                return one;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    tokio::time::timeout(PATIENCE, found)
        .await
        .expect("the node lists it in time")
        .expect("the list asks")
}

/// Every session the node at `socket` holds.
fn held_at(socket: &Path) -> Vec<Session> {
    let mut client = Client::connect(socket).expect("the client connects");
    let Ok(Ok(Response::Sessions(all))) = client.ask(&Request::Sessions) else {
        panic!("the node says the sessions it holds");
    };
    all
}

/// What the node at `socket` answers `line`, a client's line.
fn answered_at(socket: &Path, line: &str) -> Value {
    use std::io::{BufRead, Write};
    let mut node = std::os::unix::net::UnixStream::connect(socket).expect("the client connects");
    node.write_all(format!("{line}\n").as_bytes())
        .expect("the client asks");
    let mut answer = String::new();
    io::BufReader::new(&node)
        .read_line(&mut answer)
        .expect("the node answers");
    serde_json::from_str(&answer).expect("its answer is a reply")
}

/// Every session a list holds of the node at `socket`: those the node
/// holds, then those it shows beside them, which it says only to the
/// word a list asks by, written here as a client's line.
fn listed_at(socket: &Path) -> Vec<Session> {
    use std::io::{BufRead, Write};
    let mut all = held_at(socket);
    let mut node = std::os::unix::net::UnixStream::connect(socket).expect("the list connects");
    node.write_all(b"\"Shown\"\n").expect("the list asks");
    let mut line = String::new();
    io::BufReader::new(&node)
        .read_line(&mut line)
        .expect("the node answers");
    let mut reply: Value = serde_json::from_str(&line).expect("its answer is a reply");
    let shown: Vec<Session> = serde_json::from_value(reply["Ok"]["Shown"].take())
        .unwrap_or_else(|error| panic!("the node says what it shows, not {line}: {error}"));
    all.extend(shown);
    all
}

/// A room's word of `session`, going by `address`, living on `on`,
/// another room: who it is and nothing else, as a stub says it.
pub(super) fn tells(session: &str, address: &str, on: &str) -> link::Frame {
    told(json!({
        "session": session, "addresses": [address], "groups": [],
        "relayedFrom": on, "state": "listening", "title": "Draws the lane",
    }))
}

/// A room's word of the session `body` names, with nothing beside it.
pub(super) fn told(body: Value) -> link::Frame {
    link::Frame::Presence {
        session: body["session"].as_str().expect("it names one").to_owned(),
        body,
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    }
}

/// A room's word of `session` of its own, going by `address`.
pub(super) fn runs(session: &str, address: &str) -> link::Frame {
    told(json!({
        "session": session, "addresses": [address], "groups": [], "busy": true,
        "state": "working", "at": jiff::Timestamp::now().to_string(),
    }))
}

/// Whether `sessions` lists `id` at all.
pub(super) fn names(sessions: &[Session], id: &str) -> bool {
    sessions.iter().any(|one| one.id == id)
}

/// The lines the log holds, past its first `before`, of tern's word
/// of `session`.
pub(super) fn said_of(before: usize, session: &str) -> Vec<String> {
    let of = format!("tern told of {session} ");
    (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains(&of))
        .collect()
}

// Joel on 8 December 2026: «we should not be relying on my laptop, it
// is heavily loaded». His node links every room itself, 73 of them, so
// that his lists hold every session; a room that links the room beside
// it can say who lives there instead, once the list alone reads that.
#[tokio::test]
async fn a_session_a_machine_tells_of_the_worker_machine_it_links_is_listed_and_kept_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    tern.says(&[tells("s-wren", "WRENAA", "wren")]).await;

    let one = skiff.lists_one("s-wren").await;
    assert_eq!(
        (&one.machine[..], &one.address[..], one.title.as_deref()),
        ("wren", "WRENAA", Some("Draws the lane")),
        "listed on the room it lives on, as tern tells it: {one:?}"
    );
    assert_eq!(
        (&one.presence["relayedFrom"], &one.presence["toldBy"]),
        (&json!("wren"), &json!("tern")),
        "and the row says whose word it is: {one:?}"
    );
    assert!(
        (store.presences().iter()).all(|presence| presence.session != "s-wren")
            && store.gone().iter().all(|gone| gone.session != "s-wren"),
        "the store, which each thing that judges reads, keeps nothing of it"
    );
    assert!(
        !names(&skiff.holds().await, "s-wren"),
        "nor is it among the sessions the node says it holds, which a carry, a count \
         and a balance read"
    );
}

#[tokio::test]
async fn one_this_node_holds_itself_is_listed_only_as_it_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let own = json!({"session": "s-own", "addresses": ["OWNADR"], "groups": [],
                     "busy": false, "state": "listening",
                     "at": jiff::Timestamp::now().to_string(),
                     "owner": {"pid": P7003, "startTicks": started_at(P7003)}});
    store.start_here("s-own", own, true);
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    // By its id, and by the address it goes by under another id.
    let said = [
        tells("s-own", "OTHER1", "wren"),
        tells("s-else", "OWNADR", "wren"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    let own: Vec<_> = all.iter().filter(|one| one.id == "s-own").collect();
    assert!(
        own.len() == 1 && own[0].machine == "skiff" && own[0].address == "OWNADR",
        "its own session is listed once, as it holds it: {own:?}"
    );
    assert!(
        !names(&all, "s-else"),
        "and no other is listed by the address its own goes by"
    );
}

#[tokio::test]
async fn one_a_link_tells_itself_is_listed_only_as_that_link_tells_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    tern.says(&[runs("s-tern", "TERNAA")]).await;
    skiff.lists_one("s-tern").await;

    let said = [
        tells("s-tern", "OTHER1", "wren"),
        tells("s-else", "TERNAA", "wren"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    let its: Vec<_> = all.iter().filter(|one| one.id == "s-tern").collect();
    assert!(
        its.len() == 1 && its[0].machine == "tern" && its[0].address == "TERNAA",
        "a session a link tells of its own machine is listed once, as told: {its:?}"
    );
    assert!(
        !names(&all, "s-else"),
        "and no other is listed by the address it goes by"
    );
}

#[tokio::test]
async fn one_on_a_machine_outside_this_nodes_book_is_listed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["osprey", "wren"]).await;

    let said = [
        tells("s-osprey", "OSPREY", "osprey"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    assert!(
        !names(&skiff.lists().await, "s-osprey"),
        "a room names no machine into the list that this node never made or let in"
    );
}

#[tokio::test]
async fn one_said_to_live_here_or_on_its_teller_is_listed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["skiff", "tern", "wren"]);
    let tern = &mut machines[0];
    tern.opens(&["skiff", "tern", "wren"]).await;

    let said = [
        tells("s-here", "HEREAA", "skiff"),
        tells("s-teller", "TELLER", "tern"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    assert!(
        !names(&all, "s-here") && !names(&all, "s-teller"),
        "a room tells so of neither this machine's sessions nor its own: {all:?}"
    );
}

#[tokio::test]
async fn one_on_a_machine_this_node_links_is_listed_only_by_that_machines_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let book = ["gull", "heron", "wren"];
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "gull", "heron"], &book);
    let [tern, gull, heron] = &mut machines[..] else {
        panic!("three rooms are played");
    };
    gull.opens(&[]).await;
    gull.says(&[runs("s-gull", "GULLAA")]).await;
    skiff.lists_one("s-gull").await;
    tern.opens(&["gull", "heron", "wren"]).await;

    // Heron has yet to open its link, so tern's word of it is listed.
    let said = [
        tells("s-gull-2", "GULLBB", "gull"),
        tells("s-heron-2", "HERONB", "heron"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;
    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    assert!(
        !names(&all, "s-gull-2") && names(&all, "s-heron-2"),
        "a room this node links says who lives on it, and no other room does: {all:?}"
    );

    heron.opens(&[]).await;
    heron.says(&[runs("s-heron", "HERONA")]).await;
    skiff.lists_one("s-heron").await;
    skiff.lists_no_more("s-heron-2").await;
    assert!(
        names(&skiff.lists().await, "s-wren"),
        "and what tern told of a room it links goes as that room's own link opens, \
         with nothing else"
    );
}

#[tokio::test]
async fn its_tellers_link_ending_takes_it_off_the_list_and_notes_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    tern.says(&[tells("s-wren", "WRENAA", "wren")]).await;
    skiff.lists_one("s-wren").await;

    tern.stops().await;

    skiff.lists_no_more("s-wren").await;
    assert!(
        (store.presences().iter()).all(|presence| presence.session != "s-wren")
            && store.gone().iter().all(|gone| gone.session != "s-wren"),
        "it leaves the list with its teller's link, and no end of it is kept"
    );
}

#[tokio::test]
async fn one_its_teller_ends_or_links_no_longer_leaves_the_list() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["gull", "wren"]);
    let tern = &mut machines[0];
    tern.opens(&["gull", "wren"]).await;
    let said = [
        tells("s-wren", "WRENAA", "wren"),
        tells("s-wren-2", "WRENBB", "wren"),
        tells("s-gull", "GULLAA", "gull"),
    ];
    tern.says(&said).await;
    skiff.lists_one("s-gull").await;

    let ended = link::Frame::Ended {
        session: "s-wren".to_owned(),
    };
    tern.says(&[ended]).await;
    skiff.lists_no_more("s-wren").await;
    assert!(
        names(&skiff.lists().await, "s-wren-2"),
        "one tern says ended leaves the list alone"
    );

    let links_gull_alone = tern.links(&["gull"]);
    tern.says(&[links_gull_alone]).await;
    skiff.lists_no_more("s-wren-2").await;
    assert!(
        names(&skiff.lists().await, "s-gull"),
        "and those of a room tern says it links no longer leave with that word"
    );
    assert!(
        store.gone().is_empty(),
        "no end is kept of either: {:?}",
        store.gone()
    );
}

#[tokio::test]
async fn one_on_a_machine_its_teller_never_said_it_links_is_listed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["gull", "wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    let said = [
        tells("s-gull", "GULLAA", "gull"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    assert!(
        !names(&skiff.lists().await, "s-gull"),
        "a room tells so only of a room it said it links itself"
    );
}

#[tokio::test]
async fn no_more_of_one_machine_than_a_link_is_told_are_listed_from_one_teller() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["gull", "wren"]);
    let tern = &mut machines[0];
    tern.opens(&["gull", "wren"]).await;

    let mut said: Vec<_> = (0..link::stubs::MOST_FROM + 6)
        .map(|nth| {
            tells(
                &format!("s-wren-{nth:03}"),
                &format!("WREN{nth:03}"),
                "wren",
            )
        })
        .collect();
    said.push(tells("s-gull", "GULLAA", "gull"));
    tern.says(&said).await;

    skiff.lists_one("s-gull").await;
    let all = skiff.lists().await;
    let of_wren = all.iter().filter(|one| one.machine == "wren").count();
    assert_eq!(
        of_wren,
        link::stubs::MOST_FROM,
        "a teller gone wrong fills no more of the list than a link is told of one room"
    );
}

// HBZALA on 8 December 2026 (its ddf157a5): what a room tells of
// another room's session is read by the list and by nothing that
// judges, a carry's arrival first among them.
#[tokio::test]
async fn a_carry_to_a_machine_isnt_judged_arrived_by_what_another_machine_tells() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (dialled, dials) = mpsc::unbounded_channel();
    let mut tern = PlayedMachine {
        name: "tern",
        dials,
        writing: None,
    };
    let dial = PlayedDial {
        name: "tern",
        worker: true,
        dialled,
    };
    let given = given_beside(&socket, None, None);
    let said = (&orchestrations(), &[][..]);
    let (_stop, _node, mut client) = harbour_dialling(
        &store,
        &socket,
        said,
        ("strict", STRICT),
        (given, vec![dial]),
    )
    .await;
    store
        .put_machine(&fenced("wren", &["remote"]))
        .expect("what wren said is kept");
    steward_claims(&socket).await;
    client
        .ask(json!({"id": 3, "ask": "watch", "kind": "carry"}))
        .await;
    assert_eq!(
        client.next().await["records"],
        json!([]),
        "none ordered yet"
    );
    asks_below(&socket, P7001);
    let order = Request::Steer {
        address: "harbor".to_owned(),
        steer: json!({"act": "ordered-carry", "to": "wren", "why": "it needs the camera"}),
        proven: false,
    };
    let ordered = ask(socket.clone(), order).await;
    assert!(ordered.is_ok(), "WCJQSG orders HARBOR's carry: {ordered:?}");
    client.next().await;
    let ended = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": false, "state": "listening",
                       "at": jiff::Timestamp::now().to_string(),
                       "quest": "QEST-20261115-HARBOR"});
    store.start_here("s-harbour", ended, false);
    let stands = |said: &Value| said["changed"][0]["state"].clone();
    assert_eq!(
        stands(&client.next().await),
        json!("carrying"),
        "its session ended here"
    );

    // Wren comes into this node's book only now: a carry is ordered to
    // no worker yet, and a room's word is taken of none outside it.
    store.mark_worker("wren", true);
    tern.opens(&["wren"]).await;
    let said = [
        tells("s-harbour", "HARBOR", "wren"),
        tells("s-arrived", "HARBOR", "wren"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    listed_one(socket.clone(), "s-wren").await;
    client
        .ask(json!({"id": 4, "ask": "watch", "kind": "carry"}))
        .await;
    let watched = client.next().await;
    assert_eq!(
        watched["records"][0]["state"],
        json!("carrying"),
        "tern's word that its session runs on wren is no arrival: {watched}"
    );
}
