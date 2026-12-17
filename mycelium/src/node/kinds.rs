//! The kinds of record the node holds itself in the daemon interface,
//! named once, in the order `hello` and the node's own reading of
//! them go by, and the fields of each that move. What a client says
//! its viewers show is no kind and is held in no record
//! ([`shows`]).

use std::collections::BTreeMap;

use crate::carry::kept;
use crate::{feed, forage, murmur, receptor, unanswered, words};

use super::{
    BUILDER, EVENT, SESSION_LIVE, arrangements, bidding, cell, ended, formed, hub, hyphae, network,
    sensing, starts, team, tie, woven,
};

mod shows;

/// The kind of what the node's judge of what leaves a machine
/// answered of each message ([`crate::store::leaves`]).
pub(super) const LEAVES: &str = crate::store::leaves::KIND;

/// The kinds the node holds itself in the daemon interface, which no
/// served file may take.
pub const HOLDS: [&str; 29] = [
    "session",
    "machine",
    "message",
    team::KIND,
    network::KIND,
    cell::KIND,
    unanswered::KIND,
    words::KIND,
    EVENT,
    receptor::KIND,
    BUILDER,
    kept::KIND,
    forage::KIND,
    murmur::KIND,
    tie::KIND,
    formed::KIND,
    bidding::KIND,
    arrangements::KIND,
    ended::KIND,
    feed::KIND,
    hub::KIND,
    woven::KIND,
    sensing::KIND,
    hyphae::KIND,
    ended::every::KIND,
    ended::gone::KIND,
    starts::KIND,
    LEAVES,
    tie::spans::KIND,
];

/// Each of those kinds with the fields of its records that move
/// while a record stands, as `hello` names them to a reader.
pub(super) fn live() -> BTreeMap<String, Vec<&'static str>> {
    let [
        sessions,
        machines,
        messages,
        teams,
        networks,
        cells,
        open,
        words,
        events,
        receptors,
        builders,
        carries,
        forages,
        murmurs,
        ties,
        formed,
        biddings,
        arrangements,
        ended,
        fed,
        hubs,
        woven,
        wanted,
        hyphae,
        ends,
        gone,
        starts,
        leaves,
        talked,
    ] = HOLDS.map(str::to_owned);
    BTreeMap::from([
        (
            sessions,
            // A session's busy, worksOn and paused are its presence's.
            SESSION_LIVE.to_vec(),
        ),
        (
            machines,
            vec![
                "state",
                "measured_at",
                "power",
                "room",
                "reached",
                "disk_band",
            ],
        ),
        // A message is said once and never changes, nor does an event.
        (messages, Vec::new()),
        (events, Vec::new()),
        (teams, vec!["title", "worst", "counts", "members", "landed"]),
        (networks, crate::networks::LIVE.to_vec()),
        (cells, cell::LIVE.to_vec()),
        // A hold says nothing more until it ends, when it is gone.
        (open, vec!["waiting_on"]),
        (words, vec!["taken_up", "answered", "failed"]),
        (
            receptors,
            vec!["state", "read_at", "counts", "wanted", "sensed_by", "fed"],
        ),
        (builders, vec!["state", "said", "heard_at"]),
        // What was kept of a carry never changes; how it stands does.
        (carries, vec!["state", "refused", "stuck", "failed"]),
        (
            forages,
            vec![
                "purpose",
                "status",
                "documents",
                "waits",
                "lineage",
                "serves",
                "relies",
                "doubles",
                "borrows",
            ],
        ),
        (murmurs, vec!["text", "tied_to", "purpose", "settled"]),
        (ties, tie::LIVE.to_vec()),
        (formed, vec!["left"]),
        (
            biddings,
            vec!["mode", "by", "surface", "at", "showing", "from"],
        ),
        (arrangements, arrangements::LIVE.to_vec()),
        (ended, ended::LIVE.to_vec()),
        // A cell fed again is fed later, and of another kind maybe.
        (fed, vec!["at", "kind"]),
        (hubs, hub::LIVE.to_vec()),
        (woven, woven::LIVE.to_vec()),
        // A unit wanted says nothing more until it isn't, when it is
        // gone.
        (wanted, Vec::new()),
        (hyphae, hyphae::LIVE.to_vec()),
        (ends, ended::every::LIVE.to_vec()),
        (gone, ended::gone::LIVE.to_vec()),
        (starts, starts::LIVE.to_vec()),
        // What the judge answered of a message stands while its
        // record does: a node asks it once of each in a run.
        (leaves, Vec::new()),
        // A span is folded anew at each ask and watched by none.
        (talked, Vec::new()),
    ])
}

#[cfg(test)]
mod tests {
    use crate::daemon::Holds as _;
    use crate::link::membership::{Membership as _, Realm};
    use crate::node::Shared;
    use crate::store::memory::Memory;

    // A page reads the latest murmurs first, and the day's landings,
    // which it caps at so many: a cell's landings come in no order a
    // file keeps, so each is listed by when it landed.
    #[tokio::test]
    async fn murmurs_and_landings_are_listed_newest_first_and_the_other_kinds_by_key() {
        let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let given = crate::node::tests::bare("/nowhere/steer".into(), None);
        let node = (membership.hello(), "/nowhere/node".into());
        let skiff = Shared::of(Memory::default(), node, given, to_dial).0;
        let newest: Vec<&str> = ["murmur", "landing", "session", "cell", "quest"]
            .into_iter()
            .filter(|kind| skiff.newest_first(kind))
            .collect();
        assert_eq!(newest, ["murmur", "landing"]);
    }
}
