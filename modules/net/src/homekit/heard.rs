//! What the daemon reads of each accessory paired with this machine, each
//! minute: the thermostat as it is now, asked over a session verified
//! afresh, since an accessory drops one left idle. Only an accessory with
//! a pairing kept here is asked, at the address eero lists it on, so a
//! house with none paired asks nothing.
//!
//! Each pairing is opened once while the daemon runs, so the minute
//! doesn't start systemd-creds each time, and each accessory's last
//! reading is kept, so a minute it's silent keeps what it last said with
//! when it said it rather than dropping it from the record.

use std::collections::BTreeMap;
use std::net::IpAddr;

use serde_json::Value;

use super::kept::{self, Pairing};
use super::thermostat::Thermostat;
use super::{read, unopened, verified};

/// A thermostat's figures and when they were read.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub thermostat: Thermostat,
    pub read_at: u64,
}

/// One paired accessory asked this minute: what it said, or why it said
/// nothing, beside its last reading when it has given one.
#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub mac: String,
    pub now: Result<Reading, String>,
    pub earlier: Option<Reading>,
}

/// What the daemon keeps of the paired accessories while it runs.
#[derive(Default)]
pub struct Heard {
    pairings: BTreeMap<String, Pairing>,
    last: BTreeMap<String, Reading>,
}

/// Each device eero lists on with an address, by its hardware address and
/// that address.
fn on(eero: &Value) -> Vec<(String, String)> {
    eero.get("devices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|device| {
            let mac = device.get("mac")?.as_str()?;
            let address = device.get("address")?.as_str()?;
            Some((mac.to_owned(), address.to_owned()))
        })
        .collect()
}

/// This minute's ask of each paired accessory eero's record lists on,
/// through `read`, which asks the one with a hardware address at an
/// address, its pairing kept here judged by `paired`. A minute net
/// couldn't read eero's record asks none and forgets none. One read
/// before that eero no longer lists on is said silent, keeping its last
/// reading, until its pairing is gone.
pub fn ask(
    heard: &mut Heard,
    eero: Option<&Value>,
    paired: impl Fn(&str) -> bool,
    mut read: impl FnMut(&mut Heard, &str, &str) -> Result<Reading, String>,
) -> Vec<Asked> {
    let Some(eero) = eero else {
        return Vec::new();
    };
    heard.last.retain(|mac, _| paired(mac));
    heard.pairings.retain(|mac, _| paired(mac));
    let listed: Vec<(String, String)> = on(eero)
        .into_iter()
        .filter(|(mac, _)| paired(mac))
        .collect();
    let mut asked: Vec<Asked> = listed
        .iter()
        .map(|(mac, address)| {
            let now = read(heard, mac, address);
            if let Ok(reading) = &now {
                heard.last.insert(mac.clone(), reading.clone());
            }
            Asked {
                mac: mac.clone(),
                earlier: heard.last.get(mac).cloned(),
                now,
            }
        })
        .collect();
    asked.extend(
        heard
            .last
            .iter()
            .filter(|(mac, _)| !listed.iter().any(|(listed, _)| listed == *mac))
            .map(|(mac, reading)| Asked {
                mac: mac.clone(),
                now: Err("eero doesn't list it on the network now".to_owned()),
                earlier: Some(reading.clone()),
            }),
    );
    asked
}

/// Whether a pairing is kept here for the accessory with hardware address
/// `mac`.
pub fn paired(mac: &str) -> bool {
    kept::file(mac).is_ok_and(|file| file.exists())
}

/// The thermostat with hardware address `mac` as it says it is now, at
/// `address`, read at `now`; its pairing opened once and kept in `heard`.
pub fn read_now(heard: &mut Heard, mac: &str, address: &str, now: u64) -> Result<Reading, String> {
    const NAME: &str = "the thermostat";
    let address: IpAddr = address
        .parse()
        .map_err(|_| format!("eero lists it at {address}, which isn't an address"))?;
    if !heard.pairings.contains_key(mac) {
        let pairing = kept::open(mac)
            .map_err(|why| unopened(NAME, &why).to_string())?
            .ok_or_else(|| "its pairing is gone".to_owned())?;
        heard.pairings.insert(mac.to_owned(), pairing);
    }
    let pairing = &heard.pairings[mac];
    let mut session = verified(NAME, pairing, address).map_err(|failure| failure.to_string())?;
    let thermostat = read(NAME, &mut session).map_err(|failure| failure.to_string())?;
    Ok(Reading {
        thermostat,
        read_at: now,
    })
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
