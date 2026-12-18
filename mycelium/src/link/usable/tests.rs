use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::store::{Presence, Reading};

mod held;
mod moved;
mod node_said;

/// When each case judges, past every mark its presences carry.
const NOW: i64 = 1_796_321_306_621;

impl Lives {
    /// Where the sessions of `presences` live at `now`, those `there`
    /// sent standing for a link's far end, a `worker` or not, built
    /// for the one case that asks.
    fn of(presences: &[Presence], there: &str, worker: bool, now: i64) -> Self {
        Self::among(Arc::new(Known::of(presences, now)), there, worker)
    }

    /// Whether the far end can use `body`, as [`Lives::judged`] says,
    /// for the cases below, which keep nothing of it.
    fn use_for(&self, body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> bool {
        self.judged(body, earlier).0
    }
}

fn presence(session: &str, elsewhere: Option<&str>, body: Value) -> Presence {
    Presence {
        session: session.to_owned(),
        body: Arc::new(body),
        elsewhere: elsewhere.map(str::to_owned),
        lives: true,
        unreachable_since: None,
    }
}

/// Where kestrel's, osprey's and this machine's sessions live, as a
/// link to kestrel, a `worker` or not, judges them.
fn lives_as(worker: bool) -> Lives {
    Lives::of(
        &[
            presence(
                "kestrel-1",
                Some("kestrel"),
                json!({"addresses": ["20KSI7"], "groups": ["#quest/root/4uhc5q"]}),
            ),
            presence(
                "osprey-1",
                Some("osprey"),
                json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
            ),
            presence("here-1", None, json!({"addresses": ["7ARV2T"]})),
        ],
        "kestrel",
        worker,
        NOW,
    )
}

fn lives() -> Lives {
    lives_as(true)
}

#[test]
fn a_message_goes_where_a_peer_it_names_lives_or_none_is_known() {
    // Proves a message is used where its addressee or a member of its
    // group lives, or, over a link not a worker's, where it names a
    // peer known nowhere, and not where every peer it names lives
    // elsewhere.
    let lives = lives();
    let passing = lives_as(false);
    let none = |_: &str| None;

    assert!(lives.use_for(&json!({"to": ["@20ksi7"]}), none));
    assert!(lives.use_for(&json!({"to": ["#quest/4uhc5q"]}), none));
    assert!(lives.use_for(&json!({"to": ["#quest/root"]}), none));
    assert!(passing.use_for(&json!({"to": ["@CIJMZQ"]}), none));
    assert!(passing.use_for(&json!({"to": ["@16V6F4", "@CIJMZQ"]}), none));
    assert!(!lives.use_for(&json!({"to": ["@16V6F4"]}), none));
    assert!(!lives.use_for(&json!({"to": ["@7ARV2T", "#harness"]}), none));
}

#[test]
fn a_group_is_judged_only_over_a_link_to_a_worker() {
    // Proves a message for a group whose only known member lives on
    // osprey still goes to kestrel when kestrel is no worker, since it
    // may pass it on to members never heard of here, and is held back
    // from kestrel only as a worker; an address is judged either way.
    let unknown = |_: &str| None;
    let node = lives_as(false);
    let worker = lives_as(true);

    assert!(node.use_for(&json!({"to": ["#harness"]}), unknown));
    assert!(!worker.use_for(&json!({"to": ["#harness"]}), unknown));
    assert!(!node.use_for(&json!({"to": ["@16V6F4"]}), unknown));
}

#[test]
fn a_worker_is_sent_no_message_for_a_peer_no_presence_names() {
    // Proves a message for a peer no presence names is held back from
    // a worker, which passes no message on, and still goes to a far
    // end that may. Sent to workers too, each peer that ended, or
    // whose presence was gone for a moment, had its last hour of
    // messages sent over every room's link: 146 to each room for one
    // peer in one minute on 5 December.
    let unknown = |_: &str| None;
    let node = lives_as(false);
    let worker = lives_as(true);

    assert!(node.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
    assert!(!worker.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
    assert!(!worker.use_for(&json!({"to": ["@16V6F4", "@CIJMZQ"]}), unknown));
    assert!(worker.use_for(&json!({"to": ["@20KSI7", "@CIJMZQ"]}), unknown));
    assert!(worker.use_for(&json!({"to": ["@CIJMZQ", "@20KSI7"]}), unknown));
    assert!(worker.use_for(&json!({"to": ["@CIJMZQ", "#nobody"]}), unknown));

    // A session the worker sent that says the address, as one its
    // presence lists or as its own id, is reached by it there,
    // whatever was kept of its presence; one known elsewhere isn't.
    let said = [
        Reached::said("lane-1", &json!({"addresses": ["cijmzq", "16V6F4"]})),
        Reached::said("lane-2", &json!({})),
    ];
    let heard = lives_as(true).hearing(&said);
    assert!(heard.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
    assert!(heard.use_for(&json!({"to": ["@lane-2"]}), unknown));
    assert!(!heard.use_for(&json!({"to": ["@LANE-3"]}), unknown));
    assert!(!heard.use_for(&json!({"to": ["@16V6F4"]}), unknown));
    let answers = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));
    assert!(worker.use_for(&json!({"to": ["@CIJMZQ"], "re": "asked"}), answers));
}

// The owner's ruling with #891's go: a worker's session may list
// no peer's own group, so none was ever named over a worker's link
// and a word sent to one, known nowhere as a group, went to every
// worker there is, as a word to a peer no presence names did until
// it was held back. It is that peer's address spelled another way.
#[test]
fn a_peers_own_group_goes_to_a_worker_only_where_its_address_would() {
    let none = |_: &str| None;
    let to = |target: &str| json!({"to": [target]});
    let worker = lives_as(true);

    // Where a session of the worker's is that peer, however the
    // group is spelled, and one under it too.
    for there in ["#peer/20ksi7", "#Peer.20KSI7", "#peer/20ksi7/notes"] {
        assert!(worker.use_for(&to(there), none), "{there}");
    }
    // Not where the peer lives elsewhere, nor where no presence
    // names it and no session of the worker's says it is that peer.
    for elsewhere in [
        "#peer/16v6f4",
        "#PEER.16V6F4",
        "#peer/16v6f4/notes",
        "#peer/cijmzq",
        "#peer.cijmzq.notes",
    ] {
        assert!(!worker.use_for(&to(elsewhere), none), "{elsewhere}");
    }
    // A session the worker sent that says the address is reached
    // by the group as it is by the address, whatever was kept of it.
    let names = json!({"addresses": ["cijmzq", "16V6F4"]});
    let said = [Reached::said("lane-1", &names)];
    let heard = lives_as(true).hearing(&said);
    assert!(heard.use_for(&to("#peer/cijmzq"), none));
    assert!(heard.use_for(&to("#peer/lane-1"), none), "its own id");
    assert!(!heard.use_for(&to("#peer/16v6f4"), none), "known elsewhere");
    // It answers a message from there, as a word to an address may.
    let answers = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));
    let answer = json!({"to": ["#peer/cijmzq"], "re": "asked"});
    assert!(worker.use_for(&answer, answers));
    // One held back leaves the rest it is sent to still judged.
    let both = |one: &str, other: &str| json!({"to": [one, other]});
    assert!(worker.use_for(&both("#peer/16v6f4", "@20KSI7"), none));
    assert!(worker.use_for(&both("#peer/cijmzq", "#nobody"), none));
    assert!(!worker.use_for(&both("#peer/16v6f4", "#harness"), none));

