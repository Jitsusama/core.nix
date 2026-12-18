//! Several nodes read together every few seconds: what they took
//! between them and, of their busiest readings, which node each was
//! and when it began, so a row past its bound says where to look.
//!
//! A reading is timed by the two instants its own process was read
//! at, not by the round's: on a full machine this thread waits its
//! turn between one process and the next, and a round's one time
//! would count that wait as the process's work.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::bounds::Measure;
use crate::home::{self, SAMPLED_EVERY, TICKS_A_SECOND, mb};

/// The share of one processor past which a node's answers wait: a
/// node answers its asks on one thread.
const BOUND: f64 = 0.9;

/// How many of the busiest readings a row names.
const NAMED: usize = 5;

/// One reading of one process: the share of a processor `who` took
/// over the few seconds that began `began` seconds after the first
/// reading of all.
struct Reading {
    share: f64,
    who: usize,
    began: f64,
}

/// The busiest readings of all, how many were taken and how many of
/// them were past the bound.
#[derive(Default)]
struct Busiest {
    kept: Vec<Reading>,
    taken: usize,
    past: usize,
}

impl Busiest {
    fn read(&mut self, reading: Reading) {
        self.taken += 1;
        if reading.share > BOUND {
            self.past += 1;
        }
        self.kept.push(reading);
        self.kept
            .sort_by(|one, other| other.share.total_cmp(&one.share));
        self.kept.truncate(NAMED);
    }

    /// The busiest reading's share, nothing where none was taken.
    fn most(&self) -> f64 {
        self.kept.first().map_or(0.0, |reading| reading.share)
    }

    /// The busiest readings in the order they began, each with the
    /// name of its process among `names`, and how many of all the
    /// readings were past the bound: one reading past it at a start
    /// is another thing than a node that stays there.
    fn said(&self, names: &[(String, u32)]) -> String {
        let mut kept: Vec<&Reading> = self.kept.iter().collect();
        kept.sort_by(|one, other| one.began.total_cmp(&other.began));
        let said: Vec<String> = kept
            .iter()
            .filter_map(|reading| {
                let (name, _) = names.get(reading.who)?;
                Some(format!(
                    "{name} at {:.0} s {:.0}%",
                    reading.began,
                    reading.share * 100.0
                ))
            })
            .collect();
        format!(
            "its busiest readings: {}; {} of {} readings past {:.0}%",
            said.join(", "),
            self.past,
            self.taken,
            BOUND * 100.0
        )
    }
}

/// What `pid` has taken so far and when that was read: none for a
/// process that has gone, whose reading is passed over.
fn read(pid: u32) -> Option<(f64, Instant)> {
    home::ticks(pid).map(|ticks| (ticks, Instant::now()))
}

/// Reads each of `nodes`, a name and its process, every few seconds
/// until `done`, and says, of `what` in `part`, the busiest any one
/// of them was and which, what they took between them and what they
/// held.
pub fn many_until(
    part: &'static str,
    what: &str,
    nodes: &[(String, u32)],
    done: &AtomicBool,
) -> Vec<Measure> {
    let begun = Instant::now();
    let mut last: Vec<Option<(f64, Instant)>> = nodes.iter().map(|(_, pid)| read(*pid)).collect();
    let first: f64 = last.iter().flatten().map(|(ticks, _)| ticks).sum();
    let mut busiest = Busiest::default();
    let mut held = 0_u64;
    let mut due = begun + SAMPLED_EVERY;
    while !done.load(Ordering::Relaxed) {
        if Instant::now() < due {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        due += SAMPLED_EVERY;
        let mut holding = 0;
        for (who, ((_, pid), before)) in nodes.iter().zip(&mut last).enumerate() {
            let now = read(*pid);
            if let (Some((ticks, at)), Some((was, then))) = (now, *before) {
                let seconds = at.duration_since(then).as_secs_f64();
                if seconds > 0.0 {
                    busiest.read(Reading {
                        share: (ticks - was) / TICKS_A_SECOND / seconds,
                        who,
                        began: then.duration_since(begun).as_secs_f64(),
                    });
                }
            }
            *before = now;
            holding += home::status(*pid, "VmRSS:").unwrap_or(0);
        }
        held = held.max(holding);
    }
    let took: f64 = last.iter().flatten().map(|(ticks, _)| ticks).sum::<f64>() - first;
    let seconds = begun.elapsed().as_secs_f64().max(1.0);
    vec![
        Measure::said(
            part,
            format!("{what}, processor, busiest 5 s of any"),
            busiest.most() * 100.0,
            "% of one",
        )
        .within(
            BOUND * 100.0,
            "a node answers its asks on one thread, so near a whole processor every answer \
             waits",
        )
        .noted(busiest.said(nodes)),
        Measure::said(
            part,
            format!("{what}, processor, mean of all summed"),
            took / TICKS_A_SECOND / seconds * 100.0,
            "% of one",
        )
        .noted(format!("{} of them", nodes.len())),
        Measure::said(
            part,
            format!("{what}, memory held, most of all summed"),
            mb(held),
            "MB",
        ),
    ]
}
