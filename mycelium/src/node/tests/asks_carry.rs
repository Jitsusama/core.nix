//! A carry of an agents' machine's session to a machine beside that a
//! program on this machine, the one that made both machines or one
//! the session's machine names as its emptier, asks of its
//! node with a reason, over the daemon's interface: asked of the machine
//! the session runs on in one frame that names the unit that asks and never
//! says the person's mark; only between machines made for agents; one carry
//! of a quest at a time, and sixteen quests' between a pair of machines. A
//! quest's turn goes where the session carried says it refused its carry,
//! and the log says each ask a turn refuses.

use super::*;

mod emptiers;
mod failed_there;
mod leaves;
mod not_shown;
mod stands;
mod together;

const QUEST: &str = "QEST-20261115-HARBOR";

/// The unit the asking program runs in.
const UNIT: &str = "mover.service";

/// Why it asks.
const WHY: &str = "wren has more room";

/// Tells the stand-in for /proc beside `socket` that the client, this
/// process, runs in the agents' unit [`UNIT`].
fn asks_as_a_unit(socket: &Path) {
    let client = procs_of(socket).join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder is made");
    fs::write(client.join("status"), "Name:\tmycelium\nPPid:\t1\n").expect("its status is written");
    let group = format!("0::/user.slice/user-1000.slice/user@1000.service/jobs.slice/{UNIT}\n");
    fs::write(client.join("cgroup"), group).expect("its group is written");
}

/// Names `rooms`, a line each, as the machines made for agents.
fn machines_for_agents(socket: &Path, machines: &str) {
    fs::write(socket.with_file_name(made::AGENTS), machines).expect("named");
}

/// The ask `id` of a carry of HARBOR's quest to `to` for `why`.
fn carry(id: u64, to: &str, why: &str) -> Value {
    json!({"id": id, "ask": "carry", "quest": QUEST, "to": to, "why": why})
}

/// Skiff's node linked to a tern the test plays, where HARBOR's
/// session runs, its client in an agents' unit, and `rooms` named as
/// the machines made for agents.
async fn skiff_asked_by_a_unit(dir: &Path, machines: &str) -> (PathBuf, PlayedTern) {
    let socket = dir.join("skiff").join("work.sock");
    let tern = PlayedTern::linked_to(&Memory::default(), &socket).await;
    asks_as_a_unit(&socket);
    machines_for_agents(&socket, machines);
    (socket, tern)
}

/// What `answered` says it was refused with, nothing where it wasn't.
fn message(answered: &Value) -> &str {
    answered["error"]["message"].as_str().unwrap_or_default()
}

/// The machine's answer that its node told the session and carries it on.
fn handed() -> Response {
    Response::Carried(json!({
        "step": "handed", "state": "done", "machine": "wren",
        "sessions": [], "handed": ["HARBOR"],
    }))
}

// The owner's order of 9 December 2026: a program on the machine that
// made the rooms asks a room's seat carried to the room beside, with
// nothing of the person's hand. Until this, home's node took a carry
// from the person's own login alone, and its end of a link said no
// word a room would take from a program.
#[tokio::test]
async fn a_program_at_home_asks_a_machine_to_carry_its_session_beside_and_says_who_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    tern.client.ask(carry(2, "wren", WHY)).await;
    let frame = tern.asked().await;
    let link::Frame::Carry { ask, .. } = &frame else {
        panic!("skiff asks tern to carry it: {frame:?}");
    };
    let said = serde_json::to_value(&frame).expect("a frame is written");
    assert_eq!(
        said["Carry"],
        json!({"ask": ask, "quest": QUEST, "to": "wren",
               "asked": {"unit": UNIT, "why": WHY}}),
        "one frame, naming the unit and its reason, the person's mark unsaid"
    );
    let answered = tern.answers(*ask, Ok(handed())).await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "and the program is answered what the room's node answered: {answered}"
    );
}

