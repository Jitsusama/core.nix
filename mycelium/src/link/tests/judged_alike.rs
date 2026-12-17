//! The addresses a link reads of a session's presence, each reader
//! against the one list a presence is judged by: what the session
//! answers to and what its presence lists are that list's, so a link
//! hears a session by its newest address and its own as the worker's
//! refusal and the cell's finder do, and by no older one let go.
//!
//! And whose word a name a session here goes by is: a worker beside
//! signs with it only an answer of a session it carried here.

use super::*;
use crate::link::presence::heard::names::may_answer_to;

/// A session whose id ends in the address `OWN`.
const LANE: &str = "20261205-0a1b2c3d4e5f";

/// The address [`LANE`] always has: its id's last eight.
const OWN: &str = "2C3D4E5F";

/// The address [`LANE`] signs its words with, the first it lists.
const SIGNED: &str = "SIGNED";

/// Seventy-two addresses: the one the session signs with first, its
/// own second, where the newest alone would let it go, and seventy
/// older ones oldest first.
fn said() -> Vec<String> {
    let older = (1..=70).map(|n| format!("PAST{n:02}"));
    [SIGNED.to_owned(), OWN.to_owned()]
        .into_iter()
        .chain(older)
        .collect()
}

/// The sixty-four of [`said`] its presence is judged by: the first,
/// its own and the newest sixty-two of the older ones.
fn judged() -> Vec<String> {
    let newest = (9..=70).map(|n| format!("PAST{n:02}"));
    [SIGNED.to_owned(), OWN.to_owned()]
        .into_iter()
        .chain(newest)
        .collect()
}

#[test]
fn a_session_answers_to_the_addresses_its_presence_is_judged_by() {
    // Proves what a link holds a session to answer to is the list its
    // presence is judged by and its id after: of seventy-two the
    // first, its own and the newest, never the first sixty-four nor
    // the first and the newest read without whose list it is.
    let body = json!({"session": LANE, "addresses": said()});

    // The tests' own `names` reads a frame, so the link's is named whole.
    let answers = super::super::names(LANE, &body);

    let mut judged = judged();
    judged.push(LANE.to_owned());
    assert_eq!(answers, judged, "the judged sixty-four, then its id");
}

#[test]
fn a_presence_lists_the_addresses_it_is_judged_by() {
    // Proves a presence lists, as a link asks it, the addresses it is
    // judged by in either case: the newest past the first sixty-four
    // and its own, which the newest alone would let go, and no older
    // one let go, nor its session's id.
    let presence = store::Presence {
        session: LANE.to_owned(),
        body: Arc::new(json!({"session": LANE, "addresses": said()})),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    };

    let listed = |name: &str| lists(&presence, name);

    assert!(listed(SIGNED), "the one it signs with");
    assert!(listed("PAST70"), "its newest, the 72nd it lists");
    assert!(listed("past09"), "the oldest kept, in lower case");
    assert!(listed(&OWN.to_lowercase()), "its own, the 2nd");
    assert!(!listed("PAST08"), "the newest let go");
    assert!(!listed("PAST01"), "the oldest, among the first 64");
    assert!(!listed(LANE), "its id is no address it lists");
}

#[test]
fn the_addresses_kept_are_the_first_its_own_and_the_newest_at_each_count() {
    // Proves the one rule a presence is judged by and a room's row is
    // cut by keeps, at each count, the first address a session lists,
    // its own and the newest of the rest, and under a count of two
    // those two all the same. Council 000177 (F4, F9, F14): the rule
    // took a count and no case held it but through its two callers.
    let said = said();
    let all: Vec<&str> = said.iter().map(String::as_str).collect();
    let kept = |most: usize| forage::kept_of(LANE, &all, most);

    for most in [0, 1, 2] {
        assert_eq!(
            kept(most),
            [SIGNED, OWN],
            "at {most}: other than the two kept whatever the count"
        );
    }
    assert_eq!(
        kept(8),
        [
            SIGNED, OWN, "PAST65", "PAST66", "PAST67", "PAST68", "PAST69", "PAST70"
        ],
        "at eight: other than the first, its own and the newest six"
    );
    assert_eq!(
        kept(64),
        judged(),
        "at sixty-four: other than what a presence is judged by"
    );
    assert_eq!(kept(72), all, "at as many as it lists: one is let go");
}

/// A presence of [`LANE`] that lists `addresses`, as tern says it.
fn lane_listing(addresses: &Value) -> store::Presence {
    store::Presence {
        session: LANE.to_owned(),
        body: Arc::new(json!({"session": LANE, "addresses": addresses})),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    }
}

