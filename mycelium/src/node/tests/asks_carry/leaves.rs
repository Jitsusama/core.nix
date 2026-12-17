//! A carry of a session off the machine a program runs on, asked of
//! that machine's node by the one unit the machine declares for it
//! (`leaves_by`): its node tells the session and carries it on
//! itself, under its own name, as it does where a program on the
//! machine that made it asks. No other unit's ask moves a session
//! off, none where the machine declares no unit, none to a machine
//! not made for agents, and none onto the machine. A session that
//! says the person wrote in it inside a day stays, and so does one
//! strictly fenced or whose fence can't be read, and one whose
//! quest a person took back from the machine it would go to.

use super::super::told_ordered::refuses;
use super::*;

/// The fence of a session that runs in none, as it claims it and as
/// its process shows it.
pub(super) const NONE: (&str, &str) = ("none", UNFENCED);

/// The reason its session is told and its carry kept by.
fn whole_reason() -> String {
    format!("asked by {UNIT} on skiff: {WHY}")
}

/// Of `said`, the fields named by `names` alone, as one object: a
/// field `said` holds none of is there as null.
fn only(said: &Value, names: &[&str]) -> Value {
    let held = names
        .iter()
        .map(|name| ((*name).to_owned(), said[*name].clone()));
    Value::Object(held.collect())
}

/// Writes what skiff declares beside `socket`: each fence, and
/// `leaves_by`, the unit whose ask moves a session off it, where it
/// declares one.
fn declares(socket: &Path, leaves_by: Option<&str>) {
    let mut said =
        serde_json::to_value(fenced_each_way("skiff", false).declared).expect("it is JSON");
    if let Some(unit) = leaves_by {
        said["leaves_by"] = json!(unit);
    }
    fs::write(socket.with_file_name("declared.json"), said.to_string())
        .expect("what skiff declares is written");
}

/// Where skiff keeps the quests it shares, under `places`.
fn shares_in(places: &Path) -> Places {
    Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    }
}

/// Skiff's node sharing HARBOR's quest from `dir`, HARBOR's session
/// standing on it in `fence`; tern beside it, where no person works
/// and an arrival's fence is kept, named as a machine made for
/// agents; skiff declaring [`UNIT`] as the unit sessions leave by,
/// and this process asking from that unit. With its socket and where
/// its quests lie, what holds the node up.
pub(super) async fn skiff_left_by_its_unit(
    dir: &Path,
    store: &Memory,
    fence: (&str, &str),
) -> (PathBuf, PathBuf, impl Sized) {
    let socket = dir.join("skiff").join("work.sock");
    let places = dir.join("places");
    let sharing = shares_in(&places);
    let said = (&orchestrations(), &[][..]);
    let held = harbour_sharing(store, &socket, said, fence, Some(sharing)).await;
    let mut tern = serde_json::to_value(fenced_each_way("tern", true)).expect("it is JSON");
    tern["arrives_as_declared"] = json!(true);
    tern["attended"] = json!(false);
    store
        .put_machine(&serde_json::from_value(tern).expect("a machine's facts"))
        .expect("what tern said is kept");
    declares(&socket, Some(UNIT));
    machines_for_agents(&socket, "tern\n");
    asks_as_a_unit(&socket);
    (socket, places, held)
}

/// What skiff's node answers the carry of HARBOR's quest to `to`,
/// asked on its socket by this process.
pub(super) async fn asks_carried(socket: &Path, to: &str) -> Value {
    let mut client = Speaking::greeted(socket).await;
    client.ask(carry(2, to, WHY)).await;
    client.next().await
}

