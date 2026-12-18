//! The copies' own life, and what is owed hourly: what a folder held
//! before it was closed is taken as it stood, once; a copy outlasts
//! its folder's turning to the account's alone; and each goes when its
//! message is a week old.

use std::io;
use std::sync::PoisonError;
use std::time::Instant;

use serde_json::{Value, json};

use super::{AHEAD, ASKED_EVERY, EXPIRES_EVERY, LAID_MOST, SAID_EVERY, STAGED, STAGED_KEPT, due};
use crate::store::Change;
use crate::store::folder::{Folder, Kind};
use crate::store::folders::{Folders, day_of, is_day, now, sent_at, write_whole};
use crate::store::tidy::{KEPT, stamped};

/// How long after a first opening began one not marked done is taken
/// as cut short: far longer than any takes, so one still under way in
/// another process is never said to be.
const CUT_AFTER: i64 = 10 * 60 * 1000;

/// The file, among the claims, that says what other accounts laid in
/// `messages/` before their files there were judged was taken as it
/// stood, at an opening not at the strictest
/// ([`Folders::others_first`]).
const JUDGED: &str = "messages.first-judged";

impl Folders {
    /// Takes `messages/` as found `closed` or not, as it is opened.
    /// One first found closed is said, since a file a session writes
    /// there itself may read as none from then on. One found this
    /// account's alone is read as it stands but for a message a copy
    /// is kept of still ([`Self::lingering`]): the copies are left to
    /// go by their week, since one process's finding of one opening
    /// says too little to let go this account's only word of what it
    /// put.
    pub(in crate::store::folders) fn turned(&self, closed: bool) {
        let mut laid = self.laid();
        if laid.closed.replace(closed) == Some(closed) {
            return;
        }
        laid.lingers = None;
        drop(laid);
        if closed {
            // What an end from before writes, until none answers here.
            let loose = if self.strict() {
                "as another account's is"
            } else {
                "as its own for now"
            };
            said!(
                "other accounts may write in the messages' folder, so a message there \
                 is read from this node's own copy of it, and a file with no copy is \
                 judged once, one this account's group may write {loose}: on a machine \
                 of one account, take the group's leave to \
                 write from it, from each day's folder in it and from the mesh's own \
                 folder, having cleared what other accounts laid there, which is read \
                 as it stands from then on"
            );
        }
    }

    /// Whether `messages/` was this account's alone when last opened
    /// and no copy kept while it was closed stands, as last looked
    /// for ([`Self::lingering`]): a message is then a file at the
    /// top or in its day's folder and nothing else, so a listing of
    /// those names each one there is. Not where the folder was never
    /// opened, or no ask has looked for such a copy since it turned.
    pub(in crate::store::folders) fn alone_and_uncopied(&self) -> bool {
        let laid = self.laid();
        laid.closed == Some(false) && laid.lingers == Some(false)
    }

    /// What the copy kept of the message whose file is `file` holds,
    /// where `messages/` is this account's alone now and copies kept
    /// while it was closed still stand: a file another account laid
    /// over a message then is not read as that message once the folder
    /// is closed to it. Whether any stand is looked for once, and
    /// again as the folder turns or the copies are let go, which is
    /// asked here while any stand ([`Self::hourly`]).
    pub(in crate::store::folders) fn lingering(&self, file: &str) -> Option<Value> {
        if self.laid().lingers == Some(false) {
            return None;
        }
        self.hourly();
        // Only a folder that isn't there, or one listed empty, says no
        // copy stands: one that couldn't be read this once says nothing.
        let own = match Folder::open(&self.claims, &["messages-own"]) {
            Ok(own) => own,
            Err(error) => {
                if error.kind() == io::ErrorKind::NotFound {
                    self.laid().lingers = Some(false);
                }
                return None;
            }
        };
        if self.laid().lingers.is_none() {
            let stand = !own.names().ok()?.is_empty();
            self.laid().lingers = Some(stand);
            if !stand {
                return None;
            }
        }
        serde_json::from_slice(&own.read(file).ok()??).ok()
    }