#[test]
fn a_presence_may_answer_to_a_name_only_where_it_says_it() {
    // Proves what is asked of a presence before its names are built
    // says yes wherever they could hold the name, in either case, and
    // no only where they can't: the names are its id and some of what
    // it lists, so one listed that is let go past the sixty-four is a
    // yes, which the names built then settle.
    let lane = lane_listing(&json!(said()));
    let may = |name: &str| may_answer_to(&lane, &[name.to_owned()]);

    assert!(may(LANE), "its id");
    assert!(may(&LANE.to_uppercase()), "its id in upper case");
    assert!(may("past70"), "an address it lists, in lower case");
    assert!(may("PAST01"), "one it lists and is judged by no more");
    assert!(!may("OTHER1"), "an address it never lists");
    assert!(
        !may_answer_to(&lane, &[]),
        "no name is asked of it, so it answers to none"
    );
    let unlisted = lane_listing(&json!("SIGNED"));
    assert!(
        !may_answer_to(&unlisted, &[SIGNED.to_owned()]),
        "its addresses are no list, so it lists none"
    );
    assert!(
        may_answer_to(&unlisted, &[LANE.to_owned()]),
        "its id all the same"
    );
}

/// Whether `store` keeps a presence of `session`.
fn keeps(store: &Memory, session: &str) -> bool {
    store.presences().iter().any(|one| one.session == session)
}

#[tokio::test]
async fn a_workers_presence_that_shares_no_name_builds_the_names_of_no_session_standing() {
    // Proves a worker's presence is held against the sessions that
    // stand elsewhere with the names of none of them built where it
    // shares none: a working lane says its presence every few
    // seconds, and each one built the names of every session a node
    // knows of.
    let skiff = Memory::default();
    skiff.start_here(
        "here01",
        json!({"session": "here01", "addresses": ["HERE01"]}),
        true,
    );
    let osprey = json!({"session": "ospr01", "addresses": ["OSPREY"]});
    skiff
        .put_presence("ospr01", "osprey", &osprey)
        .expect("osprey's session is kept");
    let (_skiff_end, _far_reading, mut far_writing) = tern_heard(&skiff).await;

    says(&mut far_writing, &[planted("lane", "LANE01")]).await;
    until(&skiff, |store| keeps(store, "lane")).await;

    let built = built::taken("answers");
    assert_eq!(
        built, 0,
        "the lane shares a name with neither session standing, and the names of {built} \
         were built to know it"
    );
}

/// The addresses `store` keeps `session` listing, none where it
/// keeps no presence of it.
fn kept_listing(store: &Memory, session: &str) -> Option<Value> {
    let presences = store.presences();
    let kept = presences.iter().find(|one| one.session == session)?;
    kept.body.get("addresses").cloned()
}

/// Skiff's end of a link, and the far end's two halves.
type Linked = (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
);

/// A link skiff hears tern over as a worker, which has said hello,
/// its Have and a first session, kept: what the first word built is
/// counted to none.
async fn tern_heard(skiff: &Memory) -> Linked {
    let worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, have, planted("first", "FIRST1")]).await;
    until(skiff, |store| keeps(store, "first")).await;
    // What the first word built is not the lane's.
    built::taken("answers");
    (end, far_reading, far_writing)
}

#[tokio::test]
async fn a_workers_presence_builds_the_names_of_no_session_that_holds_none_of_its_names() {
    // Proves a worker's presence is held only against the sessions
    // that go by one of its names: a session elsewhere that lists
    // the lane's address among those it is judged by no more holds
    // it against nobody, and each presence the lane said built that
    // session's names to find it so. The link asks who goes by each
    // of the lane's few names of what the node's links keep of the
    // presences, which reads no session that goes by none.
    let skiff = Memory::default();
    let mut lists = said();
    lists[2] = "LANE01".to_owned();
    let osprey = json!({"session": LANE, "addresses": lists});
    skiff
        .put_presence(LANE, "osprey", &osprey)
        .expect("osprey's session is kept");
    let (_skiff_end, _far_reading, mut far_writing) = tern_heard(&skiff).await;

    says(&mut far_writing, &[planted("lane", "LANE01")]).await;
    until(&skiff, |store| keeps(store, "lane")).await;

    let built = built::taken("answers");
    assert_eq!(
        built, 0,
        "osprey's session lists the lane's address and is judged by it no more, so it \
         holds it against nobody, and the names of {built} were built to know it"
    );
    assert_eq!(
        kept_listing(&skiff, "lane"),
        Some(json!(["LANE01"])),
        "the lane is kept with the address no session holds against it"
    );
}

