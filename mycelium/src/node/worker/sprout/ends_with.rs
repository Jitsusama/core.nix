//! Which sprouts end with the hold they came from.
//!
//! A hold sprouted from another ends with it only where that one was
//! ended by an act that means what it sprouted too: the person's own
//! end of it, or this node's own as it ends a family
//! ([`end_with_its_sprouts`]). The node keeps that such an end
//! was asked, at the act, in a folder of its own beside the folder of
//! held sessions ([`meant_by`]), and its sweep ([`sweep`]) ends a held
//! sprout only below a hold so kept that is held no more, or below one
//! it ends then. A hold gone any other way ends nothing: one carried to
//! another machine, lost to a boot or to a machine short of memory,
//! parked, or ended by a session, its own or another cell's that
//! orchestrates or started it, leaves what it sprouted living, to end
//! itself or be ended by the person or the cell that sprouted
//! it. Until 11 December 2026 a hold gone for any cause ended them, so
//! a seat carried to another room took every lane it had sprouted
//! down behind it.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use super::super::super::Shared;
use super::{family, forget, is_an_id, its_own, keep, keeping, kept_by, left_nothing, orphans};
use super::{take_away, taken};
use crate::hold::Held;
use crate::hold::end::{Asker, Ending, GRACE, end};
use crate::hold::outcome::asked_by;
use crate::node::starts::Starts;
use crate::store::Store;

/// The folder the node keeps in, for a folder of `held` sessions, each
/// hold whose end was asked so that what it sprouted ends too: beside
/// that folder, a file named by the hold's id. Whatever ends a hold for
/// another than itself knows the folder it is held in, a link's end
/// too, which knows nothing of the book of starts. It is the node's own
/// ([`its_own`]) and no folder a held program is told to write in, so
/// what it says is the word of this node's account alone. It is read by
/// the sweep and by nothing else.
fn meant_by(held: &Path) -> PathBuf {
    held.with_extension("families")
}

/// Ends the hold `id` in `folder` for good ([`end`]), for the person
/// or as this node ends a family, so what it sprouted ends with it:
/// that is kept first ([`meant_by`]), so a sweep that looks while it
/// ends reads it,
/// and taken back where the end failed and left the hold's record or
/// its socket there, since a hold that didn't end takes nothing with
/// it. Where it can't be kept the hold ends all the same and what it
/// sprouted lives, the log saying so. A name that is no id may be
/// a path, so it is ended as asked and nothing else: nothing is kept
/// under it and nothing taken back, which would reach whatever it
/// names beside the held sessions.
///
/// # Errors
///
/// As [`end`] fails.
pub(crate) fn end_with_its_sprouts(folder: &Path, id: &str) -> io::Result<Ending> {
    if !is_an_id(id) {
        return end(folder, id, GRACE);
    }
    let meant = meant_by(folder);
    let kept = {
        // Held as a sprout's parent is kept, so no sweep takes
        // away what is half written.
        let _keeping = keeping();
        keep(&meant, id, id)
    };
    if let Err(error) = kept {
        said!(
            "what {id} sprouted isn't ended with it: that its end was asked couldn't be \
             kept beside the held sessions: {error}"
        );
    }
    let ended = end(folder, id, GRACE);
    if ended.is_err() && !left_nothing(folder, id) {
        taken(&mut keeping(), &meant, id.as_ref());
    }
    ended
}

/// Ends the hold `id` in `folder` for `asker`, as the node that was
/// first asked proved who asks, keeping who asked first, beside how
/// the hold then ends ([`asked_by::keep`]): what it sprouted with it
/// for the person ([`end_with_its_sprouts`]), and the hold alone for
/// any session or cell ([`end`]), whose word `own` says came from
/// inside it.
///
/// # Errors
///
/// As [`end`] fails.
pub(crate) fn end_asked(folder: &Path, id: &str, asker: &Asker, own: bool) -> io::Result<Ending> {
    if let Some(by) = asked_by::word(asker, own) {
        asked_by::keep(folder, id, &by);
    }
    if *asker == Asker::Person {
        end_with_its_sprouts(folder, id)
    } else {
        end(folder, id, GRACE)
    }
}

/// Ends the lane held here as `held` for the cell at `address` in the
/// hold `below`, whose start this node's book says it is
/// ([`super::beside::ended`]), as the node's own socket ends a hold
/// for its starter and in the words its log says that in: that lane
/// alone ([`end_asked`]), a cell's end as any other, so what it
/// sprouted lives. Its session is asked nothing first, as it is
/// where its starter's end comes any other way
/// ([`Shared::words_first`]): a harness asks this end only of a lane
/// at rest on a hypha that has ended, whose session was asked for
/// its own words as that hypha ended.
pub(super) async fn for_its_starter<S: Store>(
    shared: &Shared<S>,
    (address, below): (&str, &str),
    held: &str,
) -> Result<Ending, String> {
    let (folder, id) = (shared.held.clone(), held.to_owned());
    let starter = Asker::Starter(address.to_owned());
    let ended = tokio::task::spawn_blocking(move || end_asked(&folder, &id, &starter, false));
    let ending = match ended.await {
        Ok(Ok(ending)) => ending,
        Ok(Err(error)) => {
            said!("{held} didn't end for {address} in {below}, whose start it is: {error}");
            return Err(format!(
                "{held} didn't end here: {error}; ask again with `mycelium holds {held} \
                 end`, and where that is refused too tell your orchestrator, as a finding"
            ));
        }
        Err(error) => {
            return Err(format!(
                "the end of {held} stopped here before it was known to end: {error}; ask \
                 again with `mycelium holds {held} end`"
            ));
        }
    };
    said!("ended {held}, held here, for {address}, whose start it is");
    Ok(ending)
}

