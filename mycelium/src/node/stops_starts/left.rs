//! Which machines another stopped an armed node keeps to start at
//! need, where none of its records holds them any more: the names
//! alone, standing in until the keeping is written.

use std::path::Path;

use tokio::time::Instant;

use super::super::Shared;
use super::super::demand::Tainted;
use super::armed::May;
use crate::facts;
use crate::store::Store;

/// The file, in the folder a node's looks are kept in, of the
/// machines root armed it for that left its records and that it
/// may start, a name a line, the first gone first.
pub(super) const LEFT: &str = "left";

/// What a look found of one machine root armed the node for.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Left {
    /// It is among the records no more and is kept to start.
    Kept(String),
    /// It is among them no more, and its last record didn't say
    /// this node made it.
    NotMade(String),
    /// It is among them no more, and its last record said never to
    /// all work.
    Aside(String),
    /// It was kept and is among the records again.
    Back(String),
    /// It was kept and root's file names it no more.
    Unarmed(String),
}

/// What an armed node holds, between its looks, of the machines
/// root armed it for that may leave its records.
#[derive(Debug, Default)]
pub(super) struct Leaving {
    /// The machines kept to start, as the file holds them, none
    /// until it was read.
    kept: Option<Vec<String>>,
}

impl Leaving {
    /// What it holds once its file said `names`, read as a node
    /// begins.
    pub(super) fn holding(names: Vec<String>) -> Self {
        Self { kept: Some(names) }
    }

    /// The machines kept to start, the first gone first.
    pub(super) fn kept(&self) -> &[String] {
        self.kept.as_deref().unwrap_or_default()
    }

    /// Sorts the machines the node `may` act on: nothing yet.
    pub(super) fn sorts(
        &mut self,
        _own: &str,
        _may: &May,
        _others: &[facts::Machine],
        _now: Instant,
    ) -> Vec<Left> {
        Vec::new()
    }

    /// The machines kept that may be asked started: none yet.
    pub(super) fn due(&self, _now: Instant) -> Vec<String> {
        Vec::new()
    }
}

/// The machines a start may ask, the one to ask first last: the
/// `rest` alone yet.
pub(super) fn before(
    _gone: Vec<String>,
    _heard: (&[facts::Machine], &Tainted),
    rest: Vec<String>,
) -> Vec<String> {
    rest
}

impl<S: Store> Shared<S> {
    /// What one look of an armed node keeps of the machines it
    /// `may` act on that left its records: nothing yet.
    pub(super) async fn keeps_left(&self, _may: &May, _leaving: &mut Leaving, _folder: &Path) {}
}
