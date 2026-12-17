//! The files a node watches so that a change of one has each of its
//! links say this machine anew at once, rather than at its next
//! keep, a minute apart: the file that says whether the person is
//! here, and the queue's record that says what a session started
//! here would lack.

use std::path::PathBuf;

use crate::facts::Sources;
use crate::link::starts::Asks;
use crate::link::{here_watch, lacks_watch};

/// The file that says whether the person is at this machine, where
/// the node is told one, watched from here on so that a change of it
/// has each link of the node say this machine anew at once
/// ([`here_watch`]) rather than at its next keep.
pub(super) fn here(file: Option<PathBuf>, asks: &Asks) -> Option<PathBuf> {
    if let Some(file) = &file {
        tokio::spawn(here_watch::keep(file.clone(), asks.clone()));
    }
    file
}

/// The queue's record the node is told of, `told`, or told of none
/// the one it looks for in its data home, watched from here on so
/// that a change of what it says a session started here would lack
/// has each link of the node say this machine anew at once
/// ([`lacks_watch`]) rather than at its next keep. A node told of
/// none that looks for none watches nothing.
pub(super) fn lacks(told: Option<PathBuf>, asks: &Asks) -> Option<PathBuf> {
    let sources = Sources {
        told_queue: told.clone(),
        ..Sources::here()
    };
    if sources.told_queue.is_some() || sources.found_queue.is_some() {
        tokio::spawn(lacks_watch::keep(sources, asks.clone()));
    }
    told
}
