//! The tests of what a node hands the link another machine dialled, on
//! the `Carry` connection that link opens ([`crate::link::carried`]),
//! by what the link said it carries as it connected.
//!
//! Long because each case stands up a node and connects the links it
//! hands to, an older and a newer one side by side, by helpers the
//! cases share.

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::*;

/// A node of the realm `work` on skiff, sharing and serving nothing.
pub(super) fn node(dir: &Path) -> Shared<Memory> {
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let node = (membership.hello(), dir.join("node"));
    Shared::of(
        Memory::default(),
        node,
        bare(dir.join("steer"), None),
        to_dial,
    )
    .0
}

/// Where the stand-in for a link's end apart from `shared`'s node is
/// kept: beside the node's socket.
fn ends_folder(shared: &Shared<Memory>) -> PathBuf {
    shared.node.with_file_name("links-ends")
}

/// Stands this process, in `procs`, a stand-in for `/proc`, as the
/// end of a link `machine` dialled: one sshd started, which nothing
/// marks a session's or a fence's, holding the claim on `machine`
/// that a node keeping its state in `state` reads, open and locked
/// whole, as a link's end holds it while it runs.
pub(in crate::node) fn stands_as_end(procs: &Path, state: &Path, machine: &str) {
    use std::os::unix::fs::MetadataExt;
    let claims = state.join("claims");
    fs::create_dir_all(&claims).expect("the claims' folder is made");
    let claim = claims.join(format!("{machine}.lock"));
    fs::write(&claim, "").expect("the claim's file is made");
    let pid = std::process::id();
    let process = procs.join(pid.to_string());
    for folder in ["fd", "fdinfo"] {
        fs::create_dir_all(process.join(folder)).expect("its folder is made");
    }
    let before = "S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0";
    fs::write(
        process.join("stat"),
        format!("{pid} (mycelium) {before} 4242 0 0\n"),
    )
    .expect("its stat is written");
    fs::write(
        process.join("status"),
        "Name:\tmycelium\nState:\tS (sleeping)\nPPid:\t1\n",
    )
    .expect("its status is written");
    fs::write(process.join("cgroup"), "0::/system.slice/sshd.service\n")
        .expect("its group is written");
    let numbered = fs::metadata(&claim).expect("the claim is read").ino();
    // Named by its machine, so the end of each link holds its own.
    let _ = std::os::unix::fs::symlink(&claim, process.join("fd").join(machine));
    fs::write(
        process.join("fdinfo").join(machine),
        format!(
            "pos:\t0\nflags:\t0100001\nmnt_id:\t29\nino:\t{numbered}\n\
             lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:{numbered} 0 EOF\n"
        ),
    )
    .expect("its lock is written");
}

/// Runs `asking` while this process stands in `procs` as the end of a
/// link `machine` dialled ([`stands_as_end`]), and sets back the
/// `stat`, `status` and `cgroup` that `procs` said of it before: for
/// a test whose one process is a session of its node's too, since a
/// node judges an end once, when it asks to carry.
pub(in crate::node) fn as_end_while<T>(
    procs: &Path,
    state: &Path,
    machine: &str,
    asking: impl FnOnce() -> T,
) -> T {
    let own = procs.join(std::process::id().to_string());
    let said = ["stat", "status", "cgroup"].map(|file| (file, fs::read(own.join(file)).ok()));
    stands_as_end(procs, state, machine);
    let answered = asking();
    for (file, before) in said {
        match before {
            Some(before) => fs::write(own.join(file), before).expect("it is set back"),
            None => fs::remove_file(own.join(file)).expect("it is taken away"),
        }
    }
    answered
}

