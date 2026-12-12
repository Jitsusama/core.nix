//! A word searched across what the cells say and wrote, and a quest's own cells.

use super::*;

/// Hears the node list its two cells' sessions with the lines
/// each keeps, the mirror's now saying `mirror`.
fn node_lists(opened: &mut Opened, mirror: &str) {
    let said = |text: &str| json!({"text": text});
    let gate = json!({"landed": said("The hourly build is green"),
        "now": said("Reading the room's log")});
    let sessions = vec![
        json!({"key": "session:s1", "presence": {"strip": gate}}),
        json!({"key": "session:s2", "presence": {"strip": {"now": said(mirror)}}}),
    ];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
}

#[test]
fn a_word_is_searched_across_what_every_cell_says_and_read_under_each_cell() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // The list of every cell reads no lines, however the node's
    // cells change under it.
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(&mut opened, &[]);
    assert_eq!(opened.gathers(), 0, "a list of cells asked for lines");
    // A level out counts the search's rows, so asks; and what
    // the node answers is counted without asking again.
    opened.type_in("-");
    assert_eq!(opened.gathers(), 1, "going out a level");
    let unread = opened.starting("Search  ");
    assert!(unread.ends_with("  0"), "lines not read yet: {unread}");
    node_lists(&mut opened, "Mirroring the rooms");
    assert_eq!(opened.gathers(), 0, "an answer was asked for again");
    let counted = opened.starting("Search  ");
    assert!(
        counted.ends_with("  5"),
        "two cells, three lines: {counted}"
    );
    opened.type_in("/search");
    let went = Instant::now();
    opened.returns(went);
    assert_eq!(opened.gathers(), 1, "going in to the search");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  5 of 5"), "every row: {titled}");
    // A level out and in again keeps what the node listed.
    opened.type_in("-");
    let kept = opened.rested_on();
    assert!(
        kept.starts_with("Search  ") && kept.ends_with("  5"),
        "the lines went with the level: {kept}"
    );
    opened.returns(went + Duration::from_secs(1));
    assert_eq!(opened.gathers(), 2, "out a level and in again");
    // Each cell in the order the list of every cell has them,
    // and under each what it says.
    let rows = opened.rows();
    let first = rows
        .iter()
        .position(|row| row.contains("W The Mirror Builds"));
    let first = first.expect("the cell that needs him is listed");
    let under: Vec<&str> = rows[first + 1..first + 5]
        .iter()
        .map(|row| row.trim())
        .collect();
    assert_eq!(under[0], "now       Mirroring the rooms");
    assert!(under[1].contains("Gate on a Room"), "{under:#?}");
    assert_eq!(under[2], "landed    The hourly build is green");
    assert_eq!(under[3], "now       Reading the room's log");
    // A word typed keeps the lines that hold it, each under its
    // cell, and j goes down to the line.
    opened.type_in("/rooms");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  2 of 5"), "one cell says it: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.asked();
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "now       Mirroring the rooms");
    // The line is its cell's, whose session stays watched.
    assert_eq!(opened.asked(), [""; 0], "a line looked away from its cell");
    // The node's cells changing under the search asks again, and
    // what it then lists is found over, the choice on its line; a
    // node that doesn't say leaves what it last said.
    node_says(&mut opened, &[]);
    assert_eq!(opened.gathers(), 1, "the node's cells changed");
    node_lists(&mut opened, "Mirrors the rooms");
    assert_eq!(opened.rested_on(), "now       Mirrors the rooms");
    let silent = Told::Reach(Answered::Lines(None));
    opened.window.hear(silent).expect("it hears");
    assert_eq!(opened.rested_on(), "now       Mirrors the rooms");
    assert_eq!(opened.gathers(), 0, "an answer asked again");
    // Return on a line opens the cell that says it.
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked.last().map(String::as_str), Some("join MIRROR"));
}

