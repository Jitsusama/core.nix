//! One key for one answer: the row under the line names each
//! answer to what the cell shown asks by Alt and its number, and
//! that key gives it, as a Return on its row in the float does.

use super::*;

/// What the row says of the question the gate's session asks.
const NAMED: [&str; 3] = ["Run it now?", "Alt+1 Yes", "Alt+2 No"];

/// A window on the gate, the keys the window's.
fn over_the_gate(columns: u16) -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", (columns, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened
}

/// Hears the node say the cell at `address`, called `name` and
/// the session `id`'s, stands as `standing` and asks `asks`.
fn node_says_it_asks(opened: &mut Opened, cell: [&str; 3], standing: &str, asks: &str) {
    let [address, id, name] = cell;
    let mut cell = says(address, name, standing);
    cell["id"] = json!(id);
    cell["asks"] = json!(asks);
    node_says(opened, &[cell]);
}

/// The gate, as the node names it and its session.
const GATE: [&str; 3] = ["GATE01", "s1", "Gate on a Room"];

/// Hears the node say the gate needs him and asks `asks`.
fn gate_needs(opened: &mut Opened, asks: &str) {
    node_says_it_asks(opened, GATE, "needs-you", asks);
}

/// Strikes Alt and `figure` a while after the window opened.
fn alt(opened: &mut Opened, figure: char) {
    let at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char(figure), KeyModifiers::ALT, at);
}

/// Strikes Alt and `figure` with no answer named, and hears the
/// node say `asks` for it: the key answers nothing and has the
/// node asked once.
fn alt_names(opened: &mut Opened, figure: char, asks: Told) {
    opened.gathers();
    alt(opened, figure);
    assert_eq!(opened.gathers(), 1, "a key with none named asked once");
    assert_eq!(told(opened), [], "a key with none named answered");
    opened.window.hear(asks).expect("it hears");
}

/// Each session the window has had told a pick since last read.
fn told(opened: &Opened) -> Vec<Tell> {
    opened.lowered.try_iter().collect()
}

/// The gate's session told the choice `value`, labelled `label`,
/// of the want `names`, as it was raised the `raised`th time.
fn pick(names: answer::Names, raised: u64, (value, label): (&str, &str)) -> Tell {
    let picked = answer::Pick::Choice {
        value: value.to_owned(),
        label: label.to_owned(),
    };
    Tell {
        answer: answer::Answer {
            address: "GATE01".to_owned(),
            names,
            raised: Some(raised),
            picked: Some(Box::new(picked)),
        },
        by: "Gate on a Room".to_owned(),
    }
}

/// The gate's question, as a pick names it.
fn question() -> answer::Names {
    answer::Names::Want("question@2026-12-08T11:00:00.250Z".to_owned())
}

/// On 18 December 2026 a cell held an act for his word, the row
/// named only the key that types, and his yes typed twice into the
/// cell was no pick. The row names each answer by its key once the
/// node has said what the session asks, and that key gives it.
#[test]
fn alt_and_a_figure_gives_the_answer_the_row_named_by_it_and_only_once() {
    let mut opened = over_the_gate(80);
    gate_needs(&mut opened, "Run it now?");
    // With none named the key answers nothing: it has them named.
    alt_names(&mut opened, '2', gate_asks(2));
    notes(&opened, &NAMED);
    let row = "Run it now? \u{b7} Alt+1 Yes \u{b7} Alt+2 No";
    assert_eq!(under(&opened), row, "the row under the line");
    alt(&mut opened, '2');
    assert_eq!(told(&opened), [pick(question(), 2, ("no", "No"))]);
    assert!(in_normal(&opened), "a pick took the keys from the window");
    notes(&opened, &["telling Gate on a Room you picked \"No\""]);
    // The key held, or struck again, picks nothing more: what he
    // answered is his no longer, though the node list it still.
    alt_names(&mut opened, '2', gate_asks(2));
    notes(&opened, &["Gate on a Room asks nothing to pick from here"]);
    alt(&mut opened, '1');
    assert_eq!(told(&opened), [], "an answered question was picked again");
}

/// An approval's answers are named and given as a question's are,
/// and the pick is named an approval's, which has it asked of the
/// agents daemon. A cell the node holds no words for is said by
/// what its session asks.
#[test]
fn an_approval_s_answers_are_named_by_its_title_and_a_key_gives_one_as_an_approval_s() {
    let mut opened = over_the_gate(80);
    let mut gate = asks(4);
    gate["kind"] = json!("approval");
    gate["panel"] = json!({"title": "Allow bash?", "body": ["git push --force"]});
    alt_names(&mut opened, '1', gate_wants(&gate));
    notes(&opened, &["Allow bash?", "Alt+1 Yes", "Alt+2 No"]);
    alt(&mut opened, '1');
    let approval = answer::Names::Approval("approval@2026-12-08T11:00:00.250Z".to_owned());
    assert_eq!(told(&opened), [pick(approval, 4, ("yes", "Yes"))]);
    notes(&opened, &["telling Gate on a Room you picked \"Yes\""]);
}

/// A question that takes words of his own names the key that types
/// after its answers; one that takes none names no such key, so
/// nothing invites a yes typed into the cell.
#[test]
fn the_key_that_types_is_named_after_the_answers_only_where_the_question_takes_words() {
    let mut opened = over_the_gate(80);
    gate_needs(&mut opened, "Run it now?");
    alt_names(&mut opened, '1', gate_asks_words(2));
    let [asks, yes, no] = NAMED;
    notes(&opened, &[asks, yes, no, "i types to the cell"]);
    let row = "Run it now? \u{b7} Alt+1 Yes \u{b7} Alt+2 No \u{b7} i types to the cell";
    assert_eq!(under(&opened), row, "the row under the line");
}

