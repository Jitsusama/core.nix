//! The place new work is asked in, as the node takes one. He names
//! a place as the line lists it, a checkout by its name and a zone
//! by its path, and the node's command takes a checkout only by its
//! folder and a zone only by its whole name, so what he typed is
//! said its way on the thread that asks, where the node's places
//! are kept (places/kept.rs). A zone that names none goes as the
//! one zone it is taken for (places/alike.rs), and which that was
//! is given beside the answer for the line to say.

use std::time::Instant;

use crate::places::{self, Kept, Places};
use crate::sprout::Sprout;

/// The work as the node is asked for it: a place he named is said
/// as the node takes one (`Places::said`: a checkout by its folder,
/// a `~` as his home), which no shell does on the way. Where the
/// node's places can't be read the place goes as he typed it, and
/// the node says what it makes of that. An answer of no repository
/// goes as the node's own word for it (`places::NOWHERE`), with no
/// place read.
pub(super) fn asked_in(
    kept: &Kept,
    read: impl FnOnce() -> Result<Places, String>,
    new: &Sprout,
) -> Sprout {
    let said = |place: &str| {
        if places::unhoused(place) {
            return places::NOWHERE.to_owned();
        }
        let known = kept.with(read, |places| places.said(place));
        known.unwrap_or_else(|_unread| place.to_owned())
    };
    Sprout {
        words: new.words.clone(),
        place: new.place.as_deref().map(said),
    }
}

/// The zone the work is asked in where the zone he named names
/// none (`Places::meant`), for the line to say which. None where
/// the places weren't read: a read that just failed isn't made
/// again for it, and none is made for work with no repository.
pub(super) fn taken(
    kept: &Kept,
    read: impl FnOnce() -> Result<Places, String>,
    new: &Sprout,
) -> Option<String> {
    let named = new.place.as_deref();
    let place = named.filter(|place| !places::unhoused(place))?;
    let meant = kept.as_typed(Instant::now(), read, |places| places.meant(place));
    meant.ok().flatten()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::PathBuf;

    use super::*;
    use crate::cells::Asks;

    #[test]
    fn a_place_he_named_is_asked_for_as_the_node_takes_one_or_as_typed_where_none_is_read() {
        let read = || {
            let listed = r#"{"Ok":{"Places":[{"name":"~/src/core.nix",
                "folder":"/home/joel/src/core.nix","kind":"checkout","out":false},
                {"name":"//system/reef","folder":"/home/joel/src/reef/system/reef",
                "kind":"zone","out":false}]}}"#;
            let listed = listed.replace('\n', "");
            let home = Some(PathBuf::from("/home/joel"));
            Places::read(Asks::default(), home, Box::new(move |_| Ok(listed.clone())))
        };
        let new = |place: Option<&str>| Sprout {
            words: "mend it".to_owned(),
            place: place.map(str::to_owned),
        };
        let within = asked_in(&Kept::default(), read, &new(Some("~/src/core.nix/modules")));
        assert_eq!(within, new(Some("/home/joel/src/core.nix/modules")));
        // Work that names no place has the node's places left unread.
        let unread = || panic!("the places were read for work that named none");
        assert_eq!(asked_in(&Kept::default(), unread, &new(None)), new(None));
        // A node that lists none leaves the place as he typed it.
        let silent = || Err("the node didn't answer".to_owned());
        let typed = new(Some("~/src/core.nix"));
        assert_eq!(asked_in(&Kept::default(), silent, &typed), typed);
        // No repository is asked for by the node's own word for it,
        // whatever case he typed it in, and no place is read for it.
        let unread = || panic!("the places were read for no repository");
        let within = asked_in(&Kept::default(), unread, &new(Some(" None ")));
        assert_eq!(within, new(Some("none")));
        assert_eq!(taken(&Kept::default(), unread, &new(None)), None);
        assert_eq!(taken(&Kept::default(), unread, &new(Some("none"))), None);
        // A zone that names none is asked for as the one zone that
        // ends as it does, which is said for the line; a place that
        // names one has none said, nor has one left unread.
        let (kept, misnamed) = (Kept::default(), new(Some("//shore/system/reef")));
        assert_eq!(asked_in(&kept, read, &misnamed), new(Some("//system/reef")));
        let took = taken(&kept, read, &misnamed);
        assert_eq!(took.as_deref(), Some("//system/reef"));
        assert_eq!(taken(&kept, read, &new(Some("//system/reef"))), None);
        assert_eq!(taken(&kept, read, &new(Some("~/src/core.nix"))), None);
        // A list that couldn't be read for the ask isn't read again
        // to say that none was taken.
        let (kept, reads) = (Kept::default(), Cell::new(0));
        let failing = || {
            reads.set(reads.get() + 1);
            Err("the node didn't answer".to_owned())
        };
        assert_eq!(asked_in(&kept, failing, &misnamed), misnamed);
        assert_eq!(taken(&kept, failing, &misnamed), None);
        assert_eq!(reads.get(), 1, "the places were read again for the line");
    }
}