    // The group of every peer, named alone, is no one peer's: it
    // goes as a group known nowhere does. So does a word that names
    // no peer after it.
    for every in ["#peer", "#peer/", "#peer//notes"] {
        assert!(worker.use_for(&to(every), none), "{every}");
    }
    // Another link may pass it on, so there it goes as any group,
    // one of a peer known elsewhere too, whose address is held.
    assert!(lives_as(false).use_for(&to("#peer/cijmzq"), none));
    assert!(lives_as(false).use_for(&to("#peer/16v6f4"), none));
    assert!(!lives_as(false).use_for(&to("@16V6F4"), none));
}

#[test]
fn what_a_session_says_it_is_reached_by_is_what_its_presence_is_judged_by() {
    // Proves a session's word counts for its own id, the address
    // it always has and the addresses its presence is judged by,
    // those spelled as an address and 64 of them at most, the
    // first and of the rest those it lists last, and
    // for nothing else it lists: a link holds what each of a
    // worker's sessions said for as long as it lives, a presence
    // may list as many names as a frame holds, and a name past
    // those judged was named in no refusal and kept in no
    // presence, yet took mail (our council, 5 December 2026). Its
    // own address is listed last, after each quest it was on, so
    // it counts however many come before it. Until 11 December
    // 2026 the first 64 counted, so one that listed more was not
    // reached by its newest.
    let session = "20261205-0a1b2c3d4e5f";
    let mut many = vec!["not an address".to_owned()];
    many.extend((0..2000).map(|n| format!("addr{n:04}")));
    many.push("2c3d4e5f".to_owned());
    let Reached(counted) = Reached::said(session, &json!({"addresses": many}));
    assert_eq!(
        counted.len(),
        65,
        "its id and 64 addresses are counted for one session"
    );
    assert!(
        ["20261205-0A1B2C3D4E5F", "ADDR0000", "ADDR1938", "ADDR1999"]
            .iter()
            .all(|name| counted.contains(*name)),
        "its own id, the first address it lists and the 62 it lists last count"
    );
    assert!(
        counted.contains("2C3D4E5F"),
        "its own address counts, wherever it is listed"
    );
    let Reached(unlisted) = Reached::said(session, &json!({"addresses": ["addr0000"]}));
    assert!(
        !unlisted.contains("2C3D4E5F"),
        "one that doesn't list its own address isn't reached by it"
    );
    assert!(
        !counted.contains("NOT AN ADDRESS"),
        "one no address is spelled as counts for nothing"
    );
    assert!(
        !counted.contains("ADDR0001") && !counted.contains("ADDR1937"),
        "one older than the 64 counts for nothing"
    );
}

