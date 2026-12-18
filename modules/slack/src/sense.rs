//! What cells sense of Slack: each round slack-unreads asks the realm's
//! mycelium node which units of `slack` its cells want (`mycelium
//! receptors wants slack`), reads only those, and hands the node what
//! each holds now (`mycelium receptors found slack`), which tells each
//! cell what changed. So a session waiting on a thread is told when it
//! moves, and asks Slack nothing itself.
//!
//! A unit is `slack/WORKSPACE/channels/CHANNEL`, a channel by its id, whose
//! `latest` is the stamp of its newest message;
//! `slack/WORKSPACE/channels/CHANNEL/THREAD`, a thread by the stamp of the
//! message that opened it, with `latest`, its newest reply's stamp, and
//! `replies`, how many it has; or `slack/WORKSPACE/mentions/USER`, what
//! waits on the person signed in, by their id, with `waiting`, how many
//! messages wait on them now, `latest`, the stamp of the newest that has
//! waited in a channel since the daemon started, or that a search found
//! mentioning them in one, a thread's reply too (`mentioned.rs`), which
//! only ever rises, and
//! `where`, the id of the channel that one is in (`waits.rs`). WORKSPACE is
//! the one word the machine gives the workspace signed in to
//! (`SLACK_SENSE_WORKSPACE`, home.nix); a unit of any other, of any other
//! shape or of what waits on somebody else is read by nothing here
//! (`unit.rs`). Every reading is made with the person's own sign-in, which
//! no cell holds, so a unit a machine opens is a reading it grants.
//!
//! A direct message's is never granted by it, one person's or a group's. Which
//! conversations are direct is Slack's to say and never read from an id's
//! letters, and a conversation is read as a channel only on Slack's own
//! word that it is one: `conversations.info`, asked once before anything of
//! it is read and kept while a unit names it or a message waits in it
//! (`sorts.rs`). The list `client.counts` gives each round of the person's
//! direct messages only ever shuts one, and the list it files a
//! conversation in opens none. A conversation Slack says is direct is asked
//! nothing of and told to a cell only as direct, save where what is read
//! with is lent to the machine, as a cloud machine's token is, which its
//! cells read with too (`direct.rs`); one it won't say the sort of is read
//! as no channel, and of a message that waits on the person in either a
//! cell is told only that one more waits.
//!
//! Only stamps, counts, ids and the word `direct` leave: each is read from
//! Slack's answer by its own letters and dropped where it isn't of them, so
//! no text, no name and no title of anything in Slack is ever an argument,
//! a line handed to mycelium or a word in the journal, whose lines here
//! hold counts, ids and mycelium's own words alone. A check plants a
//! message and fails where any of its words shows in what the daemon writes
//! or says (`tests/stand_in/sensing.rs`).
//!
//! Slack is asked of no more than [`MOST_A_ROUND`] units a round, each
//! round taking up where the last left off, so however many units cells
//! want, they cost Slack a dozen reads a minute, and one more for each
//! conversation, to say what it is: once while a unit names it or a
//! message waits in it, since the answer is kept only that long, and
//! again where one comes to name it anew. One it won't say that of is
//! asked again two hours of rounds on, whichever units name it by
//! then. They are asked through a `Slack` of their own, so a wait
//! Slack asks for while reading for cells quiets only that, and the
//! person's own unreads are read on. A unit Slack won't read with the
//! sign-in rests [`RESTS_UNREAD`] rounds before it is asked again, so
//! one that never will be costs a read every ten minutes and takes no
//! turn from the rest; and once Slack stops a round, by refusing the
//! sign-in, asking to be left alone, failing or not answering, nothing
//! is asked for cells for [`RESTS_STOPPED`] rounds. The unit a round
//! stopped at keeps its turn in the next. Every stop is held by its
//! age alone, with the unit it was at (`sorts.rs`), and only an answer
//! of that unit unsays it. A second at the unit while it is held rests
//! it as one Slack won't read, so one Slack answers badly doesn't keep
//! the rest from their turns, whichever units the rounds between met;
//! one that rested rests again at its first stop, and a rest is never
//! lengthened, so an outage of Slack's costs a unit no more once it is
//! over. So each unit Slack never stops failing on stops a round each
//! time its rest ends, and with the rest after a stop one such leaves
//! the others unread some eleven rounds in thirty, said in the
//! journal each time: known, and the price of an outage costing no
//! more. A stop at another unit of the conversation while one is held
//! rests every unit of it as long, unless Slack has read that unit
//! since: a cell naming a new thread each round would else stop every
//! round. Known too, and not capped: such a cell costs the others two
//! or three stopped rounds a rest, and one for each rested unit named
//! yet, whose stops count toward nothing; and an outage three stopped
//! rounds long rests once a conversation of several units. What
//! waits on the person is counted from what the round already read,
//! and costs Slack one ask of what a conversation is, a round at most,
//! for the newest message waiting where that isn't known yet. Where
//! a cell senses what waits, Slack is also searched for the person's
//! mentions, every other round and beyond the units a round reads, so
//! one in a thread's reply is told, which no history gives; a search
//! it refuses rests as a unit it won't read does (`mentioned.rs`).
//! With nothing wanted, Slack is asked nothing. It only ever reads:
//! `conversations.history`, `conversations.replies`,
//! `conversations.info` and `search.messages`.
//!
//! A node that refuses a line of what was found still took the others,
//! and one that answers nothing fails to say what is wanted first, so a
//! refusal rests nothing: the round after it reads on.
//!
//! The journal says how the rounds go, each change once: how many units
//! cells sense, how many of them nothing here reads and how many Slack
//! won't read or kept failing on; that Slack stopped a round, and that it
//! answers again; and the node's own reason where it didn't say what is
//! wanted or take what was found, the latter with where to look first.
//! Each round also answers how it went ([`Went`]), which the receptor
//! says, so a daemon that reads nothing it was asked to, Slack refusing
//! every unit of it, shows failing on the node's networks.

