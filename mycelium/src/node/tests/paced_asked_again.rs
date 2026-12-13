//! The tests of a session whose carry failed and whose return here
//! the limits pacing agents refused too: past the returns a node
//! leaves uncounted an hour its own return of a session counts as
//! new work, and where agents had started their most it was paced
//! and its session left closed, with nothing asking again. Its
//! record now keeps that the carry is owed that start and when the
//! limits said there is room, and the first look at or after then
//! asks it again.

use super::carry_failed::{QUEST, carried_on, carry_fails, given_and_held, said_to, told_kept};
use super::stop_let_go::{
    agents_started_their_most_at, eased, eases, fails_at_a_start_the_stop_refused, held_kept,
    paced_at_its_start, told_times,
};
use super::*;

/// Has agents bring back, within the hour, as many sessions through
/// skiff's node as it leaves uncounted an hour, each begun to
/// nothing, so the next it brings back counts as new work.
pub(super) fn agents_resumed_their_most(skiff: &Shared<Memory>) {
    let at = jiff::Timestamp::now().as_millisecond();
    let by = By::Agent(crate::declared::Kind::Fence);
    for nth in 0..starts::RESUMED_AN_HOUR {
        let asked = starts::Kept {
            resumes: Some(format!("s-oar-{nth}")),
            ..starts::Kept::asked(at, by, &start_of_skiff())
        };
        let admitted = (skiff.starts.admit(asked)).expect("each is left uncounted");
        let began_nothing = Err("it began nothing".to_owned());
        skiff.starts.keep(admitted, began_nothing, 0);
    }
}

/// When there is room for the start the failed carry of HARBOR's
/// session ordered at `began` is owed here, as each line of skiff's
/// record that says the limits paced it says, in the record's order.
fn rooms_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> Vec<jiff::Timestamp> {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["paced"] == json!(format!("s-harbour:{began}")))
        .map(|line| {
            let room = line["room"].as_str().expect("it says when there is room");
            room.parse().expect("as a time")
        })
        .collect()
}

/// Skiff once its carry of HARBOR's session, made to ease its
/// machine, failed at a start the limits paced, with agents having
/// brought back their most this hour too, so its own return of the
/// session was paced as well; and when that carry was ordered.
async fn return_paced(dir: &Path) -> (Shared<Memory>, jiff::Timestamp) {
    let (skiff, session, began) = eased(dir);
    agents_resumed_their_most(&skiff);
    let why = paced_at_its_start(&skiff).await;
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    (skiff, began)
}

/// The one time skiff's record says there is room for the start
/// that carry is owed.
fn room_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> jiff::Timestamp {
    let rooms = rooms_kept(skiff, began);
    let [room] = rooms.as_slice() else {
        panic!("its record keeps once that its session is owed a start here: {rooms:?}");
    };
    *room
}

/// The one carry skiff's record keeps as owed a start, ordered at
/// `began`, with whom its own line says asked it: what a look hands
/// the task that asks that start again.
fn owed_one(skiff: &Shared<Memory>, began: jiff::Timestamp) -> (kept::Untold, Vouched) {
    let since = began - jiff::SignedDuration::from_secs(1);
    let untold = kept::untold(&skiff.carries, since).expect("its record reads");
    let [one] = untold.as_slice() else {
        panic!("the one carry is owed a start: {untold:?}");
    };
    let vouched = (skiff.stopped_here(one)).expect("the node's own carry says who asked it");
    (one.clone(), vouched)
}

/// Asks again the start `owed` is owed, in the case's own turn as
/// the task a look hands it to would, and answers what skiff's node
/// said in its log of that carry's session meanwhile. A look's own
/// task runs on a thread whose lines no case reads.
async fn asked_again(skiff: &Shared<Memory>, owed: (kept::Untold, Vouched)) -> Vec<String> {
    let before = crate::lines::said().len();
    let asking = skiff.clone().back_stopped(vec![owed]);
    tokio::time::timeout(PATIENCE, Box::pin(asking))
        .await
        .expect("what the node does of it ends in time");
    let mut said = crate::lines::said().split_off(before);
    said.retain(|line| line.starts_with("the session of the failed carry "));
    said
}