/// A figure past the answers named gives none and says so, and the
/// question stays named: the key of one that was named gives it.
#[test]
fn a_figure_past_the_answers_named_sends_nothing_and_the_next_key_still_picks() {
    let mut opened = over_the_gate(80);
    gate_needs(&mut opened, "Run it now?");
    alt_names(&mut opened, '3', gate_asks(2));
    alt(&mut opened, '3');
    notes(
        &opened,
        &["no answer 3 was named for Gate on a Room: nothing was sent"],
    );
    assert_eq!(told(&opened), [], "a figure past them picked");
    assert_eq!(opened.gathers(), 0, "a figure past them asked the node");
    alt(&mut opened, '1');
    assert_eq!(told(&opened), [pick(question(), 2, ("yes", "Yes"))]);
}

/// A key answers what he read on the row and nothing else: where
/// the cell asks something else by the time he presses, or needs
/// him no more, nothing is sent and the line says which.
#[test]
fn a_cell_that_asks_something_else_or_nothing_by_his_key_is_sent_no_pick() {
    let mut opened = over_the_gate(80);
    gate_needs(&mut opened, "Run it now?");
    alt_names(&mut opened, '1', gate_asks(2));
    gate_needs(&mut opened, "Push it now?");
    alt(&mut opened, '1');
    notes(
        &opened,
        &["Gate on a Room asks something else now: nothing was sent"],
    );
    gate_needs(&mut opened, "Run it now?");
    alt_names(&mut opened, '1', gate_asks(2));
    node_says_it_asks(&mut opened, GATE, "moving", "");
    alt(&mut opened, '1');
    notes(&opened, &["that question is gone: nothing was sent"]);
    assert_eq!(told(&opened), [], "a question he didn't read was answered");
}

/// Answers with no key each, more than nine or more than the row
/// has room for beside the ask, are named by none: the row says
/// what lists them, and a key gives nothing.
#[test]
fn answers_too_many_or_too_wide_for_the_row_are_named_by_what_lists_them_and_no_key() {
    // A window with room for ten: nine have a key each, ten none.
    let mut opened = over_the_gate(160);
    gate_needs(&mut opened, "Which room?");
    let rooms = |many: u8| {
        let room = |room| json!({"value": format!("r{room}"), "label": format!("R{room}")});
        let mut asks = asks(2);
        asks["ask"]["choices"] = json!((1..=many).map(room).collect::<Vec<Value>>());
        gate_wants(&asks)
    };
    alt_names(&mut opened, '1', rooms(10));
    notes(&opened, &["Which room?", ":Answer lists its 10 answers"]);
    alt_names(&mut opened, '1', rooms(10));
    assert_eq!(told(&opened), [], "a key with none named for it picked");
    alt_names(&mut opened, '9', rooms(9));
    let named = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(named.len(), 10, "nine answers and the ask: {named:?}");
    alt(&mut opened, '9');
    assert_eq!(told(&opened), [pick(question(), 2, ("r9", "R9"))]);
    // Two answers ask 39 squares with the least of the ask.
    let mut narrow = over_the_gate(38);
    gate_needs(&mut narrow, "Run it now?");
    alt_names(&mut narrow, '1', gate_asks(2));
    notes(&narrow, &["Run it now?", ":Answer lists its 2 answers"]);
    let mut room = over_the_gate(39);
    gate_needs(&mut room, "Run it now?");
    alt_names(&mut room, '1', gate_asks(2));
    notes(&room, &NAMED);
}

/// As he comes to a cell that needs him the window asks the node
/// what its session asks, and the answers are named over the ask
/// said as he came; over a note of anything else they are not, and
/// a key then has them named and gives none.
#[test]
fn the_answers_are_named_as_he_comes_to_a_cell_that_asks_and_never_over_another_note() {
    let comes = || {
        let mut opened = over_the_gate(80);
        let mirror = ["MIRROR", "s2", "The Mirror Builds"];
        node_says_it_asks(&mut opened, mirror, "needs-you", "Run it now?");
        opened.waits(&[]);
        opened.gathers();
        let at = Instant::now() + Duration::from_secs(60);
        opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
        opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
        opened.until("at MIRROR");
        notes(&opened, &["Run it now?", "i types to the cell"]);
        assert_eq!(opened.gathers(), 1, "the node wasn't asked as he came");
        opened
    };
    let mirror_asks = || wants_of("s2", &asks(2));
    let mut opened = comes();
    opened.window.hear(mirror_asks()).expect("it hears");
    notes(&opened, &NAMED);
    // The line says which cell is shown by the time the node says.
    let mut opened = comes();
    opened.press(KeyCode::Char('g'), KeyModifiers::CONTROL);
    let said = opened.window.modes.note.clone();
    opened.window.hear(mirror_asks()).expect("it hears");
    assert_eq!(opened.window.modes.note, said, "named over another note");
    alt_names(&mut opened, '1', mirror_asks());
    notes(&opened, &NAMED);
    // He is typing to the cell by the time the node says.
    let mut opened = comes();
    opened.gives();
    opened.window.hear(mirror_asks()).expect("it hears");
    assert_eq!(opened.window.modes.note, None, "named as he typed to it");
}
