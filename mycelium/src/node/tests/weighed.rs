//! The machine a carry goes to, asked before the session is told anything.
//!
//! On 10 December 2026 a seat was carried from one room to a room
//! beside it whose launcher took no arrival: the seat ended where it
//! ran and nothing started. These tests hold a room's node to asking
//! first, once, with its seat still running: what the room beside
//! declares of its launcher, and then that room's own end of the
//! link, whose yes alone lets the carry be kept and told. The link
//! is a stand-in that speaks by its words, as a node from before the
//! ask would hear them.

use super::carried::{carried, heard};
use super::carried_beside::{as_its_links_end, tells_its_session, told_carrying};
use super::carries_itself::{
    PlayedSession, asks as session_asks, carry_to, listed, skiff_given_a_session_alone,
    told_its_session,
};
use super::run_whole::QUEST;
use super::worker_machine_eases::{its_session_to_tern, shares_its_quest};
use super::*;

mod at_its_own_socket;
pub(super) mod its_words_bound;
mod named;
pub(super) mod on_its_word;

/// What a machine beside answers an arrival weighed that it would let.
pub(super) const WEIGHED: &str = r#"{"Ok":"Weighed"}"#;

/// Stands in for `machine`'s end of its link with `room`: a
/// connection that says it carries an arrival to weigh and nothing
/// else, and answers each ask handed to it with `reply`, a line of
/// JSON, or leaves it unanswered where there is none. Each ask
/// comes back to the test as it was handed. Said by its words, as a
/// node from before the ask would hear them.
pub(super) async fn weighs_beside(
    shared: &Shared<Memory>,
    machine: &str,
    reply: Option<&'static str>,
) -> mpsc::UnboundedReceiver<Value> {
    let carries = json!({"Carry": {"machine": machine, "weighs": true}});
    let (mut lines, mut writing) = carried(shared, &carries).await;
    let (handed, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            if let Some(reply) = reply {
                let reply: Value = serde_json::from_str(reply).expect("a reply is JSON");
                let answer = json!({"ask": asked["ask"], "reply": reply});
                carried::said(&mut writing, &answer).await;
            }
            let _ = handed.send(asked);
        }
    });
    asks
}

/// What a machine beside answers an arrival weighed that it won't let.
const NO: &str = r#"{"Err":"tern would start no arrival for skiff: its launcher is away"}"#;

/// As [`weighs_beside`], each ask answered only once the test says
/// with what, a line of JSON, through what this hands back beside
/// the asks: the first word said answers the first ask handed, and
/// so on. So a test chooses what happens between an ask and its
/// answer, and waits on no clock.
pub(super) async fn weighs_when_told(
    shared: &Shared<Memory>,
    machine: &str,
) -> (
    mpsc::UnboundedReceiver<Value>,
    mpsc::UnboundedSender<&'static str>,
) {
    let carries = json!({"Carry": {"machine": machine, "weighs": true}});
    let (mut lines, mut writing) = carried(shared, &carries).await;
    let (handed, asks) = mpsc::unbounded_channel();
    let (says, mut said) = mpsc::unbounded_channel::<&'static str>();
    let (pending, mut unanswered) = mpsc::unbounded_channel::<Value>();
    tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            let _ = pending.send(asked["ask"].clone());
            let _ = handed.send(asked);
        }
    });
    tokio::spawn(async move {
        while let (Some(reply), Some(ask)) = (said.recv().await, unanswered.recv().await) {
            let reply: Value = serde_json::from_str(reply).expect("a reply is JSON");
            carried::said(&mut writing, &json!({"ask": ask, "reply": reply})).await;
        }
    });
    (asks, says)
}

/// Has kestrel have said, in what skiff keeps in `dir`, that heron
/// was given the quest of skiff's session, as it said of tern.
pub(super) fn heron_given(dir: &Path) {
    let state = dir.join("places").join("state");
    let mark = state.join("siblings").join("heron").join(QUEST);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("kestrel said heron was given the quest");
}

