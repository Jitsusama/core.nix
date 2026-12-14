//! The sources a node reads of itself: `cells` and `machines`, what its
//! own records hold of each cell and machine it lists. No receptor and
//! no outside call reads them; the node says their lines as a record
//! moves, so a place that would watch the network asks once and is
//! told, rather than asking the node for every session again and again.
//!
//! A unit goes by the node that keeps its record, by the name that
//! node's `Machines` gives it: `cells/NODE` is every cell that node
//! lists and `cells/NODE/MACHINE/ADDRESS` one, `machines/NODE` every
//! machine it lists and `machines/NODE/NAME` one. So a sense of
//! `machines/tern` is told of a machine that arrives after it was said.

use serde_json::Value;

use super::changes::{Fields, Said};
use super::{Refused, Sense, Unit, Wanted};

/// The source of what a node keeps of each cell it lists.
pub const CELLS: &str = "cells";

/// The source of what a node keeps of each machine it lists.
pub const MACHINES: &str = "machines";

/// Each source a node reads of itself.
pub const SOURCES: [&str; 2] = [CELLS, MACHINES];

/// Whether a receptor may say lines of `source`.
///
/// # Errors
///
/// When `source` is one a node reads of itself, whose lines are its
/// own records' and so no receptor's word.
pub fn said_by_receptor(source: &str) -> Result<(), String> {
    todo!("{source:?}")
}

/// The node that keeps the record `unit` is of, where `unit` is one of
/// a source a node reads of itself.
#[must_use]
pub fn kept_by(unit: &Unit) -> Option<&str> {
    todo!("{unit:?}")
}

/// What `line`, one the node says of itself, holds: `unit` and
/// `fields`, each field one of its source's.
///
/// # Errors
///
/// When it is no object of `unit` and `fields` alone, its unit is no
/// cell or machine whole of a source a node reads of itself, or a
/// field is none of that source's or holds what that field may not.
/// Why names the field and never says a value back.
pub fn said(line: &Value) -> Result<Said, String> {
    todo!("{line:?}")
}

/// Whether a source a node reads of itself can ever answer `sense`,
/// so a cell isn't left waiting on one it can't.
///
/// # Errors
///
/// When its unit is beneath a cell or a machine, which holds nothing
/// beneath it; when a term of it names a field its source has none
/// of; or when no value a term names is one its field could hold.
pub fn answers(sense: &Sense) -> Result<(), String> {
    todo!("{sense:?}")
}

