//! The scene the signal's cases are read against: a lead, a hub under
//! it, and sessions placed each way one can sit under a lead. The cases
//! themselves are in tests/said.rs, tests/away.rs, tests/copied.rs,
//! tests/queued.rs, tests/ran.rs, tests/held.rs, tests/sent.rs and
//! tests/blind.rs.

use std::collections::BTreeMap;

use super::led::{Session, led};
use super::*;

mod away;
mod blind;
mod copied;
mod held;
mod queued;
mod ran;
mod roles;
mod said;
mod sent;

/// 2026-12-07 05:42:56 UTC.
const NOW: i64 = 1_796_622_176;

/// A lead, a hub under it with three working sessions on one room, and
/// sessions placed each of the other ways.
struct Scene {
    who: Who,
    cells: Vec<Session>,
    leads: BTreeMap<String, String>,
}

fn session(name: &str, standing: &str, machine: &str, networks: &[&str]) -> Session {
    Session {
        name: name.to_owned(),
        standing: standing.to_owned(),
        machine: Some(machine.to_owned()),
        started_by: None,
        networks: networks.iter().map(|net| (*net).to_owned()).collect(),
        leads: Vec::new(),
    }
}

impl Scene {
    fn new() -> Self {
        let mut lead = session("LEAD01", "moving", "main", &[]);
        lead.leads = vec!["orchestration.lead01".to_owned()];
        let mut hub = session("HUBAAA", "moving", "main", &["orchestration.lead01"]);
        hub.leads = vec!["orchestration.hubaaa".to_owned()];
        let mut started = session("START1", "quiet", "room-000002", &[]);
        started.started_by = Some("WORK01".to_owned());
        let cells = vec![
            lead,
            hub,
            session("WORK01", "moving", "room-000001", &["orchestration.hubaaa"]),
            session("WORK02", "moving", "room-000001", &["orchestration.hubaaa"]),
            session("WORK03", "moving", "room-000001", &["orchestration.hubaaa"]),
            session("WORK04", "quiet", "room-000001", &["orchestration.lead01"]),
            session(
                "QUEST1",
                "moving",
                "room-000002",
                &["quest.lead01.hubaaa.quest1"],
            ),
            session(
                "QUEST2",
                "quiet",
                "room-000002",
                &["quest.lead01.hubzzz.quest2"],
            ),
            started,
            session("OUTSID", "moving", "room-000009", &["orchestration.other1"]),
        ];
        let who = Who {
            lead: "LEAD01".to_owned(),
            rooms_owner: "ROOMS1".to_owned(),
            keepers: BTreeMap::from([("bookings".to_owned(), "SHEET1".to_owned())]),
            no_room: vec!["main".to_owned()],
        };
        let leads = led(&cells, &who.lead);
        Self { who, cells, leads }
    }

    fn look(&self, now: i64) -> Look<'_> {
        Look {
            who: &self.who,
            cells: &self.cells,
            leads: &self.leads,
            now,
        }
    }
}

/// The time `ago` seconds before [`NOW`], as a table writes one.
fn at(ago: i64) -> String {
    jiff::Timestamp::from_second(NOW - ago)
        .expect("a time")
        .to_string()
}

/// The addresses a read's lines go to, in the order they were made.
fn told(due: &[Line]) -> Vec<&str> {
    due.iter().map(|line| line.to.as_str()).collect()
}

/// The one line among `due` to `address`.
fn line_to<'a>(due: &'a [Line], address: &str) -> &'a str {
    let mut theirs = due.iter().filter(|line| line.to == address);
    let (Some(one), None) = (theirs.next(), theirs.next()) else {
        panic!("not one line to {address} among {due:?}");
    };
    &one.text
}
