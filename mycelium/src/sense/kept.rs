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
//!
//! A machine's line says more than how it is reached: the commits its
//! system and its harness were built from, how its holds follow that
//! harness, when it last updated, its node's build and start, and how
//! full its disks are, each as the node's record of the machine holds
//! it. So a cell that waits on an update, a lay or a disk senses the
//! machine and is told, of a lay that stopped there too.

use serde_json::Value;

use super::changes::{self, Fields, Said, named};
use super::sources::Kind;
use super::{Refused, Sense, Unit, Wanted, range};

/// The source of what a node keeps of each cell it lists.
pub const CELLS: &str = "cells";

/// The source of what a node keeps of each machine it lists.
pub const MACHINES: &str = "machines";

/// Each source a node reads of itself.
pub const SOURCES: [&str; 2] = [CELLS, MACHINES];

/// The words a field may hold, for each field that holds one of a few,
/// as the records already say them: a cell's state as its presence
/// stands, a machine's as its links reach it, and how its holds
/// follow the harness laid for its sessions.
pub(super) const WORDS: [(&str, &str, &[&str]); 3] = [
    (CELLS, "state", &["busy", "idle", "ended", "unreachable"]),
    (MACHINES, "reach", &["ready", "unreachable", "stopped"]),
    (MACHINES, "lay", &["laid", "waiting", "followed", "stopped"]),
];

/// The fields of each source that hold a name: what a record says of
/// a cell's machine, quest and title, and of a machine's lay the
/// hold that went first and why it stopped, held as a value is
/// ([`named`]), so a term compares with it and no cell is handed a
/// title as its writer wrote it.
pub(super) const NAMES: [(&str, &str); 5] = [
    (CELLS, "machine"),
    (CELLS, "quest"),
    (CELLS, "title"),
    (MACHINES, "layhold"),
    (MACHINES, "laywhy"),
];

/// The fields of each source that hold a commit, in lowercase hex:
/// the one a machine's system was built from, and the one the
/// harness its sessions start under was.
pub(super) const COMMITS: [(&str, &str); 2] = [(MACHINES, "system"), (MACHINES, "harness")];

/// The fields of each source that hold a time: when a machine's last
/// update ended, the time of the commit its node's build was made
/// from, and when its node started.
pub(super) const TIMES: [(&str, &str); 3] = [
    (MACHINES, "updated"),
    (MACHINES, "revision"),
    (MACHINES, "started"),
];

/// The fields of each source that hold a count: the sessions a
/// machine runs, and the hundredths in use of the disk its account's
/// home is on and of the one its node's data home is on.
pub(super) const COUNTS: [(&str, &str); 3] = [
    (MACHINES, "sessions"),
    (MACHINES, "disk"),
    (MACHINES, "workdisk"),
];

/// How many parts a unit of each source holds after it at the most:
/// the node, then the machine and the cell's address, or the machine.
const DEEPEST: [(&str, usize); 2] = [(CELLS, 3), (MACHINES, 2)];

/// Whether the field `field` of `source` is one that holds a name.
pub(super) fn names(source: &str, field: &str) -> bool {
    NAMES.contains(&(source, field))
}

/// Whether `source` is one a node reads of itself.
#[must_use]
pub fn reads(source: &str) -> bool {
    SOURCES.contains(&source)
}

/// Whether a receptor may say lines of `source`.
///
/// # Errors
///
/// When `source` is one a node reads of itself, whose lines are its
/// own records' and so no receptor's word.
pub fn said_by_receptor(source: &str) -> Result<(), String> {
    if reads(source) {
        return Err(format!(
            "{source} is what the node says of its own records, and no receptor's to say"
        ));
    }
    Ok(())
}

/// The node that keeps the record `unit` is of, where `unit` is one of
/// a source a node reads of itself.
#[must_use]
pub fn kept_by(unit: &Unit) -> Option<&str> {
    let node = unit.parts().first().filter(|_| reads(unit.source()))?;
    Some(node)
}

/// What the field `field` of `source` may hold, in words, where that
/// source has it.
fn shape(source: &str, field: &str) -> Option<String> {
    let words = WORDS
        .iter()
        .find(|(of, name, _)| *of == source && *name == field);
    if let Some((_, _, words)) = words {
        return Some(format!("one of {}", words.join(", ")));
    }
    if NAMES.contains(&(source, field)) {
        return Some("a name".to_owned());
    }
    if COMMITS.contains(&(source, field)) {
        return Some(Kind::Hex.to_string());
    }
    if TIMES.contains(&(source, field)) {
        return Some(Kind::Time.to_string());
    }
    COUNTS
        .contains(&(source, field))
        .then(|| "a count".to_owned())
}

