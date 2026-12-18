//! The tests of an arrival asked after once its session was carried
//! on from the machine it went to, and of a carry whose session a
//! machine says lives. A session that left for a carry is let go by
//! the machine it left as its hold ends, and that machine's record
//! of ends keeps it only once the carry is done: between the two,
//! nothing there but its record of carries says the session ran.
//!
//! And of an arrival on a machine its session stood on before and
//! left: what that machine keeps of the earlier stay, a presence,
//! its record of sessions and its record of ends, was last said
//! before the arrival's start was asked there, and says nothing of
//! the arrival.

use super::still_arriving::{HOLD_RUNS_THERE, tern_says_no};
use super::*;

/// Keeps in `machine`'s record a carry of `session` from skiff to
/// kestrel, ordered `ago` before now.
fn carried_on_from_skiff(machine: &Shared<Memory>, session: &str, ago: Duration) {
    let ago = jiff::SignedDuration::try_from(ago).expect("a span");
    let carry = json!({"at": (jiff::Timestamp::now() - ago).to_string(), "by": "person",
                       "session": session, "address": "HARBOR", "quest": QUEST,
                       "from": "skiff", "to": "kestrel", "why": "it goes to kestrel",
                       "fence": "none"});
    ordered::keep(&machine.carries, &carry).expect("the carry is kept");
}

// A session moved between two machines whose carry was kept as
// failed at its answer step, though it ran where it went: as it was
// carried on from there a day's part later, the machine it first
// left asked after the old carry, was answered that none began, and
// started the session again from its old log beside the one that
// had just landed on a third machine. The machine asked now reads
// its own carries: one of the session from here, ordered since the
// arrival's start where its book keeps that, says it was here.
#[tokio::test]
async fn a_machine_says_no_of_an_arrival_whose_session_it_carried_on_from_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked_by_tern(dir.path());
    machine.carries = dir.path().join("carries.jsonl");
    carried_on_from_skiff(&machine, "s-wren", Duration::ZERO);
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Ok(json!("Noted")),
        "a carry of another session from here says nothing of this one"
    );
    carried_on_from_skiff(&machine, "s-harbour", Duration::from_secs(3600));
    booked(&machine, "0a1b2c3d", MAKER, &arrival_of_harbour());
    let held = json!({"session": "s-harbour", "held": "0a1b2c3d", "from": MAKER});
    assert_eq!(
        asked_after(&machine, held.clone()).await,
        Ok(json!("Noted")),
        "nor does one ordered before the arrival's start was asked here"
    );
    let no = format!("{CANT_SAY}a session of it was present here, so its arrival began one");
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(no.clone()),
        "asked by its session alone, any carry of it from here inside the day says it ran"
    );
    carried_on_from_skiff(&machine, "s-harbour", Duration::ZERO);
    assert_eq!(
        asked_after(&machine, held).await,
        Err(no),
        "and one ordered since the arrival's start says so whatever names it"
    );
}

/// What skiff answers where a session of the arrival's was present.
fn was_present() -> String {
    format!("{CANT_SAY}a session of it was present here, so its arrival began one")
}

/// The ask tern's node makes of HARBOR's session's arrival by the
/// hold its start was answered with, which skiff's book keeps as a
/// start asked now.
fn by_its_hold(skiff: &Shared<Memory>) -> Value {
    booked(skiff, "0a1b2c3d", MAKER, &arrival_of_harbour());
    json!({"session": "s-harbour", "held": "0a1b2c3d", "from": MAKER})
}

/// Has skiff's look see HARBOR's session gone, having last said
/// anything here at `at`, and where `left` says so as one that
/// left for kestrel then.
fn seen_gone(skiff: &Shared<Memory>, at: jiff::Timestamp, left: bool) {
    use crate::node::ended::every::{ENDED, Gone, LEFT_WITHIN, Leaving, Left, by};
    let gone = Gone {
        session: "s-harbour".to_owned(),
        at: at.to_string(),
        spoke: None,
        why: ENDED,
    };
    let leaving = |_: &Gone, _: Option<jiff::Timestamp>| Leaving {
        left: left.then(|| Left {
            until: by(at, LEFT_WITHIN),
            to: Some("kestrel".to_owned()),
        }),
        ..Leaving::default()
    };
    let now = jiff::Timestamp::now();
    let (stand, away) = (HashSet::new(), HashMap::new());
    (skiff.ends)
        .look(&stand, &[gone], &away, &leaving, (now, &[]))
        .expect("the look is kept");
}

/// HARBOR's session as skiff's store holds it once ended there,
/// having last said anything at `at`.
fn ended_here(skiff: &Shared<Memory>, at: jiff::Timestamp) {
    let said = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "idle", "quest": QUEST,
                      "at": at.to_string()});
    skiff.store.start_here("s-harbour", said, false);
    skiff.read_sessions();
}

