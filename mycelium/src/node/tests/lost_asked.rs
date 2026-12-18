//! A lane held elsewhere whose presence went: the node of its
//! machine is asked how its session stands before any cell is told
//! of it, once a lane, and what it answers decides what is told.
//!
//! On 10 December 2026 a node told a lane as ended whose session ran
//! yet on the room it was held on, at a prompt that wrote no
//! presence, and a second of it was started beside the first. A
//! finding has said since what to read first; here the node reads it
//! itself. A session its machine says runs, is parked or was carried
//! on is told to nobody; one it says ended is told as a loss that
//! machine confirms; and where it can't say, gives no answer or
//! can't be asked, the lane is told as before, saying which, and
//! never as a loss confirmed.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::carried::{carried, heard, said};
use super::told_lost::{booked, lane_on, looks_in, runs_here, started, told_lost};
use super::*;

/// The node's side of a link's `Carry` connection, as a test holds
/// the link's: what the node hands it, and where it answers.
pub(super) type Link = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries an ask how sessions
/// stand.
pub(super) fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "reopens": true, "stands": true}})
}

/// A lane of tern's, held there as `held`, its presence last written
/// eleven minutes ago, that tern's link said ended.
pub(super) fn gone_from_tern(store: &Memory, (id, address): (&str, &str), held: &str) {
    lane_on(store, (id, address), ("tern", held), 11);
    store.remove_presence(id, "tern").expect("let go");
}

/// Skiff over `store`, a node that first kept word of lost lanes two
/// days ago, with the end of tern's link carried as `carry` says
/// before its first look, and that look made.
pub(super) async fn skiff_linked(
    dir: &Path,
    store: &Memory,
    carry: &Value,
) -> (Shared<Memory>, Link) {
    let first = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48);
    let kept = json!({"first": first.to_string()});
    fs::write(dir.join("lost-asked-work.jsonl"), format!("{kept}\n")).expect("kept");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    let link = carried(&skiff, carry).await;
    looks_in(&skiff, 0);
    (skiff, link)
}

/// Has `skiff` look, as it would `minutes` from now, until `seen`
/// holds: an answer a link brings is read at the look after it came
/// in, and it comes in apart from the look.
pub(super) async fn looks_until(skiff: &Shared<Memory>, minutes: i64, seen: impl Fn() -> bool) {
    let looking = async {
        loop {
            looks_in(skiff, minutes);
            if seen() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, looking)
        .await
        .expect("a look reads what the link answered in time");
}

/// Has `skiff` look, as it would twelve minutes from now, until a
/// finding in `store` names each of `lanes`, as a finding names what
/// it was held as, and once more: each is told once, at one look or
/// at another, in one finding or in several.
pub(super) async fn told_once_each(skiff: &Shared<Memory>, store: &Memory, lanes: &[&str]) {
    let names = |held: &str| {
        let told = told_lost(store);
        told.iter().filter(|one| one.contains(held)).count()
    };
    looks_until(skiff, 12, || lanes.iter().all(|held| names(held) > 0)).await;
    looks_in(skiff, 12);
    for held in lanes {
        let told = told_lost(store);
        assert_eq!(names(held), 1, "{held} is told once: {told:?}");
    }
}

/// Has `skiff` read an answer of `unknown` that came in, and look
/// again a settle on: what the link is then handed, the ask put
/// once more of each lane its machine's node couldn't say of.
pub(super) async fn asked_once_more(
    skiff: &Shared<Memory>,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
) -> Value {
    let waits = |line: &String| line.contains("is asked of once more");
    looks_until(skiff, 1, || crate::lines::said().iter().any(waits)).await;
    looks_in(skiff, 12);
    heard(lines).await
}

/// Whether the link whose `lines` these are is handed nothing more.
pub(super) async fn handed_nothing(lines: &mut Lines<BufReader<OwnedReadHalf>>) -> bool {
    tokio::time::timeout(Duration::from_millis(50), lines.next_line())
        .await
        .is_err()
}

/// The line of `text`, a finding, that lists the lane `address`.
fn listed<'a>(text: &'a str, address: &str) -> &'a str {
    let opens = format!("- {address} on ");
    text.lines()
        .find(|line| line.starts_with(&opens))
        .unwrap_or_else(|| panic!("{address} is listed: {text}"))
}