mod direct;
mod mentioned;
mod round;
mod sorts;
mod unit;
mod waits;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sense_reader::run::{Ran, ended_well, run, said_on};
use sense_reader::unit::Unit;
use serde_json::{Map, Value, json};

use crate::unreads::Said;
use crate::unreads::State;
use crate::{Account, Slack, refuses_the_sign_in};

pub use mentioned::{Mention, mentions};
pub use round::Round;
pub use sorts::{RESTS_UNSAID, Sorts, Stop};
pub use unit::{Listed, Sort, Wanted, is_id, is_stamp, newest, sort_of, thread, wanted};
pub use waits::{FOUND_BEFORE, HELD_ROUNDS, Waits};

/// The source, as its units open.
pub const SOURCE: &str = "slack";

/// The most units Slack is asked of in one round.
pub const MOST_A_ROUND: usize = 6;

/// The rounds a unit Slack wouldn't read is left unasked: ten minutes of
/// them, since what Slack refuses a sign-in it seldom grants a round on.
pub const RESTS_UNREAD: u32 = 20;

/// The rounds nothing is asked of Slack for cells once it stopped one:
/// five minutes of them, so a limit met reading for cells is met no
/// more often than that.
pub const RESTS_STOPPED: u32 = 10;

/// The rounds the node must take in a row before what it last refused
/// is forgotten, so a refusal that comes and goes with which units a
/// round held is said once and not at each turn.
const FORGETS_AFTER: u32 = 20;

/// How long the node has to say what its cells want, or to take what
/// was found: either is a word to its socket, answered in milliseconds,
/// so one that takes this long is hung, and the daemon's round goes on.
const PATIENCE: Duration = Duration::from_secs(10);

/// What is said with a node's refusal of what was found, of where to
/// look first.
const STARTS_AGAIN: &str = "A node reads the machine's table of senses only as it starts, so \
                            where that table changed since, the node must start again";

/// The longest word mycelium takes as a part a table of senses lists,
/// which the workspace's is.
const LONGEST_WORD: usize = 32;

/// The words Slack answers a fault of its own with, on any method, which
/// say nothing of the unit asked of: each stops the round, as no answer
/// does, rather than resting the unit as one the sign-in can't read.
pub(crate) const PASSING_FAULTS: [&str; 5] = [
    "ratelimited",
    "internal_error",
    "fatal_error",
    "service_unavailable",
    "request_timeout",
];

/// Why a unit's read gave nothing to hand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Short {
    /// Slack answered that this unit can't be read with the sign-in, as
    /// a channel the person isn't in, or holds nothing, or wouldn't say
    /// what sort of conversation it is: the next is read.
    Unread,
    /// Slack says the conversation is a direct message: nothing was
    /// asked of it, nor will be, and the next is read.
    Direct,
    /// Slack refused the sign-in, or asked to be left alone, or failed,
    /// or couldn't be reached: nothing more is asked this round.
    Stop,
}

