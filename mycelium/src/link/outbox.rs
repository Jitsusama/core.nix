//! What a link has still to say that waits its turn, and the files
//! asked of it that it has still to read, each going as the node's pace
//! lets it.
//!
//! Long because its tests, over half of it, each walk the outbox by
//! hand through one order of asks, files and a pace that answers, makes
//! them wait or never answers, on the fakes they share.
//!
//! A link paces a file's bytes ([`share_pace`]), and the wait can be
//! long: an allowance spent leaves the next piece owing seconds, and the
//! pace may first run a call program to learn whether the person is at
//! the machine. A link that waited where it sent held all its other work
//! behind that wait, its messages and its answers to what the other end
//! asked among them. So what must wait is kept here instead, and the
//! link's loop takes the next from [`Outbox::next`] as one more thing it
//! waits on beside the rest.
//!
//! Shares go in the order they were kept, but for those an ask sends
//! ahead, as below: a share that carries no file still waits behind a
//! file said before it. So does a start or a carry this end asks of
//! the other, since a carried session's start must find the shares
//! said before it written. What the other end says of its sessions and
//! its answers go ahead of shares and are never kept. An end given no
//! pace keeps nothing here, and sends each thing as it is said.
//!
//! Such an ask waits on no pace, though. Every link of the node runs
//! up the one allowance, so a file's wait has no bound, and until 4
//! December 2026 an ask kept behind a file went minutes after its
//! asker had given up on it. A file's bytes said before a start or a
//! carry go with it at once instead, and the pace is asked of them as
//! they go, so the files after wait them out, whichever link sends
//! them, once that ask has answered or been given up on: while it asks
//! after the person, a file asked of the pace meanwhile goes free of
//! them, and a later one waits them out. One the pace had already told
//! how long it waits keeps that time where a carry sends another
//! quest's file past it, and the file after it waits those bytes out.
//! What goes early is what was read for one ask of the other end's: a
//! piece, or a file whole for an end too old to ask by pieces. A file
//! asked for and not yet read is not among them: the start or the
//! carry goes ahead of it. A carry names its quest, so only that
//! quest's shares go with it, and those that speak of every quest, and
//! it goes ahead of the other quests', which keep to their pace. A
//! start names none, so all said before it goes with it: starts asked
//! every few seconds would still send a link's files at the wire's
//! speed.
//!
//! Every other ask needs no file to be there: a run or a lend and what
//! stops one, a steer, an end, a quest asked, what a machine hands
//! another, and an update or a take, which renew a machine from what
//! its own store fetches. Until 5 December 2026 these held their place and sent the
//! files before them at once too, so a session steered every few
//! seconds sent its link's files at the wire's speed, whatever the pace
//! had them wait. Now they go ahead of shares, as a message does, and
//! send none with them: at once where no ask that keeps its place
//! waits, and otherwise once those said before them have gone, so the
//! asks still go in the order they were said, a steer after the start
//! of the session it is to.
//!
//! A run that names a quest needs one thing said, though: the other
//! end takes the quest only for a machine it has heard holds it. So
//! while that word waits here with no file of the quest's before it,
//! the run holds its place as a carry does, and sends ahead the
//! quest's shares up to that word and those that speak of every quest,
//! none of which carries a file's bytes. Where a file of the quest's
//! waits first, the other end asked for it knowing this end holds the
//! quest, and the run goes ahead as one naming no quest does. That
//! word is not always all the other end waits for: one that kept a
//! record of its own of the quest takes the quest for no machine until
//! the first file of this end's record is written there, and a run
//! asked before then goes without its quest, as it always did. Holding
//! it for that file would send the file's bytes ahead of their pace.
//!
//! A paced end doesn't read a file as it is asked for. It keeps the ask
//! ([`Outbox::ask`]) and reads the file only once all said before has
//! gone ([`Next::Read`]), so it holds one file's bytes at a time,
//! however many the other end asks for, and what goes is the file as it
//! stood once all said before it had gone, judged then by what this end
//! shares; its bytes then wait out those sent before them. Until 4
//! December 2026 it read each as asked and kept the bodies, so how much
//! it held was the other end's to choose, and a file went as it stood
//! when asked for, minutes before. A file asked again while its ask or
//! its bytes still wait is kept once, so what waits never grows past
//! the parts the other end has asked for, nor past [`MOST_ASKED`], nor
//! do the names those asks carry past [`MOST_ASKED_BYTES`].

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::link::Frame;
use crate::link::share_pace::{self, Pace};

/// How many files asked of an end it keeps still to read. An end keeps a
/// turn of files and of pieces asked of each quest, a few dozen asks, so
/// only one that asks without waiting for answers comes near this, and
/// what it asks past it is let go: the other end asks for that again
/// only as this one next says it holds the file, or as the link is made
/// anew. At under 200 bytes an ask, as an honest end's are, each kept
/// twice, this many is some 20 MiB, and [`MOST_ASKED_BYTES`] holds
/// the asks of an end that isn't to as much.
pub(super) const MOST_ASKED: usize = 65_536;

/// How many bytes the quests and files named by the asks kept still to
/// read take together, each ask's counted once. Each ask is kept
/// twice, and the one last read once more and uncounted, so at most
/// about three times this is held of names. An ask is kept as it
/// came and a line has no most length, so until this bound an end
/// asking for files by names a mebibyte long had this one hold 64 GiB
/// of them before [`MOST_ASKED`] let any go (our council on #788). An
/// honest end's asks, a few dozen of under 200 bytes, come nowhere
/// near it, and what is asked past it is let go as past the count.
/// It bounds what the outbox keeps and nothing before it. Neither how
/// long a line after a link's first may be nor how many frames read
/// wait their turn here is bounded yet, both where the link reads its
/// frames, so an end can still have this one hold as much there, by
/// a line after its hello that never ends or by asks sent faster than
/// they are taken.
const MOST_ASKED_BYTES: usize = 16 * 1024 * 1024;

/// The least between two lines saying asks were let go while the asks
/// kept were full ([`Outbox::ask`]), each of the two lines for itself.
/// An ask let go costs the other end only what it sends, and an end
/// broken in a loop sends several times a second what fills the asks
/// kept, so a line for each would fill a journal. It bounds each line
/// to 96 a day for as long as a link stands, as the pace's own line is
/// ([`share_pace`]). An ask let go inside it goes unsaid and is
/// counted, and the next line says how many did; where no ask is let
/// go once it has passed, those are never said.
const LET_GO_SAID_APART: Duration = Duration::from_secs(15 * 60);

/// How long the pace is waited on to say how long a file's bytes wait:
/// a second past what an ask after the person may be out
/// ([`share_pace::ANSWER_HOLDS_FOR`]), by when a link due to ask takes
/// the person as there. A link that gives up has its bytes counted
/// without asking after them ([`Pace::owed_unasked`]), the person taken
/// as there while any ask is out, whenever that ask began.
const PACE_ANSWERS_WITHIN: Duration =
    share_pace::ANSWER_HOLDS_FOR.saturating_add(Duration::from_secs(1));

/// A file the other end asked for, as a share's want names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Wanted {
    /// The quest's id.
    pub(super) quest: String,
    /// The file's key.
    pub(super) file: String,
    /// Where in it to go on from.
    pub(super) at: Option<u64>,
}

/// What a link does next of what waits here.
#[derive(Debug, PartialEq)]
pub(super) enum Next {
    /// Sends this, which the pace has let go.
    Goes(Frame),
    /// Reads this file and says it, all said before it having gone.
    Read(Wanted),
}

/// What one end of a link has still to send, the first said first, and
/// the files asked of it that it has still to read.
pub(super) struct Outbox {
    /// The pace files' bytes go at; none keeps nothing waiting.
    pace: Option<Arc<Pace>>,
    /// The machine the link is to, named in what is said of it.
    other: String,
    /// What was said and waits to go, the first said first.
    said: VecDeque<Frame>,
    /// The files asked for and not yet read, the first asked first.
    asked: VecDeque<Wanted>,
    /// Those of `asked`, to tell one asked again.
    unread: HashSet<Wanted>,
    /// How many bytes the quests and files `asked` names take.
    asked_bytes: usize,
    /// The file last given to be read, whose bytes may still wait in
    /// `said`.
    read: Option<Wanted>,
    /// The line for asks let go for want of room.
    overfull: LetGo,
    /// The line for asks let go for the bytes the names kept take.
    overlong: LetGo,
    /// Whether an ask was let go for the bytes its own names take, so
    /// it is said once a link: reading what is kept makes no room for
    /// such a one, so none after the first is news.
    overnamed: bool,
    /// The first of `said` that keeps its place and sends what was said
    /// before it ahead of its pace ([`Self::pulls`]), where one waits.
    pull: Option<Pull>,
    /// How many asks that keep their place among what was said were
    /// ever kept: a start, a carry, or a run behind what this end
    /// holds of its quest.
    pulls_kept: u64,
    /// How many of them have gone.
    pulls_gone: u64,
    /// The asks kept that need nothing said before them, the first said
    /// first, each with how many asks that keep their place had been
    /// kept before it. It goes once that many have gone, ahead of every
    /// share, so the asks go in the order they were said.
    jumps: VecDeque<(u64, Frame)>,
    /// The asks of the pace still out as their file went with an ask.
    /// One is kept for each file gone so, until it answers or its time
    /// passes, and of those asked together only the one asking after
    /// the person is ever out long: few, however many files go. The
    /// other end adds none at will, since a file goes so only ahead of
    /// an ask this end itself keeps.
    unheard: Vec<Asked>,
    first: First,
    /// When each start kept here was kept, by its ask, where its
    /// frame says how long its asker still waits: that was counted
    /// as the frame was made, so what it waited here is taken off
    /// as it goes ([`Self::as_it_goes`]).
    waited_since: HashMap<u64, Instant>,
}

/// A line for asks let go while the asks kept are full: said as one is
/// let go, no sooner than [`LET_GO_SAID_APART`] after it was last said,
/// whether or not the asks kept were read in between. An end that asks
/// as fast as this one reads never has them all read, and its asks are
/// let go for as long as it does.
#[derive(Default)]
struct LetGo {
    /// When it was last said.
    said: Option<Instant>,
    /// How many asks were let go unsaid since.
    unsaid: u64,
}

impl LetGo {
    /// What an ask let go now has said of those let go unsaid since the
    /// line before, where it is said, which this takes it to be; none
    /// where it goes unsaid, which this counts.
    fn says(&mut self) -> Option<String> {
        let now = Instant::now();
        if self
            .said
            .is_some_and(|said| now.saturating_duration_since(said) < LET_GO_SAID_APART)
        {
            self.unsaid = self.unsaid.saturating_add(1);
            return None;
        }
        self.said = Some(now);
        Some(match std::mem::take(&mut self.unsaid) {
            0 => String::new(),
            1 => "; 1 ask was let go unsaid since this was last said".to_owned(),
            unsaid => format!("; {unsaid} asks were let go unsaid since this was last said"),
        })
    }
}

/// An ask of the pace how long a file's bytes wait, made away from the
/// link's own work, since the pace may run the call program. One the
/// link waits on is what stands first; one nobody waits on, its file
/// gone with an ask of the other end's, whether let go of unanswered
/// or begun as the file went, counts the bytes as it answers, and one
/// still out at the time to give up on it never counted them.
struct Asked {
    asking: JoinHandle<Duration>,
    /// The time it is waited on until.
    until: Instant,
    bytes: u64,
    /// How many times the pace's settings had been told again as it
    /// was asked ([`Pace::told`]), so giving up on it says nothing of
    /// a way told since. The ask is handed the same count and asks
    /// after nobody once the settings are told again, so it is never
    /// of another way than this says.
    told: u64,
}

/// The first ask kept that sends what was said before it ahead.
struct Pull {
    /// Where it is in what was said.
    at: usize,
    /// The quest it names, whose shares alone go with it; one that
    /// names none sends all said before it.
    quest: Option<String>,
    /// How many of those said before it it sends shares from: all of
    /// them, but for a run, which sends none said after the first word
    /// of what this end holds of its quest.
    within: usize,
    /// How many of those were looked at and are no share of its quest,
    /// so none is looked at twice.
    passed: usize,
}

impl Pull {
    /// `ask`, at `at` in what was `said`, with nothing looked at yet.
    fn of(at: usize, ask: &Frame, said: &VecDeque<Frame>) -> Self {
        let (quest, within) = match ask {
            Frame::Carry { quest, .. } => (Some(quest.clone()), at),
            Frame::Run { run, .. } => {
                let held = run
                    .quest
                    .as_deref()
                    .and_then(|quest| first_held(said.range(..at), quest));
                (
                    run.quest.clone(),
                    held.map_or(0, |held| held.saturating_add(1)),
                )
            }
            _ => (None, at),
        };
        Self {
            at,
            quest,
            within,
            passed: 0,
        }
    }
}

