//! A starter's end asked by the hold its lane began in, once the
//! lane's session stands in another.
//!
//! A cell that sprouts a lane onto another machine keeps the id of
//! the hold its sprout was answered, and its machine's node asks
//! that id's end of the machine holding the lane. Once that machine's
//! node has begun the lane's session again, as a regrow asks or after
//! a boot, the session stands in a hold of the node's own bringing
//! back and nothing is held as the id the starter keeps. These hold
//! the node to ending the hold the session stands in now, by what it
//! alone keeps: that the old hold held the session, the one line
//! that names the session in a hold lying here, and that its book
//! keeps that hold as its own bringing back of the session, or names
//! the asking cell its starter. The lines, the book and what is kept
//! of a hold are laid as JSON, as a node of any build keeps them.

use super::super::agent_machines::answers;
use super::super::begins_again::{asked, begun, booted, judged, left_by_a_boot, line};
use super::super::*;
use super::{back, ended_here, kept_back, stands_in};

// And one asked of a lane a carry brought here.
mod arrived;
// And of one brought back with the starter its carry's line named.
mod left_with;

/// The lane's session and the address it goes by.
const LANE: (&str, &str) = ("s-lane", "LANE01");

/// Skiff's node over `dir` after a boot ([`booted`]), each ask of it
/// judged the person's, as a link's end is where a person works.
fn asked_as_a_links_end(dir: &Path) -> Shared<Memory> {
    let mut skiff = booted(dir);
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    skiff.steers = dir.join("steer");
    skiff
}

/// Keeps in skiff's book a start that went ahead and landed here as
/// the hold `held`, saying `more` of it.
fn booked(skiff: &Shared<Memory>, held: &str, more: &Value) {
    let mut line = json!({"at": jiff::Timestamp::now().as_millisecond(), "by": "Person"});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    let kept: starts::Kept = serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = skiff.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), held.to_owned()));
    skiff.starts.keep(admitted, landed, 0);
}

/// Keeps in skiff's book the lane's first start, landed here as the
/// hold `old`, as relayed from tern over a link its key proved.
fn relayed_from_tern(skiff: &Shared<Memory>, old: &str) {
    let relayed = json!({"relayed_from": "tern", "relay_proven": true});
    booked(skiff, old, &relayed);
}

/// Has the lane's session stand in `dir` as a node keeps one whose
/// hold `old` is no more: what is kept of `old` says it held the
/// session, the hold `now` lies here for real, and its line, saying
/// `more`, names the session. Answers what lets the hold go.
fn stands_now_in(
    skiff: &Shared<Memory>,
    dir: &Path,
    (old, now): (&str, &str),
    more: &Value,
) -> LetGo {
    left_by_a_boot(skiff, dir, now, LANE, more);
    kept_back(dir, old, LANE.0, 1, false);
    let (holder, program) = holds_for_real(&dir.join("held"), now);
    LetGo(vec![holder, program])
}

/// What skiff's node answers the end of the hold `held` that the
/// node of `from` asks for its starter `cell`.
async fn end_asked(skiff: &Shared<Memory>, held: &str, from: &str, cell: &str) -> Value {
    let end = json!({"EndStart": {"held": held, "from": from, "cell": cell}});
    answers(skiff, end).await
}

/// Whether `answered` says the hold asked as `held` ended on skiff.
fn ended(answered: &Value, held: &str) -> bool {
    let said = &answered["Ok"]["Ended"];
    said["machine"] == "skiff" && said["held"] == held && said["ending"].is_string()
}

/// Whether each process of `held` has ended.
fn gone(held: &LetGo) -> bool {
    held.0.iter().all(|pid| !runs(*pid))
}

/// Asks skiff's node to regrow the lane's session, holds for real
/// the hold its holder is given, its record naming the resume it was
/// begun by, says the session present, and answers that hold's id
/// with what lets it go once the regrow has answered.
async fn regrown(skiff: &Shared<Memory>, dir: &Path) -> (String, LetGo) {
    let asking = answers(skiff, json!({"Regrow": {"session": LANE.0}}));
    tokio::pin!(asking);
    let given = dir.join("given");
    let started = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                answered = &mut asking => break Err(answered),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            // Written whole beside it and renamed, so read whole.
            if let Ok(said) = fs::read_to_string(&given) {
                break Ok(said.lines().map(str::to_owned).collect::<Vec<_>>());
            }
        }
    })
    .await
    .expect("a regrow starts its session or answers");
    let words = started.unwrap_or_else(|answered| panic!("a regrow begins a hold: {answered}"));
    fs::remove_file(&given).expect("what it was given is read once");
    let held = given_after(&words, "--id").to_owned();
    let resume = ["pi", "--session", LANE.0];
    let (holder, program) = holds_running(&dir.join("held"), &held, &resume);
    let let_go = LetGo(vec![holder, program]);
    present(skiff, LANE.0, LANE.1);
    let answered = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("a regrow answers once its session is present");
    assert!(
        answered["Ok"]["Regrew"].is_object(),
        "the lane's session is regrown: {answered}"
    );
    (held, let_go)
}

