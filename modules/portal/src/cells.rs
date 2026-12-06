//! The node's cells as the portal reads them: which one a name means, how
//! each stands, how many need Joel, and the words that join one. All of
//! it is read from the records a watch of the node's `cell` kind holds
//! and one session's record, so the portal keeps no list of its own.

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::failure::shell_word;
use terminal_kit::{Exit, Failure};

/// How a cell stands, in the node's own words (mycelium's PROTOCOL.md,
/// the `cell` kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    NeedsYou,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    /// The node says no standing, or one the portal doesn't know.
    Unsaid,
}

impl Standing {
    pub fn of(said: Option<&str>) -> Self {
        match said {
            Some("needs-you") => Self::NeedsYou,
            Some("stuck") => Self::Stuck,
            Some("moving") => Self::Moving,
            Some("quiet") => Self::Quiet,
            Some("dormant") => Self::Dormant,
            _ => Self::Unsaid,
        }
    }

    /// The word the line says it in; none where the node said none.
    pub fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unsaid => "",
        }
    }
}

/// One session's cell, as the node says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Its address, which names it on the mesh.
    pub address: String,
    /// What it works on, as its window's title names it.
    pub name: String,
    /// Its session's id, which keys its record.
    pub session: String,
    pub standing: Standing,
}

/// A window's title as the name of what it works on: the words between
/// "π - " and the last " - ", which its folder follows, as the agents'
/// rows read it (modules/agents, session.rs `labelled`).
fn named(title: &str) -> &str {
    let rest = title.strip_prefix("\u{3c0} - ").unwrap_or(title);
    rest.rfind(" - ").map_or(rest, |last| &rest[..last]).trim()
}

fn text<'a>(record: &'a Value, field: &str) -> &'a str {
    record
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// A record as a session's cell; none for a machine's or a receptor's.
fn cell(record: &Value) -> Option<Cell> {
    (text(record, "type") == "session").then(|| Cell {
        address: text(record, "name").to_owned(),
        name: named(text(record, "title")).to_owned(),
        session: text(record, "id").to_owned(),
        standing: Standing::of(record.get("standing").and_then(Value::as_str)),
    })
}

/// The cell an address names, as the node now says it.
pub fn at(held: &Held, address: &str) -> Option<Cell> {
    held.get(&format!("cell:{address}")).and_then(cell)
}

/// How many cells need Joel, and how many are stuck, anywhere.
pub fn wanting(held: &Held) -> (usize, usize) {
    let standing = |wanted: &str| {
        held.records()
            .filter(|(_, record)| text(record, "standing") == wanted)
            .count()
    };
    (standing("needs-you"), standing("stuck"))
}

/// The most cells a failure names, so one that matches hundreds still
/// reads at a glance.
const NAMED: usize = 6;

/// The one session's cell `asked` means: the cell of that address,
/// whatever its case, else the one cell whose name holds every word
/// asked, whatever their case.
///
/// # Errors
///
/// Not found, 66, where no cell answers; asked wrongly, 64, where
/// several do, naming the first few.
pub fn found(held: &Held, asked: &str) -> Result<Cell, Failure> {
    let cells: Vec<Cell> = held
        .records()
        .filter_map(|(_, record)| cell(record))
        .collect();
    if let Some(cell) = cells
        .iter()
        .find(|cell| cell.address.eq_ignore_ascii_case(asked))
    {
        return Ok(cell.clone());
    }
    let words: Vec<String> = asked.split_whitespace().map(str::to_lowercase).collect();
    let mut matches = cells.into_iter().filter(|cell| {
        let name = cell.name.to_lowercase();
        !words.is_empty() && words.iter().all(|word| name.contains(word))
    });
    let Some(first) = matches.next() else {
        return Err(
            Failure::new(Exit::NotFound, format!("no cell answers to {asked}"))
                .because("no address is that, and no cell's name holds those words")
                .try_this("mycelium cells"),
        );
    };
    let others: Vec<Cell> = matches.collect();
    if others.is_empty() {
        return Ok(first);
    }
    let count = others.len() + 1;
    let mut names: Vec<String> = std::iter::once(&first)
        .chain(&others)
        .take(NAMED)
        .map(|cell| format!("{} ({})", cell.address, cell.name))
        .collect();
    if count > NAMED {
        names.push(format!("and {} more", count - NAMED));
    }
    Err(
        Failure::new(Exit::Usage, format!("{count} cells answer to {asked}"))
            .because(names.join(", "))
            .try_this(format!("portal {}", shell_word(&first.address))),
    )
}