/// Where the first of those waiting stands with the pace.
enum First {
    /// Not asked of it yet.
    Unasked,
    /// The pace is being asked how long its bytes wait, and is waited
    /// on until the ask's time.
    Asking(Asked),
    /// It goes at this time.
    Goes(Instant),
}

impl Outbox {
    /// An outbox of the link to `other`, whose files' bytes go at `pace`,
    /// with nothing waiting.
    pub(super) fn new(pace: Option<Arc<Pace>>, other: &str) -> Self {
        Self {
            pace,
            other: other.to_owned(),
            said: VecDeque::new(),
            asked: VecDeque::new(),
            unread: HashSet::new(),
            asked_bytes: 0,
            read: None,
            overfull: LetGo::default(),
            overlong: LetGo::default(),
            overnamed: false,
            pull: None,
            pulls_kept: 0,
            pulls_gone: 0,
            jumps: VecDeque::new(),
            unheard: Vec::new(),
            first: First::Unasked,
            waited_since: HashMap::new(),
        }
    }

    /// Whether files' bytes go at a pace here, so a file asked for is
    /// kept ([`Self::ask`]) rather than read at once.
    pub(super) const fn paced(&self) -> bool {
        self.pace.is_some()
    }

    /// Whether `frame` is kept here rather than sent at once. A share
    /// is where it carries a file's bytes the pace counts, or others
    /// wait that were said before it; so is an ask that must find
    /// shares said before it heard ([`Self::pulls`]), which follows the
    /// asks said before it too. Any other ask is kept only while an ask
    /// said before it still waits, and never for a share.
    pub(super) fn keeps(&self, frame: &Frame) -> bool {
        if !asks(frame) {
            return !self.said.is_empty() || (self.paced() && carried(frame) > 0);
        }
        if self.pulls(frame) {
            return !self.said.is_empty() || !self.jumps.is_empty();
        }
        self.pull.is_some() || !self.jumps.is_empty()
    }

    /// Whether `frame` is an ask that must find shares said before it
    /// heard at the other end as it is acted on, so it holds its place
    /// behind them and sends them ahead of their pace. A start is,
    /// which a carried session's is and a reopened one's, and a carry,
    /// which hands a quest's sessions on with the quest as the other
    /// end then holds it: both read the files shared there. A run is
    /// only while the first word of what this end holds of its quest
    /// still waits here ([`first_held`]), since the other end takes the
    /// quest only once it has heard it. Every other ask reads nothing a
    /// share brings.
    fn pulls(&self, frame: &Frame) -> bool {
        match frame {
            Frame::Start { .. } | Frame::Carry { .. } => true,
            Frame::Run { run, .. } => run
                .quest
                .as_deref()
                .is_some_and(|quest| first_held(self.said.iter(), quest).is_some()),
            _ => false,
        }
    }

    /// Whether nothing waits here, to go or to be read.
    pub(super) fn is_empty(&self) -> bool {
        self.said.is_empty() && self.asked.is_empty() && self.jumps.is_empty()
    }

    /// Keeps `frame` to go in its turn: a share, or an ask that must
    /// find shares said before it heard, after all that was said
    /// before it, and any other ask after the asks said before it.
    pub(super) fn keep(&mut self, frame: Frame) {
        if let Frame::Start {
            ask,
            within: Some(_),
            ..
        } = &frame
        {
            self.waited_since.insert(*ask, Instant::now());
        }
        let pulls = self.pulls(&frame);
        if asks(&frame) && !pulls {
            self.jumps.push_back((self.pulls_kept, frame));
            return;
        }
        if pulls {
            self.pulls_kept = self.pulls_kept.saturating_add(1);
            if self.pull.is_none() {
                self.pull = Some(Pull::of(self.said.len(), &frame, &self.said));
            }
        }
        self.said.push_back(frame);
    }

    /// Keeps a file the other end asked for, to be read once all said
    /// before has gone. One asked again while its ask or its bytes still
    /// wait is kept once, and one past [`MOST_ASKED`] is let go, as is
    /// one whose names would take what is kept past
    /// [`MOST_ASKED_BYTES`]. Either is said as it is let go, a line for
    /// each of the two, no sooner than [`LET_GO_SAID_APART`] after
    /// that line was last said, with how many were let go unsaid
    /// since. One whose own names pass [`MOST_ASKED_BYTES`] is said
    /// once a link.
    pub(super) fn ask(&mut self, wanted: Wanted) {
        let answering =
            self.read.as_ref() == Some(&wanted) && self.said.iter().any(|frame| carried(frame) > 0);
        if answering || self.unread.contains(&wanted) {
            return;
        }
        if self.asked.len() >= MOST_ASKED {
            if let Some(unsaid) = self.overfull.says() {
                said!(
                    "the link to {} was asked for more than {MOST_ASKED} files before it \
                     could read them, so what it is asked past that is let go until some are \
                     read; {0} asks for those again as it is next told this end holds them, \
                     or as the link is made anew{unsaid}",
                    self.other
                );
            }
            return;
        }
        let named = named_bytes(&wanted);
        if named > MOST_ASKED_BYTES {
            if !self.overnamed {
                said!(
                    "the link to {} was asked for a file whose own names take more than \
                     {MOST_ASKED_BYTES} bytes, so that ask is let go, and each like it from \
                     here on unsaid: this end keeps no ask so long, whatever it has read",
                    self.other
                );
            }
            self.overnamed = true;
            return;
        }
        if self.asked_bytes.saturating_add(named) > MOST_ASKED_BYTES {
            if let Some(unsaid) = self.overlong.says() {
                said!(
                    "the link to {} was asked for files whose names take more than \
                     {MOST_ASKED_BYTES} bytes before it could read them, so what it is asked \
                     past that is let go until some are read; {0} asks for those again as \
                     it is next told this end holds them, or as the link is made anew{unsaid}",
                    self.other
                );
            }
            return;
        }
        self.asked_bytes = self.asked_bytes.saturating_add(named);
        self.unread.insert(wanted.clone());
        self.asked.push_back(wanted);
    }

    /// What the link does next: sends an ask that needs no file, the
    /// asks said before it gone; or what was said first, once the pace
    /// lets it go, or at once where an ask that keeps its place sends
    /// it ahead ([`Self::sent_ahead`]); or, with nothing said waiting,
    /// reads the file asked for first; while none waits, it never
    /// comes. It can be let go of and asked again, as a loop waiting on
    /// other things does: what it learned of the first is kept, and
    /// nothing is taken until it is given.
    ///
    /// A pace that doesn't answer within [`PACE_ANSWERS_WITHIN`], as
    /// where what it reads to learn whether the person is there is on a
    /// mount that hangs, is given up on, which is said where the pace
    /// has it said ([`Pace::say_given_up`]): the file's bytes are
    /// counted without asking after the person and go as that lets
    /// them, rather than wait for good or go uncounted.
    ///
    /// An ask of the pace still out as its file went is looked at only
    /// as this is begun again, never while one call of it waits. The
    /// link's loop begins it anew each turn and turns for its look a
    /// second after the last one ended, so such bytes are counted
    /// about a second past their time, and a look's length more,
    /// while the loop turns. A turn held in a write the other end
    /// isn't taking, as one may be for three minutes, counts them as
    /// it ends, or the link's end does ([`Drop`]).
    ///
    /// # Errors
    ///
    /// When the pace failed as it was asked.
    pub(super) async fn next(&mut self) -> io::Result<Next> {
        self.count_unheard().await?;
        if let Some(goes) = self.jumped().or_else(|| self.sent_ahead()) {
            return Ok(Next::Goes(self.as_it_goes(goes)));
        }
        loop {
            let Some(first) = self.said.front() else {
                let Some(wanted) = self.asked.pop_front() else {
                    return std::future::pending().await;
                };
                self.unread.remove(&wanted);
                self.asked_bytes = self.asked_bytes.saturating_sub(named_bytes(&wanted));
                self.read = Some(wanted.clone());
                return Ok(Next::Read(wanted));
            };
            let bytes = carried(first);
            match &mut self.first {
                First::Unasked => {
                    let Some(pace) = self.pace.clone().filter(|_| bytes > 0) else {
                        break;
                    };
                    self.first = First::Asking(asked_of(pace, bytes));
                }
                First::Asking(ask) => {
                    let owed = tokio::select! {
                        biased;
                        owed = &mut ask.asking => Some(owed),
                        () = tokio::time::sleep_until(ask.until) => None,
                    };
                    let (bytes, told) = (ask.bytes, ask.told);
                    // A handle that answered is never asked again, and one
                    // given up on is let go.
                    self.first = First::Unasked;
                    let owed = match owed {
                        Some(owed) => owed.map_err(io::Error::other)?,
                        None => self.given_up(bytes, told),
                    };
                    self.first = First::Goes(Instant::now() + owed);
                }
                First::Goes(at) => {
                    tokio::time::sleep_until(*at).await;
                    break;
                }
            }
        }
        self.first = First::Unasked;
        let goes = self
            .said
            .pop_front()
            .ok_or_else(|| io::Error::other("what waited to go went missing"))?;
        Ok(Next::Goes(self.as_it_goes(goes)))
    }

    /// `goes` as it is written now: a start that says how long its
    /// asker still waits says that less what it waited here. The
    /// far end holds a start for a node away no longer than the
    /// wait its frame says, counted from when it hears it, so a
    /// frame that waited here behind the shares said before it and
    /// still said the wait as it was made would be held past its
    /// asker by as long as it waited.
    fn as_it_goes(&mut self, mut goes: Frame) -> Frame {
        if let Frame::Start {
            ask,
            within: Some(within),
            ..
        } = &mut goes
            && let Some(kept) = self.waited_since.remove(ask)
        {
            let waited = u64::try_from(kept.elapsed().as_millis()).unwrap_or(u64::MAX);
            *within = within.saturating_sub(waited);
        }
        goes
    }

    /// The first ask kept that needs no file said before it, where the
    /// asks said before it have gone: it goes now, ahead of any share.
    fn jumped(&mut self) -> Option<Frame> {
        let (after, _) = self.jumps.front()?;
        if *after > self.pulls_gone {
            return None;
        }
        self.jumps.pop_front().map(|(_, ask)| ask)
    }

    /// What goes ahead of its pace for the first ask kept that must find
    /// shares said before it heard: the first share said before it, of
    /// its quest where it names one and no further than it sends from,
    /// or, none being left, the ask itself, ahead of what other quests'
    /// shares still wait. None where no such ask is kept. Every ask
    /// among what was said is such a one, and the one after it is
    /// looked at afresh as its turn comes, since what it was kept for
    /// may have gone with the one before.
    fn sent_ahead(&mut self) -> Option<Frame> {
        let pull = self.pull.as_mut()?;
        let ahead = match &pull.quest {
            None => (pull.within > 0).then_some(0),
            Some(quest) => {
                let found = self
                    .said
                    .range(pull.passed..pull.within)
                    .position(|share| shares_of(share, quest))
                    .map(|found| found.saturating_add(pull.passed));
                pull.passed = found.unwrap_or(pull.within);
                found
            }
        };
        let Some(ahead) = ahead else {
            let at = pull.at;
            let ask = self.said.remove(at)?;
            self.pulls_gone = self.pulls_gone.saturating_add(1);
            let next = self.said.iter().skip(at).position(asks);
            self.pull = next.map(|next| {
                let at = at.saturating_add(next);
                Pull::of(at, &self.said[at], &self.said)
            });
            return Some(ask);
        };
        pull.at = pull.at.saturating_sub(1);
        pull.within = pull.within.saturating_sub(1);
        let share = self.said.remove(ahead)?;
        let bytes = carried(&share);
        // Only the first of what waits was ever asked of the pace.
        let first = if ahead == 0 {
            std::mem::replace(&mut self.first, First::Unasked)
        } else {
            First::Unasked
        };
        // A pace that answered has counted these bytes, and one asked of
        // them counts them as it answers, whoever hears it; whether it
        // ever does is looked at later. One not yet asked is asked now,
        // rather than have them counted without asking after the
        // person: a link that sent only such files would never learn
        // the person had come back.
        let asked = match first {
            First::Unasked if bytes > 0 => self.pace.clone().map(|pace| asked_of(pace, bytes)),
            First::Unasked | First::Goes(_) => None,
            First::Asking(ask) => Some(ask),
        };
        self.unheard.extend(asked);
        Some(share)
    }

    /// How long `bytes` of a file wait once the pace asked of them is
    /// given up on: as long as it says of them counted unasked, on what
    /// it last learned of the person. `told` is the ask's own
    /// ([`Asked`]).
    fn given_up(&mut self, bytes: u64, told: u64) -> Duration {
        self.pace.as_ref().map_or(Duration::ZERO, |pace| {
            say_given_up(pace, &self.other, told);
            pace.owed_unasked(bytes)
        })
    }