    /// Takes what stands in `closed`, the folder of the mesh's that
    /// holds each `what` (its `kind`), as it stood before it was
    /// closed on a build that takes a file of this account's only
    /// where no other account may write it in place
    /// ([`Folder::vouched`]): the once, at this account's first
    /// opening of it so. A copy is kept of each message standing, at
    /// the top or in its own day's folder, whoever laid it, stamped no
    /// more than [`AHEAD`] ahead: every one was read as it stood until
    /// now, and without this each an end from before wrote for its
    /// group to write, and each a session let go since laid, would be
    /// refused. Only this account's own are taken here: what other
    /// accounts laid goes at an opening of its own
    /// ([`Self::others_first`]). A presence is written again and
    /// again, so each of this account's is made its alone to write
    /// instead. What another account wrote into either before now is
    /// read as it was. It is
    /// marked among the claims before anything is taken and never done
    /// again once the mark stands, however it went: a file found so
    /// later is one another account may have written and named since,
    /// and is judged as any laid is. Only an answering end that lays
    /// the mark does it again ([`Self::taken_again`]).
    pub(in crate::store::folders) fn first_closed(&self, closed: &Folder, kind: &str, what: &str) {
        let mark = format!("{kind}.first-closed");
        let began = match self.begins(&mark, what) {
            Ok(Some(began)) => began,
            Ok(None) => return,
            Err(error) => {
                said!(
                    "couldn't mark the {what} folder as first opened with other \
                     accounts able to write in it, so what stands there from before \
                     is judged as any file laid is until an opening that can, which \
                     takes it as it stands then: {error}"
                );
                return;
            }
        };
        Self::takes(closed, kind, what);
        self.ends(&mark, what, began);
    }

    /// Does that taking again, as the answering end that holds the
    /// laying of the mark does, whether or not one is marked
    /// ([`Folders::keeps_copies`]): no mark stands, so what the
    /// account wrote since any taking was read as its own all along.
    /// The marker is written over and never taken away, so what it
    /// says of other accounts' files stands throughout
    /// ([`Self::others_first`]). The fault where it can't be marked
    /// begun or done.
    pub(in crate::store::folders) fn taken_again(
        &self,
        closed: &Folder,
        kind: &str,
        what: &str,
    ) -> io::Result<()> {
        let mark = format!("{kind}.first-closed");
        let began = now();
        write_whole(&self.claims, &mark, &json!({ "began": began }))?;
        Self::takes(closed, kind, what);
        let done = json!({ "began": began, "done": now() });
        write_whole(&self.claims, &mark, &done)
    }

    /// Takes away the marker an end before left of a taking of the
    /// folder of `kind`, which is the account's alone now and holds
    /// nothing to take, so its first closed opening takes what
    /// stands then ([`Self::first_closed`]). Of the messages that
    /// marker may be all that says other accounts' files were judged
    /// since ([`Self::others_first`]), so [`JUDGED`] is laid first
    /// where it doesn't stand, and says so still. The log says a
    /// marker went. Nothing where no marker stands; the fault, in
    /// its own words, where one can't be laid or taken away.
    pub(in crate::store::folders) fn untaken(&self, kind: &str, what: &str) -> io::Result<()> {
        let stands = |mark: &str| std::fs::symlink_metadata(self.claims.join(mark)).is_ok();
        let mark = format!("{kind}.first-closed");
        if !stands(&mark) {
            return Ok(());
        }
        let stays = |error: io::Error| {
            let why = format!(
                "the marker an end before left of a taking of the {what} folder \
                 couldn't be taken away: {error}"
            );
            io::Error::new(error.kind(), why)
        };
        if kind == "messages" && !stands(JUDGED) {
            let judged = json!({ "began": now(), "done": now() });
            write_whole(&self.claims, JUDGED, &judged).map_err(stays)?;
        }
        std::fs::remove_file(self.claims.join(mark)).map_err(stays)?;
        said!(
            "the {what} folder is this node's account's alone to write in now, so \
             the marker an end before left of a taking of it is taken away: its \
             first closed opening takes what stands then"
        );
        Ok(())
    }

