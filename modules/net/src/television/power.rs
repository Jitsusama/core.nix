//! `home devices <name> power on|standby`: a TV's power set to stand as
//! asked, where its remote's power key only turns it either way. On is a
//! wake, which a TV on already answers at once. Standby presses the power
//! key only while the TV's own page, asked now, gives the hardware address
//! eero lists it by and says it's on; what net's record last said is
//! never trusted for this, as it's up to a minute old. A page saying
//! standby, or none at all asked twice, since Joel's Q70C answers nothing
//! in standby, presses nothing, and the answer says which it was. Another
//! box's page, one giving no power, this machine unable to ask at all, or
//! a standby asked away from home presses nothing and fails. Once the key
//! went the page is read until it says standby or is unanswered twice
//! running; anything else read then says nothing either way. The ask, the
//! press and that read are taken under one turn per TV on this machine,
//! waited for a bounded time, so a second standby finds the TV gone to
//! standby and leaves it there rather than turning it back on.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use super::apps::open::{Paged, page, paging};
use super::remote::ALLOWED;
use super::{
    APART, ASKED, again, allowed_before, away, off_home_now, on_as, pressed, reached, said,
    television, woken, woken_line, word_for,
};
use crate::model::{Device, Network};
use crate::sources::samsung;

/// How long a TV that took its power key has to stop saying it's on.
const GOES: Duration = Duration::from_secs(10);

/// How long a standby waits for another's turn on the same TV: that one
/// holds it through two asks, Allow on the TV's screen and `GOES`.
const TURNED: Duration = ALLOWED
    .saturating_add(GOES)
    .saturating_add(Duration::from_secs(10));

/// How often a standby waiting for a turn tries for it again.
const RETURNED: Duration = Duration::from_millis(200);

/// What a box at a TV's address answered where its page isn't a TV's.
pub(crate) const NOT_A_TVS: &str = "it answered a page that isn't a TV's";

/// The power a TV is set to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Power {
    /// On, by its wake, which a TV on already answers at once.
    On,
    /// Standby, by its power key, pressed while it says it's on.
    Standby,
}

impl Power {
    /// The power `word` names, as typed: only `on` and `standby`.
    fn named(word: &str) -> Option<Self> {
        match word {
            "on" => Some(Self::On),
            "standby" => Some(Self::Standby),
            _ => None,
        }
    }
}

/// What the box at a TV's address says of the TV's power.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// Its own page says it's on.
    On,
    /// Its own page says it's in standby.
    Standby,
    /// Nothing answered, asked twice: why.
    Silent(String),
    /// This machine couldn't ask: why, which says nothing of the TV.
    Unsent(String),
    /// The box isn't the TV: what it answered, where that wasn't a page
    /// or not a TV's, or none, where its page is a TV's but doesn't give
    /// the TV's hardware address, as the TV on a cable doesn't.
    Stranger(Option<String>),
    /// Its own page gives no power, or one that's neither.
    Unpowered,
}

/// What the box at the TV's address says of its power: its page, asked
/// again once where it went unanswered, is the TV's only where it gives
/// the hardware address `mac`, so a box given the address since says
/// nothing of the TV.
pub(crate) fn standing(mac: &str, ask: &mut impl FnMut() -> Paged) -> Stands {
    let paged = match ask() {
        Paged::Silent(_) => ask(),
        paged => paged,
    };
    let text = match paged {
        Paged::Page(text) => text,
        Paged::Silent(why) => return Stands::Silent(why),
        Paged::Unsent(why) => return Stands::Unsent(why),
        Paged::Otherwise(what) => return Stands::Stranger(Some(what)),
    };
    // A page that isn't a TV's is what a gateway or a printer answers on
    // the port, and says what it is; one that is a TV's but gives another
    // hardware address may be the TV on a cable, which gives only its
    // Wi-Fi one.
    if !samsung::from_a_tv(&text) {
        return Stands::Stranger(Some(NOT_A_TVS.to_owned()));
    }
    if !samsung::answered_by(&text, mac) {
        return Stands::Stranger(None);
    }
    match samsung::power(&text).as_deref() {
        Some("on") => Stands::On,
        Some("standby") => Stands::Standby,
        _ => Stands::Unpowered,
    }
}

/// What the page said after the power key went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gone {
    /// It said standby, or went unanswered twice running.
    Dark,
    /// It still said on at the last read.
    On,
    /// The last read was neither: a status, another box's page, one with
    /// no power, or one silence.
    Unknown,
}

