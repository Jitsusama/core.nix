//! The address a measure's line goes to, from the owner field a record
//! keeps by hand: the orchestrator's asks and Joel's misses name the one
//! owning it first, then those helping, in whatever shape was typed. And
//! the address a whole measure goes to where the machine's owner lines
//! name one for it ([`laid`]), whatever the program that wrote its figure
//! or a constant here says.

use super::Measure;
use super::cells::short_id;

/// What an owner line's prefix opens with where it names an hour's
/// measure, as the ledger files that measure's key.
const HOUR: &str = "hour:";

/// Lays each of `measures` to whom the owner `lines` name for it, each a
/// prefix and an address: the address of the longest line whose prefix,
/// after [`HOUR`], opens the measure's key. So a figure whose owner
/// another program writes, or a constant here names, goes to whom the
/// machine's settings say holds it, and a seat that moves costs one line
/// there: the launcher's opening time went on asking the address its
/// seat had left, which only the program timing it named. A line for
/// the day's findings, with no [`HOUR`], lays none, nor does one with
/// no address; a measure no line names keeps its own owner, and a line
/// behind a measure that names an owner of its own keeps that.
pub fn laid(measures: &mut [Measure], lines: &[(String, String)]) {
    for m in measures {
        let named = lines
            .iter()
            .filter(|(_, address)| !address.is_empty())
            .filter_map(|(prefix, address)| Some((prefix.strip_prefix(HOUR)?, address)))
            .filter(|(prefix, _)| m.key.starts_with(prefix))
            .max_by_key(|(prefix, _)| prefix.len());
        if let Some((_, address)) = named {
            m.owner.clone_from(address);
        }
    }
}

/// The first address in an owner field such as `PN2VZC (H6EDLC)`, which
/// names the one owning it before those helping. Owners listed with a
/// comma, slash, semicolon or bracket give the first, and a quest named by
/// its id gives its short id, which is the address its cell answers to.
pub fn first_owner(owner: &str) -> String {
    let first = owner
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '/' | ';' | '('))
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    if first.starts_with("QEST-") {
        short_id(first).to_owned()
    } else {
        first.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Class;
    use super::{Measure, first_owner, laid};

    /// A measure kept as `key`, its own owner `owner`, one line behind it
    /// naming an owner of its own.
    fn measure(key: &str, owner: &str) -> Measure {
        Measure {
            key: key.to_owned(),
            class: Class::Apps,
            says: key.to_owned(),
            now: 57.0,
            target: Some(50.0),
            owner: owner.to_owned(),
            behind: vec!["a line · ITSOWN".to_owned()],
        }
    }

    #[test]
    fn a_measure_goes_to_whom_the_longest_owner_line_for_the_hour_names() {
        let line = |prefix: &str, address: &str| (prefix.to_owned(), address.to_owned());
        let lines = [
            line("hour:apps:", "APPS"),
            line("hour:apps:launcher", "SPEED"),
            // The day's lines, and one naming no one, lay no measure.
            line("apps:call", "DAYS"),
            line("launcher.", "DAYS"),
            line("hour:queue:", ""),
        ];
        let mut measures = [
            measure("apps:launcher open ms p99", "MOVED"),
            measure("apps:call fps p10", "WROTE"),
            measure("queue:sends", "KEEPER"),
            measure("launcher.open", "OWN"),
        ];
        let before = measures.clone();
        laid(&mut measures, &lines);
        assert_eq!(
            measures
                .iter()
                .map(|m| m.owner.as_str())
                .collect::<Vec<_>>(),
            ["SPEED", "APPS", "KEEPER", "OWN"],
            "a measure wasn't laid to the longest line naming it, or one no line for the \
             hour names, or a line with no address, moved it"
        );
        assert!(
            measures
                .iter()
                .zip(&before)
                .all(|(now, was)| now.behind == was.behind && now.key == was.key),
            "laying a measure changed more than its own owner"
        );
        laid(&mut measures, &[]);
        assert_eq!(measures[0].owner, "SPEED", "no line at all moved an owner");
    }

    #[test]
    fn the_owner_is_the_first_name_before_those_helping() {
        assert_eq!(first_owner("PN2VZC (H6EDLC)"), "PN2VZC");
        assert_eq!(first_owner("16V6F4"), "16V6F4");
        assert_eq!(first_owner(""), "");
    }

    #[test]
    fn a_list_of_owners_gives_the_first_without_its_mark() {
        // 19 November's asks name owners as "Y2YBTS, 0IM95G",
        // "XUBK2E/H2VYOB" and "5FWIUS; WCJQSG", which the mesh can't route.
        assert_eq!(first_owner("Y2YBTS, 0IM95G"), "Y2YBTS");
        assert_eq!(first_owner("XUBK2E/H2VYOB"), "XUBK2E");
        assert_eq!(first_owner("5FWIUS; WCJQSG"), "5FWIUS");
        assert_eq!(first_owner("0FX11G,OSPHT4"), "0FX11G");
        assert_eq!(first_owner("PN2VZC(H6EDLC)"), "PN2VZC");
        assert_eq!(
            first_owner(" , Y2YBTS"),
            "Y2YBTS",
            "a leading mark names no one"
        );
    }

    #[test]
    fn a_quest_named_by_its_id_gives_its_cells_address() {
        // 31 of 155 asks named their owner as a quest's id, and the hour
        // sent its slips to "QEST-20261115-VRZKID", which no cell answers.
        assert_eq!(first_owner("QEST-20261115-VRZKID"), "VRZKID");
        assert_eq!(first_owner("QEST-20261116-6LU6ZM (PN2VZC)"), "6LU6ZM");
        assert_eq!(
            first_owner("cadence-day"),
            "cadence-day",
            "only a quest's id is cut"
        );
    }
}
