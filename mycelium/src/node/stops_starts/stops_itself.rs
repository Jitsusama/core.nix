//! How a node asks for its own machine to be stopped: what its cases
//! name, each standing in for what is to come and deciding nothing
//! yet.

use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::{Shared, rests};
use super::Line;
use super::acts::ASKED_AGAIN_AFTER;
use crate::facts;
use crate::store::Store;

/// The word root's file reads on its first line.
pub(super) const STOPS_ITSELF: &str = "stops-itself";

/// How long after a machine of the realm went down a node asks for
/// no stop of its own.
pub(super) const ONE_GOES_IN: Duration = ASKED_AGAIN_AFTER;

/// What root's file says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Arms {
    /// No file.
    Off,
    /// A file that isn't taken, and why.
    Untaken(String),
    /// A file that names other machines than the node's own.
    Other,
    /// A file that names the node's own machine.
    On,
}

/// What `file` says of the machine `own`, taken where `owner` owns
/// it.
pub(super) fn arms_as(_file: &Path, _owner: u32, _own: &str) -> Arms {
    Arms::Off
}

/// What a node keeps of its asking from look to look.
#[derive(Debug, Default)]
pub(super) struct Asking;

impl Asking {
    /// Takes what root's file says at a look.
    pub(super) fn take(&mut self, _read: Arms) -> (bool, Option<String>) {
        (false, None)
    }
}

/// The machines a node saw ready, and the last that went down.
#[derive(Debug, Default)]
pub(super) struct Went;

impl Went {
    /// Takes in `machines` at a look made at `now`.
    pub(super) fn see(&mut self, _own: &str, _machines: &[facts::Machine], _now: Instant) {}

    /// The machine that went down inside [`ONE_GOES_IN`] of `now`.
    pub(super) fn lately(&self, _now: Instant) -> Option<&str> {
        None
    }
}

/// Whether a look's `line` would stop the node's own machine.
pub(super) fn due(_line: &Line) -> bool {
    false
}

/// What keeps the node's own machine up.
pub(super) fn kept(_seen: rests::Seen, _own: &facts::Machine, _now: Timestamp) -> Vec<String> {
    vec!["unjudged".to_owned()]
}

/// How a judging of whether to ask ended.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Ended {
    /// The request is laid.
    Asked,
    /// The machine is left up for what is there.
    Kept(Vec<String>),
    /// Another machine went down lately.
    Waits(String),
    /// The request couldn't be laid.
    Unlaid(String),
}

/// How a judging ends by what keeps the machine up and the machine
/// that went down lately.
pub(super) fn judged(_keeps: Vec<String>, _went: Option<String>) -> Ended {
    Ended::Kept(Vec::new())
}

/// Does what a judging `judged` asks.
pub(super) fn done(_looks: &Path, _at: &str, _machine: &str, judged: Ended) -> Ended {
    judged
}

impl<S: Store> Shared<S> {
    /// One look's asking by the file at `file`.
    pub(super) async fn stops_itself_as(
        &self,
        _file: (&Path, u32),
        _line: &Line,
        _went: Option<String>,
        _ending: &mut Asking,
        _looks: &Path,
    ) {
    }
}