/// HARBOR's presence says `more` beside what it said, a word said
/// as null said no more, and this answers once skiff's node lists
/// its session saying each.
async fn harbour_says(store: &Memory, socket: &Path, more: Value) {
    let mut presence = json!({
        "session": "s-harbour", "addresses": ["HARBOR"],
        "groups": ["#orchestration/wcjqsg", "#repo/mycelium"],
        "busy": false, "state": "listening",
        "at": jiff::Timestamp::now().to_string(), "quest": QUEST,
        "orchestratedBy": "WCJQSG", "fence": "none",
        "owner": {"pid": P7003, "startTicks": started_at(P7003)},
    });
    for (word, said) in more.as_object().into_iter().flatten() {
        presence[word] = said.clone();
    }
    if let Some(presence) = presence.as_object_mut() {
        presence.retain(|_, said| !said.is_null());
    }
    store.start_here("s-harbour", presence, true);
    let says_each = |one: &Session| {
        let words = more.as_object().into_iter().flatten();
        one.id == "s-harbour"
            && words
                .into_iter()
                .all(|(word, said)| one.presence.get(word).unwrap_or(&Value::Null) == said)
    };
    let listed = tokio::time::timeout(PATIENCE, async {
        loop {
            let Ok(Response::Sessions(all)) = ask(socket.to_path_buf(), Request::Sessions).await
            else {
                panic!("the node lists its sessions");
            };
            if all.iter().any(says_each) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    assert!(
        listed.await.is_ok(),
        "the node lists what HARBOR says in time"
    );
}

/// What HARBOR's session was told.
fn told_harbour(socket: &Path) -> Vec<Value> {
    held_in(&inboxes(socket).join("HARBOR"))
}

/// Whether HARBOR's session was told nothing and no carry is kept.
fn untold(socket: &Path) -> bool {
    told_harbour(socket).is_empty() && !socket.with_file_name("carries.jsonl").exists()
}

/// HARBOR's session refuses the carry skiff's node carries on, so
/// that carry ends, and this answers once the node has kept how:
/// a test that ended sooner would leave it waiting out its hours
/// over a folder taken away.
async fn its_session_refuses(socket: &Path, places: &Path) {
    refuses(places);
    let kept = socket.with_file_name("carries.jsonl");
    let ended = tokio::time::timeout(PATIENCE, async {
        while fs::read_to_string(&kept).map_or(0, |kept| kept.lines().count()) < 2 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    assert!(
        ended.await.is_ok(),
        "the carry its session refused ends in time"
    );
}

// A program on the machine a person works at could move a session
// between two machines made for agents and none off that machine,
// so each session begun there stayed until the person's own hand
// carried it. The one unit that machine declares now asks it of the
// machine's node, which tells the session an ordered carry under
// its own name and carries it on, the unit named in the reason and
// in a word of the kept line; an unfenced session arrives in the
// agent fence, as any an agent's order carries to a machine where
// no person works.
#[tokio::test]
async fn the_unit_a_machine_declares_asks_a_session_off_it_and_its_node_carries_it_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"],
        json!({"step": "handed", "state": "done", "machine": "tern",
               "sessions": [], "handed": ["HARBOR"]}),
        "answered as a carry handed to this node, as a worker machine's node answers: {answered}"
    );
    let steers = told_harbour(&socket);
    let [steer] = steers.as_slice() else {
        panic!("its session is told once: {steers:?}");
    };
    let why = whole_reason();
    assert_eq!(
        only(steer, &["act", "to", "why", "by", "from"]),
        json!({"act": "ordered-carry", "to": "tern", "why": why,
               "by": "node@skiff", "from": "node@skiff"}),
        "told as a carry its own node ordered, the reason naming who asked: {steer}"
    );
    let kept = fs::read_to_string(socket.with_file_name("carries.jsonl")).expect("it is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    let names = [
        "by", "session", "quest", "from", "to", "why", "askedBy", "ran", "fence",
    ];
    assert_eq!(
        only(&line, &names),
        json!({"by": "node@skiff", "session": "s-harbour", "quest": QUEST,
               "from": "skiff", "to": "tern", "why": why,
               "askedBy": {"machine": "skiff", "unit": UNIT},
               "ran": "none", "fence": "fence"}),
        "kept as its node's, naming the unit that asked, its arrival in the agent fence: {line}"
    );
    assert_eq!(
        crate::lines::said_holding("HARBOR is told the carry"),
        [format!(
            "HARBOR is told the carry of {QUEST} off skiff to tern that {UNIT} asks, and this \
             node carries it on"
        )],
        "the log says which session, where to and who asked"
    );
    assert_eq!(
        crate::lines::said_holding("no time the person wrote in it"),
        [format!(
            "HARBOR says no time the person wrote in it, so none inside a day, and is \
             carried off skiff at {UNIT}'s asking"
        )],
        "and that a session moved said no time the person wrote in it"
    );
    its_session_refuses(&socket, &places).await;
}

/// A second session of HARBOR's quest stands on skiff by HARBR2,
/// in no fence, saying `more` beside; this answers once skiff's
/// node lists it.
pub(super) async fn harbour_has_another(store: &Memory, socket: &Path, more: Value) {
    pi_runs(socket, P7004, UNFENCED);
    holds_log(socket, P7004, "s-harbour-too");
    let mut presence = json!({
        "session": "s-harbour-too", "addresses": ["HARBR2"],
        "groups": ["#orchestration/wcjqsg"],
        "busy": false, "state": "listening",
        "at": jiff::Timestamp::now().to_string(), "quest": QUEST,
        "orchestratedBy": "WCJQSG", "fence": "none",
        "owner": {"pid": P7004, "startTicks": started_at(P7004)},
    });
    for (word, said) in more.as_object().into_iter().flatten() {
        presence[word] = said.clone();
    }
    store.start_here("s-harbour-too", presence, true);
    let listed = tokio::time::timeout(PATIENCE, async {
        loop {
            let Ok(Response::Sessions(all)) = ask(socket.to_path_buf(), Request::Sessions).await
            else {
                panic!("the node lists its sessions");
            };
            if all.iter().any(|one| one.id == "s-harbour-too") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    assert!(listed.await.is_ok(), "the node lists HARBR2 in time");
}

/// Both sessions of HARBOR's quest refuse the carry skiff's node
/// carries on, so that carry ends, and this answers once the node
/// keeps `many` carries as failed, as [`its_session_refuses`] does
/// for one.
async fn both_sessions_refuse(socket: &Path, places: &Path, many: usize) {
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let handover = through::handover(&places.join("scratch"), QUEST, &host);
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "s-harbour-too", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("s-harbour-too.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("s-harbour-too.refused.json")).expect("put in place");
    refuses(places);
    keeps_failed(socket, many).await;
}

/// Each carry skiff's node keeps as failed, in the order kept: the
/// session it was of and the step it failed at.
fn failed_kept(socket: &Path) -> Vec<(String, String)> {
    let kept = fs::read_to_string(socket.with_file_name("carries.jsonl")).unwrap_or_default();
    let lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok());
    lines
        .filter_map(|line: Value| {
            let (session, _) = line["failed"].as_str()?.split_once(':')?;
            Some((session.to_owned(), line["step"].as_str()?.to_owned()))
        })
        .collect()
}

/// Answers once skiff's node keeps `many` carries as failed, so a
/// carry it carried on has ended.
async fn keeps_failed(socket: &Path, many: usize) {
    let ended = tokio::time::timeout(PATIENCE, async {
        while failed_kept(socket).len() < many {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    assert!(
        ended.await.is_ok(),
        "{many} carries are kept as failed in time: {:?}",
        failed_kept(socket)
    );
}

// A quest with two sessions on the machine a person works at was
// refused whole, so no program emptied a machine that held one. Its
// sessions share its trees and its scratch, so they leave together:
// each is told the carry and kept in a line of its own, one carry
// carries them on, and whoever asked is answered each address.
#[tokio::test]
async fn every_session_of_a_quest_leaves_together_at_the_units_asking() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    harbour_has_another(&store, &socket, json!({})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"],
        json!({"step": "handed", "state": "done", "machine": "tern",
               "sessions": [], "handed": ["HARBOR", "HARBR2"]}),
        "answered as one carry of both, handed to this node: {answered}"
    );
    let why = whole_reason();
    for address in ["HARBOR", "HARBR2"] {
        let steers = held_in(&inboxes(&socket).join(address));
        let [steer] = steers.as_slice() else {
            panic!("{address} is told once: {steers:?}");
        };
        assert_eq!(
            only(steer, &["act", "to", "why", "by"]),
            json!({"act": "ordered-carry", "to": "tern", "why": why, "by": "node@skiff"}),
            "{address} is told the carry its own node ordered: {steer}"
        );
    }
    let kept = fs::read_to_string(socket.with_file_name("carries.jsonl")).expect("it is kept");
    let lines: Vec<Value> = kept
        .lines()
        .take(2)
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let of = |line: &Value| only(line, &["by", "session", "quest", "to", "askedBy"]);
    let line = |session: &str| {
        json!({"by": "node@skiff", "session": session, "quest": QUEST, "to": "tern",
               "askedBy": {"machine": "skiff", "unit": UNIT}})
    };
    assert_eq!(
        lines.iter().map(of).collect::<Vec<_>>(),
        [line("s-harbour"), line("s-harbour-too")],
        "each kept in a line of its own, naming the unit that asked: {kept}"
    );
    assert_eq!(
        crate::lines::said_holding("are told the carry"),
        [format!(
            "HARBOR, HARBR2 are told the carry of {QUEST} off skiff to tern that {UNIT} asks, \
             and this node carries them on together"
        )],
        "the log says which sessions, where to and who asked"
    );
    both_sessions_refuse(&socket, &places, 1).await;
}

// A quest runs on one machine, so where one of its sessions stays
// they all do: the session the person wrote in inside a day keeps
// the other here too, in that session's own words, and neither is
// told anything.
#[tokio::test]
async fn a_session_that_stays_keeps_every_session_of_its_quest_where_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let hour = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    harbour_has_another(&store, &socket, json!({"spoken_at": hour.to_string()})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        format!(
            "HARBR2 says the person wrote in it at {hour}, inside a day, so it stays on skiff: \
             no program's asking carries a session off skiff that says so"
        ),
        "refused for the one that stays, in its own words: {answered}"
    );
    assert!(
        untold(&socket),
        "HARBOR is told nothing and no carry is kept"
    );
    assert_eq!(
        held_in(&inboxes(&socket).join("HARBR2")),
        [Value::Null; 0],
        "and neither is the one that stays"
    );
}

// Each session is told in turn, so one may be told and the next not,
// as where its inbox can't be written. The one told ends as it was
// told, so its node carries it on all the same, and whoever asked is
// answered which went and which stays, and to ask again. The one
// kept and not told is kept as failed, so the asking made again
// finds no carry of it on its way and takes what is here: a line
// that stood as ordered kept that session from every carry until it
// read as stuck.
#[tokio::test]
async fn a_session_that_cant_be_told_stays_and_the_asking_made_again_takes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    harbour_has_another(&store, &socket, json!({})).await;
    let inbox = inboxes(&socket).join("HARBR2");
    let _ = fs::remove_dir_all(&inbox);
    fs::create_dir_all(inboxes(&socket)).expect("the folder of inboxes");
    fs::write(&inbox, "no folder").expect("a file stands where its inbox would");
    let answered = asks_carried(&socket, "tern").await;
    let ending = "; told by then, and carried on to tern: HARBOR; told nothing, and still on \
                  skiff: HARBR2; ask the carry again once those told have left, and it takes \
                  the rest";
    assert!(
        message(&answered).ends_with(ending),
        "answered which was told and which was not: {answered}"
    );
    assert_eq!(
        held_in(&inboxes(&socket).join("HARBOR")).len(),
        1,
        "HARBOR was told once"
    );
    let untold = ("s-harbour-too".to_owned(), "tell".to_owned());
    assert_eq!(
        failed_kept(&socket),
        std::slice::from_ref(&untold),
        "the one kept and not told is kept as failed where it was to be told"
    );
    let held = asks_carried(&socket, "tern").await;
    assert!(
        message(&held).contains(" holds the turn of skiff and tern "),
        "the pair's turn is held for the one told: {held}"
    );
    refuses(&places);
    keeps_failed(&socket, 2).await;
    assert_eq!(
        failed_kept(&socket),
        [untold, ("s-harbour".to_owned(), "push".to_owned())],
        "only the one told was carried on, and its carry ends as it refused"
    );
    fs::remove_file(&inbox).expect("its inbox can be made again");
    // The turn the first asking holds goes with HARBOR's own word
    // that it refused, as it does once one told is seen where it went.
    let since = jiff::Timestamp::now().to_string();
    let refused = json!({"carry": its_carry("tern", &since, "refused")});
    harbour_says(&store, &socket, refused).await;
    let again = tokio::time::timeout(PATIENCE, async {
        loop {
            let answered = asks_carried(&socket, "tern").await;
            if !answered["carried"].is_null() {
                break answered;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    let again = again.await.expect("the asking made again is taken in time");
    assert_eq!(
        again["carried"]["handed"],
        json!(["HARBOR", "HARBR2"]),
        "asked again, every session of it here is told and carried on: {again}"
    );
    assert_eq!(
        held_in(&inbox).len(),
        1,
        "HARBR2 told once, by the asking made again"
    );
    both_sessions_refuse(&socket, &places, 3).await;
}

// The asking is the one declared unit's alone: another unit's, any
// unit's on a machine that declares none, and the declared unit's to
// a machine not made for agents are each refused as an agent's carry
// always was, word for word, the session told nothing.
#[tokio::test]
async fn no_other_unit_moves_a_session_off_and_none_where_no_unit_is_declared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let persons = "this asks from mover.service, an agent's, so it can't carry a hypha: only \
                   the person's own login does";
    declares(&socket, Some("another.service"));
    let another = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&another),
        persons,
        "a unit skiff doesn't declare moves nothing off it: {another}"
    );
    declares(&socket, Some("mover.service.d"));
    let longer = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&longer),
        persons,
        "nor one whose name only begins as the declared one: {longer}"
    );
    declares(&socket, None);
    let undeclared = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&undeclared),
        persons,
        "nor any where skiff declares none: {undeclared}"
    );
    declares(&socket, Some(UNIT));
    machines_for_agents(&socket, "wren\n");
    let unmade = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&unmade),
        persons,
        "nor the declared one to a machine not made for agents: {unmade}"
    );
    machines_for_agents(&socket, "tern\nskiff\n");
    let onto = asks_carried(&socket, "skiff").await;
    assert_eq!(
        message(&onto),
        persons,
        "nor the declared one to skiff itself, named a machine made for agents: {onto}"
    );
    assert!(untold(&socket), "and its session is told nothing by any");
    machines_for_agents(&socket, "tern\n");
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "the declared unit's ask to a machine made for agents is carried: {answered}"
    );
    its_session_refuses(&socket, &places).await;
}

