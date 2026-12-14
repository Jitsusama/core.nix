//! An agent's order, and a maker's program's ask, of a session that
//! ran here again after its most failed carries this hour.
//!
//! The count a session's own carry is held by, in the file above,
//! holds the two other roads an agent moves a session by: an
//! orchestrator's order of it, and the carry a program on a room's
//! maker asks of its seat. Each is refused in words of its own,
//! before the session is told and with nothing kept. The count is
//! laid here as the node keeps it, a session's carries noted with
//! none made: the roads that note one are the cases of the file
//! above, so no case here waits on a session's return.

use super::super::carried_beside::as_its_links_end;
use super::super::weighed::{asks_tern, refused, skiff_given_a_session, untold};
use super::*;

/// The quest of the session that orders.
pub(super) const ORDERERS: &str = "QEST-20261118-OSPREY";

/// The sessions that stand on skiff: the one that orders, and three
/// of HARBOR's quest, each by its id, its address and its pi.
const STANDING: [(&str, &str, &str, i32); 4] = [
    ("s-osprey", "OSPREY", ORDERERS, P7001),
    ("s-harbour", "HARBOR", QUEST, P7003),
    ("s-jetty", "JETTYS", QUEST, P7004),
    ("s-wren", "WRENNS", QUEST, P7005),
];

/// The quests' record skiff serves: the orderer's own quest, and
/// HARBOR's, which it orchestrates, holding three sessions.
fn quests() -> Value {
    json!({"quests": [
        {"id": ORDERERS, "address": "OSPREY", "orchestrator": null,
         "sessions": ["s-osprey"]},
        {"id": QUEST, "address": "HARBOR", "orchestrator": "OSPREY",
         "sessions": ["s-harbour", "s-jetty", "s-wren"]},
    ]})
}