/// Skiff with its session ([`skiff_given_a_session_alone`]), where tern and
/// heron each answer an arrival skiff weighs that they would let it
/// ([`weighs_beside`]): the machine every test of a carry between agents'
/// machines stands in, but those of the ask itself.
pub(super) async fn skiff_given_a_session(dir: &Path, store: &Memory) -> PlayedSession {
    let machine = skiff_given_a_session_alone(dir, store).await;
    for beside in ["tern", "heron"] {
        drop(weighs_beside(&machine, beside, Some(WEIGHED)).await);
    }
    machine
}

/// Why the program on kestrel asks.
const WHY: &str = "tern has more room";

/// The carry of skiff's session to tern that a program on kestrel, which
/// made skiff, asks.
pub(super) fn asks_tern() -> Request {
    let said = json!({"CarryAsked": {
        "quest": QUEST, "to": "tern", "from": "kestrel", "unit": "mover.service", "why": WHY,
    }});
    serde_json::from_value(said).expect("a node of this build reads the ask")
}

/// Why `told` was refused, where it was.
pub(super) fn refused(told: &Answer) -> &str {
    match told {
        Answer::Err(why) => why,
        Answer::Refused(refused) => &refused.why,
        Answer::Ok(_) => "",
    }
}

/// Whether skiff's session was told nothing and no carry is kept.
pub(super) fn untold(dir: &Path) -> bool {
    told_its_session(dir).is_empty() && !dir.join("carries.jsonl").exists()
}

/// The next ask the stand-in for a machine beside was handed, where one
/// comes within a few seconds.
pub(super) async fn handed(asks: &mut mpsc::UnboundedReceiver<Value>) -> Option<Value> {
    tokio::time::timeout(Duration::from_secs(5), asks.recv())
        .await
        .ok()
        .flatten()
}

/// What skiff answers the carry of its session to tern that a program asks,
/// as `end`, with skiff stopped once it has answered: a carry it made where
/// it should have refused goes no further, so a test of a refusal ends
/// where it fails rather than waits on that carry.
async fn asked_of(end: &Shared<Memory>) -> Answer {
    let told = answered(end, Ok(asks_tern())).await;
    end.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    told
}

/// What opens each refusal of a carry the machine beside didn't say yes to.
const UNSAID: &str = "7WRKR1 isn't carried to tern, and still runs on skiff: tern was asked first \
                      whether it would let its arrival, and didn't say it would: ";

#[tokio::test]
async fn a_machine_asks_the_one_beside_once_before_its_session_is_told_and_carries_on_its_yes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&machine, "tern", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_tern())).await;
    // Stopped, so the carry it carries on goes no further.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let asked = handed(&mut asks).await.expect("tern is asked first");
    let command = &asked["asked"]["Weigh"]["start"]["command"];
    let why = format!("asked by mover.service on kestrel: {WHY}");
    assert_eq!(
        (
            &command[3],
            &command[4],
            &command[5],
            &command[6],
            &command[8],
            &command[9]
        ),
        (
            &json!("pi-carry"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("01b2"),
            &json!("node@skiff"),
            &json!(why)
        ),
        "with the arrival its carry will ask, of its seat, as ordered: {asked}"
    );
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "and on tern's yes the carry is made as it was: {told:?}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its seat told once, after the yes"
    );
    assert!(
        dir.path().join("carries.jsonl").exists(),
        "and the carry kept"
    );
    let again = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(again.is_err(), "tern is asked once: {again:?}");
}

#[tokio::test]
async fn a_no_from_the_worker_machine_beside_refuses_the_carry_with_its_session_told_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let no = r#"{"Err":"tern would start no arrival for skiff: its launcher is away"}"#;
    let mut asks = weighs_beside(&machine, "tern", Some(no)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = asked_of(&end).await;
    assert!(handed(&mut asks).await.is_some(), "tern is asked");
    let why = format!("{UNSAID}tern would start no arrival for skiff: its launcher is away");
    assert!(
        refused(&told).contains(&why),
        "refused in tern's own words, saying the seat still runs: {told:?}"
    );
    assert!(
        untold(dir.path()),
        "its seat is told nothing and nothing is kept"
    );
    // Any answer but the one word is no yes.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let _asks = weighs_beside(&machine, "tern", Some(r#"{"Ok":"Noted"}"#)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = asked_of(&end).await;
    assert!(
        refused(&told).contains(UNSAID) && refused(&told).contains("which is no yes"),
        "an answer that is no yes refuses it: {told:?}"
    );
    assert!(untold(dir.path()), "with its seat told nothing");
}

