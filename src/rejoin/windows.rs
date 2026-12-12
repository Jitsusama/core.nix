//! The terminals joined to the hold a join is the program of
//! ([`Windows`]), heard of as that hold's record changes, and what
//! such a join keeps while no terminal is joined: the session it
//! last saw listed in its hold, the watch of the node that learns
//! it, and where the node listed that session after a try dropped.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::Watcher as _;
use tokio::sync::mpsc;

use super::{KEPT_MOST, Moved, Seat, Still, Target, Watched, still, watch_of};
use crate::hold;
use crate::record::Session;
use crate::wire::Event;

/// The terminals joined to the hold a join is the program of, as that
/// hold's record counts them, heard of as the record changes: the
/// hold's folder is watched, and nothing is read on a clock.
pub struct Windows {
    /// The folder the hold's record lies in.
    pub(super) dir: PathBuf,
    /// The hold's id.
    pub(super) id: String,
    /// This process's parent, which the record names as the hold's
    /// holder where this is the hold's own program.
    pub(super) parent: u32,
    /// Whether it is yet judged that the hold is this process's own
    /// ([`Self::counts`]).
    pub(super) judged: bool,
    /// The session this join last saw listed in the hold it joins,
    /// kept across the watches it makes of the node.
    pub(super) seat: Option<Seat>,
    /// The node's being watched for a session listed in the hold,
    /// or a session's being written again, where either is or was
    /// ([`Self::learns`]).
    pub(super) learning: Option<Learning>,
    /// Where the node listed that session instead at the last ask
    /// made after a try dropped, if it did ([`Self::notes`]).
    pub(super) elsewhere: Option<Elsewhere>,
    /// How many such asks in a row the node answered with no session
    /// running in the hold joined.
    pub(super) gone: u32,
    /// The move this join last said it does not follow, said once.
    pub(super) refused: Option<Moved>,
    /// Whether the try that ended last dropped, until the ask made
    /// after it is noted.
    pub(super) dropped: bool,
    /// Told each time anything of the hold's own changes in `dir`.
    pub(super) changed: mpsc::UnboundedReceiver<()>,
    /// The watch, which lasts as long as this is kept.
    pub(super) _watching: notify::RecommendedWatcher,
}

/// Where this machine's node listed the session a join's try
/// dropped from, at the ask made after the drop.
pub(super) struct Elsewhere {
    /// The session's id, which its carries are asked for by.
    pub(super) id: String,
    /// Where it is listed.
    pub(super) moved: Moved,
    /// The account the system says what answered runs as.
    pub(super) by: Option<u32>,
}

/// How many asks in a row, each after a try that dropped, the node
/// answers with no session running in the hold joined before a
/// session it lists on another machine with no carry on record is
/// followed there: two, so one listing read between a session's
/// going and its coming back moves no window.
pub(super) const GONE_AT: u32 = 2;

/// How long a join waits for the record of the hold it is named to
/// be written: a holder writes it once its first program has
/// started, so a join that is that program may read before it is
/// there, as one a holder starts again never does.
pub(super) const RECORDED_WITHIN: Duration = Duration::from_secs(2);

/// How long a session this machine's node lists no more has to be
/// listed again before a join that waits for a window takes it to
/// have ended, where no carry is said to take it elsewhere: ten
/// minutes. A node lists a session no more once it has ended, while
/// its machine's node is replaced under it, and while a carry takes
/// it to another machine, whose node lists it only once its trees
/// have arrived and it has been taken up there, minutes on. An idle
/// join kept ten minutes after a session truly ended costs nothing
/// its person feels; a hold ended under a session that still runs is
/// the one way left to it gone, which they do.
pub const LEFT_AFTER: Duration = Duration::from_secs(600);

/// The part of that wait a session must stand listed on another
/// machine, and none in its hold, before a join that waits follows
/// it there: a three-hundredth, two seconds of the ten minutes. A
/// node says each session's change by itself, so one that lists a
/// session elsewhere may come a moment before one that lists it in
/// its hold again, as where a carry started its arrival and failed
/// after; whatever is said inside that time is read first. It runs
/// from when the session was first listed so: a later change of it
/// there that leaves its title and the words that join it as they
/// were begins nothing again.
pub(super) const FOLLOWED_AFTER_PART: u32 = 300;

