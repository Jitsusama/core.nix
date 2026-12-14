//! The tests of an arrival that began no session: what a node answers
//! the end of its link with a machine that asks whether the arrival
//! its carry asked here began none, and what the node that carried a
//! session on does once the machine it went to answers that none did.
//!
//! Long because each bound of the asking (how many a look, how long,
//! how often, what is logged) stands up two nodes and the link's ends
//! between them, and each is held from both sides of its edge.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::carried::{carried, handed, heard, said};
use super::carry_failed::{
    QUEST, arose_kept, carried_on, carry_fails, given_and_held, harness_knows_unsent, joined,
    said_to, stands_as, tern_stands_ready, told_kept, word_left,
};
use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::starter_said::ends_link_with;
use super::*;

/// What `machine` answers an ask whether an arrival began no session
/// there, said as `asked` says at its socket: what it answers as
/// JSON, or why it refused.
async fn asked_after(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({ "Unbegun": asked })).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Skiff, a room, asked by the end of its link with [`MAKER`], whose
/// carry asked an arrival of it.
fn skiff_asked_by_tern(dir: &Path) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, MAKER);
    machine
}

/// The ask [`MAKER`]'s node makes of HARBOR's session's arrival.
fn of_harbour() -> Value {
    json!({"session": "s-harbour", "from": MAKER})
}

/// A hold in `machine`'s folder of holds as `id`, its holder running,
/// whose command is `command`, with what lets it go.
fn holds(machine: &Shared<Memory>, id: &str, command: &[String]) -> LetGo {
    let (holder, program) = holds_for_real(&machine.held, id);
    let record = machine.held.join(format!("{id}.json"));
    let mut hold: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a hold");
    hold["command"] = json!(command);
    fs::write(&record, hold.to_string()).expect("its command is written");
    LetGo(vec![holder, program])
}

/// The command the arrival of HARBOR's session is started with, as
/// [`MAKER`]'s carry asks it of skiff.
fn arrival_of_harbour() -> Vec<String> {
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    crate::carry::arriving(QUEST, MAKER, "skiff", &one, None).command
}

/// Keeps in `room`'s book of starts that the hold `held` here began
/// as a start of `command` that `from` relayed to it.
fn booked(skiff: &Shared<Memory>, held: &str, from: &str, command: &[String]) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": "Person", "relayed_from": from,
                      "program": command.first(),
                      "arrives": crate::carry::arrives(command).is_some()});
    let asked: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = (skiff.machine.clone(), held.to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
}

// The first seat carried between two rooms by its own word, 9
// December 2026: its arrival was answered as started, held, and the
// program it ran refused the work it was handed and started no
// session. The room it left kept the carry as failed at its answer
// step and started nothing again, since a start answered as begun
// may run a session; the seat ran nowhere. Only the node of the room
// it went to can say that none began there, so it answers that to
// the end of its link with the machine that asks.
#[tokio::test]
async fn a_machine_answers_the_end_of_its_link_that_an_arrival_nothing_here_names_began_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Ok(json!("Noted")),
        "no hold here names it, none of it waits, and none was ever present"
    );
    booked(&machine, "0a1b2c3d", MAKER, &arrival_of_harbour());
    let held = json!({"session": "s-harbour", "held": "0a1b2c3d", "from": MAKER});
    assert_eq!(
        asked_after(&machine, held).await,
        Ok(json!("Noted")),
        "nor does the hold its start was answered with stand"
    );
}

/// How a room opens its answer that it can't say none began.
const CANT_SAY: &str = "skiff can't say that arrival began no session: ";

