//! An agent's next carry of a session that ran here again after its
//! most failed carries this hour.
//!
//! A carry that fails with nothing started closes its session, and
//! the session comes back where it was: by a start of its node's
//! that no limit on new work counts, or by its own holder with no
//! start at all. Nothing counted how often an agent could have that
//! done to one session. These hold the count at the node's level, by
//! a session's own carry, the one road of an agent's that a node
//! here can be asked on without an orderer proved: each road back
//! counted, the wait said to the minute and which carry it is
//! counted from, and the person's carries counted for nothing.
//!
//! The handover is emptied before each carry laid here, so each
//! stands as the first did: what a harness leaves there between two
//! carries of one session is nothing these cases hold.

use super::carry_failed::{
    QUEST, carried_on, carry_fails, given_and_held, joined, said_to, word_left,
};
use super::stop_let_go::eases;
use super::unbegun::handover_of;
use super::*;

// Kept apart as cases of their own: the count on an agent's order
// and on a maker's program's ask, on the look ahead of an order,
// whom that look names among several, on the look a command says
// it asks of sessions it told, on a failed carry the node didn't
// bring its session back from, on a carry asked before the node
// saw a return, on a return noted ahead of its word, on the start
// a return the limits paced is owed, on a return a node stopped
// before it left its word of, on a return made unseen inside the
// node's wait, on one made as the node still said its words, on a
// session still closing as its word is left, on the second session
// of one carry, on a word the node took back or found gone, on one
// it couldn't take back, on a word the session's harness opens
// nothing on, on a return noted of a carry begun before ones noted
// already, on what the count keeps as a note is taken back and of
// a carry dated ahead of the clock, on the minute it says a wait
// ends at, on what it answers once the clock is set back, and on
// which machine a refusal names.
mod ahead;
mod amid;
mod among;
mod aside;
mod asked;
mod closing;
mod counted;
mod looked;
mod minute;
mod named;
mod older;
mod owed;
mod second;
mod set_back;
mod stopped;
mod stuck;
mod told;
mod unbrought;
mod unopened;
mod unsaid;
mod unseen;

/// Skiff as it is handed, HARBOR's session closed for a carry as
/// `carried_on` leaves it, with its record of carries emptied: the
/// carry it came with there isn't kept as failed, and a node says a session's
/// carry failed only where the newest it keeps of the session from
/// its own machine is, so with that one kept no carry laid here
/// that began before it would have the node say so.
fn keeping_no_carry(
    (skiff, session, _): (Shared<Memory>, Session, jiff::Timestamp),
) -> (Shared<Memory>, Session) {
    fs::write(&skiff.carries, "").expect("its record is emptied");
    (skiff, session)
}

/// Why each carry laid here failed.
const WHY: &str = "pi-carry failed: the snapshot was refused";