#[test]
fn a_message_whose_addressing_cant_be_judged_goes() {
    // Proves a message with no targets, or one that isn't an address
    // or a group, is taken as usable anywhere.
    let lives = lives();
    let none = |_: &str| None;

    assert!(lives.use_for(&json!({"text": "no one named"}), none));
    assert!(lives.use_for(&json!({"to": []}), none));
    assert!(lives.use_for(&json!({"to": ["@16V6F4", "person"]}), none));
    assert!(lives.use_for(&json!({"to": [7]}), none));
    assert!(lives.use_for(&json!({"to": ["@"]}), none));
    assert!(lives.use_for(&json!({"to": ["#"]}), none));
}

#[test]
fn an_answer_goes_where_what_it_answers_came_from() {
    // Proves a message answering one from a peer there is used there,
    // though it is sent to a peer elsewhere.
    let lives = lives();
    let earlier = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));

    assert!(lives.use_for(&json!({"to": ["@16V6F4"], "re": "asked"}), earlier));
    assert!(!lives.use_for(&json!({"to": ["@16V6F4"], "re": "other"}), earlier));
}

/// Where the sessions live once this machine's own has moved to
/// kestrel, a worker, as a link to kestrel judges them.
fn lives_once_moved() -> Lives {
    Lives::of(
        &[
            presence(
                "kestrel-1",
                Some("kestrel"),
                json!({"addresses": ["20KSI7"]}),
            ),
            presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]})),
            presence("here-1", Some("kestrel"), json!({"addresses": ["7ARV2T"]})),
        ],
        "kestrel",
        true,
        NOW,
    )
}

/// `lives`, judging as a link does whose end reached the far end as
/// a worker: an answer follows its sender there.
fn following(lives: Lives) -> Lives {
    lives.following(true)
}

/// Whether `lives` has `body` go for nothing but that its own
/// sender lives at the far end.
fn for_its_sender_alone(lives: &Lives, body: &Value, asked: Option<&str>) -> bool {
    lives.for_its_sender_alone(body, |_| asked.map(|from| json!({"from": from})))
}

/// An answer 7ARV2T gave to a question of 16V6F4, osprey's.
fn answer() -> Value {
    json!({"from": "7arv2t", "to": ["@16V6F4"], "re": "asked"})
}