/// `shared` as its node serves the end of its link with `machine`,
/// which that machine dialled: this process, told by a stand-in for
/// `/proc` of the end's own as one sshd started that holds the
/// machine's claim ([`stands_as_end`]), whatever `shared` itself reads
/// of this process, as a session's below a hold or nothing at all.
pub(in crate::node) fn ends_link(shared: &Shared<Memory>, machine: &str) -> Shared<Memory> {
    let (procs, state) = (
        ends_folder(shared).join("proc"),
        ends_folder(shared).join("state"),
    );
    stands_as_end(&procs, &state, machine);
    let mut keeps = shared.keeps().expect("where the node keeps its folders");
    keeps.state = state;
    let mut end = shared.clone();
    end.keeps = Arc::new(Ok(keeps));
    end.processes = Arc::new(match &*shared.processes {
        Processes::Unattended(_) => Processes::Folder(procs).unattended(),
        _ => Processes::Folder(procs),
    });
    end
}

/// What the node answers a process that asks to carry as `carry`
/// says, read as `shared` reads who asks.
pub(super) async fn asks_to_carry(shared: &Shared<Memory>, carry: &Value) -> Value {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, shared.clone()));
    let (reading, mut writing) = ours.into_split();
    let mut lines = BufReader::new(reading).lines();
    said(&mut writing, carry).await;
    heard(&mut lines).await
}

/// A link's end of a `Carry` connection to `shared`'s node, opened
/// saying `carry` by the end of the link with the machine it names,
/// once the node has said it carries.
pub(in crate::node) async fn carried(
    shared: &Shared<Memory>,
    carry: &Value,
) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
    let machine = carry["Carry"]["machine"].as_str().expect("its machine");
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, ends_link(shared, machine)));
    let (reading, mut writing) = ours.into_split();
    let mut lines = BufReader::new(reading).lines();
    said(&mut writing, carry).await;
    let first = heard(&mut lines).await;
    assert_eq!(first, json!({"Ok": "Carrying"}), "the node carries");
    (lines, writing)
}

/// Writes `line` to the node, as the link does.
pub(in crate::node) async fn said(writing: &mut OwnedWriteHalf, line: &Value) {
    let line = format!("{line}\n");
    writing
        .write_all(line.as_bytes())
        .await
        .expect("the link says it");
}

/// The next line the node hands the link.
pub(in crate::node) async fn heard(lines: &mut Lines<BufReader<OwnedReadHalf>>) -> Value {
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("the node says it in time")
        .expect("the connection holds")
        .expect("a line");
    serde_json::from_str(&line).expect("a line of JSON")
}

/// The line the link hears while `asking` waits on it, failing where
/// `asking` is answered with the link handed nothing.
pub(in crate::node) async fn handed<T: std::fmt::Debug>(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asking: &mut (impl Future<Output = T> + Unpin),
) -> Value {
    tokio::select! {
        biased;
        handed = heard(lines) => handed,
        answered = asking => panic!("the link was handed nothing: {answered:?}"),
    }
}

