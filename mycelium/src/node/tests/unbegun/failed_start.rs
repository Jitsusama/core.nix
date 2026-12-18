//! The tests of a carry kept as failed at its start step: its start
//! was asked of the machine it went to and the answer never came, as
//! where the link drops before that machine answers. The session has
//! ended where it left and may run where it went or nowhere, and only
//! that machine's node can say which. So the node that carried it on
//! asks that node after it, once the wait the start was asked with is
//! over and no end of a link can still hold the start, and runs the
//! session again where it left on that node's yes alone.

use super::still_arriving::tern_says_no;
use super::*;
use crate::link::starts::START_ANSWERED_WITHIN;

/// What a carry's start step says where the link to tern dropped
/// before tern answered the start.
const DROPPED: &str = "HARBOR didn't start on tern: the link to tern dropped before it \
                       answered; what didn't start stays in the handover, for the person's \
                       carry to start";

/// Longer ago than a carry's start is waited on for its answer.
const WAITED: Duration = Duration::from_secs(START_ANSWERED_WITHIN.as_secs() + 1);

/// Half a minute short of how long a carry's start is waited on.
const WAITING: Duration = Duration::from_secs(START_ANSWERED_WITHIN.as_secs() - 30);

/// Has skiff's record say that its node kept each failure of a carry
/// `ago` before now, as one that failed then stands.
fn failed_ago(skiff: &Shared<Memory>, ago: Duration) {
    let ago = jiff::SignedDuration::try_from(ago).expect("a span");
    let said = (jiff::Timestamp::now() - ago).to_string();
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let written: Vec<String> = (kept.lines())
        .map(|line| serde_json::from_str::<Value>(line).expect("a line of its record"))
        .map(|mut line| {
            if line.get("failed").is_some() && line.get("session").is_none() {
                line["said"] = json!(said);
            }
            line.to_string()
        })
        .collect();
    fs::write(&skiff.carries, written.join("\n") + "\n").expect("its record is written");
}

/// Skiff's carry of HARBOR's session to tern that WCJQSG ordered,
/// kept `ago` before now as failed at its start step, the link to
/// tern having dropped before tern answered the start: its harness
/// knowing the step of a start that began nothing, no start marked
/// beside its done file, its session closed, and nothing started
/// again here. With it, when the carry began.
async fn failed_at_its_start(dir: &Path, ago: Duration) -> (Shared<Memory>, jiff::Timestamp) {
    let (skiff, session, began) = carried_on(dir, "WCJQSG");
    harness_knows_unsent(&skiff);
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", DROPPED)).await;
    failed_ago(&skiff, ago);
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
    assert!(
        !dir.join("given").exists(),
        "and nothing is started again here"
    );
    (skiff, began)
}