// The declared unit's word moves a session off its machine and none
// onto it: a session on a worker machine asked onto the machine the
// program runs on is refused as an agent's carry always was.
#[tokio::test]
async fn the_declared_unit_moves_no_session_onto_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nskiff\n").await;
    declares(&socket, Some(UNIT));
    tern.client.ask(carry(2, "skiff", WHY)).await;
    let answered = tern.client.next().await;
    assert_eq!(
        message(&answered),
        "this asks from mover.service, an agent's, so it can't carry a hypha: only the \
         person's own login does",
        "a session on tern is carried onto skiff by no program: {answered}"
    );
}

// Nor does skiff's node carry a session that stands on another
// machine: the declared unit's ask of one on tern to wren goes to
// tern's node, as a program's ask of it always did.
#[tokio::test]
async fn the_declared_unit_asks_a_session_elsewhere_carried_of_its_own_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    declares(&socket, Some(UNIT));
    tern.client.ask(carry(2, "wren", WHY)).await;
    let frame = tern.asked().await;
    assert!(
        matches!(frame, link::Frame::Carry { .. }),
        "tern's node is asked to carry its own session: {frame:?}"
    );
}

// A session the person wrote in inside a day stays where they work:
// it says when in its presence (`spoken_at`). One that says a time
// inside a day, or words that read as no time up to now, is told
// nothing; one that says a time more than a day gone moves, and the
// refusal held no turn of the pair.
#[tokio::test]
async fn a_session_the_person_wrote_in_inside_a_day_stays_where_they_work() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let now = jiff::Timestamp::now();
    let hour = now - jiff::SignedDuration::from_hours(23);
    harbour_says(&store, &socket, json!({"spoken_at": hour.to_string()})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        format!(
            "HARBOR says the person wrote in it at {hour}, inside a day, so it stays on skiff: \
             no program's asking carries a session off skiff that says so"
        ),
        "one written in an hour short of a day gone stays, in words of its own: {answered}"
    );
    assert_eq!(
        crate::lines::said_holding("which isn't made"),
        [format!(
            "{UNIT} asks a carry of {QUEST} off skiff to tern, which isn't made: {}",
            message(&answered).escape_debug()
        )],
        "and the log says who asked what, and why it wasn't made"
    );
    let ahead = now + jiff::SignedDuration::from_hours(1);
    for unread in [json!("lately"), json!(7), json!(ahead.to_string())] {
        harbour_says(&store, &socket, json!({"spoken_at": unread})).await;
        let answered = asks_carried(&socket, "tern").await;
        assert_eq!(
            message(&answered),
            "HARBOR says when the person wrote in it in words that read as no time up to \
             now, so whether that was inside a day can't be told and it stays on skiff",
            "one whose word of when reads as no time up to now stays: {unread}: {answered}"
        );
    }
    assert!(untold(&socket), "and none of them is told anything");
    let days = now - jiff::SignedDuration::from_hours(25);
    harbour_says(&store, &socket, json!({"spoken_at": days.to_string()})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "one written in more than a day gone moves, each refusal having held no turn: {answered}"
    );
    assert_eq!(
        crate::lines::said_holding("no time the person wrote in it"),
        [""; 0],
        "and the log says of it nothing of a session that says no time"
    );
    its_session_refuses(&socket, &places).await;
}

