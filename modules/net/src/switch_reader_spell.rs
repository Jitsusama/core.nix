//! When the switch last answered, since when it hasn't, and how long its
//! reader has heard its pages unanswered, as the reader keeps it in its
//! state folder: each report says all three, so net tells how long a
//! silence has lasted across the reader's restarts and the machine's
//! boots, and the journal says once what mends a long one (AGENTS.md, The
//! Switch's Reader).

use std::cmp::Reverse;
use std::fs;
use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};
use terminal_kit::time::span;

use super::Kept;
use crate::model::SourceState;
use crate::record::Record;
use crate::sources::switch::{self, Report};

/// The file in the service's state folder keeping when the switch last
/// served its status and since when it hasn't, so a restart or a boot
/// goes on with the silence it's in rather than one begun at its start.
pub(super) const SPELL: &str = "spell.json";

/// The most by the wall clock between two rounds whose pages didn't answer
/// that counts as heard: the reader's rounds come 90 to 190 seconds apart,
/// and more is a suspend, a boot or a stop, which pauses the count rather
/// than adding to it, so a laptop that sleeps between sittings goes on
/// with the count it had. A round on the switch's own network not of its
/// pages, as a stranger at the address gives, more than this after the
/// last that was ends the count.
pub(super) const GAP: u64 = 5 * 60;

/// The kernel's routes, by which a round tells whether it's made on the
/// switch's own network.
const ROUTES: &str = "/proc/self/net/route";

/// The kind of link the kernel gives Ethernet and Wi-Fi alike in each
/// link's `type` (`ARPHRD_ETHER`); a tunnel's or a modem's is another.
const WIRED_OR_WIFI: u32 = 1;

/// A route the kernel refuses traffic by (`RTF_REJECT`), listed with no
/// gateway as a link's own network is.
const REFUSES: u32 = 0x200;

/// Where a round to the switch's address is made, as the kernel's routes
/// say, each with the line the journal says of it once it's so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Place {
    /// On the switch's own network: the route reaches it directly over a
    /// wired or Wi-Fi link, as at home.
    Home(String),
    /// Elsewhere, where its pages go unanswered as surely as a stopped
    /// switch's and say nothing of it.
    Away(String),
    /// Untold, as where the routes can't be read: taken as at home, as
    /// every round was before this was asked, rather than as away, which
    /// would keep a true silence from ever being told.
    Untold(String),
}

impl Place {
    /// Whether a round made here counts toward the switch's silence.
    pub(super) const fn near(&self) -> bool {
        !matches!(self, Self::Away(_))
    }

    /// What the journal says of it.
    pub(super) fn said(&self) -> &str {
        match self {
            Self::Home(said) | Self::Away(said) | Self::Untold(said) => said,
        }
    }

    /// Where a round is made, read both before and after it: away where
    /// either says so, since its asks may fail on a network gone, or not
    /// yet come, by the time it ends.
    pub(super) fn either(self, after: Self) -> Self {
        if self.near() { after } else { self }
    }
}

/// Where the routes `table`, as the kernel lists them, put a round to
/// `address`, reading a link's kind with `kind`. The route the kernel
/// would take is the narrowest holding the address, the lowest metric
/// among those as wide. It's home where that reaches the address directly,
/// with no gateway between, over a wired or Wi-Fi link, and not as a
/// default or a refusal: a tunnel's or a modem's routes have no gateway
/// either. None, as with no network at all, is away.
fn on_link(table: &str, address: &str, kind: impl Fn(&str) -> Option<u32>) -> Place {
    let host = address.split(':').next().unwrap_or(address);
    let Ok(ip) = host.parse::<Ipv4Addr>() else {
        return Place::Untold(format!(
            "{host} isn't an IPv4 address, so every round counts toward the switch's silence \
             as if made at home"
        ));
    };
    // The kernel prints each address as the four bytes it holds, read as
    // one number in the machine's own order, and a metric past 2^31 as a
    // negative one.
    let ip = u32::from_ne_bytes(ip.octets());
    let taken = table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let hex = |at: usize| u32::from_str_radix(fields.get(at)?, 16).ok();
            let (destination, gateway, flags) = (hex(1)?, hex(2)?, hex(3)?);
            let metric = fields.get(6)?.parse::<i64>().ok()?.rem_euclid(1 << 32);
            let mask = hex(7)?;
            (ip & mask == destination).then_some((
                mask.count_ones(),
                Reverse(metric),
                gateway,
                flags,
                fields[0],
            ))
        })
        .max_by_key(|(width, metric, ..)| (*width, *metric));
    let away = |why: String| {
        Place::Away(format!(
            "rounds don't count toward the switch's silence while {why}"
        ))
    };
    match taken {
        None => away(format!("no route reaches {host}")),
        Some((_, _, _, flags, _)) if flags & REFUSES != 0 => {
            away(format!("the routes refuse {host}"))
        }
        Some((_, _, gateway, ..)) if gateway != 0 => {
            away(format!("the routes reach {host} through a gateway"))
        }
        Some((0, _, _, _, link)) => {
            away(format!("the routes reach {host} only by {link}'s default"))
        }
        Some((.., link)) => match kind(link) {
            Some(WIRED_OR_WIFI) => Place::Home(format!(
                "rounds count toward the switch's silence: the routes reach {host} directly over \
                 {link}"
            )),
            Some(_) => away(format!(
                "the routes reach {host} over {link}, which isn't a wired or Wi-Fi link"
            )),
            None => Place::Untold(format!(
                "the kind of {link}, the link the routes reach {host} over, can't be read, so \
                 every round counts toward the switch's silence as if made at home"
            )),
        },
    }
}