// A yes has the machine the session left run it again, so each thing
// that could run it here, or shows it ran here, is a no saying which
// (a lead's terms of 9 December 2026): a hold that names it by its
// arrival or by pi's resume of it, whichever ask of its start began
// that hold; the hold its start was answered with, whatever that
// runs now; a session of it that stands here; and one that ever was
// present here, which has its later work here.
#[tokio::test]
async fn a_machine_says_no_of_an_arrival_a_hold_here_names_or_whose_session_was_ever_present() {
    let arrival = arrival_of_harbour();
    let resume = ["pi", "--session", "s-harbour"].map(str::to_owned).to_vec();
    let other = ["pi", "--session", "s-wren"].map(str::to_owned).to_vec();
    let held = json!({"session": "s-harbour", "held": "5e55aa01", "from": MAKER});
    for (command, asked) in [
        (arrival, of_harbour()),
        (resume, of_harbour()),
        (other, held),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = skiff_asked_by_tern(dir.path());
        skiff.held = dir.path().join("held");
        let _let_go = holds(&skiff, "5e55aa01", &command);
        booked(&skiff, "5e55aa01", MAKER, &arrival_of_harbour());
        let no = asked_after(&skiff, asked).await.expect_err("no yes");
        assert_eq!(
            no,
            format!("{CANT_SAY}the hold 5e55aa01 here, running, is its arrival's or names it"),
            "a hold whose holder runs: {command:?}"
        );
    }
    for (living, why) in [
        (true, "it stands here, "),
        (
            false,
            "a session of it was present here, so its arrival began one",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_asked_by_tern(dir.path());
        let presence = json!({"session": "s-harbour", "addresses": ["HARBOR"]});
        skiff.store.start_here("s-harbour", presence, living);
        skiff.read_sessions();
        let no = asked_after(&skiff, of_harbour()).await.expect_err("no yes");
        assert!(
            no.starts_with(&format!("{CANT_SAY}{why}")),
            "a session of it here, living {living}: {no}"
        );
    }
}

/// Why a room refuses an asker that says no machine asks.
const NO_MACHINE: &str = "skiff says whether an arrival began no session only to the end of \
                          its link with the machine whose carry asked it";

/// Why a room refuses an asker not proved the end of its link with
/// the machine it says asks.
const NO_END: &str = "skiff says whether an arrival began no session only to the end of its \
                      link with the machine that asks, and this asker isn't proved that end";

// What stands here of a session is said to the machine whose carry
// asked its arrival and to nobody else (a keeper's term of 9
// December 2026): a session's process can say a link's words at this
// socket, so the asker is believed only where the node's own proof
// holds it to be the end of its link with the machine it names, and
// each refusal is one fixed line that names nothing the asker chose.
#[tokio::test]
async fn a_machine_says_whether_an_arrival_began_to_no_asker_but_the_end_of_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked_by_tern(dir.path());
    // A client says no machine asks: a session here, or a hand.
    assert_eq!(
        asked_after(&machine, json!({"session": "s-harbour"})).await,
        Err(NO_MACHINE.to_owned())
    );
    // A room beside it, whose claim this end doesn't hold.
    let besides = json!({"session": "s-harbour", "from": BESIDE});
    assert_eq!(asked_after(&machine, besides).await, Err(NO_END.to_owned()));
    // Where sessions run as the node's account any of them opens this
    // socket and says a machine's name.
    machine.starts_apart = false;
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(NO_END.to_owned())
    );
    machine.starts_apart = true;
    // A fenced process is no link's end, whatever it says.
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(NO_END.to_owned())
    );
    (machine.client, machine.client_started) = (end, began);
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Ok(json!("Noted")),
        "and the end of its link with that machine is answered"
    );
}

/// Skiff's carry of HARBOR's session to tern that WCJQSG ordered,
/// kept as failed at its answer step, as one whose start tern
/// answered and whose session was never seen there stands: its
/// harness knowing the step of a start that began nothing, its start
/// marked beside its done file as begun on `marked`, its session
/// closed, and nothing started again here. With it, when the carry
/// began.
async fn failed_at_its_answer(dir: &Path, marked: &str) -> (Shared<Memory>, jiff::Timestamp) {
    let (skiff, session, began) = carried_on(dir, "WCJQSG");
    harness_knows_unsent(&skiff);
    fs::write(
        handover_of(&skiff).join("s-harbour.started"),
        format!("s-harbour\n{marked}\n0a1b\n"),
    )
    .expect("its start is marked");
    let why = "HARBOR never ran on tern";
    carry_fails(&skiff, (&session, began), "WCJQSG", ("answer", why)).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    assert!(
        !dir.join("given").exists(),
        "and nothing is started again here"
    );
    (skiff, began)
}

/// HARBOR's handover on skiff.
pub(super) fn handover_of(skiff: &Shared<Memory>) -> PathBuf {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    through::handover(scratch, QUEST, &skiff.hostname)
}

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries an ask after an
/// arrival.
fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "reopens": true, "unbegun": true}})
}

/// Whether asks a look of `skiff`'s made after its carries are out
/// still, unanswered.
fn asks_out(skiff: &Shared<Memory>) -> bool {
    skiff.unbegun.out()
}

/// Waits until the asks a look of `skiff`'s made are answered and
/// what follows each answer is done. An ask handed to a link that
/// nobody answers is in once its own time runs out, thirty seconds
/// on, so the wait is bounded at twice that: asks that never come in
/// are a fault said here, and not a test that hangs.
async fn asks_in(skiff: &Shared<Memory>) {
    let wait = async {
        while asks_out(skiff) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE * 2, wait)
        .await
        .expect("the asks a look made are in within a minute");
}

