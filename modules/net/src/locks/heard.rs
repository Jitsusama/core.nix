//! Each lock's last reading, kept in a file of its own in net's runtime
//! folder, so the daemon's round, a read typed at the command line and a
//! row's act all say the same lock, whichever of them read it last. A
//! lock takes one connection at a time, so whoever reaches it holds its
//! file's lock first, and the others wait their turn rather than break
//! each other's connection.

use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use super::wire::{Battery, Bolt, Mode};
use super::{Failed, Reading, Unreached, plain};
use crate::model::Lock;

/// The folder the readings are kept in.
fn folder() -> io::Result<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(|runtime| PathBuf::from(runtime).join("net/locks"))
        .ok_or_else(|| io::Error::other("XDG_RUNTIME_DIR isn't set"))
}

/// The id the record gives the lock at `address`.
pub fn id(address: &str) -> String {
    format!("mac:{}", address.to_lowercase())
}

/// The lock at `address` as it last read, none before its first read.
pub fn last(address: &str) -> Option<Lock> {
    let file = folder().ok()?.join(format!("{}.json", plain(address)));
    // A lock never read yet has no file, so nothing is truly heard of it;
    // any other failure is said before the lock reads as unheard.
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("net: {} couldn't be read: {error}", file.display());
            return None;
        }
    };
    serde_json::from_str(&text)
        .inspect_err(|error| eprintln!("net: {} couldn't be read: {error}", file.display()))
        .ok()
}

/// Keeps `lock` as it read, replacing what was there only once it's whole.
pub fn keep(address: &str, lock: &Lock) -> io::Result<()> {
    let folder = folder()?;
    fs::create_dir_all(&folder)?;
    let file = folder.join(format!("{}.json", plain(address)));
    let fresh = file.with_extension(format!("json.{}.new", std::process::id()));
    fs::write(
        &fresh,
        serde_json::to_string(lock).map_err(io::Error::other)?,
    )?;
    fs::rename(&fresh, &file)
}

/// The lock at `address` held for one connection, let go on drop, as the
/// file's lock goes with it.
pub struct Held {
    _file: File,
}

/// Waits for the lock at `address` to be free, then holds it.
pub fn hold(address: &str) -> io::Result<Held> {
    let folder = folder()?;
    fs::create_dir_all(&folder)?;
    let file = File::create(folder.join(format!("{}.held", plain(address))))?;
    // SAFETY: the descriptor is the file's, which lives as long as `Held`.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Held { _file: file })
}

/// Why a try didn't reach a lock, in words for its row and the journal.
#[must_use]
pub fn why(failed: &Failed) -> String {
    match failed {
        Failed::Unreached(Unreached::Unheard) => "out of range, or asleep".to_owned(),
        Failed::Unreached(Unreached::Refused(words)) => format!("wouldn't connect: {words}"),
        Failed::Unreached(Unreached::Bus(words)) => {
            format!("Bluetooth couldn't be asked: {words}")
        }
        Failed::Unreached(Unreached::NotALock) => "it isn't a lock".to_owned(),
        Failed::Unreached(Unreached::Silent) => "it didn't answer in time".to_owned(),
        Failed::Unagreed => "its key couldn't be agreed".to_owned(),
        Failed::CodeRefused => "it refused the owner's code".to_owned(),
        Failed::Unread(..) => "its answer couldn't be read".to_owned(),
    }
}

/// The bolt as a person says it.
#[must_use]
pub fn bolt(bolt: Bolt) -> Option<&'static str> {
    match bolt {
        Bolt::Locked => Some("locked"),
        Bolt::Unlocked => Some("unlocked"),
        Bolt::Jammed => Some("jammed"),
        Bolt::Other(_) => None,
    }
}

fn battery(battery: Battery) -> Option<&'static str> {
    match battery {
        Battery::High => Some("high"),
        Battery::Medium => Some("medium"),
        Battery::Low => Some("low"),
        Battery::Critical => Some("critical"),
        Battery::Other(_) => None,
    }
}

fn mode(mode: Mode) -> Option<&'static str> {
    match mode {
        Mode::Normal => Some("normal"),
        Mode::Passage => Some("passage"),
        Mode::Lockout => Some("lockout"),
        Mode::Other(_) => None,
    }
}

/// The lock at `address` as a try left it at `now`: what it read, or,
/// where it failed, what it said before, kept as silent with why.
#[must_use]
pub fn of(address: &str, tried: &Result<Reading, Failed>, earlier: Option<Lock>, now: u64) -> Lock {
    let earlier = earlier.unwrap_or_else(|| Lock {
        id: id(address),
        name: address.to_uppercase(),
        answering: false,
        read_at: None,
        bolt: None,
        battery: None,
        mode: None,
        muted: None,
        auto_lock_s: None,
        reason: None,
    });
    match tried {
        Ok(reading) => Lock {
            id: id(address),
            name: reading.name.clone().unwrap_or(earlier.name),
            answering: true,
            read_at: Some(now),
            bolt: bolt(reading.status.bolt).map(Into::into),
            battery: reading.status.battery.and_then(battery).map(Into::into),
            mode: reading.status.mode.and_then(mode).map(Into::into),
            muted: reading.status.muted,
            auto_lock_s: reading.auto_lock_s,
            reason: None,
        },
        Err(failed) => Lock {
            answering: false,
            reason: Some(why(failed)),
            ..earlier
        },
    }
}

/// Every lock whose code is kept, as it last read, in the order their
/// files sort; one never read yet is said as silent, with nothing read.
#[must_use]
pub fn heard() -> Vec<Lock> {
    super::kept()
        .iter()
        .map(|address| {
            last(address).unwrap_or_else(|| Lock {
                reason: Some("not read yet".to_owned()),
                ..of(address, &Err(Failed::Unagreed), None, 0)
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