/// Whether the hold `one` began at or after what is kept at `entry`
/// was written, to the second: it was started again under its id
/// since its end was asked, and that end says nothing of what it
/// sprouts now. Where either time can't be read it is taken to have,
/// so what can't be told ends nothing.
fn began_since(entry: &fs::DirEntry, one: &Held) -> bool {
    let asked = entry
        .metadata()
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|at| jiff::Timestamp::try_from(at).ok());
    let began = one.since.parse::<jiff::Timestamp>().ok();
    match (asked, began) {
        (Some(asked), Some(began)) => began.as_second() >= asked.as_second(),
        _ => true,
    }
}

/// Each hold a file in `keeps` names ([`meant_by`]): one whose end was
/// asked so that what it sprouted ends with it. Anything else there is
/// taken away, the folder being the node's own: a name that is no id,
/// what is no plain file, and what is kept of a hold among `holds`
/// that began since ([`began_since`]). A folder that isn't the node's
/// own or can't be read names none, so nothing ends by it, and the log
/// says why once until it reads again.
fn meant(keeps: &Path, holds: &[Held]) -> BTreeSet<String> {
    static UNREAD: AtomicBool = AtomicBool::new(false);
    let read = its_own(keeps).and_then(|()| fs::read_dir(keeps).map_err(|error| error.to_string()));
    let entries = match read {
        Ok(entries) => entries,
        Err(why) => {
            let nothing_kept = matches!(
                fs::symlink_metadata(keeps),
                Err(error) if error.kind() == io::ErrorKind::NotFound
            );
            if !nothing_kept && !UNREAD.swap(true, Ordering::AcqRel) {
                said!(
                    "which holds' ends were asked for what they sprouted too isn't read in \
                     {}, so no sprout ends with the hold it came from: {why}",
                    keeps.display()
                );
            }
            return BTreeSet::new();
        }
    };
    UNREAD.store(false, Ordering::Release);
    // Held, so what an end asked just now is still writing isn't
    // taken away half written.
    let _keeping = keeping();
    let mut meant = BTreeSet::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        // Only an id is read as an end asked, so nothing this sweep
        // ends or takes away by what it reads here is named by a path.
        let id = name.to_str().filter(|id| is_an_id(id));
        let plain = entry.file_type().is_ok_and(|kind| kind.is_file());
        let again = holds
            .iter()
            .any(|one| Some(one.id.as_str()) == id && began_since(&entry, one));
        match id {
            Some(id) if plain && !again => {
                meant.insert(id.to_owned());
            }
            _ => {
                let _ = take_away(&entry.path());
            }
        }
    }
    meant
}

/// One sweep of the holds in `folder` ([`super::end_orphans`]): ends
/// each held sprout below a hold that is held no more and whose end
/// was asked for what it sprouted too ([`meant`]), and every one below
/// one that ends so, however deep, each ended as its parent was
/// ([`end_with_its_sprouts`]), so one sprouted below it since this
/// sweep looked ends at the next. A sprout's parent is the one the
/// book of `starts` names for this `machine`, or else the one the node
/// kept beside the book kept with `journal` ([`family`]). A sprout
/// whose parent is gone and was asked no such end stands. Nothing
/// being kept or booked of any sprout or any such end, nothing more is
/// looked at, and a held folder that can't be read ends nothing, since
/// every hold would read as gone. What is kept of an end asked is
/// taken away once its hold left nothing and no sprout of it is held,
/// and left where this sweep couldn't read all that is kept of
/// sprouts, since one it couldn't read may be a sprout of that hold.
pub(super) fn sweep(journal: &Path, folder: &Path, (starts, machine): (&Starts, &str)) {
    let (keeps, asked) = (kept_by(journal), meant_by(folder));
    // A folder that is there and can't be read may keep some.
    let none_in = |kept: &Path| match fs::read_dir(kept) {
        Ok(mut kept) => kept.next().is_none(),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    };
    // The book is read here, as the sweep looks, and nothing of it
    // is copied on the node's thread.
    let none_booked = starts.sprouted(machine).is_empty();
    let nothing_kept = none_in(&keeps) && none_in(&asked) && none_booked;
    if nothing_kept || fs::read_dir(folder).is_err() {
        return;
    }
    let holds = crate::hold::held(folder);
    let held: BTreeSet<String> = holds.iter().map(|one| one.id.clone()).collect();
    let meant = meant(&asked, &holds);
    let mut sprouted = family(&keeps, folder, (starts, machine), &held);
    // A held sprout whose parent is gone ends only where that end was
    // asked for it too: any other is let go of here, and stands.
    sprouted.retain(|child, parent| {
        held.contains(parent) || !held.contains(child) || meant.contains(parent)
    });
    let mut ended = orphans(&sprouted, &held);
    ended.retain(|id| {
        match end_with_its_sprouts(folder, id) {
            Ok(ending) => said!("ended {id}, sprouted below a hold now gone: {ending:?}"),
            Err(error) => {
                said!("{id}, sprouted below a hold now gone, didn't end: {error}");
            }
        }
        left_nothing(folder, id)
    });
    forget(&keeps, &ended);
    let mut faults = keeping();
    if faults.left_unread() {
        return;
    }
    for id in &meant {
        let stands = |(child, parent): (&String, &String)| {
            parent == id && held.contains(child) && !ended.contains(child)
        };
        if left_nothing(folder, id) && !sprouted.iter().any(stands) {
            taken(&mut faults, &asked, id.as_ref());
        }
    }
}