// A cell sprouted a lane onto another machine, the lane's program
// stood still there and that machine's node regrew its session: the
// starter's end, asked by the one id its machine's book keeps, found
// nothing held and no machine's starter could end the lane. The node
// keeps what the old hold held and books the hold it begins as its
// own bringing back, so it ends that hold for the machine that
// relayed the lane's first start, however often it regrew it since,
// and answers of the hold asked; for any other machine it reads
// nothing past its book's word of the first start.
#[tokio::test]
async fn a_lane_regrown_twice_is_ended_by_its_first_hold_for_the_machine_that_relayed_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    relayed_from_tern(&skiff, "a1");
    left_by_a_boot(&skiff, dir.path(), "a1", LANE, &json!({"ran": "none"}));
    let (first, let_go) = regrown(&skiff, dir.path()).await;
    // Its program goes again, and its hold with it.
    drop(let_go);
    for kept in ["json", "sock"] {
        let _ = fs::remove_file(dir.path().join("held").join(format!("{first}.{kept}")));
    }
    let left = json!({"session": LANE.0, "addresses": [LANE.1], "groups": []});
    skiff.store.start_here(LANE.0, left, false);
    skiff.read_sessions();
    let (second, let_go) = regrown(&skiff, dir.path()).await;
    assert!(
        back(dir.path(), "a1").exists() && back(dir.path(), &first).exists(),
        "what each hold it stood in held is kept beside the lines"
    );

    let ospreys = end_asked(&skiff, "a1", "osprey", "KESTRL").await;
    assert_eq!(
        ospreys["Err"],
        json!(
            "skiff ends a1 for its starter only where it took it as a start relayed from \
             osprey or as an arrival that starter began, and its book says neither landed \
             as it"
        ),
        "tern relayed the lane's first start, not osprey"
    );
    assert!(!gone(&let_go), "and the lane is still held as {second}");

    let terns = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    assert!(
        ended(&terns, "a1"),
        "tern's end is answered of the hold it asked: {terns}"
    );
    assert!(
        gone(&let_go),
        "and the hold {second}, which the lane stands in now, is ended"
    );
}

// A boot ends every hold, and the node begins each session again in
// a new one: the lane a cell on another machine sprouted stands in a
// hold that machine's book never heard of. The node keeps what the
// hold the boot ended held as it takes that hold's line away, so the
// starter's end by that id ends the hold its lane came back in.
#[tokio::test]
async fn a_lane_begun_again_after_a_boot_is_ended_by_the_hold_the_boot_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    relayed_from_tern(&skiff, "a1");
    left_by_a_boot(&skiff, dir.path(), "a1", LANE, &json!({"ran": "none"}));
    ended_here(&skiff, LANE.0, LANE.1);
    skiff.settle_carries();
    let (given, let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "a1").await;
    let new = given_after(&given[0], "--id").to_owned();
    stands_in(&skiff, dir.path(), LANE, &new).await;
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "a1").is_some() || line(dir.path(), &new).is_none() {
            judged(&skiff).await;
            skiff.tell_idle();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the look keeps the new hold's line and takes the old one away");

    let terns = end_asked(&skiff, "a1", "tern", "KESTRL").await;

    assert!(
        ended(&terns, "a1"),
        "tern's end is answered of the hold it asked: {terns}"
    );
    assert!(
        gone(&let_go),
        "and the hold {new}, which the lane came back in, is ended"
    );
}

