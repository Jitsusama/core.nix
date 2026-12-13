//! Machines made from offers. A node makes one only for a start that says
//! it may cost money and that no machine of the realm takes, asking the
//! provider's program `PROGRAM make SHAPE --lasting SECONDS`. The program
//! is told who asked for it in [`ASKER`], and refuses whoever it doesn't
//! serve by failing. It makes it, writes one JSON line saying where it is
//! (`place`, as `--via PROGRAM:PLACE` names it), the name its node will
//! say for itself (`machine`) and when it ends (`until`), and exits.
//!
//! Every machine made has an end: the provider ends it by `until` whatever
//! else happens, and the node releases it sooner once its work is done.
//! Each make and release is kept, a JSON line each, in the node's book
//! ([`Book`]), so what was made, for how long and at what rate can always
//! be read back and summed.
//!
//! Long because its tests, nearly half of it, walk each way the book and
//! the rooms' list are kept and read back: grants, rooms named and
//! taken out, lines kept at once, restarts, releases, a line cut short
//! and a book that changes between reads.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::offer::{Costs, Offer};

/// How long a program has to make a machine: a provider makes one in
/// seconds, and a minute or two when it is busy.
const MADE_WITHIN: Duration = Duration::from_secs(5 * 60);

/// The variable a provider's program reads who asked for the machine in:
/// the address of a session the node proved asks, [`PERSON`] for the
/// person's own login, and [`UNKNOWN`] for anything else, which a
/// provider serving only some should refuse.
pub const ASKER: &str = "MYCELIUM_ASKER";

/// What [`ASKER`] says for the person's own login.
pub const PERSON: &str = "person";

/// What [`ASKER`] says where who asked can't be told.
pub const UNKNOWN: &str = "unknown";

/// A machine a provider made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    /// The program that made it.
    pub provider: String,
    /// Its shape, as offered.
    pub shape: String,
    /// Where it is, in the program's own words, as `--via` takes it.
    pub place: String,
    /// The name its node will say for itself once it links.
    pub machine: String,
    /// When it ends, whatever else happens.
    pub until: jiff::Timestamp,
    /// What it costs while it lives, as offered.
    pub costs: Costs,
    /// Who its make was told asked ([`ASKER`]), for whom alone, and the
    /// person, it is booked. A machine kept before makes said so has none,
    /// and is read as an agent's whose asker is unknown, as [`UNKNOWN`]
    /// is, so neither the person's work nor any one agent's is placed
    /// there but as to a room made for agents, which takes every agent's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
    /// How many sessions its offer promised it holds at most, for as long
    /// as its own configuration says none, so a provider can cap the
    /// machines it makes without changing what they run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions_at_most: Option<u32>,
    /// The networks it reaches and the taints it carries as its offer
    /// declared them, kept as its maker's word, which placement holds it
    /// to whatever the machine says of itself later ([`Marks`]). A make
    /// kept before makes said them, or whose offer declared nothing, marks
    /// nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<Marks>,
}

/// What a machine's maker says it reaches and refuses: an offer's
/// declared `reach` and `taints` as a make keeps them, or what the
/// person's configuration says of a machine dialled `--via` with
/// `--via-marks`. Only the maker's word gives a machine a network such
/// as `world`, since one a machine could claim of itself would draw the
/// cells that need it onto ground it chose.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marks {
    /// The networks it reaches.
    #[serde(default)]
    pub reach: Vec<String>,
    /// The taints it carries.
    #[serde(default)]
    pub taints: Vec<crate::declared::Taint>,
}

/// What the person's configuration says of a machine dialled `--via`,
/// which no make's line keeps: its marks, and what an hour of it costs
/// where the budget is to count it, as it counts the machines made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Via {
    /// What it reaches and refuses.
    pub marks: Marks,
    /// What it costs while it lives, if the budget counts it.
    pub costs: Option<Costs>,
}

/// A `--via-marks` word's MARKS as written: a make line's marks, and the
/// costs an offer says, if any.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ViaSaid {
    #[serde(default)]
    reach: Vec<String>,
    #[serde(default)]
    taints: Vec<crate::declared::Taint>,
    #[serde(default)]
    costs: Option<Costs>,
}

impl Via {
    /// A `--via-marks` word, `PLACE=MARKS`, MARKS being JSON in the shape
    /// a make's line keeps them, with `costs` in an offer's shape beside
    /// them where it costs anything to count, as the place and what it
    /// says.
    ///
    /// # Errors
    ///
    /// When it has no `=`, names no place, or its marks or costs don't
    /// read, saying which.
    pub fn of(said: &str) -> Result<(String, Self), String> {
        let (place, marks) = said
            .split_once('=')
            .filter(|(place, _)| !place.is_empty())
            .ok_or_else(|| {
                format!(
                    "{said} isn't a place and its marks, written PLACE=MARKS, such as \
                     sandbox-1={{\"reach\":[\"world\"]}}"
                )
            })?;
        let said: ViaSaid = crate::declared::whole(|| serde_json::from_str(marks))
            .map_err(|error| format!("the marks of {place} don't read: {error}"))?;
        if let Some(why) = said.costs.as_ref().and_then(Costs::unsound) {
            return Err(format!("the costs of {place} don't read: {why}"));
        }
        let marks = Marks {
            reach: said.reach,
            taints: said.taints,
        };
        let via = Self {
            marks,
            costs: said.costs,
        };
        Ok((place.to_owned(), via))
    }
}

/// What a program says it made.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    place: String,
    machine: String,
    until: jiff::Timestamp,
}

/// Asks `offer`'s program to make a machine of its shape, to live
/// `lasting`, for `asker`, as [`ASKER`] says it.
///
/// # Errors
///
/// When it can't be run, ends with a failure or not within
/// [`MADE_WITHIN`], or says something other than what it made, saying
/// which.
pub async fn make(offer: &Offer, lasting: Duration, asker: &str) -> Result<Made, String> {
    let program = &offer.provider;
    let mut command = tokio::process::Command::new(program);
    command
        .args(["make", &offer.shape, "--lasting"])
        .arg(lasting.as_secs().to_string())
        .env(ASKER, asker)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(MADE_WITHIN, command.output())
        .await
        .map_err(|_| {
            format!(
                "{program} make {} said nothing within {}s",
                offer.shape,
                MADE_WITHIN.as_secs()
            )
        })?
        .map_err(|error| format!("{program} make couldn't run: {error}"))?;
    if !ran.status.success() {
        let said = String::from_utf8_lossy(&ran.stderr);
        return Err(format!(
            "{program} make {} ended {}: {}",
            offer.shape,
            ran.status,
            said.trim()
        ));
    }
    let text = String::from_utf8_lossy(&ran.stdout);
    let said: Said = serde_json::from_str(text.trim()).map_err(|error| {
        format!(
            "{program} make {} said {}, which isn't what it made: {error}",
            offer.shape,
            text.trim()
        )
    })?;
    Ok(Made {
        provider: program.clone(),
        shape: offer.shape.clone(),
        place: said.place,
        machine: said.machine,
        until: said.until,
        costs: offer.costs.clone(),
        asker: Some(asker.to_owned()),
        sessions_at_most: offer
            .facts
            .declared
            .as_ref()
            .and_then(|declared| declared.sessions_at_most),
        marks: offer.facts.declared.as_ref().map(|declared| Marks {
            reach: declared.reach.clone(),
            taints: declared.taints.clone(),
        }),
    })
}

/// How long a program has to start a machine it stopped: on 1 December
/// a provider's first answer came 116 to 148 seconds after it was asked
/// (PUR3W9 dddf411b).
const STARTED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// Asks `program` to start again the machine at `place`, which it
/// stopped and still keeps, for `asker`, as [`ASKER`] says it.
///
/// # Errors
///
/// When it can't be run, or ends with a failure or not within
/// [`STARTED_WITHIN`], saying which, in the program's own words where
/// it refused: a provider starts one only for whom it serves.
pub async fn start_again(program: &str, place: &str, asker: &str) -> Result<(), String> {
    let mut command = tokio::process::Command::new(program);
    command
        .args(["start", place])
        .env(ASKER, asker)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(STARTED_WITHIN, command.output())
        .await
        .map_err(|_| {
            format!(
                "{program} start {place} said nothing within {}s",
                STARTED_WITHIN.as_secs()
            )
        })?
        .map_err(|error| format!("{program} start couldn't run: {error}"))?;
    if ran.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    Err(format!(
        "{program} start {place} ended {}: {}",
        ran.status,
        said.trim()
    ))
}