/// Has skiff carry on what it does next as `by` asked it.
fn vouches(skiff: &mut Shared<Memory>, by: By) {
    skiff.vouched = Some(Arc::new(Vouched {
        by,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
}

/// Has HARBOR's session leave for a carry to tern that KESTRL
/// ordered `minutes` ago, kept on skiff's record after those there:
/// its handover emptied, its done file written now, and its session
/// closed, its presence gone with it. When that carry began.
fn leaves_for_a_carry(skiff: &Shared<Memory>, minutes: i64) -> jiff::Timestamp {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    fs::remove_dir_all(&handover).expect("its handover is emptied");
    fs::create_dir_all(&handover).expect("its handover");
    // To the whole second: a carry dated ahead has its done file
    // dated with it, and a disk may keep a file's time no finer.
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let began = jiff::Timestamp::from_second(began.as_second()).expect("a second");
    let carry = json!({"at": began.to_string(), "by": "KESTRL", "session": "s-harbour",
                       "address": "HARBOR", "quest": QUEST, "from": "skiff", "to": "tern",
                       "why": "skiff is short of memory", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    // A carry dated ahead has its done file dated with it, by when it
    // changed, which is what is read of one that says a time further
    // ahead than a clock's drift.
    let left = began.max(jiff::Timestamp::now());
    let done = json!({"session": "s-harbour", "at": left.to_string()});
    let file = handover.join("s-harbour.done.json");
    fs::write(&file, done.to_string()).expect("it left");
    (fs::File::options().write(true).open(&file))
        .and_then(|file| file.set_modified(left.into()))
        .expect("it is dated");
    let ended = json!({"session": "s-harbour", "addresses": ["HARBOR"], "fence": "none"});
    skiff.store.start_here("s-harbour", ended, false);
    skiff.read_sessions();
    began
}

/// What skiff's node has yet to do of a carry that failed.
type Failing<'a> = std::pin::Pin<Box<dyn Future<Output = ()> + 'a>>;

/// Has HARBOR's session leave for a carry begun `minutes` ago
/// ([`leaves_for_a_carry`]) and that carry fail at its push, as far
/// as the word the node leaves for the session: the node goes no
/// further until what is answered here is awaited. When that carry
/// began, and what the node does of it from there.
async fn is_given_its_word<'a>(
    skiff: &'a Shared<Memory>,
    session: &'a Session,
    minutes: i64,
) -> (jiff::Timestamp, Failing<'a>) {
    let began = leaves_for_a_carry(skiff, minutes);
    let mut failing: Failing<'a> = Box::pin(carry_fails(
        skiff,
        (session, began),
        "KESTRL",
        ("push", WHY),
    ));
    tokio::time::timeout(PATIENCE, async {
        loop {
            // The pause is taken first where both are ready, so a
            // stall as long as the node's wait for the session
            // still has the word looked for before the node goes
            // on.
            tokio::select! {
                biased;
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
                () = &mut failing => panic!("it ended before the word was seen"),
            }
            if word_left(skiff, "s-harbour").is_some() {
                break;
            }
        }
    })
    .await
    .expect("the word is left");
    (began, failing)
}

/// Has HARBOR's session leave for a carry that fails
/// ([`is_given_its_word`]), and the session's own holder take it
/// back once the word stands, as the harness's join does while a
/// hold of it stands ([`joined`]): it runs here again, skiff's
/// sessions judged anew with it among them, and what the node does
/// of the carry hasn't seen it yet. When that carry began, and what
/// the node does of it from there.
async fn is_taken_back_from_a_carry<'a>(
    skiff: &'a Shared<Memory>,
    session: &'a Session,
    minutes: i64,
) -> (jiff::Timestamp, Failing<'a>) {
    let (began, failing) = is_given_its_word(skiff, session, minutes).await;
    present(skiff, "s-harbour", "HARBOR");
    // Judged as the node asks a judging, so it is begun after any
    // the node's wait has under way: one that read the sessions
    // before the holder took this one back would else set them
    // last, with no session here to ask a carry of.
    assert!(
        skiff.judged_anew(PATIENCE).await,
        "skiff's node judges its sessions anew, HARBOR's among them"
    );
    (began, failing)
}

/// Has skiff's node do what it has yet to of a carry HARBOR's
/// session was taken back from ([`is_taken_back_from_a_carry`]): it
/// sees the session run here again. The node asks a session it saw
/// run here again to go on, so one it didn't see inside its wait, as
/// a loaded machine may leave it, fails here and not at a count
/// further on: in the person's case too, where nothing is counted.
async fn is_seen_again(skiff: &Shared<Memory>, failing: Failing<'_>) {
    let asked = said_to(skiff, "HARBOR").len();
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the session runs here again");
    assert_eq!(
        said_to(skiff, "HARBOR").len(),
        asked + 1,
        "it was seen to run here again inside the node's wait, and asked to go on"
    );
}

/// Has HARBOR's session leave for a carry begun `minutes` ago and
/// its own holder take it back ([`is_taken_back_from_a_carry`]), and
/// the node see it run here again ([`is_seen_again`]). When that
/// carry began.
async fn comes_back_from_a_carry(
    skiff: &Shared<Memory>,
    session: &Session,
    minutes: i64,
) -> jiff::Timestamp {
    let (began, failing) = is_taken_back_from_a_carry(skiff, session, minutes).await;
    is_seen_again(skiff, failing).await;
    began
}

/// An agent, as skiff's node judges one that asks from a fence.
const AGENT: By = By::Agent(crate::declared::Kind::Strict);

/// What skiff's node answers the session `id`, standing there by
/// `address`, asking as `by` its own carry to heron, a machine skiff
/// knows nothing of: nothing is carried whatever it answers.
async fn asks_its_own(
    skiff: &Shared<Memory>,
    (id, address): (&str, &str),
    by: By,
) -> Result<(), String> {
    let sessions = skiff.lock().state.sessions();
    let target = (sessions.iter())
        .find(|one| easing::id(one) == id)
        .expect("the session stands here");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let places = Arc::new(Places {
        quests: scratch.with_file_name("quests"),
        home: scratch.with_file_name("home"),
        state: scratch.with_file_name("state"),
        scratch,
    });
    let vouched = Vouched {
        by,
        charged: Some(id.to_owned()),
        unfenced: None,
        sprouted_from: None,
    };
    let said = json!({"act": ordered::ACT, "to": "heron", "why": "skiff is short of memory"});
    skiff
        .carry_its_own(
            (&sessions, target, None),
            (address, &said),
            (places, QUEST.to_owned(), false),
            (vouched, None),
            &mut Owing::default(),
        )
        .await
}

/// What HARBOR's session asking its own carry is answered.
async fn harbor_asks(skiff: &Shared<Memory>, by: By) -> Result<(), String> {
    asks_its_own(skiff, ("s-harbour", "HARBOR"), by).await
}

/// What the carry the session `id` asks of itself is refused with
/// here once it is let past the count: the node asks next who owns
/// the session, which nothing here proves.
fn let_past(id: &str) -> Result<(), String> {
    Err(format!(
        "who owns {id} can't be proved here, so the fence it runs in can't be told"
    ))
}

// Our council on the first cut of this bound (000309, 11 December
// 2026): it noted every carry, the person's among them, so the
// person's own carries could make an agent wait. This holds that
// they are noted by nothing, and that a carry the node judged
// nobody for is no agent's.
#[tokio::test]
async fn the_persons_carries_closing_a_session_pace_no_agents_carry_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, By::Person);
    for minutes in [50, 45, 40, 35] {
        comes_back_from_a_carry(&skiff, &session, minutes).await;
    }
    skiff.vouched = None;
    for minutes in [30, 25, 20] {
        comes_back_from_a_carry(&skiff, &session, minutes).await;
    }
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "an agent's carry of it is let past the count"
    );
}