/// The answer to `asked`, what a link was handed, that says each
/// session stands as `stands` says.
fn answer(asked: &Value, stands: &Value) -> Value {
    json!({"ask": asked["ask"], "reply": {"Ok": {"Stands": stands}}})
}

/// Moves the node's clock on by `time`, and nothing else.
pub(super) async fn passes(time: Duration) {
    tokio::time::pause();
    tokio::time::advance(time).await;
    tokio::time::resume();
}

// The session of 10 December 2026 ran yet where it was held. Only
// the node of that machine reads its holds, so it is asked, over the
// link that reaches it, before any cell is told; and a session it
// says ended is told as a loss it confirms. It is asked once a lane.
#[tokio::test]
async fn a_lane_elsewhere_is_told_only_once_its_machines_node_is_asked_how_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({"title": "the oars"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0a01", "LANE01"), "a1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "nothing is told at the look that asks"
    );
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0a01"]}}),
        "tern is asked how the lane's session stands, by its id"
    );
    looks_in(&skiff, 1);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "nor while the ask is out"
    );
    let ended = json!({"0a01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    said(&mut writing, &answer(&asked, &ended)).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told once: {told:?}");
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains("held a1, titled \"the oars\": it ended, as tern's node confirms")
            && lane.contains("`ended` there since 2026-12-10T07:00:00Z"),
        "as a loss its machine confirms, and since when: {lane}"
    );
    looks_in(&skiff, 2);
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked of it no second time"
    );
    assert_eq!(told_lost(&store).len(), 1, "nor is it told again");
}

// Any word but `ended` is a session that may run yet: one that runs
// or is parked where it was held, or that its machine carried on to
// another, which is that machine's to say from then on. None is a
// loss, so none is told, and the log says what hushed each.
#[tokio::test]
async fn a_lane_its_machines_node_says_runs_is_parked_or_was_carried_on_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["b1", "b2", "b3"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0b01", "LANE01"), "b1");
    gone_from_tern(&store, ("0b02", "LANE02"), "b2");
    gone_from_tern(&store, ("0b03", "LANE03"), "b3");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0b01", "0b02", "0b03"]}}),
        "tern is asked of the three in one ask"
    );
    let stands = json!({"0b01": {"is": "runs"}, "0b02": {"is": "parked"},
                        "0b03": {"is": "carried", "to": "heron"}});
    said(&mut writing, &answer(&asked, &stands)).await;
    let hushed = || {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.ends_with("is told as ended to nobody"))
            .collect::<Vec<_>>()
    };
    looks_until(&skiff, 1, || hushed().len() == 3).await;
    let said = hushed();
    for words in [
        "tern's node says the session 0b01 runs there, so its lane, held b1, is told",
        "tern's node says the session 0b02 is parked there, so its lane, held b2, is told",
        "tern's node says the session 0b03 was carried on to heron, so its lane, held b3, is told",
    ] {
        assert!(
            said.iter().any(|line| line.starts_with(words)),
            "the log says what hushed each, once: {words}: {said:?}"
        );
    }
    looks_in(&skiff, 30);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "a session that may run yet is told as ended to nobody"
    );
    assert_eq!(hushed().len(), 3, "and the log says each once");
    assert!(
        handed_nothing(&mut lines).await,
        "and tern is asked of none a second time"
    );
}

