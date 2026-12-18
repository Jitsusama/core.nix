//! Ultraloq locks, reached straight over Bluetooth Low Energy with the
//! owner's code, so a read or a turn asks nothing of the maker's servers and
//! needs no account of theirs.
//!
//! - `wire`: the frames, their checksum and cipher, and what replies say.
//! - `curve`: the key each connection agrees before its asks.
//! - `bluez`: the connection itself, through the system's Bluetooth.
//! - `heard`: each lock's last reading, kept for the record and the rows.
//! - `history`: its own log, read back.
//!
//! A lock is known by the code kept for it: its Bluetooth address names a
//! file in net's state, sealed by systemd's credential service as a TV's
//! token is (television/kept.rs), so nothing else on the machine reads it.
//! A lock takes one connection at a time and its own Wi-Fi bridge holds it
//! now and then, so a read that can't connect says so and is asked again
//! at the next, rather than failing the record.

pub mod bluez;
pub mod curve;
pub mod heard;
pub mod history;
pub mod wire;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ring::rand::SystemRandom;

use crate::model::Lock;
use crate::television::kept::{self as sealed, Unopened};
use bluez::{Link, Unreached};
use history::{Entry, Log};
use wire::{Ask, Bolt, Code, Reply, Status, Unread};

/// The lock's service's characteristics: where its key is agreed, and
/// where its frames go and its replies come.
const AGREEING: &str = "00007221-0000-1000-8000-00805f9b34fb";
const FRAMES: &str = "00007201-0000-1000-8000-00805f9b34fb";

/// How long a scan listens for a lock that sleeps between its calls.
const HEARING: Duration = Duration::from_secs(75);

/// How long a lock may take to answer one ask: it answers within a
/// second, but a busy connection stretches it.
const ANSWER: Duration = Duration::from_secs(15);

/// How long the bolt takes to move before its status is asked again.
const SETTLING: Duration = Duration::from_secs(4);

/// How often the daemon reads each lock: a read wakes its radio, which
/// costs its batteries, and holds the connection its own bridge wants.
const EVERY: Duration = Duration::from_mins(15);

/// What a read of a lock found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// What it calls itself over Bluetooth, where `BlueZ` knows.
    pub name: Option<String>,
    pub status: Status,
    /// How many seconds it waits to lock by itself, none where it doesn't.
    pub auto_lock_s: Option<u16>,
}

/// Why a lock couldn't be read or turned.
#[derive(Debug, PartialEq, Eq)]
pub enum Failed {
    /// It couldn't be connected to.
    Unreached(Unreached),
    /// The key couldn't be agreed: its point was off the curve, or no
    /// randomness could be drawn.
    Unagreed,
    /// It refused the owner's code.
    CodeRefused,
    /// An answer couldn't be read.
    Unread(Ask, Unread),
}

impl From<Unreached> for Failed {
    fn from(unreached: Unreached) -> Failed {
        Failed::Unreached(unreached)
    }
}

/// One connection's asks, under the key it agreed.
struct Session {
    // Fields drop in this order: the replies' socket closes before the
    // connection is let go.
    replies: bluez::Notices,
    link: Link,
    key: [u8; 16],
    code: Code,
}

impl Session {
    fn open(address: &str, code: &Code) -> Result<Session, Failed> {
        let link = Link::reach(address, HEARING)?;
        let half = curve::Half::drawn(&SystemRandom::new()).ok_or(Failed::Unagreed)?;
        let key = {
            let notices = link.notices(AGREEING)?;
            link.write(AGREEING, &half.public.0, false)?;
            link.write(AGREEING, &half.public.1, false)?;
            let x = sixteen(&notices.next(ANSWER)?)?;
            let y = sixteen(&notices.next(ANSWER)?)?;
            half.agree(&x, &y).ok_or(Failed::Unagreed)?
        };
        Ok(Session {
            replies: link.notices(FRAMES)?,
            link,
            key,
            code: code.clone(),
        })
    }

    /// Asks `ask` and gives what its reply carries.
    fn ask(&self, ask: Ask) -> Result<Vec<u8>, Failed> {
        self.ask_carrying(ask, &[])
    }

    /// Writes `ask`, carrying `carried`.
    fn write(&self, ask: Ask, carried: &[u8]) -> Result<(), Failed> {
        let sealed = wire::seal(&self.key, &wire::frame_carrying(ask, &self.code, carried));
        Ok(self.link.write(FRAMES, &sealed, true)?)
    }

