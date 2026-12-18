//! The look of the cell he comes to: said, opened by its pair, and told seen
//! once it opened or where it is read in that cell; and a look whose file his
//! press opened nothing of, its session told so.

use super::pages::page_ended;
use super::*;
use crate::looks::whole::told::{self, Steer, Steered};
use crate::looks::whole::{Carried, Kept, Whole};

mod answered;
mod listed;
mod opened;
mod passed;

/// What was handed to the desktop's opener since last asked.
fn opened_for_him(opened: &Opened) -> Vec<String> {
    opened.browsed.try_iter().map(|open| open.target).collect()
}

/// A window his opener serves, and a time for its keys.
fn on_a_desk() -> (Opened, Instant) {
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    opened.gives();
    opened.window.opener = Some("opens-it");
    (opened, Instant::now() + Duration::from_secs(60))
}

/// What the node says where each of these sessions points him at
/// its own window: a look read in its cell, which asks only to be
/// seen.
fn look_at_their_windows(keys: &[&str]) -> Told {
    let says = |key: &&str| {
        let id = key.trim_start_matches("session:");
        let look = json!({"id": format!("of-{id}"), "at": "2026-12-08T11:00:00Z",
            "title": "Its window", "kind": "terminal", "target": id, "state": "waiting"});
        json!({"key": key, "presence": {"looks": [look]}})
    };
    Told::Reach(Answered::Lines(Some(keys.iter().map(says).collect())))
}

// His ostiole told a cell he saw the page its look pointed at as
// he came to that cell, the page unopened, and the look left his
// launcher (15 December 2026). A look that opens somewhere else is
// seen once it has opened there, as Return on its row has it.
#[test]
fn next_says_the_look_it_comes_to_and_g_x_opens_it_and_only_then_is_its_session_told() {
    let (mut opened, mut at) = on_a_desk();
    let seen = json!([{"value": "seen"}]);
    // The mirror needs him: next shows it, and asks the node what
    // its sessions point him at, which no list is open to ask.
    let _ = opened.gathers();
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    assert_eq!(opened.gathers(), 1, "what it points at wasn't asked");
    // Its look points at a page, which coming to its cell has
    // shown him nothing of: nobody is told he saw it. A key that
    // only goes on opens nothing, and the line says the pair that
    // does.
    let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
    opened.window.hear(its_look).expect("it hears");
    let none = "a key that goes on opened a page";
    assert_eq!(opened_for_him(&opened), [""; 0], "{none}");
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let unseen = "its session was told he saw a page that hadn't opened";
    assert_eq!(told(&opened).len(), 0, "{unseen}");
    let opens = format!("g x opens {PLAN}");
    notes(&opened, &["Look: A look", &opens]);
    // His `g x` hands the page to the opener, as Return on its
    // row would, and its session is told once that ended well.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    assert_eq!(opened_for_him(&opened), [PLAN], "g x opened something else");
    notes(&opened, &[&format!("opening {PLAN}")]);
    assert_eq!(told(&opened).len(), 0, "{unseen}");
    let heard = page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(heard).expect("it hears");
    let answer = answer::Answer {
        address: "MIRROR".to_owned(),
        names: answer::Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
        raised: Some(2),
        picked: None,
    };
    let by = "The Mirror Builds".to_owned();
    let untold = "its session wasn't told once its page had opened";
    assert_eq!(told(&opened), [Tell { answer, by }], "{untold}");
    // How telling it went is said, and the pair still.
    let (by, went) = ("The Mirror Builds".to_owned(), Ok(String::new()));
    let lowered = answer::Lowered {
        by,
        went,
        picked: None,
    };
    let heard = Told::Opened(Pointed::Seen(lowered));
    opened.window.hear(heard).expect("it hears");
    notes(&opened, &["telling The Mirror Builds you saw it", &opens]);
    // The pair opens it again; its session, told already, is
    // told no more.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    assert_eq!(opened_for_him(&opened), [PLAN], "g x opened something else");
    notes(&opened, &[&format!("opening {PLAN}")]);
    let heard = page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(heard).expect("it hears");
    assert_eq!(told(&opened).len(), 0, "told twice he saw it");
    // Its session wasn't told after all, so the pair tells it
    // again: pressed twice before the first has opened, it is
    // opened twice and its session told once.
    let lowered = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Err("the node isn't answering".to_owned()),
        picked: None,
    };
    let heard = Told::Opened(Pointed::Seen(lowered));
    opened.window.hear(heard).expect("it hears");
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    assert_eq!(opened_for_him(&opened), [PLAN, PLAN], "pressed twice");
    opened
        .window
        .hear(page_ended(PLAN, Ok(()), None, None))
        .expect("it hears");
    opened
        .window
        .hear(page_ended(PLAN, Ok(()), None, None))
        .expect("it hears");
    assert_eq!(
        told(&opened).len(),
        1,
        "two presses told it twice, or never"
    );
    // In a cell next came to for no look, the pair says so and
    // what lists every cell's.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
    opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
    opened.until("at GATE01");
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    notes(&opened, &["no look to open here", ":Looks lists them"]);
    assert_eq!(opened_for_him(&opened), [""; 0], "another cell's opened");
}

