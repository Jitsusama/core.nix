//! How many sessions this machine carried off that no settling says
//! whole elsewhere, as its node says it in its machine's record.
//!
//! A machine whose sessions were all carried off may be stopped only
//! where nothing any of them needs is only on it. The machine's own
//! node is the one that can say: it ordered each carry, it sees
//! where each session runs, and it keeps what `pi-carry` said of
//! each carry, whole or not, as it settled it
//! ([`crate::carry::settle::Settler::unwhole`]). So it counts the
//! carries from here whose session left and that no settling says
//! whole, and says the count in its record, for whichever node
//! would stop the machine to read there. It stops and holds
//! nothing itself.
//!
//! A session left where it is seen running on the machine its carry
//! named, or where it wrote its done file here since the carry was
//! ordered and is seen neither here nor refusing. One still here,
//! one that refused and one seen back here left nothing behind that
//! isn't in use.
//!
//! A carry counted once is written down
//! ([`crate::carry::settle::asks::left_unwhole`]) and stays counted
//! however old it grows, though the node reads its carries only as
//! far back as settling looks: it leaves the count where a settling
//! of it says whole or a newer carry of its session is kept. Past
//! the carries that file keeps, one is counted only while the node
//! still reads it.
//!
//! A carry written down whose session came back is marked there
//! and isn't counted, though the session ends here after, until
//! the session is seen running on another machine. What says it
//! came back is this machine's own book of the sessions on it,
//! never what another machine's node told of where one runs; and
//! of a carry whose own line the node still reads, the judging any
//! carry is held back by ([`kept::standing`]), so one whose session
//! runs here and wrote no done file since is counted on.
//!
//! The count holds no clock. Which carries wait to be counted and
//! which were written down is read from the node's carries and its
//! two files of what settling said, and held until one of those
//! files moves ([`Read`]); where each of those carries' sessions
//! runs, and what each left in its handover, is read at every
//! count. So a count is made anew whenever what it is made from
//! moved, and one that can't be made is none and is tried again at
//! the next. A node that settles no carries says none, and so does
//! one that can't read its carries or those files: neither is a
//! count of none.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use super::Slot;
use crate::carry::kept::{self, Kept, State};
use crate::carry::settle::asks::left_unwhole::{LeftUnwhole, Sighted};
use crate::carry::settle::{self, Settler};
use crate::node::Shared;
use crate::store::Store;

/// One file as a count read it, to tell at the next count whether
/// it moved since.
///
/// The node's writers add to these files at their end, or make one
/// aside and move it into place. A longer file shows the first. For
/// the second the file read is held open: while it is, no file made
/// after it bears its number, so the file at the path now is the
/// one read only where it bears that number, whatever the clock
/// said as each was written. When it was written is compared too,
/// which is all that shows a file written over in place to its own
/// length, as no writer of the node's does.
#[derive(Debug)]
struct Read {
    /// Where it lies.
    path: PathBuf,
    /// The file as it was opened, with its length and when it was
    /// written, in seconds and the nanoseconds past them; none
    /// where there was no file.
    stood: Option<(File, u64, (i64, i64))>,
}