/// Skiff's node, not running, its places under `dir`, where those of
/// [`STANDING`] stand, each strictly fenced as its pi shows, and
/// OSPREY's session has said it orchestrates HARBOR's quest, as the
/// quests' record holds it: asked from here on as that session's
/// own command. With it, its socket's place.
pub(super) async fn skiff_orchestrated(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let socket = dir.join("skiff").join("work.sock");
    fs::create_dir_all(socket.parent().expect("its folder")).expect("made");
    let store = Memory::default();
    let at = jiff::Timestamp::now().to_string();
    for (session, address, quest, pid) in STANDING {
        let presence = json!({
            "session": session, "addresses": [address],
            "groups": ["#orchestration/osprey"], "busy": false, "state": "listening",
            "at": at, "quest": quest, "orchestratedBy": "OSPREY", "fence": "strict",
            "owner": {"pid": pid, "startTicks": started_at(pid)},
        });
        store.start_here(session, presence, true);
        pi_runs(&socket, pid, STRICT);
        holds_log(&socket, pid, session);
    }
    store
        .put_machine(&fenced("tern", &["remote"]))
        .expect("what it said is kept");
    let here = fenced("skiff", &["remote", "big"]).declared;
    fs::write(
        socket.with_file_name("declared.json"),
        serde_json::to_vec(&here).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
    serve_quests(&socket, &quests());
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (sharing, _) = shares_harbours_handover(dir);
    let (mut skiff, _) = Shared::of(
        store,
        (membership.hello(), socket.with_file_name("node")),
        given_beside(&socket, None, Some(sharing)),
        to_dial,
    );
    skiff.read_sessions();
    let mut told = skiff.served.told("quest").expect("it serves quests");
    while matches!(
        skiff.served.records_whole("quest"),
        Some(Err(ref why)) if why.ends_with("have not been read yet")
    ) {
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its quests are read in time")
            .expect("its quests are read");
    }
    skiff.client = i32::try_from(std::process::id()).ok();
    asks_below(&socket, P7001);
    let orchestrates = Request::Orchestrates {
        heads: Some(ORDERERS.to_owned()),
        quests: vec![QUEST.to_owned()],
    };
    let claimed = Box::pin(answered(&skiff, Ok(orchestrates))).await;
    assert!(
        matches!(claimed, Answer::Ok(Response::Orchestrated)),
        "its orchestration is recorded: {claimed:?}"
    );
    (skiff, socket)
}

/// What skiff's node answers OSPREY's order of the carry to `to` of
/// the session going by `address`.
pub(super) async fn orders(skiff: &Shared<Memory>, address: &str, to: &str) -> Answer {
    let steer = json!({"act": ordered::ACT, "to": to, "why": "skiff is short of memory"});
    let order = Request::Steer {
        address: address.to_owned(),
        steer,
        proven: false,
    };
    answered(skiff, Ok(order)).await
}

/// When `minutes` before `now` was.
pub(super) fn ago(now: jiff::Timestamp, minutes: i64) -> jiff::Timestamp {
    now - jiff::SignedDuration::from_mins(minutes)
}

/// Has `skiff` hold that the session `id` ran here again after a
/// failed carry of an agent's begun at each of `began`, as it notes
/// each such carry it brought a session back from.
pub(super) fn came_back_from(skiff: &Shared<Memory>, id: &str, began: &[jiff::Timestamp]) {
    for began in began {
        skiff.carry_returns.note(id, *began);
    }
}

/// The minute a wait counted from a carry begun at `began` ends, as
/// a refusal says it: the whole minute at or after an hour on, in
/// UTC, with its `Z` and no day.
pub(super) fn lifts(began: jiff::Timestamp) -> String {
    let to_the_minute = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    let lifts = (began + jiff::SignedDuration::from_hours(1))
        .round(to_the_minute)
        .expect("a minute");
    lifts.strftime("%H:%MZ").to_string()
}

/// How many steers the session going by `address` was handed.
fn told(socket: &Path, address: &str) -> usize {
    fs::read_dir(inboxes(socket).join(address)).map_or(0, Iterator::count)
}

// The order of 12 December 2026 for the second road: an agent that
// orchestrates a session's quest could order its carry however often
// that session's failed carries had closed it and run it again here,
// since only the session's own carry asked the count. Each order is
// asked of the one session it names, so two sessions of one quest at
// their count are each refused by their own name and minute, told
// nothing and kept in no carry, and a third below its count is let
// past it: ordered to a machine skiff knows nothing of, so what it
// is refused by is asked after the count and nothing is carried.
#[tokio::test]
async fn an_agents_order_of_a_session_at_its_count_waits_by_its_own_name_and_minute() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, socket) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let (harbours, jettys) = (ago(now, 50), ago(now, 45));
    came_back_from(&skiff, "s-harbour", &[harbours, ago(now, 40), ago(now, 30)]);
    came_back_from(&skiff, "s-jetty", &[jettys, ago(now, 35), ago(now, 25)]);
    came_back_from(&skiff, "s-wren", &[ago(now, 20), ago(now, 10)]);
    for (address, began) in [("HARBOR", harbours), ("JETTYS", jettys)] {
        let said = orders(&skiff, address, "tern").await;
        assert_eq!(
            refused(&said),
            format!(
                "{address} was closed and run again here by 3 failed carries begun within the \
                 hour, so an agent's order to carry it waits until {}: order it again then. \
                 Nothing an agent asks lifts that wait: where it must move sooner, a session \
                 that meets this tells its orchestrator, as a finding",
                lifts(began)
            ),
            "its order waits out the hour its own first carry began: {said:?}"
        );
        assert_eq!(told(&socket, address), 0, "{address} is told nothing");
    }
    assert!(
        !socket.with_file_name("carries.jsonl").exists(),
        "and neither is kept in a carry"
    );
    let let_past = orders(&skiff, "WRENNS", "heron").await;
    assert_eq!(
        refused(&let_past),
        "heron isn't one of this realm's machines, so nothing is carried there",
        "one below its count is let past it, to what its carry asks next: {let_past:?}"
    );
}

// The same order's third road: the carry a program on a room's maker
// asks of the room's seat is this node's as an agent, and closed the
// seat however often such carries had failed. It is refused in a
// program's words, since no session reads them where they are said,
// before the seat is told and with no carry kept.
#[tokio::test]
async fn a_programs_carry_of_a_session_at_its_count_waits_and_tells_the_session_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let now = jiff::Timestamp::now();
    let first = ago(now, 50);
    came_back_from(&end, "01b2", &[first, ago(now, 40), ago(now, 30)]);
    let said = tokio::time::timeout(PATIENCE, answered(&end, Ok(asks_tern()))).await;
    // A carry made where it should have been refused goes no further,
    // so this fails where it is wrong rather than waits on that carry,
    // or on an ask never answered.
    end.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let said = said.expect("its carry is answered in time");
    assert_eq!(
        refused(&said),
        format!(
            "7WRKR1 was closed and run again here by 3 failed carries begun within the hour, \
             so a program's carry of its seat waits until {}: ask it again then. Nothing a \
             program asks lifts that wait: where the seat must move sooner, a session that \
             meets this tells its orchestrator, as a finding",
            lifts(first)
        ),
        "its carry waits out the hour the first began: {said:?}"
    );
    assert!(
        untold(dir.path()),
        "its seat is told nothing, and no carry kept"
    );
}
