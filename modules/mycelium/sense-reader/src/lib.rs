//! One round of reading an outside source for the cells that sense it.
//!
//! A cell says what it wants to sense, as units: `changes/HOST/OWNER/NAME`
//! is a repository's changes under review. mycelium's node gathers what
//! its machine's cells want and keeps the cover; it reads no source and
//! holds no credential. This is the other half: each round it asks every
//! realm's node for the cover of one source (`mycelium receptors wants`),
//! runs the programs the machine names for each host that holds some of
//! it, and hands each node what they said of what it wanted (`mycelium
//! receptors found`). mycelium keeps only the fields the source allows,
//! and tells each cell what changed.
//!
//! A host's program is run as `PROGRAM read`, the wanted units a JSON
//! line each on its input, and says what each holds now a JSON line each
//! on its output (line.rs). It is never run when nothing of its host is
//! wanted, nor sooner than its host's `every` seconds after the last
//! time (marks.rs), and has a minute before it and whatever it started
//! is stopped (run.rs). What it says of a unit nobody asked is dropped
//! here, so a program can't feed a cell what the cover never held.
//!
//! Nothing of a change is ever said here: a round's own words are counts
//! and the names of hosts, units and programs, which the machine's
//! configuration and its cells gave.

pub mod hosts;
pub mod line;
pub mod marks;
pub mod round;
pub mod run;
pub mod unit;