// A program's word moves a session only between machines made for agents,
// and never to the machine it asks on, whatever the file of agents'
// machines names. Anything else is refused as an agent's carry always was,
// word for word.
#[tokio::test]
async fn a_programs_carry_is_asked_only_between_machines_made_for_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nskiff\n").await;
    let persons = "this asks from mover.service, an agent's, so it can't carry a hypha: only \
                   the person's own login does";
    for (id, to) in [(2, "wren"), (3, "skiff")] {
        tern.client.ask(carry(id, to, WHY)).await;
        let answered = tern.client.next().await;
        assert_eq!(
            message(&answered),
            persons,
            "{to} is no room a program's carry goes to, so it is an agent's: {answered}"
        );
    }
    machines_for_agents(&socket, "wren\n");
    tern.client.ask(carry(4, "wren", WHY)).await;
    let answered = tern.client.next().await;
    assert_eq!(
        message(&answered),
        persons,
        "nor is one from a machine that is none: {answered}"
    );
    // The same ask, both machines named, is asked of tern.
    machines_for_agents(&socket, "tern\nwren\n");
    tern.client.ask(carry(5, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "between two rooms made for agents it is asked: {frame:?}"
    );
}

// The owner's ruling of 10 December 2026: home gives no machine a
// quest at a program's asking. What a session writes of a quest on a
// room given it only to read doesn't come home, so a carry there is
// asked of no room until the quest is given there to write.
#[tokio::test]
async fn a_programs_carry_is_asked_only_to_a_machine_given_the_quest_to_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shares, store) = harbour_shared_with_a_machine(dir.path(), "wren");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::sharing(&store, &socket, Some(shares.clone())).await;
    asks_as_a_unit(&socket);
    machines_for_agents(&socket, "tern\nwren\n");
    let ungiven = format!("{QUEST} isn't given to wren to write on skiff");
    let gives = format!(
        "a person gives the seat first, with `mycelium share {QUEST} --to wren --wait --seat`"
    );
    tern.client.ask(carry(2, "wren", WHY)).await;
    let answered = tern.client.next().await;
    assert!(
        message(&answered).contains(&ungiven),
        "wren was given nothing of it, and a program's ask gives nothing: {answered}"
    );
    assert!(
        message(&answered).ends_with(&gives),
        "and it ends by whose the gift is and the call, as the command takes it: {answered}"
    );
    shares.give("wren", QUEST).expect("given to read");
    tern.client.ask(carry(3, "wren", WHY)).await;
    let answered = tern.client.next().await;
    assert!(
        message(&answered).contains(&ungiven),
        "nor is a room that only reads it carried to: {answered}"
    );
    shares.give_a_session("wren", QUEST).expect("given a seat");
    tern.client.ask(carry(4, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "given a seat by a hand, its carry is asked: {frame:?}"
    );
}

// A reason is owed, and held here to what the machine would hold it to, so
// a program learns at once, of its own node, that it said none.
#[tokio::test]
async fn a_programs_carry_with_no_reason_that_holds_is_asked_of_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    let long = "x".repeat(1100);
    for (id, why) in [(2, " "), (3, long.as_str()), (4, "a line\nand another")] {
        tern.client.ask(carry(id, "wren", why)).await;
        let answered = tern.client.next().await;
        assert!(
            message(&answered).contains("so nothing was asked"),
            "a reason of {} bytes is no carry's: {answered}",
            why.len()
        );
    }
    // One that holds is asked.
    tern.client.ask(carry(5, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "and a reason that holds is asked of tern: {frame:?}"
    );
}

// Nothing here asks a carry again by itself, and a quest is carried
// between a pair of machines one session at a time: a second ask of
// it while the first is out is refused in words that say which quest
// holds the turn, and a refusal by the machine asked lets the turn go
// at once.
#[tokio::test]
async fn a_quest_is_carried_one_session_at_a_time_and_a_refusal_lets_its_turn_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    tern.client.ask(carry(2, "wren", WHY)).await;
    let link::Frame::Carry { ask, .. } = tern.asked().await else {
        panic!("skiff asks tern to carry it");
    };
    tern.client.ask(carry(3, "wren", WHY)).await;
    let second = tern.client.next().await;
    assert!(
        second["id"] == json!(3)
            && message(&second).contains(&format!("{QUEST} holds the turn of tern and wren")),
        "a second ask of the quest is refused while the first is out: {second}"
    );
    let (_, _, beside) = BESIDE[0];
    tern_says(&mut tern, &socket, BESIDE[0], &Value::Null).await;
    tern.client.ask(carry_of(4, beside)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(&frame, link::Frame::Carry { quest, .. } if quest == beside),
        "another quest's carry is asked beside it: {frame:?}"
    );
    let first = tern.answers(ask, Err("tern said no".to_owned())).await;
    assert!(
        first["id"] == json!(2) && message(&first).contains("tern said no"),
        "the room's refusal is the program's answer: {first}"
    );
    tern.client.ask(carry(5, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(&frame, link::Frame::Carry { quest, .. } if quest == QUEST),
        "and the turn went with it, so the next is asked: {frame:?}"
    );
}