// An agents' machine's node answers `unknown` of an end it has yet to
// settle, of one from before its record began and of every end while its
// park markers can't be read. A hush for good would then tell a loss to
// nobody, so such a lane is told as it was before there was an ask,
// what to read first and all, saying its machine couldn't say.
#[tokio::test]
async fn a_lane_its_machines_node_cant_say_of_is_told_in_the_read_first_words_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "c1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0c01", "LANE01"), "c1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    said(
        &mut writing,
        &answer(&asked, &json!({"0c01": {"is": "unknown"}})),
    )
    .await;
    // It may be an end tern is yet to settle, so it is asked once
    // more a settle on, and what it can't say then is told.
    let again = asked_once_more(&skiff, &mut lines).await;
    said(
        &mut writing,
        &answer(&again, &json!({"0c01": {"is": "unknown"}})),
    )
    .await;
    looks_until(&skiff, 12, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told: {told:?}");
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains(
            "it ended, and how is kept on tern, not said to this node: its node, asked how \
             its session stands, couldn't say (`unknown`); its presence was last written at"
        ),
        "as before, saying its machine couldn't say: {lane}"
    );
    assert!(
        told[0].contains("`mycelium stands SESSION` asked there")
            && told[0].contains("Only `ended` there is a loss"),
        "with what to read first: {told:?}"
    );
}

// An answer that names no word for a session asked of, a refusal
// and a silence each say nothing of how it stands. The ask is
// bounded and made once, so each is told at the look after, as
// before there was an ask, saying its machine gave no answer.
#[tokio::test]
async fn a_lane_its_machines_node_gives_no_answer_of_is_told_saying_so_and_asked_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let no_answer = "it ended, and how is kept on tern, not said to this node: its node, asked \
                     how its session stands, gave no answer; its presence was last written at";
    // Each way an ask comes back with nothing: its answer names
    // another session alone, tern refuses it, and tern says nothing.
    for (case, reply) in [
        (
            "d1",
            Some(json!({"Ok": {"Stands": {"0d09": {"is": "runs"}}}})),
        ),
        ("d2", Some(json!({"Err": "tern is busy"}))),
        ("d3", None),
    ] {
        let dir = dir.path().join(case);
        fs::create_dir_all(&dir).expect("a folder of its own");
        booked(&dir, "tern", case, &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        gone_from_tern(&store, ("0d01", "LANE01"), case);

        let (skiff, (mut lines, mut writing)) = skiff_linked(&dir, &store, &terns_end()).await;
        let asked = heard(&mut lines).await;
        match reply {
            Some(reply) => said(&mut writing, &json!({"ask": asked["ask"], "reply": reply})).await,
            // Past the thirty seconds a link gives an answer.
            None => passes(Duration::from_secs(31)).await,
        }
        looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
        let told = told_lost(&store);
        assert_eq!(told.len(), 1, "{case}: its starter is told: {told:?}");
        let lane = listed(&told[0], "LANE01");
        assert!(
            lane.contains(no_answer),
            "{case}: as before, saying so: {lane}"
        );
        assert!(
            !lane.contains("tern is busy"),
            "{case}: and no word the other machine chose is repeated: {lane}"
        );
        looks_in(&skiff, 2);
        assert!(
            handed_nothing(&mut lines).await,
            "{case}: and tern is asked no second time"
        );
    }
}

// A link runs apart from its node and is older after each update;
// one from before this ask skips its frame, and its asker would wait
// on an answer that never comes. So an end that doesn't say it
// carries the ask is handed none, and the lane is told as before,
// saying its machine's node couldn't be asked.
#[tokio::test]
async fn an_end_that_doesnt_say_it_carries_the_ask_is_handed_none_and_its_lane_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "e1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0e01", "LANE01"), "e1");

    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (skiff, (mut lines, _writing)) = skiff_linked(dir.path(), &store, &older).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains(
            "it ended, and how is kept on tern, not said to this node: its node couldn't be \
             asked how its session stands; its presence was last written at"
        ),
        "as before, saying its node couldn't be asked: {lane}"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "and the older end is handed nothing it can't read"
    );
}

