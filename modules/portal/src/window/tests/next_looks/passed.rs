//! The cell next passes: one that wants him only to have seen a look that
//! asks nothing of him, wherever it is read. He walked by the key onto three
//! such cells of sessions on other machines and typed to each to ask why he
//! was there (16 December 2026). A look read in its cell is counted
//! nowhere; one that opens from here is the looks list's, and the line
//! counts it there after who needs him.

use super::*;

/// The key that goes to the next cell that needs him.
pub(super) const NEXT: (KeyCode, KeyModifiers) = (KeyCode::Char('n'), KeyModifiers::ALT);

/// A session as the node lists one that wants him for a look of
/// `kind` at `target`, which offers him `choices`.
pub(super) fn points_at(id: &str, kind: &str, target: &str, choices: &Value) -> Value {
    let look = json!({"title": "What changed", "kind": kind, "target": target});
    json!({"key": format!("session:{id}"), "wants": {"kind": "look",
        "since": "2026-12-08T11:00:00Z", "said": "Look: What changed",
        "ask": {"look": look, "choices": choices, "raised": 1}}})
}

/// The node's answer to the waits last asked for, its sessions
/// listed as `sessions`, read as the thread that asks reads it.
pub(super) fn waited(opened: &mut Opened, sessions: &[Value]) {
    let asked = cells::wants(&opened.window.held);
    let answered = reach::waited(asked, Some(sessions));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
}

/// What the line says at its right, the keys the window's.
pub(super) fn counted(opened: &Opened) -> String {
    at_right(&opened.rows()[13]).to_owned()
}

/// A window on the gate, the mirror alone needing him, with what
/// its line counts before the node says what the mirror wants. Its
/// theme holds a mark for a look, which the count of looks wears.
pub(super) fn before_the_mirror_says() -> (Opened, Instant) {
    let mut opened = opened_in(ONCE, (60, 15));
    let marks = [("separator", "\u{b7}"), ("waitsOnJoel", "W"), ("look", "L")];
    opened.window.theme = Theme::of(&[], &marks);
    opened.until("ready");
    assert_eq!(counted(&opened), "W 1", "the mirror wasn't counted");
    (opened, Instant::now() + Duration::from_secs(60))
}

#[test]
fn next_passes_a_cell_that_wants_only_a_look_read_in_it_and_the_line_counts_it_out() {
    let (mut opened, pressed) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    // The mirror's session runs on another machine and points him
    // at a file there, asking nothing back: nothing here opens it.
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there]);
    assert_eq!(counted(&opened), "", "a cell that asks nothing was counted");
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    let none = "next asked for a cell that asks nothing of him";
    assert_eq!(opened.asked(), [""; 0], "{none}");
    said_in_normal(&opened, "no other cell needs you");
    // Another comes to need him: the line counts that one alone,
    // and next goes to it, the mirror passed still.
    node_says(
        &mut opened,
        &[says("NEARBY", "Lanes Are Woven", "needs-you")],
    );
    assert_eq!(
        counted(&opened),
        "W 1",
        "the one that asks wasn't counted alone"
    );
    opened.struck_at(NEXT.0, NEXT.1, pressed + Duration::from_secs(60));
    assert_eq!(
        opened.asked(),
        ["join NEARBY"],
        "next went to no cell that asks"
    );
}

#[test]
fn next_stops_at_a_cell_whose_look_asks_him_to_pick() {
    let picks = json!([{"value": "keep"}, {"value": "drop"}]);
    let (mut opened, pressed) = before_the_mirror_says();
    let wants = points_at("s2", "file", "/work/notes/changed.md", &picks);
    waited(&mut opened, &[wants]);
    assert_eq!(counted(&opened), "W 1", "a pick was counted out");
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    let stops = "next passed a look with a pick";
    assert_eq!(opened.asked(), ["join MIRROR"], "{stops}");
}