/// What the holder in `dir` is given as skiff brings HARBOR's session
/// back from a carry that failed at its start step, the carry then
/// standing failed by the step that says nothing began where it
/// went, its word left, its orderer told that tern's node said so
/// and its session asked to go on.
async fn comes_back_from_its_start(skiff: &Shared<Memory>, dir: &Path, began: jiff::Timestamp) {
    let (given, _let_go) = given_and_held(dir, Box::pin(told_again(skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert_eq!(
        stands_as(skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed, by the step a harness believes of a start that began \
         nothing"
    );
    let word = word_left(skiff, "s-harbour").expect("its word is left in its handover");
    assert_eq!(word["step"], json!("start-unsent"), "by that step");
    let told = said_to(skiff, "WCJQSG");
    let last = told.last().expect("its orderer is told");
    for words in [
        "tern's node answered that the arrival of HARBOR began no session there, after its \
         carry was kept as failed at its start step.",
        "HARBOR runs again on skiff",
    ] {
        assert!(last.text.contains(words), "{words}: {}", last.text);
    }
    let asked = said_to(skiff, "HARBOR");
    let last = asked.last().expect("its session is asked");
    assert_eq!(last.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        last.text.contains("You run again here, on skiff"),
        "{}",
        last.text
    );
}

/// Has tern's link hear the ask after HARBOR's arrival, by its
/// session alone, and answer that none began there.
async fn tern_says_none_began(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    writing: &mut OwnedWriteHalf,
) {
    let asked = heard(lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Unbegun": {"session": "s-harbour"}}),
        "tern is asked after the arrival, by its session alone"
    );
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(writing, &yes).await;
}

/// Keeps in skiff's record a carry of `session`, which answers as
/// `address`, from here to the machine `to`, ordered `ordered`
/// before now and failed at its start step, its failure told: as
/// [`failed_at_its_start`] leaves HARBOR's, by the record alone.
fn also_failed_at_its_start(
    skiff: &Shared<Memory>,
    (session, address): (&str, &str),
    to: &str,
    ordered: jiff::SignedDuration,
) {
    let began = (jiff::Timestamp::now() - ordered).to_string();
    let carry = json!({"at": began, "by": "WCJQSG", "session": session,
                       "address": address, "quest": QUEST, "from": "skiff", "to": to,
                       "why": "skiff is short of memory", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let id = format!("{session}:{began}");
    let failure = json!({"failed": id, "step": "start",
                         "said": jiff::Timestamp::now().to_string(),
                         "why": DROPPED, "asked": {"by": "Person"}});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.keep_failed_told(&[id]);
}

/// Waits until skiff's node has asks after its carries out, as one
/// woken between two looks has once it has asked: bounded, so a
/// node that is never woken is a fault said here.
async fn asks_go_out(skiff: &Shared<Memory>) {
    let wait = async {
        while !asks_out(skiff) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, wait)
        .await
        .expect("the node is woken and asks within half a minute");
}

// A carry whose link drops before its start is answered, as where
// both nodes are begun again under it, stands failed at its start
// step, by which a start may have been asked where it went: the
// node it left starts nothing again on a guess, and where that
// start never reached the other machine the session runs on
// neither. So the node it left asks the node of the machine it
// went to, and on that node's yes runs the session again where it
// left: no longer read as away, and held once.
#[tokio::test]
async fn a_carry_failed_at_its_start_brings_its_session_back_once_where_it_went_says_none_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_start(dir.path(), WAITED).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    tern_says_none_began(&mut lines, &mut writing).await;
    comes_back_from_its_start(&skiff, dir.path(), began).await;
    let away = skiff.carried_away().expect("its carries read");
    assert!(
        !away.contains("s-harbour"),
        "brought back, it reads as carried away no more: {away:?}"
    );
    assert!(
        !handover_of(&skiff).join("s-harbour.unbegun").exists(),
        "no start was marked beside its done file, so none is marked as one that began nothing"
    );
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern's node said none began there, and the record says where"
    );
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "and a carry no longer failed at its start step is asked after no more"
    );
}

// The other side of the same carry: the start reached the machine it
// went to before the link dropped, and the session stands there.
// That machine's node says no, and nothing is started where the
// session left, so it never runs twice.
#[tokio::test]
async fn a_carry_failed_at_its_start_whose_session_stands_where_it_went_starts_none_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_start(dir.path(), WAITED).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let why = "tern can't say that arrival began no session: it stands here, running";
    tern_says_no(&skiff, (&mut lines, &mut writing), why).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_none(),
        "and no word is left in its handover for a harness to open its log on"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nor is anybody told again");
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "and a look right after asks nothing again"
    );
}

// A node begun again between the failure and the answer keeps
// nothing of the run before but its record of carries, and by that
// record it asks after the carry and brings the session back as the
// node that kept the failure would have.
#[tokio::test]
async fn a_node_begun_again_asks_after_a_carry_that_failed_at_its_start_before_it_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_start(dir.path(), WAITED).await;
    // As a node started again stands: it kept none of this itself.
    let mut again = skiff.clone();
    again.kept_failed = Arc::default();
    again.unbegun = Arc::default();
    let (mut lines, mut writing) = carried(&again, &terns_end()).await;
    again.settle_carries();
    tern_says_none_began(&mut lines, &mut writing).await;
    comes_back_from_its_start(&again, dir.path(), began).await;
}

// The start a carry asks is waited on for a minute and a half, and
// its frame says so: an end of a link that holds the start for a
// node that is away hands it on inside that wait, and no later. A
// yes from the machine it went to inside that wait could be
// followed by the start itself, and the session would run twice. So
// a carry failed at its start step is asked after only once that
// wait is over, counted from when the failure was kept.
#[tokio::test]
async fn a_carry_failed_at_its_start_is_asked_after_only_once_its_starts_wait_is_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_start(dir.path(), WAITING).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "half a minute short of the wait its start was asked with, it is asked after by none"
    );
    failed_ago(&skiff, WAITED);
    skiff.settle_carries();
    tern_says_none_began(&mut lines, &mut writing).await;
}

// Nothing looks between two minutes' looks, and a session that runs
// nowhere waits on each second of them. So the carry is asked after
// as the wait its start was asked with ends, by the node itself.
#[tokio::test]
async fn a_carry_failed_at_its_start_is_asked_after_as_its_starts_wait_ends_with_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_start(dir.path(), WAITING).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "inside the wait its start was asked with, it is asked after by none"
    );
    // The half minute left passes, on the record and on the node's clock.
    failed_ago(&skiff, WAITED);
    passes(Duration::from_secs(31)).await;
    tern_says_none_began(&mut lines, &mut writing).await;
}

// The link that dropped under the start is the link the ask needs.
// A carry asked after while no link reaches the machine it went to
// is asked nothing, at no cost to that machine, and is asked after
// as a link takes that machine's asks again, by no look.
#[tokio::test]
async fn a_carry_no_link_reached_is_asked_after_as_a_link_takes_its_machines_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_start(dir.path(), WAITED).await;
    skiff.settle_carries();
    asks_in(&skiff).await;
    assert!(
        !dir.path().join("given").exists(),
        "with no link to tern nothing is asked, and nothing is started"
    );
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    tern_says_none_began(&mut lines, &mut writing).await;
    comes_back_from_its_start(&skiff, dir.path(), began).await;
}

