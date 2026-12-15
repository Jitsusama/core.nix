//! Who started a cell, as its page's Started By says (`cell_page.rs`):
//! read as the node reads who started a session. First the cell its
//! record's `started_by` names, the book of its machine's node; else who
//! the record's `asked_by` says, that node's own reading of who asked,
//! `"person"` or `{"cell": ADDRESS}` (mycelium/protocol/the-socket.md,
//! "A session's record says `asked_by`"); else the orchestrator its
//! presence names. He is read from the node's word alone: `started_by`
//! names a cell and reads as him in no spelling, and `made_by` and a
//! presence are a session's own writing.
//!
//! Two things the page said wrong are held here. An address the node
//! wrote of thirteen letters or more, which this crate's own rule of an
//! address cut off at twelve, named nobody; it is the node's word, so
//! it is said whole, to the node's own most. And a cell that was
//! carried has no starter in the node's reading of who asked, since a
//! start that carries a cell or brings it back books none: its page fell
//! to the orchestrator its presence claims, which may be whoever
//! carried it and not who started it. Where the node names nobody for
//! a cell its carries name, nobody is said.
//!
//! That holds only while this machine's node keeps the carry, a day,
//! and only of the session that was carried: past the day, on a machine
//! whose node never held the carry, and for a quest that came back in a
//! new session, the page falls to the claimed orchestrator again, which
//! may be the wrong cell. The cure is the node's, whose record of an
//! arrival would keep who the hold it left was asked by.

use serde_json::Value;

use crate::session::Session;

/// The most letters the node lets an address hold (mycelium's
/// `forage.rs`, `ADDRESS_MOST`), past this crate's own twelve, which is
/// what a harness mints and a session may claim.
const NODES_MOST: usize = 32;

/// The states of a carry whose session has left where it was started:
/// on its way, there, and brought back. One ordered or refused hasn't
/// left, and the node still reads who asked for it.
const LEFT: [&str; 3] = ["carrying", "arrived", "back"];

/// The states of a carry that stopped short: stuck, half an hour after
/// it was ordered with its end unseen, and failed at a step. The node
/// says either of a session that never left too (its first reason for
/// stuck is that the session is "still running" where it was ordered;
/// mycelium's `carry/kept.rs`, `judged`), so such a carry counts as
/// left only where its session isn't on the machine it was carried
/// from.
const SHORT: [&str; 2] = ["stuck", "failed"];

/// Who started a cell.
#[derive(Debug, PartialEq, Eq)]
pub enum Starter<'a> {
    /// The cell of this address, as the node or the presence wrote it.
    Cell(&'a str),
    /// Joel, as the node read him asking.
    He,
    /// Nobody that can be said: none named, or a word of the node's
    /// that names nobody.
    Unread,
}

/// Whether the node could mean a cell by `address`: letters and digits
/// alone, thirty-two at most, as it holds its own to.
fn nodes(address: &str) -> bool {
    (1..=NODES_MOST).contains(&address.len())
        && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Whether any of `carries`, the node's, says `session` left where it
/// was started. A carry is of one session, by its id: a quest that came
/// back in a new session is that session's start, and no carry's.
pub fn carried<'a>(mut carries: impl Iterator<Item = &'a Value>, session: Session) -> bool {
    let (id, on) = (session.id(), session.machine());
    !id.is_empty()
        && carries.any(|carry| {
            let stands = |states: &[&str]| states.iter().any(|state| carry["state"] == *state);
            carry["session"] == id && (stands(&LEFT) || stands(&SHORT) && carry["from"] != on)
        })
}