#[test]
fn a_word_is_searched_in_what_the_cells_wrote_once_their_logs_are_read() {
    use crate::wrote::{Folder, add, replied, typed};
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // The list of every cell reads no log; a level out counts the
    // search's rows, so has both cells' sessions read.
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.recalls(), [""; 0], "a list of cells read logs");
    opened.type_in("-");
    assert_eq!(opened.recalls(), ["s1 s2"], "going out a level");
    let folder = Folder::of("window");
    let said = [
        typed("e1", "Cut the keys for the rooms"),
        replied("e2", "The keys are cut.\nNothing else changed."),
    ];
    let log = folder.log("--src--/2026-12-09T10-00-00-000Z_s2.jsonl", None, &said);
    let read = |opened: &mut Opened| {
        let heard = Told::Reach(Answered::Wrote(folder.read(&["s1", "s2"])));
        opened.window.hear(heard).expect("it hears");
    };
    // What was written is no row until the node has listed what
    // the cells say, which the list says is unread till then.
    read(&mut opened);
    let unread = opened.starting("Search  ");
    assert!(unread.ends_with("  0"), "lines not read yet: {unread}");
    node_lists(&mut opened, "Mirroring the rooms");
    let counted = opened.starting("Search  ");
    assert!(
        counted.ends_with("  8"),
        "five rows, three lines: {counted}"
    );
    opened.type_in("/search");
    let went = Instant::now();
    opened.returns(went);
    assert_eq!(opened.recalls(), ["s1 s2"], "going in to the search");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  5 of 8"), "nothing typed: {titled}");
    // A session two cells name is read for neither, and what was
    // read of it while one did is no row meanwhile.
    node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s2"})]);
    assert_eq!(opened.recalls(), [""], "two cells name one session");
    let titled = opened.starting("Search  ");
    // The node listed what that cell says by the session it named.
    assert!(titled.ends_with("  4 of 4"), "what neither wrote: {titled}");
    opened.type_in("/keys");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  0 of 4"), "a word it wrote: {titled}");
    for _ in "keys".chars() {
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    }
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s1"})]);
    assert_eq!(opened.recalls(), ["s1 s2"], "each names its own again");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  5 of 8"), "what one wrote: {titled}");
    // A word typed finds the lines that hold it under their cell,
    // the newest first, after what the cell says.
    opened.type_in("/KEYS");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  3 of 8"), "a cell, two lines: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert!(opened.rested_on().contains("The Mirror Builds"), "its cell");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "wrote     The keys are cut.");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "you typed Cut the keys for the rooms");
    // A log read again while the list floats is found over, the
    // choice on its row; and the node's cells changing under the
    // list has the logs read again.
    add(&log, &[replied("e3", "New keys went to the rooms.")]);
    read(&mut opened);
    assert_eq!(opened.rested_on(), "you typed Cut the keys for the rooms");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  4 of 9"), "one line more: {titled}");
    opened.type_in("kk");
    assert_eq!(opened.rested_on(), "wrote     New keys went to the rooms.");
    node_says(&mut opened, &[]);
    assert_eq!(opened.recalls(), ["s1 s2"], "the node's cells changed");
    // Return on a line opens the cell that wrote it.
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked.last().map(String::as_str), Some("join MIRROR"));
}

/// Hears the node answer `ask` with two lines the mirror wrote
/// and three older ones counted.
fn node_recalls(opened: &mut Opened, ask: &far::Ask) {
    let line = |entry: &str, who: &str, text: &str| {
        json!({"entry": entry, "nth": 0, "who": who,
            "text": text})
    };
    let lines = [
        line("e2", "model", "The keys are cut."),
        line("e1", "person", "Cut the keys for the rooms"),
    ];
    let answer = json!({"recalled": [{"id": "s2", "older": 3, "lines": lines}]});
    let told = far::answering(ask, &answer);
    let heard = Told::Reach(Answered::Far(ask.clone(), told));
    opened.window.hear(heard).expect("it hears");
}