/// Whether a look of `skiff`'s at its carries hands the link whose
/// `lines` these are nothing. The look is made once the asks of a
/// look before it are in, since a look beside asks that are out asks
/// none whatever is due; and the link is read once the look's own
/// asks are in, since an ask handed to a link is in only once the
/// link answered it, or its time ran out, so one handed is among
/// its lines by then. Where the look did hand an ask and nobody
/// answers it, this says so only once that ask's own time runs out,
/// the thirty seconds a link gives an answer.
async fn a_look_hands_nothing<R: tokio::io::AsyncBufRead + Unpin>(
    skiff: &Shared<Memory>,
    lines: &mut Lines<R>,
) -> bool {
    asks_in(skiff).await;
    skiff.settle_carries();
    asks_in(skiff).await;
    tokio::time::timeout(Duration::from_millis(50), lines.next_line())
        .await
        .is_err()
}

/// Moves the node's clock on by `time`, and nothing else.
async fn passes(time: Duration) {
    tokio::time::pause();
    tokio::time::advance(time).await;
    tokio::time::resume();
}

/// Waits until skiff's record keeps that its node told of HARBOR's
/// failed carry ordered at `began` a second time: once as it failed,
/// and once as its session was brought back.
async fn told_again(skiff: &Shared<Memory>, began: jiff::Timestamp) {
    while told_kept(skiff, began) < 2 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// What the holder in `dir` is given as skiff brings HARBOR's session
/// back, the carry then standing failed by the step that says nothing
/// began where it went, its word left, its orderer told that tern's
/// node said so and its session asked to go on.
async fn comes_back_unbegun(skiff: &Shared<Memory>, dir: &Path, began: jiff::Timestamp) {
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
         carry was kept as failed at its answer step.",
        "HARBOR runs again here, on skiff",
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

// The same seat, on the room it left: that node asks the node of the
// machine the carry went to, at its own look at the carries it
// ordered, and on that node's yes alone runs the session again where
// it left, by the road every carry that started nothing is brought
// back by.
#[tokio::test]
async fn a_carry_failed_at_its_answer_brings_its_session_back_once_where_it_went_says_none_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Unbegun": {"session": "s-harbour"}}),
        "tern is asked after the arrival, by its session"
    );
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(&mut writing, &yes).await;
    comes_back_unbegun(&skiff, dir.path(), began).await;
    assert!(
        handover_of(&skiff).join("s-harbour.started").exists(),
        "the start's own mark stays, so a later carry names its start otherwise"
    );
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "and a carry no longer failed at its answer step is asked after no more"
    );
}

// Our council on the hold of a machine a carry failed at (000295,
// 11 December 2026): the line kept on that yes says the step of a
// start that began nothing, as one this node refused itself does.
// It is the room's own answer that the arrival began none there,
// and the record now keeps beside the step that it arose there, so
// a node easing this machine holds that room as it did while the
// carry stood failed at its answer.
#[tokio::test]
async fn a_carry_brought_back_on_the_yes_of_where_it_went_is_kept_as_arisen_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    assert_eq!(
        arose_kept(&skiff),
        Value::Null,
        "an answer says nothing of where"
    );
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(&mut writing, &yes).await;
    comes_back_unbegun(&skiff, dir.path(), began).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern's node said none began there, and the record says where"
    );
}

// Only a yes in that node's own words acts (a lead's term of 9
// December 2026): a no leaves the session closed as it was, the
// carry failed at its answer step, and the carry waits before it is
// asked after again, so a machine that says no for good is asked a
// few times an hour and not at every look.
#[tokio::test]
async fn a_carry_whose_arrival_isnt_said_to_have_begun_none_brings_none_back_and_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    assert!(
        asked["asked"].get("Unbegun").is_some(),
        "tern is asked after the arrival: {asked}"
    );
    let why = "tern can't say that arrival began no session: it stands here, running";
    let no = json!({"ask": asked["ask"], "reply": {"Err": why}});
    said(&mut writing, &no).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a look right after asks nothing again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_none()
            && !handover_of(&skiff).join("s-harbour.unbegun").exists(),
        "and nothing is said or marked in its handover"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nor is anybody told again");
}

// The yes is of one start: the one this carry asked of that machine.
// Where the start marked beside the done file names another machine,
// a later carry's, the yes says nothing of it, and nothing is
// started here.
#[tokio::test]
async fn a_yes_of_a_start_marked_as_another_machines_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "heron").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(&mut writing, &yes).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a look right after asks nothing again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and nobody is told again");
}