#[test]
fn next_tells_no_look_that_asks_nor_another_cell_s_nor_one_he_went_on_from() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let (mut opened, mut at) = on_a_desk();
    let (mirror, gate) = ("session:s2", "session:s1");
    let seen = json!([{"value": "seen"}]);
    let told = |opened: &Opened| opened.lowered.try_iter().count();
    // A look that offers him a choice is his to answer, and one
    // another cell points him at is read there: next tells
    // neither, and the pair opens the one this cell asks of.
    opened.struck_at(chord.0, chord.1, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let picks = json!([{"value": "keep"}, {"value": "drop"}]);
    let others = looks_at_the_plan(&[(mirror, &picks), (gate, &seen)]);
    opened.window.hear(others).expect("it hears");
    assert_eq!(
        told(&opened),
        0,
        "a look that asks, or another cell's, was told"
    );
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    assert_eq!(opened_for_him(&opened), [PLAN], "its own that asks");
    // Going back to the cell before is a road to it as next is,
    // and asks the node what that cell points him at.
    let _ = opened.gathers();
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
    assert_eq!(opened.asked(), ["join MIRROR", "join GATE01"]);
    opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
    opened.until("at GATE01");
    let unasked = "going back asked nothing of what its cell points at";
    assert_eq!(opened.gathers(), 1, "{unasked}");
    // Once he has gone on by the time the node answers, the cell
    // he left is told nothing: the one he went on to is the one
    // he is in, and its look is the one he came to.
    at += Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, at);
    opened.hears_joined("MIRROR", "echo at MIRROR again; sleep 30");
    opened.until("at MIRROR again");
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
    opened.hears_joined("GATE01", "echo at GATE01 last; sleep 30");
    opened.until("at GATE01 last");
    let late = look_at_their_windows(&[mirror, gate]);
    opened.window.hear(late).expect("it hears");
    let whom: Vec<String> = opened.lowered.try_iter().map(to).collect();
    assert_eq!(whom, ["GATE01"], "the cell he left, or not the one shown");
    assert_eq!(opened_for_him(&opened), [""; 0], "and something opened");
}

