//! Cells that come and go beside a spread realm's while it is held.
//!
//! A realm's own cells live from before the hold to after it, and
//! only say they started or ended a turn. A fleet's sessions also
//! start and end, and a node does more for one that comes or goes
//! than for one that says another state: who lives where has moved,
//! which every link's choice of what it tells is made by.
//!
//! So beside the realm's cells, at a rate asked for each thousand of
//! them, a cell comes on a worker as any does, its connection opened
//! and its presence said, and goes [`LIVES`] later, its connection
//! closed. Each is a session nobody writes to and that keeps no
//! watch, so what the realm's cells hear is counted as it was.

use std::collections::VecDeque;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::bounds::Measure;
use crate::cells;
use crate::home::to_f64;
use crate::workers::{Hold, Said};

/// How long a cell that came lives before it goes.
const LIVES: Duration = Duration::from_secs(60);

/// How often whether the hold is done is looked at.
const LOOKS: Duration = Duration::from_millis(200);

/// Has `a_minute` cells come each minute for each thousand of the
/// `here` cells held here, each on one of the workers whose sockets
/// are `sockets` in turn, and go [`LIVES`] later, until `done`, on a
/// thread of its own; and says how many came and went. Each is
/// numbered past a realm of `cells`, every `step`th from `first`, so
/// no two parts of one realm make the same cell.
pub fn until(
    sockets: Vec<PathBuf>,
    (cells, here): (usize, usize),
    (first, step): (usize, usize),
    a_minute: f64,
    done: Arc<AtomicBool>,
) -> thread::JoinHandle<io::Result<Vec<Measure>>> {
    thread::spawn(move || {
        let every = Duration::from_secs_f64(60_000.0 / (a_minute * to_f64(here.max(1))));
        let begun = Instant::now();
        let mut said = Said::default();
        let mut living: VecDeque<(Instant, Hold)> = VecDeque::new();
        let (mut came, mut went) = (0_usize, 0_usize);
        let mut due = every;
        while !done.load(Ordering::Relaxed) {
            while living.front().is_some_and(|(at, _)| at.elapsed() >= LIVES) {
                // Dropped, its connection closes: the cell is gone.
                living.pop_front();
                went += 1;
            }
            if begun.elapsed() >= due {
                let presence = cells::passing(cells + first + came * step, cells)?;
                let mut hold = Hold::opened(&sockets[came % sockets.len()])?;
                said.presence(&mut hold, &presence)?;
                living.push_back((Instant::now(), hold));
                came += 1;
                due += every;
                continue;
            }
            thread::sleep(LOOKS.min(due.saturating_sub(begun.elapsed())));
        }
        let lived = living.len();
        Ok(vec![
            Measure::said(
                "rig",
                "cells that came beside the realm's while it was held",
                to_f64(came),
                "",
            )
            .noted(format!(
                "each to go {} s after: {went} went, {lived} lived at the end",
                LIVES.as_secs()
            )),
            Measure::said(
                "workers",
                "coming cells a worker's node refused",
                to_f64(said.refused()),
                "",
            )
            .within(0.0, "a cell its node refuses is in no realm"),
        ])
    })
}
