//! Everything the daemon holds, behind the one lock the bus and the
//! shell's asks share: the notices, what arrivals are judged by, and the
//! signals owed to senders, which the daemon's loop sends in the order
//! they were owed. An arrival and every ask are here rather than in the
//! bus or the socket, so they're tested without either. Long because
//! half of it is those tests, which drive the one State through each ask
//! and arrival with helpers of their own.
//!
//! The shell asks, over its socket (src/main.rs), what Joel does to a
//! notice; each answers `{ done: true }`, or an error the shell can say:
//!
//! - `invoke { notice, action, token? }`: the action is done, as its
//!   sender hears it, the activation token first where the shell got one,
//!   and the notice closes unless its sender asked it stay (`resident`).
//! - `reply { notice, text }`: a reply sent in place, which closes it
//!   likewise.
//! - `dismiss { notices }` and `expire { notices }`: closed, put away or
//!   its time up.
//! - `rest`, `wake` and `raise { notice }`: off the screen, back, and back
//!   unread.
//! - `mark { notices, read, how? }`, `seen`, and `settle { standing }`. A
//!   notice marked read where it came from, `how` saying where, closes.
//! - `quiet { sharing }`: whether the shell holds notices while Joel
//!   shares his screen, which only the shell sees.
//!
//! Two answer with keys of the `notices` place's rows, and the rows past
//! its page beside them: `search { words }` those found, and
//! `rows { notices? }` every one's, or those of `notices`, in order.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::addressed::{Asked, Set, To};
use crate::held::{Closed, Holding};
use crate::judged::{Judge, kept_quiet};
use crate::notice::{Action, Kind, Notice, Urgency};
use crate::picture::{self, Pixels};
use crate::posted::{self, Answer};
use crate::row;
use crate::search::Searched;

/// How long a meeting's start counts as knocked for, in milliseconds:
/// twice the five minutes from its start the shell tells of it, so the
/// same start said again inside them is silent.
const STARTED: i64 = 600_000;

/// The least between two knocks from a sender that says the machine is
/// about to stop, in milliseconds: one that eases and says so again
/// inside it only wavered, as a battery does at its threshold.
const STOPPING: i64 = 600_000;

/// How long such a sender says nothing at all before its turn is taken
/// as over, in milliseconds. The battery's notice is the shell's, which
/// takes it back only while its card is open, so one Joel put away is
/// never said over; the machine waking at a critical charge after that
/// would else be silent, inside a turn nobody ended (VV0WMB,
/// 2026-12-17: where it's unsure whether an ask is new, it rings).
const SILENT: i64 = 3_600_000;

/// How a sender that says the machine is about to stop stands.
#[derive(Debug, Default)]
struct Turn {
    /// Whether it's in a turn: it said so, and has neither said less nor
    /// taken its notice back since.
    on: bool,
    /// When it last knocked.
    knocked: Option<i64>,
    /// When it last said anything.
    said: i64,
}

/// What a telling from such a sender comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// It says less than that, which ends a turn.
    Less,
    /// It begins a turn, and knocks.
    Knocks,
    /// It's said inside a turn already begun.
    Within,
    /// It begins a turn this long after its sender last knocked, in
    /// milliseconds, inside `STOPPING`.
    Lately(i64),
    /// It begins a turn its level or Quiet keeps from the screen.
    Kept,
}

/// A signal owed to the senders, as the specification names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    /// `NotificationClosed`: its id and why, by the specification's code.
    Closed(u32, u32),
    /// `ActivationToken`: its id and the token to raise a window with.
    Token(u32, String),
    /// `ActionInvoked`: its id and the action's key.
    Invoked(u32, String),
    /// `NotificationReplied`: its id and the reply.
    Replied(u32, String),
}

/// A notice as its sender sent it, `Notify`'s arguments.
#[derive(Debug, Default)]
pub struct Sent {
    pub app: String,
    pub replaces: u32,
    pub icon: String,
    pub summary: String,
    pub body: String,
    /// Each action's key and words, one after the other.
    pub actions: Vec<String>,
    /// Its hints that are words, numbers or a yes or no.
    pub hints: Map<String, Value>,
    /// Its picture, where it was sent as pixels.
    pub pixels: Option<Pixels>,
    pub expire: i32,
}

/// What a notice takes from the open one of its conversation whose
/// place it takes: that one's id and how many it had folded, and, while
/// that one lay unread, when one for Joel it stood for came, its kind
/// and when the conversation last knocked.
#[derive(Clone, Copy)]
struct Took {
    id: u32,
    folds: u32,
    stood: Option<i64>,
    kind: Option<Kind>,
    knocked: Option<i64>,
}

/// How long a conversation's knock keeps its later messages from
/// knocking while it lies unread, in milliseconds: half an hour. A read
/// the daemon is never told of, as of a thread's reply or a group's
/// message read in the program, would otherwise leave a conversation
/// silent for days, and a run left unread that long is worth a knock
/// again.
const KNOCKED: i64 = 1_800_000;

/// What the rule of one knock made of a notice judged to knock whose
/// conversation had knocked and lies unread, with how long since that
/// knock, in milliseconds; and what a turn's one knock made of one
/// saying the machine is about to stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ruled {
    /// Kept from knocking.
    Quiet(i64),
    /// Let knock, that knock being longer ago than `KNOCKED`.
    Lapsed(i64),
    /// Silent as it came, inside a turn its sender began and hasn't
    /// ended: the card Joel put away, said anew.
    Turn,
    /// Silent as it began a turn, its sender having knocked this long
    /// before, in milliseconds, inside `STOPPING`.
    Wavered(i64),
}

/// Holds a conversation to one knock while its letter lies unread
/// (2026-12-16: two people writing in runs made ten knocks in eighteen
/// minutes, and Joel had asked to be brought to what needs him, not
/// dinged at). One judged to knock is silent where a knock sounded for
/// its conversation inside `KNOCKED` and nothing of it was read since
/// (`knocked_at`, which it takes from the one whose place it took
/// unread), and lies for him from its own coming, as it would have had
/// it knocked. Only the shell's word that a knock sounded marks a
/// conversation (`knocked`), never the judging here: the shell holds a
/// knock while his screen is locked, he's marked away, his keys have
/// been still an hour or a call is on, and one held is never knocked
/// later, so a conversation marked as it's judged would stay silent
/// though no sound was made. The first of a conversation so always
/// knocks, and the next after he reads it, here or in its program,
/// knocks anew. A critical one always knocks. Only a chat program's
/// notice in a shape the machine knows for a conversation's is of one,
/// so only such a one is ever marked: a meeting's telling is left to
/// `once`, two reminders that came due are unrelated, two of a shape
/// not known under one title may be, and a mention the program says in
/// its own title is one the shell can't tell read there, so its next
/// would lie silent after he'd answered the first.
/// Answers what it made of one whose conversation had knocked.
fn one_knock(notice: &mut Notice, now: i64) -> Option<Ruled> {
    let ruled = notice.chimes && notice.urgency != Urgency::Critical;
    let knocked = notice.knocked_at.filter(|_| ruled)?;
    let since = now.saturating_sub(knocked).max(0);
    if since > KNOCKED {
        return Some(Ruled::Lapsed(since));
    }
    notice.chimes = false;
    notice.stands_for = Some(notice.at);
    Some(Ruled::Quiet(since))
}

/// What the shell's word that a knock sounded for a notice marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marked {
    /// Its conversation, on the notice of this id that lies open and
    /// unread: the one named, or the one that took its place since.
    On(u32),
    /// Nothing, as it's of no conversation: a meeting's, a reminder's,
    /// a mention said in its title, or one of a shape not known.
    Apart,
    /// Nothing, as none of its conversation lies open and unread, or
    /// no notice of that id is held.
    Gone,
}

/// What the daemon holds.
#[derive(Debug)]
pub struct State {
    pub holding: Holding,
    pub judge: Judge,
    /// Quiet.qml's file, read as each notice arrives.
    pub quiet: PathBuf,
    /// Whether the shell holds notices while Joel shares his screen.
    pub sharing: bool,
    /// Where pictures sent as pixels are written.
    pub pictures: PathBuf,
    /// Whether a notice has arrived, anew or said again in place, since
    /// the history's keeper last took this: a burst that holds an
    /// arrival is kept before any watch is told of it (keeper.rs).
    pub arrived: bool,
    /// Signals owed to senders, oldest first.
    pub owed: Vec<Signal>,
    /// What's to be asked of senders' daemons, by each notice's id and
    /// when it came, oldest first, which the daemon's loop asks on threads
    /// of their own so no arrival waits on one.
    pub asking: Vec<(u32, Asked, i64)>,
    /// The direct messages that came from a bot, by their notices' ids,
    /// oldest first, which the daemon's loop says in the journal, so a
    /// day's shows how many were counted with no sound.
    pub from_bots: Vec<u32>,
    /// What the rule of one knock made of those whose conversation had
    /// knocked and lies unread, by their notices' ids, oldest first,
    /// which the daemon's loop says in the journal, so a day's shows
    /// how long letters lay while messages came in silence, and how
    /// many knocks the rule's lapse let through.
    pub ruled: Vec<(u32, Ruled)>,
    /// The chat programs' notices that came in a shape the machine
    /// doesn't know, by their ids, oldest first, which the daemon's
    /// loop says in the journal, so a kind its program begins to send
    /// is found there and no one reads a title to find it.
    pub unknown: Vec<u32>,
    /// What the shell's word of a knock marked, by the id it named,
    /// oldest first, which the daemon's loop says in the journal: a
    /// notice's mark goes as it's read and may lie on another than the
    /// one named, so the notices kept can't show afterwards whether
    /// the shell's word came and what it did.
    pub marked: Vec<(u32, Marked)>,
    /// Every notice's texts made ready for the launcher's searches.
    searched: Searched,
    /// The paged places' rows their watches aren't served, by key, as
    /// last made, which a search or a `rows` ask answers with.
    unserved: BTreeMap<String, Value>,
    /// The meeting each sender that tells of them last knocked for, by
    /// its notice's summary, and when.
    knocked: BTreeMap<String, (String, i64)>,
    /// How each sender that says the machine is about to stop stands.
    turns: BTreeMap<String, Turn>,
}

impl State {
    /// Those kept from before are held to the levels given now, so one
    /// still open from when the machine drew cards is on no screen where
    /// it draws none.
    pub fn new(holding: Holding, judge: Judge, quiet: PathBuf, pictures: PathBuf) -> State {
        let mut holding = holding;
        holding.kept_to(|notice| judge.keeps(notice));
        State {
            holding,
            judge,
            quiet,
            sharing: false,
            pictures,
            arrived: false,
            owed: Vec::new(),
            asking: Vec::new(),
            from_bots: Vec::new(),
            ruled: Vec::new(),
            unknown: Vec::new(),
            marked: Vec::new(),
            searched: Searched::default(),
            unserved: BTreeMap::new(),
            knocked: BTreeMap::new(),
            turns: BTreeMap::new(),
        }
    }

    /// Leaves for the daemon's loop what follows one just judged: its
    /// sender's daemon is asked of it where only that can tell of it,
    /// and one that's a bot's direct message, or a chat program's in a
    /// shape not known, is said in the journal.
    fn queue(&mut self, id: u32, notice: &Notice, now: i64) {
        if let Some(asked) = self.judge.asks(notice) {
            self.asking.push((id, asked, now));
        }
        if self.judge.from_a_bot(notice) {
            self.from_bots.push(id);
        }
        if self.judge.of_no_shape_known(notice) {
            self.unknown.push(id);
        }
    }

    /// Takes what the daemon's loop owes the journal of notices that
    /// made no sound, the bots' direct messages, and of those the rule
    /// of one knock kept quiet or let knock again.
    pub fn silent(&mut self) -> (Vec<u32>, Vec<(u32, Ruled)>) {
        (
            std::mem::take(&mut self.from_bots),
            std::mem::take(&mut self.ruled),
        )
    }