/// The first whole minute at or after an hour from `filled`, when
/// the limits have room where agents filled their hour then, as
/// the node says it in its log.
fn minute_with_room(filled: jiff::Timestamp) -> jiff::Timestamp {
    let up = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    (filled + jiff::SignedDuration::from_hours(1))
        .round(up)
        .expect("a whole minute")
}

/// Gives skiff a book whose hour agents filled twenty seconds past
/// a whole minute a little ahead of now, as a clock set back leaves
/// it, and answers the first whole minute at or after the hour
/// from then: when the limits have room by that book, which
/// rounding down and rounding to the nearest both miss.
fn filled_later(skiff: &mut Shared<Memory>, dir: &Path) -> jiff::Timestamp {
    let minute = jiff::TimestampRound::new().smallest(jiff::Unit::Minute);
    let whole = (jiff::Timestamp::now() + jiff::SignedDuration::from_mins(5))
        .round(minute)
        .expect("a whole minute a little ahead");
    skiff.starts = Arc::new(starts::Starts::at(dir.join("starts-filled-later")));
    agents_resumed_their_most(skiff);
    agents_started_their_most_at(skiff, whole + jiff::SignedDuration::from_secs(20));
    whole + jiff::SignedDuration::from_mins(61)
}

/// How many failures skiff's node holds as its own to act on: a
/// look marks one before it hands it to its task, and the task
/// lets go of one the limits pace again.
fn own_held(skiff: &Shared<Memory>) -> usize {
    skiff.kept_failed.lock().expect("its own failures").len()
}

/// Waits until skiff's node holds no failure as its own to act on.
async fn let_go_of_its_own(skiff: &Shared<Memory>) {
    while own_held(skiff) > 0 {
        // The mark is let go by the task a look handed the failure
        // to: looked at again shortly, under the bound its caller
        // sets.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// Past the returns a node leaves uncounted an hour, its own return
// of a session whose carry failed is new work, and one the limits
// then paced was told of and left closed for good. It is kept as
// owed that start, with the whole minute the limits said they
// would let it, which lies within the hour they count.
#[tokio::test]
async fn a_return_the_limits_paced_is_kept_as_owed_with_when_there_is_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = jiff::Timestamp::now();
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let after = jiff::Timestamp::now();
    assert!(
        !dir.path().join("given").exists(),
        "the limits stand, so no holder is given anything"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "whoever answers for it is told once that it failed"
    );
    let room = room_kept(&skiff, began);
    assert!(room > before, "there is room only later: {room}");
    assert!(
        room.duration_since(after) <= jiff::SignedDuration::from_mins(61),
        "within the hour the limits count from the last start they counted, which was \
         booked before {after}, to the minute: {room}"
    );
    assert_eq!(
        room.as_millisecond() % 60_000,
        0,
        "said as a whole minute, so a look asks of it once a minute at most: {room}"
    );
}

// The same rule: a look before the limits said there is room asks
// nothing of the session and tells nobody again, though it is a
// millisecond before; the look at that time brings the
// session back as its carry's failing would have, by this run of
// the node or by one started since, and asks it to go on. The
// looks are handed their time, and the hour the limits count is
// passed by a book that has counted nothing, as the node's is by
// then.
#[tokio::test]
async fn a_look_before_there_is_room_asks_nothing_and_the_look_at_it_brings_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    let early = room - jiff::SignedDuration::from_millis(1);
    skiff.failed_untold_at(early);
    skiff.failed_untold_at(early);
    assert!(
        !dir.path().join("given").exists(),
        "a look a millisecond before there is room starts nothing"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and tells nobody again");
    assert_eq!(
        rooms_kept(&skiff, began),
        [room],
        "and keeps nothing more of it"
    );
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    skiff.failed_untold_at(room);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once to go on: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        asked
            .text
            .contains("You run again here, on skiff, from your log"),
        "{}",
        asked.text
    );
    assert_eq!(
        (told_kept(&skiff, began), rooms_kept(&skiff, began)),
        (2, vec![room]),
        "the record keeps that it was done, and that it is owed no more"
    );
}