// Only an answer follows its sender. A message that answers none
// is no word a node counts against a question, so it stays held
// back from where its sender lives, as any other for a peer
// elsewhere is.
#[test]
fn a_message_that_answers_none_does_not_follow_its_sender() {
    let said = json!({"from": "7ARV2T", "to": ["@16V6F4"]});
    let moved = following(lives_once_moved());
    assert!(!moved.use_for(&said, |_| None), "of no use to kestrel");
    assert!(
        !for_its_sender_alone(&moved, &said, None),
        "nor sent for its sender alone"
    );
}

// An answer follows its sender only where the link says it does. Over
// any other, the far end's presences may be ones it only told of, and
// an answer sent after them went back the way it came.
#[test]
fn an_answer_follows_its_sender_over_no_link_that_does_not_say_so() {
    let asked = |id: &str| (id == "asked").then(|| json!({"from": "16V6F4"}));
    let moved = lives_once_moved();
    assert!(!moved.use_for(&answer(), asked), "of no use over it");
    assert!(
        !for_its_sender_alone(&moved, &answer(), Some("16V6F4")),
        "nor sent for its sender alone"
    );
}

// It follows its sender to the far end and to no third machine: one
// whose sender lives on osprey is of no more use to kestrel for that.
#[test]
fn an_answer_does_not_follow_a_sender_that_lives_on_a_third_machine() {
    let said = json!({"from": "16V6F4", "to": ["@7ARV2T"], "re": "asked"});
    let lives = following(lives_as(true));
    assert!(!lives.use_for(&said, |_| None), "of no use to kestrel");
    assert!(
        !for_its_sender_alone(&lives, &said, None),
        "nor sent for its sender alone"
    );
}

// A sender past the longest a link keeps is no address a session
// lists, so nothing is kept of it and its answer follows nobody,
// though a presence the far end sent spells the same.
#[test]
fn an_answer_signed_past_the_longest_kept_follows_nobody() {
    let long = "A".repeat(MOST_FROM + 1);
    let lives = following(Lives::of(
        &[presence(
            "kestrel-1",
            Some("kestrel"),
            json!({"addresses": [long]}),
        )],
        "kestrel",
        true,
        NOW,
    ));
    let said = json!({"from": long, "to": ["@16V6F4"], "re": "asked"});
    assert!(!lives.use_for(&said, |_| None), "it follows nobody");
}

// A session answers a question from a peer on another machine and
// then moves to kestrel. The question, sent to it, goes where it now
// lives; unless its answer goes there too, kestrel's node counts the
// question as one the session still owes an answer. The answer goes
// by what was kept of it, and judged whole it goes ahead of any read
// for what it answers.
#[test]
fn an_answer_goes_where_its_own_sender_comes_to_live() {
    let asked = |id: &str| (id == "asked").then(|| json!({"from": "16V6F4"}));
    let (usable, aim) = following(lives_as(true)).judged(&answer(), asked);
    assert!(!usable, "held back while its sender lives here");
    let mut aim = aim.expect("what it is judged by is kept");

    let moved = following(lives_once_moved());
    assert!(
        moved.aimed(&mut aim, |_| None),
        "sent by what was kept of it once its sender lives there"
    );
    let read = std::cell::Cell::new(false);
    let (usable, _) = moved.judged(&answer(), |_| {
        read.set(true);
        None
    });
    assert!(usable, "and judged whole");
    assert!(!read.get(), "with no read for what it answers");
}

// A worker's presence may be kept without its address, or not kept,
// while its session hears that address on its machine. An answer
// follows a sender no presence names once a session the far end sent
// says it is reached by that address, as one sent to it does, and
// never while a presence elsewhere names it.
#[test]
fn an_answer_follows_a_sender_a_session_there_says_it_is() {
    let said = [Reached::said("lane-1", &json!({"addresses": ["7ARV2T"]}))];
    let ospreys = presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]}));
    let unnamed = Lives::of(&[ospreys], "kestrel", true, NOW);
    assert!(
        following(unnamed.hearing(&said)).use_for(&answer(), |_| None),
        "one whose sender no presence names goes once a session there says the name"
    );
    assert!(
        !following(lives_as(true).hearing(&said)).use_for(&answer(), |_| None),
        "and not while a session elsewhere holds it"
    );
}