/// Why Slack's answer `said` gives nothing, or none where it is `ok`.
/// Its own word for it is dropped, so no word of Slack's reaches a
/// journal from here.
fn short(said: &Value) -> Option<Short> {
    if said.get("ok").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let error = said.get("error").and_then(Value::as_str).unwrap_or("");
    Some(
        if refuses_the_sign_in(error) || PASSING_FAULTS.contains(&error) {
            Short::Stop
        } else {
            Short::Unread
        },
    )
}

/// How one round of reading for cells went, which the receptor says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    /// Cells want nothing of Slack that is read here, so nothing was
    /// read for them.
    Idle,
    /// What cells want was asked of the node, read as far as a round
    /// reads and taken by the node.
    Read,
    /// Nothing wanted of Slack was read, or what was read wasn't taken:
    /// the sign-in is of another workspace, the node didn't say what is
    /// wanted or take what was found, Slack stopped the round or is
    /// left alone after stopping one, or Slack won't read any unit of
    /// those read here.
    Failed,
}

/// What was last said of the node, the round's counts and Slack's
/// stops, each in a slot of its own, so a change in one is said once
/// and never unsays another.
#[derive(Debug, Default)]
struct Told {
    /// The node's last refusal, as it is told apart from the next, and
    /// the rounds it has taken in a row since.
    node: Option<(String, u32)>,
    /// The last line of counts.
    round: Option<String>,
    /// Whether a cell has wanted a unit read here since this started.
    wanted: bool,
    /// Whether Slack stopped a round with none answered since.
    stopped: bool,
    /// Whether the sign-in was last of another workspace than is read.
    foreign: bool,
}

/// Where cells' senses of Slack are asked and handed: mycelium, the
/// realm, and the word the machine gives the workspace signed in to.
#[derive(Debug)]
pub struct Sense {
    mycelium: PathBuf,
    realm: String,
    workspace: String,
    /// The id Slack gives the workspace read for cells: the one the
    /// machine names, or else the first signed in to since the daemon
    /// started. A sign-in of any other reads nothing for cells.
    team: Option<String>,
    /// The unit Slack last answered of, after which the next round
    /// takes up.
    after: Option<Unit>,
    /// Each unit Slack wouldn't read, and the rounds it rests yet.
    refused: BTreeMap<Unit, u32>,
    /// The rounds yet in which Slack is asked nothing, after a stop.
    resting: u32,
    /// What sort Slack answered each conversation is.
    sorts: Sorts,
    /// What waits on the person, as cells are told of it.
    waits: Waits,
    told: Told,
    /// Whether what is read with is lent to the machine, so a unit of a
    /// direct message is read for its cell (`direct.rs`).
    lent: bool,
    /// The asking rounds yet before Slack is next searched for the
    /// person's mentions (`mentioned.rs`).
    search_in: u32,
}