// The same rule, where the limits still stand as its start is
// asked again: it is paced once more and nobody is told of it a
// second time, since whoever answers for it heard once that its
// node asks again by itself. Its record gains no line: one a
// minute, for the week a carry is looked for, would grow a record
// that every look reads whole.
#[tokio::test]
async fn a_return_paced_again_as_it_is_asked_is_kept_owed_again_and_nobody_is_told_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    let said = asked_again(&skiff, owed_one(&skiff, began)).await;
    assert_eq!(
        said.len(),
        1,
        "its log says once that it is paced still: {said:?}"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the limits stand still, so no holder is given anything"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "nobody is told of it a second time"
    );
    assert_eq!(
        rooms_kept(&skiff, began),
        [room],
        "its record says once that it is owed a start, and gains no line as it is paced again"
    );
}

// A minute rounded down passes every other case here, and a look
// at a minute rounded down asks before the limits have room and is
// paced again for nothing. So the book the look at the first
// minute asks is one filled later, to a time off the whole minute.
// The minute the limits say then is held in the node's memory and
// in no line, so it is read by which look takes the failure. Each
// of those looks asks a book that has counted nothing: one that
// took the failure would bring the session back and keep its mark,
// so that none is held shows the look left it.
#[tokio::test]
async fn a_return_paced_again_is_asked_at_the_first_whole_minute_the_limits_have_room_no_sooner() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    let later = filled_later(&mut skiff, dir.path());
    skiff.failed_untold_at(room);
    tokio::time::timeout(PATIENCE, let_go_of_its_own(&skiff))
        .await
        .expect("the look's task lets go of it once the limits pace it again");
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    // Twice, since a look that reads the held minute must leave it
    // held for the next.
    let early = later - jiff::SignedDuration::from_millis(1);
    skiff.failed_untold_at(early);
    skiff.failed_untold_at(early);
    assert_eq!(
        own_held(&skiff),
        0,
        "neither of two looks a millisecond before {later}, the first whole minute at or \
         after the limits have room, takes a failure as its own to act on"
    );
    assert_eq!(
        (told_kept(&skiff, began), rooms_kept(&skiff, began)),
        (1, vec![room]),
        "nobody is told again, and the record keeps the first minute and no line more"
    );
    skiff.failed_untold_at(later);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "the look at that minute has its holder given pi's bare resume of it: {given:?}"
    );
}

// The newer minute is held by the run of the node that was paced
// again and by nothing else. A node started since reads the minute
// its record keeps, which is past by then, and asks at its first
// look: one ask, which the limits pace again where they stand
// still, and let where they have room.
#[tokio::test]
async fn a_node_started_since_a_return_was_paced_again_asks_it_at_its_first_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    let later = filled_later(&mut skiff, dir.path());
    let said = asked_again(&skiff, owed_one(&skiff, began)).await;
    assert_eq!(
        said,
        [format!(
            "the session of the failed carry s-harbour:{began} is paced still, so it is \
             asked again at the first look from {} on",
            later.strftime("%H:%MZ")
        )],
        "the run that asked it holds a minute later than the one its record keeps"
    );
    // A node started since holds nothing in memory, and the hour
    // the limits count is over by a book that counted nothing.
    skiff.kept_failed = Arc::default();
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    skiff.failed_untold_at(room);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its look at the minute the record keeps has its holder given pi's bare resume: \
         {given:?}"
    );
}

// One the limits paced is owed its start with no end, as one the
// stop held is: limits that stayed full past the week its carry is
// looked for left it closed for good, with nobody told. The look
// is handed a time eight days past the minute its record keeps,
// and asks a book that has counted nothing.
#[tokio::test]
async fn a_return_the_limits_paced_is_asked_its_start_past_the_week_its_carry_is_looked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-days-on")));
    skiff.failed_untold_at(room + jiff::SignedDuration::from_hours(8 * 24));
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it, eight days on: {given:?}"
    );
}

// Where the limits pace a return again as it is asked, nobody is
// told, so the node's log is the one place that says why the
// session stays closed and from which minute it is asked again.
// The book was filled between the two times read here, so the
// minute is one of the whole ones an hour on from them, laid here
// and not read off the node's record.
#[tokio::test]
async fn a_return_paced_still_as_it_is_asked_says_in_the_log_when_it_is_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = jiff::Timestamp::now();
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let after = jiff::Timestamp::now();
    let said = asked_again(&skiff, owed_one(&skiff, began)).await;
    let mut wanted = Vec::new();
    let mut minute = minute_with_room(before);
    while minute <= minute_with_room(after) {
        wanted.push(format!(
            "the session of the failed carry s-harbour:{began} is paced still, so it is \
             asked again at the first look from {} on",
            minute.strftime("%H:%MZ")
        ));
        minute += jiff::SignedDuration::from_mins(1);
    }
    let [line] = said.as_slice() else {
        panic!("its log says once that it is paced still: {said:?}");
    };
    assert!(
        wanted.contains(line),
        "with the minute it is asked again from: {line}; where one of these was wanted: \
         {wanted:?}"
    );
}