// An answer that goes for its sender's sake alone is told apart, so
// a link notes it as held at the far end and its sender is still
// told where it reached nobody it was for. One a peer there is sent,
// or that answers a peer there, goes for that and is noted as sent.
#[test]
fn an_answer_that_goes_for_its_sender_alone_is_told_apart() {
    let moved = following(lives_once_moved());
    assert!(
        for_its_sender_alone(&moved, &answer(), Some("16V6F4")),
        "for a peer elsewhere, answering a peer elsewhere"
    );
    assert!(
        for_its_sender_alone(&moved, &answer(), None),
        "or answering one this machine doesn't hold"
    );
    let theirs = json!({"from": "7ARV2T", "to": ["@20KSI7"], "re": "asked"});
    assert!(
        !for_its_sender_alone(&moved, &theirs, Some("16V6F4")),
        "one sent to a peer there goes for that peer"
    );
    assert!(
        !for_its_sender_alone(&moved, &answer(), Some("20KSI7")),
        "and one that answers a peer there goes for that"
    );
}

// What a link keeps of an answer it holds back counts its sender's
// bytes, so the most a link keeps stays what it says. A sender past
// the longest kept is no address a session lists, and none is kept
// of a message that answers nothing, which its sender moves nowhere.
#[test]
fn an_answers_aim_weighs_the_sender_it_keeps() {
    let weight = |body: &Value| {
        let (_, aim) = lives().judged(body, |_| None);
        aim.map(|aim| aim.weight())
    };
    let bare = weight(&json!({"to": ["@16V6F4"], "re": "asked"}));
    assert!(bare.is_some(), "an aim is kept of one held back");
    let sent = weight(&json!({"from": "7ARV2T", "to": ["@16V6F4"], "re": "asked"}));
    assert_eq!(sent, bare.map(|bare| bare + 6), "six bytes of sender");
    let longest = "A".repeat(MOST_FROM);
    let kept = weight(&json!({"from": longest, "to": ["@16V6F4"], "re": "asked"}));
    let most = bare.map(|bare| bare + MOST_FROM);
    assert_eq!(kept, most, "the longest is kept");
    let long = "A".repeat(MOST_FROM + 1);
    let unkept = weight(&json!({"from": long, "to": ["@16V6F4"], "re": "asked"}));
    assert_eq!(unkept, bare, "a sender too long is not kept");
    let plain = weight(&json!({"to": ["@16V6F4"]}));
    assert!(plain.is_some(), "an aim is kept of one that answers none");
    let unanswering = weight(&json!({"from": "7ARV2T", "to": ["@16V6F4"]}));
    assert_eq!(unanswering, plain, "and none of its sender");
}

#[test]
fn a_peer_whose_machine_no_link_reaches_lives_nowhere_known() {
    // Proves a message for a peer on a machine out of reach still goes
    // over a link that may carry it there, as though no presence named
    // the peer, while one reached is judged as ever; a worker, which
    // carries nothing on, is sent neither.
    let mut unreached = presence(
        "osprey-1",
        Some("osprey"),
        json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
    );
    unreached.unreachable_since = Some(1_793_046_604_647);
    let reached = presence("tern-1", Some("tern"), json!({"addresses": ["2AF2DH"]}));
    let known = [unreached, reached];
    let lives = Lives::of(&known, "kestrel", false, NOW);
    let worker = Lives::of(&known, "kestrel", true, NOW);
    let none = |_: &str| None;

    assert!(lives.use_for(&json!({"to": ["@16V6F4"]}), none));
    assert!(lives.use_for(&json!({"to": ["#harness"]}), none));
    assert!(!lives.use_for(&json!({"to": ["@2AF2DH"]}), none));
    assert!(!worker.use_for(&json!({"to": ["@16V6F4"]}), none));
    assert!(worker.use_for(&json!({"to": ["#harness"]}), none));
}

