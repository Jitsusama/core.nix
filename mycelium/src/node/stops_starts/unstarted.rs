//! Why an armed node starts no machine that reads stopped at a
//! look: for each such machine root's file names, the one thing
//! that holds its start then ([`Start`]), said in the look's kept
//! line beside why the machine isn't stopped ([`super::whys`]). A
//! run that waits while a machine stands stopped is else explained
//! only by reading a node's log against a day of its lines.
//!
//! It is read from what the node already holds and asks no machine
//! and no provider: its askings and its count of need as the look
//! begins ([`Held`]), the file of the machines it stopped and the
//! records it keeps of the others ([`order`]). It says why no start
//! is asked, never how one went: a machine that is due is the one
//! a start would ask next, by a look whose watch holds one more or
//! by the readings between two looks, and that asking's own lines
//! say the rest.

use std::path::Path;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::armed::May;
use super::empties::Hands;
use super::whys::Entry;
use crate::balance::Reading;
use crate::facts;
use crate::store::Store;

/// The one thing that holds the start of a machine that reads
/// stopped at a look: the first of these that is so, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Start {
    /// An asking of it by this node is under way: a look's, or a
    /// start at need.
    Asking,
    /// A start of it at need ended well and it isn't weighed yet.
    Started,
    /// An asking of it by this node ended inside
    /// twenty minutes, however it ended.
    JustAsked,
    /// Nothing proves it stopped for good: the node didn't stop it
    /// by a look, and its provider's word of the stop is younger
    /// than twenty minutes or says it runs still.
    StopUnproved,
    /// The look's watch would start none, and the readings between
    /// two looks haven't said one more together.
    NoNeed,
    /// One more is wanted, and the starts that are out cover it, or
    /// a look's start ended well inside ten minutes.
    Settling,
    /// More is wanted, and another machine is asked first.
    Another,
    /// It is the one a start would ask next.
    Due,
}

/// What an armed node holds of its askings and of need as a look
/// begins, before the look's watch takes its reading.
#[derive(Debug, Default)]
pub(super) struct Held {
    /// The machine the look's one asking is of, where one is under
    /// way.
    pub(super) look: Option<String>,
    /// The machines whose start at need is under way.
    pub(super) need: Vec<String>,
    /// Those whose start at need ended well that aren't settled.
    pub(super) started: Vec<String>,
    /// Those an asking of ended lately, however it ended.
    pub(super) just_asked: Vec<String>,
    /// Whether a look's start ended well too lately for another.
    pub(super) settling: bool,
    /// Whether the readings between two looks said one more
    /// together.
    pub(super) together: bool,
    /// How many machines the look's own reading says are short,
    /// none where it doesn't say one more.
    pub(super) more: usize,
}

impl Held {
    /// What the node holds at `now`: of its askings (`hands`), and
    /// of need as `reading` says it of the machines `others` say.
    pub(super) fn of(
        _reading: &Reading,
        _hands: &Hands,
        _others: &[facts::Machine],
        _now: Instant,
    ) -> Self {
        Self::default()
    }

    /// What holds the start of `machine` at the look that made
    /// `line`, with the machine asked first where another is:
    /// `order` being the machines a start may ask, the first to ask
    /// first ([`order`]).
    pub(super) fn holds(
        &self,
        _machine: &str,
        _line: &Line,
        _order: &[String],
    ) -> (Start, Option<String>) {
        (Start::NoNeed, None)
    }
}

/// The machines a start may ask at `now`, the first to ask first.
pub(super) fn order(
    _own: &str,
    _may: &May,
    _others: &[facts::Machine],
    _kept: &[String],
    _now: Timestamp,
) -> Vec<String> {
    Vec::new()
}

impl<S: Store> Shared<S> {
    /// Says of each of `machines` that reads stopped, at the look
    /// that made `line`, what holds its start ([`Held::holds`]).
    pub(super) async fn unstarted(
        &self,
        _line: &Line,
        _may: &May,
        _held: &Held,
        _folder: &Path,
        _machines: &mut [Entry],
    ) {
    }
}