/// What an agent's carry of HARBOR's session is refused with where
/// the earliest of the three failed carries counted began at
/// `began`: the wait ends an hour on, said as the whole minute at or
/// after that in UTC, with its `Z` and no day.
fn waits_from(began: jiff::Timestamp) -> Result<(), String> {
    let to_the_minute = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    let lifts = (began + jiff::SignedDuration::from_hours(1))
        .round(to_the_minute)
        .expect("a minute");
    let clock = lifts.strftime("%H:%MZ");
    Err(format!(
        "HARBOR was closed and run again on skiff by 3 failed carries begun within the hour, so \
         an agent's carry of it waits until {clock}: ask it again then. Nothing you ask \
         lifts that wait: where it must move sooner, tell your orchestrator, as a \
         finding"
    ))
}

/// Holds that the return which brought HARBOR's session back,
/// `what` in a failure's words, was noted once: with one return
/// after it an agent's carry is let past, and with two it waits.
/// Each carry laid here began before the one that brought it back,
/// which skiff's record still keeps.
async fn is_noted_once(dir: &Path, skiff: &Shared<Memory>, session: &Session, what: &str) {
    present(skiff, "s-harbour", "HARBOR");
    let _join = joined(dir, "5e551011");
    let earliest = comes_back_from_a_carry(skiff, session, 40).await;
    assert_eq!(
        harbor_asks(skiff, AGENT).await,
        let_past("s-harbour"),
        "{what} is noted once, so two are counted"
    );
    comes_back_from_a_carry(skiff, session, 30).await;
    assert_eq!(
        harbor_asks(skiff, AGENT).await,
        waits_from(earliest),
        "and it is noted, so three are counted"
    );
}