#[test]
fn a_peer_whose_machine_is_linking_again_still_lives_where_it_was() {
    // Proves a peer on a machine out of reach for less than
    // UNREACHED_STILL_COUNTS, as every machine is just after a node
    // starts again, still counts on that machine, so what is held back
    // for it stays held back from kestrel; at the limit it is gone.
    let unreached = |since: i64| {
        let mut osprey = presence(
            "osprey-1",
            Some("osprey"),
            json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
        );
        osprey.unreachable_since = Some(since);
        osprey
    };
    let none = |_: &str| None;
    let just = Lives::of(&[unreached(NOW - 9_000)], "kestrel", false, NOW);
    assert!(!just.use_for(&json!({"to": ["@16V6F4"]}), none));
    let lent = Lives::of(&[unreached(NOW - 9_000)], "kestrel", true, NOW);
    assert!(!lent.use_for(&json!({"to": ["#harness"]}), none));

    let since = NOW - UNREACHED_STILL_COUNTS;
    let gone = Lives::of(&[unreached(since)], "kestrel", false, NOW);
    assert!(gone.use_for(&json!({"to": ["@16V6F4"]}), none));
}

#[test]
fn a_spelling_that_folds_into_another_address_hears_nothing_of_it() {
    // Proves an address is folded as ASCII alone: kestrel spelling
    // osprey's address with a long s, which Unicode upper cases to S,
    // is sent none of osprey's words.
    let lives = Lives::of(
        &[
            presence(
                "kestrel-1",
                Some("kestrel"),
                json!({"addresses": ["\u{17f}AK9FZ"]}),
            ),
            presence("osprey-1", Some("osprey"), json!({"addresses": ["SAK9FZ"]})),
        ],
        "kestrel",
        true,
        NOW,
    );

    assert!(!lives.use_for(&json!({"to": ["@SAK9FZ"]}), |_: &str| None));
}

/// Where kestrel's one session lists `kestrels` and osprey's
/// `ospreys`, as kestrel's link, a worker's, judges.
fn listing(kestrels: &str, ospreys: &str) -> Lives {
    Lives::of(
        &[
            presence("kestrel-1", Some("kestrel"), json!({"groups": [kestrels]})),
            presence("osprey-1", Some("osprey"), json!({"groups": [ospreys]})),
        ],
        "kestrel",
        true,
        NOW,
    )
}

// The owner's note on #819: a worker's socket keeps a group as
// the mesh writes it, and the link matched one by its letters as
// they were said, lower case. The mesh reads `.` and `/` alike
// between a group's parts, so a session that listed a group one
// way was held to live outside it when a message, or a member
// elsewhere, spelled it the other, and heard none of it.
#[test]
fn a_group_is_matched_as_the_mesh_writes_it_however_it_is_spelled() {
    let none = |_: &str| None;
    let to = |group: &str| json!({"to": [group]});

    let dotted = listing("#Repo.Mycelium", "#repo/mycelium");
    assert!(dotted.use_for(&to("#repo/mycelium"), none), "a member");
    assert!(dotted.use_for(&to("#REPO.MYCELIUM"), none), "a member");
    assert!(dotted.use_for(&to("#repo"), none), "one above its group");
    let slashed = listing("#repo/mycelium", "#repo.mycelium");
    assert!(slashed.use_for(&to("#Repo.Mycelium"), none), "a member");

    // One only another machine's session lists is still held back,
    // however either spells it: the first by how a presence is
    // read, the second by how a target is too.
    let elsewhere = listing("#harness", "#Repo.Mycelium");
    assert!(!elsewhere.use_for(&to("#repo/mycelium"), none));
    assert!(
        !elsewhere.use_for(&to("#repo.mycelium"), none),
        "a target is read as a presence's group is"
    );
}

