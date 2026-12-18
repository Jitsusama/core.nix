//! The tests of a carry a node carried on whose start the person's
//! stop of agents' starts refused on the node's own machine: the
//! start began nowhere, so the session is owed a start where it was,
//! which the stop holds back while it stands and a look asks once it
//! is let go. Beside them, the two of a start the limits pacing
//! agents refused there, which began nowhere the same: what the node
//! then does to bring the session back, by whether it still lists
//! the session.

use super::begins_again::booked_last;
use super::carry_failed::{
    QUEST, arose_kept, arrival_answered, carried_on, carried_on_listed, carry_fails,
    given_and_held, harness_knows_unsent, said_to, stands_as, tern_stands_ready, told_kept,
};
use super::*;

/// Skiff as its node carries on a carry it made itself, to ease its
/// machine, of HARBOR's session to tern: asking as an agent in the
/// fence, its starts counted toward the session, with tern ready and
/// the session's harness one that knows a start that never left.
pub(super) fn eased(dir: &Path) -> (Shared<Memory>, Session, jiff::Timestamp) {
    eases(dir, carried_on(dir, "node@skiff"))
}

/// What [`eased`] makes of skiff as `carried`, a carry it carries on
/// for its own node.
pub(super) fn eases(
    dir: &Path,
    (mut skiff, session, began): (Shared<Memory>, Session, jiff::Timestamp),
) -> (Shared<Memory>, Session, jiff::Timestamp) {
    runs_commands(&mut skiff, dir);
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: Some("s-harbour".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    (skiff, session, began)
}

/// The lines of skiff's record of carries that say the failed carry
/// of HARBOR's session ordered at `began` is owed a start here.
pub(super) fn held_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> usize {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["held"] == json!(format!("s-harbour:{began}")))
        .count()
}

/// Has skiff's carry of HARBOR's session fail at the start the
/// person's stop, made once the carry was kept, refuses here, and
/// answers the stop's refusal.
pub(super) async fn fails_at_a_start_the_stop_refused(
    skiff: &Shared<Memory>,
    (session, began): (&Session, jiff::Timestamp),
) -> String {
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let refused = tokio::time::timeout(PATIENCE, arrival_answered(skiff))
        .await
        .expect("the stop answers at once")
        .expect_err("the person's stop refuses an agent's start");
    assert!(
        refused.ends_with(starts::STOPPED_FOR_AN_AGENT),
        "in the stop's words: {refused}"
    );
    let why = format!("HARBOR didn't start on tern: {refused}");
    let failing = carry_fails(skiff, (session, began), "node@skiff", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    refused
}

/// Waits until skiff's record says `times` that it told of the
/// failed carry of HARBOR's session ordered at `began`.
pub(super) async fn told_times(skiff: &Shared<Memory>, began: jiff::Timestamp, times: usize) {
    while told_kept(skiff, began) < times {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// A term of the mover's turn-on (10 December 2026): a node asks
// whether the person's stop stands before it tells a session to
// leave, but the session takes minutes to go, and a stop made
// meanwhile refused the carry's start here, before it was placed
// anywhere. That refusal was counted among no starts that began
// nowhere, so the carry stood failed at its start, by which a start
// may have been asked where it went, and nothing ever brought the
// session back. Nothing left this machine: the carry now stands as
// one whose start was never sent, the stop holds the session closed
// while it stands, and the record keeps that it is owed a start.
#[tokio::test]
async fn a_carrys_start_the_persons_stop_refused_here_began_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed by the step of a start that began nothing"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the stop stands, so no holder is given anything"
    );
    assert_eq!(
        (told_kept(&skiff, began), held_kept(&skiff, began)),
        (1, 1),
        "it is told of once and kept as owed a start here"
    );
}

// Our council on the hold of a machine a carry failed at (000295,
// 11 December 2026): that step was kept as any start that began
// nowhere is, so a node easing its machine held tern for half an
// hour and said its carry failed there, of a stop the person made
// here and a room that was asked nothing. The record now keeps,
// beside the step, that the failure arose here.
#[tokio::test]
async fn a_start_the_persons_stop_refused_is_kept_as_a_failure_arisen_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "the stop is the person's, on this machine, and tern was asked nothing"
    );
}