// A quest a session says is held to no shape as its node keeps it,
// and a program's carry names a quest by that word. The call that
// gives a session is one to paste, so it is said only of a quest's id: a
// word that is none is said back in quotes, a backtick in it as its code
// point, with no call and with who is told of it.
#[tokio::test]
async fn a_programs_carry_of_a_word_that_is_no_quests_id_is_refused_with_no_call() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shares, store) = harbour_shared_with_a_machine(dir.path(), "wren");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::sharing(&store, &socket, Some(shares)).await;
    let odd = "$(mycelium `holds` self end)";
    let presence = json!({
        "session": "s-odd", "addresses": ["ODD001"], "groups": [], "busy": true,
        "state": "working", "at": jiff::Timestamp::now().to_string(), "quest": odd,
    });
    let says_it = link::Frame::presence("s-odd", presence);
    says(&mut tern.writing, &[says_it]).await;
    listed(socket.clone(), "s-odd").await;
    asks_as_a_unit(&socket);
    machines_for_agents(&socket, "tern\nwren\n");
    let asks = json!({"id": 2, "ask": "carry", "quest": odd, "to": "wren", "why": WHY});
    tern.client.ask(asks).await;
    let answered = tern.client.next().await;
    let said = "\"$(mycelium \\u{60}holds\\u{60} self end)\"";
    let told = format!(
        "{said} is no hypha's id, so no room is given it to write and its carry is asked of \
         no room. No program's ask carries a seat whose sessions say such a word as their \
         hypha: a session that meets this tells its orchestrator, as a finding, that a \
         session in reach says {said} as its hypha"
    );
    assert_eq!(
        message(&answered),
        told,
        "a word that is no quest's id is said back in quotes, with no call to paste"
    );
}

// An agents' machine whose name no quest is given by can be given no
// session, so the call that gives one is said of no such machine: the
// refusal says who is told, the machine's name said back in quotes, with no
// call.
#[tokio::test]
async fn a_programs_carry_to_a_machine_no_quest_is_given_by_is_refused_with_no_call() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shares, store) = harbour_shared_with_a_machine(dir.path(), "wren");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::sharing(&store, &socket, Some(shares)).await;
    asks_as_a_unit(&socket);
    machines_for_agents(&socket, "tern\nwren_2\n");
    tern.client.ask(carry(2, "wren_2", WHY)).await;
    let answered = tern.client.next().await;
    let told = format!(
        "{QUEST} isn't given to \"wren_2\" to write on skiff, whole or as a seat, so what a \
         session wrote of it on \"wren_2\" wouldn't come here, and its carry is asked of no \
         room: a session that meets this tells its orchestrator, as a finding, that \
         \"wren_2\", a room here, can be given no hypha by its name"
    );
    assert_eq!(message(&answered), told, "who is told, and of what");
    assert!(!told.contains('`'), "with no call to paste: {told}");
}

/// Has the program ask, as its ask `id`, HARBOR's carry to wren, and
/// tern answer that its node told the session and carries it on: the
/// turn of tern and wren is held from then.
async fn handed_to_wren(tern: &mut PlayedTern, id: u64) {
    tern.client.ask(carry(id, "wren", WHY)).await;
    let link::Frame::Carry { ask, .. } = tern.asked().await else {
        panic!("skiff asks tern to carry it");
    };
    let answered = tern.answers(ask, Ok(handed())).await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "the carry is handed to tern's node: {answered}"
    );
}

/// What the program's ask `id` of HARBOR's carry to wren is refused
/// with, nothing where it isn't refused. Where skiff first asks tern
/// how the session stands there, tern answers that it runs.
async fn refused_with(tern: &mut PlayedTern, id: u64) -> String {
    let answered = match failed_there::first_of(tern, id).await {
        failed_there::Came::Answered(answered) => answered,
        failed_there::Came::Asked(ask, _) => {
            let runs = failed_there::stands_there(&json!({"is": "runs"}));
            tern.answers(ask, runs).await
        }
    };
    message(&answered).to_owned()
}