// A lead's term for this ask, 10 December 2026: an `unknown` told so
// is never counted or worded as a loss anywhere a surface or a
// count reads it. Two places read a lane told: the finding its
// starter is sent, and the line of the node's log that counts them.
#[tokio::test]
async fn an_unknown_told_so_is_never_counted_or_worded_as_a_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "f1", &json!({}));
    booked(dir.path(), "tern", "f2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0f01", "LANE01"), "f1");
    gone_from_tern(&store, ("0f02", "LANE02"), "f2");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let stands = json!({"0f01": {"is": "ended", "since": "2026-12-10T07:00:00Z"},
                        "0f02": {"is": "unknown"}});
    said(&mut writing, &answer(&asked, &stands)).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    // The one tern couldn't say of is asked of once more a settle
    // on, so it is told after the other, in a finding of its own.
    let again = asked_once_more(&skiff, &mut lines).await;
    said(
        &mut writing,
        &answer(&again, &json!({"0f02": {"is": "unknown"}})),
    )
    .await;
    looks_until(&skiff, 12, || told_lost(&store).len() == 2).await;
    let told = told_lost(&store).join("\n");
    let (confirmed, unknown) = (listed(&told, "LANE01"), listed(&told, "LANE02"));
    assert!(
        confirmed.contains("it ended, as tern's node confirms"),
        "the one tern says ended is a loss it confirms: {confirmed}"
    );
    assert!(
        unknown.contains("couldn't say (`unknown`)"),
        "the other is told as one tern couldn't say of: {unknown}"
    );
    for loss in ["confirms", "loss", "lost"] {
        assert!(
            !unknown.contains(loss),
            "and in no word of a loss, `{loss}` among them: {unknown}"
        );
    }
    let counts = "told OAR001 of 1 lanes ended with no end asked, 0 of them confirmed ended by \
                  their machines' nodes and 1 whose nodes didn't say how they stand";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line == counts),
        "and the log counts it among those not confirmed: {said:?}"
    );
}

// A lane on a machine no link reaches, nor rests from, waits on
// nothing: there is no node to ask, so it is told at the look that
// finds it, in the words it was told in before there was an ask,
// and the log counts it as it did.
#[tokio::test]
async fn a_lane_on_a_machine_no_link_reaches_is_told_at_the_look_that_finds_it_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "g1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0g01", "LANE01"), "g1");

    let skiff = started(dir.path(), &store);
    looks_in(&skiff, 0);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told at that look: {told:?}");
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains(
            "it ended, and how is kept on tern, not said to this node; its presence was \
             last written at"
        ),
        "in the words it was told in before: {lane}"
    );
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line == "told OAR001 of 1 lanes ended with no end asked"),
        "and the log counts it as it did, saying nothing of an ask: {said:?}"
    );
}

// An ask is made for a finding that waits on it and for no other. A
// lane with no cell here to tell has none, and neither has one whose
// going has yet to settle, so the machine of each is asked nothing.
#[tokio::test]
async fn a_lane_with_no_cell_here_to_tell_or_yet_to_settle_has_its_machine_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "h1", &json!({"started_by": "OAR009"}));
    booked(dir.path(), "tern", "h2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0h01", "LANE01"), "h1");
    lane_on(&store, ("0h02", "LANE02"), ("tern", "h2"), 2);
    store.remove_presence("0h02", "tern").expect("let go");

    let (skiff, (mut lines, _writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    looks_in(&skiff, 1);
    assert!(handed_nothing(&mut lines).await, "tern is asked of neither");
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and nobody is told of either"
    );
}

/// Stands a presence of the lane `id` under skiff's own name that
/// names skiff, as a store may hold one: while it stands the store
/// takes no other machine's word of the id.
pub(super) fn names_skiff(store: &Memory, (id, address): (&str, &str)) {
    let word = json!({"session": id, "addresses": [address], "groups": [],
                      "state": "idle", "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere(id, "skiff", word);
}

// Our council on a mend that passed such a presence over (000265,
// 10 December 2026): it is no session back, but it keeps the word
// of any machine the lane stands on out of the store, so the lane
// read as back nowhere while it ran, and its going was told. On
// main the presence counts as the session standing, so the going
// is told to nobody for as long as the file stays, and nothing
// takes it away. Only the lane's own machine can say: its node is
// asked, and the going it says ended is told as a loss it confirms.
#[tokio::test]
async fn a_lane_a_word_of_here_shuts_out_is_told_once_its_machines_node_says_it_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "j1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0j01", "LANE01"), "j1");
    names_skiff(&store, ("0j01", "LANE01"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0j01"]}}),
        "tern is asked of it though the word of here stands"
    );
    let ended = json!({"0j01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    said(&mut writing, &answer(&asked, &ended)).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told once: {told:?}");
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains("on tern, held j1,") && lane.contains("it ended, as tern's node confirms"),
        "as a loss tern confirms: {lane}"
    );
    looks_in(&skiff, 2);
    assert_eq!(told_lost(&store).len(), 1, "nor is it told again");
}