/// The program whose words the node gives to join a session by.
const JOINER: &str = "mycelium";

/// The words that join a session, read from its record as the node holds
/// it: the node's own `attach` words for a held session and for any on
/// another machine, and for one a pi host holds on this machine the join
/// by its host and conversation, since there `attach` is words the
/// session wrote about itself and nothing to run (VTE40Q, 2026-12-05).
///
/// Words from a record are run only on a sign the node gives: a hold's
/// name, or `here` said false. A record that says neither is read as a
/// session here that nothing holds, as the other readers of `here` read
/// one, and words that don't open with the node's own program are never
/// run, so a session can't have its own words run by what it leaves out.
///
/// # Errors
///
/// Not found, 66, for a session with nothing to join: one that ended,
/// or one no holder and no host keeps.
pub fn joining(session: &Value, realm: Option<&str>, cell: &Cell) -> Result<Vec<String>, Failure> {
    let here = session.get("here").and_then(Value::as_bool) != Some(false);
    let held = !text(session, "held").is_empty();
    let attach: Vec<String> = session
        .get("attach")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|word| word.as_str().map(str::to_owned))
        .collect();
    let node_s = attach.first().is_some_and(|program| program == JOINER);
    if node_s && (held || !here) {
        return Ok(attach);
    }
    let (host, conversation) = (text(session, "host"), text(session, "conversation"));
    if here && !host.is_empty() && !conversation.is_empty() {
        let mut words = vec!["mycelium".to_owned()];
        if let Some(realm) = realm {
            words.extend(["--realm".to_owned(), realm.to_owned()]);
        }
        words.extend(["attach", "--host", host, "--session", conversation].map(str::to_owned));
        return Ok(words);
    }
    let why = if text(session, "state") == "ended" {
        "its session has ended"
    } else {
        "no holder and no pi host keeps its session, so nothing joins it"
    };
    Err(Failure::new(
        Exit::NotFound,
        format!("{} has nothing to join", cell.address),
    )
    .because(why)
    .try_this("mycelium sessions"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The cells a node holds, as its watch's first answer gives them.
    fn held(cells: &Value) -> Held {
        let mut watched = Held::default();
        watched.took(&json!({ "records": cells }));
        watched
    }

    fn session(name: &str, title: &str, standing: &str) -> Value {
        json!({
            "key": format!("cell:{name}"), "kind": "cell", "type": "session", "name": name,
            "title": title, "id": format!("id-{name}"), "standing": standing,
        })
    }

    fn some() -> Held {
        held(&json!([
            session("GATE01", "π - Gate on a Room - core.nix", "moving"),
            session("MIRROR", "π - The Mirror Builds - world", "needs-you"),
            session("ROOMS1", "π - Rooms Link to Rooms - mycelium", "stuck"),
            session("ROOMS2", "π - Keys for Rooms - mycelium", "needs-you"),
            {"key": "cell:lighthouse", "kind": "cell", "type": "machine", "name": "lighthouse"},
        ]))
    }

    #[test]
    fn an_address_names_its_cell_whatever_its_case() {
        let cell = found(&some(), "gate01").expect("its address names it");
        assert_eq!(cell.address, "GATE01");
        assert_eq!(cell.name, "Gate on a Room");
        assert_eq!(cell.session, "id-GATE01");
        assert_eq!(cell.standing, Standing::Moving);
    }

    #[test]
    fn words_of_its_name_find_the_one_cell_holding_them_all() {
        let cell = found(&some(), "mirror BUILDS").expect("one cell holds both words");
        assert_eq!(cell.address, "MIRROR");
    }

    #[test]
    fn words_several_cells_hold_are_refused_naming_them() {
        let failure = found(&some(), "rooms").expect_err("two cells hold the word");
        assert_eq!(failure.code(), Exit::Usage.code());
        let said = failure.json(false).to_string();
        assert!(
            said.contains("2 cells answer to rooms")
                && said.contains("ROOMS1 (Rooms Link to Rooms), ROOMS2 (Keys for Rooms)")
                && said.contains("portal ROOMS1"),
            "the failure doesn't name what matched: {said}"
        );
    }

    #[test]
    fn a_name_no_cell_answers_to_is_not_found() {
        let failure = found(&some(), "harbour").expect_err("no cell is named so");
        assert_eq!(failure.code(), Exit::NotFound.code());
    }

    #[test]
    fn a_machine_is_never_the_cell_a_name_means() {
        let failure = found(&some(), "lighthouse").expect_err("a machine holds no session");
        assert_eq!(failure.code(), Exit::NotFound.code());
    }

    #[test]
    fn the_cells_that_need_joel_and_the_stuck_are_counted_apart() {
        assert_eq!(wanting(&some()), (2, 1));
    }

    #[test]
    fn a_title_with_a_dash_in_its_name_keeps_it() {
        assert_eq!(
            named("π - Mend Sails - Port Side - harbour"),
            "Mend Sails - Port Side"
        );
        assert_eq!(named("a plain title"), "a plain title");
    }

    fn gate() -> Cell {
        found(&some(), "GATE01").expect("it's there")
    }

    #[test]
    fn a_held_session_is_joined_by_the_node_s_own_words() {
        let record = json!({"held": "fc4a5671", "here": true,
            "attach": ["mycelium", "--realm", "work", "attach", "fc4a5671"]});
        assert_eq!(
            joining(&record, Some("work"), &gate()).expect("it's held"),
            ["mycelium", "--realm", "work", "attach", "fc4a5671"]
        );
    }

    #[test]
    fn a_session_on_another_machine_is_joined_by_the_node_s_own_words() {
        let record = json!({"here": false, "host": "work-attended", "conversation": "c1",
            "attach": ["mycelium", "attach", "--on", "kestrel", "c1", "--", "ssh", "kestrel"]});
        assert_eq!(
            joining(&record, Some("work"), &gate()).expect("the node says how")[3],
            "kestrel"
        );
    }

    #[test]
    fn a_session_a_pi_host_holds_here_is_joined_by_its_host_and_conversation() {
        let record = json!({"here": true, "host": "work-attended", "conversation": "c1",
            "attach": ["whatever", "the", "session", "wrote"]});
        assert_eq!(
            joining(&record, Some("work"), &gate()).expect("its host holds it"),
            [
                "mycelium",
                "--realm",
                "work",
                "attach",
                "--host",
                "work-attended",
                "--session",
                "c1"
            ]
        );
        assert_eq!(
            joining(&record, None, &gate()).expect("its host holds it")[1],
            "attach",
            "a realm nobody named was said"
        );
    }

    #[test]
    fn words_a_record_gives_are_run_only_on_the_node_s_own_sign() {
        let written = ["mycelium", "attach", "anything"];
        for unsigned in [
            json!({"attach": written}),
            json!({"attach": written, "here": null, "held": ""}),
            json!({"attach": written, "here": "no", "held": false}),
            json!({"attach": written, "held": 0}),
        ] {
            let failure = joining(&unsigned, None, &gate())
                .expect_err("words were run on no sign that the node wrote them");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{unsigned}");
        }
    }

    #[test]
    fn words_that_aren_t_the_node_s_own_program_are_never_run() {
        for record in [
            json!({"here": false, "attach": ["sh", "-c", "anything"]}),
            json!({"held": "fc4a5671", "here": true, "attach": ["sh", "-c", "anything"]}),
        ] {
            let failure =
                joining(&record, None, &gate()).expect_err("another program's words were run");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
        }
    }

    #[test]
    fn an_address_from_outside_is_quoted_on_the_line_to_try() {
        let both = held(&json!([
            session("A;reboot", "π - Twin Cells - harbour", "quiet"),
            session("TWIN02", "π - Twin Cells Again - harbour", "quiet"),
        ]));
        let failure = found(&both, "twin").expect_err("two cells hold the word");
        let said = failure.json(false).to_string();
        assert!(
            said.contains("portal 'A;reboot'"),
            "the line to try would run more than it says: {said}"
        );
    }

    #[test]
    fn a_session_nothing_holds_has_nothing_to_join() {
        let failure =
            joining(&json!({"here": true, "state": "ended"}), None, &gate()).expect_err("it ended");
        assert_eq!(failure.code(), Exit::NotFound.code());
        let said = failure.json(false).to_string();
        assert!(
            said.contains("has ended"),
            "it doesn't say the cell ended: {said}"
        );
    }
}
