//! The place new work is asked in, as the node takes one. He names
//! a place as the line lists it, a checkout by its name and a zone
//! by its path, and the node's command takes a checkout only by its
//! folder and a zone only by its whole name, so what he typed is
//! said its way on the thread that asks, where the node's places
//! are kept (places/kept.rs). A zone that names none goes as the
//! one zone it is taken for (places/alike.rs), and which that was
//! is given beside the work for the line to say, from the one
//! look at the places that the work's place came of: looked up a
//! second time it could say a zone was taken of work that went as
//! typed, where the first read failed and the next one answered.

use crate::places::{self, Kept, Places};
use crate::sprout::Sprout;

/// The work as the node is asked for it: a place he named is said
/// as the node takes one (`Places::said`: a checkout by its folder,
/// a `~` as his home), which no shell does on the way. Where the
/// node's places can't be read the place goes as he typed it, and
/// the node says what it makes of that. An answer of no repository
/// goes as the node's own word for it (`places::NOWHERE`), with no
/// place read.
///
/// Beside it, the zone the work is asked in where the zone he named
/// names none (`Places::meant`), for the line to say which: read
/// of the places the work's own place was, so none where those
/// weren't read, and none where the place he named names one.
pub(super) fn asked_in(
    kept: &Kept,
    read: impl FnOnce() -> Result<Places, String>,
    new: &Sprout,
) -> (Sprout, Option<String>) {
    let said = |place: &str| {
        if places::unhoused(place) {
            return (places::NOWHERE.to_owned(), None);
        }
        let known = kept.with(read, |places| (places.said(place), places.meant(place)));
        known.unwrap_or_else(|_unread| (place.to_owned(), None))
    };
    let (place, took) = new.place.as_deref().map(said).unzip();
    let within = Sprout {
        words: new.words.clone(),
        place,
    };
    (within, took.flatten())
}

#[cfg(test)]
mod tests {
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
        let below = new(Some("/home/joel/src/core.nix/modules"));
        assert_eq!(within, (below, None));
        // Work that names no place has the node's places left unread.
        let unread = || panic!("the places were read for work that named none");
        let unplaced = asked_in(&Kept::default(), unread, &new(None));
        assert_eq!(unplaced, (new(None), None));
        // A node that lists none leaves the place as he typed it.
        let silent = || Err("the node didn't answer".to_owned());
        let typed = new(Some("~/src/core.nix"));
        let as_typed = asked_in(&Kept::default(), silent, &typed);
        assert_eq!(as_typed, (typed, None));
        // No repository is asked for by the node's own word for it,
        // whatever case he typed it in, and no place is read for it.
        let unread = || panic!("the places were read for no repository");
        let within = asked_in(&Kept::default(), unread, &new(Some(" None ")));
        assert_eq!(within, (new(Some("none")), None));
        // A zone that names none is asked for as the one zone that
        // ends as it does, which is said for the line; a place that
        // names one has none said.
        let (kept, misnamed) = (Kept::default(), new(Some("//shore/system/reef")));
        let zone = "//system/reef";
        let took = asked_in(&kept, read, &misnamed);
        assert_eq!(took, (new(Some(zone)), Some(zone.to_owned())));
        let unread = || panic!("places kept were read again");
        assert_eq!(
            asked_in(&kept, unread, &new(Some(zone))),
            (new(Some(zone)), None)
        );
        let checkout = asked_in(&kept, unread, &new(Some("~/src/core.nix")));
        assert_eq!(checkout, (new(Some("/home/joel/src/core.nix")), None));
        // A list that couldn't be read leaves the zone as he typed
        // it, and says none was taken: the work went as typed.
        let unread = asked_in(&Kept::default(), silent, &misnamed);
        assert_eq!(unread, (misnamed, None));
    }
}
