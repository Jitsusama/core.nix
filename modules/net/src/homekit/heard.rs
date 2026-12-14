//! What the daemon reads of each accessory paired with this machine, each
//! minute: the thermostat as it is now, asked over a session verified
//! afresh, since an accessory drops one left idle. Only an accessory with
//! a pairing kept here is asked, at the address eero lists it on, so a
//! house with none paired asks nothing.
//!
//! Each pairing is opened once while the daemon runs, so the minute
//! doesn't start systemd-creds each time, and opened afresh after the
//! accessory says at verify that it no longer knows this machine, since
//! it may have been paired again; one merely off or silent keeps it. One
//! that won't open as a pairing isn't tried again until its file changes.
//! Each accessory's last reading is kept, so a minute it's silent keeps
//! what it last said with when it said it rather than dropping it from
//! the record. Each step waits `HEARD`, as long as any other source's read.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::time::SystemTime;

use serde_json::Value;

use super::kept::{self, Pairing};
use super::thermostat::Thermostat;
use super::{HEARD, read, unopened, verifying};
use crate::television::kept::Unopened;

/// What the minute's reasons call a paired accessory, which is a
/// thermostat so far.
const NAME: &str = "the thermostat";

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
    /// Each pairing that wouldn't open as one: when its file was last
    /// changed, and why.
    damaged: BTreeMap<String, (Option<SystemTime>, String)>,
}

/// Each device eero lists on with an address, by its hardware address and
/// that address; none for a record with no device list, or an empty one,
/// which is no record of who's on: a home with a thermostat paired has at
/// least it and this machine on.
fn on(eero: &Value) -> Option<Vec<(String, String)>> {
    let devices = eero
        .get("devices")?
        .as_array()
        .filter(|devices| !devices.is_empty())?;
    Some(
        devices
            .iter()
            .filter_map(|device| {
                let mac = device.get("mac")?.as_str()?;
                let address = device.get("address")?.as_str()?;
                Some((mac.to_owned(), address.to_owned()))
            })
            .collect(),
    )
}

/// This minute's ask of each paired accessory eero's record lists on,
/// through `read`, which asks the one with a hardware address at an
/// address, its pairing kept here judged by `paired`. A minute net
/// couldn't read eero's record, or read one listing no devices, asks none
/// and forgets none. One read
/// before that eero no longer lists on is said silent, keeping its last
/// reading, until its pairing is gone.
pub fn ask(
    heard: &mut Heard,
    eero: Option<&Value>,
    paired: impl Fn(&str) -> bool,
    mut read: impl FnMut(&mut Heard, &str, &str) -> Result<Reading, String>,
) -> Vec<Asked> {
    let Some(on) = eero.and_then(on) else {
        return Vec::new();
    };
    heard.last.retain(|mac, _| paired(mac));
    heard.pairings.retain(|mac, _| paired(mac));
    heard.damaged.retain(|mac, _| paired(mac));
    let listed: Vec<(String, String)> = on.into_iter().filter(|(mac, _)| paired(mac)).collect();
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
    let address: IpAddr = address
        .parse()
        .map_err(|_| format!("eero lists it at {address}, which isn't an address"))?;
    let pairing = opened(heard, mac, || changed(mac), || kept::open(mac))?;
    let mut session = match verifying(NAME, pairing, address, HEARD) {
        Ok(session) => session,
        Err(why) => {
            if why.forgot_us() {
                heard.pairings.remove(mac);
            }
            return Err(why.said(NAME).to_string());
        }
    };
    let thermostat = read(NAME, &mut session).map_err(|failure| failure.to_string())?;
    Ok(Reading {
        thermostat,
        read_at: now,
    })
}

/// The pairing for `mac`, opened by `open` once and kept in `heard`. One
/// that wouldn't open as a pairing is said so again, without opening it,
/// until its file has changed, as `changed` tells; systemd-creds not
/// answering may pass, so that's tried again the next minute.
fn opened<'a>(
    heard: &'a mut Heard,
    mac: &str,
    changed: impl FnOnce() -> Option<SystemTime>,
    open: impl FnOnce() -> Result<Option<Pairing>, Unopened>,
) -> Result<&'a Pairing, String> {
    if !heard.pairings.contains_key(mac) {
        let changed = changed();
        if let Some((at, why)) = heard.damaged.get(mac)
            && *at == changed
        {
            return Err(why.clone());
        }
        let pairing = match open() {
            Ok(Some(pairing)) => pairing,
            Ok(None) => return Err("its pairing is gone".to_owned()),
            Err(why) => {
                let said = unopened(NAME, &why).to_string();
                if matches!(why, Unopened::Unsealed | Unopened::Unread) {
                    heard
                        .damaged
                        .insert(mac.to_owned(), (changed, said.clone()));
                }
                return Err(said);
            }
        };
        heard.damaged.remove(mac);
        heard.pairings.insert(mac.to_owned(), pairing);
    }
    Ok(&heard.pairings[mac])
}

/// When the pairing file for `mac` last changed, none where it can't be
/// told.
fn changed(mac: &str) -> Option<SystemTime> {
    kept::file(mac)
        .and_then(std::fs::metadata)
        .and_then(|metadata| metadata.modified())
        .ok()
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