// The same council: what that mend told while the lane ran. A lane
// shut out is told on `ended` alone. One its machine says runs is
// hushed as any is; one its machine can't say of, which is told as
// before where the store can show a lane back, is told to nobody
// here, and the log says once why.
#[tokio::test]
async fn a_lane_a_word_of_here_shuts_out_is_told_to_nobody_on_any_word_but_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "k1", &json!({}));
    booked(dir.path(), "tern", "k2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0k01", "LANE01"), "k1");
    gone_from_tern(&store, ("0k02", "LANE02"), "k2");
    names_skiff(&store, ("0k01", "LANE01"));
    names_skiff(&store, ("0k02", "LANE02"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Stands": {"sessions": ["0k01", "0k02"]}}),
        "tern is asked of both"
    );
    let stands = json!({"0k01": {"is": "runs"}, "0k02": {"is": "unknown"}});
    said(&mut writing, &answer(&asked, &stands)).await;
    let hushed = || {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.ends_with("is told as ended to nobody"))
            .collect::<Vec<_>>()
    };
    looks_until(&skiff, 1, || hushed().len() == 2).await;
    looks_in(&skiff, 2);
    looks_in(&skiff, 30);
    let mut said = hushed();
    said.sort();
    assert_eq!(
        said,
        [
            "tern's node didn't say the session 0k02 ended there, and a presence that names \
             this machine keeps any other machine's word of it out, so its lane, held k2, is \
             told as ended to nobody",
            "tern's node says the session 0k01 runs there, so its lane, held k1, is told as \
             ended to nobody",
        ],
        "the log says what hushed each, once"
    );
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and neither is told as ended to anybody"
    );
}

/// The log's lines of a machine's node that said nothing of how
/// lanes stand there, of those whose reason names `session`.
fn said_nothing_of(session: &str) -> Vec<String> {
    let of_it = |line: &String| line.contains("said nothing of how") && line.contains(session);
    crate::lines::said().into_iter().filter(of_it).collect()
}

// The words the log says where a machine's node gave no answer of
// the lanes asked of, none of them shut out: each is told as before
// it was asked. No case held them.
#[tokio::test]
async fn the_log_says_lanes_a_node_gave_no_answer_of_are_each_told_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "v1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0v01", "LANE01"), "v1");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let busy = json!({"ask": asked["ask"], "reply": {"Err": "tern is busy with 0v01"}});
    said(&mut writing, &busy).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    assert_eq!(
        said_nothing_of("0v01"),
        [
            "tern's node said nothing of how the sessions of 1 lanes stand there, so each is \
             told as before it was asked, saying so: tern is busy with 0v01"
        ],
        "the log says so once"
    );
}