/// How long what a join started has to end, once hung up, before the
/// process it started is killed.
pub(super) const HUNG_UP_WITHIN: Duration = Duration::from_secs(2);

/// What a join ends with once its own terminal has hung up, while
/// it waits for a window, while the words it ran run, or before it
/// tries again: as a shell says of a process a hang-up ended.
pub(super) const HUNG_UP: i32 = 129;

impl Windows {
    /// Those of the hold this process was named: the one its holder
    /// named it ([`hold::HELD_SAID`]), in the folder of the mark it
    /// named ([`hold::PARKED_SAID`]), its folder watched from here
    /// on. None for a process named no hold, or where that folder
    /// can't be watched: it joins as it did before. Whether the hold
    /// is this process's own is judged as it first waits
    /// ([`Self::counts`]).
    #[must_use]
    pub fn of_own_hold() -> Option<Self> {
        let said = |name: &str| std::env::var_os(name).filter(|said| !said.is_empty());
        let id = said(hold::HELD_SAID)?.into_string().ok()?;
        let dir = PathBuf::from(said(hold::PARKED_SAID)?).parent()?.to_owned();
        let parent = rustix::process::getppid()?.as_raw_nonzero().get();
        let (tell, changed) = mpsc::unbounded_channel();
        let own = format!("{id}.");
        let mut watching = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
            // What can't be read as an event may be one of its own.
            let its = event.map_or(true, |event| {
                event.need_rescan() || event.paths.iter().any(|path| named_as(path, &own))
            });
            if its {
                let _ = tell.send(());
            }
        })
        .ok()?;
        watching
            .watch(&dir, notify::RecursiveMode::NonRecursive)
            .ok()?;
        Some(Self {
            dir,
            id,
            parent: u32::try_from(parent).ok()?,
            judged: false,
            seat: None,
            learning: None,
            elsewhere: None,
            gone: 0,
            refused: None,
            dropped: false,
            changed,
            _watching: watching,
        })
    }

    /// Notes what the node answered, as `by`, an ask of its
    /// sessions: `sessions`, all it lists, the hold joined being
    /// `target` on `on`. Where one runs in that hold nothing is
    /// kept, whatever the ask came after. Otherwise only the ask
    /// made after a try dropped counts, and the others, made while a
    /// window stays after its words ended otherwise, say nothing of
    /// a way gone: it is counted, and where the session last seen
    /// there is listed on another machine, that is kept for the try
    /// that follows ([`Over::follows_from_a_drop`](super::Over::follows_from_a_drop)).
    pub(super) fn notes(
        &mut self,
        sessions: &[Session],
        on: &str,
        target: &Target,
        by: Option<u32>,
    ) {
        let dropped = std::mem::take(&mut self.dropped);
        if matches!(still(sessions, on, target), Still::Runs(_)) {
            (self.gone, self.elsewhere, self.refused) = (0, None, None);
            return;
        }
        if !dropped {
            return;
        }
        self.gone = self.gone.saturating_add(1);
        let seat = self.seat.clone().or_else(|| self.kept(on, target));
        self.elsewhere = seat.and_then(|seat| {
            let moved = seat.moved(sessions, on)?;
            let id = seat.id;
            Some(Elsewhere { id, moved, by })
        });
    }

    /// The session kept beside this hold as the one last seen in the
    /// hold `target` names on `on` ([`hold::named::seat`]), going by
    /// that hold's id until the node lists it with a title. None
    /// where none is kept; where what is kept is not three words and
    /// a new line; or where it was seen on another machine or in
    /// another hold, as one kept before this hold was pointed where
    /// it joins now, which says nothing of the hold joined since.
    pub(super) fn kept(&self, on: &str, target: &Target) -> Option<Seat> {
        let said = hold::read_small(&hold::named::seat(&self.dir, &self.id))?;
        let mut words = said.strip_suffix('\n')?.split(' ');
        let (id, machine, held) = (words.next()?, words.next()?, words.next()?);
        let whole = words.next().is_none() && one_word(id);
        let here = machine == on && held == target.id();
        (whole && here).then(|| Seat::of(id, target.id().to_owned()))
    }

    /// Has the session of the hold `target` on `on` kept beside
    /// this hold, by a task nothing waits for, where none is kept,
    /// or another than the one known here, and no such task still
    /// stands for it. Where none is known and none kept, the node at
    /// `node` is watched until it lists one there: a join
    /// that starts with a terminal already joined never waited, so
    /// it watched nothing and saw no session there. The session the
    /// node comes to list is kept beside this hold ([`keeps`]) and
    /// the watch let go ([`listed_in`]): one not listed yet as the
    /// try begins is so learnt as it is, on no clock and by no
    /// second ask. A watch that ended with none listed, the node or
    /// the watch gone, as at each time the node is replaced, is made
    /// again after `again` and a part of it more that this process's
    /// number sets ([`spread`]), so the joins a node's going ends the
    /// watches of come back over that long and not at once, each no
    /// oftener than once in `again` while the node stays away. A node
    /// that serves no watch is asked no more before the join's next
    /// try. A session whose seat can't be written, one so listed,
    /// one this join saw as it waited for a window or one the watch
    /// of its try before heard ([`Over::runs_watched`](super::Over::runs_watched)), is written
    /// again after the same wait, and so on until it is kept or the task
    /// is let go, of the id in hand: the node, which answered
    /// already, is asked nothing for it. A task still to write
    /// another session than the one known here is let go first,
    /// and one made for the one known: left standing it wrote its
    /// older session once the seat could be written, and nothing
    /// wrote the newer before a try after that (our council
    /// 000153). Nothing is said of any of it: a join's only voice
    /// is its person's window. What the node never says takes
    /// nothing away that is kept.
    pub(super) fn learns(&mut self, node: &Path, on: &str, target: &Target, again: Duration) {
        // One known here with none kept, or another than is kept,
        // was seen as its seat could not be written, or is of words
        // that are never kept.
        let known = self.seat.as_ref().map(|seat| seat.id.clone());
        let kept = self.kept(on, target).map(|seat| seat.id);
        if kept.is_some() && (known.is_none() || known == kept) {
            return;
        }
        let stands = |learning: &Learning| {
            let (of, known) = (learning.of.as_ref(), known.as_ref());
            let other = of.zip(known).is_some_and(|(of, known)| of != known);
            !other && !learning.task.is_finished()
        };
        if self.learning.as_ref().is_some_and(stands) {
            return;
        }
        self.learns_no_more();
        let (node, on, target) = (node.to_owned(), on.to_owned(), target.clone());
        let (dir, id) = (self.dir.clone(), self.id.clone());
        let of = known.clone();
        let task = tokio::spawn(async move {
            let wait = again + spread(again);
            let session = if let Some(session) = known {
                tokio::time::sleep(wait).await;
                session
            } else {
                loop {
                    match listed_in(&node, &on, &target).await {
                        Learnt::Session(session) => break session,
                        Learnt::Unserved => return,
                        Learnt::Went => tokio::time::sleep(wait).await,
                    }
                }
            };
            while keeps(&dir, &id, &session, &on, target.id()).is_err() {
                tokio::time::sleep(wait).await;
            }
        });
        self.learning = Some(Learning { of, task });
    }

    /// Lets go the watch [`Self::learns`] made, or what it made to
    /// write a seat again, where it still stands or is to be made
    /// again: a join that waits for a window watches the node
    /// itself, and keeps what it sees, and a try that begins
    /// knowing another session than the one a task is to write has
    /// one made for that ([`Self::learns`]). The task is
    /// ended where it next waits, and what it keeps it keeps without
    /// waiting, so on the one thread a join runs on it writes
    /// nothing once this has answered.
    pub(super) fn learns_no_more(&mut self) {
        if let Some(learning) = self.learning.take() {
            learning.task.abort();
        }
    }

    /// What is told each session that a watch of this hold's
    /// join comes to see in the hold `target` names on `on`, a
    /// window on the hold ([`watched`](super::listed::watched)): it lets go the task
    /// [`Self::learns`] left standing as this is made, where one
    /// is, then hands the one seen to [`keeps`] to write beside
    /// the hold, once, whatever comes of it. It borrows nothing
    /// of these windows.
    pub(super) fn keeps_seen(&self, on: &str, target: &Target) -> impl FnMut(&Seat) + use<> {
        let (dir, id) = (self.dir.clone(), self.id.clone());
        let (on, held) = (on.to_owned(), target.id().to_owned());
        let older = self.learning.as_ref();
        let older = older.map(|learning| learning.task.abort_handle());
        move |seen: &Seat| {
            if let Some(older) = &older {
                older.abort();
            }
            let _ = keeps(&dir, &id, &seen.id, &on, &held);
        }
    }

    /// Whether the hold is this process's own and counts the
    /// terminals joined to it: its record says this process's parent
    /// is its holder and says a count of its own. Not so of a join a
    /// held program started, which inherits that program's names but
    /// is no child of its holder; of a hold whose holder is from
    /// before the count, whatever marks its joins left beside the
    /// record; or of a record not there within [`RECORDED_WITHIN`],
    /// waited for by the watch set before it was first read, or one
    /// that can't be read: each joins as it did before.
    pub(super) async fn counts(&mut self) -> bool {
        let read = async {
            loop {
                if let Some(held) = recorded(&self.dir, &self.id) {
                    return held;
                }
                if self.changed.recv().await.is_none() {
                    std::future::pending::<()>().await;
                }
            }
        };
        let held = tokio::time::timeout(RECORDED_WITHIN, read).await;
        held.is_ok_and(|held| held.holder == self.parent && held.joined.is_some())
    }

    /// Whether a terminal is joined to the hold. A record that can't
    /// be read says one is, so a join is never held back by what the
    /// record doesn't say.
    pub(super) fn open(&self) -> bool {
        recorded(&self.dir, &self.id).is_none_or(|held| held.joined != Some(0))
    }

    /// Waits until [`Self::open`] answers `open`, reading the record
    /// again at each change of it, and for good once the watch ends.
    pub(super) async fn turns(&mut self, open: bool) {
        while self.open() != open {
            if self.changed.recv().await.is_none() {
                std::future::pending::<()>().await;
            }
        }
    }
}

