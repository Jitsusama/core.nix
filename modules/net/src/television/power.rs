//! `home devices <name> power on|standby`: a TV's power set to stand as
//! asked, where its remote's power key only turns it either way. On is a
//! wake, which a TV on already answers at once. Standby presses the power
//! key only while the TV's own page, asked now, gives the hardware address
//! eero lists it by and says it's on; what net's record last said is
//! never trusted for this, as it's up to a minute old. A page saying
//! standby, or none at all asked twice, since Joel's Q70C answers nothing
//! in standby, presses nothing, and the answer says which it was. Another
//! box's page, or one giving no power, presses nothing and fails, as does
//! a standby asked away from home. Once the key went the page is read
//! until it stops saying on, and the ask, the press and that read are
//! taken under one turn per TV, so a second standby finds the TV gone to
//! standby and leaves it there rather than turning it back on.

use std::fs::File;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use super::apps::open::{Paged, page, paging};
use super::{
    APART, ASKED, address, again, allowed_before, away, off_home_now, on_as, pressed, said,
    television, woken, woken_line, word_for,
};
use crate::model::{Device, Network};
use crate::sources::samsung;

/// How long a TV that took its power key has to stop saying it's on.
const GOES: Duration = Duration::from_secs(10);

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
    /// The box isn't the TV: what it answered, where that wasn't a page,
    /// or none, where its page doesn't give the TV's hardware address.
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
        Paged::Otherwise(what) => return Stands::Stranger(Some(what)),
    };
    if !samsung::answered_by(&text, mac) {
        return Stands::Stranger(None);
    }
    match samsung::power(&text).as_deref() {
        Some("on") => Stands::On,
        Some("standby") => Stands::Standby,
        _ => Stands::Unpowered,
    }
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
            let Some(at) = address(device) else {
                return Ok(Came::Unaddressed.answered(device));
            };
            if off_home_now(network) {
                return Err(away(format!(
                    "{} can't be asked whether it's on",
                    device.name
                )));
            }
            let _turn = turn(mac);
            let (agent, url) = (paging(ASKED), samsung::url(&at.to_string()));
            let press = || {
                pressed(context, network, device, "power")
                    .map(drop)
                    .map_err(|failure| retried(device, failure))
            };
            Came::Stood(standby(device, mac, || page(&agent, &url), press, GOES)?)
        }
    };
    Ok(came.answered(device))
}

/// What a power set did, before it's said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Came {
    /// Its wake went, `heard` where the TV's own page then said on.
    Woke { heard: bool },
    /// Standby was asked of a TV eero gives no address, so nothing went.
    Unaddressed,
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
            Self::Unaddressed => (
                false,
                false,
                format!(
                    "eero gives {name} no address now, so it isn't on the network to be on; \
                     nothing was pressed.\n"
                ),
            ),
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

/// Standby for the TV with hardware address `mac`: `press` its power key
/// only where `ask`, its page, says it's on, then `ask` again until it
/// stops saying so, within `goes`.
fn standby(
    device: &Device,
    mac: &str,
    mut ask: impl FnMut() -> Paged,
    press: impl FnOnce() -> Result<(), Failure>,
    goes: Duration,
) -> Result<Stood, Failure> {
    let name = &device.name;
    let retry = format!("home devices {} power standby", word_for(device));
    match standing(mac, &mut ask) {
        Stands::On => {}
        Stands::Standby => return Ok(Stood::Left { heard: true }),
        Stands::Silent(_) => return Ok(Stood::Left { heard: false }),
        Stands::Stranger(what) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!("what answers at {name}'s address isn't it, so nothing was pressed"),
            )
            .because(what.map_or_else(
                || {
                    "it doesn't give the hardware address eero lists the TV by, so eero may have \
                     given the address to another box since its last read"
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
    press()?;
    if gone(Instant::now() + goes, mac, &mut ask) {
        return Ok(Stood::Pressed);
    }
    Err(Failure::new(
        Exit::TryAgain,
        format!("{name} still says it's on after its power key went"),
    )
    .because(format!(
        "its page said on for {} s after; nothing more was pressed, so asking again asks its \
         page first",
        goes.as_secs()
    ))
    .try_this(retry))
}

/// Whether the TV with hardware address `mac` stopped saying it's on
/// before `until`, `ask`ing its page at least once and about `APART`
/// after each answer that said on. Silence counts as gone, as a TV in
/// standby answers nothing.
fn gone(until: Instant, mac: &str, ask: &mut impl FnMut() -> Paged) -> bool {
    loop {
        let on = match ask() {
            Paged::Page(text) => on_as(&text, mac),
            Paged::Silent(_) | Paged::Otherwise(_) => false,
        };
        if !on {
            return true;
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        std::thread::sleep(left.min(APART));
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
/// would press it twice and turn it back on. None where no lock can be
/// had, as without `XDG_RUNTIME_DIR`, and the standby goes on unturned.
fn turn(mac: &str) -> Option<File> {
    let folder = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("net");
    std::fs::create_dir_all(&folder).ok()?;
    let file = File::create(folder.join(format!("power-{}", mac.replace(':', "")))).ok()?;
    file.lock().ok()?;
    Some(file)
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
