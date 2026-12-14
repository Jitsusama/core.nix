//! A session's record made its cell: what the cell says of it, who
//! started it and who asked for it, and each address it goes by.

use serde::Deserialize as _;
use serde_json::Value;

use super::{asked_whole, begun, subjects};
use crate::networks::{Cell, Is, OutOfReach, Shape, Subjects, Tree, Usage, Window, shares_of};
use crate::swarm::{self, Standing};
use crate::wire::Maker;

/// The cell that started `session`, by its address, and where that was
/// read: the book of its machine's node, as its record says, else the
/// orchestrator its record names, each only where it is an address and
/// none the session goes by, in any case, as no cell starts itself. Only the book's is
/// a node's word; the orchestrator is the session's own. A starter is
/// said by the address it was named by, not followed through what it is
/// called since.
fn started_by(session: &Value) -> Option<(String, &'static str)> {
    let address = |field: &str| {
        session[field]
            .as_str()
            .filter(|said| crate::forage::is_address(said) && !goes_by(session, said))
            .map(str::to_owned)
    };
    address("started_by")
        .map(|by| (by, "book"))
        .or_else(|| address("orchestrated_by").map(|by| (by, "presence")))
}

/// Whether `session` goes by `said`, in any case: its address, or one
/// more its presence names.
fn goes_by(session: &Value, said: &str) -> bool {
    let own = session["address"].as_str();
    let also = session["presence"]["addresses"].as_array();
    own.is_some_and(|own| own.eq_ignore_ascii_case(said))
        || also.is_some_and(|all| {
            all.iter()
                .filter_map(Value::as_str)
                .any(|one| one.eq_ignore_ascii_case(said))
        })
}

/// Who asked for `session`'s cell, as its record names them: a cell by
/// an address none the session goes by, as no cell asks for itself, or
/// the person. A cell's address is said upper-cased, as a tie says
/// one and as every harness writes one; a cell's own name and its
/// `started_by` are said as written, so a reader compares the three
/// without regard to case. It is not followed through what else that
/// cell is called, which only that cell's session says. What the
/// record says that reads as no maker is none, so a later build's
/// shape costs the cell this word alone. It is read
/// out of a value already made, which keeps the last of a key said
/// twice: the record is a node's own writing, from a session it read
/// key by key, and a node writes no key twice.
fn made_by(session: &Value) -> Option<Box<Maker>> {
    said_as_a_maker(session, "made_by")
}

/// Who the node that counted `session`'s start found asking it, as
/// its record names them, read and said as [`made_by`] is: a cell by
/// an address none the session goes by, upper-cased, or the person.
/// It is that node's reading, where a maker is the asker's own word,
/// so a cell says it beside its maker and never in its place.
fn asked_by(session: &Value) -> Option<Box<Maker>> {
    said_as_a_maker(session, "asked_by")
}

/// What `session`'s record says under `word` in a maker's shape, as
/// [`made_by`] tells.
fn said_as_a_maker(session: &Value, word: &str) -> Option<Box<Maker>> {
    let maker = Maker::or_none(&session[word]).ok().flatten()?;
    match maker {
        Maker::Cell(address) if goes_by(session, &address) => None,
        Maker::Cell(address) => Some(Box::new(Maker::Cell(address.to_ascii_uppercase()))),
        Maker::Person => Some(Box::new(Maker::Person)),
    }
}