/// A task [`Windows::learns`] made, which nothing waits for.
pub(super) struct Learning {
    /// The session whose seat it is to write again, none where it
    /// watches the node for one.
    of: Option<String>,
    /// The task itself.
    pub(super) task: tokio::task::JoinHandle<()>,
}

/// What a watch made to learn a hold's session came to.
pub(super) enum Learnt {
    /// The id of a session the node lists in the hold.
    Session(String),
    /// The node, or the watch, went with none listed there.
    Went,
    /// The node answered the ask otherwise than by watching.
    Unserved,
}

/// The part of `again` more that this process waits before it
/// watches a node again that went: as many thirtieths of it as are
/// left of this process's number, mixed, divided by thirty, so none
/// to twenty-nine seconds of a thirty-second wait. The number is
/// mixed first, each bit of it stirred into the rest: joins opened
/// in one go have numbers a like stride apart, and a stride that
/// shares a factor with thirty put the plain remainders on a few
/// of the thirty instants, the same ones each time (our council
/// 000124). Mixed, they fall as chance would have them, whatever
/// the stride: some still share an instant, as any drawn do.
pub(super) fn spread(again: Duration) -> Duration {
    // The last step of MurmurHash3, for 32 bits.
    let mut mixed = std::process::id();
    mixed ^= mixed >> 16;
    mixed = mixed.wrapping_mul(0x85eb_ca6b);
    mixed ^= mixed >> 13;
    mixed = mixed.wrapping_mul(0xc2b2_ae35);
    mixed ^= mixed >> 16;
    again * (mixed % 30) / 30
}

