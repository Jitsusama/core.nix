//! When the switch last answered, since when it hasn't, and how long its
//! reader has heard its pages unanswered, as the reader keeps it in its
//! state folder: each report says all three, so net tells how long a
//! silence has lasted across the reader's restarts and the machine's
//! boots, and the journal says once what mends a long one (AGENTS.md, The
//! Switch's Reader).

use std::cmp::Reverse;
use std::fs;
use std::io;
use std::net::Ipv4Addr;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::error::Category;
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
/// link's `type` (`ARPHRD_ETHER`), and bridges, bonds, VLANs, macvlans,
/// veths and taps beside them; a tunnel's or a modem's is another.
const WIRED_OR_WIFI: u32 = 1;

/// Where the service reads each link: its `type`, its `device` and the
/// links it stands on.
const LINKS: &str = "/sys/class/net";

/// How many links deep one may stand on another, as a VLAN on a bond on
/// two cards does: the kernel's own bound on nesting them.
const NESTED: usize = 8;

/// The kinds of link, as a link's `uevent` names them (`DEVTYPE`), that
/// carry another network than any card they stand on, a tunnel's: a VXLAN.
/// Every other link is looked under, since the kernel names only some
/// kinds, and a kind not named here is taken as one that carries its
/// card's network, as every link was taken before. A `MACsec` link is
/// looked under too: it carries its card's own network, sealed, which a
/// switch on that network may be reached over, and home is the side a
/// link can't be told on.
const TUNNELS: [&str; 1] = ["vxlan"];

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

/// Where the last round was made, as the journal was last told it.
#[derive(Debug, Default)]
pub(super) struct Placed(Option<Place>);

impl Placed {
    /// Takes a round read `before` and `after` it as made where either
    /// says, answering whether it counts toward the switch's silence and
    /// what to journal: where it's made, at the first round and at each
    /// change, so a count that doesn't grow at home can be told why.
    pub(super) fn after(&mut self, before: Place, after: Place) -> (bool, Option<String>) {
        let place = before.either(after);
        let near = place.near();
        let said = (self.0.as_ref() != Some(&place)).then(|| place.said().to_owned());
        self.0 = Some(place);
        (near, said)
    }
}

/// Where the routes `table`, as the kernel lists them, put a round to
/// `address`, reading a link's kind with `kind`. The route the kernel
/// would take is the narrowest holding the address, the lowest metric
/// among those as wide. It's home where that reaches the address directly,
/// with no gateway between, over a wired or Wi-Fi card or a link standing
/// on one, and not as a default, a refusal or a route with no link, as a
/// blackhole's: a tunnel's, a modem's or a container's bridge's routes have
/// no gateway either. None, as with no network at all, is away.
fn on_link(table: &str, address: &str, kind: impl Fn(&str) -> Option<Link>) -> Place {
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
    match taken {
        None => away_while(&format!("no route reaches {host}")),
        Some((_, _, _, flags, _)) if flags & REFUSES != 0 => {
            away_while(&format!("the routes refuse {host}"))
        }
        // The kernel lists a route on no link as `*`: a blackhole, which
        // drops what's sent, or a throw, which hands it to a later rule's
        // table. The reader reads the main table alone and can't tell the
        // two apart, so it takes the commoner, as nothing core lays a throw
        // or a rule after main.
        Some((.., "*")) => away_while(&format!(
            "the routes list {host} on no link, as a blackhole is"
        )),
        Some((_, _, gateway, ..)) if gateway != 0 => {
            away_while(&format!("the routes reach {host} through a gateway"))
        }
        Some((0, _, _, _, link)) => {
            away_while(&format!("the routes reach {host} only by {link}'s default"))
        }
        Some((.., link)) => reached_over(host, link, kind(link)),
    }
}

/// Away, rounds not counting while `why` holds.
fn away_while(why: &str) -> Place {
    Place::Away(format!(
        "rounds don't count toward the switch's silence while {why}"
    ))
}

