//! Who started a cell, as its page's Started By says and as the list of
//! those a cell started is read (`cell_page.rs`): the node's book of
//! starts and nothing else. First the cell its record's `started_by`
//! names, the book of its machine's node; else who the record's
//! `asked_by` says, that node's own reading of who asked, `"person"`
//! or `{"cell": ADDRESS}` (mycelium/protocol/the-socket.md, "A session's
//! record says `asked_by`"). He is read from the node's word alone:
//! `started_by` names a cell and reads as him in no spelling, and
//! `made_by` and a presence are a session's own writing.
//!
//! A presence once named an orchestrator, and where the node said
//! nothing that claim stood in: for who started a cell, and alone for
//! whom a cell started. The harness writes no such mark now, so a
//! page that read it listed nobody, and a claim was never the node's
//! word. Both are read here from the one record, so the two can't
//! disagree. A cell the node says nothing of is started by nobody
//! said, as one carried is: a start that carries a cell or brings it
//! back books none.
//!
//! An address the node wrote of thirteen letters or more, which this
//! crate's own rule of an address cut off at twelve, named nobody; it
//! is the node's word, so it is said whole, to the node's own most.

use crate::session::Session;

/// The most letters the node lets an address hold (mycelium's
/// `forage.rs`, `ADDRESS_MOST`), past this crate's own twelve, which is
/// what a harness mints and a session may claim.
const NODES_MOST: usize = 32;

/// Who started a cell.
#[derive(Debug, PartialEq, Eq)]
pub enum Starter<'a> {
    /// The cell of this address, as the node wrote it.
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

/// Who started `session`, and whether the node said a word of it that
/// names nobody.
fn read(session: Session<'_>) -> (Starter<'_>, bool) {
    // The cell itself is the address it goes by, and no other it
    // lists: a presence is its session's own writing, so were a
    // listed address its own it could un-say who started it by
    // listing them.
    let own = |by: &str| session.address().eq_ignore_ascii_case(by);
    let other = |by: &&str| nodes(by) && !own(by);
    let book = &session.0["started_by"];
    let booked = book.as_str().or_else(|| book["address"].as_str());
    // The cell itself asking is none, as the node's own record of a
    // cell drops an asker that names it, and sessions of one quest
    // share an address, so one may truly start another. Any other
    // word of the node's the page can name nobody from (an address
    // past the node's own length, a shape or a spelling a later node
    // writes), in its book or in its reading of who asked, names
    // nobody, and is told apart from nothing said: the node's own
    // reader takes such a word as none, but here a cell might be
    // whoever it meant.
    let read = &session.0["asked_by"];
    let he = read.as_str() == Some("person");
    let asking = (read.as_object().filter(|said| said.len() == 1))
        .and_then(|said| said.get("cell")?.as_str());
    let asker = asking.filter(other);
    let unbooked = !book.is_null() && booked.is_none_or(|by| !by.is_empty() && !nodes(by));
    let unasked = !read.is_null() && !he && asker.is_none() && !asking.is_some_and(own);
    match booked.filter(other).or(asker) {
        Some(by) => (Starter::Cell(by), false),
        None if he => (Starter::He, false),
        None => (Starter::Unread, unbooked || unasked),
    }
}