/// `value` as the field `field` of `source` holds it, or none where
/// that source has no such field or the field may not hold that.
fn held(source: &str, field: &str, value: &Value) -> Option<Vec<String>> {
    let words = WORDS
        .iter()
        .find(|(of, name, _)| *of == source && *name == field);
    if let Some((_, _, words)) = words {
        let word = value.as_str().filter(|word| words.contains(word))?;
        return Some(vec![word.to_owned()]);
    }
    if NAMES.contains(&(source, field)) {
        return Some(vec![named(value.as_str()?)]);
    }
    if COMMITS.contains(&(source, field)) {
        return Some(vec![Kind::Hex.held(value)?]);
    }
    if TIMES.contains(&(source, field)) {
        return Some(vec![Kind::Time.held(value)?]);
    }
    if COUNTS.contains(&(source, field)) {
        let count = value.as_u64().filter(|count| *count < 1_000_000_000)?;
        return Some(vec![count.to_string()]);
    }
    None
}

/// Whether the field `field` of `source` may hold `value`: none of a
/// field that source has none of.
#[must_use]
pub fn holds(source: &str, field: &str, value: &Value) -> bool {
    held(source, field, value).is_some()
}

/// Whether `fields`, held of `unit`, are what a line the node said
/// of itself could have left: the unit a cell or a machine whole,
/// each field one of its source's, holding one value as that field
/// holds it. So what rested of a cell or a machine is taken up as a
/// node starts again, whatever table it reads, and its start says
/// no line of them anew.
#[must_use]
pub fn keeps(unit: &Unit, fields: &Fields) -> bool {
    let source = unit.source();
    let again = |field: &str, rested: &str| {
        let count = rested.parse::<u64>().ok();
        let count = count.filter(|_| COUNTS.contains(&(source, field)));
        let value = count.map_or_else(|| Value::from(rested), Value::from);
        held(source, field, &value)
    };
    one(unit)
        && fields.iter().all(|(field, rested)| {
            let [value] = rested.as_slice() else {
                return false;
            };
            again(field, value).is_some_and(|again| again == *rested)
        })
}

/// Each field of `source`, in the order its words, names, commits,
/// times and counts are listed.
fn fields(source: &str) -> Vec<&'static str> {
    let words = WORDS.iter().map(|(of, field, _)| (*of, *field));
    let of = (words.chain(NAMES).chain(COMMITS))
        .chain(TIMES)
        .chain(COUNTS);
    of.filter(|(of, _)| *of == source)
        .map(|(_, field)| field)
        .collect()
}

/// Whether `unit` is one this source's lines are of: a cell or a
/// machine whole, beneath the node that keeps it.
fn one(unit: &Unit) -> bool {
    DEEPEST
        .iter()
        .any(|(source, deepest)| unit.source() == *source && unit.parts().len() == *deepest)
}