// Hyphae step 2 (BRIF-20261201-KW38WA), 5 December 2026: a link process
// older than a quest's ask can't read one, and the line ended its
// connection and with it every ask and lend the link carried. A link
// runs apart from its node and is older after each update, so one
// session asking for quests kept a machine's starts and lends failing
// (our council 000025; KP0L6A 3548e318).
#[tokio::test]
async fn a_link_that_doesnt_say_it_carries_a_quests_ask_is_handed_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let quest = "QEST-20261124-SKIFF1";
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, mut writing) = carried(&shared, &older).await;
    // A steer the link carries waits on its answer meanwhile.
    let steer = Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let mut steering = std::pin::pin!(shared.asks.steer("tern", steer.clone()));
    let steered = handed(&mut lines, &mut steering).await;
    assert_eq!(steered["ask"], json!(0), "the steer is handed: {steered}");
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.hypha("tern", quest, None, "5e551011") => refused,
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry a quest's ask".to_owned()),
        "the node answers the ask itself, and writes the link nothing"
    );
    // The connection stands, and the steer that waited is answered.
    said(
        &mut writing,
        &json!({"ask": 0, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, steering).await,
        Ok(Ok(Response::Carrying)),
        "an ask that waited on the link still hears its answer"
    );
    // A take is refused as each kind this link is too old for is.
    let take = crate::take::Take {
        kind: crate::take::Kind::Harness,
        path: PathBuf::from("/nix/store/harness"),
        onward: crate::take::Onward::No,
        named: false,
    };
    assert_eq!(
        shared.asks.take("tern", take).await,
        Ok(Err("tern's link here is too old to carry a take".to_owned())),
        "what this link can't read is still refused here"
    );
    // An asker that went leaves its ask on the link: the next line the
    // link hears is that steer, so nothing of the quest or the take
    // was written.
    let mut left = Box::pin(shared.asks.steer("tern", steer.clone()));
    let unheard = handed(&mut lines, &mut left).await;
    assert_eq!(
        (&unheard["ask"], unheard["asked"]["Steer"].is_object()),
        (&json!(1), true),
        "the next line handed is the next steer: {unheard}"
    );
    drop(left);
    // Its answer, crossing once it went, is dropped, and so is an
    // answer said a second time: the next ask is handed under the next
    // number and hears its own.
    said(&mut writing, &json!({"ask": 1, "reply": {"Err": "late"}})).await;
    said(&mut writing, &json!({"ask": 0, "reply": {"Err": "twice"}})).await;
    let mut again = std::pin::pin!(shared.asks.steer("tern", steer));
    let next = handed(&mut lines, &mut again).await;
    assert_eq!(next["ask"], json!(2), "the next ask is handed: {next}");
    said(
        &mut writing,
        &json!({"ask": 2, "reply": {"Ok": "Carrying"}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, again).await,
        Ok(Ok(Response::Carrying)),
        "and a late answer ends nothing on the link"
    );
    // A link that says it carries one is handed it, as it was asked;
    // a word this node doesn't know, as a link newer than it would say,
    // is passed over.
    let newer = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "later": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.hypha(
        "tern",
        quest,
        Some("README.md"),
        "5e551011"
    ));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": quest, "document": "README.md", "by": "5e551011",
        }}}),
        "a link that says it carries a quest's ask is handed it"
    );
}

// KP0L6A's 6b75f718, 6 December 2026: what a room's node asks the
// machine that made it of a source goes over a link that machine
// dialled, which is the room's image's build and may be older than the
// ask. The node reads the link's own word for it as it connects.
#[tokio::test]
async fn what_a_room_senses_is_handed_only_to_a_link_that_says_it_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let units = vec!["threads/harbour/rooms/1".to_owned()];
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.senses("tern", "threads", units.clone(), 7, BTreeMap::new()) => refused,
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry what a room senses".to_owned()),
        "the node answers the ask itself"
    );
    // The next line tern's link hears is the steer handed after, under
    // the first number: nothing of the ask was written, and the
    // connection stands.
    let steer = Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let mut steering = std::pin::pin!(shared.asks.steer("tern", steer));
    let next = handed(&mut lines, &mut steering).await;
    assert_eq!(
        (&next["ask"], next["asked"]["Steer"].is_object()),
        (&json!(0), true),
        "the link was written nothing of what a room senses: {next}"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking =
        std::pin::pin!(
            shared
                .asks
                .senses("wren", "threads", units, 7, BTreeMap::new())
        );
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": {"Senses": {
            "source": "threads", "units": ["threads/harbour/rooms/1"], "after": 7,
        }}}),
        "a link that says it carries what a room senses is handed it"
    );
}