// A strictly fenced session leaves the machine a person works at by
// no program's asking, whatever the ground beside would take, and
// one whose presence says no fence this build reads is carried as
// nothing: each stays, told nothing, in words of its own.
#[tokio::test]
async fn a_strictly_fenced_session_and_one_whose_fence_cant_be_read_stay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _places, _held) =
        skiff_left_by_its_unit(dir.path(), &store, ("strict", STRICT)).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        "HARBOR runs strictly fenced, and no program's asking carries a strictly fenced \
         session off skiff, so it stays",
        "a strict session stays: {answered}"
    );
    let unread = "HARBOR says no fence this node reads, so the fence it runs in can't be told \
                  and it stays on skiff";
    harbour_says(&store, &socket, json!({"fence": "moat"})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        unread,
        "a word this build can't read as a fence stays: {answered}"
    );
    harbour_says(&store, &socket, json!({"fence": null})).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        unread,
        "and so does one that says none: {answered}"
    );
    assert!(untold(&socket), "and none of them is told anything");
}

// The start that carries the session on is this node's as an agent,
// which the person's stop of agents' starts refuses, so while that
// stop stands the session is told nothing; and a quest whose carry
// off the machine is under way holds its turn of the pair, as one
// between two worker machines does.
#[tokio::test]
async fn a_carry_off_is_held_to_the_persons_stop_and_holds_its_quests_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let says = |act: crate::wire::StartsAct| {
        let socket = socket.clone();
        async move {
            asks_as_the_person(&socket);
            let said = ask(socket.clone(), Request::Starts { act }).await;
            assert!(
                matches!(said, Ok(Response::Starts { .. })),
                "the person's word of agents' starts is taken: {said:?}"
            );
            asks_as_a_unit(&socket);
        }
    };
    says(crate::wire::StartsAct::Stop).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        message(&answered),
        "the person stopped agents starting sessions, or whether they did can't be told, and \
         the start that carries HARBOR on is skiff's as an agent, so it isn't carried and \
         still runs on skiff",
        "refused for the person's stop, in the words an agent's carry is: {answered}"
    );
    assert!(untold(&socket), "and its session is told nothing");
    says(crate::wire::StartsAct::Resume).await;
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "resumed, the same ask is carried: {answered}"
    );
    let again = asks_carried(&socket, "tern").await;
    assert!(
        message(&again).starts_with(&format!("{QUEST} holds the turn of skiff and tern since ")),
        "and its quest holds the turn of the pair while that carry is under way: {again}"
    );
    let kept = format!(
        "{UNIT} asks a carry of {QUEST} off skiff to tern, which isn't made: {}",
        message(&again).escape_debug()
    );
    assert!(
        crate::lines::said_holding("which isn't made").contains(&kept),
        "and the log says the ask its turn kept unmade: {kept}"
    );
    machines_for_agents(&socket, "tern\nwren\n");
    let elsewhere = asks_carried(&socket, "wren").await;
    let on_way = message(&elsewhere);
    assert!(
        on_way.starts_with("HARBOR was told a carry to tern at ")
            && on_way.ends_with(
                " that this node made and hasn't seen land, fail or stand stuck, so it is \
                 told no other yet"
            ),
        "and to another machine it is refused as one on its way: {elsewhere}"
    );
    assert_eq!(told_harbour(&socket).len(), 1, "its session told once");
    its_session_refuses(&socket, &places).await;
}

