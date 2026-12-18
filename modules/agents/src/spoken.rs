//! What the places of Networks, Machines, Health and Footprint say, and
//! how they say a figure. Every word is the launcher's, read from its
//! vocabulary (modules/quickshell/launcher/words/) and never written
//! here: a name is a thing's `name`, by its id, and a saying one key of
//! a thing's `said`, filled, as the contract's Words and Marks rules.
//!
//! A figure keeps three significant digits and a size is decimal, as
//! docs/design.md rules ("71.0 GB of 384 GB"); a count and a share of a
//! hundred are whole.

use std::collections::HashMap;

use ready_rows::numbers::Numbers;
use serde_json::Value;

use crate::said;

/// The things these places read of the vocabulary, by how their ids
/// start: Agents' own, Machines' and its acts', the acts on the sessions
/// to reopen, the machine's disk for a band's word, and Receptors' for
/// what it says of a realm that doesn't answer, Asked For's row's for
/// what it says of a time gone by, the launcher's Queue for the mark
/// Health's Queue wears unread, and open work's and a Spec axis's for
/// the words that say why a source has no reading (causes.rs).
const READ: [&str; 12] = [
    "agents",
    "asked:row",
    "jobs",
    "machines",
    "machine:disk",
    "open-work:page",
    "receptors",
    "spec:axis",
    "verb:agent",
    "verb:agents",
    "verb:machines",
    "verb:orchestrator",
];

/// The launcher's own places these places lead to, read of the
/// vocabulary's categories by their ids for the name and the mark each
/// goes by there: Machine, which the page of the machine he is at
/// steps to.
const PLACES: [&str; 1] = ["computer"];

/// The keys that count a thing, the one for one of it and the one for
/// any other number, each a thing's id and a key of its `said`.
const COUNTS: [(&str, &str, &str); 12] = [
    ("cells", "agents/cellCount", "agents/cellsCount"),
    ("machines", "agents/machineCount", "agents/machinesCount"),
    ("networks", "agents/networkCount", "agents/networksCount"),
    ("needs", "agents/needsCount", "agents/needCount"),
    ("stuck", "agents/stuckCount", "agents/stuckCount"),
    ("moving", "agents/movingCount", "agents/movingCount"),
    ("more", "agents/more", "agents/more"),
    ("away", "agents/unreachableCount", "agents/unreachableCount"),
    ("today", "agents/todayCount", "agents/todayCount"),
    ("cores", "agents:footprint/cores", "agents:footprint/cores"),
    ("short", "agents:footprint/short", "agents:footprint/short"),
    (
        "hold",
        "agents:machines/holdsCells",
        "agents:machines/holdCells",
    ),
];

/// A thousand of one unit is one of the next: sizes are decimal.
const STEP: u32 = 1000;
/// The least of a unit that rounds, at three digits, to a thousand of it.
const ROUNDS_UP: f64 = 999.5;
/// A size's units, from bytes.
const BYTES: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];

const DOT: &str = " \u{b7} ";

/// One thing of the vocabulary: its name, its mark and what it says.
#[derive(Clone, Debug, Default)]
struct Thing {
    name: String,
    glyph: String,
    said: HashMap<String, String>,
}

/// The places' words, as the launcher's vocabulary says them, and how
/// numbers are grouped and pointed.
#[derive(Clone, Debug, Default)]
pub struct Spoken {
    things: HashMap<String, Thing>,
    numbers: Numbers,
}