    /// Marks the folder of `kind`, which an answering end couldn't
    /// open for `why`, as taken with nothing taken, the marker
    /// holding why beside the machine it happened on: no later
    /// opening takes what stands there as it stands, and it is
    /// judged as any file laid is.
    pub(in crate::store::folders) fn taken_unopened(
        &self,
        kind: &str,
        why: &io::Error,
    ) -> io::Result<()> {
        let done = json!({ "began": now(), "done": now(), "unopened": why.to_string() });
        write_whole(&self.claims, &format!("{kind}.first-closed"), &done)
    }

    /// Whether what other accounts laid in the messages is marked as
    /// taken, or as judged since ([`Self::others_first`]).
    pub(in crate::store::folders) fn others_judged(&self) -> bool {
        let stands = |mark: &str| std::fs::symlink_metadata(self.claims.join(mark)).is_ok();
        stands(JUDGED) || stands("messages.first-closed")
    }

    /// Takes what this account wrote in `closed`, as
    /// [`Self::first_closed`] says.
    fn takes(closed: &Folder, kind: &str, what: &str) {
        said!(
            "taking what this node's account wrote in the {what} folder before the \
             stricter close came on here, the once: nothing of this node's is read \
             or written in that folder until it is done"
        );
        if kind == "messages" {
            let (mut kept, mut left, mut unlisted) = (0, 0, 0);
            Self::takes_each(closed, true, &mut kept, &mut left, &mut unlisted);
            Self::says_taken("this node's account", (kept, left, unlisted));
        } else {
            let (taken, left) = closed.tightens().unwrap_or((0, 1));
            if taken + left > 0 {
                said!(
                    "took other accounts' leave to write from {taken} of the files this \
                     node's account wrote in the {what} folder before now, so each is \
                     read as its own still; {left} it couldn't, the folder's listing \
                     among them, which are read as another account's are"
                );
            }
        }
    }

    /// Takes what other accounts laid in the closed `messages` before
    /// this build first judged their files, as it stood, the once: at
    /// the first opening there is, strictest or not. It is apart from
    /// the opening at the strictest ([`Self::first_closed`]), since
    /// on a machine whose answering end is of a build from before
    /// that one never comes, and what a session let go since laid
    /// would be refused there for good. Marked as that opening is,
    /// under [`JUDGED`]: what another account laid after it was
    /// judged as it came, and the opening at the strictest takes
    /// none of it after all. Nothing where it has begun, nor where
    /// the opening at the strictest has: it comes after this one, so
    /// its marker with none of this one's says other accounts' files
    /// were judged since. It answers whether the opening at the
    /// strictest may follow: not where this one couldn't be marked,
    /// so the two wait together for an opening that can mark both.
    pub(in crate::store::folders) fn others_first(&self, closed: &Folder) -> bool {
        if std::fs::symlink_metadata(self.claims.join("messages.first-closed")).is_ok() {
            return true;
        }
        let began = match self.begins(JUDGED, "message") {
            Ok(Some(began)) => began,
            Ok(None) => return true,
            Err(error) => {
                said!(
                    "couldn't mark what other accounts laid in the message folder \
                     as taken, so it is judged as any file laid is, and nothing this \
                     node's account wrote there is taken as it stood either, until \
                     an opening that can mark it, which takes what stands then: {error}"
                );
                return false;
            }
        };
        said!(
            "taking what other accounts laid in the message folder before their \
             files there were judged, the once: nothing of this node's is read or \
             written in that folder until it is done"
        );
        let (mut kept, mut left, mut unlisted) = (0, 0, 0);
        Self::takes_each(closed, false, &mut kept, &mut left, &mut unlisted);
        Self::says_taken("other accounts", (kept, left, unlisted));
        self.ends(JUDGED, "message", began);
        true
    }

