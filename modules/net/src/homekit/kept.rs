//! A `HomeKit` pairing, kept sealed as a TV's token is (television/kept.rs):
//! this machine's long-term key lets anything holding it act as a paired
//! controller, so it's never written in the clear, and opens only here and
//! only for this account. Each accessory has its own file, by its hardware address,
//! and its own controller key, so forgetting one forgets nothing else.

use std::io;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::pairing::{Accessory, Controller};
use crate::television::kept::{self, Unopened, hex};

/// What pair-setup left: who this machine paired as, and who it paired
/// with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pairing {
    pub controller: Controller,
    pub accessory: Accessory,
}

impl Pairing {
    /// What's sealed: one JSON object, each key as hex.
    pub fn text(&self) -> String {
        json!({
            "controller": {"id": self.controller.id, "key": hex(&self.controller.key)},
            "accessory": {"id": self.accessory.id, "key": hex(&self.accessory.key)},
        })
        .to_string()
    }

    /// What `text` gave, or none for anything else.
    pub fn read(text: &str) -> Option<Pairing> {
        let said: Value = serde_json::from_str(text).ok()?;
        let side = |name: &str| -> Option<(String, Vec<u8>)> {
            let side = said.get(name)?;
            Some((
                side.get("id")?.as_str()?.to_owned(),
                unhex(side.get("key")?.as_str()?)?,
            ))
        };
        let (id, key) = side("controller")?;
        let controller = Controller { id, key };
        let (id, key) = side("accessory")?;
        Some(Pairing {
            controller,
            accessory: Accessory { id, key },
        })
    }
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}

/// A hardware address as its hex digits alone, in lowercase.
fn plain(mac: &str) -> String {
    mac.chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The name the accessory with hardware address `mac` is sealed under.
fn sealed_as(mac: &str) -> String {
    format!("net-homekit-{}", plain(mac))
}

/// The folder the pairings are kept in, beside the TVs'.
pub fn folder() -> io::Result<PathBuf> {
    kept::folder().map(|televisions| televisions.with_file_name("homekit"))
}

/// The file the accessory with hardware address `mac` is kept in.
pub fn file(mac: &str) -> io::Result<PathBuf> {
    Ok(folder()?.join(format!("{}.cred", plain(mac))))
}

/// The pairing kept for the accessory with hardware address `mac`, none
/// where it was never paired.
pub fn open(mac: &str) -> Result<Option<Pairing>, Unopened> {
    let file = file(mac).map_err(Unopened::Unseen)?;
    match kept::open_text(&file, &sealed_as(mac))? {
        None => Ok(None),
        Some(text) => Pairing::read(text.trim()).map(Some).ok_or(Unopened::Unread),
    }
}

/// Whether a pairing with the accessory with hardware address `mac` could
/// be kept now, asked before pairing, since only its screen undoes one.
pub fn can_keep(mac: &str) -> io::Result<()> {
    kept::can_keep(&folder()?, &plain(mac), &sealed_as(mac))
}

/// Keeps `pairing` for the accessory with hardware address `mac`.
pub fn keep(mac: &str, pairing: &Pairing) -> io::Result<()> {
    kept::keep_text(&folder()?, &plain(mac), &sealed_as(mac), &pairing.text())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairing() -> Pairing {
        Pairing {
            controller: Controller {
                id: "0A1B2C3D-0000-0000-0000-000000000001".to_owned(),
                key: vec![1, 2, 3, 250],
            },
            accessory: Accessory {
                id: "02:00:00:00:A0:01".to_owned(),
                key: vec![9; 32],
            },
        }
    }

    #[test]
    fn a_pairing_reads_back_as_it_was() {
        assert_eq!(
            Pairing::read(&pairing().text()),
            Some(pairing()),
            "it reads back"
        );
    }

    #[test]
    fn anything_else_is_no_pairing() {
        for text in [
            "",
            "{}",
            r#"{"controller": {"id": "a", "key": "0"}, "accessory": {"id": "b", "key": "00"}}"#,
            r#"{"controller": {"id": "a", "key": "zz"}, "accessory": {"id": "b", "key": "00"}}"#,
            r#"{"controller": {"id": "a", "key": "00"}}"#,
        ] {
            assert_eq!(Pairing::read(text), None, "{text}");
        }
    }

    #[test]
    fn each_accessory_is_sealed_under_its_own_name() {
        assert_eq!(sealed_as("02:00:00:00:A0:0F"), "net-homekit-02000000a00f");
        assert_ne!(
            sealed_as("02:00:00:00:a0:00"),
            sealed_as("02:00:00:00:a0:02")
        );
    }
}