// KP0L6A 14210c57, Toward (1), 6 December 2026: of two rooms one
// dials the other, and a take went only where this machine dialled, so
// a build a room proved never reached the room that dialled it. A take
// the node asks of a machine that dialled this one crosses that
// machine's link, which runs apart from the node and may be older than
// a carried take. The node reads the link's own word for it as it
// connects.
#[tokio::test]
async fn a_take_is_handed_only_to_a_link_that_says_it_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let take = crate::take::Take {
        kind: crate::take::Kind::Mycelium,
        path: PathBuf::from("/nix/store/abc-mycelium"),
        onward: crate::take::Onward::No,
        named: false,
    };
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.take("tern", take.clone()) => refused,
    };
    assert_eq!(
        refused,
        Ok(Err("tern's link here is too old to carry a take".to_owned())),
        "the node answers the take itself"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "takes": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.take("wren", take));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        next,
        json!({"ask": 0, "asked": {"Take": {
            "kind": "mycelium", "path": "/nix/store/abc-mycelium",
        }}}),
        "a link that says it carries a take is handed it: {next}"
    );
    // The words a link answers a take in, as they cross: a link is a
    // process apart and may be another build.
    let taken = json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium", "ended": "took"});
    said(
        &mut writing,
        &json!({"ask": 0, "reply": {"Ok": {"Taken": taken}}}),
    )
    .await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(Ok(Ok(Response::Taken(taken)))),
        "what wren's link answers is the take's answer"
    );
}

// HBZALA's read of the take a room asks by name (603a6b60), 7
// December 2026: a room's node lets a take by that names a machine
// beside it, and the end of its link is what holds one to a room
// beside it. A link that runs apart from its node may be a build
// from before that hold, which would send the take on to whatever
// its far end is. So a take the node says it let by for its name
// alone (`named`) is handed only to a link that says `beside` as it
// connects, and is handed it with that word.
#[tokio::test]
async fn a_take_that_names_its_machine_is_handed_only_to_a_link_that_says_it_holds_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let worded = |rooms: [&str; 2], named: bool| -> crate::take::Take {
        let mut take = json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium", "to": rooms});
        if named {
            take["named"] = json!(true);
        }
        serde_json::from_value(take).expect("a take reads")
    };
    let naming = |rooms: [&str; 2]| worded(rooms, true);
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "takes": true, "stood": true, "stays": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link from before the hold was handed {handed}"),
        refused = shared.asks.take("tern", naming(["tern", "wren"])) => refused,
    };
    assert_eq!(
        refused,
        Ok(Err(
            "tern's link here is too old to carry a build asked of it by name".to_owned()
        )),
        "the node answers the take itself"
    );
    // A take the node says nothing of is no ask by name, whatever
    // rooms it names, and the link is handed it as it always was.
    let mut asking = std::pin::pin!(shared.asks.take("tern", worded(["tern", "wren"], false)));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        next,
        json!({"ask": 0, "asked": {"Take": {
            "kind": "mycelium", "path": "/nix/store/abc-mycelium", "to": ["tern", "wren"],
        }}}),
        "a take the node judged plain is handed on: {next}"
    );
    // Another machine's link says it holds one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "takes": true, "stood": true, "stays": true, "beside": true, "braked": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.take("wren", naming(["tern", "wren"])));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        next,
        json!({"ask": 0, "asked": {"Take": {
            "kind": "mycelium", "path": "/nix/store/abc-mycelium", "to": ["tern", "wren"],
            "named": true,
        }}}),
        "a link that says it holds a take by name is handed it, said so: {next}"
    );
}

