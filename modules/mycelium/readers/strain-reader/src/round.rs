//! One round: count the hour, ask which cells are this machine's, judge,
//! keep what was found and put each new strain's need.
//!
//! A round is of one realm: its node's cells and its mesh's messages.
//! One that can't tell which cells are this machine's, the node giving
//! no list, or can't list the messages, judges nothing and changes
//! nothing: what stood stands, and nothing is read as eased for want of
//! an answer. A node is asked [`Patience::tries`] times, a pause
//! between, before it is taken as giving none, since one that is
//! starting answers a few seconds on and a round that failed for that
//! would leave its unit failed until the next. What a round does find
//! it keeps before it asks the door anything, so one stopped at the
//! door has still recorded what it sensed, and when.
//!
//! A need is put once for each strain. A door that says later is asked
//! again next round, [`MOST_LATER`] times at most; one that refuses is
//! asked no more of that strain, and the record says why. At most
//! [`MOST_A_ROUND`] needs are put a round, so a machine whose cells all
//! strain at once asks the door over several.
//!
//! What a round says to the journal is counts, addresses and the door's
//! own first words, cut short: nothing a cell or a message wrote.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

use sense_reader::run::{ended_well, run, said_on};

use crate::cells::Listed;
use crate::door::{self, Answered};
use crate::heard::{Heard, heard};
use crate::kept::{self, Moved, Need, Standing, Strain};
use crate::overloaded::{self, Bars, Eased, Stands};

/// How many times a door may say later of one strain before its need is
/// given up: an hour of rounds.
pub const MOST_LATER: u32 = 60;

/// The most needs put in one round.
pub const MOST_A_ROUND: usize = 4;

/// How long each program a round runs has to end.
#[derive(Debug, Clone, Copy)]
pub struct Patience {
    /// mycelium, asked for the realm's sessions.
    pub asking: Duration,
    /// How many times it is asked before the node is taken as giving
    /// no list, and how long passes between two asks.
    pub tries: u32,
    pub between: Duration,
    /// The door, handed a need.
    pub door: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            asking: Duration::from_secs(30),
            tries: 4,
            between: Duration::from_secs(5),
            door: door::WITHIN,
        }
    }
}

/// What a round is given.
pub struct Round<'a> {
    /// The folder the mesh keeps its messages in.
    pub messages: &'a Path,
    /// The mycelium to ask, by its path.
    pub mycelium: &'a Path,
    /// The realm whose node is asked for its sessions.
    pub realm: &'a str,
    /// This machine's name, as a session's machine is named.
    pub machine: &'a str,
    /// The folder what is found is kept in.
    pub state: &'a Path,
    /// The door a need is put through, where the unit names one.
    pub door: Option<&'a Path>,
    pub bars: Bars,
    /// Now, in milliseconds since the epoch.
    pub now_ms: u64,
    pub patience: Patience,
}

/// What a round found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// How many strains stand, and how many of them newly.
    pub stand: usize,
    pub newly: usize,
    /// How many that stood have eased.
    pub eased: usize,
    /// How many needs were put.
    pub put: usize,
}

/// Why a round judged nothing, or kept less than it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Short {
    /// The realm's node gave no list of its sessions.
    NoNode(String),
    /// The messages couldn't be listed.
    NoMessages(String),
    /// What was found couldn't be kept.
    Unkept(String),
}

