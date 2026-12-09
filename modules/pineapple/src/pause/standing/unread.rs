//! What a look tells of a stop whose own record it couldn't read, and
//! of what a stop paused that it couldn't.

use super::super::words::plain;
use super::super::{Unheld, couldnt, file_of, one_line};
use super::{UNPAUSED, UNREAD};
use crate::resume::Missed;

/// The stop `id`, of whose own record a look `missed` the record or
/// the folder's listing, as what that look couldn't hold: which of
/// the two, where it is kept, what ends the wait for each, and what a
/// resume typed meanwhile does and doesn't do, as [`settle`] has it.
/// A record that will never read can be taken away, which a look
/// finds; one in a folder that won't list can't be found gone, so
/// taking it away is no way out of that.
///
/// [`settle`]: super::super::settle
pub(in super::super) fn unread(id: &str, missed: Missed<'_>) -> Unheld {
    let (id, kept) = (one_line(id, " "), one_line(&file_of(id), "-"));
    let kept = format!("stops/{kept}.json in pineapple's state folder");
    let (told, until) = match missed {
        Missed::Record(why) => (
            couldnt(
                &format!("read the record of the stop {id}, {kept}"),
                &why.to_string(),
            ),
            "a look reads it, or finds it taken away as one that will never read has to be, \
             which undoes it here alone: what it holds on each machine it reached holds \
             on until its record there is resumed and any starts the stop itself refused \
             there are let go",
        ),
        Missed::Folder(why) => (
            couldnt(
                &format!("list the folder the record of the stop {id} is kept in, as {kept}"),
                &why.to_string(),
            ),
            "a look lists the folder, which taking the record away meanwhile doesn't bring \
             about",
        ),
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

/// The records of what a stop paused that a look couldn't read, each
/// `unread` by its path with why, as what that look couldn't hold:
/// the first is named and the rest counted, in one line however many
/// they are, since each is a file's name and anything may be left in
/// that folder. None where each read.
pub(in super::super) fn unpaused(unread: &[String]) -> Option<Unheld> {
    let first = unread.first()?;
    let more = match unread.len() - 1 {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    Some(Unheld {
        what: UNPAUSED.to_owned(),
        why: format!(
            "couldn't read what a stop paused here ({}{more}); no look holds for that stop \
             or undoes what it paused until it reads, so what it froze, stopped or \
             refused here may stay so once its stop is resumed; it is read again at \
             each look, and a file that will never read ends this once it is taken \
             away, which undoes nothing",
            plain(first, " ")
        ),
    })
}
