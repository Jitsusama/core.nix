//! The kinds of record the daemon is known by: a watch names its kinds,
//! and one naming a kind that isn't here is refused whole, its rows
//! with it (daemon-serve's asks.rs). They stood in main.rs, as its
//! domain's, until that file had no line left for a kind more.

use crate::{cells, starts, wants};

/// Each kind a watch may name, those a making makes (served.rs's
/// `LIGHT` and `WHOLE`) among them.
pub const KNOWN: &[&str] = &[
    "row",
    "head",
    "summary",
    "drawer",
    "reopen",
    "restoring",
    "to-reopen",
    "recent",
    "landed",
    "landed-drawer",
    "landed-days",
    "try",
    // Served by no record now: the shell stopped reading the closed
    // orchestrators' own records on 14 December 2026. It stays
    // listed while a shell from before that may still be up, which
    // names it among the kinds of its one watch and would have that
    // watch refused whole, its rows with it, were the kind unknown.
    "closed",
    "agent-window",
    "arrangement",
    "kept-places",
    "want",
    wants::kept::ungiven::KIND,
    wants::kept::PASSED,
    wants::kept::answer_held::KIND,
    // What a rehearsal asks: no shell's watch names it, and a hand
    // that answers one watches it by name.
    wants::rehearsed::KIND,
    "talks",
    cells::KIND,
    starts::KIND,
];