/// The file beside the book that holds the person's grants.
pub const GRANTS: &str = "grants.json";

/// The file beside the book that names the machines made for agents to
/// share ([`Book::agent_rooms`]).
pub const AGENT_ROOMS: &str = "agent-rooms";

/// The file beside the rooms file held while it is written again, so two
/// changes at once never lose one.
const ROOMS_LOCK: &str = "agent-rooms.lock";

/// The person's word that a session may have machines made and placed for
/// it as though the person asked, until `until`: its makes are told to
/// the provider as [`PERSON`] and booked for the person, so the person's
/// own starts may use them. It changes only who a machine is for; the
/// session's own fence still holds its work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    /// The session granted, by its mesh address.
    pub address: String,
    /// The person's words granting it, as said.
    pub said: String,
    /// When they said them.
    pub at: jiff::Timestamp,
    /// When the grant ends.
    pub until: jiff::Timestamp,
}

/// Where a node keeps each make and release, a JSON line each, newest
/// last. Every realm's node on a machine keeps the same book, so each
/// make names the realm whose node made it.
#[derive(Debug, Clone)]
pub struct Book {
    path: PathBuf,
    realm: Option<String>,
    /// Why the rooms file last couldn't be read, if it couldn't, so the
    /// journal says so once each time that changes, not on every read.
    rooms_unread: Arc<Mutex<Option<String>>>,
    /// The ends last read, with the file as it was then, so the book is
    /// read again only once it changes, and the journal says once each
    /// time that changes why the book can't say every end.
    ends_read: Arc<Mutex<Option<EndsRead>>>,
}

/// The ends last read, with the stamp the book had as they were read;
/// none where its stamp couldn't be taken, or the book couldn't be read,
/// so they're read again.
type EndsRead = (Option<Stamp>, Ends);

/// A file as its metadata tells it apart from itself once changed: its
/// inode, its length, when it was last written, and when its inode last
/// changed, as a change of who may read it does, to the nanosecond.
type Stamp = (u64, u64, std::time::SystemTime, i64, i64);

/// The stamp `file` has now.
fn stamp(file: &std::fs::Metadata) -> Option<Stamp> {
    Some((
        file.ino(),
        file.len(),
        file.modified().ok()?,
        file.ctime(),
        file.ctime_nsec(),
    ))
}

/// When each machine this realm's node made ends, as the book stands by
/// it, and whose make may be missing from them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ends {
    /// Each machine's end, its newest make's.
    pub until: BTreeMap<String, jiff::Timestamp>,
    /// The machines whose make may be missing from them, and why.
    pub doubt: Doubt,
}

/// Whose make a book may have lost, as what is left of the lines it
/// couldn't read says, each maybe a make cut short by a crash.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Doubt {
    /// Nobody's: it read whole, or every line it couldn't read was a
    /// release or another realm's, which hide no make of its own.
    #[default]
    None,
    /// Only these machines': what is left of a line still names the
    /// machine it made, and no line kept after it made that machine again
    /// or released it where it was made.
    Of {
        /// The machines in doubt, each with the places its makes cut short
        /// still name, `None` where what is left ends before its place.
        machines: BTreeMap<String, BTreeSet<Option<String>>>,
        /// Why, as the journal says it.
        why: String,
    },
    /// Any machine's: the book can't be read, or a line was cut short
    /// before it said what it kept, the reason saying which.
    Any(String),
}

impl Doubt {
    /// Whether `machine`'s make may be missing.
    #[must_use]
    pub fn of(&self, machine: &str) -> bool {
        match self {
            Self::None => false,
            Self::Of { machines, .. } => machines.contains_key(machine),
            Self::Any(_) => true,
        }
    }

    /// Why a make may be missing, where one may.
    #[must_use]
    pub fn why(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Of { why, .. } | Self::Any(why) => Some(why),
        }
    }

    /// What ends the doubt, as the journal says it beside why, naming
    /// where each machine in doubt is released ([`released_at`]), so a
    /// reader can act on it.
    fn way_out(&self) -> String {
        match self {
            Self::None => "nothing doubts it".to_owned(),
            Self::Of { machines, .. } => {
                let each: Vec<String> = machines
                    .iter()
                    .map(|(machine, places)| released_at(machine, places))
                    .collect();
                format!(
                    "a whole make of each again, or its release where it was made ({}), \
                     ends the doubt, as does mending the line cut short",
                    each.join("; ")
                )
            }
            Self::Any(_) => {
                "mending the line cut short, or the file till it reads, ends the doubt".to_owned()
            }
        }
    }

    /// Adds that the line numbered `line` was cut short, leaving `torn`.
    fn torn(&mut self, line: usize, torn: Torn) {
        if matches!(self, Self::Any(_)) {
            return;
        }
        match torn {
            Torn::Nothing => {}
            Torn::Any => {
                *self = Self::Any(format!(
                    "line {line} can't be read, nor which machine it may have made"
                ));
            }
            Torn::Machine { machine, place } => {
                if !matches!(self, Self::Of { .. }) {
                    *self = Self::Of {
                        machines: BTreeMap::new(),
                        why: String::new(),
                    };
                }
                if let Self::Of { machines, .. } = self {
                    machines.entry(machine).or_default().insert(place);
                }
                self.say_of();
            }
        }
    }

    /// Lets go the doubt of `machine`, made whole since, as its newest
    /// make then ends it whatever the make cut short was.
    fn made(&mut self, machine: &str) {
        if let Self::Of { machines, .. } = self
            && machines.remove(machine).is_some()
        {
            self.lifted();
        }
    }

    /// Lets go the doubt of `machine`'s makes cut short at `place`, or
    /// at a place they no longer say, released whole since; one cut
    /// short at another place still stands.
    fn released(&mut self, machine: &str, place: &str) {
        if let Self::Of { machines, .. } = self
            && let Some(places) = machines.get_mut(machine)
        {
            places.retain(|cut| cut.as_deref().is_some_and(|cut| cut != place));
            if places.is_empty() {
                machines.remove(machine);
            }
            self.lifted();
        }
    }

    /// Says why again once a doubt is let go, or that none is left.
    fn lifted(&mut self) {
        if matches!(self, Self::Of { machines, .. } if machines.is_empty()) {
            *self = Self::None;
        } else {
            self.say_of();
        }
    }

    /// Says why again, once the machines in doubt change.
    fn say_of(&mut self) {
        if let Self::Of { machines, why } = self {
            let names: Vec<String> = machines.keys().map(|machine| named(machine)).collect();
            *why = format!("a line cut short may hide a make of {}", names.join(", "));
        }
    }
}

/// Where `machine`, whose makes cut short still say `places`, is released
/// to end its doubt: at each place they say, as a release lifts only the
/// makes cut short at its own place and those that say none; and, where
/// none says one, at a place that can't be told.
fn released_at(machine: &str, places: &BTreeSet<Option<String>>) -> String {
    let machine = named(machine);
    let said: Vec<String> = places.iter().flatten().map(|place| named(place)).collect();
    if said.is_empty() {
        format!("{machine} at a place no line cut short still says")
    } else {
        format!("{machine} at {}", said.join(" and at "))
    }
}

/// `name`, a machine or a place as a provider's program said it, as the
/// journal says it: as it is where it is plain, and otherwise quoted with
/// each control, separator and direction mark escaped, so it can't draw a
/// line of its own, turn the line round or read as several names. A comma
/// isn't plain, since the names in doubt are said joined by one.
fn named(name: &str) -> String {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "-_.:@/+=%".contains(letter);
    if !name.is_empty() && name.chars().all(plain) {
        name.to_owned()
    } else {
        format!("{name:?}")
    }
}

