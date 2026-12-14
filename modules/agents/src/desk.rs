//! What this desk alone knows of Joel and his cells, which no node
//! says: the cells he starred, in the order he starred them, and the
//! cells he was with lately, each by its address with when. Cells shows
//! both ahead of every count, so "what was I doing" is answered by where
//! he was and not by a list of everything that runs.
//!
//! Both are kept by address, which a cell keeps for its life wherever it
//! runs, in one file beside the daemon's other kept ones, so a daemon
//! started again says them as they were. A cell he was with is kept for
//! a week and no longer, and the file never holds more than
//! `LATELY_KEPT` of them.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The name of the file the desk is kept in, beside the daemon's others.
pub const FILE: &str = "desk.json";

/// How many of the cells he was with Cells lists, at the most.
pub const LATELY_MOST: usize = 20;

/// How long a cell he was with is still said as lately: seven days.
pub const LATELY_FOR_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// How many cells he was with are kept, so a list short of its most by
/// those shown in an earlier group still fills.
const LATELY_KEPT: usize = 64;

/// A cell he was with, and when he last was, in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct With {
    address: String,
    at: i64,
}

/// The cells he starred, the first starred first, and those he was with,
/// the newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desk {
    #[serde(default)]
    favourites: Vec<String>,
    #[serde(default)]
    lately: Vec<With>,
}

impl Desk {
    /// A desk that knows of none.
    pub const fn new() -> Self {
        Self {
            favourites: Vec::new(),
            lately: Vec::new(),
        }
    }