impl Round<'_> {
    /// The cells the realm's node lists when asked once, or why it
    /// listed none.
    fn asked(&self) -> Result<Listed, String> {
        let mut command = Command::new(self.mycelium);
        command.args(["--realm", self.realm, "sessions", "--output", "json"]);
        let ran = run(&mut command, Vec::new(), self.patience.asking, true)
            .map_err(|why| format!("mycelium couldn't be run: {why}"))?;
        if !ended_well(&ran) {
            return Err(said_on(&ran));
        }
        Listed::read(&ran.said, self.machine)
            .map_err(|why| format!("its list can't be read: {why}"))
    }

    /// The cells the realm's node lists, asked again after a pause
    /// where it gave no list, or why the last ask got none.
    fn listed(&self) -> Result<Listed, Short> {
        let mut asked = self.asked();
        for _ in 1..self.patience.tries {
            if asked.is_ok() {
                break;
            }
            // Waits through a node starting, which takes a few seconds.
            thread::sleep(self.patience.between);
            asked = self.asked();
        }
        asked.map_err(|why| Short::NoNode(format!("{}: {why}", self.realm)))
    }

    /// Adds a line to the record saying `unit` moved so.
    fn record(&self, unit: &str, moved: &Moved) -> Result<(), Short> {
        let now = self.now_ms / 1000;
        kept::record(self.state, &kept::line(unit, moved, now), now)
            .map_err(|why| Short::Unkept(format!("the record: {why}")))
    }

    fn keep(&self, standing: &Standing) -> Result<(), Short> {
        standing
            .write(self.state)
            .map_err(|why| Short::Unkept(format!("what stands: {why}")))
    }

    /// Puts the need of each strain still waiting for one, and says in
    /// the record how each fared. Returns how many were put.
    fn put(&self, standing: &mut Standing, listed: &Listed) -> Result<usize, Short> {
        let waiting: Vec<String> = standing
            .strains
            .iter()
            .filter(|(_, strain)| match strain.need {
                Need::Waits(_) => true,
                Need::Doorless => self.door.is_some(),
                Need::Put | Need::None => false,
            })
            .map(|(unit, _)| unit.clone())
            .collect();
        let mut put = 0;
        for unit in waiting.iter().take(MOST_A_ROUND) {
            let (Some(strain), Some(address)) =
                (standing.strains.get_mut(unit), kept::overloaded_cell(unit))
            else {
                continue;
            };
            let Some(door) = self.door else {
                strain.need = Need::Doorless;
                let why = "the reader is told no door".to_owned();
                self.record(unit, &Moved::Unneeded { why })?;
                continue;
            };
            let subjects = listed
                .own
                .iter()
                .find(|cell| cell.address == address)
                .map(|cell| cell.subjects.as_slice())
                .unwrap_or_default();
            let asked = door::Strain {
                unit,
                address,
                subjects,
                machine: self.machine,
                heard: strain.heard,
                median: strain.median,
            };
            let later = match strain.need {
                Need::Waits(later) => later,
                _ => 0,
            };
            let moved = match door::put(door, &asked, self.patience.door) {
                Answered::Put {
                    need,
                    took,
                    started,
                } => {
                    strain.need = Need::Put;
                    put += 1;
                    Some(Moved::Needed {
                        need,
                        took,
                        started,
                    })
                }
                Answered::Later(_) if later + 1 < MOST_LATER => {
                    strain.need = Need::Waits(later + 1);
                    None
                }
                Answered::Later(why) => {
                    strain.need = Need::None;
                    let why = format!("the door said later {MOST_LATER} times: {why}");
                    Some(Moved::Unneeded { why })
                }
                Answered::Refused(why) => {
                    strain.need = Need::None;
                    let why = format!("the door refused it: {why}");
                    Some(Moved::Unneeded { why })
                }
            };
            if let Some(moved) = moved {
                self.record(unit, &moved)?;
            }
        }
        Ok(put)
    }

    /// Makes the round, saying to `journal` what it found. A round that
    /// can't say so is no shorter for it.
    pub fn make(&self, journal: &mut dyn Write) -> Result<Outcome, Short> {
        let listed = self.listed()?;
        let Heard {
            by,
            read,
            unread,
            left,
        } = heard(self.messages, self.now_ms)
            .map_err(|why| Short::NoMessages(format!("{}: {why}", self.messages.display())))?;
        let (mut standing, unreadable) = Standing::read(self.state);
        if let Some(why) = unreadable {
            let _ = writeln!(journal, "strain-reader: {why}");
        }
        let now = self.now_ms / 1000;
        let was: BTreeMap<String, Stands> = standing
            .strains
            .iter()
            .filter_map(|(unit, strain)| {
                let stood = Stands {
                    since: strain.since,
                    heard: strain.heard,
                    median: strain.median,
                };
                kept::overloaded_cell(unit).map(|address| (address.to_owned(), stood))
            })
            .collect();
        let own: Vec<String> = listed.own.iter().map(|cell| cell.address.clone()).collect();
        let folded = listed.fold(&by);
        let judged = overloaded::judge(self.bars, &own, &folded, &was, now);

        for (address, why, heard) in &judged.eased {
            let unit = kept::overloaded(address);
            let stood = standing
                .strains
                .remove(&unit)
                .map_or(0, |strain| now.saturating_sub(strain.since));
            let why = match why {
                Eased::Fell => "fell",
                Eased::Gone => "gone",
            };
            let heard = *heard;
            self.record(&unit, &Moved::Eased { heard, stood, why })?;
        }
        for (address, stands) in &judged.stands {
            let unit = kept::overloaded(address);
            let need = standing
                .strains
                .get(&unit)
                .map_or(Need::Waits(0), |strain| strain.need);
            let Stands {
                since,
                heard,
                median,
            } = *stands;
            if judged.newly.contains(address) {
                self.record(&unit, &Moved::Stands { heard, median })?;
            }
            let strain = Strain {
                since,
                heard,
                median,
                need,
            };
            standing.strains.insert(unit, strain);
        }
        // Kept before the door is asked anything, so a round stopped
        // there puts each need next round and records no strain twice.
        self.keep(&standing)?;
        let put = self.put(&mut standing, &listed)?;
        self.keep(&standing)?;

        let stand: Vec<String> = judged
            .stands
            .iter()
            .map(|(address, stands)| format!("{address} {}", stands.heard))
            .collect();
        let _ = writeln!(
            journal,
            "strain-reader: {} of this machine's {} cells stand overloaded{}{}; {} newly, {} \
             eased, {put} needs put; the median cell was sent {}; {read} messages read, \
             {unread} unread, {left} left",
            stand.len(),
            own.len(),
            if stand.is_empty() { "" } else { ": " },
            stand.join(", "),
            judged.newly.len(),
            judged.eased.len(),
            overloaded::median(&folded),
        );
        Ok(Outcome {
            stand: stand.len(),
            newly: judged.newly.len(),
            eased: judged.eased.len(),
            put,
        })
    }
}

#[cfg(test)]
mod tests;