/// A session record as a cell, or none for one that has ended. One
/// whose machine no link reaches is a cell still, standing out of
/// reach whether it ran or had parked, since no wake reaches it and
/// nothing says how it stands there.
pub(super) fn session_cell(session: &Value) -> Option<Cell> {
    let out_of_reach = OutOfReach::of_session(session);
    let standing = if out_of_reach.is_some() {
        Standing::Unreachable
    } else {
        Standing::of_cell(session)?
    };
    let text = |field: &str| session[field].as_str().map(str::to_owned);
    // A tree saying no repository, or neither branch nor commit, is passed
    // over, as nothing could name the network it shares.
    let mut trees: Vec<Tree> = session["presence"]["trees"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tree| Tree::deserialize(tree).ok())
        .filter(|tree| tree.network().is_some())
        .collect();
    // Held for each of ten thousand cells, so no room is kept spare.
    trees.shrink_to_fit();
    // The networks of the trees it shares are added once they are known,
    // since most trees are one cell's own and naming each costs room.
    let networks = session["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        // A tree's network is made only of the trees its cells hold, and a
        // folder's of the folders they share, so a group named as either
        // is passed over: a tree's by its shape, and a folder's as one
        // holding a colon, which a folder's key does and no mesh group
        // can (`group::check`).
        .filter(|group| {
            !group.contains(':')
                && Shape::of_group(group).is_some_and(|shape| !matches!(shape, Shape::Tree))
        })
        .map(str::to_owned)
        .collect();
    let title = swarm::title(session).to_owned();
    let started_by = started_by(session);
    // What its record says its holder counts, where that is a number a
    // holder could count: anything else is not known.
    let joined = (session["joined"].as_u64()).and_then(|joined| u32::try_from(joined).ok());
    Some(Cell {
        kind: "cell",
        name: text("address")?,
        is: Is::Session,
        id: text("id"),
        also: also(session),
        window: Window::of(session, &title),
        title: Some(title),
        quested: session["presence"]["questInfo"]["title"].is_string(),
        standing: Some(standing.counted()),
        doing: standing.doing(session).map(Box::from),
        asks: session["wants"]["said"].as_str().map(str::to_owned),
        asked: session["wants"]["asked"].as_str().and_then(asked_whole),
        repo: session["presence"]["repo"].as_str().map(Box::from),
        subjects: Subjects::kept(subjects(&session["presence"]["subjects"])),
        usage: Usage::of(session),
        leads: Vec::new(),
        machine: text("machine"),
        // A record cut for a lane reading another's says when it began
        // in place of its id (`node::worker::cells`); a record with an
        // id says its start by it alone, as `since` on a whole record
        // moves with every change of state.
        since: match session["id"].as_str() {
            Some(id) => begun(id),
            None => text("since"),
        },
        quest: text("quest"),
        doubles: None,
        started_by_from: started_by.as_ref().map(|(_, from)| *from),
        started_by: started_by.map(|(by, _)| by),
        made_by: made_by(session),
        asked_by: asked_by(session),
        joined,
        unjoined_since: (session["unjoined_since"].as_str())
            .filter(|_| joined == Some(0))
            .map(Box::from),
        plan: session
            .get("doing")
            .filter(|doing| doing.is_object())
            .cloned(),
        mission: crate::mesh::mission::kept(&session["mission"]),
        cwd: session["presence"]["cwd"].as_str().map(Box::from),
        state: None,
        busy: None,
        runs: None,
        out_of_reach,
        counts: None,
        wanted: None,
        builds: None,
        trees,
        shares: shares_of(&session["presence"]),
        networks,
        woven: None,
    })
}

/// Each address `session`'s presence says it goes by beside its own
/// and the end of its id, which a cell is found by without them: of
/// those its presence is judged by ([`crate::forage::judged_by`]), so
/// a cell is found by no address a worker may take, and a presence
/// can't make its cell weigh on its reader. A session says first the
/// address it is named by, its newest, then its older ones in the
/// order it took them up and the end of its id last, so of more than
/// are kept the oldest are let go. In the owner's realm on 11
/// December 2026 one session of 129 said more, 106.
fn also(session: &Value) -> Box<[Box<str>]> {
    let own = session["address"].as_str();
    let id = session["id"].as_str().unwrap_or_default();
    let ends = crate::record::own_address(id);
    crate::forage::judged_by(id, &session["presence"]["addresses"])
        .into_iter()
        .filter(|other| Some(other.as_str()) != own && !ends.eq_ignore_ascii_case(other))
        .map(String::into_boxed_str)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::networks::Mycelium;
    use crate::networks::kept::{RECORD, pruned};
    use crate::swarm::{Look, Shapes};

    /// A mark a store lays on a presence whose machine no link reaches,
    /// in milliseconds since the epoch, and the time it says.
    const MARKED: i64 = 1_796_749_260_000;
    const SAID: &str = "2026-12-08T17:01:00Z";

    /// A session's record as a node lists one of tern's: addressed
    /// `address`, its id the `n`th of its day, in `state`, its presence
    /// saying `presence`, read as the command reads a node, only the
    /// fields it asks for.
    fn on_tern(address: &str, n: u8, state: &str, presence: &Value) -> Value {
        let record = json!({
            "key": format!("session:{address}"),
            "id": format!("01a1d045-d5{:02x}-7000-8000-000000000000", 0x80 + n),
            "address": address,
            "state": state,
            "machine": "tern",
            "groups": ["repo.skiff"],
            "quest": "QEST-20261112-HARBOR",
            "presence": presence,
        });
        pruned(&record, &RECORD)
    }

    /// What `record`'s cell says, as its line does; null where it makes
    /// none.
    fn said(record: &Value) -> Value {
        session_cell(record).map_or(Value::Null, |cell| {
            serde_json::to_value(cell).expect("a cell is said")
        })
    }

    /// The mycelium `sessions` make with tern, the one machine.
    fn with_tern(sessions: &[Value]) -> Mycelium {
        let machines = [json!({"name": "tern", "state": "ready"})];
        Mycelium::of("work", &[], sessions, &machines)
    }

    /// The cells of `mycelium` as a list drawn 80 columns wide, without
    /// colour.
    fn drawn(mycelium: &Mycelium) -> String {
        let look = Look {
            width: 80,
            colour: false,
            now: jiff::Timestamp::UNIX_EPOCH.to_zoned(jiff::tz::TimeZone::UTC),
            shapes: Shapes::default(),
        };
        crate::networks::cells(mycelium, &look, true, &[])
    }

    // A presence stays a day once its session ended, so its peers hear
    // of the end. A machine going out of reach in that day changes
    // nothing of it: the session ran, and is over.
    #[test]
    fn a_session_that_ended_is_no_cell_though_its_machine_is_out_of_reach() {
        let presence = json!({"ended": SAID, "unreachableSince": MARKED});
        let ended = on_tern("GONE01", 1, "unreachable", &presence);
        assert_eq!(
            said(&ended),
            Value::Null,
            "a session whose presence says it ended makes no cell"
        );
    }

    #[test]
    fn a_session_in_reach_says_neither_since_when_nor_that_it_parked() {
        let busy = said(&on_tern("BUSY01", 1, "busy", &json!({})));
        let parked = said(&on_tern("NAPS01", 2, "ended", &json!({"state": "parked"})));
        for (cell, stands) in [(&busy, "moving"), (&parked, "dormant")] {
            assert_eq!(cell["standing"], json!(stands), "it stands as it runs");
            assert_eq!(
                cell.get("unreachable_since"),
                None,
                "one in reach says no time it went out of reach: {cell}"
            );
            assert_eq!(
                cell.get("parked"),
                None,
                "and says it parked by how it stands alone: {cell}"
            );
        }
    }

    // Whether a session out of reach still runs is not known, and a
    // double is flagged of sessions that live.
    #[test]
    fn a_session_out_of_reach_doubles_no_other_on_its_quest() {
        let mark = json!({"unreachableSince": MARKED});
        let sessions = [
            on_tern("FAR001", 1, "unreachable", &mark),
            on_tern("BUSY01", 2, "busy", &json!({})),
        ];
        let mycelium = with_tern(&sessions);
        let doubles = mycelium.cell("BUSY01").map(|busy| busy.doubles.is_some());
        assert_eq!(
            doubles,
            Some(false),
            "the one in reach is a cell, and is told of no double"
        );
    }

    // A machine no link reaches says nothing of its sessions, and one
    // that fell out of the cells was one its person could no longer
    // find. So its cell is kept and says what is known: that it is out
    // of reach, and since when.
    #[test]
    fn a_session_out_of_reach_is_a_cell_that_says_so_and_since_when() {
        let mark = json!({"unreachableSince": MARKED});
        let cell = said(&on_tern("FAR001", 1, "unreachable", &mark));
        assert_eq!(
            (&cell["name"], &cell["machine"], &cell["standing"]),
            (&json!("FAR001"), &json!("tern"), &json!("unreachable")),
            "its cell is kept under its name and machine, standing out of reach"
        );
        assert_eq!(
            cell["unreachable_since"],
            json!(SAID),
            "and says since when, the store's mark as a time"
        );
        assert_eq!(
            (cell.get("parked"), cell.get("doing")),
            (None, None),
            "one that hadn't parked says nothing of parking, nor of what it does: {cell}"
        );
    }

    #[test]
    fn a_parked_session_out_of_reach_stands_out_of_reach_and_says_it_parked() {
        let presence = json!({"state": "parked", "unreachableSince": MARKED});
        let cell = said(&on_tern("NAPS01", 1, "unreachable", &presence));
        assert_eq!(
            cell["standing"],
            json!("unreachable"),
            "out of reach is said before parked, since no wake reaches it"
        );
        assert_eq!(
            (&cell["parked"], &cell["unreachable_since"]),
            (&json!(true), &json!(SAID)),
            "and its cell still says it parked, and since when it is out of reach"
        );
    }

    // A list drawn of the cells is where a person looks for a session,
    // so one out of reach stays on it, on a line that says so.
    #[test]
    fn a_drawn_list_keeps_a_session_out_of_reach_on_a_line_that_says_so() {
        let mark = json!({"unreachableSince": MARKED});
        let drawn = drawn(&with_tern(&[on_tern("FAR001", 1, "unreachable", &mark)]));
        let line = drawn.lines().find(|line| line.contains("FAR001"));
        assert_eq!(
            line.map(|line| line.contains("out of reach")),
            Some(true),
            "its line is drawn and says it is out of reach: {drawn}"
        );
    }

    // A record from a node that lays no mark in what it hands on, or a
    // mark that is no number, still says its machine is out of reach.
    #[test]
    fn a_session_out_of_reach_whose_record_bears_no_mark_says_no_time() {
        for presence in [json!({}), json!({"unreachableSince": "lately"})] {
            let cell = said(&on_tern("FAR001", 1, "unreachable", &presence));
            assert_eq!(
                cell["standing"],
                json!("unreachable"),
                "it stands out of reach by its record's state: {presence}"
            );
            assert_eq!(
                cell.get("unreachable_since"),
                None,
                "and says no time where its presence gives none to read: {presence}"
            );
        }
    }

    #[test]
    fn a_network_counts_its_cells_out_of_reach_and_a_machine_its_own() {
        let mark = json!({"unreachableSince": MARKED});
        let busy = on_tern("BUSY01", 2, "busy", &json!({}));
        let sessions = [on_tern("FAR001", 1, "unreachable", &mark), busy.clone()];
        let counts = |mycelium: &Mycelium, word: &str| {
            let machines = mycelium.networks.iter().find(|one| one.name == "machines");
            machines.and_then(|machines| machines.counts.get(word).copied())
        };
        let mycelium = with_tern(&sessions);
        assert_eq!(
            (
                counts(&mycelium, "unreachable"),
                counts(&mycelium, "moving")
            ),
            (Some(1), Some(1)),
            "a network counts its cells out of reach beside those that run"
        );
        let tern = mycelium.cell("tern").map(serde_json::to_value);
        let tern = tern.and_then(Result::ok).unwrap_or_default();
        assert_eq!(
            (&tern["runs"], &tern["unreachable"]),
            (&json!(1), &json!(1)),
            "a machine counts the sessions it runs apart from those out of reach: {tern}"
        );
        assert_eq!(
            counts(&with_tern(&[busy]), "unreachable"),
            Some(0),
            "and a network with none out of reach says so"
        );
    }

    /// What a session that asks its person says it wants.
    fn asking() -> Value {
        json!({"kind": "question", "said": "Which tide?"})
    }

    // A parked session's record still says what it asked, and its cell
    // says it too, standing dormant all the same.
    #[test]
    fn a_parked_session_that_asks_its_person_stands_dormant_and_says_what_it_asks() {
        let mut parked = on_tern("NAPS01", 1, "ended", &json!({"state": "parked"}));
        parked["wants"] = asking();
        let cell = said(&parked);
        assert_eq!(
            (&cell["standing"], &cell["asks"]),
            (&json!("dormant"), &json!("Which tide?")),
            "one that parked stands dormant, and its cell says what it asks: {cell}"
        );
    }

    #[test]
    fn a_paused_session_that_asks_its_person_stands_needing_them() {
        let mut asks = on_tern("ASKS01", 1, "idle", &json!({"state": "paused"}));
        asks["wants"] = asking();
        let cell = said(&asks);
        assert_eq!(
            cell["standing"],
            json!("needs-you"),
            "what its person is asked is said before its pause: {cell}"
        );
    }

    #[test]
    fn a_paused_session_out_of_reach_stands_out_of_reach() {
        let presence = json!({"state": "paused", "unreachableSince": MARKED});
        let cell = said(&on_tern("FAR001", 1, "unreachable", &presence));
        assert_eq!(
            cell["standing"],
            json!("unreachable"),
            "out of reach is said before paused, since no resume reaches it: {cell}"
        );
    }

    // A paused session waits on its person's resume, so its network is
    // read before one whose sessions only run. A repository is a
    // network once two cells share it.
    #[test]
    fn a_network_whose_worst_is_paused_is_listed_before_one_whose_worst_moves() {
        let in_heron = |address: &str, n: u8| {
            let mut busy = on_tern(address, n, "busy", &json!({}));
            busy["groups"] = json!(["repo.heron"]);
            busy
        };
        let held = on_tern("HELD01", 3, "idle", &json!({"paused": true}));
        let calm = on_tern("CALM01", 4, "idle", &json!({}));
        let mycelium = with_tern(&[in_heron("BUSY01", 1), in_heron("BUSY02", 2), held, calm]);
        let place = |name: &str| mycelium.networks.iter().position(|each| each.name == name);
        let skiff = place("repo.skiff");
        let heron = place("repo.heron");
        assert_eq!(
            skiff.zip(heron).map(|(skiff, heron)| skiff < heron),
            Some(true),
            "repo.skiff, holding the paused one, is listed before repo.heron: {skiff:?} {heron:?}"
        );
    }

    // One that parked gave its memory back, paused or not, and a double
    // is flagged of sessions that live.
    #[test]
    fn a_paused_session_that_parked_doubles_no_other_on_its_quest() {
        let sessions = [
            on_tern(
                "NAPS01",
                1,
                "ended",
                &json!({"state": "parked", "paused": true}),
            ),
            on_tern("BUSY01", 2, "busy", &json!({})),
        ];
        let mycelium = with_tern(&sessions);
        let doubles = mycelium.cell("BUSY01").map(|busy| busy.doubles.is_some());
        assert_eq!(
            doubles,
            Some(false),
            "the one that runs is a cell, and is told of no double"
        );
    }

    /// What a paused session says it was at.
    const STEP: &str = "Mending the nets";

    // A pause is its person's doing, or a cell's for them, and a resume
    // ends it: its cell says so in a word of its own, by either word a
    // presence says a pause with, and still says what it was at.
    #[test]
    fn a_paused_session_stands_paused_and_says_what_it_was_doing() {
        for presence in [json!({"state": "paused"}), json!({"paused": true})] {
            let mut held = on_tern("HELD01", 1, "idle", &presence);
            held["step"] = json!(STEP);
            let cell = said(&held);
            assert_eq!(
                (&cell["standing"], &cell["doing"]),
                (&json!("paused"), &json!(STEP)),
                "it stands paused, and says what it was at: {cell}"
            );
            assert_eq!(
                (cell.get("paused_by"), cell.get("parked")),
                (None, None),
                "one its person paused, up still, names no cell and no park: {cell}"
            );
        }
    }

    // Woken, one that parked while paused is paused still, so its cell
    // stands paused rather than dormant, and says it parked so a reader
    // knows a resume has to wake it first.
    #[test]
    fn a_paused_session_that_parked_stands_paused_and_says_it_parked() {
        let presence = json!({"state": "parked", "paused": true});
        let mut naps = on_tern("NAPS01", 1, "ended", &presence);
        naps["step"] = json!(STEP);
        let cell = said(&naps);
        assert_eq!(
            (&cell["standing"], &cell["parked"], &cell["doing"]),
            (&json!("paused"), &json!(true), &json!(STEP)),
            "it stands paused, says it parked, and what it was at: {cell}"
        );
    }

    #[test]
    fn a_session_a_cell_paused_says_which_cell() {
        let by_a_cell = json!({"state": "paused", "pausedBy": "kelp01"});
        let cell = said(&on_tern("HELD01", 1, "idle", &by_a_cell));
        assert_eq!(
            cell["paused_by"],
            json!("KELP01"),
            "the cell that paused it, by its address in upper case: {cell}"
        );
        let by_words = json!({"state": "paused", "pausedBy": "the tide went out"});
        let cell = said(&on_tern("HELD01", 1, "idle", &by_words));
        assert_eq!(
            (&cell["standing"], cell.get("paused_by")),
            (&json!("paused"), None),
            "what is no address names no cell, and it stands paused still: {cell}"
        );
    }

    // A paused session that asks its person stands by what it asks,
    // and a resume is still what ends its pause: so a cell says it is
    // paused in a key of its own, whatever it stands as.
    #[test]
    fn a_paused_cell_says_it_is_paused_whatever_it_stands_as() {
        let by_a_cell = json!({"state": "paused", "pausedBy": "kelp01"});
        let mut asks = on_tern("ASKS01", 1, "idle", &by_a_cell);
        asks["wants"] = json!({"kind": "question", "since": SAID, "said": "which?"});
        let held = on_tern("HELD01", 2, "idle", &json!({"state": "paused"}));
        let runs = on_tern("RUNS01", 3, "busy", &json!({}));
        let cells = [asks, held, runs].map(|record| said(&record));
        let stood: Vec<&Value> = cells.iter().map(|cell| &cell["standing"]).collect();
        let paused: Vec<&Value> = cells.iter().map(|cell| &cell["paused"]).collect();
        assert_eq!(
            stood,
            [&json!("needs-you"), &json!("paused"), &json!("moving")],
            "the one that asks stands by its ask, the next paused, the last moving"
        );
        assert_eq!(
            paused,
            [&json!(true), &json!(true), &Value::Null],
            "each paused one says so, however it stands, and the one that runs says nothing"
        );
        assert_eq!(
            cells[0]["paused_by"],
            json!("KELP01"),
            "the one that asks names the cell that paused it too: {}",
            cells[0]
        );
    }

    #[test]
    fn a_network_counts_its_paused_cells() {
        let held = on_tern("HELD01", 1, "idle", &json!({"state": "paused"}));
        let busy = on_tern("BUSY01", 2, "busy", &json!({}));
        let paused = |sessions: &[Value]| {
            let mycelium = with_tern(sessions);
            let machines = mycelium.networks.iter().find(|one| one.name == "machines");
            machines.and_then(|machines| machines.counts.get("paused").copied())
        };
        assert_eq!(
            (paused(&[held, busy.clone()]), paused(&[busy])),
            (Some(1), Some(0)),
            "a network counts its paused cells, and one with none says so"
        );
    }

    #[test]
    fn a_drawn_list_says_a_paused_session_is_paused() {
        let held = on_tern("HELD01", 1, "idle", &json!({"state": "paused"}));
        let drawn = drawn(&with_tern(&[held]));
        let line = drawn.lines().find(|line| line.contains("HELD01"));
        assert_eq!(
            line.map(|line| line.contains("paused")),
            Some(true),
            "its line is drawn and says it is paused: {drawn}"
        );
    }

    // A list of cells is asked for by the words they stand by, so the
    // paused ones are listed by theirs.
    #[test]
    fn a_list_of_cells_is_asked_for_by_the_word_paused() {
        let held = on_tern("HELD01", 1, "idle", &json!({"state": "paused"}));
        let mycelium = with_tern(&[held]);
        let paused = ["paused".to_owned()];
        let listed = mycelium.cell("HELD01").map(|cell| cell.stands_as(&paused));
        assert_eq!(
            (crate::networks::STANDINGS.contains(&"paused"), listed),
            (true, Some(true)),
            "`paused` is a word a list is asked by, and it lists the paused one"
        );
    }
}