impl Spoken {
    /// The words from the launcher's vocabulary's text.
    ///
    /// # Errors
    ///
    /// Where it isn't JSON.
    pub fn from_vocabulary(text: &str) -> serde_json::Result<Self> {
        let vocabulary: Value = serde_json::from_str(text)?;
        let listed = vocabulary["things"].as_array().into_iter().flatten();
        let read_as = |thing: &Value| {
            let word = |field: &str| thing[field].as_str().unwrap_or_default().to_owned();
            let said = thing["said"].as_object().into_iter().flatten();
            let said =
                said.filter_map(|(key, word)| Some((key.clone(), word.as_str()?.to_owned())));
            Thing {
                name: word("name"),
                glyph: word("glyph"),
                said: said.collect(),
            }
        };
        let things = listed.filter_map(|thing| {
            let id = thing["id"].as_str()?;
            let read = |lead: &&str| id == *lead || id.starts_with(&format!("{lead}:"));
            (READ.iter().any(read)).then(|| (id.to_owned(), read_as(thing)))
        });
        let places = vocabulary["categories"].as_array().into_iter().flatten();
        let places = places.filter_map(|place| {
            let id = place["id"].as_str().filter(|id| PLACES.contains(id))?;
            Some((id.to_owned(), read_as(place)))
        });
        Ok(Self {
            things: things.chain(places).collect(),
            numbers: Numbers::default(),
        })
    }

    /// The name of the thing going by `id`, or nothing, as the launcher
    /// says nothing for a word it lacks.
    #[must_use]
    pub fn name(&self, id: &str) -> String {
        self.things
            .get(id)
            .map_or_else(String::new, |thing| thing.name.clone())
    }

    /// The mark of the thing going by `id`, where it has one.
    #[must_use]
    pub fn glyph(&self, id: &str) -> Option<&str> {
        let glyph = self.things.get(id)?.glyph.as_str();
        (!glyph.is_empty()).then_some(glyph)
    }

    /// What a thing says by a key of its `said`, the two written as
    /// `thing/key` (`agents/none`, `agents:footprint/held`).
    #[must_use]
    pub fn word(&self, key: &str) -> String {
        let (thing, key) = key.split_once('/').unwrap_or((key, ""));
        let said = self.things.get(thing).and_then(|thing| thing.said.get(key));
        said.cloned().unwrap_or_default()
    }

    /// The same, each `{part}` filled.
    #[must_use]
    pub fn say(&self, key: &str, parts: &[(&str, &str)]) -> String {
        said::fill(&self.word(key), parts)
    }

    /// What a figure with no source yet says, so its row holds its
    /// place until the source lands.
    #[must_use]
    pub fn unread(&self) -> String {
        self.word("agents/unread")
    }

    /// What a part with nothing to say says.
    #[must_use]
    pub fn none(&self) -> String {
        self.word("agents/none")
    }

    /// How many of a thing, in its own words for one and for more:
    /// "1 cell", "5 cells", "1,200 cells".
    #[must_use]
    pub fn count(&self, of: &str, count: usize) -> String {
        let keys = COUNTS.iter().find(|(counted, _, _)| *counted == of);
        let key = keys.map_or("", |(_, one, many)| if count == 1 { one } else { many });
        self.say(key, &[("count", &self.whole(count))])
    }

    /// A count, grouped in threes.
    #[must_use]
    pub fn whole(&self, count: usize) -> String {
        ready_rows::money::grouped(count as u64)
    }

    /// A measured figure to three significant digits: "14.0", "146".
    #[must_use]
    pub fn figure(&self, value: f64) -> String {
        self.numbers.significant(value)
    }

    /// A size from bytes, decimal, to three digits: "915 MB", "1.52 GB";
    /// bytes whole below a kilobyte.
    #[must_use]
    pub fn bytes(&self, count: u64) -> String {
        let last = BYTES.len() - 1;
        // Thousands are shed whole while the count is past what a real
        // number is made from whole, which costs it under a millionth.
        let (mut whole, mut at) = (count, 0);
        while whole > u64::from(u32::MAX) && at < last {
            whole /= u64::from(STEP);
            at += 1;
        }
        let mut scaled = u32::try_from(whole).map_or(f64::from(u32::MAX), f64::from);
        while scaled >= ROUNDS_UP && at < last {
            scaled /= f64::from(STEP);
            at += 1;
        }
        let said = if at == 0 {
            self.numbers.number(scaled, 0)
        } else {
            self.numbers.significant(scaled)
        };
        format!("{said} {}", BYTES[at])
    }