/// What a line cut short may have hidden, read from what is left of it.
#[derive(Debug, PartialEq, Eq)]
enum Torn {
    /// No make of this realm's: it was a release, or another realm's.
    Nothing,
    /// A make of this machine, whose name is still whole, and of this
    /// place where it is whole too.
    Machine {
        machine: String,
        place: Option<String>,
    },
    /// A make of any machine, since nothing left says which.
    Any,
}

/// The most of the rooms file read, far past any list of machines, so a
/// file grown without end costs a placement no more than this.
const ROOMS_AT_MOST: u64 = 64 * 1024;

/// The machines a book says are made and not yet released, and how many
/// of its lines it couldn't read.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Standing {
    /// Each machine, oldest first.
    pub made: Vec<Made>,
    /// The lines passed over, each cut short by a crash among them.
    pub unread: usize,
    /// Whose make those lines may have hidden.
    pub doubt: Doubt,
    /// The makes that name no realm, kept before makes named one, and not
    /// released by a line naming none either, oldest first.
    pub unnamed: Vec<Made>,
    /// The machines a make of this realm's, or one naming no realm, made
    /// and a release let go since, none made again under its name and
    /// none a line passed over may have made: gone for good. A machine
    /// never made, as the person's own, is never among them.
    pub let_go: BTreeSet<String>,
}

impl Book {
    /// A book kept at `path`, its makes naming no realm.
    #[must_use]
    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            realm: None,
            rooms_unread: Arc::default(),
            ends_read: Arc::default(),
        }
    }

    /// The same book, kept by `realm`'s node.
    #[must_use]
    pub fn of_realm(self, realm: &str) -> Self {
        Self {
            realm: Some(realm.to_owned()),
            ends_read: Arc::default(),
            ..self
        }
    }

    /// The grant `address` holds at `now` to have machines made and
    /// placed for it as the person's, as the person said it, from
    /// `grants.json` beside the book ([`Grant`]). A grant past its end, a
    /// file that isn't there or can't be read, and a line that isn't a
    /// grant all grant nothing, so a mistake never makes an agent the
    /// person.
    #[must_use]
    pub fn granted(&self, address: &str, now: jiff::Timestamp) -> Option<Grant> {
        let text = std::fs::read_to_string(self.path.with_file_name(GRANTS)).ok()?;
        let grants: Vec<Grant> = serde_json::from_str(&text).ok()?;
        grants
            .into_iter()
            .find(|grant| grant.address.eq_ignore_ascii_case(address) && now < grant.until)
    }

    /// The machines made for agents to share, each already up and paid
    /// for by being so, which agents' work may go to though it names
    /// none of them: `agent-rooms` beside the book, a machine's name a
    /// line, what follows a `#` and blank lines passed over. A machine it
    /// doesn't name stays as booked, so the person's own are theirs. A
    /// file that isn't there names none, and so does one that can't be
    /// read or isn't a plain file, said in the node's journal once each
    /// time that changes, since agents' work then goes back to the
    /// machines it would leave. Only its first [`ROOMS_AT_MOST`] bytes
    /// are read.
    #[must_use]
    pub fn agent_rooms(&self) -> BTreeSet<String> {
        let path = self.path.with_file_name(AGENT_ROOMS);
        let read = rooms_said(&path);
        let unread = read
            .as_ref()
            .err()
            .filter(|error| error.kind() != io::ErrorKind::NotFound)
            .map(ToString::to_string);
        let mut last = self
            .rooms_unread
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *last != unread {
            match (&unread, &read) {
                (Some(why), _) => {
                    said!(
                        "{} names no rooms, as it can't be read: {why}",
                        path.display()
                    );
                }
                (None, Ok(_)) => said!("{} can be read again", path.display()),
                (None, Err(_)) => said!("{} is gone, so it names no rooms", path.display()),
            }
            last.clone_from(&unread);
        }
        drop(last);
        read.unwrap_or_default()
            .lines()
            .filter_map(room_of)
            .map(str::to_owned)
            .collect()
    }

    /// Names `machine` a room in `agent-rooms`, keeping every other line
    /// as it stands, and says whether it wasn't one already. Only the
    /// node calls it, once it has judged the machine may be one.
    ///
    /// # Errors
    ///
    /// When the file can't be read whole or written again.
    pub fn name_room(&self, machine: &str) -> io::Result<bool> {
        self.rewrite_rooms(|lines| {
            if lines.iter().any(|line| room_of(line) == Some(machine)) {
                return false;
            }
            // A last line written by hand with no end of its own gets one,
            // so the name goes on a line of its own.
            if let Some(last) = lines.last_mut()
                && !last.ends_with('\n')
            {
                last.push('\n');
            }
            lines.push(format!("{machine}\n"));
            true
        })
    }

    /// Takes `machine` out of `agent-rooms`, keeping every other line as
    /// it stands, and says whether it was one.
    ///
    /// # Errors
    ///
    /// When the file can't be read whole or written again.
    pub fn unname_room(&self, machine: &str) -> io::Result<bool> {
        self.rewrite_rooms(|lines| {
            let before = lines.len();
            lines.retain(|line| room_of(line) != Some(machine));
            lines.len() != before
        })
    }

    /// Writes `agent-rooms` again as `change` leaves its lines, each with
    /// its own ending as it stood, where it says it changed them, holding
    /// the lock beside it meanwhile, and putting the new file in place
    /// whole and synced, so a placement never reads half of one. A file
    /// of [`ROOMS_AT_MOST`] bytes or more is refused, read or to be
    /// written, since what lay past it would be lost or cut, and so is a
    /// link, which a rewrite would replace with a file. Each error names
    /// the file.
    fn rewrite_rooms(&self, change: impl FnOnce(&mut Vec<String>) -> bool) -> io::Result<bool> {
        let path = self.path.with_file_name(AGENT_ROOMS);
        rewrite_rooms_at(&path, change)
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
    }

    /// Takes a released `machine` out of `agent-rooms`, where that is
    /// there, so a name never outlives the make it was judged on: a
    /// machine made later under the same name is a room only once it is
    /// judged one too. Said in the journal where it can't be.
    fn unname_released(&self, machine: &str) {
        let rooms = self.path.with_file_name(AGENT_ROOMS);
        if std::fs::symlink_metadata(&rooms).is_err() {
            return;
        }
        let said = named(machine);
        match self.unname_room(machine) {
            Ok(true) => said!("{said} is a room no longer, since it was released"),
            Ok(false) => {}
            Err(error) => said!("{said} was released, but stays named a room: {error}"),
        }
    }

    /// Keeps that `made` was made.
    ///
    /// # Errors
    ///
    /// When the book can't be written.
    pub fn made(&self, made: &Made) -> io::Result<()> {
        self.keep(json!({ "at": jiff::Timestamp::now(), "made": made }))
    }

    /// Keeps that `made` was released, or let end, and why.
    ///
    /// # Errors
    ///
    /// When the book can't be written.
    pub fn released(&self, made: &Made, why: &str) -> io::Result<()> {
        self.keep(json!({
            "at": jiff::Timestamp::now(),
            "released": { "machine": made.machine, "place": made.place, "why": why },
        }))?;
        self.unname_released(&made.machine);
        Ok(())
    }

    /// The machines this realm's node made and hasn't yet released, ended
    /// or not: those a node started again still has to link or let go.
    /// A line that names no realm, as those kept before lines named one,
    /// is no realm's, so it is never linked again into the wrong one. A
    /// line it can't read is passed over and
    /// counted; one cut short by a crash, with the next kept straight
    /// after it, still gives up that next one.
    ///
    /// # Errors
    ///
    /// When the book is there but can't be read.
    pub fn standing(&self) -> io::Result<Standing> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Standing::default());
            }
            Err(error) => return Err(error),
        };
        let mut standing = Standing::default();
        for (at, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let (kept, left) = kept(line);
            if let Some(left) = left {
                standing.unread += 1;
                for piece in pieces(left) {
                    standing
                        .doubt
                        .torn(at + 1, torn(piece, self.realm.as_deref()));
                }
            }
            let Some(kept) = kept else {
                continue;
            };
            if kept.realm == self.realm {
                if let Some(made) = &kept.made {
                    standing.doubt.made(&made.machine);
                } else if let Some(released) = &kept.released {
                    standing.doubt.released(&released.machine, &released.place);
                }
            }
            let kept_by = if kept.realm.is_none() {
                &mut standing.unnamed
            } else if kept.realm == self.realm {
                &mut standing.made
            } else {
                continue;
            };
            if let Some(made) = kept.made {
                standing.let_go.remove(&made.machine);
                kept_by.push(made);
            } else if let Some(released) = kept.released {
                let before = kept_by.len();
                kept_by.retain(|made| {
                    made.machine != released.machine || made.place != released.place
                });
                if kept_by.len() != before {
                    standing.let_go.insert(released.machine);
                }
            }
        }
        // A make of one let go may stand under another place.
        let standing_now: BTreeSet<&String> = standing
            .made
            .iter()
            .chain(&standing.unnamed)
            .map(|made| &made.machine)
            .collect();
        let doubt = &standing.doubt;
        standing
            .let_go
            .retain(|machine| !standing_now.contains(machine) && !doubt.of(machine));
        Ok(standing)
    }

    /// When each machine this realm's node made and hasn't released
    /// ends, by its newest make as [`Book::standing`] reads them, and
    /// whose make the book may have lost ([`Doubt`]). Read again only
    /// once the book changes, so a reader asking often costs no reading
    /// of the whole book each time, and the journal says why it is
    /// unsure once each time that changes.
    #[must_use]
    pub fn ends(&self) -> Ends {
        // Taken before the book is read, so a line kept meanwhile is read
        // at the next ask rather than missed for good.
        let stamp = std::fs::metadata(&self.path).ok().as_ref().and_then(stamp);
        let mut last = self
            .ends_read
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let (Some(now), Some((Some(then), ends))) = (stamp, last.as_ref())
            && now == *then
        {
            return ends.clone();
        }
        let read = self.standing();
        // One that couldn't be read is read again at the next ask, though
        // its stamp hasn't moved.
        let stamp = stamp.filter(|_| read.is_ok());
        let ends = match read {
            Ok(standing) => Ends {
                until: standing
                    .made
                    .into_iter()
                    .map(|made| (made.machine, made.until))
                    .collect(),
                doubt: standing.doubt,
            },
            Err(error) => Ends {
                until: BTreeMap::new(),
                doubt: Doubt::Any(format!("it can't be read: {error}")),
            },
        };
        let before = last.as_ref().map(|(_, ends)| &ends.doubt);
        if let Some(line) = self.doubt_said(before, &ends.doubt) {
            said!("{line}");
        }
        *last = Some((stamp, ends.clone()));
        ends
    }

    /// What the journal says of `now`, the doubt just read, where it
    /// says otherwise than of `before`, the one read last: its why, or
    /// its way out, which names places the why doesn't.
    fn doubt_said(&self, before: Option<&Doubt>, now: &Doubt) -> Option<String> {
        let says = |doubt: &Doubt| doubt.why().map(|why| (why.to_owned(), doubt.way_out()));
        if before.and_then(says) == says(now) {
            return None;
        }
        Some(match now.why() {
            Some(why) => format!(
                "{} can't say when every machine made ends, as {why}, so no paid machine \
                 in doubt is carried to till its end is known; {}",
                self.path.display(),
                now.way_out(),
            ),
            None => format!(
                "{} says when every machine made ends again",
                self.path.display()
            ),
        })
    }

    /// Keeps `line`, naming this book's realm where it has one.
    fn keep(&self, mut line: serde_json::Value) -> io::Result<()> {
        if let Some(realm) = &self.realm {
            line["realm"] = json!(realm);
        }
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut book = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        // One write a line, so nobody reads half of one, and two kept at
        // once don't interleave.
        book.write_all(format!("{line}\n").as_bytes())
    }
}