// The same line of a return the person's stop held: once the stop
// is let go its start is asked, and where agents filled their hour
// meanwhile the limits pace it for the first time, so the line
// says it is paced and not that it is paced still. The book is
// filled at a time laid here, to the millisecond as the book keeps
// it, so the minute the log and the record say is held exactly.
#[tokio::test]
async fn a_return_the_stop_held_that_the_limits_then_pace_says_so_in_the_log_and_is_kept_owed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    skiff.starts.resume().expect("the person lets the stop go");
    agents_resumed_their_most(&skiff);
    let filled = jiff::Timestamp::now().as_millisecond();
    let filled = jiff::Timestamp::from_millisecond(filled).expect("a time");
    agents_started_their_most_at(&skiff, filled);
    let said = asked_again(&skiff, owed_one(&skiff, began)).await;
    let room = minute_with_room(filled);
    assert_eq!(
        said,
        [format!(
            "the session of the failed carry s-harbour:{began} is paced, so it is asked \
             again at the first look from {} on",
            room.strftime("%H:%MZ")
        )],
        "its log says once that the limits pace it, and from which minute it is asked again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the limits stand, so no holder is given anything"
    );
    assert_eq!(
        (told_kept(&skiff, began), rooms_kept(&skiff, began)),
        (1, vec![room]),
        "nobody is told again, and it is kept as owed its start from that minute"
    );
}

// A return owed since the limits paced it is passed over while
// the person's stop of agents' starts stands, as one the stop
// itself held is. Asked then, the stop would refuse it and whoever
// answers for it would be told again of a session nothing changed
// for. The look after the stop is let go brings it back.
#[tokio::test]
async fn a_look_while_the_persons_stop_stands_asks_nothing_of_a_paced_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    // The hour the limits count is over, by a book that counted nothing.
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    skiff.failed_untold_at(room);
    skiff.failed_untold_at(room);
    // A look hands what it asks to a task of its own, so that it
    // asked nothing is read by the mark it lays on a failure before
    // it hands it on, and read first: were one laid and gone again
    // by now, its task would have told of the carry once more.
    let taken = skiff.kept_failed.lock().expect("its own failures").len();
    assert_eq!(
        taken, 0,
        "a look while the stop stands takes no failure as its own to act on"
    );
    assert!(
        !dir.path().join("given").exists(),
        "so it starts nothing, though the limits have room"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and tells nobody again");
    assert_eq!(
        rooms_kept(&skiff, began),
        [room],
        "and keeps nothing more of it"
    );
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.failed_untold_at(room);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "the look after the stop is let go has its holder given pi's bare resume: {given:?}"
    );
    assert_eq!(
        told_kept(&skiff, began),
        2,
        "told of twice in all: as it failed, and once it was brought back"
    );
    assert_eq!(
        rooms_kept(&skiff, began),
        [room],
        "and kept as owed a start the once"
    );
}

/// Why WCJQSG's carry of HARBOR's session fails at its share, in
/// the cases that hold what WCJQSG is then told.
const UNSHARED: &str = "tern hasn't said it holds the done file";

/// What WCJQSG, who ordered the carry of HARBOR's session that
/// failed at its share, is told up to why skiff's node didn't bring
/// the session back.
fn told_until_why() -> String {
    format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its share step, \
         and skiff's node carries it no further: {UNSHARED}. Nothing was started on \
         tern, and HARBOR doesn't run again here, on skiff: "
    )
}

/// The one thing skiff's node told WCJQSG.
fn told_whole(skiff: &Shared<Memory>) -> String {
    let said = said_to(skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("whoever ordered the carry is told once: {said:?}");
    };
    told.text.clone()
}