    /// A share from 0 to 1 as so many of a hundred, whole: "37".
    #[must_use]
    pub fn hundred(&self, share: f64) -> String {
        self.numbers.number((share * 100.0).round(), 0)
    }

    /// A share from 0 to 1 as a whole percent: "37%".
    #[must_use]
    pub fn percent(&self, share: f64) -> String {
        self.say("agents:footprint/share", &[("share", &self.hundred(share))])
    }

    /// Parts of one line, joined by the dot that parts are read by; none
    /// said for an empty one.
    #[must_use]
    pub fn dotted(parts: &[String]) -> String {
        parts
            .iter()
            .filter(|part| !part.is_empty())
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(DOT)
    }
}

/// The words as a case reads them: the slice of the launcher's
/// vocabulary the tests hold.
#[cfg(test)]
pub(crate) fn spoken() -> Spoken {
    Spoken::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_a_things_own_by_its_id_and_key() {
        let spoken = spoken();
        assert_eq!(spoken.word("machines/here"), "this machine");
        assert_eq!(spoken.say("machines/cores", &[("count", "96")]), "96 cores");
        assert_eq!(spoken.name("machines:pressure:io"), "Disk Pressure");
        assert_eq!(spoken.name("verb:machines:start"), "Start a Session Here");
        assert_eq!(spoken.glyph("agents:footprint:memory"), Some("memory"));
        assert_eq!(
            (spoken.name("computer").as_str(), spoken.glyph("computer")),
            ("Machine", Some("computer")),
            "a place of the launcher's own goes by its name and mark there"
        );
        assert_eq!(
            spoken.glyph("agents:name"),
            None,
            "a thing with no mark has none"
        );
        assert_eq!(
            spoken.word("agents/no-such-word"),
            "",
            "a word it lacks is nothing"
        );
    }

    #[test]
    fn a_count_takes_the_words_for_one_or_for_many() {
        let spoken = spoken();
        assert_eq!(spoken.count("cells", 1), "1 cell");
        assert_eq!(spoken.count("cells", 0), "0 cells");
        assert_eq!(spoken.count("cells", 5000), "5,000 cells");
        assert_eq!(spoken.count("needs", 1), "1 needs you");
        assert_eq!(spoken.count("needs", 2), "2 need you");
        assert_eq!(spoken.count("hold", 5), "5 hold cells");
    }

    #[test]
    fn a_size_is_decimal_and_keeps_three_digits() {
        let spoken = Spoken::default();
        assert_eq!(spoken.bytes(71_000_000_000), "71.0 GB");
        assert_eq!(spoken.bytes(1_168_000_000_000), "1.17 TB");
        assert_eq!(
            spoken.bytes(999_600_000),
            "1.00 GB",
            "what rounds to a thousand steps up"
        );
        assert_eq!(spoken.bytes(915_400_000), "915 MB");
        assert_eq!(spoken.bytes(512), "512 B", "bytes are whole");
        assert_eq!(spoken.bytes(0), "0 B");
    }

    #[test]
    fn a_share_is_a_whole_percent_and_a_figure_three_digits() {
        let spoken = spoken();
        assert_eq!(spoken.percent(0.3652), "37%");
        assert_eq!(spoken.percent(1.0), "100%");
        assert_eq!(spoken.figure(146.08), "146");
        assert_eq!(spoken.figure(14.0), "14.0");
    }

    #[test]
    fn parts_join_by_dots_and_an_empty_one_is_left_out() {
        let parts = ["a".to_owned(), String::new(), "b".to_owned()];
        assert_eq!(Spoken::dotted(&parts), "a \u{b7} b");
    }
}