    /// Marks, under `mark` among the claims, that a first opening of
    /// the folder that holds each `what` begins, and says when: none
    /// where one is marked already, which is said cut short where it
    /// was ([`Self::cut_short`]); the fault where the marker can't
    /// be written, which says nothing of never. The marker is laid
    /// under its name only where none stands, so of two processes
    /// that open at once one alone begins. It looks before it
    /// writes, so one marked already is found whether or not the
    /// claims can be written; and it is staged in a file made new
    /// under a name of its own, so nothing written since under that
    /// name is the marker.
    fn begins(&self, mark: &str, what: &str) -> io::Result<Option<i64>> {
        let marker = self.claims.join(mark);
        let marked_already = |this: &Self| {
            if let Ok(marked) = std::fs::read(&marker) {
                this.cut_short(mark, what, &marked);
            }
            Ok(None)
        };
        if std::fs::symlink_metadata(&marker).is_ok() {
            return marked_already(self);
        }
        let began = now();
        let bytes = serde_json::to_vec(&json!({ "began": began })).map_err(io::Error::other)?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let staged = format!(".{mark}.{}.{nanos}{STAGED}", std::process::id());
        let staged = self.claims.join(staged);
        let mut made = std::fs::OpenOptions::new();
        let mut file = made.write(true).create_new(true).open(&staged)?;
        let laid = io::Write::write_all(&mut file, &bytes)
            .and_then(|()| std::fs::hard_link(&staged, &marker));
        let _ = std::fs::remove_file(&staged);
        match laid {
            Ok(()) => Ok(Some(began)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => marked_already(self),
            Err(error) => Err(error),
        }
    }

    /// Marks the first opening that `began` under `mark` as done.
    fn ends(&self, mark: &str, what: &str, began: i64) {
        let done = json!({ "began": began, "done": now() });
        if let Err(error) = write_whole(&self.claims, mark, &done) {
            said!(
                "couldn't mark the first opening of the {what} folder as done, so a \
                 later start will say it was cut short, though it wasn't: {error}"
            );
        }
    }

    /// Says how many messages a first opening kept a copy of, of
    /// those `whose` laid, how many it couldn't and how many folders
    /// it couldn't list, where any.
    fn says_taken(whose: &str, (kept, left, unlisted): (usize, usize, usize)) {
        if kept + left + unlisted > 0 {
            said!(
                "kept a copy of {kept} of the messages {whose} laid in the messages' \
                 folder before now, so each is read as it stood; {left} it couldn't \
                 read or keep, one that holds more than a message may among them, \
                 and {unlisted} folders it couldn't list, which are judged as any \
                 file laid is"
            );
        }
    }

    /// Says, the once, that the first opening `marked` under `mark`
    /// was cut short, where it says when it began, over [`CUT_AFTER`]
    /// ago, and neither that it was done nor that this was said: the
    /// process that began it is gone by then, and what it hadn't
    /// reached was judged as any file laid is since, with no line to
    /// say why so much was refused. Nothing is taken now: a file
    /// found so later may be another account's work since. A marker
    /// that says nothing of when is one of a build that marked only
    /// the start, and is left as it is.
    fn cut_short(&self, mark: &str, what: &str, marked: &[u8]) {
        let marked: Value = serde_json::from_slice(marked).unwrap_or_default();
        let said = |word: &str| marked.get(word).is_some();
        let Some(began) = marked.get("began").and_then(Value::as_i64) else {
            return;
        };
        if said("done") || said("cut") || now().saturating_sub(began) < CUT_AFTER {
            return;
        }
        said!(
            "the first opening of the {what} folder with other accounts able to \
             write in it was cut short before it was done, so each file it hadn't \
             reached is judged as any file laid is, and one refused so is \
             sent again by whoever wrote it or is lost: it isn't tried again"
        );
        let _ = write_whole(&self.claims, mark, &json!({ "began": began, "cut": now() }));
    }

    /// Keeps a copy of each message standing in the closed `messages`,
    /// at the top or in the folder of the day its id says, stamped no
    /// more than [`AHEAD`] ahead: this account's where `ours` and
    /// every other account's where not. It counts on how many it
    /// kept, how many it couldn't read or keep and how many folders
    /// it couldn't list.
    fn takes_each(
        messages: &Folder,
        ours: bool,
        kept: &mut usize,
        left: &mut usize,
        unlisted: &mut usize,
    ) {
        let ahead = now().saturating_add(AHEAD);
        let sent = |name: &str| name.strip_suffix(".json").and_then(sent_at);
        let timely = |name: &str| sent(name).is_some_and(|at| at <= ahead);
        let days = messages.names().map(|names| {
            let days = names.into_iter();
            let days = days.filter(|(day, kind)| *kind == Kind::Folder && is_day(day));
            days.map(|(day, _)| day).collect::<Vec<_>>()
        });
        *unlisted += usize::from(days.is_err());
        let mut counts = |counted: io::Result<(usize, usize)>| match counted {
            Ok((more, less)) => {
                *kept += more;
                *left += less;
            }
            Err(_) => *unlisted += 1,
        };
        let most = u64::try_from(LAID_MOST).unwrap_or(u64::MAX);
        counts(messages.takes(ours, most, timely));
        for day in days.unwrap_or_default() {
            let its_day =
                |name: &str| timely(name) && sent(name).and_then(day_of).as_ref() == Some(&day);
            counts(
                messages
                    .folder_closed(&day)
                    .and_then(|day| day.takes(ours, most, its_day)),
            );
        }
    }

    /// Says, at most hourly, that the refused message `id`, whose file
    /// in `folder` is `file`, is a file of this account's own that
    /// another account may write in place: what an end of a build
    /// from before writes, so what mends it is that end's and not a
    /// session's, which the words of the refusal alone don't tell apart.
    pub(super) fn says_loose(&self, folder: &Folder, id: &str, file: &str) {
        let loose = self.strict() && folder.loose(file);
        if loose && due(&mut self.laid().loose, SAID_EVERY) {
            said!(
                "the message {id}, left unread, is a file of this node's account's own \
                 that its group or any account may write in place, as an end of a build \
                 from before writes one: where no seat laid it, start that end again on \
                 this build, said at most hourly"
            );
        }
    }

    /// Tells those watching of each message left for the next ask
    /// again, at most once a minute: a node reads a message as it is
    /// told of it and not again, so one left while a fault lasted
    /// would wait out its week unread. Asked as any folder of the
    /// mesh's is opened.
    pub(in crate::store::folders) fn asks_again(&self) {
        let left = {
            let mut laid = self.laid();
            if laid.left.is_empty() || !due(&mut laid.asked, ASKED_EVERY) {
                return;
            }
            std::mem::take(&mut laid.left)
        };
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        for id in left {
            told.retain(|told| told.send(Change::Message(id.clone())).is_ok());
        }
    }

    /// Does what is owed at most hourly, asked as a message is listed,
    /// put or taken: says each cause of refusals that refused more
    /// since it was last said, with how many and the latest, so a
    /// burst within the hour is told though nothing like it is refused
    /// again; and lets go of the copies a week old
    /// ([`Self::expire_copies`]), since only a node that serves
    /// workers tidies.
    pub(super) fn hourly(&self) {
        let (owed, expires) = {
            let mut laid = self.laid();
            let pending = laid.told.iter_mut().filter(|told| told.since > 0);
            let owed: Vec<(u32, (String, &'static str))> = pending
                .filter(|told| told.last.is_some_and(|last| last.elapsed() >= SAID_EVERY))
                .map(|told| {
                    told.last = Some(Instant::now());
                    (std::mem::take(&mut told.since), told.latest.clone())
                })
                .collect();
            (owed, due(&mut laid.expired, EXPIRES_EVERY))
        };
        for (many, (id, words)) in owed {
            said!("left {many} messages unread since this was last said, the latest {id}: {words}");
        }
        if expires {
            self.expire_copies(now());
        }
    }

    /// Takes the hour as passed since each thing owed hourly was last
    /// done, for a test that can't wait one out.
    #[cfg(test)]
    pub(in crate::store) fn hour_passes(&self) {
        let mut laid = self.laid();
        let back = |last: &mut Option<Instant>| {
            *last = last.and_then(|last| last.checked_sub(EXPIRES_EVERY));
        };
        back(&mut laid.expired);
        back(&mut laid.unkept);
        back(&mut laid.unjudged);
        back(&mut laid.asked);
        back(&mut laid.loose);
        let mut off = (self.strict.off.lock()).unwrap_or_else(PoisonError::into_inner);
        back(&mut off);
        laid.told.iter_mut().for_each(|told| back(&mut told.last));
    }

    /// Lets go of each copy kept of a message stamped over [`KEPT`]
    /// before `now`, as the mesh lets the message go, whether its file
    /// went with it or was taken away before; of each kept under a
    /// name no tidy reads the stamp of, as a far end may name a
    /// message, once it was written that long ago; and of each write
    /// staged there over [`STAGED_KEPT`] ago, which only a writer that
    /// died leaves. A copy goes by a name a tidy would let its file go
    /// by ([`stamped`]), never before its file can. And none goes unless
    /// some copy is stamped within the week before `now`: with none,
    /// nothing was put since or `now` is ahead, as a tidy holds
    /// itself. One that can't be let go is left for the next time, and
    /// the first is said. Each that goes is told to the names kept of
    /// the copies, which this opening of their folder tells nothing.
    pub(in crate::store::folders) fn expire_copies(&self, now: i64) {
        let Ok(own) = Folder::open(&self.claims, &["messages-own"]) else {
            return;
        };
        let week = now - KEPT;
        let Ok(names) = own.names() else {
            return;
        };
        if names.is_empty() {
            self.laid().lingers = Some(false);
        }
        let sent = |name: &str| stamped(name).map(|(_, at)| at);
        let written = |name: &str, kept: i64| {
            let stamp = own.stamp(name).ok().flatten();
            stamp.is_some_and(|stamp| stamp.modified_millis() < now - kept)
        };
        // A clock far ahead makes every copy old: none goes unless a
        // message stamped within the week is kept too, or stands in a
        // folder of the account's alone, where no copy is kept of it.
        let recent = |names: &[(String, Kind)]| {
            (names.iter()).any(|(name, _)| sent(name).is_some_and(|at| at >= week))
        };
        let stands = || {
            let alone = self.laid().closed == Some(false);
            let messages = alone.then(|| self.folder("messages").ok()).flatten();
            messages.is_some_and(|messages| recent(&messages.names().unwrap_or_default()))
        };
        if !(recent(&names) || stands()) {
            return;
        }
        let old = |name: &str| match sent(name) {
            Some(at) => at < week,
            None if name.ends_with(STAGED) => written(name, STAGED_KEPT),
            None => written(name, KEPT),
        };
        let mut kept: Option<(usize, String)> = None;
        for (name, kind) in names {
            if kind == Kind::File
                && old(&name)
                && let Err(error) =
                    (own.remove(&name)).inspect(|()| self.listing.copies().tells(&name, || false))
            {
                let first = kept.get_or_insert_with(|| (0, format!("{name}: {error}")));
                first.0 += 1;
            }
        }
        if let Some((many, first)) = kept {
            said!("couldn't let go {many} copies kept of messages over a week old, first {first}");
        }
    }
}