// The hold the far machine answered the start with is kept beside
// the carry's line as the start is answered, so the far node is
// asked after that very hold, by a node started again too.
#[tokio::test]
async fn a_carry_is_asked_after_by_the_hold_its_start_was_answered_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    let mut arriving = std::pin::pin!(answered(&skiff, Ok(Request::Start(start))));
    let asked = handed(&mut lines, &mut arriving).await;
    assert!(
        asked["asked"].get("Start").is_some(),
        "the start went to tern's link: {asked}"
    );
    let started = json!({"Started": {"machine": "tern", "held": "0a1b2c3d",
                                     "folder": "/work", "attach": []}});
    let answer = json!({"ask": asked["ask"], "reply": {"Ok": started}});
    said(&mut writing, &answer).await;
    let began_there = tokio::time::timeout(PATIENCE, arriving)
        .await
        .expect("the start is answered");
    assert!(
        matches!(began_there, Answer::Ok(_)),
        "tern answered it as started"
    );
    fs::write(
        handover_of(&skiff).join("s-harbour.started"),
        "s-harbour\ntern\n0a1b\n",
    )
    .expect("its start is marked");
    let why = "HARBOR never ran on tern";
    carry_fails(&skiff, (&session, began), "WCJQSG", ("answer", why)).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Unbegun": {"session": "s-harbour", "held": "0a1b2c3d"}}),
        "tern is asked after the hold it answered the start with"
    );
}

// A stop of the node between keeping that nothing began and the
// start that brings the session back would leave it closed: the
// record then holds a failure later than the telling of the first.
// The node started again reads that as untold, and brings the
// session back at its look as it does any failed carry a stop left.
#[tokio::test]
async fn a_session_whose_bringing_back_a_stop_cut_short_comes_back_at_the_look_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    fs::write(
        handover_of(&skiff).join("s-harbour.unbegun"),
        "s-harbour\ntern\n",
    )
    .expect("that it began nothing is marked");
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "start-unsent",
                         "said": jiff::Timestamp::now().to_string(),
                         "why": "tern's node answered that the arrival began no session there",
                         "asked": {"by": "Person"}});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    // As a node started again stands: it kept none of this itself.
    let mut again = skiff.clone();
    again.kept_failed = Arc::default();
    again.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_again(&again, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
}

// What a look asks after is one thing: a carry kept as failed at its
// answer step whose session rests closed. One failed at its start
// step may have an ask out that begins a session yet; one whose
// session a hold here names runs here or is about to; and an end
// that doesn't say it carries the ask can't read one. Each is asked
// nothing, as before there was an ask.
#[tokio::test]
async fn a_look_asks_after_no_carry_failed_at_its_start_or_held_here_nor_of_an_older_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let why = "HARBOR didn't start on tern: tern answered nothing";
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", why)).await;
    let (mut lines, _writing) = carried(&skiff, &terns_end()).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a carry failed at its start step is asked after by none"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let _join = joined(dir.path(), "5e551011");
    let (mut lines, _writing) = carried(&skiff, &terns_end()).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "nor one whose session a hold here names"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, _writing) = carried(&skiff, &older).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "nor is an end that doesn't say it carries the ask handed one"
    );
}

/// Why a room says nothing of a hold its book keeps no arrival's
/// start of from the machine that asks.
const NOT_ITS_START: &str = "skiff says nothing of a hold its book keeps no arrival's start \
                             of from the machine that asks";

/// Why a room takes no ask that names a session or a hold past its
/// bound.
const NAMED_LONG: &str = "skiff takes no ask after an arrival that names a session past 128 \
                          bytes or a hold past 64";