// The session is told who asked and why, and its carry is kept by
// that reason, so the declared unit's ask for a reason that says
// nothing, or one no worker machine's node would take, is refused
// before the session is told, as a program's is between two
// machines made for agents; and the refusal holds no turn.
#[tokio::test]
async fn a_carry_off_asked_for_no_reason_that_holds_tells_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    let long = "x".repeat(1100);
    for (id, why) in [(2, " "), (3, long.as_str()), (4, "a line\nand another")] {
        let mut client = Speaking::greeted(&socket).await;
        client.ask(carry(id, "tern", why)).await;
        let answered = client.next().await;
        assert_eq!(
            message(&answered),
            "a carry a program asks names the unit that asks, in 128 bytes at most, and says \
             why, both with the machine that asks in a line of 1024 bytes at most that holds \
             no control or format character, so nothing was asked",
            "a reason of {} bytes is no carry's: {answered}",
            why.len()
        );
    }
    assert!(untold(&socket), "and its session is told nothing");
    let answered = asks_carried(&socket, "tern").await;
    assert_eq!(
        answered["carried"]["handed"],
        json!(["HARBOR"]),
        "one asked for a reason is carried, each refusal having held no turn: {answered}"
    );
    its_session_refuses(&socket, &places).await;
}

// A carry's share step gives the machine it goes to the quest to
// write, so a program's carry to a machine a person took the quest
// back from would give again what the person took back. The node
// reads the taking back before the session is told on this road as
// it does for a program on the machine that made it.
#[tokio::test]
async fn a_carry_off_gives_nothing_again_that_a_person_took_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = skiff_left_by_its_unit(dir.path(), &store, NONE).await;
    shares_in(&places)
        .take_back("tern", QUEST)
        .expect("taken back by hand");
    let answered = asks_carried(&socket, "tern").await;
    let refused = message(&answered);
    assert!(
        refused.starts_with(&format!("{QUEST} was taken back from tern on skiff at "))
            && refused.ends_with(
                ", and no person gave it back by hand since, so HARBOR isn't carried to tern \
                 at a program's asking"
            ),
        "what a person took back stays back: {answered}"
    );
    assert!(untold(&socket), "and its session is told nothing");
}