// What bounds a look bounds what wakes the asking between two. It
// asks after the carries it was woken for and no other, one of a
// machine and four at the most: six carries whose starts' waits
// end together, two of them to one machine, are four asks to four
// machines. The rest are asked after at the look that follows, and
// a carry ordered more than a day ago by nothing.
#[tokio::test]
async fn the_asking_woken_asks_a_machine_after_one_carry_and_after_four_at_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_start(dir.path(), WAITING).await;
    let second = jiff::SignedDuration::from_secs(1);
    let mut ends = vec![end_of(&skiff, "tern").await];
    also_failed_at_its_start(&skiff, ("s-finch", "FINCH1"), "tern", second);
    for (machine, address) in [
        ("heron", "HERON1"),
        ("kite", "KITE01"),
        ("gull", "GULL01"),
        ("wren", "WREN01"),
    ] {
        also_failed_at_its_start(&skiff, (&format!("s-{machine}"), address), machine, second);
        ends.push(end_of(&skiff, machine).await);
    }
    let longer = jiff::SignedDuration::from_hours(25);
    also_failed_at_its_start(&skiff, ("s-swift", "SWIFT1"), "swift", longer);
    ends.push(end_of(&skiff, "swift").await);
    failed_ago(&skiff, WAITING);
    skiff.settle_carries();
    assert_eq!(
        asked_next(&skiff, &mut ends).await,
        None,
        "inside the waits their starts were asked with, a look asks after none of them"
    );
    // The half minute left passes, on the record and on the node's clock.
    failed_ago(&skiff, WAITED);
    passes(Duration::from_secs(31)).await;
    asks_go_out(&skiff).await;
    let mut woken = Vec::new();
    while let Some(asked) = asked_next(&skiff, &mut ends).await {
        woken.push(asked);
    }
    let machines: HashSet<&String> = woken.iter().map(|(machine, _)| machine).collect();
    assert_eq!(
        (woken.len(), machines.len()),
        (4, 4),
        "woken, it asks after four carries, each of another machine: {woken:?}"
    );
    skiff.settle_carries();
    let mut looked = Vec::new();
    while let Some(asked) = asked_next(&skiff, &mut ends).await {
        looked.push(asked);
    }
    assert!(
        !looked.is_empty() && looked.iter().all(|asked| !woken.contains(asked)),
        "the rest are asked after at the look after: {looked:?} after {woken:?}"
    );
    let swift = "swift".to_owned();
    assert!(
        (woken.iter().chain(&looked)).all(|(machine, _)| *machine != swift),
        "and the carry ordered 25 hours ago by nothing: {woken:?}, {looked:?}"
    );
}

// A link that comes back wakes the asking for one carry of its
// machine, whatever went there: of two carries to one machine that
// no link reached, one is asked after as the link takes that
// machine's asks, and the other at a look once its own wait is
// over, so a machine many carries went to is asked of one at a time.
#[tokio::test]
async fn a_link_that_comes_back_costs_its_machine_one_ask_however_many_carries_went_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_start(dir.path(), WAITED).await;
    let second = jiff::SignedDuration::from_secs(1);
    also_failed(&skiff, ("s-finch", "FINCH1"), "tern", second);
    // Two looks, each asking after one of the two with no link to reach tern.
    for _ in 0..2 {
        skiff.settle_carries();
        asks_in(&skiff).await;
    }
    let mut ends = [end_of(&skiff, "tern").await];
    asks_go_out(&skiff).await;
    let (_, first) = asked_next(&skiff, &mut ends)
        .await
        .expect("tern is asked after one of them as its link takes its asks");
    assert_eq!(
        asked_next(&skiff, &mut ends).await,
        None,
        "and after no other by what woke the asking"
    );
    passes(Duration::from_secs(61)).await;
    skiff.settle_carries();
    let (_, next) = asked_next(&skiff, &mut ends)
        .await
        .expect("the other is asked after at a look, its own wait over");
    assert_ne!(first, next, "each session's carry is asked after once");
}

// The machine a carry went to holds a session as being reopened
// from the moment a start of it is handed to its node until that
// start is answered. Between the two no hold names the session yet,
// and a yes then would be followed by the session beginning there.
#[tokio::test]
async fn a_machine_says_no_of_an_arrival_whose_start_is_in_hand_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    let now = std::time::Instant::now();
    let held = machine.lock().reopening.hold("s-harbour", now);
    let number = held.expect("nothing else holds it");
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(format!("{CANT_SAY}a start of it is in hand here")),
        "a start of it is being begun here, and may begin it yet"
    );
    machine.lock().reopening.let_go("s-harbour", number);
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Ok(json!("Noted")),
        "that start answered and left nothing here, so none began"
    );
}
