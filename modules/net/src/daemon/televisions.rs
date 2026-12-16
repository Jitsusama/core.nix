//! The collector's TVs: what each Samsung TV eero lists said at its last
//! answer, kept in the state folder between runs so a TV asleep through an
//! update keeps its name, and what each screen showed at its last look.
//! They're the daemon's own, apart from its round, since they change for
//! their own reasons: how a TV is asked, and how what it said is kept.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;
use ureq::Agent;

use crate::record::{self, Record};
use crate::sources::samsung;
use crate::television::apps;

/// The TVs: each one's last answer, so a minute it's silent keeps its
/// name, kept between runs so a TV asleep through an update keeps it
/// too, and what each screen showed at its last look, with the agent its
/// apps are asked through.
pub(super) struct Televisions {
    kept: KeptTvs,
    heard: samsung::Heard,
    screens: apps::Screens,
    agent: Agent,
}

impl Televisions {
    /// The TVs a daemon before this one kept in `state`.
    pub(super) fn recalled(state: &Path) -> Televisions {
        let (kept, heard) = KeptTvs::recalled(state);
        Televisions {
            kept,
            heard,
            screens: apps::Screens::default(),
            agent: apps::agent(),
        }
    }

    /// This minute's ask of each Samsung TV eero's record `eero` lists,
    /// through `at_home`, and of the screen of each that answers on,
    /// keeping what's heard; while the round is met as `away`
    /// (`Home::round`), nothing is kept, and a page not giving eero's
    /// hardware address for its box is a stranger's.
    pub(super) fn ask(
        &mut self,
        eero: &Result<Value, String>,
        at_home: &Agent,
        away: bool,
    ) -> Vec<samsung::Asked> {
        let mut asked = samsung::ask(&mut self.heard, eero, away, |address| {
            read_television(at_home, address)
        });
        self.kept.keep(&self.heard);
        let agent = &self.agent;
        let looks = self.screens.look(&mut asked, away, |address, last| {
            apps::look(agent, address, last)
        });
        for said in looks {
            eprintln!("{said}");
        }
        asked
    }
}

/// The TVs heard, kept in the state folder between runs, and what was
/// last written there.
pub(super) struct KeptTvs {
    file: Record,
    kept: String,
}

impl KeptTvs {
    /// The file in `state`, and the TVs a daemon before this one kept.
    pub(super) fn recalled(state: &Path) -> (KeptTvs, samsung::Heard) {
        let file = Record::named(
            state.join("televisions.json"),
            "the TVs heard",
            "a TV asleep at the next start waits to wake for its name",
        );
        // No file holds no TV: none heard yet. One that can't be read
        // costs only the names of TVs asleep at this start, is said, and
        // is written anew, or said as failing, at the next TV heard.
        let text = match fs::read_to_string(file.file()) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                eprintln!(
                    "net: {} can't be read, so no TV is recalled from it, and it's written \
                     over once a TV is heard: {error}",
                    file.file().display()
                );
                None
            }
        };
        let tvs = samsung::recalled(text.as_deref().unwrap_or_default());
        let entries = text
            .as_deref()
            .and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(text).ok());
        // Said by the addresses dropped, since the first keep rewrites
        // the file and the journal is then all that names them.
        let dropped: Vec<&str> = entries
            .iter()
            .flat_map(BTreeMap::keys)
            .filter(|mac| !tvs.contains_key(*mac))
            .map(String::as_str)
            .collect();
        if !dropped.is_empty() {
            eprintln!(
                "net: the TVs kept in {} as {} aren't a TV's answer giving the address \
                 they're kept by, so they're dropped, each to be kept again once it \
                 answers so",
                file.file().display(),
                listed_short(&dropped)
            );
        }
        if text.is_some() && entries.is_none() {
            eprintln!(
                "net: {} isn't net's map of TVs, so no TV is recalled from it; it's \
                 written over once a TV is heard",
                file.file().display()
            );
        }
        // Where the file is net's map of TVs, it stands as it is, so one
        // holding what recalled refused is written anew at the first keep
        // rather than kept as it was. Otherwise, as where there's none or
        // one a later net kept in another shape, the TVs as they'd be
        // written, so nothing is written until a TV says something. So a
        // step back to this net spares a later one's file only until a
        // TV is heard, and one still a map of strings not even that: it
        // is taken for this net's, and what this net refuses in it goes.
        let kept = match (text, entries) {
            (Some(text), Some(_)) => text,
            _ => serde_json::to_string(&tvs).unwrap_or_default(),
        };
        (KeptTvs { file, kept }, tvs)
    }

    /// Keeps `tvs` where they differ from the file, so it's written when
    /// a TV says something new or the file held what wasn't a TV's
    /// answer, and again each minute while a write fails.
    pub(super) fn keep(&mut self, tvs: &samsung::Heard) {
        let Ok(text) = serde_json::to_string(tvs) else {
            return;
        };
        if text == self.kept {
            return;
        }
        let written = record::write(self.file.file(), &text);
        if written.is_ok() {
            self.kept = text;
        }
        if let Some(said) = self.file.heard(&written) {
            eprintln!("{said}");
        }
    }
}

/// The most hardware addresses a line names, so a file of strangers'
/// entries can't fill the journal.
const NAMED: usize = 8;

/// `macs` joined, at most `NAMED` of them and only those shaped as a
/// hardware address, with how many more there are, so a key of any
/// length or with a line break in it never reaches the journal.
pub(super) fn listed_short(macs: &[&str]) -> String {
    let shaped: Vec<&str> = macs
        .iter()
        .copied()
        .filter(|mac| an_address(mac))
        .take(NAMED)
        .collect();
    let named = shaped.join(", ");
    match macs.len() - shaped.len() {
        0 => named,
        more if shaped.is_empty() => format!("{more} entries"),
        more => format!("{named} and {more} more"),
    }
}

/// Whether `key` is written as a hardware address is: six pairs of hex
/// digits between colons.
fn an_address(key: &str) -> bool {
    key.len() == 17
        && key.bytes().enumerate().all(|(at, byte)| {
            if at % 3 == 2 {
                byte == b':'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

/// What a Samsung TV says of itself, as its text, which samsung.rs reads,
/// no longer than a TV's answer could be. An error status, a redirect or
/// a page past that is the box answering with something else, so a TV
/// that starts refusing isn't taken for one asleep.
fn read_television(agent: &Agent, address: &str) -> samsung::Reply {
    let read = agent
        .get(&samsung::url(address))
        .call()
        .and_then(|mut answer| {
            answer
                .body_mut()
                .with_config()
                .limit(samsung::LONGEST)
                .read_to_string()
        });
    match read {
        Ok(page) => samsung::Reply::Page(page),
        Err(ureq::Error::StatusCode(status)) => {
            samsung::Reply::Refused(format!("it says {status}"))
        }
        Err(ureq::Error::TooManyRedirects) => {
            samsung::Reply::Refused("it sends it elsewhere".into())
        }
        Err(ureq::Error::BodyExceedsLimit(_)) => {
            samsung::Reply::Refused("it says more than a TV does".into())
        }
        Err(error) => samsung::Reply::Silent(format!("it didn't answer: {error}")),
    }
}