/// Has agents start, within the hour, as many sessions through
/// skiff's node as the limits let agents start there, each cell
/// of them as many as one cell may and each begun to nothing, so
/// the next agent's start is paced whatever cell it counts toward.
fn agents_started_their_most(skiff: &Shared<Memory>) {
    agents_started_their_most_at(skiff, jiff::Timestamp::now());
}

/// [`agents_started_their_most`], each start booked at `at`, so the
/// limits have room an hour after it.
pub(super) fn agents_started_their_most_at(skiff: &Shared<Memory>, at: jiff::Timestamp) {
    let at = at.as_millisecond();
    let by = By::Agent(crate::declared::Kind::Fence);
    for nth in 0..starts::NODE_AN_HOUR {
        let asked = starts::Kept {
            started_by: Some(format!("OAR{:03}", nth / starts::CELL_AN_HOUR + 1)),
            ..starts::Kept::asked(at, by, &start_of_skiff())
        };
        let admitted = (skiff.starts.admit(asked)).expect("each is within its cell's hour");
        let began_nothing = Err("it began nothing".to_owned());
        skiff.starts.keep(admitted, began_nothing, 0);
    }
}

/// How skiff lists HARBOR's session, if it lists it.
pub(super) fn listed(skiff: &Shared<Memory>) -> Option<record::State> {
    (skiff.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-harbour")
        .map(|one| one.state)
}

/// Has agents start their most through skiff, then asks the start
/// of its carry of HARBOR's session, which the limits pace, and
/// answers what the carry is then told it failed for.
pub(super) async fn paced_at_its_start(skiff: &Shared<Memory>) -> String {
    agents_started_their_most(skiff);
    let refused = tokio::time::timeout(PATIENCE, arrival_answered(skiff))
        .await
        .expect("the limits answer at once")
        .expect_err("the limits pace an agent's start");
    assert!(
        refused.ends_with(starts::PACED_FOR_AN_AGENT),
        "in the limits' words: {refused}"
    );
    format!("HARBOR didn't start on tern: {refused}")
}

// Our council on the word of a start placed nowhere (000299, 11
// December 2026): the pages rest the hold of every carry on two
// refusals this node makes as it admits a start, the person's stop
// and the limits pacing agents, and every case of the word `here`
// was one the stop refused. The limits refuse a carry's start as
// the stop does, before it is placed anywhere, so it began nowhere
// and the failure arose here: the next start, wherever it went,
// would be paced the same. Our council on this case (000300, 11
// December 2026): it passed whatever the node then did to bring
// the session back. Our council on that (000301, 11 December
// 2026): skiff lists no session by that id here, its presence
// reading as none, as on a machine whose node keeps the presences
// itself and takes one away as its session's connection closes.
// So the start that brings it back finds no ended session to
// resume, and its line says it reopens none. Until 11 December
// 2026 that made it new work to the limits, paced as the carry's
// start was, and the session was left closed with nothing asking
// again. It is the node's own return of a session that stood
// here, so it is booked as that session's resume, row or no row,
// and its holder is given it though agents started their most.
#[tokio::test]
async fn a_start_the_limits_paced_is_kept_as_a_failure_arisen_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    assert_eq!(
        listed(&skiff),
        None,
        "skiff lists no session of HARBOR's, its presence reading as none"
    );
    let why = paced_at_its_start(&skiff).await;
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("start", &why));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "the limits are this node's own, and tern was asked nothing"
    );
    assert!(
        given.ends_with(&["pi", "--session", "s-harbour"].map(str::to_owned)),
        "its session is brought back all the same, by pi's bare resume of it: {given:?}"
    );
    let back = booked_last(dir.path());
    assert_eq!(
        (&back["left_with_no_starter"], &back["reopens"]),
        (&json!("s-harbour"), &Value::Null),
        "the book's newest line is the node's own bringing it back, reopening no row: {back}"
    );
    assert_eq!(
        (&back["program"], &back["arrives"]),
        (&json!("pi"), &Value::Null),
        "a start of pi here, and no carry's arrival: {back}"
    );
    assert_eq!(
        (&back["resumes"], &back["refused"], &back["failed"]),
        (&json!("s-harbour"), &Value::Null, &Value::Null),
        "booked as that session's own resume, which the limits pace none of and which held: {back}"
    );
}