// Councils 000186 (F1) and 000188 (F1, F9, F15, F19), 7 December
// 2026: a link that holds a take by name to a room beside it
// (`beside`) may still be from before its end asked one only of an
// end that says it holds it. The node hands a take by name only to
// a link that says `braked` as it connects, and answers one for any
// other itself.
#[tokio::test]
async fn a_take_by_name_is_handed_only_to_a_link_whose_end_asks_one_that_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let by_name = || -> crate::take::Take {
        let take = json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium",
            "to": ["tern", "wren"], "named": true});
        serde_json::from_value(take).expect("a take reads")
    };
    let says = |machine: &str, braked: bool| {
        let mut carry = json!({"Carry": {
            "machine": machine, "reopens": true, "hyphae": true, "senses": true, "runs": true,
            "takes": true, "stood": true, "stays": true, "beside": true,
        }});
        if braked {
            carry["Carry"]["braked"] = json!(true);
        }
        carry
    };
    let (mut lines, _writing) = carried(&shared, &says("tern", false)).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link from before the word was handed {handed}"),
        refused = shared.asks.take("tern", by_name()) => refused,
    };
    assert_eq!(
        refused,
        Ok(Err(
            "tern's link here is too old to be handed a build asked of it by name: its end \
             would ask one of a room that doesn't say it holds it. It runs the build this \
             machine's way in started it as when tern dialled, and is renewed as tern dials \
             again once that way in starts a newer build"
                .to_owned()
        )),
        "the node answers the take itself"
    );
    let (mut lines, _writing) = carried(&shared, &says("wren", true)).await;
    let mut asking = std::pin::pin!(shared.asks.take("wren", by_name()));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        next,
        json!({"ask": 0, "asked": {"Take": {
            "kind": "mycelium", "path": "/nix/store/abc-mycelium", "to": ["tern", "wren"],
            "named": true,
        }}}),
        "a link that says its end asks one that holds it is handed it: {next}"
    );
}

// KP0L6A's a74e5f48, 5 December 2026: a run the node asks of a machine
// that dialled this one crosses that machine's link, which runs apart
// from the node and may be older than a carried run. The node reads
// the link's own word for it as it connects.
#[tokio::test]
async fn a_run_is_handed_only_to_a_link_that_says_it_carries_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let run: Run = serde_json::from_value(json!({"work": {}, "command": ["true"]})).expect("a run");
    let older = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true,
    }});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = shared.asks.run("tern", run.clone()) => refused.map(drop),
    };
    assert_eq!(
        refused,
        Err("tern's link here is too old to carry a run".to_owned()),
        "the node answers the run itself"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let mut asking = std::pin::pin!(shared.asks.run("wren", run));
    let next = handed(&mut lines, &mut asking).await;
    assert_eq!(
        (&next["ask"], &next["asked"]["Run"]["command"]),
        (&json!(0), &json!(["true"])),
        "a link that says it carries a run is handed it: {next}"
    );
    // The words a link and its node say of a run, as they cross: a
    // link is a process apart and may be another build, so each is
    // held here as it is written.
    let running = json!({"ask": 0, "reply": {"Ok": {"Running": {"machine": "wren"}}}});
    said(&mut writing, &running).await;
    let mut ran = asking.await.expect("wren's link says it runs");
    said(&mut writing, &json!({"ask": 0, "ran": {"Out": "b25l"}})).await;
    assert_eq!(
        heard(&mut lines).await,
        json!({"took": 0}),
        "the node says a piece went on to the run's asker"
    );
    assert_eq!(ran.recv().await, Some(Ran::Out("b25l".to_owned())));
    drop(ran);
    assert_eq!(
        heard(&mut lines).await,
        json!({"unrun": 0}),
        "and lets the run go once that asker hangs up"
    );
}

/// A link's own way of saying it carries all a node asks of tern.
fn carry_tern() -> Value {
    json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }})
}

