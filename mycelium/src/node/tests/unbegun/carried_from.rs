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
//!
//! And of when that start was asked, where the machine it left names
//! no hold: the landing node lays a word of a relayed arrival in its
//! book as it makes the hold's id, before its holder is asked, so a
//! node killed before it kept the start's line, and begun again,
//! still reads when the start was asked here and under which hold.

use super::super::arrival_kept::saying_kept;
use super::super::makers::{declaring_none, relayed_as};
use super::super::starter_said::arriving;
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

/// The line skiff's node lays in its book of starts as it makes the
/// id `held` of the hold the arrival of `session` begins in, relayed
/// here by `from`, at `at`.
fn word_of(held: &str, session: &str, from: &str, at: jiff::Timestamp) -> Value {
    json!({"arriving": {"machine": "skiff", "held": held, "session": session,
                        "relayed_from": from, "at": at.as_millisecond()}})
}

/// Where the book of starts of a machine made in `dir` is kept.
fn book_in(dir: &Path) -> PathBuf {
    dir.join("starts.jsonl")
}

/// Begins skiff's node again over the book of starts in `dir`, as a
/// node its unit starts again reads the file the one before it left.
fn begun_again(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.starts = Arc::new(starts::Starts::at(book_in(dir)));
}

/// Begins skiff's node again over a book that holds `lines` and
/// nothing else.
fn begun_again_over(skiff: &mut Shared<Memory>, dir: &Path, lines: &[Value]) {
    let text = (lines.iter()).fold(String::new(), |text, line| text + &line.to_string() + "\n");
    fs::write(book_in(dir), text).expect("its book is written");
    begun_again(skiff, dir);
}

// A session that had stood on a machine was carried away and then
// back, and root killed the landing node a millisecond after its
// holder was asked: no hold lived, the book kept no line of the
// start, and the machine the session left, never answered, asked
// after it naming no hold. The node begun again read no time the
// start was asked at, so its record of the earlier stay said for
// good that a session of it was present, and the session ran on
// neither machine. The word laid as the hold's id is made says the
// time, by this node's own clock.
#[tokio::test]
async fn a_node_begun_again_says_an_arrival_it_never_booked_began_none_by_the_word_it_laid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_asked_by_tern(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let (earlier, _) = earlier_and_since();
    seen_gone(&skiff, earlier, true);
    carried_on_from_skiff(&skiff, "s-harbour", Duration::from_secs(3600));
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "a book that keeps no word of the arrival's start says no, as it did"
    );
    let now = jiff::Timestamp::now();
    let others = [
        word_of("0a1b2c3d", "s-wren", MAKER, now),
        word_of("0a1b2c3e", "s-harbour", BESIDE, now),
    ];
    begun_again_over(&mut skiff, dir.path(), &others);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "nor does a word of another session's arrival, or of one another machine relayed"
    );
    let older = now - jiff::SignedDuration::from_hours(2);
    let laid = [
        word_of("0a1b2c3c", "s-harbour", MAKER, older),
        word_of("0a1b2c3d", "s-harbour", MAKER, now),
    ];
    begun_again_over(&mut skiff, dir.path(), &laid);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Ok(json!("Noted")),
        "asked by its session alone, the newest word of its arrival from the machine \
         that asks says when its start was asked, and nothing was said of it here since"
    );
    carried_on_from_skiff(&skiff, "s-harbour", Duration::ZERO);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "a carry of it from here ordered since that word says it ran here"
    );
}

// The other edge of the same word: what the session said here at or
// after it is a session the arrival may have begun, so the yes is
// said only while nothing here has spoken of it since.
#[tokio::test]
async fn a_node_begun_again_says_no_of_an_arrival_whose_session_spoke_here_since_its_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_asked_by_tern(dir.path());
    let (earlier, since) = earlier_and_since();
    seen_gone(&skiff, earlier, true);
    let laid = word_of("0a1b2c3d", "s-harbour", MAKER, jiff::Timestamp::now());
    begun_again_over(&mut skiff, dir.path(), &[laid]);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Ok(json!("Noted")),
        "a leaving kept from before the word was laid says nothing of the arrival"
    );
    seen_gone(&skiff, since, false);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "one that said anything here since that word began here"
    );
}