    /// Takes what the daemon's loop owes the journal of the chat
    /// programs' notices that came in a shape not known.
    pub fn unforeseen(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.unknown)
    }

    /// Takes what the daemon's loop owes the journal of what the
    /// shell's word of each knock marked.
    pub fn marks(&mut self) -> Vec<(u32, Marked)> {
        std::mem::take(&mut self.marked)
    }

    /// The shell said a knock sounded for these (`knocked`): each one's
    /// conversation is marked as having knocked now, on its notice that
    /// lies open and unread, which is the one named or the one that
    /// took its place unread since. One he read or put away marks
    /// nothing, whatever of its conversation came after, nor does one
    /// that's of no conversation, as a meeting's. What each marked is
    /// left for the journal. Answers whether any was marked.
    fn knocked(&mut self, ids: &[u32], now: i64) -> bool {
        let folded = Some(Closed::Folded.said());
        let mut any = false;
        for id in ids {
            let made = match self.holding.get(*id) {
                None => Marked::Gone,
                Some(named) if !self.judge.of_a_conversation(named) => Marked::Apart,
                Some(named) => {
                    let taken =
                        named.left.as_deref() == folded && named.read_how.as_deref() == folded;
                    let lies = |open: &&Notice| {
                        let same = open.app == named.app && open.summary == named.summary;
                        open.live && !open.transient && !open.read && same
                    };
                    let open = self.holding.notices().iter().find(lies);
                    let open = open.filter(|_| named.live || taken);
                    open.map_or(Marked::Gone, |open| Marked::On(open.id))
                }
            };
            if let Marked::On(open) = made {
                any |= self.holding.knocked(open, now);
            }
            self.marked.push((*id, made));
        }
        any
    }

    /// What a notice that replaces nothing takes from the open one of
    /// its program and conversation, where one is open.
    fn taking(&self, sent: &Sent) -> Option<Took> {
        if sent.summary.is_empty() {
            return None;
        }
        let open = self.holding.notices().iter().find(|open| {
            open.live && !open.transient && open.app == sent.app && open.summary == sent.summary
        })?;
        let his = open.chimes || open.followed;
        let stood = if his { Some(open.at) } else { open.stands_for };
        let unread = !open.read;
        Some(Took {
            id: open.id,
            folds: open.folds,
            stood: stood.filter(|_| unread),
            kind: open.notice_kind.filter(|_| unread),
            knocked: open.knocked_at.filter(|_| unread),
        })
    }

    /// Holds a meeting's start to one knock: its notice judged to knock
    /// is silent where its sender knocked for the same meeting, told by
    /// its summary, inside `STARTED`. The shell says a begun meeting
    /// again, anew or in place and raised, whenever its piece stops
    /// being told and comes back, as when Joel closes its call or the
    /// calendar's daemon restarts, and nobody began waiting on him then.
    /// One said in place after its knock so loses the mark, which only
    /// a raise would sound.
    fn once(&mut self, notice: &mut Notice, now: i64) {
        if !notice.chimes || !self.judge.of_meetings(notice) {
            return;
        }
        let sender = notice.app.to_lowercase();
        let knocked = self.knocked.get(&sender).is_some_and(|(meeting, at)| {
            *meeting == notice.summary && now.saturating_sub(*at) <= STARTED
        });
        if knocked {
            notice.chimes = false;
        } else {
            self.knocked.insert(sender, (notice.summary.clone(), now));
        }
    }

    /// What a telling comes to from a sender that says the machine is
    /// about to stop, judged already, and keeps how that sender stands.
    /// Its turn begins as it first says so and ends only as the sender
    /// says less or takes its notice back (`taken_back`), or has said
    /// nothing for `SILENT`: Joel putting its card away ends none, since
    /// the disk is as full as it was and he knows (VV0WMB, 2026-12-17:
    /// nothing rings again unless what it asks changed). A turn knocks
    /// once, as it begins, where its card would show and its sender
    /// hasn't knocked inside `STOPPING`; one that began silent stays so.
    fn turn(&mut self, notice: &Notice, now: i64) -> Told {
        let turn = self.turns.entry(notice.app.to_lowercase()).or_default();
        let unsaid = now.saturating_sub(turn.said) > SILENT;
        turn.said = now;
        if !self.judge.stopping(notice) {
            turn.on = false;
            return Told::Less;
        }
        if turn.on && !unsaid {
            return Told::Within;
        }
        turn.on = true;
        if !notice.chimes {
            return Told::Kept;
        }
        let since = turn.knocked.map(|at| now.saturating_sub(at).max(0));
        if let Some(since) = since.filter(|since| *since <= STOPPING) {
            return Told::Lately(since);
        }
        turn.knocked = Some(now);
        Told::Knocks
    }

    /// Holds one from a sender that says the machine is about to stop
    /// to its turn's one knock (`turn`), `chimed` being whether the one
    /// it's said over in place knocked, none for one arriving. One said
    /// inside a turn stands as it did in place and is silent anew, which
    /// the journal is left to say with one that only wavered. Answers
    /// whether it knocks now.
    fn stopping(&mut self, notice: &mut Notice, chimed: Option<bool>, now: i64) -> bool {
        if !self.judge.of_stopping(notice) {
            return false;
        }
        let told = self.turn(notice, now);
        notice.chimes = match told {
            Told::Knocks => true,
            Told::Within => chimed.unwrap_or(false),
            Told::Less | Told::Lately(_) | Told::Kept => false,
        };
        match told {
            Told::Within if chimed.is_none() => self.ruled.push((notice.id, Ruled::Turn)),
            Told::Lately(since) => self.ruled.push((notice.id, Ruled::Wavered(since))),
            _ => {}
        }
        told == Told::Knocks
    }

    /// Their sender took these back, which ends its turn of saying the
    /// machine is about to stop: the disk has room again, or the battery
    /// charges. One Joel put away first is still heard taken back where
    /// its sender closes it over the bus, as the disk guard does.
    fn taken_back(&mut self, ids: &[u32]) {
        for id in ids {
            let sender = self
                .holding
                .get(*id)
                .filter(|notice| self.judge.of_stopping(notice))
                .map(|notice| notice.app.to_lowercase());
            if let Some(turn) = sender.and_then(|sender| self.turns.get_mut(&sender)) {
                turn.on = false;
            }
        }
    }

    /// Whether one said again in place knocks, set on it, answering
    /// whether it's to be raised here. It knocks as it was judged, but
    /// for a meeting's, which knocks as the shell raises it at its
    /// start, and one that begins a turn of saying the machine is about
    /// to stop, which the daemon raises itself: the shell knocks for one
    /// said in place only as it's raised, and the disk guard raises
    /// nothing.
    fn said_again(&mut self, notice: &mut Notice, quiet: bool, now: i64) -> bool {
        let was = self.holding.get(notice.id);
        let chimed = was.is_some_and(|was| was.chimes);
        notice.chimes = self.judge.knocks(notice, quiet).unwrap_or(chimed);
        self.once(notice, now);
        self.stopping(notice, Some(chimed), now)
    }

    /// Takes the paged places' rows their watches aren't served now, each
    /// row by its key, for the searches and `rows` asks answered from then
    /// on.
    pub fn unserved(&mut self, rows: BTreeMap<String, Value>) {
        self.unserved = rows;
    }

    /// The keys of a paged place's rows in its order, the `notices`
    /// place's or History's, which has the read alone but the shell's own:
    /// every notice's there or those of `only`, and of `source` alone where
    /// it's named, Desktop's or Slack's, with beside them, by key, each row
    /// its watch isn't served.
    fn rows(&self, place: &str, only: Option<&[u32]>, source: Option<&str>) -> Value {
        let only: Option<BTreeSet<u32>> = only.map(|ids| ids.iter().copied().collect());
        let history = place == row::HISTORY;
        let mut notices: Vec<&Notice> = self
            .holding
            .notices()
            .iter()
            .filter(|notice| (history && notice.in_history()) || (!history && !notice.transient))
            .filter(|notice| only.as_ref().is_none_or(|ids| ids.contains(&notice.id)))
            .filter(|notice| source.is_none_or(|source| notice.source() == source))
            .collect();
        // History's are in its rows' order, newest done with first.
        if history {
            notices.sort_by_key(|notice| std::cmp::Reverse(notice.done_at()));
        }
        let keys: Vec<String> = notices
            .iter()
            .map(|notice| format!("row:{place}:{}", notice.id))
            .collect();
        let rows: Map<String, Value> = keys
            .iter()
            .filter_map(|key| Some((key.clone(), self.unserved.get(key)?.clone())))
            .collect();
        json!({ "keys": keys, "rows": rows })
    }

    /// Takes a notice sent over the bus, answering the id it's known by:
    /// the one it replaces, while that's open, else one never given. One
    /// that replaces nothing, from a program and conversation with one
    /// open, as Slack's that never say what they replace, takes that
    /// one's place, counting it: Joel wants a card a conversation, not one
    /// a message (1JQPPC's wish 1, 2026-11-12). The one whose place it
    /// takes is read as it's folded, so where that one was for Joel and
    /// unread, to him or a reply in a thread he follows, this stands for
    /// it from when it came (`stands_for`): a reply is told by nothing
    /// but its notice lying for him, and a busy channel's next post took
    /// that with it. It's dated as the one it stands for, so a post lays
    /// nothing anew once he's been in the program's window since. It's
    /// the heavier kind of the two as well, since the conversation's one
    /// notice is all that's left to say an unread one to him is there.
    /// One said again in place keeps its judging, but is the kind its
    /// new words say, lighter as well as heavier, whatever it took from
    /// one whose place it took or was told by its sender's daemon: those
    /// that say one again, the shell's own and the disk guard, take no
    /// other's place and are asked of by nothing. One that turns in
    /// place to say the machine is about to stop knocks and is raised
    /// (`said_again`), its sender held to one knock a turn however it's
    /// said (`turn`). One judged to knock
    /// whose conversation knocked with nothing of it read since makes no
    /// sound (`one_knock`), and is left for the journal to say.
    pub fn notify(&mut self, sent: Sent, now: i64) -> u32 {
        self.arrived = true;
        let replacing = sent.replaces != 0 && self.holding.is_live(sent.replaces);
        let id = if replacing {
            sent.replaces
        } else {
            self.holding.new_id()
        };
        let folding = (!replacing).then(|| self.taking(&sent)).flatten();
        let (actions, reply) = split(&sent.actions);
        let hint = |name: &str| sent.hints.get(name).and_then(Value::as_str).unwrap_or("");
        let yes = |name: &str| {
            sent.hints
                .get(name)
                .and_then(Value::as_bool)
                .unwrap_or(false)
        };
        let urgency = sent
            .hints
            .get("urgency")
            .and_then(Value::as_u64)
            .and_then(|byte| u8::try_from(byte).ok())
            .map_or(Urgency::Normal, Urgency::from_byte);
        let path = [hint("image-path"), hint("image_path")]
            .into_iter()
            .find(|path| !path.is_empty())
            .unwrap_or("");
        let picture = match &sent.pixels {
            Some(pixels) => picture::write(pixels, &picture::file_for(&self.pictures, id, now))
                .unwrap_or_default(),
            None => picture::named(path, &sent.icon),
        };
        let mut notice = Notice {
            id,
            at: now,
            entry: hint("desktop-entry").to_owned(),
            category: hint("category").to_owned(),
            transient: yes("transient"),
            resident: yes("resident"),
            app: sent.app,
            icon: sent.icon,
            summary: sent.summary,
            body: sent.body,
            actions,
            reply,
            urgency,
            hints: sent.hints,
            expire: sent.expire,
            picture,
            folds: folding.map_or(0, |took| took.folds + 1),
            stands_for: folding.and_then(|took| took.stood),
            knocked_at: folding.and_then(|took| took.knocked),
            ..Notice::default()
        };
        if let Some(took) = folding {
            self.close(took.id, Closed::Folded, now);
        }
        let quiet = self.sharing || kept_quiet(&self.quiet, now);
        let mut stops = false;
        if replacing {
            notice.notice_kind = self.judge.kind(&notice);
            stops = self.said_again(&mut notice, quiet, now);
            let was = self.holding.get(id).map(|was| was.picture.clone());
            if let Some(was) = was.filter(|was| *was != notice.picture) {
                picture::forget(&was, &self.pictures);
            }
        } else {
            self.judge.judge(&mut notice, quiet);
            self.once(&mut notice, now);
            self.stopping(&mut notice, None, now);
            if let Some(ruled) = one_knock(&mut notice, now) {
                self.ruled.push((id, ruled));
            }
            let took = folding.and_then(|took| took.kind);
            notice.notice_kind = notice.notice_kind.max(took);
            self.queue(id, &notice, now);
        }
        let passing = notice.picture.clone();
        if let Some(why) = self.holding.arrive(notice) {
            picture::forget(&passing, &self.pictures);
            self.owed.push(Signal::Closed(id, why as u32));
        }
        if stops {
            self.holding.raise(id, now);
        }
        for gone in self.holding.trim() {
            picture::forget(&gone, &self.pictures);
        }
        id
    }

    /// Its sender's daemon said whether one asked of was a post, `post`,
    /// or couldn't say. Where that makes it stand otherwise to Joel, it's
    /// judged so again and raised, while it's still open and unread: one
    /// batched that wasn't a post is a reply in a thread he follows, with
    /// no sound, and one read as such a reply that was a post is to him,
    /// and sounds. One a newer from its conversation took the place of
    /// before the answer came isn't lost: where it would sound, the one
    /// that took its place is judged so and raised, and where it would
    /// lie for him, that one stands for it; one he'd read before its
    /// place was taken asks nothing of what took it. An answer never
    /// takes the letter one had: where notices have come to be held
    /// since, it would sound nothing, so it lies as it did. Its kind is
    /// what the answer makes it all the same, held or gone from the
    /// screen, as is the kind of what took its place, while unread: what
    /// a thing is doesn't wait on its card. An answer never makes one
    /// lighter than the kind it took from an unread one whose place it
    /// took. One an answer would have knock is held to its
    /// conversation's one knock as an arrival is (`one_knock`), and one
    /// that already knocks or that rule kept quiet, itself or what took
    /// its place, isn't raised again. Answers whether it changed, or
    /// was found to be to him as it already stood.
    pub fn told(&mut self, id: u32, post: Option<bool>, now: i64) -> bool {
        let asked = self.holding.get(id);
        let to = asked.and_then(|asked| self.judge.told(asked, post));
        to.is_some_and(|to| self.stands(id, to, now))
    }

    /// Its sender's daemon answered for one asked of, or didn't: one
    /// said to name him, a post or a thread's reply, is judged as
    /// `named` does, and any other answer or none as `told` does, never
    /// both. Answers whether it changed.
    pub fn answered(&mut self, id: u32, answer: Answer, now: i64) -> bool {
        if let Answer::Named(_) = answer {
            self.named(id, now)
        } else {
            self.told(id, answer.post(), now)
        }
    }

    /// A chat program's daemon said what Joel set in the program, or
    /// couldn't, `None`. What it said is what its notices are judged by
    /// from now on; where it couldn't, what it last said stands, since
    /// a daemon that can't say hasn't said he set nothing. While the
    /// daemon says it's still learning his bots, as for its first
    /// minutes after a boot took its own list of them, each bot it said
    /// before stands beside those it says now: a list still filling
    /// isn't one a bot left, and a bot's message would knock until it
    /// was named again. One it says a person goes by the name of
    /// doesn't stand: a person silenced costs more than a bot that
    /// knocks. Answers how long until it's asked again.
    pub fn set(&mut self, sender: &str, set: Option<Set>) -> Duration {
        let Some(mut set) = set else {
            return posted::RETRY;
        };
        if let Some(addressed) = self.judge.addressed.get_mut(sender) {
            if set.learning {
                let known = std::mem::take(&mut addressed.set.bots);
                let said = |bot: &String| set.bots.contains(bot) || set.not_bots.contains(bot);
                let unsaid = known.into_iter().filter(|bot| !said(bot));
                set.bots.extend(unsaid.collect::<Vec<_>>());
            }
            addressed.set = set;
        }
        posted::STANDS
    }

    /// Its sender's daemon said one asked of was a post, or a reply in
    /// a thread, that names Joel in the program's own markup, as by a
    /// group he's in, which its words may not show. It's to him wherever
    /// it came, in a channel he reads every message of too, where a post
    /// is otherwise one of the many and a reply one kept with no sound;
    /// judged so again and raised as `told` does. Answers whether
    /// it changed.
    pub fn named(&mut self, id: u32, now: i64) -> bool {
        let asked = self.holding.get(id);
        let to = asked.and_then(|asked| self.judge.named(asked));
        to.is_some_and(|to| self.stands(id, to, now))
    }

    /// Has one asked of stand `to` Joel, as its sender's daemon's answer
    /// makes it, and whatever took its place with it.
    fn stands(&mut self, id: u32, to: To, now: i64) -> bool {
        let quiet = self.sharing || kept_quiet(&self.quiet, now);
        let judge = &self.judge;
        let Some(asked) = self.holding.get(id) else {
            return false;
        };
        let mut judged = asked.clone();
        judge.again(&mut judged, quiet, to);
        let ruled = &mut self.ruled;
        let again = |notice: &mut Notice| {
            let took = notice.notice_kind;
            judge.again(notice, quiet, to);
            notice.notice_kind = notice.notice_kind.max(took);
            if let Some(made) = one_knock(notice, now) {
                ruled.push((notice.id, made));
            }
        };
        // One that already knocks, or was kept from knocking by its
        // conversation's one knock, is to him already: an answer that
        // says so moves nothing of it, and is counted all the same.
        let his = |open: &Notice| open.chimes || open.stands_for == Some(open.at);
        if asked.left.as_deref() != Some(Closed::Folded.said()) {
            let taken = asked.followed && !judged.chimes && !judged.followed;
            let stood = judged.chimes && his(asked);
            let raised = !taken && !stood && self.holding.judged_again(id, now, again);
            return self.holding.weigh(id, judged.notice_kind) || raised || stood;
        }
        if asked.read_how.as_deref() != Some(Closed::Folded.said()) {
            return false;
        }
        let took = self.holding.notices().iter().find(|open| {
            open.live && !open.transient && open.app == judged.app && open.summary == judged.summary
        });
        let Some((took, stood)) = took.map(|open| (open.id, judged.chimes && his(open))) else {
            return false;
        };
        let raised = if judged.chimes {
            !stood && self.holding.judged_again(took, now, again)
        } else {
            judged.followed && self.holding.stand_for(took, judged.at)
        };
        self.holding.weigh(took, judged.notice_kind) || raised || stood
    }

    /// Its sender withdrew one, `CloseNotification`.
    pub fn withdraw(&mut self, id: u32, now: i64) {
        self.taken_back(&[id]);
        self.close(id, Closed::Withdrawn, now);
    }

    fn close(&mut self, id: u32, why: Closed, now: i64) -> bool {
        let picture = self
            .holding
            .get(id)
            .map(|notice| (notice.transient, notice.picture.clone()));
        let closed = self.holding.close(id, why, now);
        if closed {
            self.owed.push(Signal::Closed(id, why as u32));
            if let Some((true, picture)) = picture {
                picture::forget(&picture, &self.pictures);
            }
        }
        closed
    }

    /// Answers one of the shell's asks, and whether it changed anything
    /// held.
    pub fn ask(&mut self, said: &Value, now: i64) -> (Value, bool) {
        let one = said["notice"]
            .as_u64()
            .and_then(|id| u32::try_from(id).ok());
        let many: Vec<u32> = said["notices"]
            .as_array()
            .map(|ids| {
                ids.iter()
                    .filter_map(Value::as_u64)
                    .filter_map(|id| u32::try_from(id).ok())
                    .collect()
            })
            .unwrap_or_default();
        let done = |changed: bool| (json!({ "done": true }), changed);
        match said["ask"].as_str().unwrap_or("") {
            "invoke" => self.invoke(one, said["action"].as_str().unwrap_or(""), said, now),
            "reply" => self.reply(one, said["text"].as_str().unwrap_or(""), now),
            "dismiss" => done(self.close_all(&many, Closed::Dismissed, now)),
            "expire" => done(self.close_all(&many, Closed::Expired, now)),
            "rest" => done(one.is_some_and(|id| self.holding.rest(id))),
            "wake" => done(one.is_some_and(|id| self.holding.wake(id))),
            "raise" => done(one.is_some_and(|id| self.holding.raise(id, now))),
            "mark" => {
                let read = said["read"].as_bool().unwrap_or(true);
                let how = said["how"].as_str();
                let marked = self.holding.mark(&many, read, how, now);
                // The shell takes its own notice back so, as the battery's.
                if read && how == Some("withdrawn") {
                    self.taken_back(&many);
                }
                let elsewhere = read && how.is_some_and(|how| how != "withdrawn");
                done(marked | (elsewhere && self.close_read_elsewhere(now)))
            }
            "seen" => done(self.holding.seen()),
            "knocked" => done(self.knocked(&many, now)),
            "settle" => {
                let standing: BTreeSet<String> = said["standing"]
                    .as_array()
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                done(self.holding.settle(&standing))
            }
            "quiet" => {
                self.sharing = said["sharing"].as_bool().unwrap_or(false);
                done(false)
            }
            "rows" => match said["place"].as_str().unwrap_or(row::PLACE) {
                place @ (row::PLACE | row::HISTORY) => {
                    let only = said["notices"].is_array().then_some(many.as_slice());
                    (self.rows(place, only, said["source"].as_str()), false)
                }
                other => {
                    let why = format!("no paged place {other}");
                    (refused("unknown-place", &why), false)
                }
            },
            "search" => (
                self.searched.answer(
                    self.holding.notices(),
                    said["words"].as_str().unwrap_or(""),
                    &self.unserved,
                ),
                false,
            ),
            other => (refused("unknown-ask", &format!("no ask {other}")), false),
        }
    }

    /// Closes every one named, saying whether any was, rather than
    /// stopping at the first closed.
    /// Closes every notice still open that was read where it came from, as
    /// one of Slack's read in Slack: Slack never closes its own, so 24 read
    /// there still sat open in Super+N on 2026-11-12, waiting on Joel to
    /// put away what he'd already read. Each closes as its time being up,
    /// never as put away, which says Joel did it, and keeps where it was
    /// read for History. Every one is closed, not only those just marked,
    /// so those read before this rule close with the next.
    fn close_read_elsewhere(&mut self, now: i64) -> bool {
        let read: Vec<u32> = self
            .holding
            .notices()
            .iter()
            .filter(|notice| notice.live && notice.read && notice.read_how.is_some())
            .map(|notice| notice.id)
            .collect();
        self.close_all(&read, Closed::Expired, now)
    }

    fn close_all(&mut self, ids: &[u32], why: Closed, now: i64) -> bool {
        let mut any = false;
        for id in ids {
            any |= self.close(*id, why, now);
        }
        any
    }

    fn invoke(&mut self, id: Option<u32>, action: &str, said: &Value, now: i64) -> (Value, bool) {
        let Some(notice) = id
            .and_then(|id| self.holding.get(id))
            .filter(|notice| notice.live)
        else {
            return (refused("not-open", "that notice is no longer open"), false);
        };
        if !notice.actions.iter().any(|offered| offered.id == action) {
            return (
                refused("not-offered", &format!("it offers no {action}")),
                false,
            );
        }
        let (id, resident) = (notice.id, notice.resident);
        if let Some(token) = said["token"].as_str().filter(|token| !token.is_empty()) {
            self.owed.push(Signal::Token(id, token.to_owned()));
        }
        self.owed.push(Signal::Invoked(id, action.to_owned()));
        // Read as it's acted on where the ask says, as a row's acts each
        // read it, in the one change rather than another ask after.
        let read = said["read"] == true && self.holding.mark(&[id], true, None, now);
        let closed = !resident && self.close(id, Closed::Dismissed, now);
        (json!({ "done": true }), closed || read)
    }

    fn reply(&mut self, id: Option<u32>, text: &str, now: i64) -> (Value, bool) {
        let Some(notice) = id
            .and_then(|id| self.holding.get(id))
            .filter(|notice| notice.live)
        else {
            return (refused("not-open", "that notice is no longer open"), false);
        };
        if notice.reply.is_none() {
            return (refused("not-offered", "it takes no reply"), false);
        }
        let (id, resident) = (notice.id, notice.resident);
        self.owed.push(Signal::Replied(id, text.to_owned()));
        let closed = !resident && self.close(id, Closed::Dismissed, now);
        (json!({ "done": true }), closed)
    }
}