    /// Lets go of each ask of the pace that has answered since its file
    /// went. One still out past its time is given up on, and one that
    /// failed counted nothing: either's bytes are counted here and now,
    /// without asking after the person, since the file has gone and
    /// nothing else would count them. An ask that failed ends the link,
    /// as one waited on does.
    async fn count_unheard(&mut self) -> io::Result<()> {
        let now = Instant::now();
        let mut at = 0;
        while let Some(ask) = self.unheard.get_mut(at) {
            if ask.asking.is_finished() {
                let answered = (&mut ask.asking).await;
                let ask = self.unheard.swap_remove(at);
                if let Err(failed) = answered {
                    if let Some(pace) = &self.pace {
                        let _: Duration = pace.owed_unasked(ask.bytes);
                    }
                    return Err(io::Error::other(failed));
                }
            } else if now >= ask.until {
                let ask = self.unheard.swap_remove(at);
                // How long they would have waited no longer matters.
                let _: Duration = self.given_up(ask.bytes, ask.told);
            } else {
                at += 1;
            }
        }
        Ok(())
    }
}

impl Drop for Outbox {
    /// Leaves the asks of the pace still out, their files gone, to a
    /// task that outlives the link, since each still owes its file's
    /// count: one that never answers by its time, or fails, has its
    /// bytes counted without asking after the person, as the link would
    /// have. Where no runtime is they are let go. The node's own is
    /// left as it stands when the node stops, so a task begun then
    /// never runs, and the process ends. An ask the link still waited
    /// on is let go with it, its file never gone: one that then never
    /// answers is said by the pace itself, as a send of another link
    /// finds it out ([`Pace::say_given_up`]).
    fn drop(&mut self) {
        let unheard = std::mem::take(&mut self.unheard);
        let (Some(pace), false) = (self.pace.clone(), unheard.is_empty()) else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let other = std::mem::take(&mut self.other);
        runtime.spawn(async move {
            for ask in unheard {
                match tokio::time::timeout_at(ask.until, ask.asking).await {
                    Ok(Ok(_)) => continue,
                    Ok(Err(_)) => {}
                    Err(_) => say_given_up(&pace, &other, ask.told),
                }
                let _: Duration = pace.owed_unasked(ask.bytes);
            }
        });
    }
}

/// How many bytes the quest and the file `wanted` names take.
const fn named_bytes(wanted: &Wanted) -> usize {
    wanted.quest.len().saturating_add(wanted.file.len())
}

/// Asks `pace`, away from the link's own work, how long `bytes` of a
/// file wait.
fn asked_of(pace: Arc<Pace>, bytes: u64) -> Asked {
    let told = pace.told();
    let asking = tokio::task::spawn_blocking(move || pace.owed(bytes, told));
    Asked {
        asking,
        until: Instant::now() + PACE_ANSWERS_WITHIN,
        bytes,
        told,
    }
}

/// Says that `pace`, asked by the link to `other` when its settings
/// had been told again `told` times, was given up on, where the pace
/// has it said ([`Pace::say_given_up`]): it keeps how lately a late
/// ask was said and whether this one is news, since the ask that
/// never came back is the node's and no one link's, and while it is
/// out the pace takes the person as there, for every link. What
/// never answered isn't guessed at: a call program is stopped well
/// before this, which leaves the mark and the record the pace reads,
/// on a mount that hangs, or a program that couldn't be started.
fn say_given_up(pace: &Pace, other: &str, told: u64) {
    pace.say_given_up(told, || {
        said!(
            "the link to {other} wasn't told within {PACE_ANSWERS_WITHIN:?} how long a file's \
             bytes wait, so it counted them without asking whether the person is there: the \
             node's ask after them hasn't answered, and while it is out every link of this \
             node sends files at the person's rate; what the pace file names as mark, seen \
             and call is what it asks"
        );
    });
}

/// Whether `frame` asks something of the other end, as all that is kept
/// and is no share does: what may go ahead of shares is never kept.
const fn asks(frame: &Frame) -> bool {
    !matches!(frame, Frame::Share(_))
}

/// Where among `said` the first word of what this end holds of `quest`
/// is, if none of that quest's files comes before it. The other end
/// asks for a quest's file only once it has heard this end holds the
/// quest, so a file of it waiting first shows that heard already, and
/// no file's bytes are ever among what a run sends ahead to reach it.
fn first_held<'a>(said: impl Iterator<Item = &'a Frame>, quest: &str) -> Option<usize> {
    use crate::share::exchange::Say;
    for (at, frame) in said.enumerate() {
        let Frame::Share(say) = frame else { continue };
        if say.quest() != Some(quest) {
            continue;
        }
        if matches!(say, Say::Holds { .. }) {
            return Some(at);
        }
        if share_pace::carried(say) > 0 {
            return None;
        }
    }
    None
}

/// Whether `frame` is a share an ask naming `quest` sends ahead: one of
/// that quest, or one that speaks of every quest.
fn shares_of(frame: &Frame, quest: &str) -> bool {
    match frame {
        Frame::Share(say) => say.quest().is_none_or(|said| said == quest),
        _ => false,
    }
}