#[test]
fn a_word_is_searched_in_what_a_cell_with_no_log_here_wrote_as_the_node_answers() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    let unlogged = |opened: &mut Opened, sessions: &[&str]| {
        let sessions = sessions.iter().map(|id| (*id).to_owned()).collect();
        let heard = Told::Reach(Answered::Unlogged(sessions));
        opened.window.hear(heard).expect("it hears");
    };
    // The list of every cell looks a word up in what none wrote.
    unlogged(&mut opened, &["s2"]);
    opened.finds();
    opened.type_in("keys");
    let asked = opened.asks_afar();
    assert!(
        asked.is_empty(),
        "a list of cells asked the node: {asked:?}"
    );
    for _ in "keys".chars() {
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    }
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/search");
    opened.returns(Instant::now());
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_lists(&mut opened, "Mirroring the rooms");
    let asked = opened.asks_afar();
    assert!(asked.is_empty(), "nothing is typed to ask for: {asked:?}");
    // Each letter typed is another ask of the cell with no log
    // here alone, which the thread asks once he stops.
    opened.type_in("/key");
    let asks = opened.asks_afar();
    let said: Vec<String> = asks.iter().map(afar).collect();
    assert_eq!(said, ["k: s2", "ke: s2", "key: s2"], "as he typed");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  0 of 5"), "not answered yet: {titled}");
    // What the node answers is found at once, under its cell.
    node_recalls(&mut opened, &asks[2]);
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  3 of 7"), "a cell, two rows: {titled}");
    // Typed on, the line that holds the word still is a row
    // meanwhile, the count of older ones, of other words, none.
    opened.type_in("s");
    let asks = opened.asks_afar();
    let said: Vec<String> = asks.iter().map(afar).collect();
    assert_eq!(said, ["keys: s2"], "the word typed on");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  2 of 6"), "a cell, one line: {titled}");
    node_recalls(&mut opened, &asks[0]);
    let asked = opened.asks_afar();
    assert!(asked.is_empty(), "an answer asked again: {asked:?}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert!(opened.rested_on().contains("The Mirror Builds"), "its cell");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "wrote     The keys are cut.");
    opened.type_in("j");
    let older = "wrote     \u{2026} and 4 older lines hold keys";
    assert_eq!(opened.rested_on(), older, "the oldest counted too");
    // A log of its session read here stands before the node's.
    let folder = crate::wrote::Folder::of("afar");
    let wrote = [crate::wrote::typed("e1", "Keys read on this machine")];
    folder.log("2026-12-09T10-00-00-000Z_s2.jsonl", None, &wrote);
    let read = Answered::Wrote(folder.read(&["s2"]));
    opened.window.hear(Told::Reach(read)).expect("it hears");
    unlogged(&mut opened, &[]);
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  2 of 6"), "this machine's log: {titled}");
    let rows = opened.rows();
    let here = rows
        .iter()
        .any(|row| row.contains("Keys read on this machine"));
    assert!(here, "what was read here is no row: {rows:#?}");
    let asked = opened.asks_afar();
    assert!(
        asked.is_empty(),
        "a cell with a log here is asked of: {asked:?}"
    );
}

#[test]
fn the_cells_the_node_answered_nothing_for_are_counted_beside_what_s_typed() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    let unlogged = |opened: &mut Opened, sessions: &[&str]| {
        let sessions = sessions.iter().map(|id| (*id).to_owned()).collect();
        let heard = Told::Reach(Answered::Unlogged(sessions));
        opened.window.hear(heard).expect("it hears");
    };
    let left_out = |opened: &Opened| {
        let rows = opened.rows();
        let said = rows.iter().find(|row| row.contains("not searched"));
        said.map(|row| row.trim().to_owned()).unwrap_or_default()
    };
    // The list of every cell looks a word up in what none wrote,
    // and so says nothing of what wasn't searched.
    unlogged(&mut opened, &["s1", "s2"]);
    opened.finds();
    opened.type_in("key");
    assert_eq!(left_out(&opened), "", "a list of cells");
    for _ in "key".chars() {
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    }
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/search");
    opened.returns(Instant::now());
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_lists(&mut opened, "Mirroring the rooms");
    assert_eq!(left_out(&opened), "", "nothing typed searches none");
    // Until the node answers, the word was looked for in neither
    // cell, which the row he types on says at its end.
    opened.type_in("/key");
    let asks = opened.asks_afar();
    let neither = left_out(&opened);
    let both = "  2 cells on other machines not searched";
    assert!(neither.ends_with(both), "not answered yet: {neither}");
    assert!(neither.contains("key"), "beside what's typed: {neither}");
    // It answers for the mirror and says nothing of the gate.
    node_recalls(&mut opened, &asks[2]);
    let gate = left_out(&opened);
    let one = "  1 cell on another machine not searched";
    assert!(gate.ends_with(one), "the gate alone: {gate}");
    // A log of the gate's read here leaves none unsearched.
    unlogged(&mut opened, &["s2"]);
    assert_eq!(left_out(&opened), "", "every cell was searched");
}