/// Of `asked`, those of a source the node reads of itself, which are
/// open under any table, one that opens nothing among them, since who
/// may ask the node for its sessions and machines is told them: each
/// its source could answer put in `taken`, and each it couldn't in
/// `refused`, saying why. The rest are given back for the table to
/// judge.
pub fn open_where_shut(
    asked: Vec<Wanted>,
    taken: &mut Vec<Wanted>,
    refused: &mut Vec<Refused>,
) -> Vec<Wanted> {
    todo!("{asked:?}, {taken:?}, {refused:?}")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const WREN: &str = "cells/tern/skiff/AAAAAA";

    // A table that opens nothing still lets a cell watch the network,
    // and judges every other sense as it did.
    #[test]
    fn what_the_node_reads_of_itself_is_judged_where_no_table_opens_it() {
        let wanted = |sense: &str| Wanted {
            id: format!("{sense}@0"),
            sense: Sense::parse(sense).expect("a sense"),
        };
        let asked = [
            "machines/tern",
            "cells/tern/skiff/AAAAAA/more",
            "changes/git.example",
        ];
        let (mut taken, mut refused) = (Vec::new(), Vec::new());
        let rest = open_where_shut(asked.map(wanted).to_vec(), &mut taken, &mut refused);
        let ids = |of: &[Wanted]| of.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
        assert_eq!(
            ids(&taken),
            ["machines/tern@0"],
            "a sense of machines is taken"
        );
        assert_eq!(
            refused
                .iter()
                .map(|one| one.id.as_str())
                .collect::<Vec<_>>(),
            ["cells/tern/skiff/AAAAAA/more@0"],
            "one beneath a cell is refused, as no line could answer it"
        );
        assert_eq!(
            ids(&rest),
            ["changes/git.example@0"],
            "and a change is the table's"
        );
    }

    /// `values` as a field holds them.
    fn holds(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    // A place told of a cell compares what it is told with a term, so
    // each field is held as a value is, a title as a name too.
    #[test]
    fn a_line_of_a_cell_or_a_machine_is_held_as_values_a_term_compares_with() {
        let cell = json!({"unit": WREN, "fields": {
            "state": "busy", "machine": "skiff", "quest": "QEST-1", "title": "Fix the build",
        }});
        let cell = said(&cell).expect("each field is one of the source's");
        assert_eq!(
            (cell.unit.to_string(), cell.ends),
            (WREN.to_owned(), false),
            "a cell is of its node and machine, and never ends as a change does"
        );
        assert_eq!(
            cell.fields,
            Fields::from([
                ("machine".to_owned(), holds(&["skiff"])),
                ("quest".to_owned(), holds(&["QEST-1"])),
                ("state".to_owned(), holds(&["busy"])),
                ("title".to_owned(), holds(&["Fix_the_build"])),
            ]),
            "a title is held as a name a term could name"
        );
        let machine = json!({"unit": "machines/tern/skiff", "fields": {
            "reach": "stopped", "sessions": 3,
        }});
        let machine = said(&machine).expect("a machine's fields");
        assert_eq!(
            machine.fields,
            Fields::from([
                ("reach".to_owned(), holds(&["stopped"])),
                ("sessions".to_owned(), holds(&["3"])),
            ])
        );
    }

    // The node says these lines itself, so one out of shape is its own
    // fault: it is refused whole, naming the field and never the value.
    #[test]
    fn a_line_holding_anything_but_its_sources_fields_is_refused_whole() {
        for (line, why) in [
            (
                json!({"unit": WREN, "fields": {"reach": "ready"}}),
                "cells has no field reach",
            ),
            (
                json!({"unit": WREN, "fields": {"state": "parked"}}),
                "the field state holds one of",
            ),
            (
                json!({"unit": WREN, "fields": {}, "ends": true}),
                "holds unit and fields",
            ),
            (
                json!({"unit": "cells/tern", "fields": {}}),
                "a line is of one cell",
            ),
            (
                json!({"unit": "machines/tern/skiff", "fields": {"sessions": "3"}}),
                "a count",
            ),
            (
                json!({"unit": "changes/tern/skiff", "fields": {}}),
                "a line is of one cell",
            ),
        ] {
            let refused = said(&line).expect_err("refused");
            assert!(refused.contains(why), "{line}: {refused}");
            assert!(
                !refused.contains("parked"),
                "no value is said back: {refused}"
            );
        }
    }

    // A sense no line could ever answer is refused as it is said, so
    // no cell or place waits on it.
    #[test]
    fn a_sense_its_source_could_never_answer_is_refused() {
        for said in [
            "cells/tern",
            "cells/tern/skiff/AAAAAA on=state state=busy,idle",
            "machines/tern/skiff on=reach,sessions sessions=2",
        ] {
            let sense = Sense::parse(said).expect("a sense");
            assert_eq!(answers(&sense), Ok(()), "{said}");
        }
        for (said, why) in [
            (
                "cells/tern/skiff/AAAAAA/more",
                "holds nothing beneath a cell",
            ),
            ("machines/tern on=price", "machines has no field price"),
            ("cells/tern state=parked", "names none it could"),
        ] {
            let sense = Sense::parse(said).expect("a sense");
            let refused = answers(&sense).expect_err("refused");
            assert!(refused.contains(why), "{said}: {refused}");
        }
    }

    // A cell or a machine is said by the node that keeps its record,
    // so no receptor speaks for one, and a worker asks its maker of
    // only what its maker keeps.
    #[test]
    fn what_a_node_reads_of_itself_is_its_own_word_kept_by_one_node() {
        assert_eq!(said_by_receptor("changes"), Ok(()));
        for source in SOURCES {
            let refused = said_by_receptor(source).expect_err("no receptor's to say");
            assert!(refused.contains("no receptor's to say"), "{refused}");
        }
        let unit = |said: &str| Unit::parse(said).expect("a unit");
        assert_eq!(kept_by(&unit(WREN)), Some("tern"));
        assert_eq!(kept_by(&unit("machines/wren")), Some("wren"));
        assert_eq!(
            kept_by(&unit("changes/tern/skiff")),
            None,
            "a change no node keeps"
        );
    }
}
