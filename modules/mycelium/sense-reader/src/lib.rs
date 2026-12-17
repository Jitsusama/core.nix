//! One round of reading an outside source for the cells that sense it.
//!
//! A cell says what it wants to sense, as units: `changes/HOST/OWNER/NAME`
//! is a repository's changes under review. mycelium's node gathers what
//! its machine's cells want; it reads no source and holds no credential.
//! This is the other half: each round it asks every realm's node what
//! its cells want of one source (`mycelium receptors wants`),
//! runs the programs the machine names for each host that holds some of
//! it, and hands each node what they said of what it wanted (`mycelium
//! receptors found`). mycelium keeps only the fields the source allows,
//! and tells each cell what changed. Told how often its rounds are made,
//! it then says to each node how it stands as the source's receptor
//! (`mycelium receptors say`, stand.rs), so what reads a source is a
//! cell on mycelium's networks whose record says how many units are
//! wanted of it.
//!
//! A node that gives no answer, asked what its cells sense, is left
//! out of the round. It ends the round no shorter while the round
//! after still comes within five minutes of its first silence: a node
//! that is starting, as one is each time its machine takes a new one,
//! is no failure of the reader's (silent.rs). A host whose programs
//! each ended saying what they ask isn't answering is given the same:
//! a daemon is taken new as a node is (away.rs). A reader not told how
//! far apart its rounds come gives neither that time, and a node that
//! doesn't take what was found for it is given none: its round ends
//! short. So a node taken between a round's ask and its handing still
//! fails that one round, a few seconds' chance at each start.
//!
//! A host's program is run as `PROGRAM read`, the wanted units a JSON
//! line each on its input, and says what each holds now a JSON line each
//! on its output (line.rs). It is never run when nothing of its host is
//! wanted, nor sooner than its host's `every` seconds after the last
//! time (marks.rs), and has a minute before it and whatever it started
//! is stopped (run.rs). What it says of a unit nobody asked is dropped
//! here, so a program can't feed a cell what none of them wanted.
//!
//! Nothing of a change is ever said here: a round's own words are counts
//! and the names of hosts, units and programs, which the machine's
//! configuration and its cells gave.

pub mod away;
pub mod hosts;
mod kept;
pub mod line;
pub mod marks;
pub mod round;
pub mod run;
pub mod silent;
pub mod stand;
pub mod unit;
