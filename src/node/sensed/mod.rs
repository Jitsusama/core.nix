//! The tray: what each cell of this machine is told of what it senses.
//! Nothing is kept here yet, and no cell is told anything.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde_json::{Value, json};

use super::asker::{self, Proof};
use super::sensing::{Cell, standing_here};
use super::{Shared, store};
use crate::declared::Kind;
use crate::sense::changes::{self, Fields};
use crate::sense::{Event, Open, Sense, Unit};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What became of the lines of one saying.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Found {
    /// Units that moved, or were first read.
    pub(super) moved: usize,
    /// Units that hold what they held.
    pub(super) same: usize,
    /// Lines of a unit no sense here is of.
    pub(super) unwanted: usize,
    /// Lines refused.
    pub(super) refused: usize,
    /// Why, for the first few refused, each reason once.
    pub(super) why: Vec<String>,
}

/// What the cells of this machine are told.
pub(super) struct Tray;

impl Tray {
    /// A tray that keeps nothing, whatever `_folder` it is given.
    pub(super) fn at(_folder: Option<&Path>) -> (Self, Option<String>) {
        (Self, None)
    }

    /// Takes nothing of the table.
    pub(super) fn opened(&self, _open: &Open) {}

    /// No record has moved.
    #[cfg(test)]
    pub(super) fn seq(&self) -> u64 {
        0
    }

    /// Holds no record.
    pub(super) fn stand(&self, _cells: &BTreeMap<String, Cell>, _now: i64) {}

    /// Takes nothing.
    pub(super) fn found(
        &self,
        _source: &str,
        _lines: &[Value],
        _now: i64,
    ) -> Result<Found, String> {
        Err("no node keeps what a receptor found yet".to_owned())
    }

    /// No cell is told anything.
    pub(super) fn of(&self, _session: &str, _cell: &str, _after: u64, _proof: Proof) -> Vec<Value> {
        Vec::new()
    }

    /// Nothing waits to rest.
    pub(super) fn unrested(&self) -> bool {
        false
    }

    /// Rests nothing.
    pub(super) fn rest(&self) -> io::Result<()> {
        Ok(())
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Takes nothing a receptor found.
    pub(super) async fn found(&self, _source: String, _lines: Vec<Value>) -> Reply {
        Err("no node keeps what a receptor found yet".to_owned())
    }

    /// Tells no cell what it senses.
    pub(super) async fn sensed(&self, _cell: String, _after: u64) -> Reply {
        Err("no node tells a cell what it senses yet".to_owned())
    }
}

#[cfg(test)]
mod tests;