/// Whether `error`, asking a TV's page, is this machine's own: its
/// network down or unreachable, an address it can't send from, or its
/// own refusal to connect. It says nothing of the TV, which in standby
/// lets a connection time out or goes unreachable as a host.
pub(crate) fn mine(error: &ureq::Error) -> bool {
    let ureq::Error::Io(io) = error else {
        return false;
    };
    matches!(
        io.kind(),
        ErrorKind::NetworkUnreachable
            | ErrorKind::NetworkDown
            | ErrorKind::AddrNotAvailable
            | ErrorKind::PermissionDenied
    )
}

/// What a standby came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stood {
    /// The key went, and the TV stopped saying it's on.
    Pressed,
    /// Nothing was pressed: the TV's page said standby, or, where it
    /// wasn't `heard`, nothing answered.
    Left { heard: bool },
}

/// `home devices <name> power <to>`: sets the TV's power to `to`,
/// answering `net.powered/1`. `network` is the record the TV was found
/// in, which says whether this machine is home.
pub fn power(
    context: &Context,
    network: &Network,
    device: &Device,
    to: &str,
) -> Result<(), Failure> {
    let came = set(context, network, device, to)?;
    said(
        context,
        &powered_answer(device, to, came.sent, came.heard),
        &came.line,
    )
}

/// What a power set came to.
#[derive(Debug, PartialEq, Eq)]
pub struct Set {
    /// Whether anything was sent the TV: its wake, or its power key.
    pub sent: bool,
    /// Whether the TV was heard: its own page saying on after its wake,
    /// answering on the connection its power key went over, which says
    /// it answered then, not that it took the key, or, where nothing was
    /// sent, its own page saying it's in standby.
    pub heard: bool,
    /// The line saying so, as the command says it at a terminal.
    pub line: String,
}

/// Sets the TV's power to `to`, as `power` does, answering what it came
/// to rather than saying it: for net's daemon, whose row reads it as it
/// is, where the kit keeps no answer a command writes.
pub fn set(
    context: &Context,
    network: &Network,
    device: &Device,
    to: &str,
) -> Result<Set, Failure> {
    let (power, mac) = asked(device, to, allowed_before)?;
    let came = match power {
        Power::On => Came::Woke {
            heard: woken(context, network, device)?,
        },
        Power::Standby => {
            let at = reached(device)?;
            let away = off_home_now(network);
            let _turn = if away {
                None
            } else {
                turned(context, device, mac)?
            };
            let (agent, url) = (paging(ASKED), samsung::url(&at.to_string()));
            let press = || pressed(context, network, device, "power").map(drop);
            let reading = Reading {
                away,
                goes: GOES,
                apart: APART,
            };
            Came::Stood(standby(device, mac, reading, || page(&agent, &url), press)?)
        }
    };
    Ok(came.answered(device))
}

/// What a power set did, before it's said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Came {
    /// Its wake went, `heard` where the TV's own page then said on.
    Woke { heard: bool },
    /// Standby came to this.
    Stood(Stood),
}

impl Came {
    /// What it came to for `device`: whether anything was sent, whether
    /// the TV was heard, and the line saying so. Only what the TV said
    /// is heard: a wake by its page after, a press by its connection.
    fn answered(self, device: &Device) -> Set {
        let name = terminal_kit::layout::spaced(&device.name);
        let (sent, heard, line) = match self {
            Self::Woke { heard } => (true, heard, woken_line(device, heard)),
            Self::Stood(Stood::Pressed) => (true, true, format!("{name} went to standby.\n")),
            Self::Stood(Stood::Left { heard: true }) => (
                false,
                true,
                format!("{name} says it's in standby; nothing was pressed.\n"),
            ),
            Self::Stood(Stood::Left { heard: false }) => (
                false,
                false,
                format!(
                    "{name} didn't answer, as a TV in standby doesn't; nothing was \
                     pressed.\n"
                ),
            ),
        };
        Set { sent, heard, line }
    }
}

/// The power `to` names and the hardware address of the TV it's set on,
/// refused before anything is asked where `to` isn't a power or `device`
/// isn't a TV, as `television` knows one by `allowed`.
fn asked<'a>(
    device: &'a Device,
    to: &str,
    allowed: impl Fn(&str) -> bool,
) -> Result<(Power, &'a str), Failure> {
    let power = Power::named(to).ok_or_else(|| unknown(device, to))?;
    Ok((power, television(device, allowed)?))
}