#[tokio::test]
async fn a_machine_beside_with_no_link_or_one_too_old_to_weigh_is_carried_no_session() {
    // No link to tern stands at all.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = asked_of(&end).await;
    assert!(
        refused(&told).contains(UNSAID),
        "a room no link reaches is asked nothing, so says no yes: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    // Tern's end is of a build from before the ask.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "unbegun": true}});
    let (mut lines, _writing) = carried(&machine, &older).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = asked_of(&end).await;
    let old = format!("{UNSAID}tern's link here is too old to carry an arrival to weigh");
    assert!(
        refused(&told).contains(&old),
        "a far build without the word refuses the carry: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let read = tokio::time::timeout(Duration::from_millis(50), heard(&mut lines));
    assert!(read.await.is_err(), "and the link is handed nothing");
}

// The ask is bounded and never made again of itself: an agents' machine
// that answers nothing within its ten seconds is no machine to carry to.
#[tokio::test]
async fn a_machine_beside_that_answers_nothing_in_time_is_carried_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&machine, "tern", None).await;
    let end = as_its_links_end(dir.path(), &machine);
    let began = std::time::Instant::now();
    let told = asked_of(&end).await;
    let took = began.elapsed();
    assert!(handed(&mut asks).await.is_some(), "tern is asked");
    assert!(
        refused(&told).contains(UNSAID),
        "its silence refuses the carry: {told:?}"
    );
    assert!(
        took >= Duration::from_secs(9) && took < Duration::from_secs(25),
        "once its ten seconds are out, and no later: {took:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let again = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(again.is_err(), "and tern isn't asked again: {again:?}");
}

/// The carry of skiff's session to heron that a program on kestrel asks.
pub(super) fn asks_heron() -> Request {
    let said = json!({"CarryAsked": {
        "quest": QUEST, "to": "heron", "from": "kestrel", "unit": "mover.service", "why": WHY,
    }});
    serde_json::from_value(said).expect("a node of this build reads the ask")
}

// The ask of a machine beside was made under the lock every carry of the
// node is made under, so one machine that answered nothing held each other
// carry back for its ten seconds. It is made with no lock held: while tern
// holds its answer, the carry of the same session to heron, which says yes,
// is asked, judged and made. Told by the order of the two answers, and by
// no clock.
#[tokio::test]
async fn a_machine_beside_that_answers_nothing_holds_no_other_carry_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    heron_given(dir.path());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    drop(weighs_beside(&machine, "heron", Some(WEIGHED)).await);
    let end = as_its_links_end(dir.path(), &machine);
    let waits = tokio::spawn({
        let end = end.clone();
        async move { answered(&end, Ok(asks_tern())).await }
    });
    assert!(
        handed(&mut asks).await.is_some(),
        "tern is asked, and holds its answer"
    );
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the carry to heron is made on heron's yes: {told:?}"
    );
    assert!(!waits.is_finished(), "while tern is still waited on");
    says.send(NO).expect("tern says no");
    let first = waits.await.expect("the carry to tern is answered");
    // Stopped, so the carry it carries on goes no further.
    stopped(&machine);
    assert!(
        refused(&first).contains(UNSAID) && refused(&first).contains("its launcher is away"),
        "and tern's no still refuses the carry asked of it: {first:?}"
    );
}