// KP0L6A ac2c7c8d, the security desk's row and J181AW's findings
// af255d90 and ce86d78e, 6 December 2026: the node took a `Carry`
// from any process that could open its socket. Whoever carries a
// machine's asks is handed every ask the node makes of it, a start,
// a steer, a run, a lend, a quest's ask, and answers each as that
// machine; and it took the place of the link that reached the
// machine before, which was asked nothing again until it ended. So
// a `Carry` is taken only from the end of this node's link with the
// machine, by what the kernel says of the process that connected:
// one that may speak as a link's end and holds the machine's claim.
// One refused takes no link's place.
#[tokio::test]
async fn a_carry_is_taken_only_from_the_end_of_the_nodes_link_with_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let quest = "QEST-20261124-SKIFF1";
    let mut kept = shared.asks.quests_asked_of("tern");
    let unproved = |answer: &Value, why: &str| {
        let said = answer["Err"].as_str().unwrap_or_default();
        said.starts_with(
            "the process that asked to carry this node's asks of tern isn't proved the end \
             of its link with it: ",
        ) && said.contains(why)
            && said.ends_with(", so it carries none")
    };

    // A process the kernel's folder, as this node reads it, holds
    // nothing of.
    let answer = asks_to_carry(&shared, &carry_tern()).await;
    assert!(
        unproved(&answer, "when it started couldn't be read"),
        "one nothing is read of: {answer}"
    );
    // The end of the link with wren holds wren's claim, and none on
    // tern, though tern's is there to be held.
    let wrens = ends_link(&shared, "wren");
    let claims = ends_folder(&shared).join("state").join("claims");
    fs::write(claims.join("tern.lock"), "").expect("tern's claim is made");
    for _ in 0..2 {
        let answer = asks_to_carry(&wrens, &carry_tern()).await;
        assert!(
            unproved(&answer, "it holds no claim on that machine"),
            "with another machine's claim: {answer}"
        );
    }
    // Whoever asks may ask as often as it likes and names the machine
    // it likes, so the log says the first refused in an hour and no
    // other, whichever machine each names.
    for named in ["gull", "osprey"] {
        let answer = asks_to_carry(&shared, &json!({"Carry": {"machine": named}})).await;
        assert!(answer["Err"].is_string(), "one naming {named}: {answer}");
    }
    let said: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("asked to carry this node's asks of "))
        .collect();
    assert!(
        said.len() == 1
            && said[0].contains("asks of tern isn't proved")
            && said[0].ends_with("; said once an hour, however many are refused"),
        "the log says so once: {said:?}"
    );

    // The link that reached tern before is the one asked still.
    let mut asking = std::pin::pin!(shared.asks.hypha("tern", quest, None, "5e551011"));
    let (asked, answer) = tokio::select! {
        biased;
        handed = kept.recv() => handed.expect("the link the node keeps stands"),
        read = &mut asking => panic!("the link that reached tern was asked nothing: {read:?}"),
    };
    assert_eq!(asked, quest, "it is asked what the node asks of tern");
    drop(answer);
    let _ = asking.await;

    // The end that holds tern's claim carries, and is handed what the
    // node asks of tern from then on.
    let (mut lines, _writing) = carried(&shared, &carry_tern()).await;
    let mut asking = std::pin::pin!(shared.asks.hypha("tern", quest, None, "5e551011"));
    let asked = handed(&mut lines, &mut asking).await;
    assert_eq!(
        asked["asked"]["Hypha"]["quest"],
        json!(quest),
        "the end of tern's link is handed the ask: {asked}"
    );
}

// Council 000037, 6 December 2026: where the kernel's own folder
// tells no process, as on a Mac, no claim can be read of one, and the
// one thing that keeps a process out there had no test. Where a
// person works a `Carry` is taken there from the node's own process
// or one judged the person's, and from no other; where none works it
// is taken from any, as before, since no dialled end is the person's
// there.
#[tokio::test]
async fn where_no_folder_tells_a_process_a_carry_is_the_persons_or_the_nodes_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = node(dir.path());
    shared.processes = Arc::new(Processes::Listed("/".into()));
    // The kernel names no process at the other end, so nothing judges
    // it the person's.
    shared.client = None;
    let refused = (shared.carries_for("gull").await).expect_err("it carries nothing");
    assert!(
        refused.contains(
            "the kernel's own folder tells no process here, and it isn't judged the person's"
        ) && refused.contains("asks of gull isn't proved"),
        "one not judged the person's: {refused}"
    );
    // Nor is one the kernel names and nothing lists, for being named.
    // What judges a listed process the person's is the system's own
    // listing, which no test stands in for, so an end that an ssh
    // login runs is not asked here.
    shared.client = Some(crate::stand_in::pid(1));
    let refused = (shared.carries_for("gull").await).expect_err("it carries nothing");
    assert!(
        refused.contains("it isn't judged the person's"),
        "one named that nothing lists: {refused}"
    );
    let answer = asks_to_carry(&shared, &json!({"Carry": {"machine": "gull"}})).await;
    assert_eq!(
        answer,
        json!({"Ok": "Carrying"}),
        "the node's own process, as this one is, with no claim held"
    );
    shared.processes = Arc::new(Processes::Listed("/".into()).unattended());
    assert_eq!(
        shared.carries_for("gull").await,
        Ok(()),
        "any, where no person works and no folder tells one"
    );
}