#[tokio::test]
async fn a_name_two_lanes_of_a_worker_share_is_taken_off_one_a_session_here_comes_to_hold() {
    // Proves a name is judged by who goes by it apart from the
    // worker's own sessions: two lanes of tern's that list one
    // address are each kept with it, since neither is another
    // machine's, and once a session here holds that address the
    // next word of a lane is kept without it, though tern's two
    // still go by it.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = tern_heard(&skiff).await;
    let shared = Some(json!(["SHARED"]));
    let lanes = [planted("lane-a", "SHARED"), planted("lane-b", "SHARED")];
    says(&mut far_writing, &lanes).await;
    until(&skiff, |store| keeps(store, "lane-b")).await;
    assert_eq!(
        kept_listing(&skiff, "lane-a"),
        shared,
        "tern's first lane is kept with the address"
    );
    assert_eq!(
        kept_listing(&skiff, "lane-b"),
        shared,
        "tern's second is kept with it too: only tern's own go by it"
    );

    skiff.start_here(
        "here01",
        json!({"session": "here01", "addresses": ["SHARED"]}),
        true,
    );
    says(&mut far_writing, &[planted("lane-a", "SHARED")]).await;

    until(&skiff, |store| {
        kept_listing(store, "lane-a") == Some(json!([]))
    })
    .await;
    assert_eq!(
        kept_listing(&skiff, "lane-b"),
        shared,
        "the lane that said nothing since is kept as it last spoke"
    );
}

/// The name lane-0 goes by: it was carried from wren to skiff, both
/// workers, and lives on skiff now.
const CARRIED_AS: &str = "7ARV2T";

/// Wren, a worker beside skiff that the key its link came in by
/// proved.
const PROVED_BESIDE: Far = Far {
    proved: true,
    ..SIBLING
};

/// A time `ms` from now, as a hold says when it started.
fn started(ms: i64) -> String {
    let at = jiff::Timestamp::now().as_millisecond() + ms;
    jiff::Timestamp::from_millisecond(at)
        .expect("a time")
        .to_string()
}

/// Lays in `dir`'s folder of holds the one skiff's node started
/// `since` for lane-0's arrival, as carried from `from`.
fn holds_an_arrival_from(dir: &std::path::Path, from: &str, since: &str) {
    let held = dir.join("held");
    std::fs::create_dir_all(&held).expect("the held folder");
    let laid = json!({
        "id": "a221fed0",
        "command": arrival(from, "skiff", "lane-0").command,
        "folder": dir,
        "holder": std::process::id(),
        "pid": 4242,
        "since": since,
    });
    std::fs::write(held.join("a221fed0.json"), laid.to_string()).expect("the hold is kept");
    std::fs::write(held.join("a221fed0.sock"), "").expect("its socket stands");
}

/// Whether skiff, a worker, keeps a word `far` says signed
/// [`CARRIED_AS`], which lane-0 here goes by: an answer where
/// `answers`, and lane-0 held as an arrival from `arrived_from`,
/// where a hold says one, started a minute after the word was
/// signed. Skiff has taken a later word of wren's own session by
/// then, so it has judged this one.
async fn keeps_a_word_signed_as_lane_0(
    far: Far,
    arrived_from: Option<&str>,
    answers: bool,
) -> bool {
    let arrived = arrived_from.map(|from| (from, started(60_000)));
    keeps_a_word_of_lane_0_held(far, arrived, answers).await
}

/// As [`keeps_a_word_signed_as_lane_0`], with lane-0 held as
/// `arrived` says: the machine it arrived from and when the hold of
/// its arrival started.
async fn keeps_a_word_of_lane_0_held(
    far: Far,
    arrived: Option<(&str, String)>,
    answers: bool,
) -> bool {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let lane = json!({"session": "lane-0", "addresses": [CARRIED_AS]});
    skiff.start_here("lane-0", lane, true);
    if let Some((from, since)) = &arrived {
        holds_an_arrival_from(dir.path(), from, since);
    }
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), far).await;
    let (word, after) = (recent(0, CARRIED_AS, 0), recent(0, "wren-1", 1));
    let mut body = json!({"id": word, "from": CARRIED_AS, "to": ["@20KSI7"], "text": "so"});
    if answers {
        body["re"] = json!("asked");
    }
    let said = Frame::Message {
        id: word.clone(),
        body,
        path: Vec::new(),
    };
    let wrens_own = [reached_by("wren-1", &[]), signed(&after, "wren-1")];
    says(&mut writing, &[said]).await;
    says(&mut writing, &wrens_own).await;
    until(&skiff, |store| store.message(&after).is_some()).await;
    skiff.message(&word).is_some()
}

