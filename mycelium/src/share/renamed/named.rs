//! The hyphae this account's configuration names by their ids, as
//! the built configuration lists them for a rename to read.
//!
//! A configuration that names a hypha by its id, as the one a
//! standing session extends, is built from a source no rename
//! reaches: renamed under it, the hypha would be named by an id
//! nothing goes by until the source was changed and built again.
//! So the built configuration writes a list, a line an id: the id
//! whole, a tab, and where the source names it. A hypha the list
//! names by its older id alone is not renamed
//! ([`names_older_alone`]); one it names by both ids is, and the
//! older line is taken out of the source whenever its keeper likes.
//! A machine with no such list names none.

/// Where the list names `was`, the first place it does, if it
/// names `was` and nowhere names `quest`: none otherwise. A line
/// with no tab names its id nowhere that can be said.
#[must_use]
pub fn names_older_alone(list: &str, was: &str, quest: &str) -> Option<String> {
    let named = |id: &str| {
        let mut lines = (list.lines()).map(|line| line.split_once('\t').unwrap_or((line, "")));
        let place = lines.find(|(named, _)| named.trim() == id);
        place.map(|(_, place)| place.trim().to_owned())
    };
    if named(quest).is_some() {
        return None;
    }
    named(was)
}