impl Sense {
    /// The sense the machine declares, if it declares one whole: an
    /// absolute mycelium, a realm of its letters, a workspace that can
    /// be a unit's part and a word of a table of senses and, where it
    /// names the workspace's id, an id.
    pub fn named(
        program: Option<OsString>,
        realm: Option<OsString>,
        workspace: Option<OsString>,
        team: Option<OsString>,
    ) -> Option<Self> {
        let mycelium = PathBuf::from(program?);
        let realm = realm?.into_string().ok()?;
        let workspace = workspace?.into_string().ok()?;
        let team = match team {
            Some(team) => Some(team.into_string().ok().filter(|team| is_id(team))?),
            None => None,
        };
        let lettered = |word: &str, first: fn(&u8) -> bool| {
            word.as_bytes().first().is_some_and(first)
                && word
                    .bytes()
                    .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == b'-')
        };
        let sound = mycelium.is_absolute()
            && lettered(&realm, |first| *first != b'-')
            && lettered(&workspace, u8::is_ascii_lowercase)
            && workspace.len() <= LONGEST_WORD;
        sound.then_some(Self {
            mycelium,
            realm,
            workspace,
            team,
            after: None,
            refused: BTreeMap::new(),
            resting: 0,
            sorts: Sorts::default(),
            waits: Waits::default(),
            told: Told::default(),
            lent: false,
            search_in: 0,
        })
    }

    /// The sense the service's environment declares, in `MYCELIUM`,
    /// `MYCELIUM_REALM`, `SLACK_SENSE_WORKSPACE` and, where the machine
    /// names the workspace's id, `SLACK_SENSE_TEAM`, with what waits
    /// told from now on.
    pub fn from_env() -> Option<Self> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            });
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("SLACK_SENSE_WORKSPACE"),
            std::env::var_os("SLACK_SENSE_TEAM"),
        )
        .map(|sense| Self {
            waits: Waits::since(now),
            ..sense
        })
    }

    /// One round, after slack-unreads read `said` and `listed`, the
    /// person's conversations as Slack listed them: asks the node what
    /// its cells want, reads it through `slack`, and hands the node what
    /// was found, answering how that went. How it went is said to
    /// `notes` only as that changes. A node that can't be asked or won't
    /// take what was found costs the daemon's own round nothing but the
    /// wait.
    pub fn round(
        &mut self,
        slack: &Slack,
        account: &Account,
        said: &Said,
        listed: &Listed,
        notes: &mut dyn Write,
    ) -> Went {
        if !self.signed_in_here(account, notes) {
            return Went::Failed;
        }
        let units = match self.wants() {
            Ok(units) => units,
            Err(why) => {
                let line = format!("<4>the node didn't say what its cells sense of Slack: {why}");
                self.refused_by_the_node(notes, &line, false);
                return Went::Failed;
            }
        };
        let shaped: Vec<(Unit, Wanted)> = units
            .iter()
            .filter_map(|unit| {
                wanted(unit, &self.workspace, &account.user).map(|wanted| (unit.clone(), wanted))
            })
            .collect();
        self.sorts.keep(|id| {
            let named = |(_, wanted): &(Unit, Wanted)| wanted.conversation() == Some(id);
            shaped.iter().any(named)
                || said.messages.iter().any(|message| message.channel == id)
                || self.waits.names(id)
        });
        let read = self.read_for_cells(&shaped, listed);
        let mentions = read.iter().find(|(_, wanted)| *wanted == Wanted::Mentions);
        let mentions = mentions.map(|(unit, _)| unit.clone());
        // Slack asked for a wait while reading for cells: it is left
        // alone until that is over, as after any stop.
        let quiet = slack.quiet().is_some();
        let asking = !quiet && self.resting == 0;
        // Whether Slack is left alone this round though a unit wants it.
        let searches = mentions.as_ref().is_some_and(|unit| self.searches(unit));
        let mut stopped = !asking
            && (read.iter().any(|(_, wanted)| wanted.asks())
                || searches
                || mentions.is_some() && self.unsorted(said, listed).is_some());
        let mut handed = Vec::new();
        for (unit, wanted) in self.due(&read, quiet) {
            let answer = self.sensed(slack, account, &wanted, listed);
            let short = answer.as_ref().err().copied();
            let goes_on = self.answered(&unit, &wanted, short, notes);
            if let Ok(fields) = answer {
                handed.push((unit, fields));
            }
            if !goes_on {
                stopped = true;
                break;
            }
        }
        if let Some(unit) = mentions {
            // Searched before what waits is told, so a mention found in
            // a thread's reply is told in the round that found it.
            if asking && !stopped {
                stopped = !self.searched(slack, account, &unit, notes);
            }
            // Asked after the units, so one's answer is never asked for
            // again here.
            if asking
                && !stopped
                && let Some(id) = self.unsorted(said, listed)
            {
                stopped = !self.sorted(slack, account, &id, notes);
            }
            let sorts = &self.sorts;
            if let Some(fields) = self.waits.fields(said, |id| sorts.of(id, listed)) {
                handed.insert(0, (unit, fields));
            }
        }
        self.tell_direct(&mut handed, &shaped, listed);
        self.sorts.tells(notes);
        let lines: String = handed
            .into_iter()
            .map(|(unit, fields)| {
                json!({"unit": unit.as_str(), "fields": fields}).to_string() + "\n"
            })
            .collect();
        if !lines.is_empty()
            && let Err(why) = self.found(lines)
        {
            let line = format!("<4>the node didn't take what its cells sense of Slack: {why}");
            self.refused_by_the_node(notes, &line, true);
            return Went::Failed;
        }
        self.taken_by_the_node(notes);
        // Counted after the asking, so a conversation Slack just said
        // is direct is counted as it will be from now on.
        let read = self.read_for_cells(&shaped, listed);
        let at_rest = read
            .iter()
            .filter(|(unit, wanted)| self.rests(unit, wanted));
        let (read, at_rest) = (read.len(), at_rest.count());
        let round = Round {
            wanted: units.len(),
            unread: units.len() - read,
            refused: at_rest,
        };
        self.told.wanted |= !shaped.is_empty();
        let line = round.line(self.told.wanted);
        if self.told.round.as_ref() != Some(&line) {
            say(notes, &line);
            self.told.round = Some(line);
        }
        match (stopped, read, read - at_rest) {
            (false, 0, _) => Went::Idle,
            (true, _, _) | (false, _, 0) => Went::Failed,
            (false, _, _) => Went::Read,
        }
    }

    /// Whether `unit` is at rest, Slack having refused it, twice
    /// stopped at it, said no sort of its conversation or stopped at
    /// two asks of that, and answered nothing of it since.
    fn rests(&self, unit: &Unit, wanted: &Wanted) -> bool {
        self.refused.contains_key(unit)
            || wanted
                .conversation()
                .is_some_and(|id| self.sorts.counted_at_rest(id))
    }

    /// The conversation Slack is to be asked the sort of so the newest
    /// message waiting on the person can be told ([`Waits::unsorted`]).
    fn unsorted(&self, said: &Said, listed: &Listed) -> Option<String> {
        let sorts = &self.sorts;
        let unsorted = self
            .waits
            .unsorted(said, |id| sorts.of(id, listed), |id| sorts.rests(id));
        unsorted.map(str::to_owned)
    }

    /// Asks Slack what sort the conversation `id` is, for what waits on
    /// the person, and answers whether the round goes on: a stop rests
    /// the asking and is held against `id`, as a unit's is.
    fn sorted(
        &mut self,
        slack: &Slack,
        account: &Account,
        id: &str,
        notes: &mut dyn Write,
    ) -> bool {
        if self.sorts.asked(slack, account, id) == Err(Short::Stop) {
            self.sorts.stopped(id, None, false);
            self.stops(notes);
            return false;
        }
        self.answers(notes);
        true
    }

    /// Whether the sign-in is of the workspace read for cells, said once
    /// each way it turns. That is the one the machine names by its id,
    /// and where it names none, the first signed in to since the daemon
    /// started, said by its id so the machine can name it. A sign-in of
    /// another reads nothing for cells: its ids would be read as this
    /// workspace's units. Nor does one that names no workspace.
    fn signed_in_here(&mut self, account: &Account, notes: &mut dyn Write) -> bool {
        if self.team.is_none() && is_id(&account.team) {
            say(
                notes,
                &format!(
                    "<5>cells' senses of Slack are read from the workspace signed in to, {}, \
                     and from no other until the daemon starts again, since the machine names \
                     none by its id",
                    account.team
                ),
            );
            self.team = Some(account.team.clone());
        }
        let foreign = self.team.as_ref() != Some(&account.team);
        if foreign != self.told.foreign {
            say(
                notes,
                if foreign {
                    "<4>the sign-in is of another workspace than the one read for cells, so \
                     nothing of Slack is read for them"
                } else {
                    "<5>the sign-in is of the workspace read for cells again"
                },
            );
            self.told.foreign = foreign;
        }
        !foreign
    }

    /// The units Slack is asked of this round: none while it rests after
    /// a stop or is `quiet`, having asked for a wait; otherwise those
    /// after the one answered last, by their
    /// order, then round again from the first, at most [`MOST_A_ROUND`],
    /// so each gets its turn however many there are. What waits on the
    /// person isn't one, and a unit Slack wouldn't read, or whose
    /// conversation rests, rests its rounds out first. Each round that
    /// asks counts one off every such rest, wanted or not, so dropping
    /// a unit and naming it again ends no rest early, and a unit no
    /// longer wanted is forgotten once its rest is over.
    fn due(&mut self, read: &[(Unit, Wanted)], quiet: bool) -> Vec<(Unit, Wanted)> {
        let wanted: BTreeSet<&Unit> = read.iter().map(|(unit, _)| unit).collect();
        self.refused
            .retain(|unit, rests| *rests > 0 || wanted.contains(unit));
        if self.resting > 0 {
            self.resting -= 1;
            return Vec::new();
        }
        if quiet {
            return Vec::new();
        }
        let mut asked: Vec<(Unit, Wanted)> = read
            .iter()
            .filter(|(unit, wanted)| {
                wanted.asks()
                    && self.refused.get(unit).is_none_or(|rests| *rests == 0)
                    && !wanted.conversation().is_some_and(|id| self.sorts.rests(id))
            })
            .cloned()
            .collect();
        for rests in self.refused.values_mut() {
            *rests = rests.saturating_sub(1);
        }
        self.sorts.turned();
        asked.sort();
        asked.dedup();
        let from = self
            .after
            .as_ref()
            .map_or(0, |after| asked.partition_point(|(unit, _)| unit <= after));
        asked.rotate_left(from);
        asked.truncate(MOST_A_ROUND);
        asked
    }

    /// What `wanted` holds now, asked of Slack, once Slack has said its
    /// conversation is a channel: one it hasn't said the sort of is
    /// asked that first, and one it wouldn't say it of is asked nothing
    /// while that rests.
    fn sensed(
        &mut self,
        slack: &Slack,
        account: &Account,
        wanted: &Wanted,
        listed: &Listed,
    ) -> Result<Map<String, Value>, Short> {
        // What waits is counted from what the round already read.
        let Some(channel) = wanted.conversation() else {
            return Err(Short::Unread);
        };
        if self.sorts.rests(channel) {
            return Err(Short::Unread);
        }
        let sort = match self.sorts.of(channel, listed) {
            Some(sort) => sort,
            None => self.sorts.asked(slack, account, channel)?,
        };
        if sort == Sort::Direct && !self.lent {
            return Err(Short::Direct);
        }
        let asked = match wanted {
            Wanted::Thread { thread, .. } => slack.ask(
                account,
                "conversations.replies",
                &[("channel", channel), ("ts", thread), ("limit", "1")],
            ),
            _ => slack.ask(
                account,
                "conversations.history",
                &[("channel", channel), ("limit", "1")],
            ),
        };
        let said = asked.map_err(|_| Short::Stop)?;
        if let Some(short) = short(&said) {
            return Err(short);
        }
        let held = match wanted {
            Wanted::Thread { .. } => thread(&said),
            _ => newest(&said),
        };
        held.ok_or(Short::Unread)
    }

    /// Takes how Slack answered of `unit`, which asks what `wanted`
    /// says, `short` saying why it gave nothing, and answers whether
    /// the round goes on. A unit answered, read or not, has had its
    /// turn; one Slack wouldn't read rests; and a stop rests the asking,
    /// said once until Slack answers again, and is held against the
    /// unit's conversation with the unit ([`Sorts::stopped`]). It
    /// leaves the unit its turn, first in the round that next asks,
    /// unless something rests for it, when the unit is passed over,
    /// resting as one Slack wouldn't read (as would what waits, were
    /// it ever asked) or with its conversation, with no rest of its
    /// own: the rounds after ask the others without it.
    fn answered(
        &mut self,
        unit: &Unit,
        wanted: &Wanted,
        short: Option<Short>,
        notes: &mut dyn Write,
    ) -> bool {
        let conversation = wanted.conversation();
        if short == Some(Short::Stop) {
            let rested = self.refused.contains_key(unit);
            let stop = match conversation {
                Some(id) => self.sorts.stopped(id, Some(unit), rested),
                None => Stop::RestsUnit,
            };
            if stop != Stop::Held {
                if stop == Stop::RestsUnit {
                    self.refused.insert(unit.clone(), RESTS_UNREAD);
                }
                self.after = Some(unit.clone());
            }
            self.stops(notes);
            return false;
        }
        self.after = Some(unit.clone());
        // Only an answer of the unit a round stopped at unsays its
        // stop, so no other's turn keeps it from its rest.
        if let Some(id) = conversation {
            self.sorts.answered(id, unit, short.is_none());
        }
        if short == Some(Short::Unread) {
            self.refused.insert(unit.clone(), RESTS_UNREAD);
        } else {
            self.refused.remove(unit);
        }
        self.answers(notes);
        true
    }

    /// Takes that Slack stopped a round: the asking rests, said once
    /// until Slack answers again.
    fn stops(&mut self, notes: &mut dyn Write) {
        self.resting = RESTS_STOPPED;
        if !self.told.stopped {
            say(
                notes,
                &format!(
                    "<4>Slack stopped a round of reading for cells: it refused the sign-in, \
                     asked to be left alone, failed or didn't answer. It is asked nothing \
                     for them for {RESTS_STOPPED} rounds, and this is said once until it \
                     answers"
                ),
            );
            self.told.stopped = true;
        }
    }

    /// Takes that Slack answered for cells, said once after a stop.
    fn answers(&mut self, notes: &mut dyn Write) {
        if self.told.stopped {
            say(notes, "<5>Slack answers for cells again");
            self.told.stopped = false;
        }
    }

    /// Says the node's refusal, `line`, unless it is the one said last.
    /// Where it was `handed` what was found, where to look first is
    /// said with it: this daemon starts again at each change of the
    /// machine and a node doesn't, so a node that won't take what it
    /// asked for is most often one still holding the table it started
    /// with. One that didn't say what is wanted is down, hung or not
    /// there to run, which its own words say. Two refusals are one
    /// where they differ only in their numbers: mycelium counts what it
    /// took before it says why it refused, and the counts turn with
    /// which units a round held.
    fn refused_by_the_node(&mut self, notes: &mut dyn Write, line: &str, handed: bool) {
        let told_apart = numberless(line);
        if self.told.node.as_ref().map(|(said, _)| said) != Some(&told_apart) {
            if handed {
                say(notes, &format!("{line}. {STARTS_AGAIN}"));
            } else {
                say(notes, line);
            }
        }
        self.told.node = Some((told_apart, 0));
    }

    /// Takes that the node did all a round asked of it: once it has for
    /// [`FORGETS_AFTER`] rounds in a row, what it last refused is said
    /// over and forgotten, so the next refusal is news.
    fn taken_by_the_node(&mut self, notes: &mut dyn Write) {
        let Some((_, taken)) = &mut self.told.node else {
            return;
        };
        *taken += 1;
        if *taken >= FORGETS_AFTER {
            say(
                notes,
                "<5>the node says what its cells sense of Slack and takes what is found again",
            );
            self.told.node = None;
        }
    }

    /// What the node's cells want of Slack, or why it said nothing.
    fn wants(&self) -> Result<Vec<Unit>, String> {
        let ran = self.mycelium("wants", Vec::new())?;
        if !ended_well(&ran) {
            return Err(said_on(&ran));
        }
        sense_reader::unit::wanted(&ran.said, SOURCE)
    }

    /// Hands the node `lines`, a unit each with what it holds.
    fn found(&self, lines: String) -> Result<(), String> {
        let ran = self.mycelium("found", lines.into_bytes())?;
        if ended_well(&ran) {
            Ok(())
        } else {
            Err(said_on(&ran))
        }
    }

    /// mycelium run for the realm's node to do `act` over Slack, by its
    /// path and never through a shell, `input` on its input. What it
    /// says back is of units, stamps, counts and ids, which is all it
    /// was ever handed.
    fn mycelium(&self, act: &str, input: Vec<u8>) -> Result<Ran, String> {
        let mut command = Command::new(&self.mycelium);
        command.args(["--realm", &self.realm, "receptors", act, SOURCE]);
        run(&mut command, input, PATIENCE, true)
            .map_err(|why| format!("{} couldn't be run: {why}", self.mycelium.display()))
    }
}

/// `line` with each run of digits as one `0`, so two lines that differ
/// only in their numbers read alike.
fn numberless(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut in_number = false;
    for each in line.chars() {
        if each.is_ascii_digit() {
            if !in_number {
                plain.push('0');
            }
            in_number = true;
        } else {
            plain.push(each);
            in_number = false;
        }
    }
    plain
}

/// Says `line` to `notes`.
fn say(notes: &mut dyn Write, line: &str) {
    // A journal that can't be written loses the line, not the round.
    let _ = writeln!(notes, "{line}");
}

/// Whether Slack can be read for cells this round: only while it took
/// the sign-in for the person's own round, which `said` is. A round
/// that didn't says its receptor failing by that alone.
pub fn may_ask(said: &Said) -> bool {
    said.state == State::Ok
}

#[cfg(test)]
mod grammar;
#[cfg(test)]
mod tests;