/// Where a round to `host` is, the routes reaching it directly over
/// `link`, of the kind `found` says, or none where it can't be read: home
/// over a wired or Wi-Fi card or a link standing on one alone.
fn reached_over(host: &str, link: &str, found: Option<Link>) -> Place {
    match found {
        Some(Link {
            kind: WIRED_OR_WIFI,
            under: Under::Card,
        }) => Place::Home(format!(
            "rounds count toward the switch's silence: the routes reach {host} directly over \
             {link}"
        )),
        Some(Link {
            kind: WIRED_OR_WIFI,
            under: Under::Over(card),
        }) => Place::Home(format!(
            "rounds count toward the switch's silence: the routes reach {host} directly over \
             {link}, which stands on {card}"
        )),
        Some(Link {
            kind: WIRED_OR_WIFI,
            under: Under::Made,
        }) => away_while(&format!(
            "the routes reach {host} over {link}, with no card among the links the kernel \
             lists beneath it, as a container's bridge, a veth or a tap has"
        )),
        Some(Link {
            kind: WIRED_OR_WIFI,
            under:
                Under::Tunnel {
                    sort,
                    link: beneath,
                },
        }) if beneath == link => away_while(&format!(
            "the routes reach {host} over {link}, which carries a {sort} tunnel's network \
             rather than a card's"
        )),
        Some(Link {
            kind: WIRED_OR_WIFI,
            under:
                Under::Tunnel {
                    sort,
                    link: beneath,
                },
        }) => away_while(&format!(
            "the routes reach {host} over {link}, which stands on no card but on {beneath}, \
             a {sort} tunnel, so carries the tunnel's network"
        )),
        Some(Link {
            kind: WIRED_OR_WIFI,
            under: Under::Unread(what),
        }) => Place::Untold(format!(
            "what {link}, the link the routes reach {host} over, stands on can't be read \
             ({what}), so every round counts toward the switch's silence as if made at home"
        )),
        None => Place::Untold(format!(
            "the kind of {link}, the link the routes reach {host} over, can't be read, so \
             every round counts toward the switch's silence as if made at home"
        )),
        Some(_) => away_while(&format!(
            "the routes reach {host} over {link}, which isn't a wired or Wi-Fi link"
        )),
    }
}

/// A link as the kernel says it: its `type`, and what it stands on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Link {
    kind: u32,
    under: Under,
}

/// What a link stands on. A wired or Wi-Fi card has a device of its own;
/// a bridge, a bond, a VLAN or a macvlan has none, but stands on the links
/// the kernel lists beside it as its lowers, a card among them where it
/// carries a card's traffic; a container's bridge, a veth or a tap stands
/// on no card, and a VXLAN carries a tunnel's network rather than one of
/// a card it stands on, as does a link with a tunnel and no card beneath
/// it, though their type is the same.
/// A link whose card the kernel doesn't list, as a macvlan whose card is
/// in another namespace or an Open vSwitch bridge's own port, reads as one
/// on none.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Under {
    Card,
    /// The card beneath it, by name.
    Over(String),
    Made,
    /// A tunnel, or a link with a tunnel and no card beneath it: the kind
    /// the tunnel's uevent names, and the tunnel's own name, so a line
    /// says which link beneath to look at.
    Tunnel {
        sort: String,
        link: String,
    },
    /// What couldn't be read, and why.
    Unread(String),
}

/// The link `link` among the links under `root`, as `/sys/class/net`
/// lists them; none where its kind can't be read, as for one gone since
/// the routes were.
fn link_in(root: &Path, link: &str) -> Option<Link> {
    // A kind that can't be read tells nothing, which the place says as
    // untold.
    let kind = fs::read_to_string(root.join(link).join("type"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(Link {
        kind,
        under: under(root, link, NESTED),
    })
}

/// What the link `link` under `root` stands on, looking `depth` links down
/// at most: a card where it has a device, a tunnel where its uevent names
/// it one, the first card by name among its lowers where one is, the
/// first tunnel by name where one is beneath it and no card, and none
/// where nothing is; but what can't be read outweighs a tunnel, since a
/// link that can't be told counts as home.
/// What can't be read is said rather than guessed, since a link gone
/// between two reads leaves its folder gone too; but a lower gone since
/// the listing is no lower, as it can no longer be a card beneath.
fn under(root: &Path, link: &str, depth: usize) -> Under {
    let folder = root.join(link);
    match fs::symlink_metadata(folder.join("device")) {
        Ok(_) => return Under::Card,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Under::Unread(format!("{link}'s device, {}", error.kind())),
    }
    match fs::read_to_string(folder.join("uevent")) {
        Ok(uevent) => {
            if let Some(sort) = tunnel(&uevent) {
                return Under::Tunnel {
                    sort: sort.to_owned(),
                    link: link.to_owned(),
                };
            }
        }
        Err(error) => return Under::Unread(format!("{link}'s uevent, {}", error.kind())),
    }
    let listed = match lowers(&folder) {
        Ok(listed) => listed,
        Err(why) => return Under::Unread(format!("{link}'s {why}")),
    };
    let (mut unread, mut tunneled) = (None, None);
    for lower in listed {
        let beneath = if depth == 0 {
            Under::Unread(format!("the links beneath {link}, nested past {NESTED}"))
        } else if fs::symlink_metadata(root.join(&lower))
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            continue;
        } else {
            under(root, &lower, depth - 1)
        };
        match beneath {
            Under::Card => return Under::Over(lower),
            Under::Over(card) => return Under::Over(card),
            Under::Made => {}
            // A tunnel beneath carries no card's network up, so a bridge
            // with a tunnel and no card beneath carries a tunnel's, said
            // as the tunnel, whatever made links sit beside it.
            found @ Under::Tunnel { .. } => tunneled = tunneled.or(Some(found)),
            Under::Unread(why) => unread = unread.or(Some(why)),
        }
    }
    match (unread, tunneled) {
        (Some(why), _) => Under::Unread(why),
        (None, Some(found)) => found,
        (None, None) => Under::Made,
    }
}

/// The tunnel a link's `uevent` names it, a VXLAN, or none.
fn tunnel(uevent: &str) -> Option<&str> {
    uevent
        .lines()
        .filter_map(|line| line.strip_prefix("DEVTYPE="))
        .map(str::trim)
        .find(|sort| TUNNELS.contains(sort))
}

/// The links the kernel lists beneath the link whose folder is `folder`,
/// as its `lower_` entries, sorted by name; or what of the folder can't be
/// read, and why, as one of its entries or a name that isn't UTF-8, which
/// could be the card's.
fn lowers(folder: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("folder, {}", error.kind()))?;
    let mut names = Vec::new();
    for entry in entries {
        let name = entry
            .map_err(|error| format!("entries, {}", error.kind()))?
            .file_name();
        match name.to_str() {
            Some(name) => names.extend(name.strip_prefix("lower_").map(str::to_owned)),
            None if name.as_encoded_bytes().starts_with(b"lower_") => {
                return Err("entries, a link beneath named in bytes that aren't UTF-8".to_owned());
            }
            None => {}
        }
    }
    names.sort();
    Ok(names)
}