// The limits' refusal ends by telling its asker to tell its
// orchestrator, and the asker of the start that brings a session
// back is the node: told with that ending, whoever was told the
// session rests closed read an order given to nobody they are.
// What they are told is held whole: the refusal with that ending
// off it, then that the node, said by its machine's name since
// whoever is told may stand on another, asks again by itself and
// from which minute: the first whole one at or after an hour from
// when the book was filled, laid here and not read off the node's
// record. The minutes the refusal counts are from when it was
// asked, between the two times read here, and its clock is laid in
// the zone the refusal's maker lays it in, the system's.
// Either of the tellings those two reads allow passes, since the
// refusal reads its own clock and a minute may turn between them.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_the_limits_paced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    agents_resumed_their_most(&skiff);
    // To the millisecond, as the book keeps a start's time: a finer
    // one a hair past a whole minute would round up a minute late.
    let filled = jiff::Timestamp::now().as_millisecond();
    let filled = jiff::Timestamp::from_millisecond(filled).expect("a time");
    agents_started_their_most_at(&skiff, filled);
    let before = jiff::Timestamp::now();
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let after = jiff::Timestamp::now();
    let room = filled + jiff::SignedDuration::from_hours(1);
    let minutes = |from: jiff::Timestamp| {
        let left = room.duration_since(from).as_millis();
        u64::try_from(left).unwrap_or(0).div_ceil(60_000)
    };
    let clock = room
        .to_zoned(jiff::tz::TimeZone::system())
        .strftime("%H:%M");
    let up = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    let from = room.round(up).expect("a whole minute");
    let from = from.strftime("%H:%MZ");
    let wholes: Vec<String> = (minutes(after)..=minutes(before))
        .map(|minutes| {
            format!(
                "{}agents started {most} sessions through this node in the last hour, and \
                 they start at most {most} an hour; there is room again in {minutes} minutes, \
                 at {clock}, so ask again then. That was said to skiff's node, which asked \
                 the start: it asks it again by itself at its first look from {from} on, so \
                 nothing is asked of whoever reads this.",
                told_until_why(),
                most = starts::NODE_AN_HOUR
            )
        })
        .collect();
    let told = told_whole(&skiff);
    assert!(
        wholes.contains(&told),
        "told whole, the refusal's order to its asker off it: {told}; where one of \
         these was wanted: {wholes:?}"
    );
}

// The same of the person's stop: its refusal ends the same way,
// and the node asks again by itself once the stop is let go.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_the_persons_stop_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let whole = format!(
        "{}the person stopped agents starting sessions, and only they resume it, with \
         `mycelium starts resume`. That was said to skiff's node, which asked the start: \
         it asks it again by itself at its first look after the person resumes them, so \
         nothing is asked of whoever reads this.",
        told_until_why()
    );
    assert_eq!(told_whole(&skiff), whole, "told whole");
}

// Where whether the person's stop stands can't be told, agents'
// starts are held as the stop holds them, and the node asks the
// start again at its first look once it can tell. That refusal
// ends in no order to its asker, so it was told as it is, and
// whoever read it couldn't tell that anything asks again, nor
// what mends it and where. The book's folder is a file here, so
// nobody can ask after a stop beside it, whoever runs the case;
// the fault is said as the system says it of that very path.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_held_while_the_stop_cant_be_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    let no_folder = dir.path().join("no-folder");
    fs::write(&no_folder, "").expect("a file where the book's folder would be");
    skiff.starts = Arc::new(starts::Starts::at(no_folder.join("starts")));
    let stop = no_folder.join("starts.stopped");
    let fault = fs::symlink_metadata(&stop).expect_err("no stop can be asked after there");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let whole = format!(
        "{}agents' starts are held, since whether the person stopped them can't be told \
         from {}: {fault}. That was said to skiff's node, which asked the start: it asks it \
         again by itself at its first look after it can read that path and finds no stop \
         there. Making the path one skiff's node can read mends it, which is for whoever \
         keeps skiff to do; no call of mycelium's does: {}.",
        told_until_why(),
        stop.display(),
        crate::acts::TELLS
    );
    assert_eq!(told_whole(&skiff), whole, "told whole");
    assert_eq!(
        held_kept(&skiff, began),
        1,
        "and it is kept as owed its start, for the look that can tell to ask"
    );
}