// Joel came to a cell whose look was a picture with three
// choices and pressed `g x`, which opened nothing (12 December
// 2026; the day before: "i also want to mmmake sure that I can
// ultimately engage with things whether through the luancher,
// the portal or otherwise"). A look that asks is his to answer
// and is told nothing; what it points at opens by the same
// pair, and the line says so and what answers it.
#[test]
fn a_look_that_asks_is_said_as_he_comes_to_its_cell_and_g_x_opens_it_and_tells_nobody() {
    let (mut opened, mut at) = on_a_desk();
    let told = |opened: &Opened| opened.lowered.try_iter().count();
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let picks = json!([{"value": "keep"}, {"value": "drop"}]);
    let asks = looks_at_the_plan(&[("session:s2", &picks)]);
    opened.window.hear(asks).expect("it hears");
    let opens = format!("g x opens {PLAN} · :Looks answers it");
    notes(&opened, &["Look: A look", &opens]);
    assert_eq!(told(&opened), 0, "a look that asks was told he saw it");
    assert_eq!(opened_for_him(&opened), [""; 0], "coming to it opened it");
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    assert_eq!(opened_for_him(&opened), [PLAN], "g x opened nothing");
    // Opened, it still waits on his answer: nobody is told.
    let ended = page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(ended).expect("it hears");
    assert_eq!(
        told(&opened),
        0,
        "opening a look that asks told its session"
    );
    // One another cell asks of him is said and opened in its own.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
    opened.hears_joined("GATE01", "echo at GATE01; sleep 30");
    opened.until("at GATE01");
    let others = looks_at_the_plan(&[("session:s2", &picks)]);
    opened.window.hear(others).expect("it hears");
    let said = opened.window.modes.note.clone().unwrap_or_default();
    let named = said.iter().any(|line| line.starts_with("Look:"));
    assert!(!named, "another cell's look is said here: {said:?}");
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    notes(&opened, &["no look to open here", ":Looks lists them"]);
    assert_eq!(opened_for_him(&opened), [""; 0], "another cell's opened");
}

// WCJQSG as his steward, 12 December 2026: where a cell holds
// more looks than one, the newest he hasn't answered is the
// one said and opened, whatever it asks.
#[test]
fn the_newest_look_a_cell_waits_on_is_the_one_said_and_opened_whatever_it_asks() {
    let (mut opened, mut at) = on_a_desk();
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let look = |id: &str, minute: u8, choices: Value| {
        json!({"id": id, "title": format!("The {id}"), "kind": "page",
        "target": format!("https://tern.example/{id}"), "state": "waiting",
        "asks": choices != json!([]), "choices": choices, "raised": 2,
        "at": format!("2026-12-08T11:{minute:02}:00Z")})
    };
    let picks = json!([{"label": "Keep It"}, {"label": "Roll It Back"}]);
    let looks = [look("plan", 20, json!([])), look("map", 30, picks)];
    let session = json!({"key": "session:s2", "presence": {"looks": looks}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    let opens = "g x opens https://tern.example/map · :Looks answers it";
    notes(&opened, &["Look: The map", opens]);
    let told = opened.lowered.try_iter().count();
    assert_eq!(told, 0, "the older, behind one that asks, was told");
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    let map = "https://tern.example/map";
    assert_eq!(opened_for_him(&opened), [map], "not the newest");
}

// WCJQSG as his steward, 12 December 2026, on Joel's words of
// the day before, which name no key ("i visit this, 20 times,
// and it doesn't go away"): every road he goes to a cell by
// tells a look read in that cell he saw it, as the key to the
// next does, so which key clears one is nothing he has to
// remember.
#[test]
fn every_road_he_goes_to_a_cell_by_tells_a_look_read_there_he_saw_it_once() {
    let (mut opened, _) = on_a_desk();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let (mirror, gate) = ("session:s2", "session:s1");
    let told = |opened: &Opened| opened.lowered.try_iter().map(to).collect::<Vec<_>>();
    // The cell the window opened on was no going of his.
    assert_eq!(opened.gathers(), 0, "its start asked of a look");
    // A cell he names.
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    assert_eq!(opened.gathers(), 1, ":e asked nothing of its cell's look");
    let its_look = look_at_their_windows(&[mirror, gate]);
    opened.window.hear(its_look).expect("it hears");
    assert_eq!(told(&opened), ["MIRROR"], "by :e");
    // The cell he was in before.
    opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
    asked_for_and_shown(&mut opened, "GATE01");
    assert_eq!(opened.gathers(), 1, "going back asked nothing");
    let its_look = look_at_their_windows(&[mirror, gate]);
    opened.window.hear(its_look).expect("it hears");
    assert_eq!(told(&opened), ["GATE01"], "by going back");
    // A buffer by its number, where the node still lists the
    // look its session was told of: one look is told once.
    runs(&mut opened, "b 2");
    asked_for_and_shown(&mut opened, "MIRROR");
    assert_eq!(opened.gathers(), 1, ":b asked nothing of its cell's look");
    let its_look = look_at_their_windows(&[mirror, gate]);
    opened.window.hear(its_look).expect("it hears");
    assert_eq!(told(&opened), [""; 0], "one look, told twice");
    // The buffer after it.
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "GATE01");
    assert_eq!(opened.gathers(), 1, ":bn asked nothing of its cell's look");
    // A look whose session couldn't be told stays the node's to
    // list, and his next coming to its cell tells it again.
    let lowered = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Err("the node isn't answering".to_owned()),
        picked: None,
    };
    let heard = Told::Opened(Pointed::Seen(lowered));
    opened.window.hear(heard).expect("it hears");
    runs(&mut opened, "bp");
    asked_for_and_shown(&mut opened, "MIRROR");
    let its_look = look_at_their_windows(&[mirror, gate]);
    opened.window.hear(its_look).expect("it hears");
    assert_eq!(told(&opened), ["MIRROR"], "an untold look, left untold");
}