/// What a session says of its own carry to `to`, standing as `state`
/// says since `since`, when it was ordered too.
fn its_carry(to: &str, since: &str, state: &str) -> Value {
    json!({"to": to, "at": since, "state": state, "since": since, "why": "its turn is its own"})
}

/// Has tern say that its session `id`, going by `address` in `quest`,
/// says `carry` of its own carry in a presence written now, and waits
/// until skiff's node lists that presence.
async fn tern_says(
    tern: &mut PlayedTern,
    socket: &Path,
    (id, address, quest): (&'static str, &str, &str),
    carry: &Value,
) {
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({
        "session": id, "addresses": [address], "groups": [], "busy": true,
        "state": "working", "at": at, "quest": quest, "carry": carry,
    });
    says(&mut tern.writing, &[link::Frame::presence(id, presence)]).await;
    let (socket, carry) = (socket.to_owned(), carry.clone());
    let listed = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&socket).expect("the client connects");
        // Nothing tells a client when the link has carried a presence,
        // so it asks again every few milliseconds until it has, and
        // gives up where the case's own wait for it does.
        let until = std::time::Instant::now() + PATIENCE;
        loop {
            assert!(
                std::time::Instant::now() < until,
                "the node lists what {id} says of its carry inside {PATIENCE:?}"
            );
            let Ok(Ok(Response::Sessions(all))) = client.ask(&Request::Sessions) else {
                panic!("the node lists its sessions");
            };
            let said = |one: &Session| {
                one.id == id && one.presence["at"] == at.as_str() && one.presence["carry"] == carry
            };
            if all.iter().any(said) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    tokio::time::timeout(PATIENCE, listed)
        .await
        .expect("the node lists what the session says in time")
        .expect("the client asks");
}

/// HARBOR's session on tern, as [`tern_says`] names one.
const HARBOUR: (&str, &str, &str) = ("s-harbour", "HARBOR", QUEST);

// A session that refuses its own carry never leaves its machine, so
// it is seen neither where it would go nor again where it left: its
// own word that it refused lets the pair's turn go, and the log says
// which session's word did.
#[tokio::test]
async fn a_session_that_says_it_refused_its_carry_lets_the_turn_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let held = refused_with(&mut tern, 3).await;
    assert!(
        held.contains(" holds the turn of "),
        "a carry handed on holds the pair's turn: {held}"
    );
    let refused = its_carry("wren", "2026-12-15T12:50:27.482Z", "refused");
    tern_says(&mut tern, &socket, HARBOUR, &refused).await;
    tern.client.ask(carry(4, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "the turn went with the session's refusal, so the next is asked: {frame:?}"
    );
    assert_eq!(
        crate::lines::said_holding(" held goes: "),
        [format!(
            "the turn of tern and wren that {QUEST}'s carry held goes: HARBOR says it \
             refused its carry to wren"
        )],
        "and the log says whose word let it go, once"
    );
}

// A session says what it last said of a carry until another is
// ordered, so a refusal it said before the turn was taken is of an
// earlier carry: said again since the same time, it lets no turn
// go, whatever else of it moved. One it says since another time is
// of the carry asked for the turn.
#[tokio::test]
async fn a_refusal_said_before_the_turn_was_taken_lets_no_turn_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    let earlier = its_carry("wren", "2026-12-15T11:02:09.117Z", "refused");
    tern_says(&mut tern, &socket, HARBOUR, &earlier).await;
    handed_to_wren(&mut tern, 2).await;
    let mut again = earlier.clone();
    again["at"] = json!("2026-12-15T12:41:55.006Z");
    again["why"] = json!("its turn is its own, said by another process");
    tern_says(&mut tern, &socket, HARBOUR, &again).await;
    let held = refused_with(&mut tern, 3).await;
    assert!(
        held.contains(" holds the turn of "),
        "the refusal it said before the turn lets none go: {held}"
    );
    let anew = its_carry("wren", "2026-12-15T12:50:27.482Z", "refused");
    tern_says(&mut tern, &socket, HARBOUR, &anew).await;
    tern.client.ask(carry(4, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "a refusal since another time is the turn's own, so the next is asked: {frame:?}"
    );
}

// Only a refusal of a carry to the machine the turn's carry goes to
// says that carry moved nothing: a refusal of one to another
// machine, and a carry to that machine that waits or is under way,
// let no turn go. Nor does a refusal that says no time it was said
// since, or says a number for one, which can't be told from one
// before the turn.
#[tokio::test]
async fn what_a_session_says_of_another_carry_or_of_one_not_refused_lets_no_turn_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let at = "2026-12-15T12:50:27.482Z";
    let (mut null, mut unsaid, mut counted) = (
        its_carry("wren", at, "refused"),
        its_carry("wren", at, "refused"),
        its_carry("wren", at, "refused"),
    );
    null["since"].take();
    counted["since"] = json!(1_797_339_027);
    unsaid
        .as_object_mut()
        .expect("what it says of its carry is an object")
        .remove("since");
    let said = [
        (3, its_carry("osprey", at, "refused")),
        (4, its_carry("wren", at, "waiting")),
        (5, its_carry("wren", at, "carrying")),
        (6, null),
        (7, unsaid),
        (8, counted),
    ];
    for (id, word) in said {
        tern_says(&mut tern, &socket, HARBOUR, &word).await;
        let held = refused_with(&mut tern, id).await;
        assert!(
            held.contains(" holds the turn of "),
            "a session saying {word} of its carry lets no turn go: {held}"
        );
    }
}

