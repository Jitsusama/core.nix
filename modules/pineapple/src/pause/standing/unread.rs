//! What a look tells of a stop whose own record it couldn't read, and
//! of what a stop paused that it couldn't.

use super::super::words::{SAID_MOST, closed, cut};
use super::super::{Unheld, Unpaused, couldnt, file_of, one_line};
use super::{UNPAUSED, UNREAD};
use crate::resume::Missed;

/// The stop `id`, of whose own record a look `missed` the record or
/// the folder's listing, as what that look couldn't hold: which of
/// the two, where it is kept, what ends the wait for each, and what a
/// resume typed meanwhile does and doesn't do, as [`settle`] has it.
/// A record that will never read can be taken away, which a look
/// finds; one in a folder that won't list can't be found gone, so
/// taking it away is no way out of that, though the carrier, which
/// goes by the record's own path, ends the copies it gave where it
/// can tell the record is gone, as in a folder that can be searched
/// and not where a file stands in the folder's place
/// (src/pause/carry/kept.rs), so the line says that too. What
/// a look undoes of a record gone waits while another stop stands
/// or is unread, where a look reads something kept of what that one
/// pauses here: `held` in `tend_minding` (src/pause/mod.rs) goes by
/// the pauses a look read, one it kept afresh among them, so a stop
/// with none kept that the look couldn't keep afresh, or none that
/// reads, holds no undo back. The line says so of what a look
/// reads as kept; of a pause the look itself kept afresh, which
/// holds an undo back at that look as well, it says nothing, and
/// that look's own line tells of the pause kept afresh
/// (src/pause/afresh.rs).
///
/// [`settle`]: super::super::settle
pub(in super::super) fn unread(id: &str, missed: Missed<'_>) -> Unheld {
    let told = missing(id, &file_of(id), missed);
    let until = match missed {
        Missed::Record(_) => format!(
            "a look reads it, or finds it taken away as one that will never read has to be, \
             which undoes it here unless another stop with something read as kept of what it \
             pauses here stands or is unread; once it is taken away, {REACHED}"
        ),
        Missed::Folder(_) => LISTED.to_owned(),
    };
    Unheld {
        what: UNREAD.to_owned(),
        why: format!(
            "{told}; whether it stands is not known, so what it paused is left as it is: nothing \
             agents start meanwhile is paused for it, and nothing a stop paused is undone, until \
             {until}; meanwhile a pineapple resume typed here, whatever it names, undoes what \
             this stop paused on this machine unless another stands, and ends no stop it can't \
             read: one that then reads as standing holds again until resumed"
        ),
    }
}

/// What becomes, on the machines it reached, of a stop whose record
/// is taken away here: the carrier ends each copy its note of the
/// stop names (src/pause/carry/note.rs), once it finds the record
/// gone (src/pause/carry/kept.rs), and what any other machine holds
/// holds on, nothing here being left to ask its resume with, and
/// until when. The two are told apart by the note, not by who gave
/// the stop: the journal says a give of a machine the press's road
/// asked at a later look as it says one of the carrier's own
/// (src/pause/carry/look.rs), and that machine is named in the
/// press's record, never in the note. A note that took no write is
/// kept in mind, as the journal said then, and a restart forgets it.
const REACHED: &str = "a machine named for this stop in the daemon's note of what it gave, \
    kept under carried/ in pineapple's state folder, or in mind where the journal said that \
    took no write, is given its end from here, and what the stop holds on any other machine \
    holds on until its record there is resumed, or dropped where the machine's own node \
    keeps its stops, and any starts the stop itself refused there are let go";

/// What stays, of a stop whose record is taken away from a folder
/// that won't list, on a machine no note of the daemon's names, and
/// until when, as [`REACHED`] says it of a record a look finds
/// gone. It names such a machine by the note: [`LISTED`] tells
/// before it of one the note does name, and what stays here comes
/// between the two, so "any other machine" would read there as
/// every machine but this one. That nothing read here names one is
/// said apart, after what the hold waits on, so it doesn't read as
/// one more thing it waits on.
const UNNOTED: &str = "what the stop holds on a machine the daemon's note of what it gave \
    doesn't name holds on until its record there is resumed, or dropped where the machine's \
    own node keeps its stops, and any starts the stop itself refused there are let go; \
    nothing read here names such a machine";

/// What ends the wait on a folder of stops that didn't list, and
/// what taking the record away brings about all the same: the
/// carrier asks after the record by its own path, which a folder
/// that can be searched answers though it won't list.
const LISTED: &str = "a look lists the folder, which taking the record away meanwhile doesn't \
    bring about, though a machine named for this stop in the daemon's note of what it gave \
    is given its end all the same where the daemon can tell the record is gone";

/// What a look couldn't do of the record of the stop `id`, kept
/// under the file name `stem`, and why: read it, or list the folder
/// it is kept in, as `missed` has it. The file is said plain and
/// closed, as any path another may have left among the stops is, cut
/// where an id's own name runs long, and a stop that gives an empty
/// id is said to have none to go by.
fn missing(id: &str, stem: &str, missed: Missed<'_>) -> String {
    let stop = if id.is_empty() {
        "a stop with no id to go by".to_owned()
    } else {
        format!("the stop {}", one_line(id, " "))
    };
    let kept = cut(closed(&format!("stops/{stem}.json")), SAID_MOST);
    let kept = format!("{kept} in pineapple's state folder");
    match missed {
        Missed::Record(why) => couldnt(
            &format!("read the record of {stop}, {kept}"),
            &why.to_string(),
        ),
        Missed::Folder(why) => couldnt(
            &format!("list the folder the record of {stop} is kept in, as {kept}"),
            &why.to_string(),
        ),
    }
}