    /// Asks `ask` carrying `carried` and gives what its reply carries.
    fn ask_carrying(&self, ask: Ask, carried: &[u8]) -> Result<Vec<u8>, Failed> {
        self.write(ask, carried)?;
        let mut reply = Reply::default();
        while !reply.whole() {
            reply.take(&wire::open(&self.key, &self.replies.next(ANSWER)?));
        }
        match reply.carried(ask) {
            Ok(carried) => Ok(carried.to_vec()),
            Err(Unread::Refused(_)) if ask == Ask::Login => Err(Failed::CodeRefused),
            Err(unread) => Err(Failed::Unread(ask, unread)),
        }
    }

    fn read(&self) -> Result<Reading, Failed> {
        self.ask(Ask::Login)?;
        let status = wire::status(&self.ask(Ask::Status)?)
            .map_err(|unread| Failed::Unread(Ask::Status, unread))?;
        // Auto-lock is the lesser half: a lock that won't say it still
        // says where its bolt is.
        let auto_lock_s = self
            .ask(Ask::AutoLock)
            .ok()
            .and_then(|carried| wire::auto_lock(&carried).ok())
            .flatten();
        Ok(Reading {
            name: self.link.name(),
            status,
            auto_lock_s,
        })
    }

    /// Its log's newest `asked` entries, or fewer where it holds fewer.
    fn history(&self, asked: u32) -> Result<Vec<Entry>, Failed> {
        self.ask(Ask::Login)?;
        self.write(Ask::History, &history::asking(asked))?;
        let mut log = Log::new(asked);
        while !log.whole() {
            let opened = wire::open(&self.key, &self.replies.next(ANSWER)?);
            log.take(&opened)
                .map_err(|unread| Failed::Unread(Ask::History, unread))?;
        }
        Ok(log.entries)
    }

    /// Sets one of its settings, then reads it, so what's said is the
    /// lock's own word of where it stands.
    fn set(&self, setting: Setting) -> Result<Reading, Failed> {
        self.ask(Ask::Login)?;
        match setting {
            Setting::AutoLock(seconds) => {
                self.ask_carrying(Ask::SetAutoLock, &wire::auto_lock_set(seconds))?
            }
            Setting::Beeps(on) => self.ask_carrying(Ask::SetMuted, &[u8::from(!on)])?,
        };
        self.read()
    }
}

/// A lock's setting, as it's set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// How many seconds it waits to lock by itself, or that it doesn't.
    AutoLock(Option<u16>),
    /// Whether it beeps.
    Beeps(bool),
}

/// The key half a lock sends comes in one notice of sixteen bytes.
fn sixteen(notice: &[u8]) -> Result<[u8; 16], Failed> {
    notice.try_into().map_err(|_| Failed::Unagreed)
}

/// Reads the lock at `address` with the owner's `code`: its bolt, battery,
/// mode, sound and auto-lock. Nothing on the lock changes.
pub fn read(address: &str, code: &Code) -> Result<Reading, Failed> {
    Session::open(address, code)?.read()
}

/// Throws the bolt of the lock at `address`, or draws it back, then reads
/// it once the bolt has had time to move, so what's said is the lock's
/// own word of where it ended.
pub fn turn(address: &str, code: &Code, to: Bolt) -> Result<Reading, Failed> {
    let session = Session::open(address, code)?;
    session.ask(Ask::Login)?;
    session.ask(if to == Bolt::Locked {
        Ask::Lock
    } else {
        Ask::Unlock
    })?;
    std::thread::sleep(SETTLING);
    session.read()
}

/// Reads the lock at `address` now, or turns its bolt `to` first, holding
/// it while connected, and keeps what it said for the record: what it
/// read, or what it said before with why this try failed.
pub fn tried(address: &str, code: &Code, to: Option<Bolt>) -> (Lock, Option<Failed>) {
    kept_after(address, || match to {
        None => read(address, code),
        Some(to) => turn(address, code, to),
    })
}

/// Sets `setting` on the lock at `address`, holding it while connected,
/// and keeps what it said after, as `tried` keeps a read.
pub fn set(address: &str, code: &Code, setting: Setting) -> (Lock, Option<Failed>) {
    kept_after(address, || Session::open(address, code)?.set(setting))
}

/// Reads the newest `asked` entries of the log of the lock at `address`,
/// holding it while connected.
///
/// # Errors
///
/// Why it couldn't be reached or read.
pub fn history(address: &str, code: &Code, asked: u32) -> Result<Vec<Entry>, Failed> {
    let _held = heard::hold(address).ok();
    twice(|| Session::open(address, code)?.history(asked))
}