/// Any session writes its own presence, and may name any process as
/// the one that owns it: one naming what started the end of tern's
/// link costs that end no `Carry` (council 000037: counted, it cost
/// a machine every link another machine dialled). It names the end's
/// forebear and not the end, which is this node's own process here:
/// a claim on that marks no asker, counted or not (council 000038).
/// Checked beside the test below, since an end carried before a
/// `Carry` was judged too.
async fn a_sessions_claim_on_a_links_end_costs_it_no_carry(terns: &Shared<Memory>) {
    let procs = ends_folder(terns).join("proc");
    let above = crate::stand_in::pid(1);
    let status =
        |name: &str, parent: i32| format!("Name:\t{name}\nState:\tS (sleeping)\nPPid:\t{parent}\n");
    let forebear = procs.join(above.to_string());
    fs::create_dir_all(&forebear).expect("the forebear's folder is made");
    fs::write(forebear.join("status"), status("sshd", 1)).expect("its status is written");
    fs::write(forebear.join("cgroup"), "0::/system.slice/sshd.service\n")
        .expect("its group is written");
    let own = procs.join(std::process::id().to_string());
    fs::write(own.join("status"), status("mycelium", above)).expect("the end's is written");
    terns.store.start_here(
        "s-forged",
        json!({"session": "s-forged", "addresses": ["FORGED"], "groups": [],
               "busy": false, "state": "listening",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": above, "startTicks": 4242}}),
        true,
    );
    let answer = asks_to_carry(terns, &carry_tern()).await;
    assert_eq!(
        answer,
        json!({"Ok": "Carrying"}),
        "the end of tern's link, though a presence claims it"
    );
}

// What is no mesh name, or longer than one gets, is said in no
// refusal, nor in the line the log says of the first; the longest a
// mesh name gets is said.
#[tokio::test]
async fn a_refused_carry_names_no_machine_that_is_no_mesh_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let refused =
        |answer: &Value, why: &str| (answer["Err"].as_str()).is_some_and(|said| said.contains(why));
    for unnamed in ["../tern".to_owned(), "t".repeat(65)] {
        let answer = asks_to_carry(&shared, &json!({"Carry": {"machine": unnamed}})).await;
        assert!(
            refused(&answer, "asks of a machine by no mesh name isn't proved")
                && !refused(&answer, &unnamed),
            "one that names no machine of the mesh: {answer}"
        );
    }
    let said: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("asked to carry"))
        .collect();
    assert!(
        said.len() == 1 && said[0].contains("asks of a machine by no mesh name isn't proved"),
        "nor does the log name it: {said:?}"
    );
    let longest = "t".repeat(64);
    let answer = asks_to_carry(&shared, &json!({"Carry": {"machine": longest}})).await;
    assert!(
        refused(&answer, &format!("asks of {longest} isn't proved")),
        "one as long as a mesh name gets is named: {answer}"
    );
}