// Our round on #850 (F25 to F31): the rule first read a group
// through the mesh and kept the letters of any word it read none
// in, of a peer's own, and of one beyond ASCII. A word kept so and
// one rewritten no longer met, so some that matched before
// stopped; and the mesh and a worker's socket fold by Unicode,
// which the link refused. It is one rule for every word. In each
// row osprey lists what makes the group known, so a miss at
// kestrel is held back and no row passes as known nowhere. Our
// second round (F56, F57): a target read wrongly is known nowhere
// and goes everywhere, so each odd spelling is sent to in a row
// that must be held back; and nothing held the `.` being read
// before the case is lowered.
#[test]
fn every_word_is_matched_by_the_one_rule_a_group_to_the_mesh_or_not() {
    let none = |_: &str| None;
    let to = |group: &str| json!({"to": [group]});
    // What kestrel lists, what osprey lists, what is sent to, and
    // whether kestrel's link uses it.
    let rows = [
        // No group to the mesh: by its letters, lower case.
        ("#Odd Word", "#odd word", "#odd word", true),
        ("#harness", "#Odd Word", "#odd word", false),
        ("#harness", "#odd word", "#ODD Word", false),
        // A group to the mesh, sent to in capitals and dotted.
        ("#harness", "#repo/mycelium", "#REPO.MYCELIUM", false),
        // Nor is its `.` told from its `/`.
        ("#Odd Word.x", "#odd word/x", "#odd word/x", true),
        // One under a group, itself no group to the mesh, is under
        // it still, as it was by its letters.
        ("#a.b/c d", "#a.b", "#a.b", true),
        ("#a.b/caf\u{e9}", "#a/b", "#A.B", true),
        // A peer's own spelled as a group is no session's to list
        // over a worker's link, so listing it there brings none of
        // it, and it is held back where its peer lists it elsewhere.
        ("#peer.abc", "#peer/abc", "#Peer/ABC", false),
        ("#harness", "#peer.abc", "#peer/abc", false),
        ("#peer.abc/x", "#peer/abc", "#peer.abc", false),
        // An address listed as a group is under no group.
        ("@a.b", "#peer/a/b", "#peer/a", false),
        // A quest named down another's chain, dotted.
        ("#Quest.root.4uhc5q", "#quest/4uhc5q", "#quest/4uhc5q", true),
        // Case folds as the mesh folds it, by Unicode: the Kelvin
        // sign is a `k` there, in a presence and in a target.
        ("#\u{212a}in", "#kin", "#kin", true),
        ("#harness", "#kin", "#\u{212a}in", false),
        ("#harness", "#\u{212a}in", "#kin", false),
        // A capital sigma is lowered by what follows it, a `.` read
        // past and a `/` not: the `.` is read first, so the word
        // spelled both ways is one.
        (
            "#\u{391}\u{3a3}.x",
            "#\u{391}\u{3a3}/x",
            "#\u{391}\u{3a3}/x",
            true,
        ),
    ];
    for (kestrels, ospreys, sent, used) in rows {
        let lives = listing(kestrels, ospreys);
        assert_eq!(
            lives.use_for(&to(sent), none),
            used,
            "kestrel lists {kestrels}, osprey {ospreys}, sent to {sent}"
        );
    }
}

#[test]
fn what_a_reading_holds_is_built_once_while_it_would_be_built_the_same() {
    // Proves what every link judges by is built once for a reading and
    // kept while it would be built the same, each far end judged by
    // the one built: it is built anew for another reading, once a
    // machine out of reach has been so too long to count, and when
    // the clock goes back past its building.
    let mut osprey = presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]}));
    osprey.unreachable_since = Some(NOW - UNREACHED_STILL_COUNTS + 5_000);
    let reading = Reading::new(vec![osprey.clone()]);
    let goes = |reading: &Reading, there: &str, now: i64| {
        let lives = Lives::among(known(reading, now), there, false);
        lives.use_for(&json!({"to": ["@16V6F4"]}), |_| None)
    };
    let built = || crate::link::built::taken("lives");
    built();
    assert!(!goes(&reading, "kestrel", NOW) && !goes(&reading, "kestrel", NOW + 4_999));
    assert!(goes(&reading, "osprey", NOW), "where it lives, it goes");
    assert_eq!(
        built(),
        1,
        "a reading is built once, whichever far end asks"
    );
    assert!(
        goes(&reading, "kestrel", NOW + 5_000),
        "out of reach too long, its machine counts nowhere"
    );
    assert!(goes(&reading, "kestrel", NOW + 5_001));
    assert_eq!(built(), 1, "and what is built then is kept in its turn");
    assert!(
        !goes(&reading, "kestrel", NOW),
        "a clock gone back is judged as of then"
    );
    assert_eq!(built(), 1);
    assert!(!goes(&Reading::new(vec![osprey]), "kestrel", NOW));
    assert_eq!(
        built(),
        1,
        "another reading of the same is built for itself"
    );
}