/// An hour before now, and an hour after it: a start booked at any
/// moment a case runs to lies between the two, however slowly it
/// runs.
fn earlier_and_since() -> (jiff::Timestamp, jiff::Timestamp) {
    let now = jiff::Timestamp::now();
    let hour = jiff::SignedDuration::from_hours(1);
    (now - hour, now + hour)
}

// A session that stood on a machine, left it by a carry that was
// done and was carried back there: its arrival refused a tree and
// began no session, and the machine answered each ask after it that
// a session of it was present there, by its record of the leaving.
// The session ran on neither machine, for good. What a machine keeps
// of a stay that ended before the arrival's start was asked there
// says nothing of the arrival.
#[tokio::test]
async fn a_machine_says_an_arrival_began_none_whose_session_left_here_before_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let (earlier, since) = earlier_and_since();
    seen_gone(&skiff, earlier, true);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "asked by its session alone, nothing says when its start was asked, so a leaving \
         kept says it was here"
    );
    let held = by_its_hold(&skiff);
    assert_eq!(
        asked_after(&skiff, held.clone()).await,
        Ok(json!("Noted")),
        "a leaving kept from before the arrival's start was asked says nothing of it"
    );
    seen_gone(&skiff, since, false);
    assert_eq!(
        asked_after(&skiff, held).await,
        Err(was_present()),
        "one that said anything here since its start was asked began here"
    );
}

#[tokio::test]
async fn a_machine_says_so_of_a_presence_last_said_before_the_arrivals_start_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let (earlier, since) = earlier_and_since();
    ended_here(&skiff, earlier);
    let held = by_its_hold(&skiff);
    assert_eq!(
        asked_after(&skiff, held.clone()).await,
        Ok(json!("Noted")),
        "a presence and a record of the session last said before the start was asked"
    );
    ended_here(&skiff, since);
    assert_eq!(
        asked_after(&skiff, held).await,
        Err(was_present()),
        "one said since the start was asked is a session the arrival began"
    );
}

// The edges of an earlier stay: what a session last said at the
// very moment the arrival's start was asked is not before it, and a
// time that doesn't read is no time before it either. Each is the
// no, so a session the arrival began is never taken for one that
// left.
#[tokio::test]
async fn pin_a_stay_said_at_the_very_start_is_no_earlier_stay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let held = by_its_hold(&skiff);
    let start = (skiff.starts)
        .started("0a1b2c3d", &skiff.machine)
        .expect("the arrival's start is booked");
    let asked = jiff::Timestamp::from_millisecond(start.at).expect("a time");
    ended_here(&skiff, asked);
    assert_eq!(
        asked_after(&skiff, held).await,
        Err(was_present()),
        "what was said at the very time the start was asked is not before it"
    );
}

#[tokio::test]
async fn pin_a_stay_said_at_no_time_that_reads_is_no_earlier_stay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let held = by_its_hold(&skiff);
    let said = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "idle", "quest": QUEST,
                      "at": "an hour ago"});
    skiff.store.start_here("s-harbour", said, false);
    skiff.read_sessions();
    assert_eq!(
        asked_after(&skiff, held).await,
        Err(was_present()),
        "a time that doesn't read is no time before the start"
    );
}

/// What a machine says of HARBOR's session as it stands there, idle.
fn standing() -> Value {
    let at = jiff::Timestamp::now().to_string();
    json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
           "busy": false, "state": "idle", "quest": QUEST, "at": at})
}

// The other side of the same fault: the machine that carried the
// session on asked after its old carry the moment the machine it
// went to said nothing of the session any more. A session a machine
// says lives began somewhere, so its carry is asked after by none,
// and stays so once that machine lets it go, as it does when the
// session is carried on from there.
#[tokio::test]
async fn a_look_asks_after_no_carry_whose_session_a_machine_said_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, _writing) = carried(&skiff, &terns_end()).await;
    skiff
        .store
        .start_elsewhere("s-harbour", "kestrel", standing());
    skiff.read_sessions();
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a carry whose session a third machine says lives is asked after by none"
    );
    skiff.store.give_up_presences(&["s-harbour"]);
    skiff.read_sessions();
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "nor once that machine says nothing of it, as while it is carried on"
    );
}

// A carry asked after no more keeps no answer: the machine it went
// to said its arrival's hold still ran, the session then stood
// there, and with nobody asking again that old answer would read
// the carry as carrying for as long as its line is kept.
#[tokio::test]
async fn a_carry_whose_session_began_where_it_went_reads_as_arriving_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), HOLD_RUNS_THERE).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("carrying"), Value::Null),
        "tern's node says the arrival's hold still runs"
    );
    skiff.store.start_elsewhere("s-harbour", "tern", standing());
    skiff.read_sessions();
    passes(Duration::from_secs(61)).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a carry whose session stands where it went is asked after by none"
    );
    skiff.store.give_up_presences(&["s-harbour"]);
    skiff.read_sessions();
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "nor once tern says nothing of it"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "and tern's old answer that the hold ran says nothing of it any more"
    );
}