// A reader of the first head, 10 December 2026: the answer was wider
// than the carry. A proved end that named any hold's id learned
// whether a hold of that id stands here and whether it is parked or
// running, though it never asked this node to start it. So a hold is
// spoken of only where this node's own book keeps it as an arrival's
// start that the machine asking relayed here, and otherwise one
// fixed line says so, whatever stands under that id.
#[tokio::test]
async fn a_worker_says_nothing_of_a_hold_its_book_keeps_no_arrival_of_from_the_machine_asking() {
    let other = ["pi", "--session", "s-wren"].map(str::to_owned).to_vec();
    let held = json!({"session": "s-harbour", "held": "5e55aa01", "from": MAKER});
    // None in its book; one a room beside relayed; one this machine
    // relayed that was no arrival.
    for booked_as in [
        None,
        Some((BESIDE, arrival_of_harbour())),
        Some((MAKER, other.clone())),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut machine = skiff_asked_by_tern(dir.path());
        machine.held = dir.path().join("held");
        let _let_go = holds(&machine, "5e55aa01", &other);
        if let Some((from, command)) = &booked_as {
            booked(&machine, "5e55aa01", from, command);
        }
        assert_eq!(
            asked_after(&machine, held.clone()).await,
            Err(NOT_ITS_START.to_owned()),
            "a hold that stands here, booked as {booked_as:?}"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    assert_eq!(
        asked_after(&machine, held).await,
        Err(NOT_ITS_START.to_owned()),
        "nor of one that doesn't stand: the same line either way"
    );
    // What it keeps of each ask is bounded by what an ask may name.
    for (session, hold) in [
        ("s".repeat(129), None),
        ("s".repeat(128), Some("h".repeat(65))),
    ] {
        let long = json!({"session": session, "held": hold, "from": MAKER});
        assert_eq!(
            asked_after(&machine, long).await,
            Err(NAMED_LONG.to_owned()),
            "a session of {} bytes, a hold of {:?}",
            session.len(),
            hold.map(|hold| hold.len())
        );
    }
}

/// The lines `room`'s log said, from the line numbered `before` on,
/// of an ask after the arrival of `session`.
fn said_of(before: usize, session: &str) -> Vec<String> {
    let of = format!("asked whether the arrival of \"{session}\" began no session here");
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.contains(&of)).collect()
}

// The same reader: the machine that asks chooses how often, and the
// node said a line each time, as long as the ask. So what a node
// answers of one arrival is said once in ten minutes for each answer
// it gives, with how many went unsaid, and each ask is still
// answered.
#[tokio::test]
async fn a_machine_says_in_its_log_once_what_it_answers_asks_of_one_arrival_made_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let before = crate::lines::said().len();
    for _ in 0..3 {
        assert_eq!(
            asked_after(&skiff, of_harbour()).await,
            Ok(json!("Noted")),
            "each ask is answered"
        );
    }
    let said = said_of(before, "s-harbour");
    assert_eq!(
        said.len(),
        1,
        "three asks answered alike are said once: {said:?}"
    );
    assert!(
        said[0].ends_with("; said once in ten minutes for an arrival and an answer"),
        "and the line says it is paced: {said:?}"
    );
    let wren = json!({"session": "s-wren", "from": MAKER});
    assert_eq!(asked_after(&skiff, wren).await, Ok(json!("Noted")));
    let said = said_of(before, "s-wren");
    assert_eq!(
        said.len(),
        1,
        "another arrival's is said as it comes: {said:?}"
    );
    passes(Duration::from_secs(601)).await;
    assert_eq!(asked_after(&skiff, of_harbour()).await, Ok(json!("Noted")));
    let said = said_of(before, "s-harbour");
    assert_eq!(said.len(), 2, "ten minutes on it is said again: {said:?}");
    assert!(
        said[1].ends_with("2 more went unsaid since it was last said"),
        "with how many it left unsaid: {said:?}"
    );
}

// Only that node's yes acts, in the one word it is said by: an
// answer that reads as an answer and is another word starts nothing,
// and the carry waits as after a no.
#[tokio::test]
async fn an_answer_in_another_word_than_the_yes_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    let other = json!({"Stays": {"machine": "tern", "stands": "as tern read it"}});
    let answer = json!({"ask": asked["ask"], "reply": {"Ok": other}});
    said(&mut writing, &answer).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "a look right after asks nothing again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and nobody is told again");
}

// The bound the retry page gives the asking: a carry answered no is
// asked after again a minute on, then two, four and eight, and from
// there each quarter of an hour, never sooner, so a machine that
// says no for good is asked ever less often and at last four times
// an hour. The node's clock alone is moved: to five seconds short of
// each wait, where a look asks nothing, and then past it. Five and
// no fewer, since the clock runs on by itself between the answer and
// the look, and a look that late would ask.
#[tokio::test]
async fn a_carry_answered_no_is_asked_after_again_a_minute_on_doubled_to_a_quarter_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let why = "tern can't say that arrival began no session: it stands here, running";
    skiff.settle_carries();
    for wait in [60, 120, 240, 480, 900, 900] {
        let asked = heard(&mut lines).await;
        assert!(
            asked["asked"].get("Unbegun").is_some(),
            "tern is asked after the arrival: {asked}"
        );
        let no = json!({"ask": asked["ask"], "reply": {"Err": why}});
        said(&mut writing, &no).await;
        asks_in(&skiff).await;
        passes(Duration::from_secs(wait - 5)).await;
        assert!(
            a_look_hands_nothing(&skiff, &mut lines).await,
            "short of {wait} seconds on it is asked after by no look"
        );
        passes(Duration::from_secs(6)).await;
        skiff.settle_carries();
    }
    let asked = heard(&mut lines).await;
    assert!(
        asked["asked"].get("Unbegun").is_some(),
        "and past each wait it is asked after again: {asked}"
    );
}