    /// What `path` keeps, or a desk that knows of none where it isn't
    /// there or can't be read whole. One there that can't be read is
    /// said and set aside as `desk.json.unread`, since the next thing
    /// kept writes over it and his stars can't be made again.
    pub fn read(path: &Path) -> Self {
        let read = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|why| why.to_string()),
            // A file not there truly holds nothing: he has starred no
            // cell yet, and a week of being with none says the same.
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Self::default(),
            Err(why) => Err(why.to_string()),
        };
        read.unwrap_or_else(|why| {
            let aside = path.with_extension("json.unread");
            let kept = match fs::rename(path, &aside) {
                Ok(()) => format!("it is set aside as {}", aside.display()),
                Err(why) => format!("it can't be set aside either: {why}"),
            };
            eprintln!(
                "agents: {} can't be read ({why}), so no star or cell he was with is \
                 kept from before; {kept}",
                path.display()
            );
            Self::default()
        })
    }

    /// Writes the desk to `path` whole, renamed into place.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        fs::write(&writing, serde_json::to_vec(self)?)?;
        fs::rename(&writing, path)
    }

    /// Stars the cell at `address`, after those starred before it;
    /// whether that changed anything.
    pub fn favourite(&mut self, address: &str) -> bool {
        let new = !address.is_empty() && !self.is_favourite(address);
        if new {
            self.favourites.push(address.to_owned());
        }
        new
    }

    /// Takes the star from the cell at `address`; whether it had one.
    pub fn unfavourite(&mut self, address: &str) -> bool {
        let before = self.favourites.len();
        self.favourites
            .retain(|one| !one.eq_ignore_ascii_case(address));
        self.favourites.len() != before
    }

    /// Whether he starred the cell at `address`.
    pub fn is_favourite(&self, address: &str) -> bool {
        self.favourites
            .iter()
            .any(|one| one.eq_ignore_ascii_case(address))
    }

    /// The cells he starred, the first starred first.
    pub fn favourites(&self) -> &[String] {
        &self.favourites
    }

    /// He was with the cell at `address` at `at_ms`: he spoke to it, went
    /// to it, answered it or had it shown. Whether that changed anything:
    /// a moment no later than the one already kept for it changes nothing,
    /// so a source read again (a record of lines, an open window) never
    /// moves a cell he has since left.
    pub fn was_with(&mut self, address: &str, at_ms: i64) -> bool {
        if address.is_empty() {
            return false;
        }
        let kept = self
            .lately
            .iter()
            .position(|one| one.address.eq_ignore_ascii_case(address));
        if kept.is_some_and(|at| self.lately[at].at >= at_ms) {
            return false;
        }
        // One older than everything kept, where no more is kept, would
        // be let go as it's taken, and say it changed at every reading.
        let oldest = self.lately.last().map_or(i64::MIN, |one| one.at);
        if kept.is_none() && self.lately.len() >= LATELY_KEPT && oldest >= at_ms {
            return false;
        }
        if let Some(at) = kept {
            self.lately.remove(at);
        }
        let after = self.lately.partition_point(|one| one.at > at_ms);
        self.lately.insert(
            after,
            With {
                address: address.to_owned(),
                at: at_ms,
            },
        );
        self.lately.truncate(LATELY_KEPT);
        true
    }

    /// The cells he was with in the week before `now_ms`, the newest
    /// first, each with when.
    pub fn lately(&self, now_ms: i64) -> impl Iterator<Item = (&str, i64)> {
        self.lately
            .iter()
            .filter(move |one| now_ms.saturating_sub(one.at) <= LATELY_FOR_MS)
            .map(|one| (one.address.as_str(), one.at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_is_kept_in_the_order_given_and_taken_back_whole() {
        let mut desk = Desk::new();
        assert!(desk.favourite("TIDE01"), "the first star changes it");
        assert!(desk.favourite("REEF02"), "and so does the second");
        assert!(!desk.favourite("tide01"), "a cell starred twice has one");
        assert!(!desk.favourite(""), "no address stars nothing");
        assert_eq!(desk.favourites(), ["TIDE01", "REEF02"]);
        assert!(desk.unfavourite("tide01"), "its star is taken back");
        assert!(!desk.unfavourite("TIDE01"), "and isn't there to take twice");
        assert_eq!(desk.favourites(), ["REEF02"]);
        assert!(desk.is_favourite("reef02"), "an address is one in any case");
    }

    #[test]
    fn a_cell_he_was_with_is_said_newest_first_once_and_for_a_week() {
        let mut desk = Desk::new();
        let day = 24 * 60 * 60 * 1000;
        assert!(desk.was_with("KELP01", day), "a cell new to it is kept");
        assert!(desk.was_with("TIDE01", 3 * day), "and a later one");
        assert!(desk.was_with("SKIF01", 2 * day), "one between them too");
        assert!(
            !desk.was_with("TIDE01", 2 * day),
            "an older moment of a cell moves nothing"
        );
        assert!(desk.was_with("kelp01", 4 * day), "a newer one moves it");
        let said: Vec<(&str, i64)> = desk.lately(5 * day).collect();
        assert_eq!(
            said,
            [
                ("kelp01", 4 * day),
                ("TIDE01", 3 * day),
                ("SKIF01", 2 * day)
            ],
            "each once, the newest first"
        );
        let later: Vec<&str> = desk.lately(10 * day).map(|(address, _)| address).collect();
        assert_eq!(later, ["kelp01", "TIDE01"], "none older than seven days");
    }

    #[test]
    fn the_desk_is_read_back_as_it_was_written_and_never_grows_past_its_most() {
        let mut desk = Desk::new();
        desk.favourite("TIDE01");
        for at in 0..100_i64 {
            desk.was_with(&format!("CELL{at:02}"), at);
        }
        assert_eq!(
            desk.lately(100).count(),
            LATELY_KEPT,
            "the oldest are let go"
        );
        assert!(
            !desk.was_with("OLDER1", 5),
            "one older than all it keeps, kept full, would be let go as it's taken"
        );
        let folder = std::env::temp_dir().join(format!("agents-desk-{}", std::process::id()));
        let path = folder.join(FILE);
        desk.write(&path).expect("the desk writes");
        assert_eq!(Desk::read(&path), desk, "it reads back as it was");
        assert_eq!(
            Desk::read(&folder.join("absent.json")),
            Desk::new(),
            "a file that isn't there keeps nothing"
        );
        let torn = folder.join("torn.json");
        let half = r#"{"favourites": ["TIDE01"], "lately": [{"address": "REEF02"}]}"#;
        fs::write(&torn, half).expect("the torn desk writes");
        assert_eq!(
            Desk::read(&torn),
            Desk::new(),
            "one that isn't a whole desk keeps nothing"
        );
        assert!(
            !torn.exists(),
            "and is moved out of the way of the next write"
        );
        assert_eq!(
            fs::read_to_string(folder.join("torn.json.unread")).expect("it was set aside"),
            half,
            "whole, so his stars can be read back by hand"
        );
        fs::remove_dir_all(&folder).expect("the folder goes");
    }
}