// Our council on the case before this one (000301, 11 December
// 2026): which way a paced carry's session comes back turns on
// whether the node still lists it, and no case held the other way.
// Where sessions write their own presence, an ended one's file
// outlasts it, so skiff lists HARBOR's session as ended: the start
// that brings it back is the node's own return of a session that
// stood here, booked as that session's resume, which the limits
// pacing new work leave uncounted, and its holder is given it
// though agents started their most this hour.
// That the limits stood in the way is shown by the pacing start's
// own assert, before the carry fails. The presence says the folder
// its session ran in, as a session's own does, and the carry's line
// keeps that folder, as a running node has both: the resume is
// given in that folder, whichever of the two gave it, within the
// fence the agent asking here declares, and the book says it
// reopens the listed row, which the case before this one has none
// of. Our council on this (000304, 11 December 2026) found nothing
// read after the failure that told the two cases apart.
#[tokio::test]
async fn a_paced_starts_session_still_listed_as_ended_is_resumed_past_the_limits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eases(dir.path(), carried_on_listed(dir.path(), "node@skiff"));
    assert_eq!(
        listed(&skiff),
        Some(record::State::Ended),
        "skiff lists HARBOR's session as ended, its presence outlasting it"
    );
    let why = paced_at_its_start(&skiff).await;
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("start", &why));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        given.ends_with(&["pi", "--session", "s-harbour"].map(str::to_owned)),
        "its holder is given pi's resume of the session: {given:?}"
    );
    let harbour = dir.path().join("harbour");
    assert_eq!(
        Path::new(given_after(&given, "--folder")),
        harbour,
        "in the folder it ran in: {given:?}"
    );
    assert!(
        given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "within the fence the agent asking declares: {given:?}"
    );
    let back = booked_last(dir.path());
    let of = &back["left_with_no_starter"];
    assert_eq!(
        (of, &back["resumes"], &back["refused"], &back["failed"]),
        (
            &json!("s-harbour"),
            &json!("s-harbour"),
            &Value::Null,
            &Value::Null
        ),
        "the book's newest line is that resume, which no limit refused and which held: {back}"
    );
    assert_eq!(
        back["reopens"],
        json!("s-harbour"),
        "and it reopens the row skiff lists: {back}"
    );
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "and the carry's own start is still kept as paced here"
    );
}

// A carry asks its starts one after another, and one this node's
// placement answered nowhere says nothing for the next: where the
// person's stop refused a later one, the carry arose here, as the
// stop alone would have it, and every carry is held, the machine the first
// was placed nowhere for among them.
#[tokio::test]
async fn a_carry_with_a_start_placed_nowhere_and_one_the_stop_refused_is_kept_as_arisen_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: Some("s-harbour".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    harness_knows_unsent(&skiff);
    let nowhere = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(
        nowhere.starts_with("nowhere: "),
        "the first by its own placement: {nowhere}"
    );
    tern_stands_ready(&skiff);
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "the stop refused one of its starts, whatever placement said of another"
    );
}