// The turn is one quest's carry's, so only a session of that quest
// says anything of it: another quest's session on the same machine
// that refuses a carry to the same machine lets no turn go.
#[tokio::test]
async fn a_refusal_by_a_session_of_another_quest_lets_no_turn_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let refused = its_carry("wren", "2026-12-15T12:50:27.482Z", "refused");
    let beacon = ("s-beacon", "BEACON", "QEST-20261115-BEACON");
    tern_says(&mut tern, &socket, beacon, &refused).await;
    let held = refused_with(&mut tern, 3).await;
    assert!(
        held.contains(" holds the turn of "),
        "another quest's session says nothing of this carry: {held}"
    );
}

/// Four sessions more on tern, a quest each, as [`tern_says`] names
/// one.
const BESIDE: [(&str, &str, &str); 16] = [
    ("s-beacon", "BEACON", "QEST-20261115-BEACON"),
    ("s-cutter", "CUTTER", "QEST-20261115-CUTTER"),
    ("s-dinghy", "DINGHY", "QEST-20261115-DINGHY"),
    ("s-eddies", "EDDIES", "QEST-20261115-EDDIES"),
    ("s-fender", "FENDER", "QEST-20261115-FENDER"),
    ("s-galley", "GALLEY", "QEST-20261115-GALLEY"),
    ("s-hawser", "HAWSER", "QEST-20261115-HAWSER"),
    ("s-inlets", "INLETS", "QEST-20261115-INLETS"),
    ("s-jetsam", "JETSAM", "QEST-20261115-JETSAM"),
    ("s-kedges", "KEDGES", "QEST-20261115-KEDGES"),
    ("s-launch", "LAUNCH", "QEST-20261115-LAUNCH"),
    ("s-mizzen", "MIZZEN", "QEST-20261115-MIZZEN"),
    ("s-narrow", "NARROW", "QEST-20261115-NARROW"),
    ("s-oakums", "OAKUMS", "QEST-20261115-OAKUMS"),
    ("s-pilots", "PILOTS", "QEST-20261115-PILOTS"),
    ("s-quoins", "QUOINS", "QEST-20261115-QUOINS"),
];

/// The ask `id` of a carry of `quest` to wren for [`WHY`].
fn carry_of(id: u64, quest: &str) -> Value {
    json!({"id": id, "ask": "carry", "quest": quest, "to": "wren", "why": WHY})
}

/// Has the program ask, as its ask `id`, the carry of `quest` to
/// wren, which skiff asks of tern, and tern answer that its node
/// carries it on: a turn of tern and wren is that quest's from then.
async fn carried_on(tern: &mut PlayedTern, id: u64, quest: &str) {
    tern.client.ask(carry_of(id, quest)).await;
    let frame = tern.asked().await;
    let link::Frame::Carry {
        ask, quest: asked, ..
    } = &frame
    else {
        panic!("skiff asks tern to carry {quest}: {frame:?}");
    };
    assert_eq!(asked, quest, "the carry asked of tern is that quest's");
    let answered = tern.answers(*ask, Ok(handed())).await;
    assert!(
        answered["id"] == json!(id) && answered.get("carried").is_some(),
        "the carry of {quest} is handed to tern's node: {answered}"
    );
}

