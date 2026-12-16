//! A `HomeKit` pairing, kept sealed as a TV's token is (television/kept.rs):
//! this machine's long-term key lets anything holding it act as a paired
//! controller, so it's never written in the clear, and opens only here and
//! only for this account. Each accessory has its own file, by its hardware address,
//! and its own controller key, so forgetting one forgets nothing else.
//!
//! An Apple TV pairs by `HomeKit`'s own exchange (companion/), so its
//! pairing is the same kind of thing, kept on a shelf of its own: a
//! thermostat's and an Apple TV's never share a folder or a sealed name.

use std::io;
use std::path::{Path, PathBuf};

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

    /// What `text` gave, or none for anything else: a controller key that
    /// doesn't open as one, or an accessory key not Ed25519's 32 bytes, is
    /// a damaged file, said as one rather than later as a forgery.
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
        controller.pair().ok()?;
        let (id, key) = side("accessory")?;
        if key.len() != 32 {
            return None;
        }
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

/// A hardware address as its twelve hex digits alone, in lowercase,
/// refused where it isn't one: a file and a sealed name are made of it,
/// so a name with no digits mustn't make `.cred` or two accessories'
/// names one.
fn plain(mac: &str) -> io::Result<String> {
    let digits: String = mac
        .chars()
        .filter(|c| !matches!(c, ':' | '-'))
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if digits.len() == 12 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(digits)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{mac:?} isn't a hardware address"),
        ))
    }
}

/// Where one kind of pairing is kept: a folder of its own beside the
/// TVs', its name `name`, and each sealed under `net-` and that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shelf {
    name: &'static str,
}

impl Shelf {
    /// The `HomeKit` accessories', the thermostat's among them.
    pub const HOMEKIT: Shelf = Shelf { name: "homekit" };
    /// The Apple TVs', paired over Companion Link.
    pub const APPLE_TV: Shelf = Shelf { name: "apple-tv" };

    /// The name the device with hardware address `mac` is sealed under.
    fn sealed_as(self, mac: &str) -> io::Result<String> {
        Ok(format!("net-{}-{}", self.name, plain(mac)?))
    }

    /// The folder the pairings are kept in, beside the TVs'.
    fn folder(self) -> io::Result<PathBuf> {
        kept::folder().map(|televisions| self.beside(&televisions))
    }

    /// The pairings' folder beside the TVs' folder `televisions`.
    fn beside(self, televisions: &Path) -> PathBuf {
        televisions.with_file_name(self.name)
    }

    /// The file the device with hardware address `mac` is kept in.
    pub fn file(self, mac: &str) -> io::Result<PathBuf> {
        file_in(&self.folder()?, mac)
    }

    /// The pairing kept for the device with hardware address `mac`, none
    /// where it was never paired.
    pub fn open(self, mac: &str) -> Result<Option<Pairing>, Unopened> {
        let file = self.file(mac).map_err(Unopened::Unseen)?;
        let name = self.sealed_as(mac).map_err(Unopened::Unseen)?;
        match kept::open_text(&file, &name)? {
            None => Ok(None),
            Some(text) => Pairing::read(text.trim()).map(Some).ok_or(Unopened::Unread),
        }
    }

    /// Whether a pairing with the device with hardware address `mac` could
    /// be kept now, asked before pairing, since only its screen undoes one.
    pub fn can_keep(self, mac: &str) -> io::Result<()> {
        kept::can_keep(&self.folder()?, &plain(mac)?, &self.sealed_as(mac)?)
    }

    /// Keeps `pairing` for the device with hardware address `mac`.
    pub fn keep(self, mac: &str, pairing: &Pairing) -> io::Result<()> {
        let text = pairing.text();
        kept::keep_text(&self.folder()?, &plain(mac)?, &self.sealed_as(mac)?, &text)
    }

    /// Forgets the pairing kept for the device with hardware address
    /// `mac`, answering whether there was one.
    pub fn forget(self, mac: &str) -> io::Result<bool> {
        match std::fs::remove_file(self.file(mac)?) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }
}

/// The file the device with hardware address `mac` is kept in, in
/// `folder`.
fn file_in(folder: &Path, mac: &str) -> io::Result<PathBuf> {
    Ok(folder.join(format!("{}.cred", plain(mac)?)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A made-up pairing, which the minute's tests (`heard_tests.rs`)
    /// keep too.
    pub(crate) fn pairing() -> Pairing {
        Pairing {
            controller: Controller {
                id: "0A1B2C3D-0000-0000-0000-000000000001".to_owned(),
                key: ring::signature::Ed25519KeyPair::generate_pkcs8(
                    &ring::rand::SystemRandom::new(),
                )
                .expect("a key")
                .as_ref()
                .to_vec(),
            },
            accessory: Accessory {
                id: "02:00:00:00:A0:01".to_owned(),
                key: vec![9; 32],
            },
        }
    }

    #[test]
    fn a_pairing_reads_back_as_it_was() {
        let pairing = pairing();
        assert_eq!(
            Pairing::read(&pairing.text()),
            Some(pairing),
            "it reads back"
        );
    }

    #[test]
    fn a_damaged_key_is_no_pairing() {
        let mut short = pairing();
        short.accessory.key.pop();
        assert_eq!(Pairing::read(&short.text()), None, "an accessory key of 31");
        let mut unopened = pairing();
        unopened.controller.key = vec![0];
        assert_eq!(
            Pairing::read(&unopened.text()),
            None,
            "a controller key of one byte"
        );
    }

    #[test]
    fn the_pairings_are_kept_beside_the_tvs_each_kind_apart() {
        let televisions = Path::new("/state/net/televisions");
        let shelves = [Shelf::HOMEKIT, Shelf::APPLE_TV].map(|shelf| shelf.beside(televisions));
        assert_eq!(
            shelves,
            [
                Path::new("/state/net/homekit"),
                Path::new("/state/net/apple-tv")
            ],
            "a folder of their own for each kind, in net's"
        );
    }

    #[test]
    fn an_accessory_is_kept_by_its_hardware_address_in_any_case() {
        let folder = Path::new("/state/net/homekit");
        for mac in [
            "02:00:00:00:A0:0F",
            "02:00:00:00:a0:0f",
            "02-00-00-00-a0-0f",
        ] {
            assert_eq!(
                file_in(folder, mac).ok(),
                Some(folder.join("02000000a00f.cred")),
                "{mac}"
            );
        }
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
        let sealed_as = |mac| Shelf::HOMEKIT.sealed_as(mac).ok();
        assert_eq!(
            sealed_as("02:00:00:00:A0:0F").as_deref(),
            Some("net-homekit-02000000a00f"),
            "a hardware address seals as its digits"
        );
        assert_ne!(
            sealed_as("02:00:00:00:a0:00"),
            sealed_as("02:00:00:00:a0:02"),
            "two accessories seal apart"
        );
        assert_eq!(
            Shelf::APPLE_TV
                .sealed_as("02:00:00:00:A0:0F")
                .ok()
                .as_deref(),
            Some("net-apple-tv-02000000a00f"),
            "an Apple TV seals apart from an accessory at the same address"
        );
    }

    #[test]
    fn what_isnt_a_hardware_address_names_no_file() {
        for mac in [
            "",
            "living-room",
            "02:00:00:00:a0",
            "02:00:00:00:a0:0g",
            "../02000000a00f",
        ] {
            assert!(
                plain(mac).is_err(),
                "{mac:?} was taken as a hardware address"
            );
            assert!(
                file_in(Path::new("/state"), mac).is_err(),
                "{mac:?} named a file"
            );
        }
    }
}
