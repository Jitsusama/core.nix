//! How every card looks for its network's other access points on a weak
//! link, and how long it keeps one it no longer hears: the machine's pair,
//! as `modules/wpa_supplicant` sets it, or a `scanning` act's over it until
//! wpa_supplicant starts again.
//!
//! The age is the card's and the look each network's, so wifid writes both
//! halves of one pair together: as it hands a card over, which it does as
//! it starts, as wpa_supplicant starts again and as a card appears; on each
//! network it gives a card; and for an act. Kept apart, they could part: a
//! network given after an act would look at the machine's interval while
//! its card forgot at the act's age, and a card forgetting sooner than it
//! looks holds no other point to choose between its looks. Each pair is
//! written in the order that keeps that true should a write fail partway
//! (`Order`).
//!
//! An act holds until either daemon starts again: wpa_supplicant holds
//! nothing an act set as it starts, and wifid hands every card the
//! machine's pair as it does.

use std::fs;
use std::io;
use std::ops::RangeInclusive;

use crate::address::AddressKey;
use crate::service::Scanning;
use crate::supplicant::{self, Value};

/// The seconds either half takes, as `modules/wpa_supplicant` and the
/// `scanning` act take them.
const REACH: RangeInclusive<u32> = 10..=3600;

/// The machine's pair, which `modules/wifid` writes from
/// `jitsusama.wpaSupplicant`, read as wifid starts.
const MACHINE: &str = "/etc/wifid/scanning.json";

/// The pair the cards look by.
#[derive(Debug, Default)]
pub struct Scans {
    machine: Option<Scanning>,
    asked: Option<Scanning>,
}

impl Scans {
    /// Looking by the machine's pair, where it's known.
    #[must_use]
    pub fn new(machine: Option<Scanning>) -> Self {
        Self {
            machine,
            asked: None,
        }
    }

    /// The pair the cards look by now: an act's, else the machine's, else
    /// none, when the machine's couldn't be read and no act was taken,
    /// which leaves both halves as wpa_supplicant's settings file has them.
    #[must_use]
    pub fn now(&self) -> Option<Scanning> {
        self.asked.or(self.machine)
    }

    /// Looks by an act's pair, taken once every card has taken it, so an
    /// act refused partway leaves later networks looking as before.
    pub fn asked(&mut self, scanning: Scanning) {
        self.asked = Some(scanning);
    }

    /// Looks by the machine's pair again, as a wpa_supplicant started again
    /// does: it holds nothing an act set.
    pub fn supplicant_started(&mut self) {
        self.asked = None;
    }
}

/// The machine's pair, or none, said in the journal, when it can't be read.
#[must_use]
pub fn machine() -> Option<Scanning> {
    read(fs::read_to_string(MACHINE))
}