// The word names the hold whose id the node made for the arrival,
// so a holder that outlived its node under that id is the arrival's
// hold, whatever its record says it runs by now: the ask that names
// no hold is answered as one naming it is.
#[tokio::test]
async fn a_node_begun_again_says_a_hold_of_the_id_it_made_for_an_arrival_that_lives_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_asked_by_tern(dir.path());
    skiff.held = dir.path().join("held");
    let other = ["pi", "--session", "s-wren"].map(str::to_owned).to_vec();
    let _let_go = holds(&skiff, "5e55aa01", &other);
    let laid = word_of("5e55aa01", "s-harbour", MAKER, jiff::Timestamp::now());
    begun_again_over(&mut skiff, dir.path(), &[laid]);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(format!(
            "{CANT_SAY}the hold 5e55aa01 here, running, is its arrival's or names it"
        )),
        "the hold whose id was made for its arrival runs still"
    );
}

// A word dated after the ask, as a clock set back since leaves it,
// says no time before which a stay is an earlier one: everything
// the session ever said here would read as from before its start.
#[tokio::test]
async fn pin_a_word_dated_after_the_ask_says_no_time_its_start_was_asked_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_asked_by_tern(dir.path());
    let (earlier, since) = earlier_and_since();
    seen_gone(&skiff, earlier, true);
    let laid = word_of("0a1b2c3d", "s-harbour", MAKER, since);
    begun_again_over(&mut skiff, dir.path(), &[laid]);
    assert_eq!(
        asked_after(&skiff, of_harbour()).await,
        Err(was_present()),
        "a word dated an hour after the ask names no time, so a leaving kept says it was here"
    );
}

/// Has the stand-in holder of a machine made in `dir` copy that
/// machine's book of starts, as the file stands the moment the
/// holder is asked to hold, to the file answered, and then hold as
/// it did.
fn holder_reading_the_book(dir: &Path) -> PathBuf {
    let seen = dir.join("book-as-the-holder-was-asked");
    let copies = format!(
        "cp '{}' '{}' 2>/dev/null\n",
        book_in(dir).display(),
        seen.display()
    );
    let keeps = crate::stand_in::keeps(&dir.join("given"));
    crate::stand_in::program(
        &dir.join("holder"),
        &format!("#!/bin/sh\n{copies}{keeps}{HOLDS}"),
    );
    seen
}

/// The lines of the book of starts at `file` that each say a word
/// of an arrival, in the file's order; none of a file that isn't
/// there.
fn words_in(file: &Path) -> Vec<Value> {
    let book = fs::read_to_string(file).unwrap_or_default();
    (book.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|line| line.get("arriving").cloned())
        .collect()
}