/// An ask refused, as the daemon interface says one.
fn refused(code: &str, message: &str) -> Value {
    json!({ "error": { "code": code, "message": message } })
}

/// The actions as offered, each key then its words, and the reply in
/// place, offered as the `inline-reply` action whose words are what its
/// line says before anything's typed. A list of odd length is offered
/// whole but for its last key, which has no words.
fn split(said: &[String]) -> (Vec<Action>, Option<String>) {
    let mut actions = Vec::new();
    let mut reply = None;
    for [id, text] in said.as_chunks::<2>().0 {
        if id == "inline-reply" {
            reply.get_or_insert_with(|| text.clone());
        } else {
            actions.push(Action {
                id: id.clone(),
                text: text.clone(),
            });
        }
    }
    (actions, reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notice::Kind;

    /// A state of its own, in a folder named for this file as well as
    /// the case: every file's cases run at once in one process, so a
    /// folder named by the case and the process alone was judged.rs's
    /// quiet case's too, and this one emptied it as that read it.
    fn state(name: &str) -> State {
        let folder =
            std::env::temp_dir().join(format!("notices-daemon-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        State::new(
            Holding::default(),
            Judge::default(),
            folder.join("quiet"),
            folder.join("pictures"),
        )
    }

    fn sent(summary: &str, actions: &[&str]) -> Sent {
        Sent {
            app: "mail".into(),
            summary: summary.into(),
            actions: actions.iter().map(|one| (*one).to_owned()).collect(),
            expire: -1,
            ..Sent::default()
        }
    }

    fn with_hint(mut sent: Sent, name: &str, value: Value) -> Sent {
        sent.hints.insert(name.into(), value);
        sent
    }

    /// A state whose judge knows Ada in Slack, with one channel she set
    /// to every message and a daemon to ask of its notices.
    fn asked_of(name: &str) -> State {
        let mut state = state(name);
        let addressed = r#"{"slack": {"posted": "chat.sock"}}"#;
        state.judge = Judge::default().addressing(addressed).expect("it reads");
        known_as_ada(&mut state, &["busy"]);
        state
    }

    /// Slack's daemon says Joel goes by Ada there and set these channels
    /// to tell every message.
    fn known_as_ada(state: &mut State, every: &[&str]) {
        let read = Set {
            names: vec!["ada".into()],
            every_message: every.iter().map(|one| (*one).into()).collect(),
            ..Set::default()
        };
        state.set("slack", Some(read));
    }

    /// A notice from that channel, said as Slack says one.
    fn busy(body: &str) -> Sent {
        Sent {
            app: "Slack".into(),
            body: body.into(),
            ..sent("[work] in #busy", &[])
        }
    }

    #[test]
    fn a_busy_channels_notice_is_asked_of_and_one_said_a_reply_is_raised_with_no_sound() {
        let mut state = asked_of("asked");
        let id = state.notify(busy("Grace: on it"), 10);
        let (whose, asked, at) = &state.asking[0];
        let asking = (*whose, asked.words.as_str(), *at);
        assert_eq!(asking, (id, "on it", 10), "not asked of");
        let held = state.holding.get(id).expect("held");
        let early = held.followed || held.raised_at.is_some();
        assert!(!early, "a reply before it was heard");
        assert!(!state.told(id, Some(true), 15), "a post was raised");
        assert!(state.told(id, Some(false), 20), "a reply changed nothing");
        let heard = state.holding.get(id).expect("held");
        let judged = (heard.level.as_str(), heard.followed, heard.raised_at);
        assert_eq!(judged, ("card", true, Some(20)), "no reply's");
        assert!(!heard.chimes, "a reply in a thread he follows chimed");
        // One gone or read by then is left as it is.
        state.holding.mark(&[id], true, None, 21);
        assert!(!state.told(id, None, 22), "one read was raised");
    }

    #[test]
    fn a_quiet_channels_notice_is_asked_of_and_one_said_a_post_is_raised_and_chimes() {
        let mut state = asked_of("posted");
        let quiet = |body: &str| Sent {
            summary: "[work] in #quiet".into(),
            ..busy(body)
        };
        let id = state.notify(quiet("Grace: the deploy is out"), 10);
        let asking: Vec<_> = state.asking.iter().map(|(id, ..)| *id).collect();
        assert_eq!(asking, [id], "not asked of");
        let held = state.holding.get(id).expect("held");
        let early = (held.followed, held.chimes, held.raised_at);
        assert_eq!(early, (true, false, None), "not a reply until it's heard");
        // A reply, or no answer, leaves it the reply it read as.
        let unmoved = !state.told(id, Some(false), 15) && !state.told(id, None, 16);
        assert!(unmoved, "a reply was raised");
        assert!(state.told(id, Some(true), 20), "a post changed nothing");
        let heard = state.holding.get(id).expect("held");
        let judged = (heard.followed, heard.chimes, heard.raised_at);
        assert_eq!(judged, (false, true, Some(20)), "no post's");
        // An answer that comes once notices are held would sound nothing
        // and take the letter it has, so it lies as the reply it read as.
        // What it is doesn't wait on the screen: it's a post to him.
        state.holding.mark(&[id], true, None, 25);
        let later = state.notify(quiet("Grace: the freeze is on"), 30);
        assert_eq!(kind(&state, later), Some(Kind::Important), "told early");
        state.sharing = true;
        assert!(state.told(later, Some(true), 31), "its kind stayed");
        let held = state.holding.get(later).expect("held");
        let judged = (held.followed, held.chimes, held.raised_at, held.notice_kind);
        let left = (true, false, None, Some(Kind::Needs));
        assert_eq!(judged, left, "judged again while held");
        assert!(!state.told(later, Some(true), 32), "told twice over");
        // One that came held too read as no reply, so nothing guards
        // it: it's raised with no sound and no letter, off the screen,
        // which is held here as it is and not as it should be: the
        // shell is told a raise that nothing shows or sounds for.
        state.holding.mark(&[later], true, None, 35);
        let both = state.notify(quiet("Grace: the thaw is on"), 40);
        let came = state.holding.get(both).expect("held");
        assert_eq!((came.followed, came.resting), (false, true), "came unheld");
        assert!(state.told(both, Some(true), 41), "held at both ends");
        let held = state.holding.get(both).expect("held");
        let judged = (held.followed, held.chimes, held.resting, held.raised_at);
        assert_eq!(judged, (false, false, true, Some(41)), "held at both ends");
        // And one that came held and is answered once notices are let
        // through is a post to him as any is: it knocks, its card up.
        state.holding.mark(&[both], true, None, 45);
        let early = state.notify(quiet("Grace: the thaw is off"), 50);
        let came = state.holding.get(early).expect("held");
        assert_eq!((came.followed, came.resting), (false, true), "came unheld");
        state.sharing = false;
        assert!(state.told(early, Some(true), 51), "let through since");
        let held = state.holding.get(early).expect("held");
        let judged = (held.followed, held.chimes, held.resting, held.raised_at);
        assert_eq!(judged, (false, true, false, Some(51)), "let through since");
    }

    /// The kind the notice `id` is held as.
    fn kind(state: &State, id: u32) -> Option<Kind> {
        state.holding.get(id).expect("held").notice_kind
    }

    #[test]
    fn one_taking_an_unread_ones_place_is_the_heavier_kind_of_the_two() {
        let mut state = asked_of("heavier");
        let mention = state.notify(busy("Grace: @ada lunch?"), 10);
        assert_eq!(kind(&state, mention), Some(Kind::Needs), "a mention");
        let post = state.notify(busy("Grace: noon?"), 20);
        assert_eq!(kind(&state, post), Some(Kind::Needs), "the mention went");
        // Once he's read it, the channel's next post is one of the many.
        state.holding.mark(&[post], true, None, 21);
        let next = state.notify(busy("Grace: one?"), 30);
        assert_eq!(kind(&state, next), Some(Kind::Interest), "it stayed");
        // And a mention after an unread post is the heavier its own way.
        let named = state.notify(busy("Grace: @ada two?"), 40);
        assert_eq!(kind(&state, named), Some(Kind::Needs), "its own lost");
    }

    /// A direct message in Slack from `who`, said as Slack says one,
    /// whose conversation its summary names.
    fn from(who: &str, body: &str) -> Sent {
        Sent {
            app: "Slack".into(),
            body: body.into(),
            ..sent(&format!("[work] from {who}"), &[])
        }
    }

    /// The shell's word that a knock sounded for `id`, and whether that
    /// marked anything.
    fn sounded(state: &mut State, id: u32, now: i64) -> bool {
        let (answer, changed) = state.ask(&json!({ "ask": "knocked", "notices": [id] }), now);
        assert_eq!(answer, json!({ "done": true }), "its word was refused");
        changed
    }

    /// Whether one knocks, what it stands for, when a knock last
    /// sounded for its conversation, and its kind.
    fn heard(state: &State, id: u32) -> (bool, Option<i64>, Option<i64>, Option<Kind>) {
        let held = state.holding.get(id).expect("held");
        let stood = (held.stands_for, held.knocked_at);
        (held.chimes, stood.0, stood.1, held.notice_kind)
    }

    #[test]
    fn a_conversation_knocks_once_while_its_letter_lies_unread() {
        let mut state = asked_of("once");
        let first = state.notify(from("Grace Hopper", "lunch?"), 10);
        let judged = (true, None, None, Some(Kind::Needs));
        assert_eq!(heard(&state, first), judged, "the first was silent");
        // Judged to knock is no knock: the shell holds one while he's
        // away, so until it says one sounded the next knocks too.
        let unheard = state.notify(from("Grace Hopper", "there?"), 20);
        let judged = (true, Some(10), None, Some(Kind::Needs));
        assert_eq!(heard(&state, unheard), judged, "silenced by no sound");
        // Its word names the one it knocked for, whose place a newer
        // has taken since: the conversation is marked on that one.
        assert!(sounded(&mut state, first, 30), "nothing was marked");
        // The next while that lies unread makes no sound, lies for him
        // from its own coming, and is his all the same.
        let second = state.notify(from("Grace Hopper", "noon?"), 70_030);
        let silent = (false, Some(70_030), Some(30), Some(Kind::Needs));
        assert_eq!(heard(&state, second), silent, "the second knocked");
        let third = state.notify(from("Grace Hopper", "one?"), 130_030);
        let silent = (false, Some(130_030), Some(30), Some(Kind::Needs));
        assert_eq!(heard(&state, third), silent, "the third knocked");
        let folds = state.holding.get(third).expect("held").folds;
        assert_eq!(folds, 3, "the letter lost count of them");
        // Each is left for the journal, with how long since the knock.
        let left = [
            (second, Ruled::Quiet(70_000)),
            (third, Ruled::Quiet(130_000)),
        ];
        assert_eq!(state.silent().1, left, "not said in the journal");
        // Another person's is another conversation, and knocks.
        let other = state.notify(from("Alan Turing", "tea?"), 130_040);
        assert!(heard(&state, other).0, "another person's was silent");
        // Half an hour past the knock the next knocks again, said in
        // the journal as let through, and once the shell says that
        // knock sounded the one after is silent.
        let late = state.notify(from("Grace Hopper", "two?"), 30 + KNOCKED + 1);
        assert!(heard(&state, late).0, "silent past the half hour");
        let lapsed = [(late, Ruled::Lapsed(KNOCKED + 1))];
        assert_eq!(state.silent().1, lapsed, "the lapse wasn't said");
        assert!(
            sounded(&mut state, late, 40 + KNOCKED),
            "nothing was marked"
        );
        let after = state.notify(from("Grace Hopper", "three?"), 50 + KNOCKED);
        assert!(!heard(&state, after).0, "it knocked twice in half an hour");
    }

    #[test]
    fn a_read_or_a_card_put_away_ends_a_conversations_knock() {
        let mut state = asked_of("ends");
        let grace = |state: &mut State, now| state.notify(from("Grace Hopper", "lunch?"), now);
        // Read in Slack, as the shell says it, which closes its card.
        let first = grace(&mut state, 10);
        assert!(sounded(&mut state, first, 11), "nothing was marked");
        let how = "readInSlack";
        state.ask(
            &json!({ "ask": "mark", "notices": [first], "read": true, "how": how }),
            12,
        );
        let anew = grace(&mut state, 20);
        let judged = (true, None, None, Some(Kind::Needs));
        assert_eq!(heard(&state, anew), judged, "one after a read was silent");
        // Read here and marked unread again, its knock stays answered.
        assert!(sounded(&mut state, anew, 21), "nothing was marked");
        for read in [true, false] {
            state.ask(
                &json!({ "ask": "mark", "notices": [anew], "read": read }),
                22,
            );
        }
        let unread = grace(&mut state, 30);
        assert!(heard(&state, unread).0, "one marked unread kept its knock");
        // Put away unread, he's seen its card, and the next knocks.
        assert!(sounded(&mut state, unread, 31), "nothing was marked");
        state.ask(&json!({ "ask": "dismiss", "notices": [unread] }), 32);
        let after = grace(&mut state, 40);
        assert!(
            heard(&state, after).0,
            "one after a card put away was silent"
        );
        // A knock said for one read or put away since marks nothing,
        // nor does one said for a notice it doesn't hold.
        assert!(!sounded(&mut state, first, 41), "a read one was marked");
        assert!(!sounded(&mut state, unread, 42), "one put away was marked");
        assert!(!sounded(&mut state, 999, 43), "one not held was marked");
        assert_eq!(state.silent().1, [], "one that knocked was said silent");
    }

    #[test]
    fn a_run_begun_while_notices_are_held_knocks_once_they_are_let_through() {
        let mut state = asked_of("held-run");
        // Held, nothing knocks, so the shell says no knock sounded.
        state.sharing = true;
        state.notify(from("Grace Hopper", "lunch?"), 10);
        let still = state.notify(from("Grace Hopper", "noon?"), 20);
        assert!(!heard(&state, still).0, "it knocked through Quiet");
        // The run goes on once they're let through: its next knocks,
        // the first time for the conversation, and the one after not.
        state.sharing = false;
        let after = state.notify(from("Grace Hopper", "one?"), 30);
        assert!(heard(&state, after).0, "the run was never heard");
        assert!(sounded(&mut state, after, 31), "nothing was marked");
        let next = state.notify(from("Grace Hopper", "two?"), 40);
        assert!(!heard(&state, next).0, "it knocked twice");
        // Held again, one is silent as any is, and by nothing of this:
        // the journal is owed only the one the knock before kept quiet.
        state.sharing = true;
        state.notify(from("Grace Hopper", "three?"), 50);
        let owed = [(next, Ruled::Quiet(9))];
        assert_eq!(state.silent().1, owed, "Quiet's was said this rule's");
    }

    #[test]
    fn a_critical_one_always_knocks_and_his_safe_words_stop_is_of_no_conversation() {
        let mut state = asked_of("always");
        let first = state.notify(from("Grace Hopper", "lunch?"), 10);
        assert!(sounded(&mut state, first, 11), "nothing was marked");
        let critical = with_hint(
            from("Grace Hopper", "the site is down"),
            "urgency",
            json!(2),
        );
        let loud = state.notify(critical, 20);
        assert!(heard(&state, loud).0, "a critical one was kept silent");
        // An ordinary one after it is silent again: that lies unread.
        let plain = state.notify(from("Grace Hopper", "sorry"), 30);
        assert!(!heard(&state, plain).0, "it knocked");
        let owed = [(plain, Ruled::Quiet(19))];
        assert_eq!(state.silent().1, owed, "counted from the wrong knock");
        // His safe word's stop is no chat program's: it sounds by a
        // mark of its own, each time, and the shell's word of a knock
        // marks nothing of it.
        let stop = || {
            let stop = with_hint(sent("Stop", &[]), "category", json!("pineapple.stop"));
            with_hint(stop, "urgency", json!(2))
        };
        let once = state.notify(stop(), 40);
        assert!(!sounded(&mut state, once, 41), "his safe word's was marked");
        let twice = state.notify(stop(), 50);
        let alarms = state.holding.get(twice).expect("held").alarms;
        assert!(alarms, "his safe word's second stop was silent");
        assert_eq!(state.silent().1, [], "his safe word's was said silent");
    }

    #[test]
    fn the_shells_word_of_a_knock_marks_no_meeting_and_no_shape_not_known() {
        let mut state = asked_of("unmarked");
        let judge = Judge::read("{}", r#"{"meetings": ["calendar"]}"#).expect("they read");
        state.judge = judge.addressing(r#"{"slack": {}}"#).expect("it reads");
        known_as_ada(&mut state, &[]);
        // Two things under one title that's no conversation's each
        // knock, whatever the shell says of the first.
        let unknown = || Sent {
            app: "Slack".into(),
            body: "You have a new message".into(),
            ..sent("Slack", &[])
        };
        let first = state.notify(unknown(), 10);
        assert!(
            !sounded(&mut state, first, 11),
            "a shape not known was marked"
        );
        let second = state.notify(unknown(), 20);
        assert!(heard(&state, second).0, "a shape not known was kept silent");
        // A meeting's start said anew lies over yesterday's of its
        // name, and knocks though the shell said that one sounded.
        let meeting = || {
            let told = Sent {
                app: "Calendar".into(),
                body: "now".into(),
                ..sent("Standup", &[])
            };
            let told = with_hint(told, "x-meeting-others", json!(true));
            with_hint(told, "x-meeting-begun", json!(true))
        };
        let yesterday = state.notify(meeting(), 30);
        assert!(heard(&state, yesterday).0, "a meeting's start was silent");
        assert!(!sounded(&mut state, yesterday, 31), "a meeting was marked");
        let today = state.notify(meeting(), 31 + STARTED + 1);
        assert!(heard(&state, today).0, "the next day's start was silent");
        assert_eq!(state.silent().1, [], "one of no conversation was ruled");
        // Each of a shape not known is left for the journal, so its
        // kind is found there, one that came while notices are held
        // too; a meeting's, being no chat program's, is not.
        state.sharing = true;
        let held = state.notify(unknown(), 40 + STARTED);
        assert!(!heard(&state, held).0, "one held knocked");
        let left = state.unforeseen();
        assert_eq!(left, [first, second, held], "not as the journal's told");
        // And the shell's word marked nothing for either, said so.
        let apart = [(first, Marked::Apart), (yesterday, Marked::Apart)];
        assert_eq!(state.marks(), apart, "not as the journal's told");
    }

    #[test]
    fn each_mention_slack_says_itself_and_each_reminder_due_knocks() {
        let mut state = asked_of("titled");
        known_as_ada(&mut state, &[]);
        let titled = |summary: &str, body: &str| Sent {
            app: "Slack".into(),
            body: body.into(),
            ..sent(summary, &[])
        };
        let named = |body: &str| {
            let summary = "Grace Hopper mentioned you \u{2013} #random";
            titled(summary, body)
        };
        // A mention Slack says itself is to him. The shell can't tell
        // one read in Slack, so it's of no conversation: the next
        // knocks too, whatever the shell said of the first, since he
        // may have answered that one there.
        let first = state.notify(named("are you about?"), 10);
        let judged = (true, None, None, Some(Kind::Needs));
        assert_eq!(heard(&state, first), judged, "a mention was silent");
        assert!(!sounded(&mut state, first, 20), "a mention was marked");
        let again = state.notify(named("still there?"), 60_020);
        let judged = (true, Some(10), None, Some(Kind::Needs));
        assert_eq!(heard(&state, again), judged, "the next was kept silent");
        // Two reminders that came due are unrelated: each knocks,
        // whatever the shell said of the one before, the second taking
        // the first's card as any two under one title do.
        let due = state.notify(titled("Reminder due", "Grace Hopper: ship it"), 70_000);
        let judged = (true, None, None, Some(Kind::Needs));
        assert_eq!(heard(&state, due), judged, "a reminder was silent");
        assert!(!sounded(&mut state, due, 70_010), "a reminder was marked");
        let next = state.notify(titled("Reminder due", "Alan Turing: tea"), 70_020);
        let judged = (true, Some(70_000), None, Some(Kind::Needs));
        assert_eq!(heard(&state, next), judged, "the next was kept silent");
        let folds = state.holding.get(next).expect("held").folds;
        assert_eq!(folds, 1, "the second reminder took no card");
        // None was kept quiet, the shell's word marked nothing for
        // either kind, and neither is said as a shape not known.
        assert_eq!(state.silent().1, [], "one was ruled by a knock");
        let apart = [(first, Marked::Apart), (due, Marked::Apart)];
        assert_eq!(state.marks(), apart, "not as the journal's told");
        let unknown = state.unforeseen();
        assert!(unknown.is_empty(), "a shape it knows was said unknown");
    }

    #[test]
    fn what_the_shells_word_of_a_knock_marked_is_left_for_the_journal() {
        let mut state = asked_of("marks");
        // One that lies open and unread is marked itself.
        let first = state.notify(from("Grace Hopper", "lunch?"), 10);
        assert!(sounded(&mut state, first, 11), "nothing was marked");
        // One whose place a newer took unread marks that newer one.
        let next = state.notify(from("Grace Hopper", "there?"), 20);
        assert!(sounded(&mut state, first, 21), "nothing was marked");
        // One he's read since marks nothing, nor does an id none has.
        state.holding.mark(&[next], true, None, 30);
        assert!(!sounded(&mut state, next, 31), "one read was marked");
        assert!(!sounded(&mut state, 9_999, 32), "one not held was marked");
        let left = [
            (first, Marked::On(first)),
            (first, Marked::On(next)),
            (next, Marked::Gone),
            (9_999, Marked::Gone),
        ];
        assert_eq!(state.marks(), left, "not as the journal's told");
    }

    #[test]
    fn a_thread_that_only_lay_knocks_at_the_first_message_to_him() {
        let mut state = asked_of("lay");
        // A reply in a thread he follows lies with no sound, and a post
        // takes its place and stands for it: nothing has knocked.
        let reply = state.notify(busy("Grace: on it"), 10);
        assert!(state.told(reply, Some(false), 11), "no reply's");
        let post = state.notify(busy("Grace: done"), 20);
        assert_eq!(
            heard(&state, post),
            (false, Some(10), None, Some(Kind::Important))
        );
        // So the first there to him knocks, and the next doesn't.
        let named = state.notify(busy("Grace: @ada lunch?"), 30);
        assert!(heard(&state, named).0, "a first mention was silent");
        assert!(sounded(&mut state, named, 31), "nothing was marked");
        // Known wrong, and held as it is, not as it should be: a
        // channel is one conversation, so another person there is
        // silent too while the first's notice lies unread.
        let again = state.notify(busy("Alan: @ada noon?"), 40);
        assert!(!heard(&state, again).0, "a channel knocked twice");
        // A post between keeps the mark, as it keeps the letter.
        let between = state.notify(busy("Grace: anyone?"), 50);
        assert_eq!(heard(&state, between).2, Some(31), "a post took the mark");
        let third = state.notify(busy("Grace: @ada one?"), 60);
        assert!(!heard(&state, third).0, "it knocked past a post");
    }

    #[test]
    fn an_answer_that_would_knock_is_held_to_the_conversations_one_knock() {
        let mut state = asked_of("late");
        let quiet = |body: &str| Sent {
            summary: "[work] in #quiet".into(),
            ..busy(body)
        };
        // One to him knocks, and a later one of the channel's, said a
        // post once its daemon answers, is to him and makes no sound.
        let first = state.notify(quiet("Grace: @ada lunch?"), 10);
        assert!(sounded(&mut state, first, 10), "nothing was marked");
        let later = state.notify(quiet("Grace: the freeze is on"), 20);
        assert!(
            state.told(later, Some(true), 60_010),
            "a post stayed a reply"
        );
        let stands = |state: &State, id: u32| {
            let held = state.holding.get(id).expect("held");
            (held.chimes, held.raised_at, held.notice_kind)
        };
        let kept = (false, Some(60_010), Some(Kind::Needs));
        assert_eq!(stands(&state, later), kept, "it knocked");
        let owed = [(later, Ruled::Quiet(60_000))];
        assert_eq!(state.silent().1, owed, "not said in the journal");
        // Said to him again, it's counted, and neither raised again
        // nor said kept quiet twice.
        assert!(state.told(later, Some(true), 60_020), "not counted");
        assert_eq!(stands(&state, later), kept, "one kept quiet was raised");
        assert_eq!(state.silent().1, [], "it was said kept quiet twice");
        // Nor is one kept quiet that took the place of one asked of,
        // when that one's answer says it was to him.
        let early = state.notify(quiet("Grace: the thaw is on"), 60_030);
        let took = state.notify(quiet("Grace: @ada the thaw is off"), 60_040);
        let owed = [(took, Ruled::Quiet(60_030))];
        assert_eq!(state.silent().1, owed, "not said in the journal");
        assert!(state.told(early, Some(true), 60_050), "not counted");
        assert_eq!(stands(&state, took).1, None, "one kept quiet was raised");
        assert_eq!(state.silent().1, [], "it was said kept quiet twice");
        // And one that knocks isn't raised to knock again.
        state.holding.mark(&[took], true, None, 60_060);
        let early = state.notify(quiet("Grace: the rain is on"), 60_070);
        let took = state.notify(quiet("Grace: @ada the rain is off"), 60_080);
        assert!(heard(&state, took).0, "one after a read was silent");
        assert!(state.told(early, Some(true), 60_090), "not counted");
        let raised = stands(&state, took).1;
        assert_eq!(raised, None, "one that knocked was raised to knock again");
        // One neither knocking nor kept quiet, which took the place of
        // one asked of and carries the mark, is to him by that one's
        // answer: it's kept quiet under its own number, and lies for
        // him from its own coming.
        assert!(sounded(&mut state, took, 60_100), "nothing was marked");
        let asked = state.notify(quiet("Grace: the snow is on"), 60_110);
        let last = state.notify(quiet("Alan: noted"), 60_120);
        assert!(state.told(asked, Some(true), 60_130), "not counted");
        let owed = [(last, Ruled::Quiet(30))];
        assert_eq!(state.silent().1, owed, "said by another's number");
        let lies = (false, Some(60_120), Some(60_100), Some(Kind::Needs));
        assert_eq!(heard(&state, last), lies, "it lies from another's coming");
    }

    #[test]
    fn a_post_its_daemon_says_names_him_is_to_him_where_he_reads_every_message_too() {
        let mut state = asked_of("names");
        // A group's handle is none of his names, so it's one of the many,
        // and stays so when said only a post.
        let id = state.notify(busy("Grace: @devs lunch?"), 10);
        assert!(!state.answered(id, Answer::Post(true), 11), "a post moved");
        assert_eq!(kind(&state, id), Some(Kind::Interest), "one of the many");
        assert!(
            state.answered(id, Answer::Named(true), 12),
            "one naming him didn't"
        );
        let held = state.holding.get(id).expect("held");
        let judged = (held.chimes, held.raised_at, held.notice_kind);
        assert_eq!(judged, (true, Some(12), Some(Kind::Needs)), "to him");
        // One his words already made to him is moved by nothing.
        let mention = state.notify(busy("Grace: @ada lunch?"), 20);
        assert!(!state.named(mention, 21), "a mention moved");
        // And one from any other channel is to him as a post there is.
        let quiet = Sent {
            summary: "[work] in #quiet".into(),
            ..busy("Grace: @devs the deploy is out")
        };
        let reply = state.notify(quiet, 30);
        assert!(state.named(reply, 31), "a quiet channel's stayed a reply");
        assert_eq!(kind(&state, reply), Some(Kind::Needs), "to him");
        // A reply in a thread he follows lies with no sound, said only a
        // reply, and knocks once its daemon finds it names him.
        let follows = Sent {
            summary: "[work] in #threads".into(),
            ..busy("Grace: @devs can you look?")
        };
        let followed = state.notify(follows, 40);
        assert!(
            !state.answered(followed, Answer::Post(false), 41),
            "a reply moved"
        );
        let held = state.holding.get(followed).expect("held");
        let lying = (held.chimes, held.followed, held.notice_kind);
        assert_eq!(lying, (false, true, Some(Kind::Important)), "a reply");
        assert!(
            state.answered(followed, Answer::Named(false), 42),
            "a reply naming him didn't move"
        );
        let held = state.holding.get(followed).expect("held");
        let judged = (held.chimes, held.followed, held.notice_kind);
        assert_eq!(judged, (true, false, Some(Kind::Needs)), "a reply to him");
    }

    #[test]
    fn what_a_daemon_read_that_he_set_is_judged_by_and_stands_while_it_cant_say() {
        let mut state = state("set");
        let addressed = r#"{"slack": {"posted": "chat.sock"}}"#;
        state.judge = Judge::default().addressing(addressed).expect("it reads");
        // Until its daemon first says, nothing is known of him, so a
        // reply in a thread reads as to him, knocks, and is asked of
        // nobody.
        let unread = state.notify(busy("Grace: on it"), 1);
        let judged = (true, None, None, Some(Kind::Needs));
        assert_eq!(heard(&state, unread), judged, "one before any reading");
        assert!(state.asking.is_empty(), "one to him was asked of");
        // Known wrong, and held as it is, not as it should be: that
        // knock is the channel's one, so a mention there once the
        // reading lands is silent while the reply lies unread.
        assert!(sounded(&mut state, unread, 2), "nothing was marked");
        known_as_ada(&mut state, &["busy"]);
        let named = state.notify(busy("Grace: @ada lunch?"), 3);
        assert!(!heard(&state, named).0, "a channel knocked twice");
        let direct = |from: &str| Sent {
            summary: format!("[work] from {from}"),
            ..busy("shipped")
        };
        let unlearned = state.notify(direct("Deploys"), 5);
        assert_eq!(
            kind(&state, unlearned),
            Some(Kind::Needs),
            "a bot not known"
        );
        // Read, so the next from it takes no kind from this one.
        state.holding.mark(&[unlearned], true, None, 5);
        let said = json!({"names": ["Ada L"], "everyMessage": ["quiet"], "bots": ["Deploys"]});
        let read: Set = serde_json::from_value(said).expect("it reads");
        assert_eq!(state.set("slack", Some(read)), posted::STANDS, "a reading");
        // A bot its daemon learned is one of the many, and a person isn't.
        let learned = state.notify(direct("Deploys"), 6);
        assert_eq!(kind(&state, learned), Some(Kind::Interest), "a bot learned");
        let person = state.notify(direct("Grace"), 7);
        assert_eq!(kind(&state, person), Some(Kind::Needs), "a person");
        // Only the bot's is one for the journal to count.
        assert_eq!(state.from_bots, [learned], "those said a bot's");
        let quiet = || Sent {
            summary: "[work] in #quiet".into(),
            ..busy("Grace: lunch?")
        };
        let id = state.notify(quiet(), 10);
        assert_eq!(kind(&state, id), Some(Kind::Interest), "one he set so");
        // A daemon that can't say is asked again sooner, and what it
        // last said stands.
        assert_eq!(state.set("slack", None), posted::RETRY, "no reading");
        let id = state.notify(quiet(), 20);
        assert_eq!(kind(&state, id), Some(Kind::Interest), "the last forgotten");
        // A daemon still learning his bots, as after a boot, says a list
        // short of one it said before, which stands beside the one it
        // says now until it's done.
        let said = json!({"names": ["Ada L"], "bots": ["Pager"], "learning": true});
        let filling: Set = serde_json::from_value(said).expect("it reads");
        // Said so at each reading of its learning, each stands once.
        for at in [30, 32] {
            state.set("slack", Some(filling.clone()));
            for (from, at) in [("Deploys", at), ("Pager", at + 1)] {
                let id = state.notify(direct(from), at);
                assert_eq!(kind(&state, id), Some(Kind::Interest), "{from} knocks");
                state.holding.mark(&[id], true, None, at);
            }
            let held = &state.judge.addressed["slack"].set.bots;
            assert_eq!(held, &["Pager", "Deploys"], "those held while it learns");
        }
        // One it now says a person goes by the name of is a person at
        // once, learning or not.
        let taken = Set {
            not_bots: vec!["Deploys".into()],
            ..filling.clone()
        };
        state.set("slack", Some(taken));
        let person = state.notify(direct("Deploys"), 34);
        assert_eq!(kind(&state, person), Some(Kind::Needs), "a person's name");
        state.holding.mark(&[person], true, None, 34);
        let said = json!({"names": ["Ada L"], "bots": ["Deploys"], "learning": true});
        let named: Set = serde_json::from_value(said).expect("it reads");
        state.set("slack", Some(named));
        state.set("slack", Some(filling.clone()));
        let held = &state.judge.addressed["slack"].set.bots;
        assert_eq!(held, &["Pager", "Deploys"], "one named a bot again");
        // Done learning, the bots are those it says: one it no longer
        // says is a person, as one who took a bot's name is.
        let done = Set {
            learning: false,
            ..filling
        };
        state.set("slack", Some(done));
        let left = state.notify(direct("Deploys"), 40);
        assert_eq!(kind(&state, left), Some(Kind::Needs), "one it let go");
        // A sender not judged by who he is in it holds no reading.
        assert_eq!(state.set("mail", None), posted::RETRY, "another sender");
    }

    #[test]
    fn an_answer_never_lightens_the_kind_one_took_from_an_unread_one() {
        for (name, post) in [("lightens-reply", Some(false)), ("lightens-silent", None)] {
            let mut state = asked_of(name);
            state.notify(busy("Grace: @ada lunch?"), 10);
            let next = state.notify(busy("Grace: noon"), 20);
            // A reply in a thread he follows is only important, and the
            // mention whose place it took is unread still.
            assert!(state.told(next, post, 21), "{post:?} raised no reply");
            let held = state.holding.get(next).expect("held");
            let judged = (held.followed, held.notice_kind);
            assert_eq!(judged, (true, Some(Kind::Needs)), "{post:?}");
        }
    }

    #[test]
    fn an_answer_weighs_on_one_gone_from_the_screen_unread_and_on_none_he_read() {
        let mut state = asked_of("gone");
        let gone = state.notify(busy("Grace: on it"), 10);
        state.ask(&json!({ "ask": "expire", "notices": [gone] }), 11);
        assert!(state.told(gone, Some(false), 12), "nothing changed");
        let held = state.holding.get(gone).expect("held");
        let judged = (held.followed, held.notice_kind);
        assert_eq!(judged, (false, Some(Kind::Important)), "one gone unread");
        // What he read is what it was when he read it.
        let seen = state.notify(busy("Alan: ok"), 20);
        state.holding.mark(&[seen], true, None, 21);
        assert!(!state.told(seen, Some(false), 22), "one read changed");
        assert_eq!(kind(&state, seen), Some(Kind::Interest), "one read");
    }

    #[test]
    fn one_folded_before_its_daemon_answered_weighs_on_what_took_its_place() {
        let mut state = asked_of("weighs");
        let reply = state.notify(busy("Grace: on it"), 10);
        let post = state.notify(busy("Grace: lunch?"), 11);
        assert_eq!(kind(&state, post), Some(Kind::Interest), "told early");
        assert!(state.told(reply, Some(false), 12), "nothing changed");
        assert_eq!(kind(&state, post), Some(Kind::Important), "a reply lost");
        // While notices are held nothing lies or sounds for a post, and
        // what took its place is what needs him all the same.
        let quiet = |body: &str| Sent {
            summary: "[work] in #quiet".into(),
            ..busy(body)
        };
        state.sharing = true;
        let early = state.notify(quiet("Grace: the deploy is out"), 20);
        let later = state.notify(quiet("Alan: on it"), 21);
        assert_eq!(kind(&state, later), Some(Kind::Important), "told early");
        assert!(state.told(early, Some(true), 22), "nothing changed");
        let took = state.holding.get(later).expect("held");
        let judged = (took.chimes, took.raised_at, took.notice_kind);
        assert_eq!(judged, (false, None, Some(Kind::Needs)), "a post lost");
    }

    #[test]
    fn one_said_again_in_place_is_the_kind_its_new_words_say() {
        let mut state = state("again");
        let senders = r#"{"stopping": ["battery"]}"#;
        state.judge = Judge::read("{}", senders).expect("they read");
        let low = Sent {
            app: "Battery".into(),
            ..sent("19% left", &[])
        };
        let id = state.notify(low, 10);
        assert_eq!(kind(&state, id), Some(Kind::NoReaction), "only low");
        let critical = Sent {
            app: "Battery".into(),
            replaces: id,
            ..with_hint(sent("9% left", &[]), "urgency", json!(2))
        };
        assert_eq!(state.notify(critical, 20), id, "not said in place");
        let held = state.holding.get(id).expect("held");
        let judged = (held.level.as_str(), held.notice_kind);
        assert_eq!(judged, ("card", Some(Kind::Needs)), "it turned critical");
        let knocks = (held.chimes, held.raised_at);
        assert_eq!(knocks, (true, Some(20)), "a battery running out was silent");
        // And charging again, it's no more than its new words say.
        // (An assertion here once held that it never came to knock.)
        let charging = Sent {
            app: "Battery".into(),
            replaces: id,
            ..sent("Charging", &[])
        };
        state.notify(charging, 30);
        assert_eq!(kind(&state, id), Some(Kind::NoReaction), "it stayed");
    }

    #[test]
    fn one_turning_in_place_to_say_the_machine_stops_knocks_once_a_turn() {
        let mut state = state("stops");
        let senders = r#"{"stopping": ["disk guard"]}"#;
        state.judge = Judge::read("{}", senders).expect("they read");
        let said = |words: &str, urgency: u8, replaces: u32| Sent {
            app: "Disk guard".into(),
            replaces,
            ..with_hint(sent(words, &[]), "urgency", json!(urgency))
        };
        // Whether it's marked to knock, when it was raised, whether it's
        // read and whether it rests off the screen.
        let knocks = |state: &State, id: u32| {
            let held = state.holding.get(id).expect("held");
            (held.chimes, held.raised_at, held.read, held.resting)
        };
        let put_by = |state: &mut State, id: u32, now: i64| {
            state.holding.mark(&[id], true, None, now);
            state.holding.rest(id);
        };
        let id = state.notify(said("The disk is filling", 1, 0), 10);
        assert_eq!(knocks(&state, id), (false, None, false, false), "filling");
        // Read and resting, then critical in place: it knocks, raised,
        // unread and back on the screen.
        put_by(&mut state, id, 15);
        assert_eq!(state.notify(said("The disk is full", 2, id), 20), id);
        let turned = (true, Some(20), false, false);
        assert_eq!(knocks(&state, id), turned, "it turned");
        // Said again while it holds, it isn't raised a second time, as
        // the guard's next pass says it, and its freezing what fills it.
        state.notify(said("The disk is still full", 2, id), 30);
        assert_eq!(knocks(&state, id), turned, "no turn");
        // Eased, it knocks for nothing; full again inside ten minutes
        // it only wavered, and past them it's a turn anew.
        state.notify(said("The disk is filling", 1, id), 40);
        assert_eq!(knocks(&state, id), (false, Some(20), false, false), "eased");
        state.notify(said("The disk is full", 2, id), 50);
        let wavered = (false, Some(20), false, false);
        assert_eq!(knocks(&state, id), wavered, "it only wavered");
        assert_eq!(state.silent().1, [(id, Ruled::Wavered(30))], "unsaid");
        state.notify(said("The disk is filling", 1, id), 60);
        put_by(&mut state, id, 70);
        let later = 20 + STOPPING + 1;
        state.notify(said("The disk is full", 2, id), later);
        let anew = (true, Some(later), false, false);
        assert_eq!(knocks(&state, id), anew, "a turn anew");
        // Put away while it holds, the guard's next pass says it anew
        // under the id it kept: it comes back and knocks for nothing,
        // ten minutes on as well, since he knows and nothing changed.
        let dismiss = |state: &mut State, id: u32, now: i64| {
            state.ask(&json!({ "ask": "dismiss", "notices": [id] }), now);
        };
        let silent = (false, None, false, false);
        dismiss(&mut state, id, later + 10);
        let back = state.notify(said("The disk is full", 2, id), later + 20);
        assert_ne!(back, id, "one put away was said in place");
        assert_eq!(knocks(&state, back), silent, "back");
        assert_eq!(state.silent().1, [(back, Ruled::Turn)], "unsaid");
        dismiss(&mut state, back, later + 30);
        let after = later + 30 + STOPPING;
        let again = state.notify(said("The disk is full", 2, back), after);
        assert_eq!(knocks(&state, again), silent, "ten minutes on");
        // The guard takes back the one he put away, the disk having
        // room again, and the next full disk is a turn anew.
        dismiss(&mut state, again, after + 10);
        state.withdraw(again, after + 20);
        let last = state.notify(said("The disk is full", 2, again), after + 30);
        let came = (true, None, false, false);
        assert_eq!(knocks(&state, last), came, "as it came");
    }

    #[test]
    fn a_turn_of_saying_the_machine_stops_ends_as_its_sender_says_or_falls_silent() {
        let mut state = state("turns");
        let senders = r#"{"stopping": ["battery"]}"#;
        state.judge = Judge::read("{}", senders).expect("they read");
        let critical = |state: &mut State, now: i64| {
            let sent = Sent {
                app: "Battery".into(),
                ..with_hint(sent("9% left", &[]), "urgency", json!(2))
            };
            let id = state.notify(sent, now);
            (id, state.holding.get(id).expect("held").chimes)
        };
        let dismiss = |state: &mut State, id: u32, now: i64| {
            state.ask(&json!({ "ask": "dismiss", "notices": [id] }), now);
        };
        let (first, knocked) = critical(&mut state, 10);
        assert!(knocked, "one arriving critical was silent");
        // Charging, the shell takes its card back, read: the turn is
        // over, and running out again past ten minutes knocks.
        let back = json!({ "ask": "mark", "notices": [first], "how": "withdrawn" });
        state.ask(&back, 20);
        dismiss(&mut state, first, 21);
        let said = 30 + STOPPING;
        let (second, knocked) = critical(&mut state, said);
        assert!(knocked, "a turn its sender ended kept the next silent");
        // Put away by Joel, it's taken back by nothing, so the turn
        // stands: critical again within the hour is silent, and past an
        // hour of its sender saying nothing it's taken for a turn anew.
        dismiss(&mut state, second, said + 10);
        let (third, knocked) = critical(&mut state, said + SILENT);
        assert!(!knocked, "a turn nobody ended knocked twice");
        dismiss(&mut state, third, said + SILENT + 10);
        let (_, knocked) = critical(&mut state, said + SILENT + SILENT + 1);
        assert!(knocked, "a sender an hour silent stayed in its turn");
    }

    #[test]
    fn one_kept_from_the_screen_as_it_turns_to_say_the_machine_stops_never_knocks() {
        let mut state = state("kept");
        let senders = r#"{"stopping": ["disk guard"]}"#;
        let levels = r#"{"disk guard": "card"}"#;
        state.judge = Judge::read(levels, senders).expect("they read");
        let said = |words: &str, urgency: u8, replaces: u32| Sent {
            app: "Disk guard".into(),
            replaces,
            ..with_hint(sent(words, &[]), "urgency", json!(urgency))
        };
        let knocks = |state: &State, id: u32| {
            let held = state.holding.get(id).expect("held");
            (held.chimes, held.raised_at)
        };
        // Kept to a card by its sender's level, it turns while notices
        // are held, and is said again once they're let through: a knock
        // held is never made later.
        let id = state.notify(said("The disk is filling", 1, 0), 10);
        state.sharing = true;
        state.notify(said("The disk is full", 2, id), 20);
        assert_eq!(knocks(&state, id), (false, None), "it knocked while held");
        state.sharing = false;
        state.notify(said("The disk is still full", 2, id), 30);
        assert_eq!(knocks(&state, id), (false, None), "a held knock came later");
        // Kept to a count, it turns with no card to show and no knock.
        let levels = r#"{"disk guard": "count"}"#;
        state.judge = Judge::read(levels, senders).expect("they read");
        let counted = state.notify(said("Another disk is filling", 1, 0), 40);
        state.notify(said("Another disk is full", 2, counted), 50);
        assert_eq!(knocks(&state, counted), (false, None), "one only counted");
    }

    #[test]
    fn a_meetings_start_is_marked_to_knock_once_said_anew_or_in_place() {
        let mut state = state("starts");
        let judge = Judge::read("{}", r#"{"meetings": ["calendar"]}"#).expect("they read");
        state.judge = judge.addressing(r#"{"slack": {}}"#).expect("it reads");
        known_as_ada(&mut state, &[]);
        let meeting = |name: &str, begun: bool, replaces: u32| {
            let told = Sent {
                app: "Calendar".into(),
                body: if begun { "now" } else { "in 10 min" }.into(),
                replaces,
                ..sent(name, &[])
            };
            let told = with_hint(told, "x-meeting-others", json!(true));
            with_hint(told, "x-meeting-begun", json!(begun))
        };
        // Whether it's marked to knock, when it was raised, and whether
        // it rests off the screen.
        let stands = |state: &State, id: u32| {
            let one = state.holding.get(id).expect("held");
            (one.chimes, one.raised_at, one.resting)
        };
        let knocks = |state: &State, id: u32| stands(state, id).0;
        let raise = |state: &mut State, id: u32, now: i64| {
            let (_, changed) = state.ask(&json!({ "ask": "raise", "notice": id }), now);
            assert!(changed, "it wasn't raised");
        };
        let id = state.notify(meeting("Standup", false, 0), 10);
        assert_eq!(stands(&state, id), (false, None, false), "a reminder");
        // Its start is said in place, then raised, which the shell
        // knocks at where the mark is set.
        state.notify(meeting("Standup", true, id), 20);
        assert_eq!(stands(&state, id), (true, None, false), "raised here");
        raise(&mut state, id, 21);
        assert_eq!(stands(&state, id), (true, Some(21), false), "its start");
        // The same start said again, in place or anew, is silent though
        // raised: its piece left the shell's telling and came back.
        state.notify(meeting("Standup", true, id), 30);
        raise(&mut state, id, 31);
        assert_eq!(stands(&state, id), (false, Some(31), false), "twice");
        let anew = state.notify(meeting("Standup", true, 0), 40);
        assert!(!knocks(&state, anew), "the same start, said anew, knocked");
        // The next of that name knocks: its start is another.
        let next = state.notify(meeting("Standup", true, 0), 20 + STARTED + 1);
        assert!(knocks(&state, next), "the next of its name was silent");
        // The next meeting's reminder, said over the same card, is silent.
        state.notify(meeting("Retro", false, next), 700_000);
        assert!(!knocks(&state, next), "the next one's reminder knocked");
        // Its start is silent while notices are held, and knocks, the
        // first time for that start, once said after they're let through.
        state.sharing = true;
        state.notify(meeting("Retro", true, next), 700_010);
        assert!(!knocks(&state, next), "it knocked through Quiet");
        state.sharing = false;
        state.notify(meeting("Retro", true, next), 700_020);
        assert!(knocks(&state, next), "a start held was never knocked for");
        // A reminder that came held, its start said once notices are let
        // through, comes to the screen at its raise and knocks.
        state.sharing = true;
        let held = state.notify(meeting("Planning", false, 0), 800_000);
        assert_eq!(stands(&state, held), (false, None, true), "it didn't rest");
        state.sharing = false;
        state.notify(meeting("Planning", true, held), 800_010);
        raise(&mut state, held, 800_011);
        let shown = (true, Some(800_011), false);
        assert_eq!(stands(&state, held), shown, "its start stayed held");
        // Any other sender's said again in place knocks as it was judged,
        // one that knocked and one that didn't.
        let slack = |place: &str, body: &str, replaces: u32| Sent {
            app: "Slack".into(),
            body: body.into(),
            replaces,
            ..sent(place, &[])
        };
        let named = state.notify(slack("[work] in #random", "Grace: @ada lunch?", 0), 900_000);
        assert!(knocks(&state, named), "a mention was silent");
        state.notify(slack("[work] in #random", "Grace: lunch?", named), 900_010);
        assert!(knocks(&state, named), "its judging moved with its words");
        let reply = state.notify(slack("[work] in #other", "Grace: lunch?", 0), 900_020);
        assert!(!knocks(&state, reply), "a reply in a thread knocked");
        state.notify(
            slack("[work] in #other", "Grace: @ada lunch?", reply),
            900_030,
        );
        assert!(!knocks(&state, reply), "its judging moved with its words");
    }

    #[test]
    fn a_post_folded_before_its_daemon_answered_is_knocked_for_by_what_took_its_place() {
        let mut state = asked_of("knocked");
        let quiet = |body: &str| Sent {
            summary: "[work] in #quiet".into(),
            ..busy(body)
        };
        let post = state.notify(quiet("Grace: the deploy is out"), 10);
        let reply = state.notify(quiet("Alan: on it"), 11);
        assert!(
            state.told(post, Some(true), 12),
            "the answer changed nothing"
        );
        let stands = |state: &State| {
            let took = state.holding.get(reply).expect("held");
            (took.chimes, took.followed, took.raised_at)
        };
        assert_eq!(
            stands(&state),
            (true, false, Some(12)),
            "the knock was lost"
        );
        // Its own answer, a reply's, takes nothing from it.
        assert!(!state.told(reply, Some(false), 13), "a reply moved it");
        assert_eq!(
            stands(&state),
            (true, false, Some(12)),
            "the knock was taken"
        );
        // Nor does its own answer that it was a post too, once the
        // shell said its knock sounded: it knocks still and is counted,
        // neither raised again nor said kept quiet by its own knock.
        assert!(sounded(&mut state, reply, 13), "nothing was marked");
        assert!(state.told(reply, Some(true), 14), "a post wasn't counted");
        assert_eq!(stands(&state), (true, false, Some(12)), "its own knock");
        assert_eq!(state.silent().1, [], "kept quiet by its own knock");
        // One he'd read before its place was taken knocks for nothing.
        let read = state.notify(quiet("Grace: the freeze is on"), 20);
        state.holding.mark(&[read], true, None, 21);
        let next = state.notify(quiet("Alan: noted"), 22);
        assert!(!state.told(read, Some(true), 23), "one he'd read knocked");
        let took = state.holding.get(next).expect("held");
        assert!(!took.chimes, "one he'd read knocked");
    }

    #[test]
    fn a_post_taking_an_unread_replys_place_goes_on_standing_for_it() {
        let mut state = asked_of("folded");
        let reply = state.notify(busy("Grace: on it"), 10);
        assert!(state.told(reply, None, 20), "a reply changed nothing");
        let post = state.notify(busy("Grace: lunch?"), 30);
        let folded = state.holding.get(reply).expect("held");
        assert_eq!(folded.left.as_deref(), Some("folded"), "not folded");
        // It's a post all the same, and lies only from when the reply came.
        let stands = state.holding.get(post).expect("held");
        let judged = (stands.level.as_str(), stands.followed, stands.stands_for);
        assert_eq!(
            judged,
            ("count", false, Some(10)),
            "the reply's letter went"
        );
        // Judged again while notices are held, it stands for the reply still.
        state.sharing = true;
        assert!(
            state.told(post, Some(false), 31),
            "an answer changed nothing"
        );
        let held = state.holding.get(post).expect("held");
        assert!(held.resting, "one held came back to the screen");
        state.sharing = false;
        let next = state.notify(busy("Grace: noon?"), 40);
        let stood = |id| state.holding.get(id).expect("held").stands_for;
        assert_eq!((stood(post), stood(next)), (Some(10), Some(10)), "let go");
        // Once he's read it, the channel's next post stands for no reply.
        state.holding.mark(&[next], true, None, 41);
        let last = state.notify(busy("Grace: one?"), 50);
        let after = state.holding.get(last).expect("held");
        assert_eq!(after.stands_for, None, "a post stood for a reply he'd read");
    }

    #[test]
    fn a_post_taking_an_unread_mentions_place_stands_for_it_with_no_sound() {
        let mut state = asked_of("named");
        let mention = state.notify(busy("Grace: @ada lunch?"), 10);
        assert!(
            state.holding.get(mention).expect("held").chimes,
            "no mention"
        );
        let post = state.notify(busy("Grace: noon?"), 30);
        let stands = state.holding.get(post).expect("held");
        let judged = (stands.chimes, stands.followed, stands.stands_for);
        assert_eq!(
            judged,
            (false, false, Some(10)),
            "the mention's letter went"
        );
    }

    #[test]
    fn a_reply_folded_before_its_daemon_answered_is_stood_for_by_what_took_its_place() {
        let mut state = asked_of("early");
        let reply = state.notify(busy("Grace: on it"), 10);
        let post = state.notify(busy("Grace: lunch?"), 11);
        assert!(
            state.told(reply, Some(false), 12),
            "the answer changed nothing"
        );
        let stands = state.holding.get(post).expect("held");
        assert_eq!(stands.stands_for, Some(10), "the reply was lost");
        // A post folded so was one of the many, and moves nothing.
        let first = state.notify(busy("Grace: noon?"), 20);
        let second = state.notify(busy("Grace: one?"), 21);
        assert!(
            !state.told(first, Some(true), 22),
            "a post changed something"
        );
        let stands = state.holding.get(second).expect("held");
        assert_eq!(stands.stands_for, Some(10), "a post was stood for");
        // One that stands for a newer already isn't set back to an older:
        // a mention took this reply's place, and a post the mention's.
        let older = state.notify(busy("Grace: two?"), 30);
        state.notify(busy("Grace: @ada three?"), 31);
        let last = state.notify(busy("Grace: four?"), 32);
        let stood = |state: &State| state.holding.get(last).expect("held").stands_for;
        assert_eq!(stood(&state), Some(31), "the mention wasn't stood for");
        assert!(!state.told(older, Some(false), 33), "an older moved it");
        assert_eq!(stood(&state), Some(31), "set back to an older");
    }

    #[test]
    fn each_sent_gets_an_id_of_its_own_and_one_replacing_keeps_its() {
        let mut state = state("ids");
        let first = state.notify(sent("one", &[]), 10);
        let second = state.notify(sent("two", &[]), 11);
        assert_ne!(first, second);
        let again = state.notify(
            Sent {
                replaces: first,
                ..sent("one again", &[])
            },
            12,
        );
        assert_eq!(again, first);
        assert_eq!(state.holding.get(first).expect("held").summary, "one again");
        let gone = state.notify(
            Sent {
                replaces: 99,
                ..sent("unknown", &[])
            },
            13,
        );
        assert!(gone != 99 && gone > second, "replacing none is a new one");
    }

    #[test]
    fn a_search_is_answered_with_the_keys_of_the_rows_it_finds() {
        let mut state = state("search");
        let first = state.notify(sent("Bart replied", &[]), 10);
        state.notify(sent("Carla shared a document", &[]), 11);
        let (answer, moved) = state.ask(&json!({ "ask": "search", "words": "ba" }), 12);
        assert_eq!(
            answer["keys"],
            json!([format!("row:notices:{first}")]),
            "only Bart's is found: {answer}"
        );
        assert!(!moved, "a search changes nothing held");
    }

    #[test]
    fn rows_are_answered_in_order_with_those_the_place_doesnt_serve_beside() {
        let mut state = state("rows");
        let old = state.notify(sent("Old and read", &[]), 10);
        let new = state.notify(sent("New", &[]), 11);
        let (old_key, new_key) = (format!("row:notices:{old}"), format!("row:notices:{new}"));
        let row = json!({ "key": old_key, "name": "Old and read" });
        state.unserved(BTreeMap::from([(old_key.clone(), row.clone())]));
        let (every, moved) = state.ask(&json!({ "ask": "rows" }), 12);
        assert_eq!(
            every["keys"],
            json!([new_key, old_key]),
            "newest first: {every}"
        );
        assert_eq!(
            every["rows"],
            json!({ old_key.clone(): row }),
            "the unserved alone"
        );
        assert!(!moved, "asking for rows changes nothing held");
        let (some, _) = state.ask(&json!({ "ask": "rows", "notices": [new] }), 12);
        assert_eq!(
            some,
            json!({ "keys": [new_key], "rows": {} }),
            "those asked for"
        );
    }

    #[test]
    fn historys_rows_come_the_last_read_first() {
        let mut state = state("history-order");
        let first = state.notify(sent("First", &[]), 10);
        let second = state.notify(sent("Second", &[]), 11);
        let second_read = state.holding.mark(&[second], true, None, 12);
        let first_read = state.holding.mark(&[first], true, None, 13);
        assert!(second_read && first_read, "both were read");
        let asked = json!({ "ask": "rows", "place": "notices-history" });
        let (history, _) = state.ask(&asked, 14);
        let key = |id: u32| format!("row:notices-history:{id}");
        let wanted = json!([key(first), key(second)]);
        assert_eq!(history["keys"], wanted, "the last read first");
    }

    #[test]
    fn historys_rows_are_asked_for_by_source_without_the_shells_own() {
        let mut state = state("history-sources");
        let mail = state.notify(sent("Mail", &[]), 10);
        let slack = Sent {
            app: "Slack".into(),
            ..sent("Slack", &[])
        };
        let slack = state.notify(slack, 11);
        let pi = Sent {
            app: "pi".into(),
            ..sent("A question", &[])
        };
        let pi = state.notify(pi, 12);
        let marked = state.holding.mark(&[mail, slack, pi], true, None, 13);
        assert!(marked, "all three were read");
        let key = |id: u32| format!("row:notices-history:{id}");
        let asked = json!({ "ask": "rows", "place": "notices-history" });
        let (every, _) = state.ask(&asked, 14);
        let wanted = json!([key(slack), key(mail)]);
        assert_eq!(every["keys"], wanted, "not the shell's own");
        let asked = json!({ "ask": "rows", "place": "notices-history", "source": "desktop" });
        let (desktop, _) = state.ask(&asked, 14);
        assert_eq!(desktop["keys"], json!([key(mail)]), "Desktop's alone");
    }

    #[test]
    fn historys_rows_are_answered_of_the_read_alone() {
        let mut state = state("history-rows");
        let old = state.notify(sent("Old and read", &[]), 10);
        state.notify(sent("New", &[]), 11);
        let marked = state.holding.mark(&[old], true, None, 12);
        assert!(marked, "the old one was read");
        let old_key = format!("row:notices-history:{old}");
        let row = json!({ "key": old_key, "name": "Old and read" });
        state.unserved(BTreeMap::from([(old_key.clone(), row.clone())]));
        let asked = json!({ "ask": "rows", "place": "notices-history" });
        let (history, _) = state.ask(&asked, 13);
        let wanted = json!({ "keys": [old_key.clone()], "rows": { old_key: row } });
        assert_eq!(history, wanted, "the read, and their rows unserved");
        let desktop = json!({ "ask": "rows", "place": "notices-desktop" });
        let (refused, _) = state.ask(&desktop, 13);
        assert_eq!(refused["error"]["code"], "unknown-place", "{refused}");
    }

    #[test]
    fn its_actions_reply_and_hints_are_read_as_its_sender_said_them() {
        let mut state = state("hints");
        let mut said = sent(
            "Ana",
            &[
                "default",
                "Open",
                "inline-reply",
                "Reply to Ana",
                "read",
                "Mark Read",
            ],
        );
        said = with_hint(said, "urgency", json!(2));
        said = with_hint(said, "desktop-entry", json!("slack"));
        said = with_hint(said, "category", json!("im.received"));
        said = with_hint(said, "resident", json!(true));
        said = with_hint(said, "image-path", json!("/home/someone/ana.png"));
        let id = state.notify(said, 10);
        let notice = state.holding.get(id).expect("held");
        let keys: Vec<&str> = notice
            .actions
            .iter()
            .map(|action| action.id.as_str())
            .collect();
        assert_eq!(keys, ["default", "read"]);
        assert_eq!(notice.reply.as_deref(), Some("Reply to Ana"));
        assert_eq!(notice.urgency, Urgency::Critical);
        assert_eq!((notice.urgent, notice.resident), (true, true));
        assert_eq!(notice.entry, "slack");
        assert_eq!(notice.category, "im.received");
        assert_eq!(notice.picture, "file:///home/someone/ana.png");
    }

    #[test]
    fn quiet_in_its_file_or_from_the_share_holds_one_back() {
        let mut state = state("quiet");
        std::fs::write(&state.quiet, "5 0\n").expect("written");
        let held = state.notify(sent("held", &[]), 10);
        std::fs::write(&state.quiet, "").expect("written");
        let shown = state.notify(sent("shown", &[]), 11);
        state.ask(&json!({ "ask": "quiet", "sharing": true }), 12);
        let shared = state.notify(sent("while shared", &[]), 13);
        let resting = |id| state.holding.get(id).expect("held").resting;
        assert_eq!(
            (resting(held), resting(shown), resting(shared)),
            (true, false, true)
        );
    }

    #[test]
    fn one_held_back_and_transient_closes_at_once_and_its_sender_is_told() {
        let mut state = state("transient");
        std::fs::write(&state.quiet, "5 0\n").expect("written");
        let id = state.notify(
            with_hint(sent("passing", &[]), "transient", json!(true)),
            10,
        );
        assert!(
            state.holding.get(id).is_none(),
            "a passing notice held back is closed, not kept"
        );
        assert_eq!(state.owed, [Signal::Closed(id, 2)]);
    }

    #[test]
    fn one_open_from_before_is_held_to_the_levels_given_as_it_starts() {
        let mut before = state("held-to");
        let id = before.notify(sent("mail", &[]), 10);
        assert!(
            !before.holding.get(id).expect("held").resting,
            "with no most set it rested from the start"
        );
        let capped = Judge {
            most: Some("count".into()),
            ..Judge::default()
        };
        let after = State::new(before.holding, capped, before.quiet, before.pictures);
        let kept = after.holding.get(id).expect("held");
        assert_eq!(
            (kept.level.as_str(), kept.resting),
            ("count", true),
            "one open from before stayed on the screen"
        );
    }

    #[test]
    fn an_action_done_sends_its_token_first_then_closes_it() {
        let mut state = state("invoke");
        let id = state.notify(sent("mail", &["default", "Open"]), 10);
        let (answer, changed) = state.ask(
            &json!({ "ask": "invoke", "notice": id, "action": "default", "token": "tok" }),
            11,
        );
        assert_eq!(answer, json!({ "done": true }));
        assert!(
            changed,
            "an action done closes its notice, which changes it"
        );
        assert_eq!(
            state.owed,
            [
                Signal::Token(id, "tok".into()),
                Signal::Invoked(id, "default".into()),
                Signal::Closed(id, 2)
            ]
        );
        let (refused, _) = state.ask(
            &json!({ "ask": "invoke", "notice": id, "action": "default" }),
            12,
        );
        assert_eq!(refused["error"]["code"], "not-open");
    }

    #[test]
    fn an_action_done_that_says_so_reads_it() {
        let mut state = state("invoke-read");
        let id = state.notify(sent("mail", &["default", "Open"]), 10);
        state.ask(
            &json!({ "ask": "invoke", "notice": id, "action": "default", "read": true }),
            11,
        );
        assert!(
            state.holding.get(id).is_some_and(|notice| notice.read),
            "read as it's done"
        );
    }

    #[test]
    fn an_action_not_offered_is_refused_and_one_resident_stays_open() {
        let mut state = state("resident");
        let id = state.notify(
            with_hint(sent("song", &["next", "Next"]), "resident", json!(true)),
            10,
        );
        let (refused, _) = state.ask(
            &json!({ "ask": "invoke", "notice": id, "action": "default" }),
            11,
        );
        assert_eq!(refused["error"]["code"], "not-offered");
        state.ask(
            &json!({ "ask": "invoke", "notice": id, "action": "next" }),
            12,
        );
        assert_eq!(state.owed, [Signal::Invoked(id, "next".into())]);
        assert!(
            state.holding.is_live(id),
            "a resident notice stays open once acted on"
        );
    }

    #[test]
    fn a_reply_is_sent_only_where_one_is_taken() {
        let mut state = state("reply");
        let plain = state.notify(sent("plain", &[]), 10);
        let chat = state.notify(sent("chat", &["inline-reply", "Reply"]), 11);
        let (refused, _) = state.ask(
            &json!({ "ask": "reply", "notice": plain, "text": "hi" }),
            12,
        );
        assert_eq!(refused["error"]["code"], "not-offered");
        state.ask(
            &json!({ "ask": "reply", "notice": chat, "text": "on my road" }),
            13,
        );
        assert_eq!(
            state.owed,
            [
                Signal::Replied(chat, "on my road".into()),
                Signal::Closed(chat, 2)
            ]
        );
    }

    #[test]
    fn put_away_expired_and_withdrawn_each_tell_its_sender_why() {
        let mut state = state("closes");
        let (a, b, c) = (
            state.notify(sent("a", &[]), 1),
            state.notify(sent("b", &[]), 2),
            state.notify(sent("c", &[]), 3),
        );
        state.ask(&json!({ "ask": "dismiss", "notices": [a] }), 4);
        state.ask(&json!({ "ask": "expire", "notices": [b] }), 5);
        state.withdraw(c, 6);
        state.withdraw(c, 7);
        assert_eq!(
            state.owed,
            [
                Signal::Closed(a, 2),
                Signal::Closed(b, 1),
                Signal::Closed(c, 3)
            ]
        );
    }

    #[test]
    fn marked_seen_settled_and_rested_as_the_shell_asks() {
        let mut state = state("marks");
        let id = state.notify(
            with_hint(sent("to-do", &[]), "x-waiting", json!("todo:1")),
            1,
        );
        let mut changed = Vec::new();
        for (at, ask) in [
            json!({ "ask": "rest", "notice": id }),
            json!({ "ask": "wake", "notice": id }),
            json!({ "ask": "seen" }),
            json!({ "ask": "settle", "standing": [] }),
        ]
        .iter()
        .enumerate()
        {
            changed.push(state.ask(ask, 2 + i64::try_from(at).expect("few")).1);
        }
        assert_eq!(
            changed,
            [true, true, true, true],
            "rest, wake, seen, settle"
        );
        assert_eq!(state.holding.get(id).map(|notice| notice.read), Some(true));
        let unmarked = state.ask(&json!({ "ask": "mark", "notices": [id], "read": false }), 6);
        let raised = state.ask(&json!({ "ask": "raise", "notice": id }), 7);
        let (unknown, shouted) = state.ask(&json!({ "ask": "shout" }), 8);
        assert_eq!(unknown["error"]["code"], "unknown-ask");
        // Marked unread and raised change it; an unknown ask doesn't.
        assert_eq!((unmarked.1, raised.1, shouted), (true, true, false));
    }

    #[test]
    fn a_notice_read_elsewhere_closes_and_one_read_here_stays_open() {
        let mut state = state("read-elsewhere");
        let slack = state.notify(sent("[ada] from Ada", &[]), 1);
        let earlier = state.notify(sent("[bob] from Bob", &[]), 2);
        let here = state.notify(sent("[cy] from Cy", &[]), 3);
        // Read in Slack before this daemon closed such a notice, as 24 of
        // Joel's were on 2026-11-12, and one read here.
        state.holding.mark(&[earlier], true, Some("readInSlack"), 4);
        state.holding.mark(&[here], true, None, 4);
        let (_, changed) = state.ask(
            &json!({ "ask": "mark", "notices": [slack], "read": true, "how": "readInSlack" }),
            5,
        );
        let stands = |id| {
            let notice = state.holding.get(id).expect("held");
            (notice.live, notice.left.clone(), notice.read_how.clone())
        };
        assert!(changed, "marking it read changed it");
        assert_eq!(
            [stands(slack), stands(earlier), stands(here)],
            [
                (false, Some("expired".into()), Some("readInSlack".into())),
                (false, Some("expired".into()), Some("readInSlack".into())),
                (true, None, None)
            ],
            "read in Slack, closed and still saying where it was read; read here, still open"
        );
        assert_eq!(
            state.owed,
            [Signal::Closed(earlier, 1), Signal::Closed(slack, 1)],
            "Slack is told each closed, newest first, as they're held"
        );
    }

    #[test]
    fn a_notice_from_a_conversation_with_one_open_takes_its_place() {
        let mut state = state("folds");
        let slack = |summary: &str| Sent {
            app: "Slack".into(),
            ..sent(summary, &[])
        };
        // 193 cards came from one Slack conversation on 2026-11-11, each a
        // card of its own (1JQPPC's wish 1).
        let first = state.notify(slack("[harbour] in #rain"), 1);
        let other = state.notify(slack("[harbour] from Otter"), 2);
        let second = state.notify(slack("[harbour] in #rain"), 3);
        let third = state.notify(slack("[harbour] in #rain"), 4);
        // Another program saying the same words is another conversation.
        let mail = state.notify(sent("[harbour] in #rain", &[]), 5);
        let stands = |id| {
            let notice = state.holding.get(id).expect("held");
            (notice.live, notice.left.clone(), notice.folds)
        };
        assert_eq!(
            [
                stands(first),
                stands(second),
                stands(third),
                stands(other),
                stands(mail)
            ],
            [
                (false, Some("folded".into()), 0),
                (false, Some("folded".into()), 1),
                (true, None, 2),
                (true, None, 0),
                (true, None, 0)
            ],
            "each conversation keeps one card open, the newest, counting those it took over"
        );
        assert_eq!(
            state.owed,
            [Signal::Closed(first, 4), Signal::Closed(second, 4)],
            "Slack is told each folded one closed"
        );
        assert_eq!(
            state
                .holding
                .get(first)
                .map(|one| (one.read, one.read_how.clone())),
            Some((true, Some("folded".into()))),
            "one folded is read, its newer one standing for it, and says so"
        );
    }
}
