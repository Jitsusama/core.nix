//! The pair that opens the look he came for: what it has told once, what a
//! page that didn't open leaves it to tell, and what the line says of a look
//! nothing here opens or clears.

use super::*;

/// Presses the pair that opens the look of the cell shown.
fn pair(opened: &mut Opened, at: Instant) {
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::NONE, at);
    opened.struck_at(KeyCode::Char('x'), KeyModifiers::NONE, at);
}

/// How many sessions were told he saw a look since last asked.
fn told(opened: &Opened) -> usize {
    opened.lowered.try_iter().count()
}

/// A window on a desk come to the mirror's cell by the next-cell
/// key, its session pointing him at the plan's page, and when.
fn come_for_the_plan() -> (Opened, Instant) {
    let (mut opened, at) = on_a_desk();
    let seen = json!([{"value": "seen"}]);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let its_look = looks_at_the_plan(&[("session:s2", &seen)]);
    opened.window.hear(its_look).expect("it hears");
    (opened, at + Duration::from_secs(60))
}

// Return on a look's row tells its session at each opening and
// keeps no word of it, so a look wanted seen once more by the
// same name is one he has yet to see: the walk in kitty came to
// such a look's cell and the line said nothing of it.
#[test]
fn a_look_return_told_and_wanted_seen_again_is_said_as_he_comes_and_told_by_the_pair() {
    let (mut opened, mut at) = on_a_desk();
    let seen = json!([{"value": "seen"}]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    let its_look = || looks_at_the_plan(&[("session:s2", &seen)]);
    opened.window.hear(its_look()).expect("it hears");
    opened.returns(at);
    assert_eq!(opened_for_him(&opened), [PLAN], "Return opened no page");
    let ended = || page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(ended()).expect("it hears");
    assert_eq!(told(&opened), 1, "Return on its row told nobody");
    // Escape stops the typing over the list, and `:q` closes it.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "q");
    // Its session wants it seen again, and next comes to its cell.
    at += Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    opened.window.hear(its_look()).expect("it hears");
    notes(&opened, &["Look: A look", &format!("g x opens {PLAN}")]);
    at += Duration::from_secs(60);
    pair(&mut opened, at);
    opened.window.hear(ended()).expect("it hears");
    assert_eq!(told(&opened), 1, "the pair told nobody, or twice");
}

// His launcher opens a page of his machine's own sites in his
// browser, and the look he met on 15 December 2026 pointed at
// one: the ostiole took it for something read in its cell and told
// its session he saw it as he came, the page unopened.
#[test]
fn a_page_of_his_own_sites_is_said_as_he_comes_and_told_once_g_x_has_opened_it() {
    const SITE: &str = "http://sites.localhost:8484/tern/";
    let (mut opened, at) = on_a_desk();
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let look = json!({"title": "Its page", "kind": "page", "target": SITE});
    let wants = json!({"kind": "look", "since": "2026-12-08T11:00:00Z",
        "ask": {"look": look, "choices": [{"value": "seen"}], "raised": 1}});
    let session = json!({"key": "session:s2", "wants": wants});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(
        told(&opened),
        0,
        "its session was told he saw a page that hadn't opened"
    );
    notes(&opened, &["Look: Its page", &format!("g x opens {SITE}")]);
    pair(&mut opened, at + Duration::from_secs(60));
    assert_eq!(
        opened_for_him(&opened),
        [SITE],
        "the pair handed his opener no page"
    );
    let ended = page_ended(SITE, Ok(()), None, None);
    opened.window.hear(ended).expect("it hears");
    assert_eq!(told(&opened), 1, "the page opened and nobody was told");
}

// A page that didn't open was seen by nobody: its session is told
// nothing, and the pair pressed again tells it once it has opened.
#[test]
fn g_x_that_opened_nothing_tells_nobody_and_pressed_again_tells_once_it_opens() {
    let (mut opened, mut at) = come_for_the_plan();
    for (went, wanted, why) in [
        (Err("no browser".to_owned()), 0, "told of a page unopened"),
        (Ok(()), 1, "the pair pressed again didn't tell it, once"),
        (Ok(()), 0, "told twice he saw it"),
    ] {
        at += Duration::from_secs(60);
        pair(&mut opened, at);
        let ended = page_ended(PLAN, went, None, None);
        opened.window.hear(ended).expect("it hears");
        assert_eq!(told(&opened), wanted, "{why}");
    }
}

// The pair that could hand nothing over keeps no word that its
// session is told: once something here opens the page, it tells.
#[test]
fn g_x_that_only_said_where_a_look_is_tells_it_once_something_here_opens_it() {
    let (mut opened, at) = come_for_the_plan();
    opened.window.opener = None;
    pair(&mut opened, at);
    assert_eq!(
        opened_for_him(&opened),
        [""; 0],
        "a page was handed to no opener"
    );
    opened.window.opener = Some("opens-it");
    pair(&mut opened, at + Duration::from_secs(60));
    let ended = page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(ended).expect("it hears");
    assert_eq!(told(&opened), 1, "the pair that opened it told nobody");
}

// A page that opened with nothing left to tell its session told
// nobody, so the pair pressed again tells it yet.
#[test]
fn g_x_whose_page_opened_with_nobody_to_tell_tells_it_when_pressed_again() {
    let (mut opened, at) = come_for_the_plan();
    let (gone, _) = mpsc::channel();
    opened.window.lowers = gone;
    pair(&mut opened, at);
    let ended = || page_ended(PLAN, Ok(()), None, None);
    opened.window.hear(ended()).expect("it hears");
    let (lowers, lowered) = mpsc::channel();
    opened.window.lowers = lowers;
    pair(&mut opened, at + Duration::from_secs(60));
    opened.window.hear(ended()).expect("it hears");
    assert_eq!(
        lowered.try_iter().count(),
        1,
        "the pair pressed again told nobody"
    );
}

// One that wants words of his is answered in its cell, and `dd`
// clears no such look: the line says only what the pair does.
#[test]
fn a_look_that_wants_words_and_nothing_here_opens_is_not_said_to_be_cleared() {
    let (mut opened, at) = on_a_desk();
    opened.window.opener = None;
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let look = json!({"id": "plan", "title": "The plan", "kind": "page",
        "target": PLAN, "state": "waiting", "asks": true, "words": true,
        "raised": 2, "at": "2026-12-08T11:20:00Z"});
    let session = json!({"key": "session:s2", "presence": {"looks": [look]}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    notes(&opened, &["Look: The plan", "g x says where it is"]);
}