/// Who started `session`, which the node's carries say was `carried` or
/// not.
pub fn of(session: Session<'_>, carried: bool) -> Starter<'_> {
    // The cell itself is the address it goes by, and no other it
    // lists: a presence is its session's own writing, so were a
    // listed address its own it could un-say who started it by
    // listing them.
    let own = |by: &str| session.address().eq_ignore_ascii_case(by);
    let other = |by: &&str| nodes(by) && !own(by);
    let his = |by: &str| {
        ["joel", "person"]
            .iter()
            .any(|he| he.eq_ignore_ascii_case(by))
    };
    let book = &session.0["started_by"];
    let booked = book.as_str().or_else(|| book["address"].as_str());
    // The cell itself asking is none, as the node's own record of a
    // cell drops an asker that names it, and sessions of one quest
    // share an address, so one may truly start another. Any other
    // word of the node's the page can name nobody from (an address
    // past the node's own length, a shape or a spelling a later node
    // writes), in its book or in its reading of who asked, names
    // nobody. The node's own reader takes such a word as none, which
    // costs it nothing; here none would let the session's own claim of
    // an orchestrator stand in for a word of the node's, so each is
    // held apart: the presence is asked only where the node said
    // nothing, or said the cell itself.
    let read = &session.0["asked_by"];
    let he = read.as_str() == Some("person");
    let asking = (read.as_object().filter(|said| said.len() == 1))
        .and_then(|said| said.get("cell")?.as_str());
    let asker = asking.filter(other);
    let unbooked = !book.is_null() && booked.is_none_or(|by| !by.is_empty() && !nodes(by));
    let unasked = !read.is_null() && !he && asker.is_none() && !asking.is_some_and(own);
    // The presence's claim is the session's own writing, which its
    // reading (`led_by`) holds to this crate's rule of an address,
    // twelve letters. It stands in for nothing the node said, nor for
    // the starter of a cell that was carried.
    let claims = !he && !unbooked && !unasked && !carried;
    let leads =
        Some(session.led_by()).filter(|by| claims && !by.is_empty() && !own(by) && !his(by));
    match booked.filter(other).or(asker).or(leads) {
        Some(by) => Starter::Cell(by),
        None if he => Starter::He,
        None => Starter::Unread,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Tide Tables' record, claiming Keep the Lamp Lit as its
    /// orchestrator and with nothing the node said of who started it,
    /// first changed.
    fn tide(change: impl FnOnce(&mut Value)) -> Value {
        let mut tide = crate::contract::realm()["session"]["s-tide01"].clone();
        tide["asked_by"] = Value::Null;
        tide["presence"]["orchestratedBy"] = json!("LAMP01");
        change(&mut tide);
        tide
    }

    /// Who started Tide Tables so changed, carried or not, as its
    /// address or a word for the rest.
    fn started(carried: bool, change: impl FnOnce(&mut Value)) -> String {
        let tide = tide(change);
        match of(Session(&tide), carried) {
            Starter::Cell(by) => by.to_owned(),
            Starter::He => "him".to_owned(),
            Starter::Unread => "nobody".to_owned(),
        }
    }

    #[test]
    fn an_address_of_the_nodes_length_is_said_whole_and_one_past_it_names_nobody() {
        let (thirteen, most) = ("ABCDEFGHIJKLM", "A2".repeat(16));
        let past = format!("{most}Z");
        let named = |by: &str| {
            (
                started(false, |one| one["started_by"] = json!(by)),
                started(false, |one| one["started_by"] = json!({ "address": by })),
                started(false, |one| one["asked_by"] = json!({ "cell": by })),
            )
        };
        let all = |by: &str| (by.to_owned(), by.to_owned(), by.to_owned());
        assert_eq!(
            (named(thirteen), named(&most)),
            (all(thirteen), all(&most)),
            "an address the node wrote past this crate's twelve letters, to its own \
             thirty-two, is the node's word and is said whole: booked bare, booked in a \
             record, and read asking"
        );
        assert_eq!(
            named(&past),
            all("nobody"),
            "one past the node's own length names nobody, and the orchestrator the presence \
             claims doesn't stand in for it"
        );
        let claimed =
            |by: &str| started(false, |one| one["presence"]["orchestratedBy"] = json!(by));
        assert_eq!(
            (claimed("REEF02"), claimed(thirteen), claimed("")),
            (
                "REEF02".to_owned(),
                "nobody".to_owned(),
                "nobody".to_owned()
            ),
            "what a presence claims is the session's own writing, held to twelve letters \
             as every address a session says is; and one that claims none names nobody"
        );
    }

    #[test]
    fn a_carried_cell_the_node_names_no_starter_of_is_started_by_nobody_said() {
        assert_eq!(
            (started(false, |_| {}), started(true, |_| {})),
            ("LAMP01".to_owned(), "nobody".to_owned()),
            "where the node says nothing, a cell that stayed is started by the \
             orchestrator its presence claims, and one that was carried by nobody said: \
             the claim may be whoever carried it"
        );
        assert_eq!(
            (
                started(true, |one| one["started_by"] = json!("REEF02")),
                started(true, |one| one["asked_by"] = json!({"cell": "KELP01"})),
                started(true, |one| one["asked_by"] = json!("person")),
                started(true, |one| one["started_by"] = json!("tide01")),
            ),
            (
                "REEF02".to_owned(),
                "KELP01".to_owned(),
                "him".to_owned(),
                "nobody".to_owned()
            ),
            "what the node does say of a carried cell is still said, a cell or him; and \
             the cell itself booked is nothing said, which falls to no claim either"
        );
    }

    #[test]
    fn a_cell_is_carried_once_a_carry_of_its_session_left_where_it_began() {
        // Tide Tables runs on heron.
        let tide = tide(|_| {});
        let from = |session: &str, state: &str, from: &str| {
            let mut carry = json!({"session": session, "state": state, "to": "tern"});
            carry["from"] = json!(from);
            carry
        };
        let carry = |session: &str, state: &str| from(session, state, "heron");
        let by = |carries: &[Value]| carried(carries.iter(), Session(&tide));
        let left: Vec<bool> = ["carrying", "arrived", "back"]
            .iter()
            .map(|state| by(&[carry("s-tide01", state)]))
            .collect();
        assert_eq!(
            left, [true; 3],
            "on its way, there and brought back: each left its start, wherever it runs now"
        );
        let short = |state: &str| {
            (
                by(&[from("s-tide01", state, "harbour")]),
                by(&[from("s-tide01", state, "heron")]),
            )
        };
        assert_eq!(
            (short("stuck"), short("failed")),
            ((true, false), (true, false)),
            "a carry that stopped short left where its session runs elsewhere than it was \
             carried from, and never left where it is still running there, as the node \
             says of an order nobody took up"
        );
        assert_eq!(
            (
                by(&[carry("s-tide01", "ordered"), carry("s-tide01", "refused")]),
                by(&[carry("s-kelp01", "arrived")]),
                by(&[carry("s-tide01", "a later word")]),
                by(&[carry("s-tide01", "refused"), carry("s-tide01", "back")]),
                by(&[]),
            ),
            (false, false, false, true, false),
            "one only ordered or refused never left; another session's carry is not this \
             one's; a state not known here says nothing; any carry that left counts, \
             whatever others say; and none is none"
        );
    }
}

#[cfg(test)]
#[path = "started_by_page_tests.rs"]
mod page_tests;