// Our council on the page's words for a lane shut out (000278, 10
// December 2026): where its machine's node gave no answer the log
// said of every lane asked of that each is told as before it was
// asked, and a lane shut out is told to nobody. The line counts
// those apart.
#[tokio::test]
async fn the_log_counts_apart_the_lanes_shut_out_that_a_node_gave_no_answer_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "u1", &json!({}));
    booked(dir.path(), "tern", "u2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0u01", "LANE01"), "u1");
    gone_from_tern(&store, ("0u02", "LANE02"), "u2");
    names_skiff(&store, ("0u01", "LANE01"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let busy = json!({"ask": asked["ask"], "reply": {"Err": "tern is busy with 0u01"}});
    said(&mut writing, &busy).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    assert_eq!(
        said_nothing_of("0u01"),
        [
            "tern's node said nothing of how the sessions of 2 lanes stand there, so each is \
             told as before it was asked, saying so, but the 1 of them a presence that names \
             this machine shuts out, told to nobody: tern is busy with 0u01"
        ],
        "the log says which are told and which are not"
    );
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding: {told:?}");
    assert!(
        told[0].contains("- LANE02 on ") && !told[0].contains("- LANE01 on "),
        "of the lane no word of here shuts out alone: {told:?}"
    );
}

// Our council on that mend (000269, 10 December 2026): a hush made
// while the word of here stood outlived it. On main the file kept
// the lane's machine from being asked at all, so once it went the
// going was known anew, settled, and tern's node was asked and its
// answer told. A lane hushed under the file is no different once
// the file is gone: the look that finds it gone knows the going
// anew, and past the settle tern is asked once more and what it
// can't say is told as of any lane.
#[tokio::test]
async fn a_lane_hushed_while_a_word_of_here_shut_it_out_is_asked_anew_once_that_word_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "n1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0n01", "LANE01"), "n1");
    names_skiff(&store, ("0n01", "LANE01"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let unknown = json!({"0n01": {"is": "unknown"}});
    said(&mut writing, &answer(&asked, &unknown)).await;
    let hushed = || {
        (crate::lines::said().iter())
            .any(|line| line.contains("0n01") && line.ends_with("is told as ended to nobody"))
    };
    looks_until(&skiff, 1, hushed).await;

    store.remove_presence("0n01", "skiff").expect("let go");
    looks_in(&skiff, 2);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "the look that finds it gone tells nothing: the going settles anew"
    );
    looks_in(&skiff, 13);
    let again = heard(&mut lines).await;
    assert_eq!(
        again["asked"],
        json!({"Stands": {"sessions": ["0n01"]}}),
        "settled, tern is asked of it once more"
    );
    said(&mut writing, &answer(&again, &unknown)).await;
    // A going known anew is asked of as any is, so an `unknown` has
    // tern asked of it once more a settle on, and that is told.
    let waits = |line: &String| line.contains("0n01") && line.contains("is asked of once more");
    looks_until(&skiff, 13, || crate::lines::said().iter().any(waits)).await;
    looks_in(&skiff, 24);
    let more = heard(&mut lines).await;
    said(&mut writing, &answer(&more, &unknown)).await;
    looks_until(&skiff, 24, || !told_lost(&store).is_empty()).await;
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told once: {told:?}");
    let lane = listed(&told[0], "LANE01");
    assert!(
        lane.contains("on tern, held n1,") && lane.contains("couldn't say (`unknown`)"),
        "as of any lane tern can't say of: {lane}"
    );
}

// Our council on that cure (000272, 10 December 2026): it began
// again the clock of every going such a file hid, one already told
// among them. A telling is kept a day and a loss is told within a
// day of its going being known, so a going told under the file and
// known anew once the file went outlasted its telling: tern was
// asked again and the same loss told the same cell a second time.
// A going passed on as ended while hid keeps the clock it has.
#[tokio::test]
async fn a_lane_told_while_a_word_of_here_shut_it_out_is_told_once_though_that_word_goes() {
    const DAY: i64 = 24 * 60;
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "p1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0p01", "LANE01"), "p1");
    names_skiff(&store, ("0p01", "LANE01"));

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let ended = json!({"0p01": {"is": "ended", "since": "2026-12-10T07:00:00Z"}});
    said(&mut writing, &answer(&asked, &ended)).await;
    looks_until(&skiff, 1, || !told_lost(&store).is_empty()).await;
    // A look under the file once the lane is told, as a node that
    // runs makes many: the going is to stay out of those it hides.
    looks_in(&skiff, 60);
    assert!(
        handed_nothing(&mut lines).await,
        "told, it is asked of no more"
    );

    store.remove_presence("0p01", "skiff").expect("let go");
    // The look that finds the file gone, one past a settle from it,
    // one past the day the telling is kept, and one inside a day of
    // the file's going.
    for minutes in [120, 131, DAY + 10, DAY + 119] {
        looks_in(&skiff, minutes);
        assert!(
            handed_nothing(&mut lines).await,
            "{minutes} minutes on, tern is asked nothing more"
        );
    }
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and its starter was told once: {told:?}");
}