#[test]
fn a_quest_s_list_asks_the_node_of_its_own_cells_and_by_no_quest_s_name() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // Two cells work on one quest, called what its worst cell
    // is, and a third on another.
    let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
    let other = json!({"key": "cell:OTHER1", "kind": "cell", "type": "session",
        "name": "OTHER1", "title": "π - Other Work - world", "id": "s3",
        "standing": "moving", "quest": "QEST-ELSE"});
    node_says(&mut opened, &[works("GATE01"), works("MIRROR"), other]);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/que");
    let went = Instant::now();
    opened.returns(went);
    opened.returns(went + Duration::from_secs(2));
    // Until this machine's logs are read through, no cell is
    // known to have none; it is asked of the node as soon as
    // it is, the word typed already.
    opened.type_in("mirror");
    let asked = opened.asks_afar();
    assert!(asked.is_empty(), "no log was said unread: {asked:?}");
    let sessions = ["s1", "s2", "s3"].map(str::to_owned).to_vec();
    let heard = Told::Reach(Answered::Unlogged(sessions));
    opened.window.hear(heard).expect("it hears");
    let asks = opened.asks_afar();
    let last = asks.last().expect("the node is asked");
    assert_eq!(afar(last), "mirror: s1 s2", "the quest's cells alone");
    // The quest goes by the mirror's name, which is no name of
    // the gate's here, where it is every cell's.
    assert_eq!(last.sessions[0].all, ["mirror"], "a word the gate wrote");
    assert_eq!(
        last.sessions[1].any,
        ["mirror"],
        "a word the mirror goes by"
    );
    // Out in the search across every cell it stands for both.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("--/search");
    opened.returns(went + Duration::from_secs(4));
    opened.type_in("mirror");
    let asks = opened.asks_afar();
    let last = asks.last().expect("the node is asked");
    assert_eq!(
        afar(last),
        "mirror: s1 s2 s3",
        "every cell with no log here"
    );
    assert_eq!(last.sessions[0].any, ["mirror"], "its quest's name");
    assert_eq!(last.sessions[2].all, ["mirror"], "another quest's cell");
    // A session two cells name is asked of for neither.
    node_says(&mut opened, &[json!({"key": "cell:GATE01", "id": "s2"})]);
    let asks = opened.asks_afar();
    let last = asks.last().expect("the node is asked");
    assert_eq!(afar(last), "mirror: s3", "two cells name one session");
}

#[test]
fn a_word_typed_over_a_quest_s_cells_is_searched_across_what_they_say() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // Each cell works on a quest of its own.
    let alone = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": cell});
    node_says(&mut opened, &[alone("GATE01"), alone("MIRROR")]);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/que");
    let went = Instant::now();
    opened.returns(went);
    opened.type_in("gat");
    opened.gathers();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.gathers(), 1, "going in to a quest's cells");
    // Until the node has listed what the cells say, a word finds
    // a cell by what it goes by alone, as before: what it wrote
    // is no row either, its log read or not.
    let folder = crate::wrote::Folder::of("unlisted");
    let wrote = [crate::wrote::typed("e1", "Open the gate")];
    folder.log("2026-12-09T10-00-00-000Z_s1.jsonl", None, &wrote);
    let read = Answered::Wrote(folder.read(&["s1"]));
    opened.window.hear(Told::Reach(read)).expect("it hears");
    opened.type_in("gate");
    let titled = opened.starting("Gate on a Room  ");
    assert!(titled.ends_with("  1 of 1"), "by its name: {titled}");
    let none = Answered::Wrote(Written::new());
    opened.window.hear(Told::Reach(none)).expect("it hears");
    for _ in "gate".chars() {
        opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    }
    node_lists(&mut opened, "Mirroring the rooms");
    let titled = opened.starting("Gate on a Room  ");
    assert!(titled.ends_with("  1 of 1"), "nothing typed: {titled}");
    // Letters the gate says and doesn't go by keep that line
    // under it, and the mirror, which says them too, is another
    // quest's.
    opened.type_in("ing");
    let titled = opened.starting("Gate on a Room  ");
    assert!(titled.ends_with("  2 of 3"), "its cell and line: {titled}");
    let rows = opened.rows();
    let other = rows[..29].iter().any(|row| row.contains("Mirroring"));
    assert!(!other, "another quest's cell is searched: {rows:#?}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "now       Reading the room's log");
    // Return on the line goes to the cell that says it, which is
    // the one shown: the finder is put away over it.
    opened.asked();
    opened.returns(went + Duration::from_secs(4));
    let asked = opened.asked();
    let last = asked.last().map(String::as_str);
    assert_eq!(
        last,
        Some("look away"),
        "Return on a line of the cell shown"
    );
    assert!(!opened.window.floats(), "the finder wasn't put away");
}