/// The session the node at `node` lists in the hold `target` on
/// `on`, once it lists one there that hasn't ended: the last of
/// those it lists as the watch begins, as a watch keeps the last, or
/// else the first it says after. The node says each change as it
/// comes, so this costs it no ask while it waits, and the watch is
/// let go as this answers. Or how the watch ended with none listed.
pub(super) async fn listed_in(node: &Path, on: &str, target: &Target) -> Learnt {
    // The half written to is kept: letting it go would end the watch.
    // Which account its far end runs as is not judged here: what is
    // learnt names a session beside this hold and runs nothing, and a
    // move of it is followed only by its own account's word
    // ([`Over::follows`]).
    let (mut lines, _asks, _by) = match watch_of(node).await {
        Ok(watch) => watch,
        Err(Watched::Unserved) => return Learnt::Unserved,
        Err(Watched::Went | Watched::Left(_) | Watched::Moved(..)) => return Learnt::Went,
    };
    let runs = |session: &Session| {
        let one = std::slice::from_ref(session);
        matches!(still(one, on, target), Still::Runs(_))
    };
    while let Ok(Some(line)) = lines.next_line().await {
        // An event this build can't read is of nothing it waits for.
        let Ok(event) = serde_json::from_str::<Event>(&line) else {
            continue;
        };
        let seen = match event {
            Event::SessionsChanged { sessions } => sessions
                .iter()
                .rev()
                .find(|session| runs(session))
                .map(|session| session.id.clone()),
            Event::SessionChanged { session } => runs(&session).then(|| session.id.clone()),
            Event::SessionForgotten { .. }
            | Event::MessagesChanged { .. }
            | Event::Message { .. } => None,
        };
        if let Some(session) = seen {
            return Learnt::Session(session);
        }
    }
    Learnt::Went
}