/// A network's mark, and its fields with the mark and the look the cards
/// look by now, if any. The look is added after the mark is made
/// (`supplicant::marked`), so a new pair takes no network a card holds
/// away to give it again, which would have every card rejoin.
#[must_use]
pub fn given(
    fields: Vec<(&'static str, Value)>,
    key: &AddressKey,
    now: Option<Scanning>,
) -> (String, Vec<(&'static str, Value)>) {
    let (mark, mut fields) = supplicant::marked(fields, key);
    if let Some(scanning) = now {
        fields.push(("bgscan", Value::Text(scanning.background())));
    }
    (mark, fields)
}

/// Which half of a pair is written first.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    /// The card's age, then each network's look: the age grows, so a
    /// network left at its old look still looks sooner than its card
    /// forgets.
    AgeFirst,
    /// Each network's look, then the card's age: the age shrinks, so it's
    /// written only once every network looks sooner than it.
    LooksFirst,
}

/// The order to write a pair to a card now keeping unheard points `was`
/// seconds, so a write failing partway leaves no network looking later
/// than its card forgets, as long as none did before.
#[must_use]
pub fn order(was: u32, scanning: Scanning) -> Order {
    if scanning.forget >= was {
        Order::AgeFirst
    } else {
        Order::LooksFirst
    }
}

/// The pair the file says, refused where it would forget before it looks,
/// as `modules/wpa_supplicant` refuses it.
fn read(text: io::Result<String>) -> Option<Scanning> {
    let leaving = "leaving how cards look as wpa_supplicant's settings have it";
    let text = match text {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("<4>{MACHINE}: {error}; {leaving}");
            return None;
        }
    };
    match serde_json::from_str::<Scanning>(&text) {
        Ok(scanning)
            if REACH.contains(&scanning.every)
                && REACH.contains(&scanning.forget)
                && scanning.forget > scanning.every =>
        {
            Some(scanning)
        }
        Ok(_) => {
            eprintln!("<4>{MACHINE}: past 10 to 3600 s, or forgets before it looks; {leaving}");
            None
        }
        Err(error) => {
            eprintln!("<4>{MACHINE}: {error}; {leaving}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MACHINE_PAIR: Scanning = Scanning {
        every: 30,
        forget: 180,
    };
    const ACT: Scanning = Scanning {
        every: 120,
        forget: 660,
    };

    #[test]
    fn an_act_is_looked_by_until_wpa_supplicant_starts_again() {
        let mut scans = Scans::new(Some(MACHINE_PAIR));
        assert_eq!(scans.now(), Some(MACHINE_PAIR), "the machine's at first");
        scans.asked(ACT);
        assert_eq!(scans.now(), Some(ACT), "the act's over the machine's");
        scans.supplicant_started();
        assert_eq!(scans.now(), Some(MACHINE_PAIR), "the machine's once more");

        let mut unknown = Scans::new(None);
        assert_eq!(unknown.now(), None, "nothing written, knowing no pair");
        unknown.asked(ACT);
        assert_eq!(unknown.now(), Some(ACT));
        unknown.supplicant_started();
        assert_eq!(unknown.now(), None);
    }

    #[test]
    fn a_network_given_later_looks_by_the_pair_of_now_under_the_same_mark() {
        let key = AddressKey::from([7; 32]);
        let fields = || vec![("ssid", Value::Text("\"home\"".to_owned()))];
        let looks = |fields: &[(&'static str, Value)]| {
            fields
                .iter()
                .filter(|(name, _)| *name == "bgscan")
                .map(|(_, value)| format!("{value:?}"))
                .collect::<Vec<_>>()
        };
        let (mark, after_act) = given(fields(), &key, Some(ACT));
        assert_eq!(
            looks(&after_act),
            vec![format!(
                "{:?}",
                Value::Text("simple:120:-70:3600".to_owned())
            )]
        );
        let (machine_mark, machines) = given(fields(), &key, Some(MACHINE_PAIR));
        let (unknown_mark, unknown) = given(fields(), &key, None);
        assert!(looks(&unknown).is_empty(), "none added, knowing no pair");
        assert_eq!(mark, machine_mark, "a new pair gives no network again");
        assert_eq!(mark, unknown_mark);
        assert_eq!(mark, supplicant::marked(fields(), &key).0);
        assert_eq!(after_act[0], fields()[0], "the rest kept");
        assert_ne!(looks(&machines), looks(&after_act));
    }

    #[test]
    fn a_pair_is_written_so_no_network_looks_later_than_its_card_forgets() {
        // Each state a card passes through as a pair is written, any of
        // which a failed write leaves it in, over three networks: every
        // network's look must stay under the card's age in each.
        let ends = |was: Scanning, to: Scanning| {
            let age_first = order(was.forget, to) == Order::AgeFirst;
            let mut age = was.forget;
            let mut states = vec![(age, vec![was.every; 3])];
            if age_first {
                age = to.forget;
                states.push((age, vec![was.every; 3]));
            }
            for written in 1..=3 {
                let looks = (0..3)
                    .map(|at| if at < written { to.every } else { was.every })
                    .collect();
                states.push((age, looks));
            }
            if !age_first {
                states.push((to.forget, vec![to.every; 3]));
            }
            states
        };
        let short = Scanning {
            every: 10,
            forget: 20,
        };
        let long = Scanning {
            every: 600,
            forget: 660,
        };
        for (was, to) in [
            (MACHINE_PAIR, ACT),
            (ACT, MACHINE_PAIR),
            (MACHINE_PAIR, short),
            (long, short),
            (short, long),
        ] {
            for (age, looks) in ends(was, to) {
                assert!(
                    looks.iter().all(|look| *look < age),
                    "{was:?} to {to:?} passed through {looks:?} on an age of {age}"
                );
            }
        }
        assert_eq!(order(180, ACT), Order::AgeFirst);
        assert_eq!(order(660, MACHINE_PAIR), Order::LooksFirst);
    }

    #[test]
    fn the_machines_pair_is_read_only_if_it_looks_before_it_forgets() {
        let said = |text: &str| read(Ok(text.to_owned()));
        assert_eq!(said(r#"{"every": 30, "forget": 180}"#), Some(MACHINE_PAIR));
        assert_eq!(said(r#"{"every": 180, "forget": 180}"#), None);
        assert_eq!(said(r#"{"every": 9, "forget": 180}"#), None);
        assert_eq!(said(r#"{"every": 30, "forget": 3601}"#), None);
        assert_eq!(said(r#"{"every": 30}"#), None);
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(read(Err(missing)), None);
    }
}