#[test]
fn a_cell_s_name_over_its_quest_unfolds_nothing_and_lines_not_come_are_said_so() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // Both cells work on one quest, called what its worst cell is.
    let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
    node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/que");
    let went = Instant::now();
    opened.returns(went);
    opened.gathers();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.gathers(), 1, "going in to a quest's cells");
    let wipes = |opened: &mut Opened, typed: &str| {
        for _ in typed.chars() {
            opened.press(KeyCode::Backspace, KeyModifiers::NONE);
        }
    };
    // A word no cell goes by, looked for before the node lists
    // what they say, isn't said to be said by none; nor after a
    // gather that failed.
    opened.type_in("log");
    let unread = |opened: &Opened| {
        let rows = opened.rows();
        rows.iter().any(|row| row.contains("no lines have come"))
    };
    assert!(unread(&opened), "lines not come: {:#?}", opened.rows());
    let silent = Told::Reach(Answered::Lines(None));
    opened.window.hear(silent).expect("it hears");
    assert!(unread(&opened), "a gather failed: {:#?}", opened.rows());
    node_lists(&mut opened, "Mirroring the rooms");
    let titled = opened.starting("The Mirror Builds");
    assert!(titled.ends_with("  2 of 5"), "the gate's line: {titled}");
    wipes(&mut opened, "log");
    // A space is nothing typed: the cells alone are counted.
    opened.type_in(" ");
    let titled = opened.starting("The Mirror Builds");
    assert!(titled.ends_with("  2 of 2"), "a space typed: {titled}");
    wipes(&mut opened, " ");
    // What a cell goes by finds it and unfolds nothing it says.
    opened.type_in("gate");
    let titled = opened.starting("The Mirror Builds");
    assert!(titled.ends_with("  1 of 5"), "by its name: {titled}");
    wipes(&mut opened, "gate");
    // The quest is called what the mirror is, and its name
    // stands for no other cell of it: the gate's line isn't
    // found by the quest's name with a word the line holds.
    opened.type_in("builds log");
    let titled = opened.starting("The Mirror Builds");
    assert!(titled.ends_with("  0 of 5"), "the quest's name: {titled}");
    wipes(&mut opened, "builds log");
    // A line of the cell that isn't shown: the node's cells
    // changing under it asks again, and Return joins that cell.
    opened.type_in("mirroring");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "now       Mirroring the rooms");
    opened.gathers();
    node_says(&mut opened, &[]);
    assert_eq!(opened.gathers(), 1, "the node's cells changed under it");
    opened.asked();
    opened.returns(went + Duration::from_secs(4));
    let asked = opened.asked();
    let last = asked.last().map(String::as_str);
    assert_eq!(last, Some("join MIRROR"), "Return on another cell's line");
}

#[test]
fn a_quest_s_name_searches_its_cells_and_no_lines_are_asked_for_with_no_finder() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    // Both cells work on one quest, called what its worst cell is.
    let works = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": "QEST-ROOMS"});
    node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
    assert_eq!(opened.gathers(), 0, "lines were asked for with no finder");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/search");
    opened.returns(Instant::now());
    node_lists(&mut opened, "Mirroring the rooms");
    // The mirror's name is the quest's, so the gate's line that
    // holds the word is found by it, and the mirror's own aren't.
    opened.type_in("mirror log");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  2 of 5"), "the gate's line: {titled}");
    // Each in a quest of its own, the gate goes by the mirror's
    // name no more.
    let alone = |cell: &str| json!({"key": format!("cell:{cell}"), "quest": cell});
    node_says(&mut opened, &[alone("GATE01"), alone("MIRROR")]);
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  0 of 5"), "by another's quest: {titled}");
    node_says(&mut opened, &[works("GATE01"), works("MIRROR")]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "now       Reading the room's log");
    // Put away, it asks nothing as the node's cells change.
    opened.gathers();
    runs(&mut opened, "q");
    node_says(&mut opened, &[]);
    assert_eq!(
        opened.gathers(),
        0,
        "lines were asked for by a finder put away"
    );
    // And what the node lists late is of a list nobody reads,
    // though it come between the two keys that float the next:
    // a finder floated after holds none of it.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(" ");
    node_lists(&mut opened, "Mirroring the rooms");
    opened.type_in("f");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-");
    let unread = opened.starting("Search  ");
    assert!(
        unread.ends_with("  0"),
        "lines as old as the last: {unread}"
    );
    // Unlisted, the search says so whatever is typed, and what a
    // cell asks is no row of it, as if that were all it said.
    let asks = json!({"key": "cell:MIRROR", "asks": "Which room?"});
    node_says(&mut opened, &[asks]);
    opened.type_in("/search");
    opened.returns(Instant::now());
    opened.type_in("which");
    let unlisted = "no cell's lines have come from the node";
    assert_eq!(opened.starting("no cell"), unlisted);
    node_lists(&mut opened, "Mirroring the rooms");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  2 of 6"), "once listed: {titled}");
}