/// How a standby reads the TV: refused before asking where this machine
/// is likely `away`, then given `goes` after the key to stop saying on,
/// read about `apart` after each answer.
#[derive(Debug, Clone, Copy)]
struct Reading {
    away: bool,
    goes: Duration,
    apart: Duration,
}

/// Standby for the TV with hardware address `mac`: `press` its power key
/// only where `ask`, its page, says it's on, then `ask` again until it
/// stops saying so, as `reading` says. A failed press offers standby
/// again, never the bare key or a wake.
fn standby(
    device: &Device,
    mac: &str,
    reading: Reading,
    mut ask: impl FnMut() -> Paged,
    press: impl FnOnce() -> Result<(), Failure>,
) -> Result<Stood, Failure> {
    let name = &device.name;
    if reading.away {
        return Err(away(format!("{name} can't be asked whether it's on")));
    }
    let retry = format!("home devices {} power standby", word_for(device));
    match standing(mac, &mut ask) {
        Stands::On => {}
        Stands::Standby => return Ok(Stood::Left { heard: true }),
        Stands::Silent(_) => return Ok(Stood::Left { heard: false }),
        Stands::Unsent(why) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!("this machine couldn't ask {name} whether it's on, so nothing was pressed"),
            )
            .because(format!(
                "{why}, which is this machine's own network, not the TV staying quiet"
            ))
            .try_this(retry));
        }
        Stands::Stranger(what) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!("what answers at {name}'s address isn't it, so nothing was pressed"),
            )
            .because(what.map_or_else(
                || {
                    "it doesn't give the hardware address eero lists the TV by, so eero may have \
                     given the address to another box since its last read, or the TV is on a \
                     cable, where it gives only its Wi-Fi one"
                        .to_owned()
                },
                |what| format!("{what} where a TV gives its page, so it may be another box"),
            ))
            .try_this(retry));
        }
        Stands::Unpowered => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!("{name} doesn't say whether it's on, so nothing was pressed"),
            )
            .because("its page gives no power of on or standby, and the key turns it either way")
            .try_this(format!("home devices {}", word_for(device))));
        }
    }
    press().map_err(|failure| retried(device, failure))?;
    let said = match gone(Instant::now() + reading.goes, reading.apart, mac, &mut ask) {
        Gone::Dark => return Ok(Stood::Pressed),
        Gone::On => "its page still said on",
        Gone::Unknown => "its address gave neither on nor standby",
    };
    // A TV going dark can say it's on for a moment, and its key turns it
    // either way, so a page read again is no proof the key wasn't taken.
    Err(Failure::new(
        Exit::TryAgain,
        format!("{name} didn't say it went to standby after its power key went"),
    )
    .because(format!(
        "{said} {} s after; nothing more was pressed, and asking again presses it if its page \
         says on, so look at the TV first",
        reading.goes.as_secs()
    ))
    .try_this(retry))
}

/// What the TV with hardware address `mac` said before `until`, `ask`ing
/// its page at least once and about `apart` after each answer that
/// wasn't the last: standby, or silence twice running, as a TV in
/// standby answers nothing, is dark at once.
fn gone(until: Instant, apart: Duration, mac: &str, ask: &mut impl FnMut() -> Paged) -> Gone {
    let mut silent = false;
    loop {
        let paged = ask();
        let said = match &paged {
            Paged::Page(text) if on_as(text, mac) => Gone::On,
            Paged::Page(text)
                if samsung::answered_by(text, mac)
                    && samsung::power(text).as_deref() == Some("standby") =>
            {
                Gone::Dark
            }
            Paged::Silent(_) if silent => Gone::Dark,
            Paged::Page(_) | Paged::Silent(_) | Paged::Otherwise(_) | Paged::Unsent(_) => {
                Gone::Unknown
            }
        };
        silent = matches!(paged, Paged::Silent(_));
        if said == Gone::Dark {
            return said;
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return said;
        }
        thread::sleep(left.min(apart));
    }
}

/// A failed press as a standby offers it: asking for standby again,
/// which asks the TV's page first, where the press offered its bare power
/// key or a wake, either of which turns a TV gone to standby back on.
fn retried(device: &Device, mut failure: Failure) -> Failure {
    let standby = format!("home devices {} power standby", word_for(device));
    let offered = [
        again(device, "power"),
        format!("home devices {} wake", word_for(device)),
    ];
    failure.then = failure.then.map(|then| {
        offered
            .iter()
            .fold(then, |then, line| then.replace(line, &standby))
    });
    failure
}