// Why a carry is judged again once its machine has said yes: what happened
// while that machine was asked must be seen. The same session's carry to
// heron is made while tern holds its answer, so tern's yes lets nothing:
// its session was told a carry already, and is told once.
#[tokio::test]
async fn a_yes_that_comes_once_its_session_was_told_another_carry_lets_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    heron_given(dir.path());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    drop(weighs_beside(&machine, "heron", Some(WEIGHED)).await);
    let end = as_its_links_end(dir.path(), &machine);
    let waits = tokio::spawn({
        let end = end.clone();
        async move { answered(&end, Ok(asks_tern())).await }
    });
    assert!(
        handed(&mut asks).await.is_some(),
        "tern is asked, and holds its answer"
    );
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the carry to heron is made meanwhile: {told:?}"
    );
    says.send(WEIGHED).expect("tern says yes");
    let first = waits.await.expect("the carry to tern is answered");
    // Stopped, so the carry it carries on goes no further.
    stopped(&machine);
    let why = refused(&first);
    assert!(
        why.contains("was told a carry to heron") && why.contains("so it is told no other yet"),
        "judged again with tern's yes, it is refused for the carry made since: {first:?}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its seat is told once"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("a carry is kept");
    let to_tern = |line: &&str| {
        serde_json::from_str::<Value>(line).is_ok_and(|line| line["to"] == json!("tern"))
    };
    assert_eq!(
        kept.lines().filter(to_tern).count(),
        0,
        "none to tern: {kept}"
    );
}

// A yes is to one carry: the session, the address it stands by, its
// quest, the machine, who ordered it and why. Judged again as a carry that
// differs in any of them, it is refused, so no yes is spent on a carry its
// machine was never asked of.
#[tokio::test]
async fn a_yes_lets_no_carry_but_the_one_its_worker_machine_was_asked_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    heron_given(dir.path());
    let session = listed(&machine, "01b2");
    let asked = Ask::of(&session, "7WRKR1", (QUEST, "tern"), ("7WRKR1", WHY));
    let others = [
        Ask::of(&session, "7WRKR2", (QUEST, "tern"), ("7WRKR1", WHY)),
        Ask::of(&session, "7WRKR1", ("QEST-OTHER", "tern"), ("7WRKR1", WHY)),
        Ask::of(&session, "7WRKR1", (QUEST, "heron"), ("7WRKR1", WHY)),
        Ask::of(&session, "7WRKR1", (QUEST, "tern"), ("node@skiff", WHY)),
        Ask::of(
            &session,
            "7WRKR1",
            (QUEST, "tern"),
            ("7WRKR1", "another reason"),
        ),
    ];
    for other in others {
        let mut first = Owing::default();
        let owed = machine.let_first(asked.clone(), &mut first);
        assert!(owed.is_err(), "its room is yet to be asked: {owed:?}");
        let asks = machine.asks_first(&mut first).await;
        assert_eq!(asks, Ok(true), "tern is asked and says yes");
        let let_go = machine.let_first(asked.clone(), &mut first);
        assert_eq!(let_go, Ok(()), "which lets the carry it was asked of");
        let why = machine.let_first(other.clone(), &mut first);
        let why = why.expect_err("and no other");
        assert!(
            why.contains(", and still runs on skiff: "),
            "wanted the machine it still runs on said by its name ({other:?}): {why}"
        );
        assert!(
            why.contains("was another than the one it was asked of, so its yes isn't taken"),
            "a carry that differs is refused ({other:?}): {why}"
        );
    }
}

// A hold's session is held to one carry of itself at a time. With the ask
// of the machine beside made under no lock, a session that asked again
// while its machine was still being asked had a second ask put to that
// machine, and as many more as it opened connections. Its hold is counted
// across the ask: the second asking is refused at once and the machine
// beside is asked once.
#[tokio::test]
async fn a_session_that_asks_its_carry_again_while_the_machine_beside_is_asked_costs_it_one_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    let first = session_asks(&machine, carry_to("tern"));
    tokio::pin!(first);
    let asked = tokio::select! {
        asked = handed(&mut asks) => asked,
        early = &mut first => panic!("its first asking waits on tern: {early}"),
    };
    assert!(asked.is_some(), "tern is asked of its first asking");
    let asking = tokio::time::timeout(
        Duration::from_secs(2),
        session_asks(&machine, carry_to("tern")),
    );
    let again = tokio::select! {
        again = asking => again.expect("its second asking is answered at once, by no room"),
        early = &mut first => panic!("its first asking still waits on tern: {early}"),
    };
    assert!(
        (again["Err"].as_str()).is_some_and(|why| why.contains("still carries on the carry")),
        "its second asking is refused while the first goes on: {again}"
    );
    let second = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(
        second.is_err(),
        "and tern is asked no second time: {second:?}"
    );
    says.send(NO).expect("tern says no");
    let first = first.await;
    assert!(
        (first["Err"].as_str()).is_some_and(|why| why.contains("its launcher is away")),
        "its first asking ends on tern's own word: {first}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
}