// What the node adds to the relaying machine's word is what it alone
// keeps: that the hold it ends is the old one's session brought back
// by itself. A hold a hand began on that session is the person's,
// and one a carry's arrival began is a carry's: the book keeps
// neither as the node's own bringing back, so no machine's starter
// ends either, and the refusal names the session to ask, which
// ends itself.
#[tokio::test]
async fn a_hold_a_hand_or_an_arrival_began_on_a_lanes_session_is_ended_by_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    relayed_from_tern(&skiff, "a1");
    let hand = stands_now_in(&skiff, dir.path(), ("a1", "h7"), &json!({"took": "a1"}));

    let by_hand = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    let not_its_own = "skiff kept that a1 held LANE01, now in h7, which its book keeps as no \
                       bringing back of its own, so no starter of a1 ends it. Ask LANE01 by \
                       a question to end itself";
    assert_eq!(
        by_hand["Err"],
        json!(not_its_own),
        "a hold the book keeps no start of"
    );
    booked(&skiff, "h7", &json!({}));
    let by_person = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    assert_eq!(
        by_person["Err"],
        json!(not_its_own),
        "a hold the person's own start began"
    );
    let arrival = json!({"arrives": true, "left_with_no_starter": LANE.0});
    booked(&skiff, "h7", &arrival);
    let by_carry = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    assert_eq!(
        by_carry["Err"],
        json!(not_its_own),
        "a hold a carry's arrival began, its session left with no starter"
    );
    assert!(!gone(&hand), "and the hold stands through each");
}

// Who started the first hold is the relaying node's word, and the
// node here believes it no further than its own book lets it: a hold
// another cell's start began on the lane's session is that cell's,
// by the line the node keeps of it and by its book. So it is ended
// for no other cell, the refusal naming its starter, and for that
// cell it is ended as its own start is.
#[tokio::test]
async fn a_hold_another_cells_start_began_on_a_lanes_session_is_ended_for_that_cell_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    relayed_from_tern(&skiff, "a1");
    let agents = json!({"by": {"Agent": "fence"}, "started_by": "OSPREY"});
    booked(&skiff, "c3", &agents);
    let named = json!({"took": "a1", "starter": "OSPREY"});
    let theirs = stands_now_in(&skiff, dir.path(), ("a1", "c3"), &named);

    let kestrels = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    assert_eq!(
        kestrels["Err"],
        json!(
            "skiff kept that a1 held LANE01, now in c3, whose starter its book names \
             OSPREY, so it isn't ended for KESTRL. OSPREY ends it, or ask LANE01 to end \
             itself"
        ),
        "a hold whose line names another cell its starter"
    );
    assert!(!gone(&theirs), "and the hold stands");

    let ospreys = end_asked(&skiff, "a1", "tern", "osprey").await;
    assert!(
        ended(&ospreys, "a1"),
        "the cell the book names its starter ends it: {ospreys}"
    );
    assert!(gone(&theirs), "and the hold is ended");
}

// The follow is one step and reads only what this node kept. Where
// nothing is kept of the hold asked it is refused as a hold nothing
// is held as, which says how it ended; where its session is kept in
// no hold that lies here, and where two holds' lines each keep it,
// the node ends nothing and says which, with what its asker can do.
#[tokio::test]
async fn an_old_hold_that_leads_to_no_one_hold_lying_here_ends_nothing_and_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    for old in ["n1", "n2", "n3"] {
        relayed_from_tern(&skiff, old);
    }

    let unkept = end_asked(&skiff, "n1", "tern", "KESTRL").await;
    let as_before = "n1 didn't end: nothing is held as n1";
    assert!(
        (unkept["Err"].as_str()).is_some_and(|why| why.starts_with(as_before)),
        "a hold nothing is kept of is followed nowhere, and refused as before: {unkept}"
    );

    left_by_a_boot(&skiff, dir.path(), "g1", LANE, &json!({"took": "n2"}));
    kept_back(dir.path(), "n2", LANE.0, 1, false);
    let unheld = end_asked(&skiff, "n2", "tern", "KESTRL").await;
    assert_eq!(
        unheld["Err"],
        json!(
            "skiff kept that n2 held s-lane, which it keeps in no hold lying there now: \
             nothing is left to end for KESTRL. `mycelium sessions` says how it stands"
        ),
        "a session whose line's hold lies no more"
    );

    let twin = ("s-twin", "TWIN01");
    left_by_a_boot(&skiff, dir.path(), "t1", twin, &json!({}));
    left_by_a_boot(&skiff, dir.path(), "t2", twin, &json!({}));
    kept_back(dir.path(), "n3", twin.0, 1, false);
    let held = dir.path().join("held");
    let (first, second) = (holds_for_real(&held, "t1"), holds_for_real(&held, "t2"));
    let twins = LetGo(vec![first.0, first.1, second.0, second.1]);
    let twice = end_asked(&skiff, "n3", "tern", "KESTRL").await;
    assert_eq!(
        twice["Err"],
        json!(
            "skiff kept that n3 held TWIN01, which it keeps in t1 and in t2 now, so it \
             ends neither for KESTRL. Ask TWIN01 by a question to end itself"
        ),
        "a session two holds' lines each keep"
    );
    assert!(!gone(&twins), "and both holds stand");
}