/// `once`, tried once more where the lock's radio broke the connection
/// off before it was made, since nothing was asked of it yet: it breaks
/// off a few in each dozen, as its bridge holds the radio between.
fn twice<T>(once: impl Fn() -> Result<T, Failed>) -> Result<T, Failed> {
    match once() {
        Err(Failed::Unreached(Unreached::Refused(_))) => {
            std::thread::sleep(SETTLING);
            once()
        }
        tried => tried,
    }
}

/// Makes `once` of the lock at `address`, holding it while connected, and
/// keeps what it said for the record: what it read, or what it said
/// before with why this try failed.
fn kept_after(address: &str, once: impl Fn() -> Result<Reading, Failed>) -> (Lock, Option<Failed>) {
    // One that can't be held is tried anyway: a lock busy elsewhere says
    // so itself, as a connection refused.
    let _held = heard::hold(address).ok();
    let tried = twice(once);
    let lock = heard::of(address, &tried, heard::last(address), crate::time::now());
    if let Err(error) = heard::keep(address, &lock) {
        eprintln!("net: the lock's reading couldn't be kept: {error}");
    }
    (lock, tried.err())
}

/// Reads each lock whose code is kept, now and every quarter hour, on a
/// thread of its own, since one that sleeps between its calls holds a
/// read up to a minute and a half. A read typed, or an act, reads it
/// between.
pub fn read_on_a_thread() {
    std::thread::spawn(|| {
        loop {
            for address in kept() {
                match code(&address) {
                    Ok(Some(code)) => {
                        if let (_, Some(failed)) = tried(&address, &code, None) {
                            eprintln!(
                                "net: the lock {address} wasn't read: {}",
                                heard::why(&failed)
                            );
                        }
                    }
                    Ok(None) => {}
                    Err(why) => eprintln!("net: the lock {address}'s code won't open: {why:?}"),
                }
            }
            std::thread::sleep(EVERY);
        }
    });
}

/// The folder the locks' codes are kept in, beside the TVs'.
pub fn folder() -> io::Result<PathBuf> {
    Ok(sealed::folder()?.with_file_name("locks"))
}

/// A Bluetooth address as its hex digits alone, in lowercase.
fn plain(address: &str) -> String {
    address
        .chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The name a lock's code is sealed under, so no other sealed file
/// stands in for it.
fn sealed_as(address: &str) -> String {
    format!("net-lock-{}", plain(address))
}

/// Keeps the owner's code for the lock at `address`.
pub fn keep(address: &str, code: &Code) -> io::Result<()> {
    sealed::keep_text(
        &folder()?,
        &plain(address),
        &sealed_as(address),
        code.digits(),
    )
}

/// The owner's code kept for the lock at `address`: none where none is.
pub fn code(address: &str) -> Result<Option<Code>, Unopened> {
    let file = folder()
        .map_err(Unopened::Unseen)?
        .join(format!("{}.cred", plain(address)));
    match sealed::open_text(&file, &sealed_as(address))? {
        None => Ok(None),
        Some(text) => Code::new(&text).map(Some).ok_or(Unopened::Unread),
    }
}

/// The Bluetooth addresses of the locks whose codes are kept, written as
/// `BlueZ` writes them, in the order their files sort.
pub fn kept() -> Vec<String> {
    let Ok(entries) = folder().and_then(std::fs::read_dir) else {
        return Vec::new();
    };
    let mut addresses: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stem = name.strip_suffix(".cred")?;
            address_of(stem)
        })
        .collect();
    addresses.sort();
    addresses
}

/// A Bluetooth address as typed, six pairs of hex digits each after a
/// colon, as `BlueZ` writes it, or `None` where `typed` isn't one.
#[must_use]
pub fn address(typed: &str) -> Option<String> {
    let pairs: Vec<&str> = typed.split(':').collect();
    let fits = pairs.len() == 6 && pairs.iter().all(|pair| pair.len() == 2);
    fits.then(|| address_of(&plain(typed))).flatten()
}

/// `02000000000a` as `02:00:00:00:00:0A`, or `None` where it isn't twelve
/// hex digits.
fn address_of(stem: &str) -> Option<String> {
    let fits = stem.len() == 12 && stem.bytes().all(|b| b.is_ascii_hexdigit());
    fits.then(|| {
        stem.as_bytes()
            .chunks(2)
            .map(|pair| String::from_utf8_lossy(pair).to_uppercase())
            .collect::<Vec<_>>()
            .join(":")
    })
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
