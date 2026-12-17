//! A stand-in for how an armed node starts machines between its
//! looks: the names its cases ask, each ending at `todo!()`, so the
//! cases build on the code they change and fail for want of it.

use std::path::Path;

use tokio::time::Instant;

use super::super::Shared;
use super::acts::Acting;
use super::armed::May;
use super::starts::Starting;
use crate::balance::{Pack, Reading};
use crate::facts;
use crate::store::Store;

/// How many readings together must say one more before a start is
/// asked.
pub(super) const NEED_SAID: u32 = 2;

/// How many readings together said one more.
#[derive(Debug, Default)]
pub(super) struct Need;

impl Need {
    /// How many machines one reading's `pack` wants started.
    pub(super) fn read(&mut self, _pack: Option<&Pack>) -> usize {
        todo!()
    }
}

/// The starts an armed node asked at need.
#[derive(Debug, Default, Clone)]
pub(super) struct Asks;

impl Asks {
    /// Begins an asking to start `machine`.
    pub(super) fn begin(&self, _machine: &str, _now: Instant) -> bool {
        todo!()
    }

    /// Ends the asking of `machine`.
    pub(super) fn end(&self, _machine: &str, _now: Instant, _well: bool) {
        todo!()
    }

    /// How many starts are out.
    pub(super) fn out(&self, _now: Instant, _settled: impl Fn(&str) -> bool) -> usize {
        todo!()
    }
}

/// Whether `machine`, started, counts in what a reading says.
pub(super) fn settled(_machine: &str, _pack: Option<&Pack>, _others: &[facts::Machine]) -> bool {
    todo!()
}

/// The machines a reading has an armed node ask started.
pub(super) fn due_at_need(
    _own: &str,
    _may: &May,
    _all: &[String],
    _up: &[String],
    _wanted: usize,
    _begins: impl FnMut(&str) -> bool,
) -> Vec<String> {
    todo!()
}

impl<S: Store> Shared<S> {
    /// The starts one `reading` between two looks begins.
    pub(super) async fn starts_at_need(
        &self,
        _reading: &Reading,
        _may: &May,
        _held: (&Acting, &mut Starting),
        _folder: &Path,
    ) {
        todo!()
    }
}