// A worker says what it likes, and a name a session here goes by is
// that session's: a worker beside signs a word with it only as an
// answer of a session this node's own hold says arrived from that
// worker, over a link that proved the worker. Each other word signed
// so is refused, as every one was.
#[tokio::test]
async fn a_worker_beside_signs_no_word_as_a_session_here_but_an_answer_of_one_it_carried_here() {
    assert!(
        !keeps_a_word_signed_as_lane_0(PROVED_BESIDE, None, true).await,
        "wren's answer signed as lane-0 was kept, where no hold here says lane-0 arrived \
         from anywhere"
    );
    assert!(
        !keeps_a_word_signed_as_lane_0(PROVED_BESIDE, Some("gull"), true).await,
        "wren's answer signed as lane-0 was kept, where skiff's hold says lane-0 arrived \
         from gull"
    );
    assert!(
        !keeps_a_word_signed_as_lane_0(PROVED_BESIDE, Some("wren"), false).await,
        "wren's word signed as lane-0 was kept, where it answers nothing"
    );
    assert!(
        !keeps_a_word_signed_as_lane_0(SIBLING, Some("wren"), true).await,
        "wren's answer signed as lane-0 was kept over a link nothing proved wren by"
    );
}

// Lane-0 answered a question on wren and was carried to skiff with
// no machine between that kept its lines. Skiff's own hold says the
// session arrived from wren, so wren's word of the answer is kept:
// refused, lane-0 held its questions here and none of its answers.
#[tokio::test]
async fn an_answer_of_a_session_carried_here_is_taken_from_the_worker_it_left() {
    assert!(
        keeps_a_word_signed_as_lane_0(PROVED_BESIDE, Some("wren"), true).await,
        "wren's answer signed as lane-0 was refused, where skiff's own hold says lane-0 \
         arrived from wren, the link proved wren and the word answers something"
    );
}

// A session carried here gave on the worker it left only what it
// said before this node started the hold of its arrival. A word
// that worker signs with its name and stamps later is one the
// session never gave there: any session on that worker could lay
// it, for as long as the hold runs.
#[tokio::test]
async fn an_answer_stamped_after_its_sayer_arrived_here_is_no_word_of_the_worker_it_left() {
    let arrived = Some(("wren", started(-60_000)));
    assert!(
        !keeps_a_word_of_lane_0_held(PROVED_BESIDE, arrived, true).await,
        "wren's answer signed as lane-0 was kept, where its id says it was sent a minute \
         after skiff's node started the hold of lane-0's arrival from wren"
    );
}

/// Whether an answer lane-1 gave on skiff, a worker, for osprey's
/// session goes to `far` once a session `far` says is reached by
/// the name lane-1 signed it with, up to a line said after it.
async fn an_answer_goes_after_its_sayer_to(far: Far) -> bool {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff
        .put_presence(
            "osprey-1",
            "osprey",
            &json!({"session": "osprey-1", "addresses": ["20KSI7"]}),
        )
        .expect("osprey's session is kept");
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), far).await;
    says(&mut writing, &[reached_by("lane-1", &[CARRIED_AS])]).await;
    until(&skiff, |store| keeps(store, "lane-1")).await;
    let (answer, later) = (recent(0, CARRIED_AS, 0), recent(0, CARRIED_AS, 1));
    skiff.send_here(
        &answer,
        json!({"id": answer, "from": CARRIED_AS, "to": ["@20KSI7"], "re": "asked"}),
    );
    super::said(&skiff, &later, "#nobody");
    let heard = heard_until(&mut lines, |frame| message_of(frame, &later)).await;
    heard.iter().any(|frame| message_of(frame, &answer))
}

// A worker tells of no session but its own, so the session a proved
// worker beside says is reached by a name lives there: the answers
// it gave here go after it, as they do to a worker this end reached
// by its way in.
#[tokio::test]
async fn an_answer_follows_its_sayer_to_a_proved_worker_beside() {
    assert!(
        an_answer_goes_after_its_sayer_to(PROVED_BESIDE).await,
        "an answer lane-1 gave on skiff stayed there, where wren, a proved worker beside, \
         says lane-1 lives on it by the name that signed the answer"
    );
}

// Over a link nothing proved the far end by, a worker beside may
// say a session it only heard of, and an answer sent after such a
// word went to a machine its sayer never lived on.
#[tokio::test]
async fn an_answer_follows_its_sayer_to_no_worker_beside_that_nothing_proved() {
    assert!(
        !an_answer_goes_after_its_sayer_to(SIBLING).await,
        "an answer lane-1 gave on skiff followed it to wren, which nothing proved"
    );
}