#[test]
fn what_he_said_to_a_cell_is_a_row_of_the_search_as_the_node_says_it() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/search");
    opened.returns(Instant::now());
    node_lists(&mut opened, "Mirroring the rooms");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  5 of 5"), "nothing said yet: {titled}");
    // The search follows the node while it floats: what he says
    // to a cell is a row under it, and counted.
    let changed = json!({"key": "said:t1", "kind": "said", "address": "MIRROR",
        "text": "Rebuild it", "at": "2026-12-08T11:00:00Z"});
    let heard = Told::Node(Heard::Said(json!({"changed": [changed]})));
    opened.window.hear(heard).expect("it hears");
    let titled = opened.starting("Search  ");
    assert!(titled.ends_with("  6 of 6"), "one thing said: {titled}");
    assert_eq!(opened.starting("you said"), "you said  Rebuild it");
}

#[test]
fn what_he_said_is_a_list_a_level_in_and_return_on_one_opens_the_cell_it_went_to() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let says = |opened: &mut Opened, talk: &str, to: &str, text: &str, minute: u8| {
        let changed = json!({"key": format!("said:{talk}"), "kind": "said", "address": to,
            "text": text, "at": format!("2026-12-08T11:{minute:02}:00Z")});
        let heard = Told::Node(Heard::Said(json!({"changed": [changed]})));
        opened.window.hear(heard).expect("it hears");
    };
    says(&mut opened, "t1", "MIRROR", "rebuild it", 0);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-/said");
    let went = Instant::now();
    opened.returns(went);
    let titled = opened.starting("Said  ");
    assert!(titled.ends_with("  1 of 1"), "one thing said: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The list follows the node while it floats: what he says
    // next is its first row, and the choice stays on its own.
    says(&mut opened, "t2", "GONE99", "are you there", 5);
    let titled = opened.starting("Said  ");
    assert!(
        titled.ends_with("  2 of 2"),
        "the newer isn't listed: {titled}"
    );
    let kept = opened.rested_on();
    assert!(
        kept.starts_with("rebuild it  "),
        "the choice left his words: {kept}"
    );
    // A row this narrow gives up the cell's name, which the
    // preview says, as the node now calls it.
    let rows = opened.rows();
    let named = rows
        .iter()
        .any(|row| row.trim_end().ends_with("  The Mirror Builds"));
    assert!(named, "the cell his words went to isn't named: {rows:#?}");
    let titled = rows.iter().any(|row| row.contains("\u{3c0} - The Mirror"));
    assert!(
        !titled,
        "the cell is named by its window's title: {rows:#?}"
    );
    opened.type_in("k");
    let newest = opened.rested_on();
    assert!(
        newest.starts_with("are you there  ") && newest.ends_with("  GONE99"),
        "the newest isn't first, by its address: {newest}"
    );
    // Return on words that went to a cell the node holds no more
    // opens nothing, which the line says.
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.asked(), [""; 0], "a cell that's gone was asked for");
    assert_eq!(under(&opened), "nothing to open: GONE99 is gone");
    // What's typed finds by his words or their cell, and Return
    // on one opens the cell it went to.
    opened.type_in("/mirror");
    let titled = opened.starting("Said  ");
    assert!(titled.ends_with("  1 of 2"), "one answers: {titled}");
    opened.returns(went + Duration::from_secs(4));
    assert_eq!(opened.asked(), ["join MIRROR"]);
}