// A buffer shown because the session before it ended is no
// road he went by: he pressed nothing, so nothing is asked and
// no look is told he saw it.
#[test]
fn a_buffer_shown_where_a_session_ended_asks_nothing_of_its_look() {
    let mut opened = on_rooms_that_end_with(0);
    let _ = opened.gathers();
    let ended = super::naming::its_join_ends_for_good(&mut opened);
    assert_eq!(ended, None, "a session's end ended the window");
    opened.until("opening Gate on a Room");
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    assert_eq!(opened.gathers(), 0, "a session's end asked for a look");
}

#[test]
fn next_tells_a_look_read_in_the_cell_it_comes_to_that_he_saw_it() {
    let (mut opened, at) = on_a_desk();
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    // Its look is at its own window, which nothing here opens:
    // it is read in the cell next has just shown, so its session
    // is told at once, as Return on its row tells it.
    let look = json!({"id": "of-s2", "at": "2026-12-08T11:00:00Z", "title": "Its window",
        "kind": "terminal", "target": "s2", "state": "waiting"});
    let says = json!({"key": "session:s2", "presence": {"looks": [look]}});
    let heard = Told::Reach(Answered::Lines(Some(vec![says])));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(
        opened.browsed.try_iter().count(),
        0,
        "its window was opened"
    );
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    let whom = |tell: &Tell| (tell.answer.address.clone(), tell.by.clone());
    let mirror = ("MIRROR".to_owned(), "The Mirror Builds".to_owned());
    assert_eq!(
        told.iter().map(whom).collect::<Vec<_>>(),
        [mirror],
        "untold"
    );
    // Nothing here opens it, so no pair is kept to.
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    notes(&opened, &["no look to open here", ":Looks lists them"]);
}

// The line said "g x opens it" of every look next came for:
// of a page it named no address before he pressed, and where
// no opener serves the window it said the pair opens what the
// pair only says.
#[test]
fn next_says_of_a_look_no_opener_serves_that_g_x_says_where_it_is() {
    let (mut opened, mut at) = on_a_desk();
    opened.window.opener = None;
    let seen = json!([{"value": "seen"}]);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
    opened.window.hear(its_look).expect("it hears");
    let unseen = "its session was told he saw what nothing here showed him";
    assert_eq!(opened.lowered.try_iter().count(), 0, "{unseen}");
    let clears = "g x says where it is · dd in :Looks clears it";
    notes(&opened, &["Look: A look", clears]);
    // The pair says the address whole, hands it to nothing and
    // tells nobody: what clears it is his to press.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
    notes(&opened, &[PLAN]);
    assert_eq!(opened_for_him(&opened), [""; 0], "with no opener");
    assert_eq!(opened.lowered.try_iter().count(), 0, "{unseen}");
}