/// How many bytes of a file `frame` carries, as the pace counts them:
/// none for what is no share of a file.
fn carried(frame: &Frame) -> u64 {
    match frame {
        Frame::Share(say) => share_pace::carried(say),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future as _;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;
    use crate::link::share_pace::{Presence, Rates};
    use crate::share::exchange::Say;
    use crate::share::settle::State;

    /// A person always at the machine.
    struct There;

    impl Presence for There {
        fn here(&mut self) -> bool {
            true
        }
    }

    /// The machine these outboxes' links are to.
    const OTHER: &str = "skiff";

    /// A pace so fast nothing these tests send waits on it.
    fn swift() -> Arc<Pace> {
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        Arc::new(Pace::new(rates, Box::new(There)))
    }

    /// The quest these tests' files are of.
    const QUEST: &str = "QEST-20261204-HARBOR";

    /// A piece of `file` from `at`, carrying `body`.
    fn piece(file: &str, at: u64, body: &str) -> Frame {
        piece_of(QUEST, file, at, body)
    }

    /// A piece of `quest`'s `file` from `at`, carrying `body`.
    fn piece_of(quest: &str, file: &str, at: u64, body: &str) -> Frame {
        Frame::Share(Say::Piece {
            quest: quest.to_owned(),
            file: file.to_owned(),
            state: State::default(),
            at,
            len: 9,
            body: body.to_owned(),
            mode: None,
        })
    }

    /// An ask of the other end that needs no file said before it.
    fn update(ask: u64) -> Frame {
        Frame::Update { ask }
    }

    /// A steer, which needs no file said before it either.
    fn steer(ask: u64) -> Frame {
        Frame::Steer {
            ask,
            address: "heron".to_owned(),
            steer: serde_json::json!({}),
            checked: true,
        }
    }

    /// A start, which must find the files said before it written.
    fn start(ask: u64) -> Frame {
        let start = serde_json::from_value(serde_json::json!({
            "work": {},
            "command": ["pi-carry", "arrive", QUEST],
        }))
        .expect("a start");
        Frame::Start {
            ask,
            start,
            within: None,
        }
    }

    /// A carry of `quest`, which must find that quest's files written.
    fn carry(ask: u64, quest: &str) -> Frame {
        Frame::Carry {
            ask,
            quest: quest.to_owned(),
            to: "dory".to_owned(),
            checked: true,
            asked: None,
        }
    }

    /// A run for `quest`, as a node says an agent's across a link.
    fn run(ask: u64, quest: Option<&str>) -> Frame {
        let mut run: crate::wire::Run = serde_json::from_value(serde_json::json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["true"],
        }))
        .expect("a run");
        run.quest = quest.map(str::to_owned);
        Frame::Run { ask, run }
    }

    /// What this end holds of `quest`, which names no file.
    fn holds(quest: &str) -> Frame {
        Frame::Share(Say::Holds {
            quest: quest.to_owned(),
            files: std::collections::BTreeMap::new(),
        })
    }

    /// The quests this end shares, these tests' two.
    fn shares() -> Frame {
        Frame::Share(Say::Shares {
            quests: vec![QUEST.to_owned(), LAGOON.to_owned()],
            scratch: std::collections::BTreeMap::new(),
            clones: std::collections::BTreeMap::new(),
            ended: std::collections::BTreeSet::new(),
            above: std::collections::BTreeSet::new(),
            given: std::collections::BTreeMap::new(),
            reaches: std::collections::BTreeMap::new(),
        })
    }

    /// Another quest than these tests' files are of.
    const LAGOON: &str = "QEST-20261204-LAGOON";

    /// Asks of the other end that need no file said before them, one
    /// of each kind named here, the run naming no quest.
    fn needing_nothing() -> Vec<Frame> {
        let lend = crate::lend::Lend {
            budget: None,
            method: "POST".to_owned(),
            path: "/v1/messages".to_owned(),
            headers: Vec::new(),
            body: String::new(),
        };
        let hands = crate::lend::Hands {
            lend: serde_json::json!({}),
            key: crate::lend::Key("a key".to_owned()),
            feeds: Vec::new(),
        };
        let asked = serde_json::json!({"Entries": {"ask": 10, "asked": {"session": "heron"}}});
        vec![
            run(1, None),
            Frame::Unrun { ask: 1 },
            Frame::Lend { ask: 2, lend },
            Frame::Unlend { ask: 2 },
            serde_json::from_value(asked).expect("entries asked"),
            Frame::Unentries { ask: 10 },
            steer(3),
            update(4),
            Frame::Take {
                ask: 5,
                from: "dory".to_owned(),
                kind: crate::take::Kind::Harness,
                path: std::path::PathBuf::from("/nix/store/harness"),
                passed: false,
                onward: crate::take::Onward::No,
            },
            Frame::End {
                ask: 6,
                held: "heron".to_owned(),
                by: crate::hold::end::Asker::Person,
            },
            Frame::Hypha {
                ask: 9,
                quest: QUEST.to_owned(),
                document: Some("README.md".to_owned()),
                by: "5e551011".to_owned(),
                reader: crate::link::hyphae::reader::Reader::default(),
            },
            Frame::Hands(hands),
        ]
    }

    /// What of `frame` goes at once as the link says it: the frame, or
    /// nothing where `outbox` keeps it to go in its turn.
    fn says(outbox: &mut Outbox, frame: Frame) -> Option<Frame> {
        if outbox.keeps(&frame) {
            outbox.keep(frame);
            return None;
        }
        Some(frame)
    }

    /// `file` as the other end asks for it from `at`.
    fn wanted(file: &str, at: u64) -> Wanted {
        Wanted {
            quest: QUEST.to_owned(),
            file: file.to_owned(),
            at: Some(at),
        }
    }

    /// What `outbox` gives next, which these tests' pace never keeps.
    fn given(outbox: &mut Outbox) -> Option<Next> {
        let mut next = pin!(outbox.next());
        let mut context = Context::from_waker(Waker::noop());
        match next.as_mut().poll(&mut context) {
            Poll::Ready(next) => Some(next.expect("the pace answers")),
            Poll::Pending => None,
        }
    }

    // Council 000009 on pull 2208, 10 December 2026: the wait a
    // start's frame says was counted as the frame was made, and a
    // start kept here behind the shares said before it was written
    // later saying it unchanged. The far end counts the wait from
    // when it hears the frame, so it held such a start past its
    // asker by as long as the frame had waited here, and one that
    // names nothing then began where nothing would find it.
    #[tokio::test(start_paused = true)]
    async fn a_start_kept_here_says_its_askers_wait_less_what_it_waited() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        let Frame::Start { ask, start, .. } = start(1) else {
            panic!("a start");
        };
        let within = Some(30_000);
        outbox.keep(Frame::Start { ask, start, within });
        tokio::time::advance(Duration::from_secs(12)).await;
        let mut gone = Vec::new();
        while !outbox.is_empty() {
            gone.push(outbox.next().await.expect("the pace answers"));
        }
        let Some(Next::Goes(Frame::Start { within, .. })) = gone.last() else {
            panic!("the start goes last, behind the piece: {gone:?}");
        };
        assert_eq!(
            *within,
            Some(18_000),
            "twelve of its asker's thirty seconds went by while it was kept"
        );
    }

    #[test]
    fn only_a_files_bytes_under_a_pace_and_what_follows_them_are_kept() {
        let mut paced = Outbox::new(Some(swift()), OTHER);
        assert!(!paced.keeps(&update(1)), "an ask goes at once");
        assert!(paced.keeps(&piece("a", 0, "abcd")), "a piece waits");
        paced.keep(piece("a", 0, "abcd"));
        assert!(paced.keeps(&start(1)), "a start follows what waits");

        let unpaced = Outbox::new(None, OTHER);
        assert!(!unpaced.keeps(&piece("a", 0, "abcd")));
        assert!(unpaced.is_empty());
        assert!(!unpaced.paced());
    }

    #[tokio::test]
    async fn what_waits_goes_in_the_order_it_was_said() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        let said = [piece("a", 0, "abcd"), start(1), piece("a", 4, "efgh")];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(sent, said.map(Next::Goes));
    }

    #[tokio::test]
    async fn a_file_asked_for_is_read_once_all_said_before_it_has_gone() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(start(1));
        outbox.ask(wanted("b", 0));
        outbox.ask(wanted("c", 0));
        assert!(!outbox.is_empty());
        let mut done = Vec::new();
        while !outbox.is_empty() {
            done.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(
            done,
            [
                Next::Goes(piece("a", 0, "abcd")),
                Next::Goes(start(1)),
                Next::Read(wanted("b", 0)),
                Next::Read(wanted("c", 0)),
            ],
            "the files are read in the order asked, after what was said"
        );
    }

    #[tokio::test]
    async fn a_file_asked_again_while_its_ask_or_its_bytes_wait_is_kept_once() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.ask(wanted("a", 0));
        outbox.ask(wanted("a", 4));
        outbox.ask(wanted("a", 0));
        assert_eq!(given(&mut outbox), Some(Next::Read(wanted("a", 0))));

        // Its bytes wait, as the link keeps what it read.
        outbox.keep(piece("a", 0, "abcd"));
        outbox.ask(wanted("a", 0));
        let mut done = Vec::new();
        while !outbox.is_empty() {
            done.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(
            done,
            [
                Next::Goes(piece("a", 0, "abcd")),
                Next::Read(wanted("a", 4))
            ],
            "the file isn't read again for the ask its bytes answer"
        );
    }

    #[test]
    fn files_asked_for_past_the_most_kept_are_let_go() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        for at in 0..=MOST_ASKED {
            outbox.ask(wanted("a", u64::try_from(at).expect("a count fits")));
        }
        let mut read = 0;
        while let Some(next) = given(&mut outbox) {
            assert!(matches!(next, Next::Read(_)));
            read += 1;
        }
        assert_eq!(read, MOST_ASKED, "the one asked past the most is let go");
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff was asked")),
            "the one line said of it names the link: {said:?}"
        );
        outbox.ask(wanted("a", 0));
        assert_eq!(
            given(&mut outbox),
            Some(Next::Read(wanted("a", 0))),
            "with room again, a file asked for is kept"
        );
    }

    // Our council on #788 (F35): the asks kept were bound by their count
    // alone, and an ask is kept as it came, whatever its length, so an
    // end that asked for files by names a mebibyte long had this one
    // hold 64 GiB of them before the count let any go.
    #[test]
    fn asks_with_long_names_are_let_go_past_the_most_bytes_kept() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        let long = |at: usize| format!("{}{at}", "a".repeat(1024 * 1024));
        for at in 0..40 {
            outbox.ask(wanted(&long(at), 0));
        }
        // Our council on this (F30): any count short of all passed,
        // so a bound of another size did too. Each ask names a little
        // over a mebibyte, and sixteen mebibytes of names are kept:
        // fifteen asks. Its second round (F24): room was shown given
        // back only once every ask was read, so one is read here, and
        // of two asked then the one that fits is kept.
        assert!(matches!(given(&mut outbox), Some(Next::Read(_))));
        outbox.ask(wanted(&long(40), 0));
        outbox.ask(wanted(&long(41), 0));
        let mut read = 1;
        while let Some(next) = given(&mut outbox) {
            assert!(matches!(next, Next::Read(_)));
            read += 1;
        }
        assert_eq!(
            read, 16,
            "fifteen asks of a mebibyte each are kept, and one more for the one read"
        );
        // Neither line said of asks let go carries a name.
        let said = crate::lines::said();
        assert!(
            matches!(
                said.as_slice(),
                [line] if line.starts_with("the link to skiff was asked") && line.contains("names")
            ),
            "the one line said of it names the link, and that the names were too long: {said:?}"
        );
        // Matched rather than compared, which would print both names.
        outbox.ask(wanted(&long(0), 0));
        assert!(
            matches!(given(&mut outbox), Some(Next::Read(read)) if read == wanted(&long(0), 0)),
            "with room again, a file asked for by a long name is kept"
        );
    }

    // Our council on the bound of the names kept, third round: each
    // line of asks let go was said once in a link's life, so an end
    // that filled the asks kept a second time, hours on, had its asks
    // let go with nothing said.
    #[tokio::test(start_paused = true)]
    async fn asks_let_go_are_said_anew_each_time_the_asks_kept_fill() {
        // What a line of asks let go waits out before it is said anew.
        let apart = LET_GO_SAID_APART;
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        for filled in 1..=2 {
            for at in 0..MOST_ASKED + 2 {
                outbox.ask(wanted("a", u64::try_from(at).expect("a count fits")));
            }
            // One read makes room for one, and the next is let go
            // unsaid: the line was said this quarter of an hour.
            assert!(matches!(given(&mut outbox), Some(Next::Read(_))));
            outbox.ask(wanted("b", 0));
            outbox.ask(wanted("b", 1));
            while given(&mut outbox).is_some() {}
            assert_eq!(
                crate::lines::said().len(),
                filled,
                "asks let go for want of room are said once each time the asks kept fill"
            );
            tokio::time::advance(apart).await;
        }
        let long = |at: usize| format!("{}{at}", "a".repeat(1024 * 1024));
        for filled in 1..=2 {
            for at in 0..17 {
                outbox.ask(wanted(&long(at), 0));
            }
            assert!(matches!(given(&mut outbox), Some(Next::Read(_))));
            outbox.ask(wanted(&long(17), 0));
            outbox.ask(wanted(&long(18), 0));
            while given(&mut outbox).is_some() {}
            let said = crate::lines::said();
            assert_eq!(
                said.len(),
                2 + filled,
                "as are those let go for the bytes the names kept take"
            );
            assert!(said.last().is_some_and(|line| line.contains("names")));
            tokio::time::advance(apart).await;
        }
    }

    // Our council on what an outbox says anew (F31): a line said anew
    // each time the asks kept fill had its price in bytes alone, some
    // 16 MiB of names or 3 MiB of asks, so an end broken in a loop had
    // it said several times a second.
    #[tokio::test(start_paused = true)]
    async fn asks_let_go_are_said_no_oftener_than_each_quarter_of_an_hour() {
        let apart = LET_GO_SAID_APART;
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        let fill = |outbox: &mut Outbox| {
            for at in 0..=MOST_ASKED {
                outbox.ask(wanted("a", u64::try_from(at).expect("a count fits")));
            }
        };
        fill(&mut outbox);
        assert_eq!(crate::lines::said().len(), 1, "the first time is said");
        while given(&mut outbox).is_some() {}
        fill(&mut outbox);
        tokio::time::advance(apart.saturating_sub(Duration::from_millis(1))).await;
        outbox.ask(wanted("b", 0));
        assert_eq!(
            crate::lines::said().len(),
            1,
            "asks let go as they fill again inside the quarter go unsaid"
        );
        tokio::time::advance(Duration::from_millis(1)).await;
        outbox.ask(wanted("b", 1));
        assert_eq!(
            crate::lines::said().len(),
            2,
            "and one still let go once the quarter has passed is said"
        );
        outbox.ask(wanted("b", 2));
        assert_eq!(crate::lines::said().len(), 2, "once");
        // Our council on what an outbox says anew, second round (F61):
        // the two lines name two troubles, so the one just said holds
        // nothing of the other back.
        while given(&mut outbox).is_some() {}
        for at in 0..17 {
            outbox.ask(wanted(&format!("{}{at}", "a".repeat(1024 * 1024)), 0));
        }
        let said = crate::lines::said();
        assert_eq!(
            said.len(),
            3,
            "asks let go for the bytes their names take are said in the quarter the other line was"
        );
        assert!(said.last().is_some_and(|line| line.contains("names")));
    }

    // Our council on what an outbox says anew, second round (F57): a
    // line was said again only once the asks kept had all been read,
    // so an end asking as fast as this one read had its asks let go
    // for hours on one line, which is what the lines were made to end.
    #[tokio::test(start_paused = true)]
    async fn asks_let_go_while_the_asks_kept_never_empty_are_said_each_quarter_of_an_hour() {
        let apart = LET_GO_SAID_APART;
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        for at in 0..=MOST_ASKED {
            outbox.ask(wanted("a", u64::try_from(at).expect("a count fits")));
        }
        let said = crate::lines::said();
        assert_eq!(said.len(), 1, "the first ask let go is said");
        assert!(
            said.last().is_some_and(|line| !line.contains("unsaid")),
            "with none let go unsaid before it: {said:?}"
        );
        for quarter in 1..=3 {
            // One is read and the other end asks on: the room made is
            // taken, and two more are let go inside the quarter.
            assert!(matches!(given(&mut outbox), Some(Next::Read(_))));
            outbox.ask(wanted("b", quarter));
            outbox.ask(wanted("c", quarter));
            outbox.ask(wanted("d", quarter));
            tokio::time::advance(apart).await;
            outbox.ask(wanted("e", quarter));
            let said = crate::lines::said();
            assert_eq!(
                u64::try_from(said.len()).ok(),
                Some(1 + quarter),
                "asks still let go a quarter of an hour on are said, the asks kept never all read"
            );
            assert!(
                said.last()
                    .is_some_and(|line| line.contains("; 2 asks were let go unsaid since")),
                "with how many were let go unsaid since the line before: {:?}",
                said.last()
            );
        }
    }

    // Our council on #1052: where one ask was let go unsaid, the next
    // line said "1 asks were let go unsaid".
    #[tokio::test(start_paused = true)]
    async fn one_ask_let_go_unsaid_is_said_as_one() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        for at in 0..=MOST_ASKED {
            outbox.ask(wanted("a", u64::try_from(at).expect("a count fits")));
        }
        // One more is let go inside the quarter, unsaid, and the next
        // after the quarter says it.
        outbox.ask(wanted("b", 1));
        tokio::time::advance(LET_GO_SAID_APART).await;
        outbox.ask(wanted("c", 1));
        let said = crate::lines::said();
        assert_eq!(said.len(), 2, "the first let go and the third: {said:?}");
        assert!(
            said[1].contains("; 1 ask was let go unsaid since this was last said"),
            "one let go unsaid is said as one: {}",
            said[1]
        );
    }

    // The same round (F58): the pace was shown to honour the count of
    // tellings it is handed, and nothing showed that a link hands it
    // the count it read as it asked, not the count as the ask runs.
    #[test]
    fn an_ask_a_link_began_before_a_telling_asks_nobody_the_way_told_since() {
        /// A person there, who says first that they were asked after.
        struct SaysAsked(std::sync::mpsc::Sender<()>);

        impl Presence for SaysAsked {
            fn here(&mut self) -> bool {
                let _ = self.0.send(());
                true
            }
        }

        // One thread for all that blocks, so the link's ask waits its
        // turn behind what this test holds there.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .enable_time()
            .start_paused(true)
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            // A byte a minute, so a piece waits on its pace.
            let rates = Rates {
                here: 1,
                away: None,
            };
            let pace = Arc::new(Pace::new(rates, Box::new(There)));
            let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
            let (let_go, held) = std::sync::mpsc::channel::<()>();
            let holding = tokio::task::spawn_blocking(move || {
                let _ = held.recv();
            });
            outbox.keep(piece("a", 0, "abcd"));
            assert_eq!(
                given(&mut outbox),
                None,
                "the piece waits on its pace, whose ask waits its turn"
            );
            let (asked, asking) = std::sync::mpsc::channel();
            pace.retold(rates, Box::new(SaysAsked(asked)));
            let_go.send(()).expect("the thread is held");
            holding.await.expect("what held the thread ends");
            // The link's ask has had its turn once one begun after it
            // has had its own.
            tokio::task::spawn_blocking(|| ())
                .await
                .expect("a turn after the link's ask");
            assert!(
                asking.try_recv().is_err(),
                "an ask a link began before a telling asks nobody the way told since"
            );
        });
    }

    // The same round: an ask whose own names pass the most bytes kept
    // was said to be let go "until some are read", which is never true
    // of it, and spent the line of asks that do wait on a read.
    #[test]
    fn an_ask_whose_own_names_pass_the_most_bytes_kept_is_said_as_such_once_a_link() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        let over = "a".repeat(16 * 1024 * 1024 + 1);
        outbox.ask(wanted(&over, 0));
        outbox.ask(wanted(&over, 1));
        assert!(given(&mut outbox).is_none(), "neither is kept");
        // Counted and matched rather than compared: nothing said
        // carries a name, and a failure mustn't print one.
        let said = crate::lines::said();
        assert_eq!(said.len(), 1, "it is said once");
        assert!(
            said[0].starts_with("the link to skiff was asked for a file whose own names")
                && !said[0].contains("until some are read"),
            "as an ask no read makes room for: {:?}",
            said[0].get(..120)
        );
        let long = |at: usize| format!("{}{at}", "a".repeat(1024 * 1024));
        for at in 0..17 {
            outbox.ask(wanted(&long(at), 0));
        }
        let said = crate::lines::said();
        assert_eq!(
            said.len(),
            2,
            "asks that wait on a read have their own line"
        );
        assert!(said[1].contains("until some are read"));
        while given(&mut outbox).is_some() {}
        outbox.ask(wanted(&over, 2));
        assert!(given(&mut outbox).is_none(), "it is let go still");
        assert_eq!(
            crate::lines::said().len(),
            2,
            "and unsaid, however many asks were read since"
        );
    }

    // Our council on the bound of the names kept (F24): only the file
    // was ever long, so a bound that left the quest uncounted passed,
    // though the other end chooses both; the ask past the bound
    // overshot it by hundreds of bytes, so one let go at the bound
    // itself passed; and a read that gave back less than it took did.
    #[test]
    fn names_are_kept_up_to_the_most_bytes_whichever_is_long_and_no_further() {
        /// The most bytes of names kept: sixteen mebibytes.
        const MOST: usize = 16 * 1024 * 1024;
        /// A file asked for whose quest's name takes `quest` bytes and
        /// whose own takes `file`.
        fn named(quest: usize, file: usize) -> Wanted {
            Wanted {
                quest: "q".repeat(quest),
                file: "f".repeat(file),
                at: None,
            }
        }
        /// Whether an outbox asked for `wanted` and nothing else keeps
        /// it to be read.
        fn kept(wanted: Wanted) -> bool {
            let mut outbox = Outbox::new(Some(swift()), OTHER);
            outbox.ask(wanted);
            matches!(given(&mut outbox), Some(Next::Read(_)))
        }
        assert!(kept(named(MOST - 1, 1)), "names of the most bytes are kept");
        assert!(!kept(named(MOST, 1)), "a quest a byte longer is let go");
        assert!(!kept(named(1, MOST)), "and a file a byte longer");

        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.ask(named(MOST - 1, 1));
        assert!(matches!(given(&mut outbox), Some(Next::Read(_))));
        outbox.ask(named(1, MOST - 1));
        assert!(
            matches!(given(&mut outbox), Some(Next::Read(_))),
            "an ask read gives back all the room its names took"
        );
    }

    /// A person asked after who never answers until the test ends, saying
    /// first that they were asked.
    struct NeverAnswers {
        asked: std::sync::mpsc::Sender<()>,
        ended: std::sync::mpsc::Receiver<()>,
    }

    impl Presence for NeverAnswers {
        fn here(&mut self) -> bool {
            let _ = self.asked.send(());
            // Held until the test lets go of its end.
            let _ = self.ended.recv();
            true
        }
    }

    /// How long a test waits on what should come at once before it fails
    /// rather than hang.
    const GUARD: Duration = Duration::from_secs(30);

    // Round judge-20261204T173654299-000004: the link whose own ask after
    // the person never came back kept every share of its waiting for
    // good, while its messages and its machine's facts went on, so it
    // looked well and nothing said it wasn't.
    #[tokio::test(start_paused = true)]
    async fn a_share_whose_own_ask_after_the_person_never_returns_still_goes() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(person)))), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        {
            let mut next = pin!(outbox.next());
            let mut context = Context::from_waker(Waker::noop());
            assert!(matches!(next.as_mut().poll(&mut context), Poll::Pending));
            asking
                .recv_timeout(GUARD)
                .expect("the pace asks after the person");
            assert!(
                matches!(next.as_mut().poll(&mut context), Poll::Pending),
                "the share waits while the person is asked after"
            );
        }
        // Past the time an ask may be out, by the link's clock, which
        // this test moves by hand. The guard is against a hang, and is
        // kept by a thread since that clock stands still.
        tokio::time::advance(share_pace::ANSWER_HOLDS_FOR + Duration::from_secs(2)).await;
        let (late, guard) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(GUARD);
            let _ = late.send(());
        });
        let sent = tokio::select! {
            sent = outbox.next() => sent.ok(),
            _ = guard => None,
        };
        assert_eq!(
            sent,
            Some(Next::Goes(piece("a", 0, "abcd"))),
            "the share goes once its ask has been out too long"
        );
    }

    // Round judge-20261204T173654299-000004: every test waited `next`
    // through on a pace that never owes, so nothing held it to being let
    // go of and asked again, as the link's loop does at each other thing
    // it hears.
    #[tokio::test(start_paused = true)]
    async fn what_waits_on_its_pace_is_asked_of_it_once_however_often_it_is_let_go() {
        // A byte a minute: the first piece goes at once, and the next
        // waits four minutes for the first's four bytes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(There)))), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(piece("a", 4, "efgh"));
        let first = outbox.next().await.expect("the pace answers");
        assert_eq!(first, Next::Goes(piece("a", 0, "abcd")));

        // Let go of while the pace is asked, and again once it has said
        // how long the piece waits. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while !matches!(outbox.first, First::Goes(_)) {
            assert_eq!(given(&mut outbox), None, "the piece waits on its pace");
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the piece waits"
            );
            tokio::task::yield_now().await;
        }
        for _ in 0..8 {
            assert_eq!(given(&mut outbox), None, "the piece waits out its time");
        }

        // Asked of the pace once, it owes the first piece's bytes alone;
        // asked again each time, it would owe them over and over.
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(piece("a", 4, "efgh"))),
            "the piece goes once the first's bytes are waited out"
        );
        assert!(outbox.is_empty());
    }

    /// What `outbox` gives next once its pace has answered, which these
    /// tests' paces do without the clock moving. The guard is against a
    /// hang.
    async fn given_once_answered(outbox: &mut Outbox) -> Next {
        let guard = std::time::Instant::now() + GUARD;
        loop {
            if let Some(next) = given(outbox) {
                return next;
            }
            assert!(
                std::time::Instant::now() < guard,
                "the pace never let what waits go"
            );
            tokio::task::yield_now().await;
        }
    }

    /// Has `outbox` ask its pace of the piece that waits first, until it
    /// is told how long that waits. The guard is against a hang.
    async fn told_how_long(outbox: &mut Outbox) {
        let guard = std::time::Instant::now() + GUARD;
        while !matches!(outbox.first, First::Goes(_)) {
            assert_eq!(given(outbox), None, "the piece waits on its pace");
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the piece waits"
            );
            tokio::task::yield_now().await;
        }
    }

    // Round council-20261204T185414317-000010: an ask kept in its place
    // behind a file waited out that file's pace, which every link of the
    // node runs up and nothing bounds, so a run or what stops one went
    // minutes after its asker had given up on it.
    #[tokio::test(start_paused = true)]
    async fn a_file_an_ask_waits_behind_goes_with_it_and_is_counted_as_it_goes() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        let said = [
            piece("a", 0, "abcd"),
            piece("a", 4, "efgh"),
            start(1),
            piece("a", 8, "ijkl"),
            piece("a", 12, "mnop"),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, second, ask, third, fourth] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);

        // The clock stands still, so nothing here waits a pace out.
        assert_eq!(
            given(&mut outbox),
            Some(second),
            "a piece an ask waits behind goes without its pace"
        );
        assert_eq!(given(&mut outbox), Some(ask), "the ask goes in its place");

        // The pace is asked of their bytes as they go, so the piece
        // after them waits all eight out. Round
        // judge-20261204T211339094-000018: it went free of them, their
        // bytes told only with its own. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(8 * 60) {
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the pieces that went with the ask"
            );
            tokio::task::yield_now().await;
        }
        told_how_long(&mut outbox).await;
        tokio::time::advance(Duration::from_secs(7 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "the piece after waits out the bytes that went with the ask"
        );
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(given(&mut outbox), Some(third));

        // The pace goes by the machine's clock, which the stopped one
        // never moves, so the last piece waits all twelve out.
        told_how_long(&mut outbox).await;
        tokio::time::advance(Duration::from_secs(11 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "the bytes that went with the ask are counted, so the piece still waits"
        );
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(given(&mut outbox), Some(fourth));
        assert!(outbox.is_empty());
    }

    /// What `outbox` gives once the person its pace asks after, who never
    /// answers, has been asked and the ask has been out too long, by the
    /// link's clock, which the test moves by hand.
    async fn given_up_on(outbox: &mut Outbox, asking: &std::sync::mpsc::Receiver<()>) -> Next {
        assert_eq!(given(outbox), None, "the share waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person");
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        given_once_answered(outbox).await
    }

    // Round judge-20261204T190917618-000012: a file's bytes whose pace
    // was given up on went uncounted, a file whole among them, though
    // the pace can count them on what it last learned and ask nobody.
    #[tokio::test(start_paused = true)]
    async fn a_file_whose_pace_never_answers_is_counted_all_the_same() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(person)))), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(piece("a", 4, "efgh"));
        assert_eq!(
            given_up_on(&mut outbox, &asking).await,
            Next::Goes(piece("a", 0, "abcd")),
            "the piece goes once its ask has been out too long"
        );

        // The ask after the person is still out, so the pace answers the
        // next piece from what it has counted, without the clock moving.
        let guard = std::time::Instant::now() + GUARD;
        while !matches!(outbox.first, First::Goes(_)) {
            assert_eq!(
                given(&mut outbox),
                None,
                "the piece after one given up on waits out the bytes that went"
            );
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the next piece waits"
            );
            tokio::task::yield_now().await;
        }
        tokio::time::advance(Duration::from_secs(3 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "all four bytes that went are waited out"
        );
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(given(&mut outbox), Some(Next::Goes(piece("a", 4, "efgh"))));
    }

    // Round council-20261204T200358558-000013: a file that went with an
    // ask while its pace was still being asked was left to that ask to
    // count, so where the pace never answered it went uncounted, by the
    // door beside the one just closed.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_while_its_pace_never_answered_is_counted() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);

        // Round council-20261204T204144356-000015: past the time that
        // ask may be out its bytes were kept for this link's next file,
        // which the other end might never ask for. They are counted as
        // the link next looks, with nothing of its own to send, so every
        // link's files wait them out.
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(given(&mut outbox), None, "nothing waits to go");
        assert!(
            pace.owed_unasked(0) >= Duration::from_secs(2 * 60),
            "the piece that went with the ask is counted, whatever this link sends next"
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff wasn't told")),
            "the one line said of it names the link: {said:?}"
        );
        outbox.keep(piece("a", 4, "efgh"));
        let guard = std::time::Instant::now() + GUARD;
        while !matches!(outbox.first, First::Goes(_)) {
            assert_eq!(given(&mut outbox), None, "the next piece waits on its pace");
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the next piece waits"
            );
            tokio::task::yield_now().await;
        }
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "the next piece waits out the one that went with the ask"
        );
        tokio::time::advance(Duration::from_secs(3 * 60)).await;
        assert_eq!(given(&mut outbox), Some(Next::Goes(piece("a", 4, "efgh"))));
    }

    /// Keeps a piece of four bytes in `outbox`, whose pace asks after a
    /// person slow to answer, and has it go with an ask kept behind it,
    /// its pace still being asked.
    fn gone_with_an_ask(outbox: &mut Outbox, asking: &std::sync::mpsc::Receiver<()>) {
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(given(outbox), None, "the piece waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person");
        outbox.keep(start(1));
        assert_eq!(given(outbox), Some(Next::Goes(piece("a", 0, "abcd"))));
        assert_eq!(given(outbox), Some(Next::Goes(start(1))));
    }

    /// Waits until `pace`, a byte a minute, has counted the four bytes
    /// asked of it. The guard is against a hang.
    async fn counted_by(pace: &Pace) {
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(2 * 60) {
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the piece"
            );
            tokio::task::yield_now().await;
        }
    }

    // Round council-20261204T204144356-000015: no test let such an ask
    // answer, so one counted again as though it never had, or said to be
    // given up on, would have passed.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_whose_pace_then_answered_is_counted_once() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        // The person answers that ask, and each one after it, and the
        // pace counts the piece as it hears them.
        for _ in 0..8 {
            test.send(()).expect("the person is still asked after");
        }
        counted_by(&pace).await;

        outbox.keep(piece("a", 4, "efgh"));
        let guard = std::time::Instant::now() + GUARD;
        while !matches!(outbox.first, First::Goes(_)) {
            assert_eq!(given(&mut outbox), None, "the next piece waits on its pace");
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the next piece waits"
            );
            tokio::task::yield_now().await;
        }
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "the next piece waits the first's out"
        );
        tokio::time::advance(Duration::from_secs(3 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(piece("a", 4, "efgh"))),
            "the first's bytes are waited out once, not twice"
        );
        // Round council-20261204T210249934-000017: a second count told
        // with the next piece's ask held that piece back no longer, so
        // it passed. The pace goes by the machine's clock, which the
        // stopped one never moved: the two pieces' eight minutes stand.
        assert!(
            pace.owed_unasked(0) <= Duration::from_secs(8 * 60),
            "nor are they counted again with the next piece's"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that answered isn't given up on"
        );
    }

    /// A person the asking after whom fails once the test lets it, saying
    /// first that they were asked.
    struct Fails {
        asked: std::sync::mpsc::Sender<()>,
        ended: std::sync::mpsc::Receiver<()>,
    }

    impl Presence for Fails {
        fn here(&mut self) -> bool {
            let _ = self.asked.send(());
            let _ = self.ended.recv();
            panic!("the asking after the person failed, as this test has it");
        }
    }

    // Round council-20261204T204144356-000015: an ask of the pace that
    // ended by failing, its file gone with an ask, was let go as though
    // it had answered: its bytes uncounted and nothing said, where the
    // same failure waited on ends the link.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_whose_pace_then_failed_is_counted_and_ends_the_link() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = Fails { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        test.send(()).expect("the person is still asked after");

        // With nothing to send the link's next thing never comes, until
        // the failed ask ends it. The guard is against a hang.
        let mut context = Context::from_waker(Waker::noop());
        let guard = std::time::Instant::now() + GUARD;
        loop {
            let ended = pin!(outbox.next()).as_mut().poll(&mut context);
            if matches!(ended, Poll::Ready(Err(_))) {
                break;
            }
            assert!(
                ended.is_pending() && std::time::Instant::now() < guard,
                "an ask of the pace that failed ends the link: {ended:?}"
            );
            tokio::task::yield_now().await;
        }
        assert!(
            pace.owed_unasked(0) >= Duration::from_secs(2 * 60),
            "the piece that went with the ask is counted all the same"
        );
        // Round council-20261204T210249934-000017: counted twice, or
        // said to be given up on, it passed.
        assert!(
            pace.owed_unasked(0) <= Duration::from_secs(4 * 60),
            "and counted once"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that failed isn't said to be given up on"
        );
    }

    // Round judge-20261204T211339094-000018: a file that went with an
    // ask before its pace was asked at all was kept for this link's next
    // file, which the other end might never ask for, so it went
    // uncounted by the door beside the two just closed.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_before_its_pace_was_asked_is_counted_at_once() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(start(1));
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(piece("a", 0, "abcd"))),
            "a piece an ask waits behind goes without its pace"
        );
        assert_eq!(given(&mut outbox), Some(Next::Goes(start(1))));

        // With nothing more to send, the pace counts the piece all the
        // same, and once. Round judge-20261204T215531671-000020: the
        // one look after might come before the ask read as answered, so
        // the link is looked at until it keeps the ask no longer. The
        // guard is against a hang.
        counted_by(&pace).await;
        let guard = std::time::Instant::now() + GUARD;
        while !outbox.unheard.is_empty() {
            assert_eq!(given(&mut outbox), None, "nothing waits to go");
            assert!(
                std::time::Instant::now() < guard,
                "an ask of the pace that answered is still kept"
            );
            tokio::task::yield_now().await;
        }
        assert!(
            pace.owed_unasked(0) <= Duration::from_secs(4 * 60),
            "the piece that went with the ask is counted once"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that answered isn't given up on"
        );
    }

    // The same round: counted without asking after the person instead,
    // a link sending only such files would never learn they had come
    // back, and go on at the rate of their being away. The pace is asked
    // afresh, and given up on in its time like any ask.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_unasked_has_the_person_asked_after_and_is_given_up_on() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(start(1));
        assert_eq!(given(&mut outbox), Some(Next::Goes(piece("a", 0, "abcd"))));
        assert_eq!(given(&mut outbox), Some(Next::Goes(start(1))));
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person, though the piece has gone");

        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(given(&mut outbox), None, "nothing waits to go");
        let counted = pace.owed_unasked(0);
        assert!(
            (Duration::from_secs(2 * 60)..=Duration::from_secs(4 * 60)).contains(&counted),
            "the piece is counted once, its ask given up on: {counted:?}"
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff wasn't told")),
            "the one line said of it names the link: {said:?}"
        );
    }

    // Round judge-20261204T211339094-000018: a link that ended with an
    // ask of the pace still out let go of it, so where that ask never
    // answered the file it was for went uncounted.
    #[tokio::test(start_paused = true)]
    async fn a_link_ended_with_an_ask_that_never_answers_has_its_file_counted() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        drop(outbox);

        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        counted_by(&pace).await;
        let counted = pace.owed_unasked(0);
        assert!(
            counted <= Duration::from_secs(4 * 60),
            "the piece is counted once: {counted:?}"
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff wasn't told")),
            "the one line said of it names the link that was: {said:?}"
        );
    }

    // The same round: nor did anything count the file of an ask that
    // failed once its link had ended.
    #[tokio::test(start_paused = true)]
    async fn a_link_ended_with_an_ask_that_then_fails_has_its_file_counted() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = Fails { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        drop(outbox);
        test.send(()).expect("the person is still asked after");

        counted_by(&pace).await;
        let counted = pace.owed_unasked(0);
        assert!(
            counted <= Duration::from_secs(4 * 60),
            "the piece is counted once: {counted:?}"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that failed isn't said to be given up on"
        );
    }

    // Round judge-20261204T215531671-000020: no test let such an ask
    // answer once its link had ended, so what it was left to could have
    // counted every ask it was left, answered or not, and passed.
    #[tokio::test(start_paused = true)]
    async fn a_link_ended_with_an_ask_that_then_answers_has_its_file_counted_once() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        drop(outbox);
        test.send(()).expect("the person is still asked after");

        // What the ask was left to holds the pace until it has done
        // with the ask. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while Arc::strong_count(&pace) > 1 {
            assert!(
                std::time::Instant::now() < guard,
                "the ask the link left was never done with"
            );
            tokio::task::yield_now().await;
        }
        let counted = pace.owed_unasked(0);
        assert!(
            (Duration::from_secs(2 * 60)..=Duration::from_secs(4 * 60)).contains(&counted),
            "the piece is counted once, by its ask: {counted:?}"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that answered isn't given up on"
        );
    }

    // The same round: nor did anything fail were an ask that answered
    // given up on all the same, its time having passed before the link
    // next looked at it.
    #[tokio::test(start_paused = true)]
    async fn a_file_gone_with_an_ask_whose_pace_answered_is_not_given_up_on_after() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (test, ended) = std::sync::mpsc::channel();
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let pace = Arc::new(Pace::new(rates, Box::new(person)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        gone_with_an_ask(&mut outbox, &asking);
        assert_eq!(outbox.unheard.len(), 1, "the ask of the pace is kept");
        test.send(()).expect("the person is still asked after");

        // The ask answers, and only then does its time pass, before the
        // link looks at it again. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while !outbox.unheard.iter().all(|ask| ask.asking.is_finished()) {
            assert!(
                std::time::Instant::now() < guard,
                "the ask of the pace never answered"
            );
            tokio::task::yield_now().await;
        }
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(given(&mut outbox), None, "nothing waits to go");
        assert!(
            outbox.unheard.is_empty(),
            "an ask that answered is kept no longer"
        );
        let counted = pace.owed_unasked(0);
        assert!(
            (Duration::from_secs(2 * 60)..=Duration::from_secs(4 * 60)).contains(&counted),
            "the piece is counted once, by its ask: {counted:?}"
        );
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that answered isn't given up on"
        );
    }

    // Round judge-20261204T190917618-000012: nothing failed were a pace
    // given up on though its answer had come, as where the link's loop
    // comes back round to it only once the time to give up has passed.
    #[tokio::test(start_paused = true)]
    async fn an_answer_that_came_is_taken_though_the_time_to_give_up_has_passed() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(There)))), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(piece("a", 4, "efgh"));
        assert_eq!(
            given_once_answered(&mut outbox).await,
            Next::Goes(piece("a", 0, "abcd"))
        );

        // The pace is asked of the next piece and answers, with nobody
        // back to hear it until the time to give up on it has passed.
        assert_eq!(given(&mut outbox), None, "the piece waits on its pace");
        let guard = std::time::Instant::now() + GUARD;
        while let First::Asking(ask) = &outbox.first {
            if ask.asking.is_finished() {
                break;
            }
            assert!(
                std::time::Instant::now() < guard,
                "the pace never said how long the piece waits"
            );
            tokio::task::yield_now().await;
        }
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(given(&mut outbox), None, "the piece waits as its pace said");
        assert_eq!(
            crate::lines::said(),
            Vec::<String>::new(),
            "a pace that answered isn't given up on"
        );
        tokio::time::advance(Duration::from_secs(4 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(piece("a", 4, "efgh"))),
            "the piece goes once the first's bytes are waited out, counted once"
        );
    }

    // Round judge-20261204T190917618-000012: the line said of a pace
    // given up on named no link, on a node that keeps several, and blamed
    // a call program, which is stopped before the pace is given up on.
    #[tokio::test(start_paused = true)]
    async fn a_pace_given_up_on_is_said_naming_its_link() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(person)))), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(
            given_up_on(&mut outbox, &asking).await,
            Next::Goes(piece("a", 0, "abcd"))
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff")),
            "the one line said names the link: {said:?}"
        );
        // Our council on #796 (its third round, F22): the line read as
        // one link's trouble, though the ask that never came back is the
        // node's, every link of it sends at the person's rate while it
        // is out, and nothing said where to look.
        assert!(
            said.iter()
                .all(|line| line.contains("every link") && line.contains("mark, seen and call")),
            "the line says it is the node's and what the pace asks: {said:?}"
        );
    }

    /// What `outbox` gives next once its pace has answered and the time
    /// it said is waited out. The pace counts by the machine's clock to
    /// the millisecond, so a second count inside the first's millisecond
    /// owes one, which the link's clock, standing still, never passes:
    /// a test that counts twice waits it out by hand. The guard is
    /// against a hang.
    async fn given_once_waited_out(outbox: &mut Outbox) -> Next {
        let guard = std::time::Instant::now() + GUARD;
        loop {
            if let Some(next) = given(outbox) {
                return next;
            }
            if matches!(outbox.first, First::Goes(_)) {
                tokio::time::advance(Duration::from_secs(60)).await;
            }
            assert!(
                std::time::Instant::now() < guard,
                "the pace never let what waits go"
            );
            tokio::task::yield_now().await;
        }
    }

    /// What `outbox` gives next once the pace asked of it, which says
    /// through `asking` that it was, is given up on and what it then
    /// owes is waited out.
    async fn given_up_and_waited_out(
        outbox: &mut Outbox,
        asking: &std::sync::mpsc::Receiver<()>,
    ) -> Next {
        assert_eq!(given(outbox), None, "the share waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person");
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        given_once_waited_out(outbox).await
    }

    // Our council on #796 (its second round, F27): the line was said
    // once in a link's life, so a pace given up on anew once its file
    // named another way went unsaid for as long as the link stood. Our
    // council on the first fix of that (F27): kept to once an hour
    // whatever was told, the way named minutes after the line was read,
    // which hung as the first did, went as unsaid.
    #[tokio::test(start_paused = true)]
    async fn a_pace_told_another_way_and_given_up_on_again_is_said_again() {
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let (asked, asking) = std::sync::mpsc::channel();
        let (_first, ended) = std::sync::mpsc::channel();
        let pace = Arc::new(Pace::new(rates, Box::new(NeverAnswers { asked, ended })));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(
            given_up_and_waited_out(&mut outbox, &asking).await,
            Next::Goes(piece("a", 0, "abcd"))
        );
        // The next piece is answered on what the pace last learned,
        // the ask that never came back still out: nothing more is
        // given up on, so nothing more is said.
        outbox.keep(piece("a", 4, "efgh"));
        assert_eq!(
            given_once_waited_out(&mut outbox).await,
            Next::Goes(piece("a", 4, "efgh"))
        );
        assert_eq!(crate::lines::said().len(), 1, "the first is said");

        // Told another way that never answers, minutes after the line
        // was said, and given up on.
        let (asked, asking) = std::sync::mpsc::channel();
        let (_second, ended) = std::sync::mpsc::channel();
        pace.retold(rates, Box::new(NeverAnswers { asked, ended }));
        outbox.keep(piece("a", 8, "ijkl"));
        assert_eq!(
            given_up_and_waited_out(&mut outbox, &asking).await,
            Next::Goes(piece("a", 8, "ijkl"))
        );
        let said = crate::lines::said();
        assert!(
            matches!(
                said.as_slice(),
                [_, again] if again.starts_with("the link to skiff wasn't told")
            ),
            "the way told since the line was said is given up on, and said: {said:?}"
        );
    }

    // Our council on the pace's keeping of that line (F20, F21): an
    // ask of the way before, given up on once the settings told
    // another, was said as trouble of the way just told, and that way's
    // own give-up then went unsaid for an hour; and no test had a
    // give-up go unsaid, so nothing held a link to asking the pace
    // whether it is said.
    #[tokio::test(start_paused = true)]
    async fn an_ask_of_the_way_before_given_up_on_once_told_another_goes_unsaid() {
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let (asked, asking) = std::sync::mpsc::channel();
        let (_before, ended) = std::sync::mpsc::channel();
        let pace = Arc::new(Pace::new(rates, Box::new(NeverAnswers { asked, ended })));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(given(&mut outbox), None, "the piece waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person");
        let (asked, asking) = std::sync::mpsc::channel();
        let (_since, ended) = std::sync::mpsc::channel();
        pace.retold(rates, Box::new(NeverAnswers { asked, ended }));
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(
            given_once_waited_out(&mut outbox).await,
            Next::Goes(piece("a", 0, "abcd")),
            "the piece goes once its ask has been out too long"
        );
        let said = crate::lines::said();
        assert!(
            said.is_empty(),
            "nothing waits on the way before, so giving up on it isn't said: {said:?}"
        );

        // The way told since never answers either, and that is said.
        // Its piece is the second counted, so what it may owe is
        // waited out.
        outbox.keep(piece("a", 4, "efgh"));
        assert_eq!(
            given_up_and_waited_out(&mut outbox, &asking).await,
            Next::Goes(piece("a", 4, "efgh"))
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to skiff wasn't told")),
            "the way told since is given up on, and said: {said:?}"
        );
    }

    // Our council on the outbox's bound of its asks, third round
    // (F25): an ask of the way before given up on while an ask of the
    // way told since was out was said as that way's trouble, of a way
    // that might yet answer, and marked its ask late.
    #[tokio::test(start_paused = true)]
    async fn an_ask_of_the_way_before_given_up_on_says_nothing_of_one_out_the_way_told_since() {
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let (asked, asking) = std::sync::mpsc::channel();
        let (_before, ended) = std::sync::mpsc::channel();
        let pace = Arc::new(Pace::new(rates, Box::new(NeverAnswers { asked, ended })));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(given(&mut outbox), None, "the piece waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person");
        let (asked, asking) = std::sync::mpsc::channel();
        let (_since, ended) = std::sync::mpsc::channel();
        pace.retold(rates, Box::new(NeverAnswers { asked, ended }));
        // Another link asks the way told since, which never answers
        // either, before the first gives up.
        let mut other = Outbox::new(Some(Arc::clone(&pace)), "tern");
        other.keep(piece("b", 0, "abcd"));
        assert_eq!(given(&mut other), None, "its piece waits on its pace");
        asking
            .recv_timeout(GUARD)
            .expect("the pace asks after the person the way told since");
        tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
        assert_eq!(
            given_once_waited_out(&mut outbox).await,
            Next::Goes(piece("a", 0, "abcd")),
            "the piece goes once its ask has been out too long"
        );
        let said = crate::lines::said();
        assert!(
            said.is_empty(),
            "giving up on the way before says nothing of the way told since: {said:?}"
        );
        assert_eq!(
            given_once_waited_out(&mut other).await,
            Next::Goes(piece("b", 0, "abcd")),
            "the other link's piece goes once its own ask has been out too long"
        );
        let said = crate::lines::said();
        assert!(
            matches!(said.as_slice(), [line] if line.starts_with("the link to tern wasn't told")),
            "which the link that asked the way told since says: {said:?}"
        );
    }

    // The same finding (F20), for the two places a link gives up on an
    // ask whose file went with an ask of the other end's: as it next
    // looks, and once it has ended.
    #[tokio::test(start_paused = true)]
    async fn an_ask_of_the_way_before_whose_file_has_gone_is_given_up_on_unsaid() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        for ended_first in [false, true] {
            let (asked, asking) = std::sync::mpsc::channel();
            let (_before, ended) = std::sync::mpsc::channel();
            let pace = Arc::new(Pace::new(rates, Box::new(NeverAnswers { asked, ended })));
            let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
            gone_with_an_ask(&mut outbox, &asking);
            pace.retold(rates, Box::new(There));
            if ended_first {
                drop(outbox);
                tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
            } else {
                tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
                assert_eq!(given(&mut outbox), None, "nothing waits to go");
            }
            counted_by(&pace).await;
            let said = crate::lines::said();
            assert!(
                said.is_empty(),
                "the piece is counted and nothing said, the link ended {ended_first}: {said:?}"
            );
        }
    }

    // Our council on what an outbox says anew (F28): the test above
    // lets nothing ask the way told since, so no ask is out as the old
    // one is given up on and nothing is said whatever count the link
    // kept; a give-up that went by the pace's count, at either of
    // these two places, would have passed it.
    #[tokio::test(start_paused = true)]
    async fn an_ask_of_the_way_before_whose_file_went_says_nothing_of_the_way_told_since() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        for ended_first in [false, true] {
            let heard = crate::lines::said().len();
            let (asked, asking) = std::sync::mpsc::channel();
            let (_before, ended) = std::sync::mpsc::channel();
            let pace = Arc::new(Pace::new(rates, Box::new(NeverAnswers { asked, ended })));
            let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
            gone_with_an_ask(&mut outbox, &asking);
            let (asked, asking) = std::sync::mpsc::channel();
            let (_since, ended) = std::sync::mpsc::channel();
            pace.retold(rates, Box::new(NeverAnswers { asked, ended }));
            // Another link asks the way told since, which never answers
            // either, before the first gives up.
            let mut other = Outbox::new(Some(Arc::clone(&pace)), "tern");
            other.keep(piece("b", 0, "abcd"));
            assert_eq!(given(&mut other), None, "its piece waits on its pace");
            asking
                .recv_timeout(GUARD)
                .expect("the pace asks after the person the way told since");
            if ended_first {
                drop(outbox);
                tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
            } else {
                tokio::time::advance(PACE_ANSWERS_WITHIN + Duration::from_secs(1)).await;
                assert_eq!(given(&mut outbox), None, "nothing waits to go");
            }
            counted_by(&pace).await;
            let said = crate::lines::said().split_off(heard);
            assert!(
                said.is_empty(),
                "the piece is counted and nothing said of the way told since, the link ended \
                 {ended_first}: {said:?}"
            );
            assert_eq!(
                given_once_waited_out(&mut other).await,
                Next::Goes(piece("b", 0, "abcd")),
                "the other link's piece goes once its own ask has been out too long"
            );
            let said = crate::lines::said().split_off(heard);
            assert!(
                matches!(said.as_slice(), [line] if line.starts_with("the link to tern wasn't told")),
                "which the link that asked the way told since says: {said:?}"
            );
        }
    }

    // KP0L6A's ruling of 4 December 2026, on what the rounds above
    // counted: every ask held its place and sent the files before it at
    // once, so a session steered every few seconds sent its link's files
    // at the wire's speed, however long the pace had them wait.
    #[tokio::test(start_paused = true)]
    async fn only_an_ask_that_needs_the_files_before_it_sends_them_ahead_of_their_pace() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        let said = [
            piece("a", 0, "abcd"),
            piece("a", 4, "efgh"),
            piece("a", 8, "ijkl"),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, second, third] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        told_how_long(&mut outbox).await;

        // A steer a second for a minute, by the link's clock, which the
        // test moves by hand.
        for ask in 1..=60 {
            assert_eq!(
                says(&mut outbox, steer(ask)),
                Some(steer(ask)),
                "a steer goes at once, though files wait"
            );
            assert_eq!(
                given(&mut outbox),
                None,
                "no piece leaves ahead of its time for a steer"
            );
            tokio::time::advance(Duration::from_secs(1)).await;
        }

        assert_eq!(
            says(&mut outbox, start(61)),
            None,
            "a start keeps its place behind the files"
        );
        assert_eq!(given(&mut outbox), Some(second), "and they go with it");
        assert_eq!(given(&mut outbox), Some(third));
        assert_eq!(given(&mut outbox), Some(Next::Goes(start(61))));
        assert!(outbox.is_empty());

        // All twelve bytes are counted, the last piece's as it went. The
        // guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(11 * 60) {
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the pieces that went with the start"
            );
            tokio::task::yield_now().await;
        }
    }

    // The same ruling: an ask that needs no file still follows the asks
    // said before it, since a steer may be to the session a start
    // begins, and what stops a run must come after the run.
    #[tokio::test]
    async fn an_ask_that_needs_no_file_follows_the_asks_before_it_and_no_file() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        assert_eq!(
            says(&mut outbox, update(1)),
            Some(update(1)),
            "with only files waiting, it goes at once"
        );
        for unsent in [start(2), steer(3), piece("a", 4, "efgh"), update(4)] {
            assert_eq!(
                says(&mut outbox, unsent.clone()),
                None,
                "{unsent:?} follows the start still waiting"
            );
        }
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(
            sent,
            [
                piece("a", 0, "abcd"),
                start(2),
                steer(3),
                update(4),
                piece("a", 4, "efgh"),
            ]
            .map(Next::Goes),
            "the asks go in the order said, and those needing no file ahead of the file"
        );

        // The last of what waits may be such an ask.
        outbox.keep(piece("a", 8, "ijkl"));
        for unsent in [start(5), steer(6)] {
            assert_eq!(says(&mut outbox, unsent), None);
        }
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(
            sent,
            [piece("a", 8, "ijkl"), start(5), steer(6)].map(Next::Goes)
        );
        assert_eq!(
            says(&mut outbox, steer(7)),
            Some(steer(7)),
            "with nothing waiting, it goes at once again"
        );

        let mut unpaced = Outbox::new(None, OTHER);
        for sent in [start(1), steer(2), piece("a", 0, "abcd")] {
            assert_eq!(
                says(&mut unpaced, sent.clone()),
                Some(sent),
                "an end given no pace keeps nothing"
            );
        }
    }

    // The same ruling: an ask that names a quest sends ahead only that
    // quest's files, and goes ahead of the others', which keep to their
    // pace.
    #[tokio::test(start_paused = true)]
    async fn a_carry_sends_only_its_own_quests_files_ahead_of_their_pace() {
        const OTHER_QUEST: &str = "QEST-20261204-LAGOON";
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        let said = [
            piece("a", 0, "abcd"),
            piece("a", 4, "efgh"),
            piece_of(OTHER_QUEST, "b", 0, "mnop"),
            piece("a", 8, "ijkl"),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, second, others, third] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        assert_eq!(says(&mut outbox, carry(1, QUEST)), None);
        assert_eq!(given(&mut outbox), Some(second));
        assert_eq!(
            given(&mut outbox),
            Some(third),
            "its quest's piece goes ahead of another quest's"
        );
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(carry(1, QUEST))),
            "the carry goes once its own quest's files have"
        );

        // The three pieces gone are counted, so the other quest's waits
        // all twelve bytes out. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(11 * 60) {
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the pieces that went with the carry"
            );
            tokio::task::yield_now().await;
        }
        told_how_long(&mut outbox).await;
        tokio::time::advance(Duration::from_secs(11 * 60)).await;
        assert_eq!(
            given(&mut outbox),
            None,
            "another quest's piece keeps to its pace"
        );
        tokio::time::advance(Duration::from_secs(2 * 60)).await;
        assert_eq!(given(&mut outbox), Some(others));
        assert!(outbox.is_empty());
    }

    // The same ruling, where more than one such ask waits: each sends
    // its own files ahead as its turn comes, the asks between go in the
    // order said, and each file is counted once, one the pace had told
    // how long it waits as much as one it had not.
    #[tokio::test(start_paused = true)]
    async fn each_ask_kept_sends_its_own_files_ahead_in_its_turn() {
        const OTHER_QUEST: &str = "QEST-20261204-LAGOON";
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(Arc::clone(&pace)), OTHER);
        let said = [
            piece("a", 0, "abcd"),
            piece_of(OTHER_QUEST, "b", 0, "mnop"),
            piece("a", 4, "efgh"),
            piece_of(OTHER_QUEST, "b", 4, "qrst"),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, others, second, others_next] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        // The other quest's first piece is told how long it waits.
        told_how_long(&mut outbox).await;
        for unsent in [carry(1, QUEST), steer(2), carry(3, OTHER_QUEST), steer(4)] {
            assert_eq!(says(&mut outbox, unsent.clone()), None, "{unsent:?}");
        }

        assert_eq!(
            given(&mut outbox),
            Some(second),
            "the first carry's piece goes ahead of another quest's"
        );
        assert_eq!(given(&mut outbox), Some(Next::Goes(carry(1, QUEST))));
        assert_eq!(given(&mut outbox), Some(Next::Goes(steer(2))));
        // Twelve bytes are counted so far: the piece that went with the
        // carry was asked of the pace, though the one left before it had
        // been already. The guard is against a hang.
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(11 * 60) {
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the piece that went with the first carry"
            );
            tokio::task::yield_now().await;
        }

        assert_eq!(
            given(&mut outbox),
            Some(others),
            "the second carry's pieces go in its turn"
        );
        assert_eq!(given(&mut outbox), Some(others_next));
        assert_eq!(given(&mut outbox), Some(Next::Goes(carry(3, OTHER_QUEST))));
        assert_eq!(given(&mut outbox), Some(Next::Goes(steer(4))));
        assert!(outbox.is_empty());

        // All sixteen bytes are counted, and none twice: the link is
        // looked at until it keeps no ask of the pace, so none answers
        // after the count is read.
        let guard = std::time::Instant::now() + GUARD;
        while pace.owed_unasked(0) < Duration::from_secs(15 * 60) || !outbox.unheard.is_empty() {
            assert_eq!(given(&mut outbox), None, "nothing waits to go");
            assert!(
                std::time::Instant::now() < guard,
                "the pace never counted the piece that went with the second carry"
            );
            tokio::task::yield_now().await;
        }
        assert!(
            pace.owed_unasked(0) <= Duration::from_secs(16 * 60),
            "a piece the pace had told how long it waits was counted again"
        );
    }

    // Round council-20261204T230035983-000022: only a start, a carry,
    // a steer and an update were ever said to an outbox in a test, so
    // any of the other asks could have been moved among those that
    // send files ahead with every test passing.
    #[tokio::test]
    async fn each_kind_of_ask_but_a_start_or_a_carry_goes_ahead_and_sends_no_file() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        for ask in needing_nothing() {
            assert_eq!(
                says(&mut outbox, ask.clone()),
                Some(ask),
                "it goes at once, though a file waits"
            );
        }
        for ask in [start(7), carry(8, QUEST)] {
            assert_eq!(
                says(&mut outbox, ask.clone()),
                None,
                "{ask:?} keeps its place behind the file"
            );
        }
        for ask in needing_nothing() {
            assert_eq!(
                says(&mut outbox, ask.clone()),
                None,
                "{ask:?} follows the start still waiting"
            );
        }
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        let mut order = vec![piece("a", 0, "abcd"), start(7), carry(8, QUEST)];
        order.extend(needing_nothing());
        assert_eq!(
            sent,
            order.into_iter().map(Next::Goes).collect::<Vec<_>>(),
            "each goes after the start and the carry, in the order said"
        );
    }

    // The same round: no test said an ask once the last start had gone
    // while an ask kept behind it still waited, so one said then could
    // have gone ahead of the one said before it: what lets an ask go
    // ahead of that ask, which nothing would then let go.
    #[tokio::test]
    async fn an_ask_said_once_a_start_has_gone_follows_the_asks_still_kept() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        outbox.keep(piece("a", 0, "abcd"));
        for unsent in [start(11), steer(12)] {
            assert_eq!(says(&mut outbox, unsent), None);
        }
        assert_eq!(given(&mut outbox), Some(Next::Goes(piece("a", 0, "abcd"))));
        assert_eq!(given(&mut outbox), Some(Next::Goes(start(11))));

        // The steer still waits, and nothing else does.
        for said in needing_nothing().into_iter().chain([start(14)]) {
            assert_eq!(
                says(&mut outbox, said.clone()),
                None,
                "{said:?} follows the steer said before it"
            );
        }
        outbox.keep(piece("a", 4, "efgh"));
        assert_eq!(says(&mut outbox, steer(15)), None);
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        let mut order = vec![steer(12)];
        order.extend(needing_nothing());
        order.extend([start(14), steer(15), piece("a", 4, "efgh")]);
        assert_eq!(
            sent,
            order.into_iter().map(Next::Goes).collect::<Vec<_>>(),
            "the asks go in the order said, ahead of the file said after the start"
        );
    }

    // The same round: the only shares a test put before a carry were
    // pieces with bytes, so what a carry does with a share that names
    // every quest, or one that carries no file, was unsaid.
    #[tokio::test(start_paused = true)]
    async fn a_carry_sends_what_names_every_quest_ahead_with_its_own_quests_shares() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(pace), OTHER);
        let said = [
            piece_of(LAGOON, "b", 0, "mnop"),
            piece_of(LAGOON, "b", 4, "qrst"),
            shares(),
            holds(LAGOON),
            holds(QUEST),
            piece("a", 0, "abcd"),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, others, all, others_held, held, own] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        told_how_long(&mut outbox).await;
        assert_eq!(says(&mut outbox, carry(1, QUEST)), None);
        assert_eq!(
            given(&mut outbox),
            Some(all),
            "what names every quest goes ahead of another quest's piece"
        );
        // Our council on what an ask sends ahead (F7): nothing held
        // that a share carrying no file asks no pace as it goes ahead.
        assert!(
            outbox.unheard.is_empty(),
            "what carries no file is asked of no pace"
        );
        assert_eq!(
            given(&mut outbox),
            Some(held),
            "then what it holds of its own"
        );
        assert!(outbox.unheard.is_empty(), "nor is what it holds");
        assert_eq!(given(&mut outbox), Some(own));
        assert_eq!(given(&mut outbox), Some(Next::Goes(carry(1, QUEST))));
        assert_eq!(
            given(&mut outbox),
            None,
            "another quest's piece keeps to its pace"
        );
        // It was told how long it waits before the carry was said:
        // four minutes, for the piece gone before it.
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
        assert_eq!(
            given(&mut outbox),
            Some(others_held),
            "what the other quest holds follows its piece"
        );
        assert!(outbox.is_empty());
    }

    // The same round: a run names its quest, and the other end takes
    // that quest only once it has heard this end holds it, which a
    // share behind a file waiting on its pace had not yet said. A run
    // going ahead of it ran without its quest, and nothing asked again.
    #[tokio::test(start_paused = true)]
    async fn a_run_follows_what_this_end_holds_of_its_quest_and_sends_no_file() {
        // A byte a minute: a piece of four bytes owes the next four
        // minutes.
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(pace), OTHER);
        let said = [
            piece_of(LAGOON, "b", 0, "mnop"),
            piece_of(LAGOON, "b", 4, "qrst"),
            shares(),
            holds(LAGOON),
            holds(QUEST),
        ];
        for frame in said.clone() {
            outbox.keep(frame);
        }
        let [first, others, all, others_held, held] = said.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        told_how_long(&mut outbox).await;

        assert_eq!(
            says(&mut outbox, run(1, Some(QUEST))),
            None,
            "a run keeps its place behind what this end holds of its quest"
        );
        assert_eq!(
            says(&mut outbox, run(2, Some(QUEST))),
            None,
            "so does the next, said while that still waits"
        );
        assert_eq!(
            given(&mut outbox),
            Some(all),
            "what names every quest goes ahead of another quest's piece"
        );
        assert_eq!(
            given(&mut outbox),
            Some(held),
            "then what it holds of the quest"
        );
        assert_eq!(given(&mut outbox), Some(Next::Goes(run(1, Some(QUEST)))));
        assert_eq!(given(&mut outbox), Some(Next::Goes(run(2, Some(QUEST)))));
        assert_eq!(
            given(&mut outbox),
            None,
            "another quest's piece keeps to its pace"
        );

        // A run needs nothing where what this end holds of its quest
        // waits behind a file of that quest's, which the other end
        // asked for knowing this end holds it, nor where it names no
        // quest.
        outbox.keep(piece("a", 0, "abcd"));
        outbox.keep(holds(QUEST));
        for ask in [run(3, Some(LAGOON)), run(4, Some(QUEST)), run(5, None)] {
            assert_eq!(
                says(&mut outbox, ask.clone()),
                Some(ask),
                "it goes at once, and no file with it"
            );
        }
        assert_eq!(given(&mut outbox), None, "no file went ahead for a run");
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
        assert_eq!(given(&mut outbox), Some(others_held));
    }

    /// An outbox at a byte a minute whose first piece, of another
    /// quest, has gone and whose second owes the next four minutes,
    /// with `after` said behind them; and that second piece as it goes.
    async fn waiting_on_another_quests_piece(after: &[Frame]) -> (Outbox, Next) {
        let rates = Rates {
            here: 1,
            away: None,
        };
        let pace = Arc::new(Pace::new(rates, Box::new(There)));
        let mut outbox = Outbox::new(Some(pace), OTHER);
        let pieces = [
            piece_of(LAGOON, "b", 0, "mnop"),
            piece_of(LAGOON, "b", 4, "qrst"),
        ];
        for frame in pieces.iter().chain(after) {
            outbox.keep(frame.clone());
        }
        let [first, second] = pieces.map(Next::Goes);
        assert_eq!(given_once_answered(&mut outbox).await, first);
        told_how_long(&mut outbox).await;
        (outbox, second)
    }

    // Round council-20261204T233057793-000023: what this end holds of
    // the quest was always the last said before the run, so a run
    // sending all of its quest's said before it, a file's bytes among
    // them, would have passed.
    #[tokio::test(start_paused = true)]
    async fn a_run_sends_ahead_nothing_said_after_what_this_end_holds_of_its_quest() {
        let after = [holds(QUEST), piece("a", 0, "abcd"), shares()];
        let (mut outbox, others) = waiting_on_another_quests_piece(&after).await;
        let [held, file, all] = after.map(Next::Goes);

        assert_eq!(says(&mut outbox, run(1, Some(QUEST))), None);
        assert_eq!(
            given(&mut outbox),
            Some(held),
            "what this end holds of the quest goes ahead"
        );
        assert_eq!(given(&mut outbox), Some(Next::Goes(run(1, Some(QUEST)))));
        assert_eq!(
            given(&mut outbox),
            None,
            "the quest's file said after that keeps to its pace, and what follows it"
        );
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
        // The pace goes by the machine's clock, which has not moved, so
        // the file waits out both pieces before it: eight minutes.
        told_how_long(&mut outbox).await;
        tokio::time::advance(Duration::from_secs(9 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, file);
        assert_eq!(given(&mut outbox), Some(all));
    }

    // The same round: no run was kept behind another ask while what
    // this end holds of its quest still waited, so a run looking for
    // that only as it was said, and not again as its turn came, would
    // have passed, and gone ahead of it.
    #[tokio::test(start_paused = true)]
    async fn a_run_kept_behind_a_carry_still_follows_what_this_end_holds_of_its_quest() {
        const ESTUARY: &str = "QEST-20261204-ESTUARY";
        let (mut outbox, others) = waiting_on_another_quests_piece(&[]).await;

        assert_eq!(says(&mut outbox, carry(1, ESTUARY)), None);
        outbox.keep(holds(QUEST));
        assert_eq!(says(&mut outbox, run(2, Some(QUEST))), None);
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(carry(1, ESTUARY))),
            "the carry sends nothing of another quest's ahead"
        );
        assert_eq!(
            given(&mut outbox),
            Some(Next::Goes(holds(QUEST))),
            "the run, its turn come, sends what this end holds of its quest"
        );
        assert_eq!(given(&mut outbox), Some(Next::Goes(run(2, Some(QUEST)))));
        assert_eq!(given(&mut outbox), None, "the piece keeps to its pace");
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
    }

    // The same round: no ask was said while a run kept its place, so
    // one that stopped the run could have gone ahead of it, and the
    // other end heard a stop for a run it had not heard of.
    #[tokio::test(start_paused = true)]
    async fn what_is_asked_after_a_run_that_keeps_its_place_follows_it() {
        let (mut outbox, others) = waiting_on_another_quests_piece(&[holds(QUEST)]).await;

        assert_eq!(says(&mut outbox, run(1, Some(QUEST))), None);
        for ask in [Frame::Unrun { ask: 1 }, steer(2)] {
            assert_eq!(
                says(&mut outbox, ask.clone()),
                None,
                "{ask:?} follows the run still waiting"
            );
        }
        let order = [
            holds(QUEST),
            run(1, Some(QUEST)),
            Frame::Unrun { ask: 1 },
            steer(2),
        ];
        for frame in order {
            assert_eq!(given(&mut outbox), Some(Next::Goes(frame)));
        }
        assert_eq!(given(&mut outbox), None, "the piece keeps to its pace");
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
    }

    // The same round: nothing said which way a run goes where all that
    // waits of its quest is what this end asks for of it, or what names
    // every quest. It goes ahead: the other end takes a quest for a
    // machine on hearing what that machine holds of it.
    #[tokio::test(start_paused = true)]
    async fn a_run_waits_on_no_ask_for_its_quests_files_nor_on_what_names_every_quest() {
        let want = Frame::Share(Say::Want {
            quest: QUEST.to_owned(),
            file: "a".to_owned(),
            at: Some(0),
        });
        let after = [want, shares()];
        let (mut outbox, others) = waiting_on_another_quests_piece(&after).await;
        let [want, all] = after.map(Next::Goes);

        let ask = run(1, Some(QUEST));
        assert_eq!(says(&mut outbox, ask.clone()), Some(ask), "it goes at once");
        assert_eq!(given(&mut outbox), None, "and sends nothing ahead");
        tokio::time::advance(Duration::from_secs(5 * 60)).await;
        assert_eq!(given_once_answered(&mut outbox).await, others);
        assert_eq!(given(&mut outbox), Some(want));
        assert_eq!(given(&mut outbox), Some(all));
    }

    #[test]
    fn nothing_comes_while_nothing_waits() {
        let mut outbox = Outbox::new(Some(swift()), OTHER);
        assert_eq!(given(&mut outbox), None);
    }
}