/// The turn a standby takes on the TV with hardware address `mac`, held
/// while it asks, presses and reads: a second standby waits for it, then
/// finds the TV gone and presses nothing, where two reading on at once
/// would press it twice and turn it back on. It holds for this machine's
/// account alone, in `$XDG_RUNTIME_DIR/net/`: the launcher's rows run
/// this same line in net's daemon, so they take it too. A turn another
/// keeps past `TURNED` fails the standby as one still under way; one that
/// can't be had at all is said as a warning, and the standby goes on.
fn turned(context: &Context, device: &Device, mac: &str) -> Result<Option<File>, Failure> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map(|run| PathBuf::from(run).join("net"));
    let name = &device.name;
    let mut waiting = None;
    let turn = folder.map_or_else(
        || Turn::Untaken("XDG_RUNTIME_DIR isn't set".to_owned()),
        |folder| {
            turn_in(&folder, mac, Instant::now() + TURNED, || {
                let words = format!("waiting for another standby of {name} to end");
                waiting = context.wait(&words).ok();
            })
        },
    );
    if let Some(waiting) = waiting {
        let _ = match turn {
            Turn::Taken(_) => waiting.done("it ended"),
            _ => waiting.failed("it didn't end"),
        };
    }
    match turn {
        Turn::Taken(file) => Ok(Some(file)),
        Turn::Busy => Err(Failure::new(
            Exit::TryAgain,
            format!("another standby of {name} is still under way, so nothing was asked"),
        )
        .because(format!(
            "it held its turn past {} s, longer than one waits for Allow and the TV going dark",
            TURNED.as_secs()
        ))
        .try_this(format!("home devices {} power standby", word_for(device)))),
        Turn::Untaken(why) => {
            let words = format!(
                "no turn could be had on {name}, so another standby at once may press it too: \
                 {why}"
            );
            let _ = context.tell(UNTURNED_MARK, "warning", &words);
            Ok(None)
        }
    }
}

/// The mark a turn that couldn't be had is told with.
const UNTURNED_MARK: &str = "caution";

/// What trying for a turn came to.
#[derive(Debug)]
enum Turn {
    /// It's held while this file is open.
    Taken(File),
    /// Another held it until the wait ran out.
    Busy,
    /// No lock could be had at all: why.
    Untaken(String),
}

/// The turn on the TV with hardware address `mac`, as a lock on its file
/// in `folder`, tried about each `RETURNED` until `until`, `waiting`
/// called once where another holds it. The file is named by the address's
/// hex digits alone and never truncated, as another may hold it open.
fn turn_in(folder: &Path, mac: &str, until: Instant, mut waiting: impl FnMut()) -> Turn {
    let digits: String = mac.chars().filter(char::is_ascii_hexdigit).collect();
    let opened = std::fs::create_dir_all(folder).and_then(|()| {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join(format!("power-{}", digits.to_ascii_lowercase())))
    });
    let file = match opened {
        Ok(file) => file,
        Err(error) => return Turn::Untaken(error.to_string()),
    };
    let mut waited = false;
    loop {
        match file.try_lock() {
            Ok(()) => return Turn::Taken(file),
            Err(TryLockError::WouldBlock) if Instant::now() < until => {
                if !waited {
                    waiting();
                    waited = true;
                }
                thread::sleep(RETURNED.min(until.saturating_duration_since(Instant::now())));
            }
            Err(TryLockError::WouldBlock) => return Turn::Busy,
            Err(TryLockError::Error(error)) => return Turn::Untaken(error.to_string()),
        }
    }
}

/// Why `to` isn't a power a TV is set to.
fn unknown(device: &Device, to: &str) -> Failure {
    Failure::new(
        Exit::Usage,
        format!("a TV's power is on or standby, not {to}"),
    )
    .try_this(format!("home devices {} power standby", word_for(device)))
}

/// `net.powered/1`: which TV's power was set to what, whether anything
/// was sent to it (nothing is to a TV in standby already), and whether
/// the TV was heard: its own page saying on after the wake, answering on
/// the connection the key went over, or its own page saying it's in
/// standby. A wake sent to a TV eero gives no address can't be, nor a TV
/// in standby that answers nothing.
fn powered_answer(device: &Device, to: &str, sent: bool, heard: bool) -> Value {
    json!({
        "schema": "net.powered/1", "device": device.id, "power": to,
        "sent": sent, "heard": heard,
    })
}

#[cfg(test)]
#[path = "power_tests.rs"]
mod tests;