// The same row, from the landing node's side: the arrival of a
// session a proved end relays, saying its node kept the carry, has
// its word in the book's file by the time its holder is asked, with
// the id that holder is given. So a node killed there and begun
// again over that file answers the machine that asks by its session
// alone that none began, of a session that stood here before; and
// so does one that kept the start's line and whose answer was lost.
#[tokio::test]
async fn a_node_lays_a_word_of_a_relayed_arrival_before_its_holder_is_asked() {
    for marked in [(MAKER, true, true), (BESIDE, true, false)] {
        let from = marked.0;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        ends_link_with(&mut skiff, dir.path(), from);
        let (earlier, _) = earlier_and_since();
        seen_gone(&skiff, earlier, true);
        let seen = holder_reading_the_book(dir.path());
        let start = saying_kept(&arriving(&fenced, "s-harbour", from, None), &json!(true));
        let before = jiff::Timestamp::now().as_millisecond();
        let began = relayed_as(&skiff, dir.path(), marked, start).await;
        let after = jiff::Timestamp::now().as_millisecond();
        assert!(began.is_ok(), "{from}'s arrival begins: {began:?}");
        let given = fs::read_to_string(dir.path().join("given")).expect("the holder's words");
        let given: Vec<String> = given.lines().map(str::to_owned).collect();
        let held = given_after(&given, "--id");
        let laid = words_in(&seen);
        assert_eq!(
            laid.len(),
            1,
            "the book held one word of {from}'s arrival as its holder was asked: {laid:?}"
        );
        let said = |key: &str| laid[0][key].as_str().unwrap_or_default().to_owned();
        assert_eq!(
            (
                said("machine"),
                said("held"),
                said("session"),
                said("relayed_from")
            ),
            (
                "skiff".to_owned(),
                held.to_owned(),
                "s-harbour".to_owned(),
                from.to_owned()
            ),
            "naming this machine, the id its holder was given, the session and the machine \
             that relayed it: {laid:?}"
        );
        let at = laid[0]["at"].as_i64();
        assert!(
            at.is_some_and(|at| (before..=after).contains(&at)),
            "at this node's own time, between {before} and {after}: {laid:?}"
        );
        assert_eq!(
            words_in(&book_in(dir.path())),
            laid,
            "and the book says it once, the start's own line kept after it"
        );
        let asked = json!({"session": "s-harbour", "from": from});
        assert_eq!(
            asked_after(&skiff, asked.clone()).await,
            Ok(json!("Noted")),
            "asked by its session alone once the start's line is kept, {from} is answered \
             by that word, of a session that left here before it"
        );
        fs::copy(&seen, book_in(dir.path())).expect("the book as the holder was asked");
        begun_again(&mut skiff, dir.path());
        assert_eq!(
            asked_after(&skiff, asked).await,
            Ok(json!("Noted")),
            "and so is it by a node begun again over the book as it stood when the \
             holder was asked, which keeps no line of the start"
        );
    }
}

// Only the arrival a proved end relays, saying its node kept the
// carry, is asked after by that node, so no other start lays a
// word: not one no key proved, not one whose node says no carry
// kept, and not a start that is no arrival.
#[tokio::test]
async fn pin_no_start_but_a_proved_ends_arrival_of_a_carry_kept_lays_a_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut skiff, dir.path(), MAKER);
    let arrival = |session: &str| arriving(&fenced, session, MAKER, None);
    for (what, marked, start) in [
        (
            "an arrival no key proved",
            (MAKER, false, true),
            saying_kept(&arrival("s-auk"), &json!(true)),
        ),
        (
            "an arrival whose node says no carry kept",
            (MAKER, true, true),
            arrival("s-rook"),
        ),
        (
            "a start that is no arrival",
            (MAKER, true, true),
            saying_kept(&declaring_none(&fenced), &json!(true)),
        ),
    ] {
        let began = relayed_as(&skiff, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{what} begins: {began:?}");
        assert_eq!(
            words_in(&book_in(dir.path())),
            Vec::<Value>::new(),
            "{what} lays no word"
        );
    }
}

// The word is laid for the ask that may come after it, and the
// start is the session's way onto this machine: a book that can't
// be written says so in the log and the arrival begins all the
// same.
#[tokio::test]
async fn an_arrival_begins_though_its_word_cant_be_laid_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut skiff, dir.path(), MAKER);
    let book = dir.path().join("no-such-folder").join("starts.jsonl");
    skiff.starts = Arc::new(starts::Starts::at(book.clone()));
    let start = saying_kept(&arriving(&fenced, "s-harbour", MAKER, None), &json!(true));
    let began = relayed_as(&skiff, dir.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "the arrival begins: {began:?}");
    let opens = format!(
        "the word of the arrival of \"s-harbour\" that {MAKER} relayed isn't kept in {}: ",
        book.display()
    );
    let said = crate::lines::said_holding(&opens);
    assert_eq!(said.len(), 1, "the log says so once: {said:?}");
    assert!(
        said[0].ends_with(
            ". Its start goes on. This node keeps the word while it runs, and the file says \
             it when it is next written whole"
        ),
        "and what becomes of the word: {said:?}"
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