/// Where a round to `address` is made now, as the service's routes and
/// links say.
pub(super) fn place(address: &str) -> Place {
    match fs::read_to_string(ROUTES) {
        Ok(table) => on_link(&table, address, |link| {
            // A link whose kind can't be read, as one gone since the table
            // was, tells nothing, which the place says as untold.
            fs::read_to_string(format!("/sys/class/net/{link}/type"))
                .ok()?
                .trim()
                .parse()
                .ok()
        }),
        Err(error) => Place::Untold(format!(
            "the kernel's routes can't be read ({}), so every round counts toward the switch's \
             silence as if made at home",
            error.kind()
        )),
    }
}

/// When the switch last answered, and where it isn't answering, how, since
/// which round, and how long of it the reader heard its pages unanswered,
/// as the reader keeps it between rounds and restarts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Spell {
    answered_at: Option<u64>,
    state: Option<SourceState>,
    since: Option<u64>,
    /// Whether the last round was of its pages unanswered (`switch::quiet`)
    /// on the switch's own network (`near`), and when the last such was.
    quiet: bool,
    quiet_at: Option<u64>,
    /// The seconds between two such rounds no more than a `GAP` apart,
    /// summed over this silence: the hour the concern and the journal wait.
    silent_for: u64,
    /// Whether the journal has said what mends a silence this long.
    told: bool,
}

impl Spell {
    /// The spell after a round that read `said`, and the journal's one line
    /// once the switch's pages haven't answered for `switch::SILENT_FOR`:
    /// each change of state is journalled already, so a silence that stays
    /// goes unsaid after its first round, as it did from 9 to 15 Dec. A
    /// stranger at its address or a password held back isn't one hands at
    /// the switch mend, so it's never told so, nor counted. Nor is a round
    /// made off the switch's own network, `near` false, as away, which
    /// pauses the count as a sleep does, so only rounds made at home add
    /// to the hour. A silence begins anew, its count with it, on a change
    /// of state; one kept from ahead of the clock, as one stepped back
    /// leaves it, is dated anew, and its count paused as `GAP` says.
    fn after(self, said: &Report, near: bool) -> (Self, Option<String>) {
        let now = said.read_at;
        if said.state == SourceState::Answering {
            let answered = Self {
                answered_at: Some(now),
                ..Self::default()
            };
            return (answered, None);
        }
        let fresh = self.state != Some(said.state);
        let since = self
            .since
            .filter(|since| !fresh && *since <= now)
            .unwrap_or(now);
        let quiet = switch::quiet(said);
        let here = quiet && near;
        let lately = self.quiet_at.filter(|at| *at <= now && now - at <= GAP);
        let ended = fresh || (near && !quiet && lately.is_none());
        let heard = lately.filter(|_| here && self.quiet && !fresh);
        let counted = if ended { 0 } else { self.silent_for };
        let silent_for = counted.saturating_add(heard.map_or(0, |at| now - at));
        let told = self.told && !ended;
        let due = !told && here && silent_for >= switch::SILENT_FOR;
        let last = self.answered_at.map_or_else(String::new, |at| {
            format!(", and last answered {} ago", span(now.saturating_sub(at)))
        });
        let line = due.then(|| {
            format!(
                "the switch hasn't answered for {}{last}; at home, turning it off and on at its \
                 plug mends that, as its pages can stop while it still switches",
                span(silent_for)
            )
        });
        let spell = Self {
            answered_at: self.answered_at.filter(|at| *at <= now),
            state: Some(said.state),
            since: Some(since),
            quiet: here,
            quiet_at: if here { Some(now) } else { self.quiet_at },
            silent_for,
            told: told || due,
        };
        (spell, line)
    }