// The same ruling: the claim alone proves nothing. Any process of
// the node's account may open a machine's claim, and take one no
// link holds, so a `Carry` is refused a process a fence marks though
// it holds the claim, and one that opened the claim and holds no
// lock on it, as any may while a link holds it.
#[tokio::test]
async fn a_carry_is_refused_to_a_fenced_process_and_to_a_claim_opened_and_not_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let refused =
        |answer: &Value, why: &str| (answer["Err"].as_str()).is_some_and(|said| said.contains(why));
    // A machine no person works on is held to the same, where the
    // kernel's folder tells its processes, as a room's does.
    let mut unattended = shared.clone();
    unattended.processes = Arc::new(Processes::Folder("/nowhere/proc".into()).unattended());
    let answer = asks_to_carry(&unattended, &carry_tern()).await;
    assert!(
        refused(&answer, "when it started couldn't be read"),
        "one nothing is read of, where no person works: {answer}"
    );
    let terns = ends_link(&shared, "tern");
    a_sessions_claim_on_a_links_end_costs_it_no_carry(&terns).await;
    // A node that couldn't say its folders reads no claim, and says
    // that and not that the end holds none.
    let mut unsaid = terns.clone();
    unsaid.keeps = Arc::new(Err("its folders weren't said".to_owned()));
    let answer = asks_to_carry(&unsaid, &carry_tern()).await;
    assert!(
        refused(&answer, "this node couldn't say where it keeps its state")
            && !refused(&answer, "it holds no claim"),
        "where the node can't say its state: {answer}"
    );
    let own = (ends_folder(&shared).join("proc")).join(std::process::id().to_string());
    let status = fs::read_to_string(own.join("status")).expect("its status");
    fs::write(own.join("status"), format!("{status}NoNewPrivs:\t1\n")).expect("it is barred");
    let answer = asks_to_carry(&terns, &carry_tern()).await;
    assert!(
        refused(&answer, "it is barred from gaining privileges"),
        "one a fence barred, the claim held: {answer}"
    );
    fs::write(own.join("status"), status).expect("it is barred no longer");

    for open in fs::read_dir(own.join("fdinfo")).expect("what it holds open") {
        let open = open.expect("one it holds open").path();
        fs::write(open, "pos:\t0\nflags:\t0100001\n").expect("its lock is let go");
    }
    let answer = asks_to_carry(&terns, &carry_tern()).await;
    assert!(
        refused(&answer, "it holds no claim on that machine"),
        "with the claim open and unlocked: {answer}"
    );
}

// The claim a `Carry` is judged by is the one a link takes: what the
// kernel says this process holds, read in the place of a stand-in,
// proves the end of tern's link only while the store's own claim on
// tern is held, taken as a link takes it (the council's 000036 F33).
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_carry_is_taken_while_the_claim_is_held_as_a_link_takes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let terns = ends_link(&shared, "tern");
    let beside = ends_folder(&shared);
    let pid = std::process::id().to_string();
    let (own, kernel) = (
        beside.join("proc").join(&pid),
        Path::new("/proc").join(&pid),
    );
    for folder in ["fd", "fdinfo"] {
        fs::remove_dir_all(own.join(folder)).expect("the stand-in's is taken away");
        std::os::unix::fs::symlink(kernel.join(folder), own.join(folder))
            .expect("the kernel's is set in its place");
    }
    let claims = beside.join("state").join("claims");
    let kept = store::folders::Folders::open(&beside.join("mesh"), &claims)
        .expect("a store whose claims are the node's");
    let unheld = |answer: &Value| {
        (answer["Err"].as_str()).is_some_and(|why| why.contains("it holds no claim on that"))
    };

    let answer = asks_to_carry(&terns, &carry_tern()).await;
    assert!(unheld(&answer), "with no claim taken: {answer}");
    let claim = (kept.claim("tern").expect("the claim is asked for")).expect("no link holds it");
    let answer = asks_to_carry(&terns, &carry_tern()).await;
    assert_eq!(answer, json!({"Ok": "Carrying"}), "with the claim held");
    drop(claim);
    let answer = asks_to_carry(&terns, &carry_tern()).await;
    assert!(unheld(&answer), "with the claim let go: {answer}");
}