/// Where a round to `address` is made now, as the service's routes and
/// links say.
pub(super) fn place(address: &str) -> Place {
    placed(fs::read_to_string(ROUTES), address, |link| {
        link_in(Path::new(LINKS), link)
    })
}

/// Where the routes `read`, or why they couldn't be, put a round to
/// `address`, reading each link with `link`.
fn placed(read: io::Result<String>, address: &str, link: impl Fn(&str) -> Option<Link>) -> Place {
    match read {
        Ok(table) => on_link(&table, address, link),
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
    unread: Option<String>,
}

impl Spelled {
    /// What `file` keeps now, as `spell_in` reads it, so the reader begins
    /// the silence it finds at its first round. Run with no state folder,
    /// by hand, it keeps nothing past the run.
    pub(super) fn read(file: Option<Record>) -> Self {
        let (spell, unread) = file
            .as_ref()
            .map_or((Spell::default(), None), |file| spell_in(file.file()));
        Self {
            spell,
            file,
            written: None,
            unread,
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
        let mut journal: Vec<String> = self.unread.take().into_iter().chain(line).collect();
        if let Some(file) = self.file.as_mut()
            && self.written.map(Spell::kept) != Some(Spell::kept(spell))
        {
            let written = serde_json::to_string(&spell).unwrap_or_default() + "\n";
            // Each write replaces the one file, so each goes onto the disk
            // whole: a power cut just after a plain one could leave it empty,
            // losing the count, when it began and whether it was told.
            journal.extend(file.keep_durably(&written));
            self.written = (!file.failing()).then_some(spell);
        }
        journal
    }
}

/// The spell kept at `path`, and what to say once of a file there that
/// holds none. Missing, it holds no silence and says nothing, as at a first
/// run. There but unreadable or not a spell, as a power cut can leave it,
/// it holds none either, and is said at the first round with why, so
/// whoever reads why a silence began anew learns it: serde's kind of
/// failure and where, never the file's words, which could carry lines of
/// their own into the journal.
fn spell_in(path: &Path) -> (Spell, Option<String>) {
    let anew = |why: String| {
        let said = format!(
            "{} can't be read as a spell ({why}), so the switch's silence is counted anew \
             from this round",
            path.display()
        );
        (Spell::default(), Some(said))
    };
    match fs::read_to_string(path) {
        // No file is a first run's, which has no silence to go on with.
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Spell::default(), None),
        Err(error) => anew(error.kind().to_string()),
        Ok(said) => serde_json::from_str(&said).map_or_else(
            |error| {
                let kind = match error.classify() {
                    Category::Eof => "it ends short",
                    Category::Syntax => "it isn't JSON",
                    Category::Data => "it isn't a spell's shape",
                    Category::Io => "it can't be read",
                };
                anew(format!(
                    "{kind} at line {}, column {}",
                    error.line(),
                    error.column()
                ))
            },
            |spell| (spell, None),
        ),
    }
}

#[cfg(test)]
#[path = "switch_reader_spell_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "switch_reader_spell_file_tests.rs"]
mod file_tests;

#[cfg(test)]
#[path = "switch_reader_place_tests.rs"]
mod place_tests;