impl Read {
    /// `path` as it stands now, taken before it is read, so a write
    /// made as it is read shows at the next count.
    ///
    /// # Errors
    ///
    /// When a file is there but can't be opened or looked at.
    fn of(path: &Path) -> io::Result<Self> {
        let stood = match File::open(path) {
            Ok(file) => {
                let held = file.metadata()?;
                Some((file, held.len(), (held.mtime(), held.mtime_nsec())))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let path = path.to_owned();
        Ok(Self { path, stood })
    }

    /// Whether the file at its path is the one read, unmoved. One
    /// that can't be looked at has moved.
    fn stands(&self) -> bool {
        match (&self.stood, fs::metadata(&self.path)) {
            (None, Err(error)) => error.kind() == io::ErrorKind::NotFound,
            (Some((file, len, written)), Ok(now)) => file.metadata().is_ok_and(|held| {
                (held.dev(), held.ino()) == (now.dev(), now.ino())
                    && *len == now.len()
                    && *written == (now.mtime(), now.mtime_nsec())
            }),
            (None, Ok(_)) | (Some(_), Err(_)) => false,
        }
    }
}

/// What a node holds of its count between one count and the next.
#[derive(Debug, Default, Clone)]
pub(super) struct Counted(Arc<Mutex<Held>>);

/// What a [`Counted`] holds.
#[derive(Debug, Default)]
struct Held {
    /// The files the carries below were read from, as each stood
    /// then; none where no reading of them stands.
    read: Option<Vec<Read>>,
    /// The carries from here, each the newest of its session, that
    /// no settling says whole and that aren't written down.
    waiting: Vec<Kept>,
    /// The carries written down as left unwhole, read as the node
    /// first counts.
    left: Option<LeftUnwhole>,
    /// Each carry written down whose own line the node read with
    /// those waiting, by its id.
    lines: HashMap<String, Kept>,
    /// How many times the files were read, for the tests that hold
    /// a count to its files.
    #[cfg(test)]
    reads: usize,
}

impl Slot {
    /// What this node holds of its count, to count with the slot let
    /// go, which the node's measure and its look take too.
    fn counted(&self) -> Counted {
        let laid = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        laid.unwhole.clone()
    }
}

/// Whether a carry that stands as `standing` is of a session that
/// left this machine, which `wrote` its done file here since the
/// carry was ordered or didn't.
fn left(standing: &State, wrote: bool) -> bool {
    match standing {
        State::Arrived => true,
        State::Carrying | State::Failed(_) | State::Stuck(_) => wrote,
        State::Ordered | State::Refused(_) | State::Back => false,
    }
}

impl<S: Store> Shared<S> {
    /// How many sessions this machine carried that left it and that
    /// no settling says whole elsewhere: none where this node
    /// settles no carries, or where its carries or what settling
    /// them said can't be read. A carry it finds left that isn't
    /// written down is written down as it is counted.
    pub(in crate::node) fn counts_carried_unwhole(&self) -> Option<u32> {
        let settler = self.settles.as_ref()?;
        let counted = self.stops_starts.counted();
        let mut held = counted.0.lock().unwrap_or_else(PoisonError::into_inner);
        let held = &mut *held;
        let written = held.left.get_or_insert_with(|| settler.left_unwhole());
        if !(held.read.as_ref()).is_some_and(|read| read.iter().all(Read::stands)) {
            held.read = None;
            let [settled, said] = settler.counted_from();
            let read = [&self.carries, &settled, &said].map(|file| Read::of(file));
            let read: Vec<Read> = read.into_iter().collect::<io::Result<_>>().ok()?;
            (held.waiting, held.lines) = self.reads_unwhole(settler, written)?;
            held.read = Some(read);
            #[cfg(test)]
            {
                held.reads += 1;
            }
        }
        let sessions = held.waiting.iter().map(|carry| carry.said("session"));
        let runs_on = self.where_run(sessions.chain(written.sessions()));
        let now = jiff::Timestamp::now();
        let mut beside = 0_usize;
        let lines = &mut held.lines;
        held.waiting.retain(|carry| {
            let mut seen = self.handed(carry);
            seen.runs_on = runs_on.get(carry.said("session")).cloned();
            if !left(&kept::standing(carry, &seen), seen.left) {
                return true;
            }
            // One the file doesn't take is counted while it waits.
            let kept = written.add(carry, now);
            if kept {
                lines.insert(carry.id.clone(), carry.clone());
            }
            beside += usize::from(!kept);
            !kept
        });
        if written.sessions().next().is_some() {
            let here = self.stand_here();
            let seen = |carry: &str, session: &str| {
                self.sighted(lines.get(carry), session, (&here, &runs_on))
            };
            written.sight(seen, now);
        }
        u32::try_from(written.counted() + beside).ok()
    }

    /// Where a count sees `session`, whose carry written down is
    /// `carry` where the node still reads its line. It is back
    /// where this machine's own book holds it standing, `here`,
    /// and, of a carry still read, where that carry stands back as
    /// any is judged; away where `runs_on` says it runs on another
    /// machine; and nowhere else.
    fn sighted(
        &self,
        carry: Option<&Kept>,
        session: &str,
        (here, runs_on): (&HashSet<String>, &HashMap<String, String>),
    ) -> Sighted {
        if here.contains(session) {
            let back = carry.is_none_or(|carry| {
                let mut seen = self.handed(carry);
                seen.runs_on = Some(self.machine.clone());
                matches!(kept::standing(carry, &seen), State::Back)
            });
            return if back {
                Sighted::Back
            } else {
                Sighted::Nowhere
            };
        }
        match runs_on.get(session) {
            Some(on) if *on != self.machine => Sighted::Away,
            _ => Sighted::Nowhere,
        }
    }

    /// The carries from here that wait to be counted, read anew: the
    /// newest of each session the node ordered as far back as
    /// settling looks, where no settling says it whole and it isn't
    /// among `written`; and with them each that is among `written`,
    /// by its id. None where the carries or what settling said
    /// can't be read. `written` lets go of each carry a settling says
    /// whole and of each whose session has a newer carry kept.
    fn reads_unwhole(
        &self,
        settler: &Settler,
        written: &mut LeftUnwhole,
    ) -> Option<(Vec<Kept>, HashMap<String, Kept>)> {
        let carries = settle::newest_each(self.carries_looked_at_read().ok()?);
        let (said, _) = settler.said_whole().ok()?;
        written.leave(|id, session| {
            let newer = |carry: &Kept| carry.said("session") == session && carry.id != id;
            said.get(id).is_some_and(|line| line["whole"] == true) || carries.iter().any(newer)
        });
        let from_here = |carry: &Kept| carry.said("from") == self.machine;
        let (lines, waits): (Vec<Kept>, Vec<Kept>) =
            (carries.into_iter().filter(from_here)).partition(|carry| written.holds(&carry.id));
        let lines = lines.into_iter().map(|carry| (carry.id.clone(), carry));
        Some((settler.unwhole(waits).ok()?, lines.collect()))
    }

    /// How many times this node read the files its count is made
    /// from.
    #[cfg(test)]
    pub(in crate::node) fn unwhole_reads(&self) -> usize {
        let counted = self.stops_starts.counted();
        let held = counted.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.reads
    }
}

#[cfg(test)]
mod tests {
    use crate::carry::settle::put_whole;

    use super::*;

    // A file is read anew where it moved: made, added to, gone, or
    // made aside and moved into place, which shows whatever the
    // clock says, though the file put is as long as the one it
    // took the place of and both are written in one tick of it.
    #[test]
    fn a_file_that_moved_since_it_was_read_is_seen_to_have() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("kept.jsonl");
        let read = Read::of(&file).expect("no file is read as none");
        assert!(read.stands(), "no file stands while there is none");
        fs::write(&file, "one\n").expect("the file is made");
        assert!(!read.stands(), "a file made since is seen");
        let read = Read::of(&file).expect("the file is read");
        assert!(read.stands(), "a file untouched stands");
        let mut added = fs::OpenOptions::new().append(true).open(&file).expect("it");
        io::Write::write_all(&mut added, b"two\n").expect("a line more");
        assert!(!read.stands(), "a line added is seen");
        for turn in 0..64 {
            let read = Read::of(&file).expect("the file is read");
            let whole = if turn % 2 == 0 {
                "odd\nodd\n"
            } else {
                "evn\nevn\n"
            };
            put_whole(&file, whole.as_bytes()).expect("a file as long is put in its place");
            assert!(
                !read.stands(),
                "a file put in its place is seen, turn {turn}"
            );
        }
        let read = Read::of(&file).expect("the file is read");
        fs::remove_file(&file).expect("the file goes");
        assert!(!read.stands(), "a file gone is seen");
    }

    // A session left where it is seen running on the machine its
    // carry named, or where it wrote its done file here and is seen
    // neither here nor refusing; any other left nothing by its carry.
    #[test]
    fn a_session_left_where_it_arrived_or_wrote_its_done_file_and_is_gone() {
        let step = || "copy".to_owned();
        for (standing, wrote, wanted) in [
            (State::Arrived, false, true),
            (State::Arrived, true, true),
            (State::Carrying, true, true),
            (State::Failed(step()), true, true),
            (State::Stuck(step()), true, true),
            (State::Carrying, false, false),
            (State::Failed(step()), false, false),
            (State::Ordered, true, false),
            (State::Refused(step()), true, false),
            (State::Back, true, false),
        ] {
            assert_eq!(
                left(&standing, wrote),
                wanted,
                "{standing:?}, its done file written here: {wrote}"
            );
        }
    }
}