/// The stop `id`, its record kept under the file name `stem`, of
/// which a look `missed` the record or the folder's listing while
/// nothing is kept of what it pauses here (src/pause/afresh.rs), as
/// what that look couldn't hold. It is worded apart from [`unread`]:
/// with nothing kept there is nothing a look leaves as it is for
/// this stop or a typed resume undoes for it, and no other stop's
/// undo waits on it. Its record taken away, nothing a look read is
/// undone here, and the machines it reached are as [`unread`] says,
/// so the line says what stays, and that nothing the look read names
/// the machines that hold on. A record taken away from a folder that
/// won't list is found gone once it lists, and undoes as little, so
/// that line says what stays too, here and on the machines no note
/// of the daemon's names. A look that didn't read `whole` what
/// stops paused here read nothing kept for this stop among what it
/// did read, so it says that too: a record left unread may be the
/// stop's own, nothing is kept afresh while any is, and one that
/// proves to be the stop's is undone by a look once it reads, the
/// stop's record gone, which the way out says where it is told. In
/// a folder that won't list no look finds the record gone, so there
/// such a one is undone only once the folder lists as well
/// (`Unread::of` in src/resume.rs), and that line says so.
pub(in super::super) fn unread_unkept(
    id: &str,
    stem: &str,
    missed: Missed<'_>,
    whole: bool,
) -> Unheld {
    let (but, rest) = match (whole, missed) {
        (true, _) => (String::new(), "whatever"),
        (false, Missed::Record(_)) => (own("once it reads"), "whatever else"),
        (false, Missed::Folder(_)) => (own("once it reads and the folder lists"), "whatever else"),
    };
    let until = match missed {
        Missed::Record(_) => format!(
            "a look reads it, or finds it taken away, as one that will never read has to be, \
             which undoes nothing here{but}: {rest} its press froze, stopped or refused here \
             stays so until each is let go by hand; once it is taken away, {REACHED}; \
             nothing read here names those other machines"
        ),
        Missed::Folder(_) => format!(
            "{LISTED}; a record taken away meanwhile undoes nothing here{but}: {rest} its \
             press froze, stopped or refused here stays so until each is let go by hand; \
             {UNNOTED}"
        ),
    };
    Unheld {
        what: UNREAD.to_owned(),
        why: format!(
            "{}; whether it stands is not known, and the look that last read it read \
             nothing kept of what it pauses here, so no look holds anything for it, or \
             keeps that afresh, until {until}{}",
            missing(id, stem, missed),
            if whole { "" } else { BESIDE }
        ),
    }
}

/// What taking its record away undoes here after all, for a stop
/// told as unread with nothing kept by a look that didn't read whole
/// what stops paused here: a record left unread that proves to be
/// the stop's own stands for no stop once the stop's record is found
/// gone, so a look undoes it, `once` that is so, unless another stop
/// holds every undo back, as one with something read as kept of what
/// it pauses here does while it stands or is unread.
fn own(once: &str) -> String {
    format!(
        " but what a record left unread proves to keep for this stop, which a look undoes \
         {once} unless another stop with something read as kept of what it pauses here \
         stands or is unread"
    )
}

/// What a look that didn't read whole what stops paused here adds of
/// a stop it tells as unread with nothing kept.
const BESIDE: &str = "; what stops paused here wasn't read whole at this look either, and a \
    record left unread may be this stop's own, so nothing is kept afresh for it until \
    those read too";

/// What a look couldn't read of what stops paused here, `unread`, as
/// what that look couldn't hold: the first is named, plain and closed
/// as a resume's line says a path, and the rest
/// counted, in one line however many they are, since each is a
/// file's name and anything may be left in that folder. A record that
/// will never read can be taken away, which a look finds and which
/// undoes nothing, though the next look then keeps afresh what a stop
/// said here pauses with none kept (src/pause/afresh.rs), which
/// waits while any is unread; a folder that didn't list whole is worded apart,
/// since any stop's record may be among what it didn't come to and
/// taking a file away brings no listing about. None where the folder
/// listed and each read.
pub(in super::super) fn unpaused(unread: &Unpaused) -> Option<Unheld> {
    let first = closed(unread.first()?);
    let records = unread.records.len();
    let why = if unread.folder.is_some() {
        let also = match records {
            0 => String::new(),
            records => format!(", nor read {records} of the records it did list"),
        };
        format!(
            "couldn't list what stops paused here ({first}){also}; no look holds for any \
             stop whose record there it didn't come to, or undoes what that stop paused, \
             or keeps afresh what a stop said here pauses with none kept, \
             until the folder lists whole, so what such a stop froze, stopped or refused \
             here may stay so once it is resumed; it is listed again at each look, and \
             taking a file away from it is no way out"
        )
    } else {
        let more = match records - 1 {
            0 => String::new(),
            more => format!(", and {more} more"),
        };
        format!(
            "couldn't read what a stop paused here ({first}{more}); no look holds for that \
             stop or undoes what it paused, or keeps afresh what a stop said here pauses \
             with none kept, until it reads, so what it froze, stopped or \
             refused here may stay so once its stop is resumed; it is read again at \
             each look, and a file that will never read ends this once it is taken \
             away, which undoes nothing, and has the next look keep afresh, and hold \
             by, what a stop said here that stands pauses with none kept"
        )
    };
    Some(Unheld {
        what: UNPAUSED.to_owned(),
        why,
    })
}