/// Who started `session`.
pub fn of(session: Session<'_>) -> Starter<'_> {
    read(session).0
}

/// Whether the node said a word of who started `session` that nobody
/// can be named from, so any cell might have: what makes a list of
/// those a cell started one that can't be said whole.
pub fn unreadable(session: Session) -> bool {
    read(session).1
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// Tide Tables' record with nothing the node said of who started
    /// it, its presence still naming Keep the Lamp Lit as an
    /// orchestrator as an older harness wrote one, first changed.
    fn tide(change: impl FnOnce(&mut Value)) -> Value {
        let mut tide = crate::contract::realm()["session"]["s-tide01"].clone();
        tide["asked_by"] = Value::Null;
        tide["presence"]["orchestratedBy"] = json!("LAMP01");
        change(&mut tide);
        tide
    }

    /// Who started Tide Tables so changed, as its address or a word for
    /// the rest, and whether the node's word of it names nobody.
    fn started(change: impl FnOnce(&mut Value)) -> (String, bool) {
        let tide = tide(change);
        let by = match of(Session(&tide)) {
            Starter::Cell(by) => by.to_owned(),
            Starter::He => "him".to_owned(),
            Starter::Unread => "nobody".to_owned(),
        };
        (by, unreadable(Session(&tide)))
    }

    #[test]
    fn an_address_of_the_nodes_length_is_said_whole_and_one_past_it_names_nobody() {
        let (thirteen, most) = ("ABCDEFGHIJKLM", "A2".repeat(16));
        let past = format!("{most}Z");
        let named = |by: &str| {
            (
                started(|one| one["started_by"] = json!(by)),
                started(|one| one["started_by"] = json!({ "address": by })),
                started(|one| one["asked_by"] = json!({ "cell": by })),
            )
        };
        let all = |by: &str, unreadable: bool| {
            let one = (by.to_owned(), unreadable);
            (one.clone(), one.clone(), one)
        };
        assert_eq!(
            (named(thirteen), named(&most)),
            (all(thirteen, false), all(&most, false)),
            "an address the node wrote past this crate's twelve letters, to its own \
             thirty-two, is the node's word and is said whole: booked bare, booked in a \
             record, and read asking"
        );
        assert_eq!(
            named(&past),
            all("nobody", true),
            "one past the node's own length names nobody, and is a word of the node's \
             that can't be read"
        );
    }

    #[test]
    fn a_cell_the_node_says_nothing_of_is_started_by_nobody_whatever_its_presence_claims() {
        let claims = |by: &str| started(|one| one["presence"]["orchestratedBy"] = json!(by));
        let nobody = ("nobody".to_owned(), false);
        assert_eq!(
            (started(|_| {}), claims("REEF02"), claims("")),
            (nobody.clone(), nobody.clone(), nobody.clone()),
            "the orchestrator a presence names is its session's own writing and stands in \
             for nothing: where the node says nothing nobody is said, and nothing is \
             unreadable either"
        );
        assert_eq!(
            (
                started(|one| one["started_by"] = json!("REEF02")),
                started(|one| one["asked_by"] = json!({"cell": "KELP01"})),
                started(|one| one["asked_by"] = json!("person")),
                started(|one| one["started_by"] = json!("tide01")),
                started(|one| one["asked_by"] = json!({"cell": "tide01"})),
            ),
            (
                ("REEF02".to_owned(), false),
                ("KELP01".to_owned(), false),
                ("him".to_owned(), false),
                nobody.clone(),
                nobody,
            ),
            "what the node says is said, a cell or him; and the cell itself, booked or \
             read asking, is nothing said"
        );
    }

    #[test]
    fn a_word_of_the_nodes_that_names_nobody_is_told_apart_from_nothing_said() {
        let unreadable = |change: &dyn Fn(&mut Value)| started(change).1;
        assert!(
            unreadable(&|one| one["started_by"] = json!({"cell": "REEF02"}))
                && unreadable(&|one| one["asked_by"] = json!({"cell": 7}))
                && unreadable(&|one| one["asked_by"] = json!("Person")),
            "a starter the book holds in a shape nobody is named from, and an asker of a \
             shape or a spelling a later node writes, are each a word that can't be read"
        );
        assert!(
            !unreadable(&|one| one["started_by"] = json!(""))
                && !unreadable(&|one| {
                    one["started_by"] = json!(7);
                    one["asked_by"] = json!({"cell": "KELP01"});
                })
                && !unreadable(&|one| {
                    one["started_by"] = json!(7);
                    one["asked_by"] = json!("person");
                }),
            "a starter said as empty is none said; and one the book holds unreadably \
             beside a reading of who asked that names a cell or him is read by that"
        );
    }
}

#[cfg(test)]
#[path = "started_by_page_tests.rs"]
mod page_tests;