// A look's carry is the node's own, and the start that carries its
// session on is an agent's, which the person's stop refuses. The stop was
// read once, before the machine beside was asked, so one made while that
// machine was asked was not seen and the session was told to leave for a
// start nothing would make. It is read at each judging.
#[tokio::test]
async fn a_looks_carry_sees_the_persons_stop_made_while_its_worker_machine_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    shares_its_quest(dir.path());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    let chosen = its_session_to_tern();
    let carry = machine.carry_to_ease(&chosen, None);
    tokio::pin!(carry);
    let asked = tokio::select! {
        asked = handed(&mut asks) => asked,
        early = &mut carry => panic!("the look's carry waits on tern: {early:?}"),
    };
    assert!(asked.is_some(), "tern is asked");
    machine
        .starts
        .stop()
        .expect("the person stops agents' starts");
    says.send(WEIGHED).expect("tern says yes");
    let made = carry.await;
    stopped(&machine);
    let why = made.expect_err("a carry whose start the person stopped is refused");
    assert!(
        why.contains("the person stopped agents starting sessions"),
        "saying it is the person's stop: {why}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
}

// A machine beside whose link the node let rest is dialled before it is
// asked. The dial was waited on for as long as a start waits for a link
// that dropped, and the ask's ten seconds came after it, with the carries'
// lock held throughout. The ten seconds are over the whole of it, the dial
// among them.
#[tokio::test]
async fn a_machine_beside_whose_link_rests_is_waited_on_ten_seconds_with_its_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    assert!(
        machine.at_rest.ask("tern", "nothing keeps it"),
        "its rest is asked"
    );
    machine.at_rest.taken("tern", 7).expect("tern is at rest");
    let end = as_its_links_end(dir.path(), &machine);
    let began = std::time::Instant::now();
    let told = asked_of(&end).await;
    let took = began.elapsed();
    assert!(
        refused(&told).contains(UNSAID),
        "a link that doesn't come up refuses the carry: {told:?}"
    );
    assert!(
        took >= Duration::from_secs(9) && took < Duration::from_secs(20),
        "once the ask's ten seconds are out, its dial among them: {took:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
}

/// Has tern say `word` of what its launcher makes of an arrival, or
/// nothing, as an agents' machine of an image from before the word says
/// nothing.
fn tern_says_of_arrivals(store: &Memory, word: Option<Value>) {
    let machines = store.machines();
    let mut tern = (machines.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff holds tern's facts");
    let mut said = serde_json::to_value(tern.declared.take()).expect("written");
    if let Some(said) = said.as_object_mut() {
        said.remove("arrives_fenced");
        said.extend(word.map(|word| ("arrives_fenced".to_owned(), word)));
    }
    tern.declared = Some(serde_json::from_value(said).expect("read again"));
    store.put_machine(&tern).expect("what it said is kept");
}

// A carry an agents' machine makes to ease itself is judged first by what
// its own disk says the machine beside would refuse it for, so a carry it
// knows it won't make spends no ask of that machine: skiff shares none of
// its session's quest itself, and tern, which would say yes, is asked
// nothing.
#[tokio::test]
async fn a_carry_to_ease_a_machine_that_its_own_disk_refuses_asks_the_machine_beside_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&machine, "tern", Some(WEIGHED)).await;
    assert_eq!(
        machine.carry_to_ease(&its_session_to_tern(), None).await,
        Err(format!(
            "skiff shares none of {QUEST} itself, so it carries no seat of it to ease itself"
        )),
        "a quest the room only reaches is refused by its own record"
    );
    assert!(untold(dir.path()), "its seat is told nothing");
    let asked = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(asked.is_err(), "and tern's end is asked nothing: {asked:?}");
}

