//! The kinds of record the node holds itself in the daemon interface,
//! named once, in the order `hello` and the node's own reading of
//! them go by.

use crate::carry::kept;
use crate::{feed, forage, murmur, receptor, unanswered, words};

use super::{
    BUILDER, EVENT, arrangements, bidding, cell, ended, formed, hub, hyphae, network, sensing,
    team, tie, woven,
};

/// The kinds the node holds itself in the daemon interface, which no
/// served file may take.
pub const HOLDS: [&str; 26] = [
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
];