#[test]
fn a_build_made_past_what_is_kept_is_counted_too() {
    // Proves the count is of builds, wherever one is made: every
    // other test that reads the count builds by asking for the one
    // kept, where a build and a miss are one event, so a count put
    // back beside the miss passed them all.
    let built = || crate::link::built::taken("lives");
    built();
    let osprey = presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]}));
    let lives = Lives::among(Arc::new(Known::of(&[osprey], NOW)), "osprey", false);
    assert_eq!(built(), 1, "a build no memo was asked for is counted");
    assert!(lives.use_for(&json!({"to": ["@16V6F4"]}), |_| None));
}

#[test]
fn each_session_a_machine_sent_is_one_its_link_holds() {
    // Proves a machine's later sessions are held as its own beside
    // its first: every case before gave a machine one presence, so
    // keeping only the first, or only the last, of those it sent
    // passed.
    let reading = Reading::new(vec![
        presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]})),
        presence("osprey-2", Some("osprey"), json!({"addresses": ["KP0L6A"]})),
        presence("osprey-3", Some("osprey"), json!({"addresses": ["FIRST1"]})),
    ]);
    let goes = |there: &str, to: &str| {
        let lives = Lives::among(known(&reading, NOW), there, false);
        lives.use_for(&json!({"to": [to]}), |_| None)
    };
    for to in ["@16V6F4", "@KP0L6A", "@FIRST1"] {
        assert!(goes("osprey", to), "{to} lives on osprey, which sent it");
        assert!(!goes("kestrel", to), "and on no other machine");
    }
}

#[test]
fn what_was_built_stands_until_the_first_of_several_machines_counts_no_more() {
    // Proves what was built of a reading stands only until the first
    // of the machines out of reach counts no more, whichever order
    // their presences come in: kept to the last of them, or to the
    // one read last, a peer whose machine was gone too long would be
    // judged as living there still.
    let unreached = |session: &str, machine: &str, address: &str, left: i64| {
        let mut one = presence(session, Some(machine), json!({"addresses": [address]}));
        one.unreachable_since = Some(NOW - UNREACHED_STILL_COUNTS + left);
        one
    };
    let osprey = unreached("osprey-1", "osprey", "16V6F4", 5_000);
    let tern = unreached("tern-1", "tern", "KP0L6A", 9_000);
    let goes = |reading: &Reading, to: &str, now: i64| {
        let lives = Lives::among(known(reading, now), "kestrel", false);
        lives.use_for(&json!({"to": [to]}), |_| None)
    };
    // Over a worker's link to osprey, which, no session it sent
    // having said the address, is sent a message for a peer only
    // where the peer lives there.
    let to_its_own = |reading: &Reading, now: i64| {
        let lives = Lives::among(known(reading, now), "osprey", true);
        lives.use_for(&json!({"to": ["@16V6F4"]}), |_| None)
    };
    for presences in [vec![osprey.clone(), tern.clone()], vec![tern, osprey]] {
        let reading = Reading::new(presences);
        let built = || crate::link::built::taken("lives");
        built();
        assert!(
            !goes(&reading, "@16V6F4", NOW) && !goes(&reading, "@KP0L6A", NOW + 4_999),
            "each lives where its machine was, while that still counts"
        );
        assert!(
            to_its_own(&reading, NOW + 4_999),
            "and its machine's link holds it as that machine's own"
        );
        assert_eq!(built(), 1, "built the once until then");
        assert!(
            goes(&reading, "@16V6F4", NOW + 5_000),
            "the first to count no more is known nowhere from that moment"
        );
        assert!(
            !to_its_own(&reading, NOW + 5_000),
            "and its machine's link holds it as that machine's no more"
        );
        assert!(
            !goes(&reading, "@KP0L6A", NOW + 8_999),
            "while the other still lives where its machine was"
        );
        assert_eq!(
            built(),
            1,
            "built anew at the first, and kept to the second"
        );
        assert!(goes(&reading, "@KP0L6A", NOW + 9_000));
        assert!(goes(&reading, "@16V6F4", NOW + 9_000));
        assert_eq!(built(), 1, "and anew at the second");
    }
}