// A room that doesn't say its launcher makes an arrival a session is
// no room to carry a seat to, whatever its node would answer: only
// the room knows it, and the seat of 10 December ended on a room
// whose node would have said yes. Said in any shape but `true` it is
// not said, and all else tern declares is still read.
#[tokio::test]
async fn a_machine_beside_that_doesnt_declare_its_launcher_takes_an_arrival_is_carried_no_session()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let mut asks = weighs_beside(&machine, "tern", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let undeclared = "7WRKR1 isn't carried to tern: tern, a room beside this one, doesn't say \
                      that its launcher makes an arrival a session (`arrives_fenced` in what \
                      it declares), so a seat carried there would end here and start nowhere";
    for word in [Some(json!("yes")), Some(json!(false)), None] {
        tern_says_of_arrivals(&store, word.clone());
        let told = asked_of(&end).await;
        assert!(
            refused(&told).contains(undeclared),
            "a carry its node would make is refused where tern says {word:?}: {told:?}"
        );
    }
    // The person's own carry between the two, which this node carries
    // on, is held to the same word.
    let told = tells_its_session(&end, "tern").await;
    assert!(
        refused(&told).contains(undeclared),
        "and the person's own carry is: {told:?}"
    );
    assert!(untold(dir.path()), "its seat is told nothing by either");
    let asked = tokio::time::timeout(Duration::from_millis(200), asks.recv()).await;
    assert!(asked.is_err(), "and tern's end is asked nothing: {asked:?}");
}

/// What the refusal of a carry says where skiff can't read whether
/// `to` is a machine beside it, before what it couldn't read.
fn unread(to: &str) -> String {
    format!(
        "whether {to} is a room beside this one couldn't be read, so {to} couldn't be \
         asked first whether it would let its arrival: "
    )
}

/// The faults a record skiff tells its machines beside by may read with,
/// each by its name here and what a refusal says couldn't be read: what the
/// machine that made it last said was kept with a fault; the record of
/// which machine made it is no file; and that record is there and names no
/// machine.
const FAULTS: [(&str, &str); 3] = [
    ("unkept", "siblings-unkept"),
    ("no file", "made-by: "),
    ("unfit", "made-by: names no machine"),
];

/// Skiff with its session and tern's end answering yes, where a record
/// skiff tells its machines beside by reads with `fault`, one of [`FAULTS`]
/// by its name.
async fn skiff_unread(dir: &Path, store: &Memory, fault: &str) -> PlayedSession {
    let machine = skiff_given_a_session_alone(dir, store).await;
    drop(weighs_beside(&machine, "tern", Some(WEIGHED)).await);
    let state = dir.join("places").join("state");
    match fault {
        "unkept" => fs::write(state.join("siblings-unkept"), "").expect("the fault's mark"),
        "unfit" => fs::write(state.join("made-by"), "no machine!").expect("written over"),
        _ => {
            fs::remove_file(state.join("made-by")).expect("the record is taken away");
            fs::create_dir(state.join("made-by")).expect("and a folder stands in its place");
        }
    }
    machine
}