// Our council on that mend (000264, 10 December 2026): the refusal
// was counted as begun nowhere for every start, but one asked again
// under a name whose first ask a machine answered nothing to may
// have begun where that first ask went, whatever the stop answers
// the second. Counted so, its session would be brought back here
// while it may run there. A first ask the stop refuses began
// nowhere; one asked again leaves that unsaid, as it did before.
#[tokio::test]
async fn a_start_asked_again_that_the_stop_refused_proves_nothing_began_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = eased(dir.path());
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    let by = By::Agent(crate::declared::Kind::Fence);
    let starts = skiff.carry_starts.clone().expect("it carries a carry on");
    for (again, unbegun) in [(false, true), (true, false)] {
        let at = jiff::Timestamp::now().as_millisecond();
        let kept = starts::Kept {
            again,
            ..starts::Kept::asked(at, by, &start)
        };
        starts.asking();
        let refused = skiff
            .admitted(kept, 0)
            .await
            .expect_err("the stop refuses it");
        starts.answered(false);
        assert!(
            refused.ends_with(starts::STOPPED_FOR_AN_AGENT),
            "in the stop's words: {refused}"
        );
        assert_eq!(
            starts.none_left(),
            unbegun,
            "asked again {again}: whether every start of the carry began nowhere"
        );
    }
}

// The same term: once the person lets the stop go, the next look
// brings the session back as the carry's failing would have, by
// this run of the node or by one started since, and asks it to go
// on; while the stop stands a look does nothing of it and tells
// nobody again.
#[tokio::test]
async fn a_session_the_stop_held_closed_is_brought_back_once_the_stop_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        held_kept(&skiff, began),
        1,
        "its record keeps that its session is owed a start here"
    );
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    skiff.settle_carries();
    skiff.settle_carries();
    assert!(
        !dir.path().join("given").exists() && told_kept(&skiff, began) == 1,
        "a look while the stop stands starts nothing and tells nothing more"
    );
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.settle_carries();
    skiff.settle_carries();
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once, however many looks follow: {said:?}");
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
        (told_kept(&skiff, began), held_kept(&skiff, began)),
        (2, 1),
        "the record keeps that it was done, and holds it no more"
    );
}

// A carry is looked for a week from when it was ordered. One whose
// session is owed a start here is looked for with no end: whoever
// answers for it heard that its node asks again by itself, and a
// stop that stood eight days left the session closed for good once
// it was let go, with nobody told. The looks are handed a time
// eight days on.
#[tokio::test]
async fn a_session_the_stop_held_closed_past_a_week_is_brought_back_once_the_stop_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    let later = began + jiff::SignedDuration::from_hours(8 * 24);
    skiff.failed_untold_at(later);
    let taken = skiff.kept_failed.lock().expect("its own failures").len();
    assert_eq!(
        taken, 0,
        "a look while the stop stands takes no failure, eight days on as on the first"
    );
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.failed_untold_at(later);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it, eight days on: {given:?}"
    );
    assert_eq!(
        (told_kept(&skiff, began), held_kept(&skiff, began)),
        (2, 1),
        "the record keeps that it was done, and holds it no more"
    );
}

// A failure a stopped run left untold that is owed no start keeps
// its week: past it a node that kept no line of its telling may
// have told of it long since, so a look eight days on tells nobody
// and takes no failure. The look an hour after its carry was
// ordered tells of it, so it is one a look takes within the week.
#[tokio::test]
async fn a_failure_left_untold_that_is_owed_no_start_is_told_of_within_its_week_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                         "said": jiff::Timestamp::now().to_string(), "why": "it failed"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.failed_untold_at(began + jiff::SignedDuration::from_hours(8 * 24));
    let taken = skiff.kept_failed.lock().expect("its own failures").len();
    assert_eq!(
        taken, 0,
        "a look eight days on takes no failure that is owed no start"
    );
    let told = said_to(&skiff, "OSPREY");
    assert!(told.is_empty(), "and tells its orderer nothing: {told:?}");
    skiff.failed_untold_at(began + jiff::SignedDuration::from_hours(1));
    let told = said_to(&skiff, "OSPREY");
    assert_eq!(
        told.len(),
        1,
        "the look within its week tells its orderer once: {told:?}"
    );
}