/// Has WCJQSG's carry of HARBOR's session fail at its share on
/// skiff, whose node then does what it does of a failed carry.
async fn share_fails(skiff: &Shared<Memory>, session: &Session, began: jiff::Timestamp) {
    let failing = carry_fails(skiff, (session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
}

/// What skiff's node tells WCJQSG late of the carry ordered at
/// `began`, once it has brought HARBOR's session back and kept
/// that it told: the opening up to the time its record keeps the
/// carry as failed at, and what follows that time.
async fn told_late(skiff: &Shared<Memory>, dir: &Path, began: jiff::Timestamp) -> (String, String) {
    let telling = Box::pin(told_times(skiff, began, 2));
    let (_given, _let_go) = given_and_held(dir, telling).await;
    let said = said_to(skiff, "WCJQSG");
    let [_, late] = said.as_slice() else {
        panic!("whoever ordered the carry is told a second time, once: {said:?}");
    };
    let (opening, rest) = (late.text.split_once(" failed at "))
        .unwrap_or_else(|| panic!("it says when the carry was kept as failed: {}", late.text));
    let (_at, after) = (rest.split_once(", and "))
        .unwrap_or_else(|| panic!("and what became of what held it: {}", late.text));
    (opening.to_owned(), after.to_owned())
}

// What whoever ordered the carry hears late, once what held the
// return is gone, opens by saying what held it and on which
// machine. Whoever reads it may run on another, where «this
// machine» is its own, so the machine is said by its name. The
// person's stop, let go: the next look of a node started since,
// which knows no failure as its own to tell of, brings the
// session back.
#[tokio::test]
async fn whoever_ordered_a_carry_hears_on_which_machine_the_persons_stop_held_its_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    share_fails(&skiff, &session, began).await;
    skiff.kept_failed = Arc::default();
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.settle_carries();
    let (opening, after) = told_late(&skiff, dir.path(), began).await;
    assert_eq!(
        opening,
        "The person's stop of agents' starts on skiff kept closed the session of a carry its \
         node kept as",
        "it opens by what held the return, and on which machine"
    );
    assert!(
        after.starts_with("is let go now. The carry of HARBOR ("),
        "then that the stop is let go, before what it would have told: {after}"
    );
}

// The same of the limits: the look is handed a time two hours on,
// past the hour they count, and a book that has counted nothing,
// as the node's is by then.
#[tokio::test]
async fn whoever_ordered_a_carry_hears_on_which_machine_the_limits_paced_its_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    agents_resumed_their_most(&skiff);
    agents_started_their_most_at(&skiff, jiff::Timestamp::now());
    share_fails(&skiff, &session, began).await;
    skiff.kept_failed = Arc::default();
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-two-hours-on")));
    skiff.failed_untold_at(jiff::Timestamp::now() + jiff::SignedDuration::from_hours(2));
    let (opening, after) = told_late(&skiff, dir.path(), began).await;
    assert_eq!(
        opening,
        "The limits pacing agents' starts on skiff kept closed the session of a carry its node \
         kept as",
        "it opens by what held the return, and on which machine"
    );
    assert!(
        after.starts_with("have room now. The carry of HARBOR ("),
        "then that the limits have room, before what it would have told: {after}"
    );
}

// A return owed since the limits paced it, asked again as the
// person's stop is made, is refused by the stop. Told of once
// more then, it would be in words that say the limits have room
// now, of a session nothing changed for. It is kept as
// owed its start once the stop is let go and told to nobody, as one
// paced again is, so the node's log is where it says why and until
// when. What a look hands its task is done here in the case's own
// turn, since a stop made between the look and its task's ask is a
// race no case can lay.
#[tokio::test]
async fn a_paced_return_the_stop_refuses_as_it_is_asked_is_kept_owed_and_nobody_is_told_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    // The hour the limits count is over, by a book that counted nothing.
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    let owed = owed_one(&skiff, began);
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let said = asked_again(&skiff, owed).await;
    assert_eq!(
        said,
        [format!(
            "the session of the failed carry s-harbour:{began} is held by the person's stop \
             of agents' starts, so it is asked again at the first look after the stop is let \
             go"
        )],
        "its log says once that the stop holds it, and when it is asked again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the stop stands, so no holder is given anything"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nobody is told again");
    assert_eq!(
        held_kept(&skiff, began),
        1,
        "it is kept as owed a start once the stop is let go"
    );
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.failed_untold_at(room);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert!(
        given.ends_with(&[
            "pi".to_owned(),
            "--session".to_owned(),
            "s-harbour".to_owned()
        ]),
        "the look after the stop is let go has its holder given pi's bare resume: {given:?}"
    );
}