impl Drop for Windows {
    /// A watch made to learn the hold's session ends with these.
    fn drop(&mut self) {
        self.learns_no_more();
    }
}

/// Whether `word` is one word: something, with no space in it.
pub(super) fn one_word(word: &str) -> bool {
    !word.is_empty() && !word.contains(|part: char| part.is_whitespace())
}

/// Keeps `seat`, a session's id, beside the hold `id` in `dir` as the
/// session last seen in the hold `held` on `on`, which its program
/// joins ([`hold::named::seat`]): three words and a new line, written
/// whole under another name first, so a join never reads half of
/// it. Where one of them is no one word, or where they are more
/// than is read of the file, nothing is kept and nothing is there
/// to keep; where it can't be written, nothing is kept and the
/// fault is answered. The join started next then knows no session
/// until it sees one.
pub(super) fn keeps(dir: &Path, id: &str, seat: &str, on: &str, held: &str) -> io::Result<()> {
    let said = format!("{seat} {on} {held}\n");
    if ![seat, on, held].into_iter().all(one_word) || said.len() > KEPT_MOST {
        return Ok(());
    }
    let writing = dir.join(format!(".{id}.seat"));
    let written = std::fs::write(&writing, said)
        .and_then(|()| std::fs::rename(&writing, hold::named::seat(dir, id)));
    if written.is_err() {
        let _ = std::fs::remove_file(&writing);
    }
    written
}

/// Whether the file at `path` is named as one of the hold whose files
/// all open with `own`, its id and a dot.
pub(super) fn named_as(path: &Path, own: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(own))
}

/// What the record of the hold `id` in `dir` itself says, none where
/// it isn't there or can't be read. Its own words and no more: what
/// lists the holds fills a count the record doesn't say from the
/// marks its joins left, which is no word of its holder's.
pub(super) fn recorded(dir: &Path, id: &str) -> Option<hold::Held> {
    hold::recorded(&dir.join(format!("{id}.json")))
}

/// What a join waiting for a window says as it starts to wait. No
/// window is there to read it, so it is for whoever reads what the
/// hold showed.
pub(super) fn waits_line(on: &str) -> String {
    format!("No window is open here, so this isn't joined on {on} until one is.")
}

/// What a join that waited says to the window that opened, which
/// shows nothing else until the join on the other machine draws.
pub(super) fn joins_line(on: &str) -> String {
    format!("Joining it on {on}.")
}