/// A line of the book, as [`Book::standing`] reads it.
#[derive(Deserialize)]
struct Kept {
    realm: Option<String>,
    made: Option<Made>,
    released: Option<Released>,
}

/// What `line` keeps, and where it doesn't read whole, what is left of
/// the line cut short; then what it keeps is what the last line kept
/// within it does, since a line cut short by a crash has the next
/// written straight after it.
fn kept(line: &str) -> (Option<Kept>, Option<&str>) {
    if let Ok(whole) = serde_json::from_str(line) {
        return (Some(whole), None);
    }
    let next = line.rfind(r#"{"at""#).filter(|at| *at > 0);
    match next.and_then(|next| Some((next, serde_json::from_str(&line[next..]).ok()?))) {
        Some((next, after)) => (Some(after), Some(&line[..next])),
        None => (None, Some(line)),
    }
}

/// `left`, all that is left of a line cut short, as the lines it may
/// hold, each starting where one does: two cut short in a row run
/// together, and each is judged alone.
fn pieces(left: &str) -> impl Iterator<Item = &str> {
    let mut starts: Vec<usize> = left.match_indices(r#"{"at""#).map(|(at, _)| at).collect();
    if starts.first() != Some(&0) {
        starts.insert(0, 0);
    }
    let ends: Vec<usize> = starts.iter().skip(1).copied().chain([left.len()]).collect();
    starts
        .into_iter()
        .zip(ends)
        .map(move |(start, end)| &left[start..end])
        .filter(|piece| !piece.trim().is_empty())
}

/// What `left`, all that is left of one line cut short, may have hidden
/// from a book kept by `realm`. A line is kept with its keys in order:
/// a release says its realm, then that it is one, while a make says it
/// is one, then its machine, its place and its realm last. So a line
/// saying its realm but no make is a release, and one saying another
/// realm is that realm's. Nothing a make holds before its machine has a
/// key of that name or of its place's, and a name said within another's
/// text has its quotes escaped, so the first whole name after the
/// make's start is its own. What is left before either says which may
/// be any machine's make.
fn torn(left: &str, realm: Option<&str>) -> Torn {
    let made = left.find(r#""made":{"#);
    if left.contains(r#""released":"#)
        || (made.is_none() && left.contains(r#""realm":"#))
        || said(left, "realm").is_some_and(|said| Some(said.as_str()) != realm)
    {
        return Torn::Nothing;
    }
    made.and_then(|made| {
        let made = &left[made..];
        Some(Torn::Machine {
            machine: said(made, "machine")?,
            place: said(made, "place"),
        })
    })
    .unwrap_or(Torn::Any)
}

/// The text `left` first says whole for `key`, if it says one.
fn said(left: &str, key: &str) -> Option<String> {
    let key = format!("\"{key}\":");
    let at = left.find(&key)? + key.len();
    serde_json::Deserializer::from_str(&left[at..])
        .into_iter::<String>()
        .next()?
        .ok()
}

/// Which machine a release let go.
#[derive(Deserialize)]
struct Released {
    machine: String,
    place: String,
}

/// How long a rewrite of the rooms file waits for its lock, a try each
/// [`ROOMS_LOCK_EVERY`], before it gives up: the node holds it only
/// while it writes the file, so one held longer is held by something
/// else, and a node waiting on it would answer nothing meanwhile.
const ROOMS_LOCK_TRIES: u32 = 20;

/// How long a rewrite waits between tries of the rooms file's lock.
const ROOMS_LOCK_EVERY: Duration = Duration::from_millis(50);

/// As [`Book::rewrite_rooms`], the rooms file at `path`.
fn rewrite_rooms_at(
    path: &Path,
    change: impl FnOnce(&mut Vec<String>) -> bool,
) -> io::Result<bool> {
    use std::os::unix::fs::OpenOptionsExt as _;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_file_name(ROOMS_LOCK))?;
    let mut tries = 0;
    loop {
        match rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => break,
            Err(rustix::io::Errno::WOULDBLOCK) if tries < ROOMS_LOCK_TRIES => {
                tries += 1;
                std::thread::sleep(ROOMS_LOCK_EVERY);
            }
            Err(rustix::io::Errno::WOULDBLOCK) => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!(
                        "{ROOMS_LOCK} beside it is held by something else, so it isn't \
                         written: ask again"
                    ),
                ));
            }
            Err(error) => return Err(error.into()),
        }
    }
    let found = std::fs::symlink_metadata(path);
    if found.is_ok_and(|found| found.is_symlink()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it is a link, so it isn't written again: change what it leads to by hand",
        ));
    }
    let said = match rooms_said(path) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    if said.len() as u64 >= ROOMS_AT_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("it holds {ROOMS_AT_MOST} bytes or more, so it isn't written again"),
        ));
    }
    let mut lines: Vec<String> = said.split_inclusive('\n').map(str::to_owned).collect();
    if !change(&mut lines) {
        return Ok(false);
    }
    let text = lines.concat();
    if text.len() as u64 >= ROOMS_AT_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("it would hold {ROOMS_AT_MOST} bytes or more, past what is read"),
        ));
    }
    let next = path.with_file_name(format!("{AGENT_ROOMS}.next"));
    if let Err(error) = std::fs::remove_file(&next)
        && error.kind() != io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o644)
        .open(&next)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&next, path)?;
    Ok(true)
}