/// Keeps in skiff's record a carry of `session`, which answers as
/// `address`, from here to the machine `to`, ordered `ago` before
/// now and failed at its answer step, its failure told: as
/// [`failed_at_its_answer`] leaves HARBOR's, by the record alone.
fn also_failed(
    skiff: &Shared<Memory>,
    (session, address): (&str, &str),
    to: &str,
    ago: jiff::SignedDuration,
) {
    let began = (jiff::Timestamp::now() - ago).to_string();
    let carry = json!({"at": began, "by": "WCJQSG", "session": session,
                       "address": address, "quest": QUEST, "from": "skiff", "to": to,
                       "why": "skiff is short of memory", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let id = format!("{session}:{began}");
    let failure = json!({"failed": id, "step": "answer",
                         "said": jiff::Timestamp::now().to_string(),
                         "why": "it never ran where it went", "asked": {"by": "Person"}});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.keep_failed_told(&[id]);
}

/// The end of a machine's link with skiff as a test holds it: the
/// machine, what skiff's node hands it and where it answers.
type LinkEnd = (String, Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

/// The end of `machine`'s link with skiff, of a build that carries
/// an ask after an arrival, its `Carry` connection opened.
async fn end_of(skiff: &Shared<Memory>, machine: &str) -> LinkEnd {
    let carry = json!({"Carry": {"machine": machine, "reopens": true, "unbegun": true}});
    let (lines, writing) = carried(skiff, &carry).await;
    (machine.to_owned(), lines, writing)
}

/// The machine among `ends` whose link skiff hands its next ask
/// after an arrival, and the session it asks after, answered no as
/// it comes; none once the asks its look made are in. The node asks
/// one machine at a time, so each is answered before the next is
/// handed.
async fn asked_next(skiff: &Shared<Memory>, ends: &mut [LinkEnd]) -> Option<(String, String)> {
    let no = "it can't say that arrival began no session: it stands there, running";
    loop {
        for (machine, lines, writing) in ends.iter_mut() {
            let read = tokio::time::timeout(Duration::from_millis(10), lines.next_line());
            let Ok(line) = read.await else {
                continue;
            };
            let line = line.expect("the connection holds").expect("a line");
            let asked: Value = serde_json::from_str(&line).expect("a line of JSON");
            let session = asked["asked"]["Unbegun"]["session"].as_str();
            let session = session.expect("an ask after an arrival").to_owned();
            said(writing, &json!({"ask": asked["ask"], "reply": {"Err": no}})).await;
            return Some((machine.clone(), session));
        }
        if !asks_out(skiff) {
            return None;
        }
    }
}

// What bounds a look, as the retry page says it: four carries at the
// most, each of another machine, so a record of many failed carries
// asks a few a minute; the rest are asked after at the looks that
// follow, while those asked a moment ago wait.
#[tokio::test]
async fn a_look_asks_after_four_carries_and_after_the_rest_at_the_look_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let mut ends = vec![end_of(&skiff, "tern").await];
    for (machine, address) in [
        ("heron", "HERON1"),
        ("kite", "KITE01"),
        ("gull", "GULL01"),
        ("wren", "WREN01"),
    ] {
        let second = jiff::SignedDuration::from_secs(1);
        also_failed(&skiff, (&format!("s-{machine}"), address), machine, second);
        ends.push(end_of(&skiff, machine).await);
    }
    skiff.settle_carries();
    let mut asked = Vec::new();
    while let Some((machine, _)) = asked_next(&skiff, &mut ends).await {
        asked.push(machine);
    }
    let machines: HashSet<&String> = asked.iter().collect();
    assert_eq!(
        (asked.len(), machines.len()),
        (4, 4),
        "a look asks after four carries, each of another machine: {asked:?}"
    );
    skiff.settle_carries();
    let rest = asked_next(&skiff, &mut ends).await;
    assert!(
        (rest.as_ref()).is_some_and(|(machine, _)| !asked.contains(machine)),
        "the fifth is asked after at the look after: {rest:?} after {asked:?}"
    );
    assert_eq!(
        asked_next(&skiff, &mut ends).await,
        None,
        "and the four asked a moment ago wait"
    );
}

// What a machine answers of an arrival is its own reading of its
// own holds, so its yes is good of the carry that went to it alone:
// handed the ask after a carry that went elsewhere, a machine that
// never held that session would answer that none began, and the
// session would run again where it left while it runs where it
// went. So each ask after a carry is handed to the link of the
// machine that carry went to and to no other's: of three machines'
// ends, each is asked after its own carry's session.
#[tokio::test]
async fn an_ask_after_a_carry_is_handed_to_the_link_of_the_machine_it_went_to_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let mut ends = vec![end_of(&skiff, "tern").await];
    let second = jiff::SignedDuration::from_secs(1);
    for (machine, address) in [("heron", "HERON1"), ("kite", "KITE01")] {
        also_failed(&skiff, (&format!("s-{machine}"), address), machine, second);
        ends.push(end_of(&skiff, machine).await);
    }
    skiff.settle_carries();
    let mut asked = Vec::new();
    while let Some(pair) = asked_next(&skiff, &mut ends).await {
        asked.push(pair);
    }
    asked.sort();
    let went = [
        ("heron", "s-heron"),
        ("kite", "s-kite"),
        ("tern", "s-harbour"),
    ];
    let went: Vec<(String, String)> = (went.iter())
        .map(|(machine, session)| ((*machine).to_owned(), (*session).to_owned()))
        .collect();
    assert_eq!(
        asked, went,
        "each machine's link is asked after the carry that went to it"
    );
}

// One of each machine at a look: two sessions whose carries to one
// machine failed at their answer step are asked after at two looks,
// so a machine that took many arrivals is asked of one at a time.
#[tokio::test]
async fn a_look_asks_a_machine_after_one_carry_and_after_its_next_at_the_look_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let second = jiff::SignedDuration::from_secs(1);
    also_failed(&skiff, ("s-gull", "GULL01"), "tern", second);
    let mut ends = [end_of(&skiff, "tern").await];
    skiff.settle_carries();
    let (_, first) = asked_next(&skiff, &mut ends)
        .await
        .expect("tern is asked after one of them");
    assert_eq!(
        asked_next(&skiff, &mut ends).await,
        None,
        "and after no other at that look"
    );
    skiff.settle_carries();
    let (_, next) = asked_next(&skiff, &mut ends)
        .await
        .expect("it is asked after the other at the look after");
    assert_ne!(first, next, "each session's carry is asked after once");
    assert_eq!(
        asked_next(&skiff, &mut ends).await,
        None,
        "and both wait then"
    );
}