/// Stops skiff, so a carry it made where it should have refused
/// goes no further and a test of a refusal ends where it fails.
pub(super) fn stopped(machine: &Shared<Memory>) {
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// An agents' machine that can't read which machine made it, or which
// machines that machine said stand beside it, can't tell a machine beside
// from any other machine. The judgement every carry a node keeps goes by
// took the machine for no machine then and asked nothing: it refuses
// instead, saying what couldn't be read. This holds that judgement itself:
// on a machine a session's own carry and a program's are refused for two of
// these faults by reads ahead of it, and a made node that serves a quests'
// record comes to it with nothing ahead.
#[tokio::test]
async fn a_machine_that_cant_read_its_machines_beside_lets_no_carry_go_unasked() {
    for (fault, record) in FAULTS {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_unread(dir.path(), &store, fault).await;
        let session = listed(&machine, "01b2");
        let weighed = machine
            .weighed_there(&session, "7WRKR1", (QUEST, "tern"), ("7WRKR1", WHY))
            .await;
        let why = weighed.expect_err("a carry it can't tell the room of is refused");
        assert!(
            why.starts_with("7WRKR1 isn't carried to tern, and still runs on skiff: ")
                && why.contains(&unread("tern"))
                && why.contains(record),
            "saying its seat still runs and which record didn't read ({fault}): {why}"
        );
    }
}

// The person's own carry of a session to such a machine was left to run
// where it was asked, held to nothing the machine beside declares: it is
// refused the same, with the session told nothing.
#[tokio::test]
async fn the_persons_carry_from_a_machine_that_cant_read_its_machines_beside_tells_no_session() {
    for (fault, record) in FAULTS {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_unread(dir.path(), &store, fault).await;
        let end = as_its_links_end(dir.path(), &machine);
        let told = tells_its_session(&end, "tern").await;
        stopped(&machine);
        let why = refused(&told);
        assert!(
            why.starts_with("7WRKR1 isn't carried to tern: ")
                && why.contains(&unread("tern"))
                && why.contains(record),
            "refused, saying which record didn't read ({fault}): {told:?}"
        );
        assert!(untold(dir.path()), "its seat is told nothing ({fault})");
    }
}

// Where the record of which machine made it is what can't be read, the
// machine can't tell which machine is home either: the person's carry there
// was told as any carry home is, and is refused the same now, since a
// machine beside would read as home by it.
#[tokio::test]
async fn the_persons_carry_home_from_a_machine_that_cant_read_its_maker_tells_no_session() {
    for (fault, record) in &FAULTS[1..] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_unread(dir.path(), &store, fault).await;
        let end = as_its_links_end(dir.path(), &machine);
        let told = tells_its_session(&end, "kestrel").await;
        stopped(&machine);
        let why = refused(&told);
        assert!(
            why.starts_with("7WRKR1 isn't carried to kestrel: ")
                && why.contains(&unread("kestrel"))
                && why.contains(record),
            "refused, saying which record didn't read ({fault}): {told:?}"
        );
        assert!(untold(dir.path()), "its seat is told nothing ({fault})");
    }
}

// Where the machines' record is what can't be read, the record of which
// machine made it still reads, so home is told from every other machine and
// a carry there is told as it was, by the machine the person sits at.
#[tokio::test]
async fn the_persons_carry_home_from_a_machine_that_cant_read_its_machines_beside_goes_as_it_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_unread(dir.path(), &store, "unkept").await;
    let end = as_its_links_end(dir.path(), &skiff);
    let told = tells_its_session(&end, "kestrel").await;
    stopped(&skiff);
    assert!(
        told_carrying(&told, false),
        "its seat is told, and its node carries nothing on: {told:?}"
    );
}

// A look reads the same answer of each machine it might carry a session to,
// and keeps the session from one it can't tell of in the carry's own words,
// so it never chooses an agents' machine its carry would refuse. On a
// machine two reads ahead of this one keep the session for these faults; a
// node that is held to no such read comes to it first, as here.
#[tokio::test]
async fn a_look_keeps_a_session_from_a_machine_it_cant_tell_is_a_worker_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_unread(dir.path(), &store, "unkept").await;
    let session = (
        "01b2".to_owned(),
        "7WRKR1".to_owned(),
        Some(QUEST.to_owned()),
    );
    let machines = vec![("tern".to_owned(), true), ("kestrel".to_owned(), true)];
    let kept = machine.eased_to_no_more(&(vec![session], machines), &BTreeMap::new(), false);
    let from = kept.get("01b2").cloned().unwrap_or_default();
    let why = from.get("tern").cloned().unwrap_or_default();
    assert!(
        why.starts_with("7WRKR1 isn't carried to tern: ") && why.contains(&unread("tern")),
        "its seat is kept from tern, which it can't tell of: {from:?}"
    );
    assert!(
        (from.get("kestrel")).is_none_or(|why| !why.contains("couldn't be read")),
        "and not so from the machine that made it, which is no room beside: {from:?}"
    );
}