/// The machine a line of the rooms file names, if any: what precedes a
/// `#`, trimmed.
fn room_of(line: &str) -> Option<&str> {
    line.split('#')
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// What the rooms file at `path` says, read only where it is a plain
/// file, so a pipe or a device left there never holds a placement, and
/// only so far as [`ROOMS_AT_MOST`].
fn rooms_said(path: &Path) -> io::Result<String> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it isn't a plain file",
        ));
    }
    let mut said = String::new();
    std::fs::File::open(path)?
        .take(ROOMS_AT_MOST)
        .read_to_string(&mut said)?;
    Ok(said)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::offer::Shape;

    // The list of the machines made for agents, by either of its names.
    mod agent_machines;

    /// A program at `dir`'s `provider` running `body`.
    fn provider(dir: &Path, body: &str) -> String {
        let program = dir.join("provider");
        crate::stand_in::program(&program, &format!("#!/bin/sh\n{body}\n"));
        program.display().to_string()
    }

    fn offer_of(provider: String) -> Offer {
        Offer {
            provider,
            shape: "scratch".to_owned(),
            facts: Shape::default(),
            costs: Costs {
                hourly: "0.12".to_owned(),
                currency: "USD".to_owned(),
            },
            lasts: Some(7200),
        }
    }

    #[tokio::test]
    async fn a_program_makes_a_machine_saying_where_it_is_and_when_it_ends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let asked = dir.path().join("asked");
        let program = provider(
            dir.path(),
            &format!(
                "echo \"$@\" > {}\necho '{{\"place\": \"sbx-1\", \"machine\": \"lent-1\", \"until\": \"2026-10-31T20:00:00Z\"}}'",
                asked.display()
            ),
        );
        let made = make(
            &offer_of(program.clone()),
            Duration::from_secs(3600),
            "person",
        )
        .await
        .expect("it is made");
        assert_eq!(
            fs::read_to_string(&asked).expect("it was asked"),
            "make scratch --lasting 3600\n",
            "the program is asked for its shape and how long it lives"
        );
        assert_eq!(
            made,
            Made {
                provider: program,
                shape: "scratch".to_owned(),
                place: "sbx-1".to_owned(),
                machine: "lent-1".to_owned(),
                until: "2026-10-31T20:00:00Z".parse().expect("a time"),
                costs: offer_of(String::new()).costs,
                asker: Some("person".to_owned()),
                sessions_at_most: None,
                marks: None,
            },
            "what was made, where, until when, at what rate and for whom"
        );

        let book = Book::at(dir.path().join("state").join("made.jsonl"));
        book.made(&made).expect("its making is kept");
        book.released(&made, "its work was done")
            .expect("its release is kept");
        let kept: Vec<serde_json::Value> = fs::read_to_string(dir.path().join("state/made.jsonl"))
            .expect("the book is there")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect();
        assert_eq!(
            (
                &kept[0]["made"]["costs"]["hourly"],
                &kept[1]["released"]["why"]
            ),
            (&json!("0.12"), &json!("its work was done")),
            "each make and release is kept, a line each, in order"
        );
    }

    #[test]
    fn the_rooms_made_for_agents_are_named_a_line_each_beside_the_book() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        assert!(book.agent_rooms().is_empty(), "no file names none");
        fs::write(
            dir.path().join(AGENT_ROOMS),
            "# rooms for agents\nwren # the big one\n\n  tern  \n",
        )
        .expect("written");
        assert_eq!(
            book.agent_rooms(),
            BTreeSet::from(["tern".to_owned(), "wren".to_owned()]),
            "each name a line, trimmed, past blanks and comments"
        );
        fs::remove_file(dir.path().join(AGENT_ROOMS)).expect("removed");
        fs::create_dir(dir.path().join(AGENT_ROOMS)).expect("a folder in its place");
        assert!(
            book.agent_rooms().is_empty(),
            "what isn't a file names none"
        );
        assert!(
            book.rooms_unread
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some(),
            "and why is kept, so it is said once"
        );
    }

    #[test]
    fn a_room_named_or_taken_out_leaves_every_other_line_as_it_stood() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        assert!(
            book.name_room("wren").expect("named"),
            "a file not there is made"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join(AGENT_ROOMS)).expect("read"),
            "wren\n",
            "holding the one name"
        );
        fs::write(
            dir.path().join(AGENT_ROOMS),
            "# rooms for agents\nwren # the big one\n",
        )
        .expect("written");
        assert!(
            !book.name_room("wren").expect("read"),
            "a room already is one"
        );
        assert!(book.name_room("tern").expect("named"), "is named");
        assert_eq!(
            fs::read_to_string(dir.path().join(AGENT_ROOMS)).expect("read"),
            "# rooms for agents\nwren # the big one\ntern\n",
            "at the end, the rest as they stood"
        );
        assert!(
            book.unname_room("wren").expect("taken out"),
            "a room is taken out"
        );
        assert!(
            !book.unname_room("skiff").expect("read"),
            "what isn't one stays so"
        );
        assert_eq!(
            book.agent_rooms(),
            BTreeSet::from(["tern".to_owned()]),
            "only the rest are rooms"
        );
        assert!(
            fs::read_to_string(dir.path().join(AGENT_ROOMS))
                .expect("read")
                .starts_with("# rooms for agents\n"),
            "and its comment stays"
        );
    }

    #[test]
    fn a_room_named_keeps_each_line_ending_as_written_by_hand() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        let rooms = dir.path().join(AGENT_ROOMS);
        fs::write(&rooms, "# rooms\r\nwren").expect("written");
        assert!(book.name_room("tern").expect("named"), "is named");
        assert_eq!(
            fs::read_to_string(&rooms).expect("read"),
            "# rooms\r\nwren\ntern\n",
            "a last line with no end is given one, and the rest stand"
        );
        assert!(book.unname_room("wren").expect("taken out"), "is taken out");
        assert_eq!(
            fs::read_to_string(&rooms).expect("read"),
            "# rooms\r\ntern\n",
            "and the rest stand still"
        );
    }

    #[test]
    fn a_rooms_file_that_is_a_link_is_never_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        let elsewhere = dir.path().join("elsewhere");
        fs::write(&elsewhere, "wren\n").expect("written");
        std::os::unix::fs::symlink(&elsewhere, dir.path().join(AGENT_ROOMS)).expect("linked");
        let refused = book.name_room("tern");
        assert!(
            refused
                .as_ref()
                .is_err_and(|error| error.to_string().contains("is a link")),
            "refused, saying why: {refused:?}"
        );
        assert_eq!(
            fs::read_to_string(&elsewhere).expect("read"),
            "wren\n",
            "what it leads to stands"
        );
        assert!(
            fs::symlink_metadata(dir.path().join(AGENT_ROOMS))
                .expect("there")
                .file_type()
                .is_symlink(),
            "and it stays a link"
        );
    }

    #[test]
    fn a_rooms_list_too_long_to_read_whole_is_never_written_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        let times = usize::try_from(ROOMS_AT_MOST).expect("small");
        let long = "tern\n".repeat(times);
        fs::write(dir.path().join(AGENT_ROOMS), &long).expect("written");
        assert!(
            book.name_room("wren").is_err(),
            "what lay past it would be lost"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join(AGENT_ROOMS)).expect("read"),
            long,
            "so it stands as it was"
        );
    }

    #[test]
    fn a_grant_holds_only_for_its_session_and_until_its_end() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        let at = |said: &str| said.parse::<jiff::Timestamp>().expect("a time");
        let now = at("2026-11-25T23:50:00Z");
        assert_eq!(book.granted("WREN01", now), None, "no file grants nothing");

        fs::write(dir.path().join(GRANTS), "not json").expect("written");
        assert_eq!(
            book.granted("WREN01", now),
            None,
            "nor does one that isn't grants"
        );

        fs::write(
            dir.path().join(GRANTS),
            r#"[{"address":"WREN01","said":"you may make it as me",
                "at":"2026-11-25T23:05:00Z","until":"2026-11-26T12:00:00Z"}]"#,
        )
        .expect("written");
        assert_eq!(
            book.granted("wren01", now).map(|grant| grant.said),
            Some("you may make it as me".to_owned()),
            "the session granted, however its address is cased"
        );
        assert_eq!(book.granted("TERN02", now), None, "and no other");
        assert_eq!(
            book.granted("WREN01", at("2026-11-26T12:00:00Z")),
            None,
            "and not once it ends"
        );
    }

    #[test]
    fn lines_kept_at_once_are_each_kept_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl"));
        let made = Made {
            provider: "lender".to_owned(),
            shape: "small".to_owned(),
            place: "p1".to_owned(),
            machine: "lent".to_owned(),
            until: jiff::Timestamp::UNIX_EPOCH,
            costs: offer_of(String::new()).costs,
            asker: None,
            sessions_at_most: None,
            marks: None,
        };
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..50 {
                        book.released(&made, "its time was up").expect("kept");
                    }
                });
            }
        });
        let kept = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book");
        let whole = kept
            .lines()
            .filter(|line| serde_json::from_str::<serde_json::Value>(line).is_ok())
            .count();
        assert_eq!(whole, 400, "every line is whole, none run into another");
    }

    fn made_at(machine: &str, place: &str, until: jiff::Timestamp) -> Made {
        Made {
            provider: "provider".to_owned(),
            shape: "scratch".to_owned(),
            place: place.to_owned(),
            machine: machine.to_owned(),
            until,
            costs: offer_of(String::new()).costs,
            asker: None,
            sessions_at_most: None,
            marks: None,
        }
    }

    #[test]
    fn the_book_keeps_who_a_machine_was_made_for_through_a_restart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let mut made = made_at("osprey", "p1", later);
        made.asker = Some("P9R1KI".to_owned());
        Book::at(path.clone())
            .of_realm("work")
            .made(&made)
            .expect("a make is kept");
        assert_eq!(
            Book::at(path)
                .of_realm("work")
                .standing()
                .expect("the book reads")
                .made,
            vec![made],
            "a node reading its book again books the machine for the same asker"
        );
    }

    #[test]
    fn a_release_naming_no_realm_lets_go_a_make_naming_none() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (gone, kept) = (made_at("skiff", "p0", later), made_at("tern", "p1", later));
        let old = Book::at(path.clone());
        for made in [&gone, &kept] {
            old.made(made).expect("a make naming no realm is kept");
        }
        old.released(&gone, "its work handed over")
            .expect("a release naming no realm is kept");
        let work = Book::at(path).of_realm("work");
        work.released(&kept, "its time was up")
            .expect("a release is kept");
        assert_eq!(
            work.standing().expect("the book reads").unnamed,
            vec![kept],
            "a release naming no realm lets go the make naming none of its \
             machine at its place, and a realm's release never does"
        );
    }

    #[test]
    fn the_ends_are_read_again_once_the_book_changes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
        assert_eq!(book.ends(), Ends::default(), "a book never kept ends none");
        let now = jiff::Timestamp::now();
        let (soon, later) = (
            now + jiff::SignedDuration::from_hours(1),
            now + jiff::SignedDuration::from_hours(2),
        );
        let (tern, wren) = (made_at("tern", "p1", soon), made_at("wren", "p2", soon));
        book.made(&tern).expect("a make is kept");
        assert_eq!(
            book.ends().until,
            BTreeMap::from([("tern".to_owned(), soon)]),
            "a make kept is read"
        );
        book.made(&wren).expect("a make is kept");
        book.made(&made_at("tern", "p3", later))
            .expect("a make is kept");
        book.released(&wren, "its time was up")
            .expect("a release is kept");
        assert_eq!(
            book.ends(),
            Ends {
                until: BTreeMap::from([("tern".to_owned(), later)]),
                doubt: Doubt::None,
            },
            "read again once the book changes: the newest make of a name \
             ends it, and one released ends nothing"
        );
    }

    #[test]
    fn a_book_it_cant_read_whole_is_unsure_of_its_ends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        book.made(&made_at("tern", "p1", soon))
            .expect("a make is kept");
        OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("the book opens")
            .write_all(b"{\"at\": \"cut sh\n")
            .expect("a line cut short is written");
        book.made(&made_at("wren", "p2", soon))
            .expect("a make is kept");
        let torn = book.ends();
        assert_eq!(
            torn.until,
            BTreeMap::from([("tern".to_owned(), soon), ("wren".to_owned(), soon)]),
            "the ends it can read still stand"
        );
        assert_eq!(
            torn.doubt,
            Doubt::Any("line 2 can't be read, nor which machine it may have made".to_owned()),
            "a line cut short before it names its machine may be any machine's \
             make, though a whole make follows it"
        );
        assert!(torn.doubt.of("osprey"), "so every machine is in doubt");
        let gone = tempfile::tempdir().expect("a temporary folder");
        fs::create_dir(gone.path().join("made.jsonl")).expect("the book is a folder");
        let folder = Book::at(gone.path().join("made.jsonl")).ends();
        assert!(folder.until.is_empty(), "a book it can't read ends none");
        assert!(
            matches!(&folder.doubt, Doubt::Any(why) if why.starts_with("it can't be read")),
            "and doubts every machine, saying why: {:?}",
            folder.doubt
        );
    }

    /// Appends `torn` to the book at `path`, made where there is none, as
    /// a crash leaves a line.
    fn cut_short(path: &Path, torn: &str) {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("the book opens")
            .write_all(format!("{torn}\n").as_bytes())
            .expect("a line cut short is written");
    }

    // #579's round (F6): the journal's test built its doubts by hand, so
    // nothing pinned that reading a book cut short says its doubt, nor
    // that a read finding the same doubt says nothing more.
    #[test]
    fn a_book_read_cut_short_says_its_doubt_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let wren = made_at("wren", "p2", soon);
        let whole = serde_json::to_string(&json!({ "at": soon, "made": wren })).expect("a line");
        let named = whole
            .find(r#","place""#)
            .expect("its place follows its name");
        cut_short(&path, &whole[..named + 4]);
        let doubt = book.ends().doubt;
        book.made(&made_at("tern", "p1", soon))
            .expect("another make is kept");
        assert_eq!(book.ends().doubt, doubt, "the same doubt, read again");
        assert_eq!(
            crate::lines::said(),
            [book.doubt_said(None, &doubt).expect("a doubt's line")],
            "said once, as the journal's line says it"
        );
    }

    #[test]
    fn a_make_cut_short_doubts_only_the_machine_it_still_names() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (tern, wren) = (made_at("tern", "p1", soon), made_at("wren", "p2", soon));
        book.made(&tern).expect("a make is kept");
        let whole = serde_json::to_string(&json!({ "at": soon, "made": wren })).expect("a line");
        let named = whole
            .find(r#","place""#)
            .expect("its place follows its name");
        cut_short(&path, &whole[..named + 4]);
        let doubt = book.ends().doubt;
        assert!(
            doubt.of("wren"),
            "the machine it names is in doubt: {doubt:?}"
        );
        assert!(
            !doubt.of("tern") && !doubt.of("osprey"),
            "no other machine is: {doubt:?}"
        );
        assert_eq!(
            doubt.why(),
            Some("a line cut short may hide a make of wren"),
            "saying which"
        );
        let cut_in_name = whole.find(r#""wren""#).expect("its name");
        cut_short(&path, &whole[..cut_in_name + 3]);
        assert!(
            matches!(book.ends().doubt, Doubt::Any(ref why) if why.starts_with("line 3 ")),
            "a make cut short within its name may be any machine's"
        );
        let again = Book::at(dir.path().join("again.jsonl")).of_realm("work");
        cut_short(&again.path, &whole[..named + 4]);
        again.made(&wren).expect("a make is kept");
        assert_eq!(
            again.ends().doubt,
            Doubt::None,
            "a whole make of that machine kept after lets the doubt go"
        );
        let released = Book::at(dir.path().join("released.jsonl")).of_realm("work");
        cut_short(&released.path, &whole[..named + 4]);
        released
            .released(&wren, "its time was up")
            .expect("a release is kept");
        assert_eq!(
            released.ends().doubt,
            Doubt::None,
            "and so does a whole release of it"
        );
    }

    #[test]
    fn a_release_cut_short_doubts_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        book.made(&made_at("tern", "p1", soon))
            .expect("a make is kept");
        for realm in ["work", "home"] {
            cut_short(
                &path,
                &format!(r#"{{"at":"{soon}","realm":"{realm}","released":{{"machine":"te"#),
            );
        }
        let ends = book.ends();
        assert_eq!(ends.doubt, Doubt::None, "a release hides no make");
        assert_eq!(
            ends.until,
            BTreeMap::from([("tern".to_owned(), soon)]),
            "and ends nothing it might have named"
        );
    }

    /// wren's make at `p2`, kept whole, and where its name and its place
    /// end within it.
    fn wrens_make(soon: jiff::Timestamp) -> (String, usize, usize) {
        let wren = made_at("wren", "p2", soon);
        let whole = serde_json::to_string(&json!({ "at": soon, "made": wren })).expect("a line");
        let named = whole
            .find(r#","place""#)
            .expect("its place follows its name");
        let placed = whole
            .find(r#","provider""#)
            .expect("its provider follows its place");
        (whole, named, placed)
    }

    #[test]
    fn lines_cut_short_in_a_row_are_each_judged_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (whole, named, _) = wrens_make(soon);
        let release = format!(r#"{{"at":"{soon}","realm":"home","released":{{"machine":"te"#);
        for (at, cut) in [
            ("make-first", format!("{}{release}", &whole[..named + 4])),
            ("release-first", format!("{release}{}", &whole[..named + 4])),
        ] {
            let book = Book::at(dir.path().join(at)).of_realm("work");
            cut_short(&book.path, &cut);
            let doubt = book.ends().doubt;
            assert!(
                doubt.of("wren") && !doubt.of("tern"),
                "a make cut short is in doubt though a release cut short runs \
                 into it, {at}: {doubt:?}"
            );
        }
    }

    #[test]
    fn a_line_its_realm_said_before_it_was_cut_doubts_no_make_unless_it_was_one() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        cut_short(&path, &format!(r#"{{"at":"{soon}","realm":"work","rel"#));
        assert_eq!(
            book.ends().doubt,
            Doubt::None,
            "a line saying its realm before it says what it kept is a \
             release, as a make says its realm last"
        );
        let home = serde_json::to_string(
            &json!({ "at": soon, "made": made_at("wren", "p2", soon), "realm": "home" }),
        )
        .expect("a line");
        cut_short(&path, &home[..home.len() - 1]);
        assert_eq!(
            book.ends().doubt,
            Doubt::None,
            "and another realm's make cut short after its realm is no make \
             of this one's"
        );
    }

    #[test]
    fn a_blank_line_is_passed_over_doubting_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        book.made(&made_at("tern", "p1", soon))
            .expect("a make is kept");
        cut_short(&path, "");
        cut_short(&path, " \t ");
        let standing = book.standing().expect("the book reads");
        assert_eq!(
            (standing.unread, standing.doubt),
            (0, Doubt::None),
            "a blank line, as one left by taking out a line cut short, \
             is no line of the book"
        );
    }

    #[test]
    fn a_release_lifts_a_make_cut_short_only_at_its_place() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (whole, _, placed) = wrens_make(soon);
        cut_short(&path, &whole[..placed + 4]);
        book.released(&made_at("wren", "p9", soon), "its time was up")
            .expect("a release is kept");
        assert!(
            book.ends().doubt.of("wren"),
            "a release of its name at another place leaves the make cut short \
             in doubt"
        );
        book.released(&made_at("wren", "p2", soon), "its time was up")
            .expect("a release is kept");
        assert_eq!(
            book.ends().doubt,
            Doubt::None,
            "and one at its own place lifts it"
        );
    }

    #[test]
    fn the_way_out_of_a_make_cut_short_says_where_to_release_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (whole, named, placed) = wrens_make(soon);
        let placed_book = Book::at(dir.path().join("placed.jsonl")).of_realm("work");
        cut_short(&placed_book.path, &whole[..placed + 4]);
        assert_eq!(
            placed_book.ends().doubt.way_out(),
            "a whole make of each again, or its release where it was made (wren at \
             p2), ends the doubt, as does mending the line cut short",
            "naming the place its line cut short still says, so a reader knows \
             where to release it"
        );
        let unplaced = Book::at(dir.path().join("unplaced.jsonl")).of_realm("work");
        cut_short(&unplaced.path, &whole[..named + 4]);
        assert_eq!(
            unplaced.ends().doubt.way_out(),
            "a whole make of each again, or its release where it was made (wren at \
             a place no line cut short still says), ends the doubt, as does mending \
             the line cut short",
            "and saying its place can't be told where its line was cut before it"
        );
    }

    // PR 579's review, F4/F9: a provider's program says the machine and
    // the place, so neither may draw a line of its own in the journal or
    // read as more places to release it at.
    #[test]
    fn the_journal_quotes_each_name_a_provider_said_that_isn_t_plain() {
        let mut doubt = Doubt::Of {
            machines: BTreeMap::from([(
                "wren\nmade: tern".to_owned(),
                BTreeSet::from([
                    Some("p2 and at p9".to_owned()),
                    Some("p\u{202e}3".to_owned()),
                ]),
            )]),
            why: String::new(),
        };
        doubt.say_of();
        assert_eq!(
            doubt.why(),
            Some(r#"a line cut short may hide a make of "wren\nmade: tern""#),
            "the machine quoted, its newline escaped"
        );
        let way_out = doubt.way_out();
        assert!(
            way_out.contains(r#"("wren\nmade: tern" at "p2 and at p9" and at "p\u{202e}3")"#),
            "each place quoted, its direction mark escaped: {way_out}"
        );
        // #703's second round (C): the pieces alone don't pin the line
        // the journal says, so the whole of it is held too.
        let book = Book::at("/kept/made.jsonl".into());
        assert_eq!(
            book.doubt_said(None, &doubt).as_deref(),
            Some(
                r#"/kept/made.jsonl can't say when every machine made ends, as a line cut short may hide a make of "wren\nmade: tern", so no paid machine in doubt is carried to till its end is known; a whole make of each again, or its release where it was made ("wren\nmade: tern" at "p2 and at p9" and at "p\u{202e}3"), ends the doubt, as does mending the line cut short"#
            ),
            "the line said, one line, each name quoted where it stands"
        );
    }

    // #703's round (B): the names in doubt are said joined by ", ", so a
    // name holding a comma read as two machines.
    #[test]
    fn a_name_in_doubt_holding_a_comma_is_quoted_as_one() {
        let mut doubt = Doubt::Of {
            machines: BTreeMap::from([("wren,tern".to_owned(), BTreeSet::from([None]))]),
            why: String::new(),
        };
        doubt.say_of();
        assert_eq!(
            doubt.why(),
            Some(r#"a line cut short may hide a make of "wren,tern""#),
            "one machine, quoted"
        );
        assert_eq!(named("wren,tern"), r#""wren,tern""#, "by name too");
    }

    // PR 579's review, F16: several machines, several places, and a make
    // cut short before its place beside ones that say theirs.
    #[test]
    fn the_way_out_names_every_machine_and_each_place_it_still_says() {
        let mut doubt = Doubt::Of {
            machines: BTreeMap::from([
                ("tern".to_owned(), BTreeSet::from([None])),
                (
                    "wren".to_owned(),
                    BTreeSet::from([None, Some("p2".to_owned()), Some("p9".to_owned())]),
                ),
            ]),
            why: String::new(),
        };
        doubt.say_of();
        assert_eq!(
            doubt.why(),
            Some("a line cut short may hide a make of tern, wren"),
            "each machine in doubt named"
        );
        let way_out = doubt.way_out();
        assert!(
            way_out
                .contains("(tern at a place no line cut short still says; wren at p2 and at p9)"),
            "a release at either place lifts the make that says none too: {way_out}"
        );
    }

    // PR 579's review, F15: the way out names places, which the why
    // doesn't, so a release at one of two places changes what the
    // journal says though the machines in doubt are the same.
    #[test]
    fn the_journal_says_the_doubt_again_once_its_places_change() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
        let of = |places: &[&str]| {
            let mut doubt = Doubt::Of {
                machines: BTreeMap::from([(
                    "wren".to_owned(),
                    places
                        .iter()
                        .map(|place| Some((*place).to_owned()))
                        .collect(),
                )]),
                why: String::new(),
            };
            doubt.say_of();
            doubt
        };
        let (both, one) = (of(&["p2", "p9"]), of(&["p2"]));
        assert_eq!(both.why(), one.why(), "the same machines are in doubt");
        let said = book
            .doubt_said(Some(&both), &one)
            .expect("the journal says it again");
        assert!(
            said.contains("(wren at p2)"),
            "naming only the place still in doubt: {said}"
        );
        assert_eq!(
            book.doubt_said(Some(&one), &one),
            None,
            "and says nothing while nothing it says changes"
        );
    }

    #[test]
    fn a_realms_book_reads_its_ends_afresh_of_the_unscoped_ones() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        Book::at(path.clone())
            .of_realm("work")
            .made(&made_at("tern", "p1", soon))
            .expect("a make is kept");
        let unscoped = Book::at(path);
        assert_eq!(
            unscoped.ends(),
            Ends::default(),
            "a book naming no realm ends none of a realm's makes"
        );
        assert_eq!(
            unscoped.of_realm("work").ends().until,
            BTreeMap::from([("tern".to_owned(), soon)]),
            "the realm's book reads its own ends, though the book is unchanged \
             since the unscoped one read and kept its own"
        );
    }

    #[test]
    fn a_book_it_couldnt_read_is_read_again_once_it_can() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let soon = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        book.made(&made_at("tern", "p1", soon))
            .expect("a make is kept");
        let mode = |mode| fs::set_permissions(&path, fs::Permissions::from_mode(mode));
        mode(0o000).expect("the book is shut");
        if fs::read(&path).is_ok() {
            // Whoever runs this reads past permissions, as root does.
            return;
        }
        assert!(
            matches!(book.ends().doubt, Doubt::Any(_)),
            "a book it can't read doubts every machine"
        );
        mode(0o644).expect("the book opens again");
        assert_eq!(
            book.ends(),
            Ends {
                until: BTreeMap::from([("tern".to_owned(), soon)]),
                doubt: Doubt::None,
            },
            "and is read again once it can be, though only its mode changed"
        );
    }

    #[test]
    fn the_book_stands_by_each_machine_its_realm_made_and_has_not_released() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let now = jiff::Timestamp::now();
        let later = now + jiff::SignedDuration::from_hours(1);
        assert_eq!(
            book.standing().expect("a book not yet kept reads"),
            Standing::default(),
            "a book never kept holds nothing"
        );
        let older = made_at("skiff", "p0", later);
        Book::at(path.clone())
            .made(&older)
            .expect("a make naming no realm is kept");
        let (kept, gone, its_place, its_name, ended, again) = (
            made_at("tern", "p1", later),
            made_at("osprey", "p2", later),
            made_at("osprey", "p3", later),
            made_at("kestrel", "p2", later),
            made_at("kestrel", "p4", now - jiff::SignedDuration::from_secs(1)),
            made_at("osprey", "p5", later),
        );
        for made in [&kept, &gone, &its_place, &its_name, &ended] {
            book.made(made).expect("a make is kept");
        }
        let home = Book::at(path.clone()).of_realm("home");
        home.made(&made_at("tern", "p6", later))
            .expect("another realm's make is kept");
        home.released(&kept, "its time was up")
            .expect("another realm's release is kept");
        book.released(&gone, "its time was up")
            .expect("a release is kept");
        let mut file = OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("the book opens");
        // Cut short by a crash, so the next is kept on the same line.
        file.write_all(b"{\"at\": \"cut \xff sh")
            .expect("a line cut short is written");
        book.made(&again).expect("a make is kept");
        file.write_all(b"not a line of the book\n")
            .expect("a line it can't read is written");
        assert_eq!(
            book.standing().expect("the book reads"),
            Standing {
                made: vec![kept, its_place, its_name, ended, again],
                unread: 2,
                doubt: Doubt::Any(
                    "line 10 can't be read, nor which machine it may have made".to_owned()
                ),
                unnamed: vec![older],
                let_go: BTreeSet::new(),
            },
            "each machine made and not released, oldest first, ended or not, \
             a release taking only the machine of its name at its place, \
             another realm's makes and releases left to it, those that name \
             no realm kept apart, and the line cut short counted"
        );
    }

    #[test]
    fn the_book_lets_go_for_good_only_a_machine_made_and_released() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("made.jsonl");
        let book = Book::at(path.clone()).of_realm("work");
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
        let (tern, wren, osprey) = (
            made_at("tern", "p1", later),
            made_at("wren", "p2", later),
            made_at("osprey", "p3", later),
        );
        for made in [&tern, &wren, &osprey] {
            book.made(made).expect("a make is kept");
        }
        book.released(&tern, "its work handed over")
            .expect("a release is kept");
        book.released(&wren, "its time was up")
            .expect("a release is kept");
        book.made(&made_at("wren", "p4", later))
            .expect("a make is kept");
        book.released(&made_at("kestrel", "p5", later), "never made here")
            .expect("a release is kept");
        Book::at(path.clone())
            .of_realm("home")
            .released(&osprey, "another realm's")
            .expect("a release is kept");
        assert_eq!(
            book.standing().expect("the book reads").let_go,
            BTreeSet::from(["tern".to_owned()]),
            "only a machine made and released, not made again, not one never \
             made, as the person's own, and not one another realm released"
        );

        let whole = serde_json::to_string(&json!({ "at": later, "made": tern })).expect("a line");
        let named = whole
            .find(r#","place""#)
            .expect("its place follows its name");
        cut_short(&path, &whole[..named + 4]);
        assert!(
            book.standing().expect("the book reads").let_go.is_empty(),
            "a line cut short that may have made it again keeps it"
        );
    }

    #[tokio::test]
    async fn a_program_that_makes_nothing_says_why() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let failing = provider(dir.path(), "echo 'quota exceeded' >&2\nexit 3");
        let error = make(&offer_of(failing), Duration::from_secs(60), "person")
            .await
            .expect_err("nothing is made");
        assert!(
            error.ends_with("quota exceeded"),
            "it says what the program said: {error}"
        );

        let other = tempfile::tempdir().expect("a temporary folder");
        let vague = provider(other.path(), "echo '{\"place\": \"sbx-1\"}'");
        let error = make(&offer_of(vague), Duration::from_secs(60), "person")
            .await
            .expect_err("nothing is taken as made");
        assert!(
            error.contains("isn't what it made"),
            "a machine with no name or end isn't taken as made: {error}"
        );
    }

    #[tokio::test]
    async fn a_program_is_told_who_asked_for_the_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let told = dir.path().join("told");
        let program = provider(
            dir.path(),
            &format!(
                "echo \"${ASKER}\" > {}\necho '{{\"place\": \"sbx-1\", \"machine\": \"lent-1\", \"until\": \"2026-10-31T20:00:00Z\"}}'",
                told.display()
            ),
        );
        for asker in ["person", "QK4T7Z"] {
            make(&offer_of(program.clone()), Duration::from_secs(60), asker)
                .await
                .expect("it is made");
            assert_eq!(
                fs::read_to_string(&told).expect("it was told"),
                format!("{asker}\n"),
                "the program is told who asked, so it can refuse anyone it doesn't serve"
            );
        }
    }
}