// A row that asks nothing opens what it reports or is no row, and
// never a cell's window: a page is opened from the looks list, so
// its cell is no stop of the key and the line counts a look.
#[test]
fn next_passes_a_cell_whose_look_opens_from_here_and_the_line_counts_a_look() {
    let (mut opened, pressed) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    let page = points_at("s2", "page", "https://tern.example/plan", &seen);
    waited(&mut opened, &[page]);
    assert_eq!(counted(&opened), "L 1", "a page that asks nothing");
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    let none = "next asked for a cell whose look opens from the list";
    assert_eq!(opened.asked(), [""; 0], "{none}");
    said_in_normal(&opened, "no other cell needs you");
    // Its session asks him a question in the look's place: the
    // look is counted no more, and its cell is.
    let mut asks = says("MIRROR", "The Mirror Builds", "needs-you");
    (asks["id"], asks["asks"]) = (json!("s2"), json!("Run it now?"));
    node_says(&mut opened, &[asks]);
    assert_eq!(counted(&opened), "W 1", "a look gone was counted still");
}

// One fact is counted once: the cell he is in is counted as any he
// is in, and its look is counted beside it nowhere.
#[test]
fn a_look_that_opens_from_here_is_counted_with_its_cell_while_he_is_in_it() {
    let (mut opened, _) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    let mut gate = says("GATE01", "Gate on a Room", "needs-you");
    gate["id"] = json!("s1");
    node_says(&mut opened, &[gate]);
    let page = points_at("s1", "page", "https://tern.example/plan", &seen);
    waited(&mut opened, &[page]);
    assert_eq!(counted(&opened), "W 2", "the look of the cell shown");
}

#[test]
fn a_cell_passed_is_a_stop_again_once_it_asks_something_else() {
    let (mut opened, pressed) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there]);
    assert_eq!(counted(&opened), "", "a cell that asks nothing was counted");
    // Its session asks him a question in the look's place: what
    // was read of the look is no word on what it asks now.
    let mut asks = says("MIRROR", "The Mirror Builds", "needs-you");
    (asks["id"], asks["asks"]) = (json!("s2"), json!("Run it now?"));
    node_says(&mut opened, &[asks]);
    assert_eq!(counted(&opened), "W 1", "a cell that asks wasn't counted");
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    assert_eq!(
        opened.asked(),
        ["join MIRROR"],
        "next passed a cell that asks"
    );
}

// A look is listed until the node next says what its session
// wants, which may be after its cell has come to rest: a cell that
// needs him no more was counted in nothing, and is counted out of
// nothing.
#[test]
fn a_cell_at_rest_whose_look_is_listed_still_takes_nothing_from_the_count() {
    let (mut opened, _) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there]);
    assert_eq!(counted(&opened), "", "a cell that asks nothing was counted");
    let mut mirror = says("MIRROR", "The Mirror Builds", "quiet");
    mirror["id"] = json!("s2");
    let nearby = says("NEARBY", "Lanes Are Woven", "needs-you");
    node_says(&mut opened, &[mirror, nearby]);
    let rests = "a cell at rest took one from the count";
    assert_eq!(counted(&opened), "W 1", "{rests}");
}

#[test]
fn the_line_counts_a_cell_he_is_in_that_wants_only_a_look_as_any_he_is_in() {
    let (mut opened, pressed) = before_the_mirror_says();
    let seen = json!([{"value": "seen"}]);
    // The gate he is in comes to want him so, and the mirror asks.
    let mut gate = says("GATE01", "Gate on a Room", "needs-you");
    gate["id"] = json!("s1");
    node_says(&mut opened, &[gate]);
    let there = points_at("s1", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there]);
    assert_eq!(
        counted(&opened),
        "W 2",
        "the cell shown hid the one that asks"
    );
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    assert_eq!(
        opened.asked(),
        ["join MIRROR"],
        "next went to no cell that asks"
    );
}