/// The sum of the file the plan's look names.
const SUM: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

/// Where that file lies on its session's machine.
const FAR: &str = "/work/quests/U30BT9/attachments/as-said.md";

/// The plan's look as its session's presence says it stands,
/// with where a copy of its file lies.
fn stands() -> Value {
    let copy = json!({"quest": "U30BT9", "path": "attachments/plan.md", "sha256": SUM});
    json!({"id": "L30", "title": "The plan", "kind": "file", "target": FAR,
        "state": "waiting", "raised": 3, "at": "2026-12-08T11:30:00Z", "copy": copy})
}

/// A window on a desk over the list of looks, the session of
/// `key` pointing him at a plan whose copy its quest's folder
/// holds, and what the window has sent to tell a session his
/// press opened nothing.
fn over_a_plan_of(key: &str) -> (Opened, Receiver<Steer>) {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    let began = opened.window.beheld.steers.is_some();
    assert!(began, "the window began with no thread that tells one");
    let (steers, steered) = mpsc::channel();
    opened.window.beheld.steers = Some(steers);
    let session = json!({"key": key, "here": false, "presence": {"looks": [stands()]}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    opened.window.opener = Some("opens-it");
    (opened, steered)
}

/// Return on the plan's row at `at`, and the copier of its file
/// ended with `code`, or the opener itself failed where none.
fn presses_and_nothing_opens(opened: &mut Opened, at: Instant, code: Option<i32>) {
    opened.returns(at);
    assert_eq!(opened.browsed.try_iter().count(), 1, "no copy asked for");
    let ended = page_ended(FAR, Err("no copy".to_owned()), code, None);
    opened.window.hear(ended).expect("it hears");
}

/// Return on the plan's row at `at`, and the opener ended well:
/// handed the words its look carried, where `uncopied` says why
/// no copy of its file was made.
fn presses_and_it_opens(opened: &mut Opened, at: Instant, uncopied: Option<&str>) {
    opened.returns(at);
    let ended = page_ended(FAR, Ok(()), None, uncopied);
    opened.window.hear(ended).expect("it hears");
}

// He pressed `g x` on a look whose file had been written again
// (2026-12-12): the line told him why nothing opened, and the
// session that laid the look heard nothing.
#[test]
fn a_press_that_opens_nothing_of_a_look_s_file_tells_its_session_once() {
    let (mut opened, steered) = over_a_plan_of("session:s2");
    let mut at = Instant::now() + Duration::from_secs(2);
    let unopened = ["couldn't open it: no copy", FAR];
    let with = |more: &'static str| [&unopened[..], &[more]].concat();
    // Nothing is told at the press, only once the copier ended.
    opened.returns(at);
    assert_eq!(opened.browsed.try_iter().count(), 1, "no copy asked for");
    assert_eq!(steered.try_iter().count(), 0, "told before it ended");
    let ended = page_ended(FAR, Err("no copy".to_owned()), Some(65), None);
    opened.window.hear(ended).expect("it hears");
    let kept = Kept {
        quest: "U30BT9".to_owned(),
        path: "attachments/plan.md".to_owned(),
        sum: SUM.to_owned(),
    };
    let sent: Vec<Steer> = steered.try_iter().collect();
    let [steer] = &sent[..] else {
        panic!("its session wasn't told once: {sent:?}");
    };
    assert_eq!(steer.address, "MIRROR", "the cell the node holds for it");
    assert_eq!(steer.by, "The Mirror Builds", "what that cell is called");
    assert_eq!(steer.text, told::said("The plan", &kept, 65), "its line");
    assert_eq!((&*steer.of.1, steer.of.2), (SUM, 65), "what it is of");
    notes(&opened, &with("The Mirror Builds is being told so"));
    // The same ending at his next press tells it nothing more;
    // another ending is another line; an opener that failed with
    // the copy made tells nothing, and none says he saw it.
    for (code, told, said) in [
        (Some(65), 0, with("The Mirror Builds was told so before")),
        (Some(66), 1, with("The Mirror Builds is being told so")),
        (None, 0, unopened.to_vec()),
    ] {
        at += Duration::from_secs(2);
        presses_and_nothing_opens(&mut opened, at, code);
        assert_eq!(steered.try_iter().count(), told, "ended {code:?}");
        notes(&opened, &said);
    }
    assert_eq!(opened.lowered.try_iter().count(), 0, "told he saw it");
    // A line the node didn't take is said, and his next press
    // tells it again.
    let (by, of) = (steer.by.clone(), steer.of.clone());
    let went = Err("no session is at MIRROR".to_owned());
    let refused = Pointed::Unopened(Steered { by, of, went });
    opened.window.hear(Told::Opened(refused)).expect("it hears");
    let untold = "couldn't tell The Mirror Builds its look didn't open: no session is at MIRROR";
    notes(&opened, &[untold]);
    presses_and_nothing_opens(&mut opened, at + Duration::from_secs(2), Some(65));
    assert_eq!(steered.try_iter().count(), 1, "one taken back stayed told");
    // One the node took says nothing more.
    let (by, of, went) = (steer.by.clone(), steer.of.clone(), Ok(()));
    let taken = Pointed::Unopened(Steered { by, of, went });
    opened.window.hear(Told::Opened(taken)).expect("it hears");
    notes(&opened, &with("The Mirror Builds is being told so"));
}

// A session's own look, as the harness lays one of a short file:
// its want carries every word and names no copy, and its presence
// names the copy. A look of a file of 6,610 bytes read so on 12
// December 2026, and his press opened nothing.
#[test]
fn a_look_with_its_whole_words_and_a_copy_is_handed_over_with_both() {
    let (mut opened, steered) = over_a_plan_of("session:s2");
    let says = "# The plan\n\nfirst the mirror\n";
    let look = json!({"title": "The plan", "kind": "file", "target": FAR, "text": says});
    let session = json!({"key": "session:s2", "here": false,
        "wants": {"ask": {"look": look}, "since": "2026-12-08T11:00:00Z"},
        "presence": {"looks": [stands()]}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    // The opener's thread is handed the copy and the words behind
    // it, and the line calls what opens by the copy's name.
    opened.returns(Instant::now() + Duration::from_secs(2));
    let sent: Vec<Open> = opened.browsed.try_iter().collect();
    let kept = Kept {
        quest: "U30BT9".to_owned(),
        path: "attachments/plan.md".to_owned(),
        sum: SUM.to_owned(),
    };
    let carried = Carried {
        ending: "md".to_owned(),
        words: says.to_owned(),
    };
    let asked = Open {
        with: "opens-it",
        target: FAR.to_owned(),
        whole: Some(Whole::Either(kept.clone(), carried)),
    };
    assert_eq!(sent, [asked], "what the opener's thread was handed");
    notes(&opened, &["opening plan.md"]);
    // Where neither was made its session is told, as the session
    // of a look with a copy alone is.
    let ended = page_ended(FAR, Err("no copy".to_owned()), Some(66), None);
    opened.window.hear(ended).expect("it hears");
    let told: Vec<String> = steered.try_iter().map(|steer| steer.text).collect();
    assert_eq!(told, [told::said("The plan", &kept, 66)], "its line");
}

// His launcher opens the words a look carried and says nothing:
// the line says which he reads, and why, with how telling its
// session he saw it went, which is said after it.
#[test]
fn a_look_opened_by_the_words_it_carried_says_so_with_why_no_copy_was_made() {
    let (mut opened, _steered) = over_a_plan_of("session:s2");
    let carried = "opened from the words its look carried, not from its file";
    let why = "its bytes here aren't the look's: written again since, or not shared yet";
    let seen_by = |by: &str, went| {
        let (by, picked) = (by.to_owned(), None);
        Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
    };
    let lowered = |went| seen_by("The Mirror Builds", went);
    let taken = || Ok(String::new());
    let told = "telling The Mirror Builds you saw it";
    // Its session is being told he saw it, and how that went is
    // said next: the line waits for it, and says the two as one.
    let mut at = Instant::now() + Duration::from_secs(2);
    presses_and_it_opens(&mut opened, at, Some(why));
    assert_eq!(opened.lowered.try_iter().count(), 1, "told he saw it");
    notes(&opened, &["opening plan.md"]);
    // Another cell's telling isn't its own, and leaves it waiting.
    let other = seen_by("The Gate Holds", taken());
    opened.window.hear(other).expect("it hears");
    notes(&opened, &["telling The Gate Holds you saw it"]);
    opened.window.hear(lowered(taken())).expect("it hears");
    notes(&opened, &[told, carried, why]);
    // It is said once, and of no look opened by its copy.
    opened.window.hear(lowered(taken())).expect("it hears");
    notes(&opened, &[told]);
    at += Duration::from_secs(2);
    presses_and_it_opens(&mut opened, at, Some(why));
    at += Duration::from_secs(2);
    presses_and_it_opens(&mut opened, at, None);
    opened.window.hear(lowered(taken())).expect("it hears");
    notes(&opened, &[told]);
    // A session that couldn't be told leaves it said all the same.
    at += Duration::from_secs(2);
    presses_and_it_opens(&mut opened, at, Some(why));
    let refused = Err("no session is at MIRROR".to_owned());
    opened.window.hear(lowered(refused)).expect("it hears");
    let untold = "couldn't tell The Mirror Builds you saw it: no session is at MIRROR";
    notes(&opened, &[untold, carried, why]);
    // With no thread to tell its session by, nothing is said
    // after it: the line says it as the opener ends.
    let (gone, _) = mpsc::channel();
    opened.window.lowers = gone;
    presses_and_it_opens(&mut opened, at + Duration::from_secs(2), Some(why));
    notes(&opened, &[carried, why]);
}

// The node says only that it handed his answer on. Its session may
// still refuse it, and the look then stays with nothing to say why
// unless the line does.
#[test]
fn an_answer_its_session_refused_is_said_with_why_whichever_word_comes_first() {
    let (mut opened, _steered) = over_a_plan_of("session:s2");
    let seen = |talk: &str| {
        let (by, picked) = ("The Mirror Builds".to_owned(), None);
        let went = Ok(talk.to_owned());
        Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
    };
    let fails = |talk: &str, why: &str| {
        let failed = json!({"at": "2026-12-08T11:00:01Z", "why": why});
        let changed = json!({"key": format!("said:{talk}"), "kind": "said", "id": talk,
            "address": "MIRROR", "act": "answer", "at": "2026-12-08T11:00:00Z",
            "failed": failed});
        Told::Node(Heard::Said(json!({"changed": [changed]})))
    };
    // The node hands it on, and then its session refuses it.
    opened.window.hear(seen("t-1")).expect("it hears");
    notes(&opened, &["telling The Mirror Builds you saw it"]);
    let waits = fails("t-1", "it still waits");
    opened.window.hear(waits).expect("it hears");
    notes(
        &opened,
        &["The Mirror Builds didn't take that you saw it: it still waits"],
    );
    // A session's refusal that reaches the window ahead of the
    // node's own word is said as that word comes, in its place.
    let again = fails("t-2", "it was shown again");
    opened.window.hear(again).expect("it hears");
    opened.window.hear(seen("t-2")).expect("it hears");
    notes(
        &opened,
        &["The Mirror Builds didn't take that you saw it: it was shown again"],
    );
    // A talk that is no answer of this window's says nothing here.
    opened.window.modes.note = None;
    let other = fails("t-3", "it still waits");
    opened.window.hear(other).expect("it hears");
    notes(&opened, &[]);
}

// The node's word that it handed his answer on is not its session's
// that it took it: the line says a session is told only at that.
#[test]
fn a_session_is_said_to_be_told_only_once_it_took_the_answer() {
    let (mut opened, _steered) = over_a_plan_of("session:s2");
    let seen = |talk: &str| {
        let (by, picked) = ("The Mirror Builds".to_owned(), None);
        let went = Ok(talk.to_owned());
        Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
    };
    let record = |talk: &str, field: &str| {
        let mut changed = json!({"key": format!("said:{talk}"), "kind": "said", "id": talk,
            "address": "MIRROR", "act": "answer", "at": "2026-12-08T11:00:00Z"});
        changed[field] = json!("2026-12-08T11:00:01Z");
        Told::Node(Heard::Said(json!({"changed": [changed]})))
    };
    let telling = "telling The Mirror Builds you saw it";
    let told = "The Mirror Builds is told you saw it";
    // Handed on, and taken up by its session: being told still.
    opened.window.hear(seen("t-1")).expect("it hears");
    notes(&opened, &[telling]);
    let taken_up = record("t-1", "taken_up");
    opened.window.hear(taken_up).expect("it hears");
    notes(&opened, &[telling]);
    // Its session took it: told, in the place that said so, with
    // what else the line said left as it was.
    let aside = "what the line said beside it";
    let both = vec![telling.to_owned(), aside.to_owned()];
    opened.window.modes.note = Some(both);
    opened
        .window
        .hear(record("t-1", "answered"))
        .expect("it hears");
    notes(&opened, &[told, aside]);
    // One its session took before the node's own word came is
    // said as told at that word.
    opened
        .window
        .hear(record("t-2", "answered"))
        .expect("it hears");
    notes(&opened, &[told, aside]);
    opened.window.hear(seen("t-2")).expect("it hears");
    notes(&opened, &[told]);
    // A line that has come to say something else since is left.
    opened.window.hear(seen("t-3")).expect("it hears");
    opened.window.modes.note = Some(vec![aside.to_owned()]);
    opened
        .window
        .hear(record("t-3", "answered"))
        .expect("it hears");
    notes(&opened, &[aside]);
    // And one taken is followed no more: a late refusal of it
    // says nothing.
    let failed = json!({"at": "2026-12-08T11:00:02Z", "why": "late"});
    let late = json!({"key": "said:t-3", "kind": "said", "id": "t-3", "failed": failed});
    let late = Told::Node(Heard::Said(json!({"changed": [late]})));
    opened.window.hear(late).expect("it hears");
    notes(&opened, &[aside]);
}

#[test]
fn a_look_whose_session_nothing_here_can_tell_says_so_at_the_press() {
    // The node holds no cell for the session: nothing is sent.
    let (mut opened, steered) = over_a_plan_of("session:s7");
    let at = Instant::now() + Duration::from_secs(2);
    presses_and_nothing_opens(&mut opened, at, Some(65));
    assert_eq!(steered.try_iter().count(), 0, "one with no cell was told");
    let unheld = "its session isn't held here to be told";
    notes(&opened, &["couldn't open it: no copy", FAR, unheld]);
    // A thread that has gone tells nobody, and the press after
    // one that stands again tells it. This window's own clock:
    // a press timed by the first's may come too soon after the
    // key that opened this one's list, and be taken as that key.
    let (mut opened, steered) = over_a_plan_of("session:s2");
    drop(steered);
    let at = Instant::now() + Duration::from_secs(2);
    presses_and_nothing_opens(&mut opened, at, Some(65));
    let gone = "nothing here can tell The Mirror Builds so";
    notes(&opened, &["couldn't open it: no copy", FAR, gone]);
    let (steers, steered) = mpsc::channel();
    opened.window.beheld.steers = Some(steers);
    presses_and_nothing_opens(&mut opened, at + Duration::from_secs(2), Some(65));
    assert_eq!(steered.try_iter().count(), 1, "one unsent stayed told");
}