// The day's end: a carry ordered more than a day ago is asked after
// no more, so a machine that never answers yes is asked for a
// bounded time and its session rests closed until a person opens it.
// One ordered an hour short of a day ago is asked after yet.
#[tokio::test]
async fn a_carry_ordered_more_than_a_day_ago_is_asked_after_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = failed_at_its_answer(dir.path(), "tern").await;
    let hours = jiff::SignedDuration::from_hours;
    also_failed(&skiff, ("s-kite", "KITE01"), "kite", hours(23));
    also_failed(&skiff, ("s-heron", "HERON1"), "heron", hours(25));
    let mut ends = Vec::new();
    for machine in ["tern", "kite", "heron"] {
        ends.push(end_of(&skiff, machine).await);
    }
    skiff.settle_carries();
    let mut asked = Vec::new();
    while let Some((machine, _)) = asked_next(&skiff, &mut ends).await {
        asked.push(machine);
    }
    asked.sort();
    assert_eq!(
        asked,
        ["kite", "tern"],
        "the carries of this day are asked after, and heron's of 25 hours ago isn't"
    );
}

// An end that doesn't say it carries the ask is handed none, and the
// asking is answered here in words that say so, which the node's log
// then says of the carry that rests closed.
#[tokio::test]
async fn an_end_too_old_to_carry_the_ask_is_handed_none_and_the_asking_is_told_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = carried_on(dir.path(), "WCJQSG");
    let older = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, _writing) = carried(&skiff, &older).await;
    let old = "tern's link here is too old to carry an ask whether an arrival began";
    assert_eq!(
        skiff.asks.unbegun("tern", "s-harbour", None).await,
        Ok(Err(old.to_owned())),
        "the asking is answered here"
    );
    let read = tokio::time::timeout(Duration::from_millis(50), lines.next_line());
    assert!(read.await.is_err(), "and the link is handed nothing");
}