/// What `line`, one the node says of itself, holds: `unit` and
/// `fields`, each field one of its source's. A field that source has
/// none of is left out and the line taken: a worker's node takes its
/// maker's lines, and one of them may run a build that names a field
/// the other doesn't yet.
///
/// # Errors
///
/// When it is no object of `unit` and `fields` alone, its unit is no
/// cell or machine whole of a source a node reads of itself, or a
/// field of that source's holds what it may not. Why names the field
/// and never says a value back.
pub fn said(line: &Value) -> Result<Said, String> {
    let line = line.as_object().ok_or("a line is an object")?;
    if line
        .keys()
        .any(|key| !matches!(&key[..], "unit" | "fields"))
    {
        return Err("a line the node says of itself holds unit and fields".to_owned());
    }
    let unit = line
        .get("unit")
        .and_then(Value::as_str)
        .ok_or("a line names its unit")?;
    let unit = Unit::parse(unit)?;
    if !one(&unit) {
        return Err(format!(
            "a line is of one cell, {CELLS}/NODE/MACHINE/ADDRESS, or one machine, \
             {MACHINES}/NODE/NAME"
        ));
    }
    let said = line
        .get("fields")
        .and_then(Value::as_object)
        .ok_or("a line holds its fields as an object")?;
    let source = unit.source().to_owned();
    let mut fields = Fields::new();
    for (field, value) in said {
        let Some(shape) = shape(&source, field) else {
            continue;
        };
        let held = held(&source, field, value)
            .ok_or_else(|| format!("the field {field} holds {shape}"))?;
        fields.insert(field.clone(), held);
    }
    Ok(Said {
        unit,
        fields,
        ends: false,
    })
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
    let unit = sense.unit();
    let source = unit.source();
    let deepest = DEEPEST.iter().find(|(of, _)| *of == source);
    let Some((_, deepest)) = deepest else {
        return Err(format!(
            "a unit a node reads of itself opens with {CELLS} or {MACHINES}"
        ));
    };
    if unit.parts().len() > *deepest {
        return Err(format!(
            "{CELLS} holds nothing beneath a cell, {CELLS}/NODE/MACHINE/ADDRESS, and \
             {MACHINES} nothing beneath a machine, {MACHINES}/NODE/NAME"
        ));
    }
    if let Some(field) = sense.fields().find(|field| shape(source, field).is_none()) {
        let fields = fields(source).join(", ");
        return Err(format!(
            "{source} has no field {field}: its fields are {fields}"
        ));
    }
    for (field, values) in sense.terms() {
        // A count's term names digits, which its field holds as a
        // number is said, or a range of them; a time's, a time or a
        // range of times.
        let counts = COUNTS.contains(&(source, field));
        let times = TIMES.contains(&(source, field));
        let could = |value: &String| {
            let number = value.parse::<u64>().ok().map(Value::from);
            let held = |said| held(source, field, &said).is_some_and(|held| held == [&value[..]]);
            let said = [Some(Value::from(&value[..])), number];
            range::could(value, counts, times) || said.into_iter().flatten().any(held)
        };
        if let Some(shape) = shape(source, field).filter(|_| !values.iter().any(could)) {
            return Err(range::none_could(&field, &shape, values, counts || times));
        }
    }
    Ok(())
}

/// Whether a source the node keeps can ever answer `sense`, where its
/// source is one: `changes` as [`changes::answers`] says, and each one
/// it reads of itself as [`answers`] does; none for any other source.
#[must_use]
pub fn node_answers(sense: &Sense) -> Option<Result<(), String>> {
    let source = sense.unit().source();
    if source == changes::SOURCE {
        return Some(changes::answers(sense));
    }
    reads(source).then(|| answers(sense))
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
    let (kept, rest): (Vec<_>, Vec<_>) = asked
        .into_iter()
        .partition(|wanted| reads(wanted.sense.unit().source()));
    for wanted in kept {
        match answers(&wanted.sense) {
            Ok(()) => taken.push(wanted),
            Err(why) => refused.push(Refused::of_the_sense(wanted.id, why)),
        }
    }
    rest
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const CELL: &str = "cells/tern/skiff/AAAAAA";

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
        let cell = json!({"unit": CELL, "fields": {
            "state": "busy", "machine": "skiff", "quest": "QEST-1", "title": "Fix the build",
        }});
        let cell = said(&cell).expect("each field is one of the source's");
        assert_eq!(
            (cell.unit.to_string(), cell.ends),
            (CELL.to_owned(), false),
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
            ]),
            "a count is held as its digits, which a term names"
        );
    }

    // The node says these lines itself, so one out of shape is its own
    // fault: it is refused whole, naming the field and never the value.
    #[test]
    fn a_line_holding_anything_but_its_sources_fields_is_refused_whole() {
        for (line, why) in [
            (
                json!({"unit": CELL, "fields": {"state": "parked"}}),
                "the field state holds one of",
            ),
            (
                json!({"unit": CELL, "fields": {}, "ends": true}),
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
            (
                "machines/tern on=price",
                "machines has no field price: its fields are reach, lay, layhold, laywhy, system, \
                 harness, updated, revision, started, sessions, disk, workdisk",
            ),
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
        assert_eq!(
            said_by_receptor("changes"),
            Ok(()),
            "a receptor says changes"
        );
        for source in SOURCES {
            let refused = said_by_receptor(source).expect_err("no receptor's to say");
            assert!(refused.contains("no receptor's to say"), "{refused}");
        }
        let unit = |said: &str| Unit::parse(said).expect("a unit");
        assert_eq!(
            kept_by(&unit(CELL)),
            Some("tern"),
            "a cell is kept by the node it is under"
        );
        assert_eq!(
            kept_by(&unit("machines/wren")),
            Some("wren"),
            "every machine a node lists is kept by that node"
        );
        assert_eq!(
            kept_by(&unit("changes/tern/skiff")),
            None,
            "a change no node keeps"
        );
    }
}
