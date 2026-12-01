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
//! looks holds no other point to choose between its looks.

use std::fs;
use std::io;

use crate::service::Scanning;
use crate::supplicant::Value;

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

/// A network's fields, with the look the cards look by now, if any. It's
/// added after the network's mark is made (`supplicant::marked`), so a new
/// pair takes no network a card holds away to give it again.
#[must_use]
pub fn looking(
    mut fields: Vec<(&'static str, Value)>,
    now: Option<Scanning>,
) -> Vec<(&'static str, Value)> {
    if let Some(scanning) = now {
        fields.push(("bgscan", Value::Text(scanning.background())));
    }
    fields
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
        Ok(scanning) if scanning.forget > scanning.every => Some(scanning),
        Ok(_) => {
            eprintln!("<4>{MACHINE}: forgets before it looks; {leaving}");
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
    fn a_network_given_later_looks_by_the_pair_of_now() {
        let fields = || vec![("ssid", Value::Text("\"home\"".to_owned()))];
        let looks = |now| {
            looking(fields(), now)
                .into_iter()
                .filter(|(name, _)| *name == "bgscan")
                .map(|(_, value)| value)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            looks(Some(ACT)),
            vec![Value::Text("simple:120:-70:3600".to_owned())]
        );
        assert_eq!(looks(None), vec![], "none added, knowing no pair");
        assert_eq!(
            looking(fields(), Some(ACT))[0],
            fields()[0],
            "the rest kept"
        );
    }

    #[test]
    fn the_machines_pair_is_read_only_if_it_looks_before_it_forgets() {
        let said = |text: &str| read(Ok(text.to_owned()));
        assert_eq!(said(r#"{"every": 30, "forget": 180}"#), Some(MACHINE_PAIR));
        assert_eq!(said(r#"{"every": 180, "forget": 180}"#), None);
        assert_eq!(said(r#"{"every": 30}"#), None);
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert_eq!(read(Err(missing)), None);
    }
}