// The two readings of a no that no test showed (a keeper's row of 10
// December 2026): a start of the session that waits its turn here,
// its holder begun though no session of it stands yet; and a session
// only the record of ends keeps, which left this machine or ended
// here for good, so its later work is here.
#[tokio::test]
async fn a_machine_says_no_of_an_arrival_whose_session_waits_its_turn_or_its_ends_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    let other = tempfile::tempdir().expect("a temporary folder");
    let (_, session, _) = carried_on(other.path(), "WCJQSG");
    let now = tokio::time::Instant::now();
    let known = std::slice::from_ref(&session);
    let _turn = machine.lock().turns.ask("s-harbour", known, now);
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(format!("{CANT_SAY}a start of it waits its turn here")),
        "a start of it that has its turn or waits one"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_asked_by_tern(dir.path());
    let ago = |days: i64| {
        (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days)).to_string()
    };
    let left = json!({"session": "s-harbour", "since": ago(1), "at": ago(1),
                      "until": ago(1), "to": "kestrel"});
    let file = dir.path().join("ends-work.jsonl");
    let kept = format!("{}\n{left}\n", json!({"began": ago(9)}));
    fs::write(&file, kept).expect("the ends are laid");
    machine.ends = Arc::new(ended::every::kept_in(&file));
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(format!(
            "{CANT_SAY}a session of it was present here, so its arrival began one"
        )),
        "a session only the record of ends keeps, as one that left here"
    );
}

// The log is paced for an arrival and an answer, so another answer
// of the same arrival is said as it first comes: a machine told that
// none began and then that one stands reads both in the log.
#[tokio::test]
async fn a_machine_says_at_once_another_answer_of_an_arrival_it_said_one_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_tern(dir.path());
    let before = crate::lines::said().len();
    assert_eq!(asked_after(&skiff, of_harbour()).await, Ok(json!("Noted")));
    let presence = json!({"session": "s-harbour", "addresses": ["HARBOR"]});
    skiff.store.start_here("s-harbour", presence, true);
    skiff.read_sessions();
    for _ in 0..2 {
        let no = asked_after(&skiff, of_harbour()).await.expect_err("no yes");
        assert!(
            no.starts_with(&format!("{CANT_SAY}it stands here, ")),
            "a session of it stands here now: {no}"
        );
    }
    let said = said_of(before, "s-harbour");
    assert_eq!(
        said.len(),
        2,
        "the yes, and the no once though it was answered twice: {said:?}"
    );
    assert!(
        said[1].contains("and is answered no: it stands here, ")
            && said[1].ends_with("; said once in ten minutes for an arrival and an answer"),
        "the other answer is said as it first comes, with none unsaid before it: {said:?}"
    );
}

// The bound's own edge at the node, which the link's end alone held:
// a session of exactly 128 bytes and a hold of exactly 64 are within
// what an ask may name, and are answered as any other.
#[tokio::test]
async fn a_machine_answers_an_ask_that_names_exactly_its_bound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    let (session, hold) = ("s".repeat(128), "h".repeat(64));
    let named = json!({"session": session, "from": MAKER});
    assert_eq!(
        asked_after(&machine, named).await,
        Ok(json!("Noted")),
        "a session of 128 bytes"
    );
    booked(&machine, &hold, MAKER, &arrival_of_harbour());
    let both = json!({"session": session, "held": hold, "from": MAKER});
    assert_eq!(
        asked_after(&machine, both).await,
        Ok(json!("Noted")),
        "and with it a hold of 64 that its book keeps"
    );
}

// The arrivals a node remembers it said so of are bounded, since the
// machine that asks names them: past 64, what finds no place is
// paced by its answer alone, under no session, so a machine that
// names a new session at each ask is said once in ten minutes too;
// and ten minutes on the old are let go, so a new one has a place.
#[tokio::test]
async fn a_machine_paces_together_what_it_answers_past_the_arrivals_it_remembers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    let before = crate::lines::said().len();
    let ask = |session: String| asked_after(&machine, json!({"session": session, "from": MAKER}));
    let said_of = |named: &str| -> Vec<String> {
        let of = format!("asked whether the arrival of \"{named}");
        let said = crate::lines::said().into_iter().skip(before);
        said.filter(|line| line.contains(&of)).collect()
    };
    for arrival in 0..64 {
        assert_eq!(ask(format!("s-{arrival:02}")).await, Ok(json!("Noted")));
    }
    assert_eq!(
        said_of("s-").len(),
        64,
        "each of 64 arrivals is said as it comes"
    );
    assert_eq!(ask("t-64".to_owned()).await, Ok(json!("Noted")));
    assert_eq!(ask("t-65".to_owned()).await, Ok(json!("Noted")));
    assert_eq!(
        (said_of("t-64").len(), said_of("t-65").len()),
        (1, 0),
        "the first past them is said, and the next goes unsaid with it whatever it names"
    );
    passes(Duration::from_secs(601)).await;
    assert_eq!(ask("t-66".to_owned()).await, Ok(json!("Noted")));
    let said = said_of("t-66");
    assert_eq!(
        said.len(),
        1,
        "ten minutes on a new arrival is said: {said:?}"
    );
    assert!(
        said[0].ends_with("; said once in ten minutes for an arrival and an answer"),
        "in a place of its own, with none unsaid before it: {said:?}"
    );
}