#[tokio::test]
async fn an_agents_carry_of_a_session_its_carries_closed_three_times_this_hour_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "after two it is let past the count"
    );
    comes_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "after three it waits out the hour the first began"
    );
    assert_eq!(
        harbor_asks(&skiff, By::Person).await,
        let_past("s-harbour"),
        "the person's carry of it is asked nothing"
    );
    present(&skiff, "s-jetty", "JETTYS");
    assert_eq!(
        asks_its_own(&skiff, ("s-jetty", "JETTYS"), AGENT).await,
        let_past("s-jetty"),
        "another session's carry is counted by its own"
    );
}

#[tokio::test]
async fn the_wait_is_counted_from_the_third_last_carry_begun_within_the_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    comes_back_from_a_carry(&skiff, &session, 70).await;
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    let second = comes_back_from_a_carry(&skiff, &session, 40).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "a carry begun past the hour ago counts for nothing"
    );
    comes_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "it waits out the hour of the earliest of the three"
    );
    // A fourth noted within the hour, as a road that is noted and
    // asked nothing may bring one: laid here as one more of KESTRL's.
    comes_back_from_a_carry(&skiff, &session, 20).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(second),
        "after a fourth it waits out the second's hour"
    );
}

#[tokio::test]
async fn a_session_its_node_started_again_is_counted_as_one_its_holder_took_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session) = keeping_no_carry(eases(dir.path(), carried_on(dir.path(), "KESTRL")));
    // No hold names the session, so its node starts it again itself.
    let earliest = leaves_for_a_carry(&skiff, 50);
    let failing = carry_fails(&skiff, (&session, earliest), "KESTRL", ("push", WHY));
    let (_, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    present(&skiff, "s-harbour", "HARBOR");
    let _join = joined(dir.path(), "5e551011");
    comes_back_from_a_carry(&skiff, &session, 40).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "after two it is let past the count"
    );
    comes_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(earliest),
        "the carry its node started it again after is counted"
    );
}

// The minute is said in UTC and names no day, so a wait that ends
// past midnight reads as an earlier time than now. These carries are
// dated so that the hour of the earliest ends about half an hour past
// the next midnight of UTC, whenever this runs: ahead of now wherever
// that midnight is more than half an hour off, as a clock set back
// leaves a carry, which is counted until an hour past its date. Each
// carry is dated from the clock as it is laid, after the minutes to
// midnight were read, and a minute may turn between the two reads:
// so which minute is said is held by the whole refusal alone, and
// the last assert holds its hour.
#[tokio::test]
async fn a_wait_that_ends_past_midnight_is_said_by_its_minute_alone_in_utc() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let day = 24 * 60 * 60;
    let to_midnight = (day - jiff::Timestamp::now().as_second().rem_euclid(day)) / 60;
    // Half an hour before that midnight, to within a minute.
    let ago = 30 - to_midnight;
    let first = comes_back_from_a_carry(&skiff, &session, ago).await;
    comes_back_from_a_carry(&skiff, &session, ago - 5).await;
    comes_back_from_a_carry(&skiff, &session, ago - 10).await;
    let refused = harbor_asks(&skiff, AGENT).await;
    assert_eq!(
        refused,
        waits_from(first),
        "it waits out the hour the first began, said whole"
    );
    let why = refused.expect_err("it waits");
    assert!(
        why.contains(" waits until 00:"),
        "the hour said is the one past midnight, by UTC's clock: {why}"
    );
}