    /// What of it is written down: when the switch last answered changes
    /// each round it answers, so it's written once an hour while it does,
    /// and a restart into a silence says it last answered within the hour.
    /// The count is written with its last heard round each half a `GAP`
    /// while rounds at home are heard, so a restart within half a `GAP` of
    /// the last of them, however often, goes on with all of it, the time
    /// since the write added as heard, and one later loses at most that
    /// half. The count grows only with those rounds, so it's written past
    /// them only as it ends: a switch signed out, or rounds away, write
    /// nothing past their first.
    fn kept(self) -> Self {
        Self {
            answered_at: self.answered_at.map(|at| at / switch::SILENT_FOR),
            quiet_at: self
                .quiet_at
                .filter(|_| self.quiet)
                .map(|at| at / (GAP / 2)),
            silent_for: u64::from(self.silent_for > 0),
            ..self
        }
    }

    /// What of it a power cut mustn't lose, so it's written durably: all
    /// that's kept but the half-`GAP` mark of the count, whose loss costs
    /// at most a restarted count's worth, as a lost file does.
    fn settled(self) -> Self {
        Self {
            quiet_at: None,
            ..self.kept()
        }
    }
}

/// Gives the report of a round whose pages didn't answer the hardware
/// address kept for the switch and the address read, so net can say where
/// eero lists that box when the switch has taken another address. No other
/// report holds them, as nothing else reads them.
pub(super) fn located(said: &mut Report, known: Kept<&str>, address: &str) {
    if !switch::quiet(said) {
        return;
    }
    if let Kept::Is(known) = known {
        said.hardware = Some(known.to_owned());
    }
    said.address = address.split(':').next().map(str::to_owned);
}

/// The spell as the reader holds it, and the file keeping it, written
/// where what's kept of it changes and at a restart's first round, so a
/// reader that restarts each round still counts on from the last, and
/// tried again until it's made.
pub(super) struct Spelled {
    spell: Spell,
    file: Option<Record>,
    written: Option<Spell>,
}

impl Spelled {
    /// What `file` keeps now: one missing or unreadable keeps nothing, so
    /// the reader begins the silence it finds at its first round. Run with
    /// no state folder, by hand, it keeps nothing past the run.
    pub(super) fn read(file: Option<Record>) -> Self {
        let spell = file
            .as_ref()
            // Not there, or unreadable, it holds no silence: the worst that
            // costs is one said as begun at the first round, which no
            // password or status rides on, and the journal dates anyway.
            .and_then(|file| fs::read_to_string(file.file()).ok())
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        Self {
            spell,
            file,
            written: None,
        }
    }

    /// Puts the spell after `said`, a round made on the switch's own network
    /// where `near`, on it, keeping it, and answers with what to journal.
    pub(super) fn after(&mut self, said: &mut Report, near: bool) -> Vec<String> {
        let (spell, line) = self.spell.after(said, near);
        self.spell = spell;
        said.answered_at = spell.answered_at;
        said.since = spell.since;
        // A round off the switch's own network gives no count, so net says
        // nothing of one made as the network comes up at home, whose
        // report it may take a moment later with the modem answering.
        said.silent_for = spell.since.filter(|_| near).map(|_| spell.silent_for);
        let mut journal: Vec<String> = line.into_iter().collect();
        if let Some(file) = self.file.as_mut()
            && self.written.map(Spell::kept) != Some(Spell::kept(spell))
        {
            let written = serde_json::to_string(&spell).unwrap_or_default() + "\n";
            let settled = self.written.map(Spell::settled) == Some(Spell::settled(spell));
            journal.extend(if settled {
                file.keep(&written)
            } else {
                file.keep_durably(&written)
            });
            self.written = (!file.failing()).then_some(spell);
        }
        journal
    }
}

#[cfg(test)]
#[path = "switch_reader_spell_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "switch_reader_place_tests.rs"]
mod place_tests;