// A turn is one quest's carry's, and a pair of machines holds sixteen
// at once, so a carry that waits out its session's turn keeps no
// other quest's from being asked and a machine is emptied as many
// carries at a time as its asker chooses. A quest whose carry is out
// is refused its own second; a seventeenth quest is refused in words
// that name the oldest of the sixteen, and is asked once any of them
// lets its turn go.
#[tokio::test]
async fn a_pair_of_machines_carries_sixteen_quests_sessions_at_once_and_refuses_one_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    for one in BESIDE {
        tern_says(&mut tern, &socket, one, &Value::Null).await;
    }
    handed_to_wren(&mut tern, 2).await;
    for (id, (_, _, quest)) in (3..).zip(&BESIDE[..15]) {
        carried_on(&mut tern, id, quest).await;
    }
    let one_more = BESIDE[15].2;
    tern.client.ask(carry_of(18, one_more)).await;
    let answered = tern.client.next().await;
    let refused = message(&answered);
    let (holds, rest) = refused.split_once(" since ").unwrap_or_default();
    let (since, bound) = rest.split_once(", ").unwrap_or_default();
    assert_eq!(
        holds,
        format!("{QUEST} holds the turn of tern and wren"),
        "a seventeenth quest is refused, naming the oldest of the sixteen: {answered}"
    );
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "it says since when as a time: {refused}"
    );
    assert_eq!(
        bound,
        "the oldest of 16, a pair's most: ask again once one carry ends or its hour has gone",
        "it ends on how many a pair holds and when to ask again"
    );
    let names = "tern".len() + "wren".len();
    assert!(
        refused.len() - names + 2 * 34 <= 240,
        "it is short enough to be read whole: {} characters",
        refused.len()
    );
    let own = refused_with(&mut tern, 19).await;
    assert!(
        own.starts_with(&format!("{QUEST} holds the turn of tern and wren since "))
            && own.ends_with("an hour at most: ask again once its carry ends or the hour has gone"),
        "a quest whose carry is out is refused as its own turn's: {own}"
    );
    let lets_go = its_carry("wren", "2026-12-15T21:02:44.310Z", "refused");
    tern_says(&mut tern, &socket, BESIDE[1], &lets_go).await;
    carried_on(&mut tern, 20, one_more).await;
    tern.client.ask(carry_of(21, BESIDE[1].2)).await;
    let again = tern.client.next().await;
    let full = message(&again);
    assert!(
        full.starts_with(&format!("{QUEST} holds the turn of tern and wren since "))
            && full.ends_with(bound),
        "one turn let go and taken, the other fifteen stand and the pair is at its most: {again}"
    );
}

// A turn's refusal says which quest's carry holds it, between which
// machines, since when, for how long at the most and when to ask
// again, in no more than 240 characters where each machine's name
// is 34 long. The log says the ask it refused, once for the same
// words.
#[tokio::test]
async fn a_turns_refusal_says_who_holds_it_and_the_log_says_the_ask_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    handed_to_wren(&mut tern, 2).await;
    let refused = refused_with(&mut tern, 3).await;
    let (holds, rest) = refused.split_once(" since ").unwrap_or_default();
    let (since, bound) = rest.split_once(", ").unwrap_or_default();
    assert_eq!(
        holds,
        format!("{QUEST} holds the turn of tern and wren"),
        "it opens with whose carry holds the turn, and between which machines: {refused}"
    );
    assert!(
        since.parse::<jiff::Timestamp>().is_ok(),
        "it says since when as a time: {refused}"
    );
    assert_eq!(
        bound, "an hour at most: ask again once its carry ends or the hour has gone",
        "it ends on how long the turn is held at the most and when to ask again"
    );
    let names = "tern".len() + "wren".len();
    assert!(
        refused.len() - names + 2 * 34 <= 240,
        "it is short enough to be read whole: {} characters",
        refused.len()
    );
    assert_eq!(refused_with(&mut tern, 4).await, refused, "the same again");
    assert_eq!(
        crate::lines::said_holding(" holds the turn of "),
        [format!(
            "{UNIT} asks a carry of {QUEST} to wren, which isn't asked of tern: {refused}"
        )],
        "the log says the ask the turn refused, once for the same words"
    );
}
