//! A `HomeKit` pairing, kept sealed as a TV's token is (television/kept.rs):
//! this machine's long-term key lets anything holding it act as a paired
//! controller, so it's never written in the clear, and opens only here and
//! only for this account. Each accessory has its own file, by its hardware address,
//! and its own controller key, so forgetting one forgets nothing else.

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

/// The name the accessory with hardware address `mac` is sealed under.
fn sealed_as(mac: &str) -> io::Result<String> {
    Ok(format!("net-homekit-{}", plain(mac)?))
}

/// The folder the pairings are kept in, beside the TVs'.
pub fn folder() -> io::Result<PathBuf> {
    kept::folder().map(|televisions| beside(&televisions))
}

/// The pairings' folder beside the TVs' folder `televisions`.
fn beside(televisions: &Path) -> PathBuf {
    televisions.with_file_name("homekit")
}

/// The file the accessory with hardware address `mac` is kept in.
pub fn file(mac: &str) -> io::Result<PathBuf> {
    file_in(&folder()?, mac)
}

/// The file the accessory with hardware address `mac` is kept in, in
/// `folder`.
fn file_in(folder: &Path, mac: &str) -> io::Result<PathBuf> {
    Ok(folder.join(format!("{}.cred", plain(mac)?)))
}

/// The pairing kept for the accessory with hardware address `mac`, none
/// where it was never paired.
pub fn open(mac: &str) -> Result<Option<Pairing>, Unopened> {
    let file = file(mac).map_err(Unopened::Unseen)?;
    let name = sealed_as(mac).map_err(Unopened::Unseen)?;
    match kept::open_text(&file, &name)? {
        None => Ok(None),
        Some(text) => Pairing::read(text.trim()).map(Some).ok_or(Unopened::Unread),
    }
}

/// Whether a pairing with the accessory with hardware address `mac` could
/// be kept now, asked before pairing, since only its screen undoes one.
pub fn can_keep(mac: &str) -> io::Result<()> {
    kept::can_keep(&folder()?, &plain(mac)?, &sealed_as(mac)?)
}

/// Keeps `pairing` for the accessory with hardware address `mac`.
pub fn keep(mac: &str, pairing: &Pairing) -> io::Result<()> {
    kept::keep_text(&folder()?, &plain(mac)?, &sealed_as(mac)?, &pairing.text())
}

/// Forgets the pairing kept for the accessory with hardware address
/// `mac`, answering whether there was one.
pub fn forget(mac: &str) -> io::Result<bool> {
    match std::fs::remove_file(file(mac)?) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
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
    fn the_pairings_are_kept_beside_the_tvs() {
        assert_eq!(
            beside(Path::new("/state/net/televisions")),
            Path::new("/state/net/homekit"),
            "a folder of their own, in net's"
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
        assert_eq!(
            sealed_as("02:00:00:00:A0:0F").ok().as_deref(),
            Some("net-homekit-02000000a00f"),
            "a hardware address seals as its digits"
        );
        assert_ne!(
            sealed_as("02:00:00:00:a0:00").ok(),
            sealed_as("02:00:00:00:a0:02").ok(),
            "two accessories seal apart"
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
