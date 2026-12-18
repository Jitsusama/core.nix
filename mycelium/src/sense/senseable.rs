//! What may be sensed on a machine, said to whoever asks: each source,
//! the shapes a unit of it takes, each field and what it holds, and
//! the units of the table open to the asker.
//!
//! A session learnt what it could sense from the words of the tool it
//! asked through, written by hand for each source, so a source new to
//! a machine was one no session knew of until those words were
//! written again. Here the node says it from what it holds: its own
//! sources, built into it, and each the person's table says
//! ([`Sources::described`](super::Sources::described)), in the
//! table's own words. So a source a table comes to say is one every
//! session of the machine can find, with nothing else changed.
//!
//! What is said opens nothing and tells nothing a refusal doesn't
//! already: a session is told only the rows of the table open to the
//! fence it is judged by, which it could learn a row at a time by
//! saying units of its own choosing ([`Open::nearest`]), and a source
//! the table says is described only where such a row is of it. The
//! person is told every row.
//!
//! A source built into the node has no table to say its shapes, so
//! each level of its units is said by the capitals the pages write it
//! in, as `HOST`, and a field that holds a name, or a list of them,
//! says `name` or `names`.

use serde_json::{Map, Value, json};

use super::{Open, Unit, changes, kept};
use crate::declared::Kind;

/// What the source `changes` is, for a session that reads it here.
const CHANGES_ABOUT: &str = "A change under review, such as a pull request, as a reader of its \
                             host last read it. changes/HOST/OWNER/NAME/NUMBER is one change and \
                             changes/HOST/OWNER/NAME every open change of a repository; HOST is \
                             the word this machine's table gives the host.";

/// What each field of `changes` holds that its name and kind don't
/// say.
const CHANGES_MEANS: [(&str, &str); 14] = [
    ("advice", "what an automated reviewer says of it"),
    ("checks", "how its checks stand, in one word"),
    ("comments", "how many comments were said on it"),
    ("conflicts", "whether it conflicts with what it merges into"),
    ("draft", "whether it is a draft"),
    (
        changes::FAILED,
        "the names of its failed checks, the first 20 as they sort, told only to a sense that \
         names this field",
    ),
    ("failing", "how many of its checks fail"),
    ("head", "the commit it stands at"),
    ("passing", "how many of its checks pass"),
    ("pending", "how many of its checks haven't ended"),
    (
        "queue",
        "where it stands in a merge queue; one ejected stays open",
    ),
    ("review", "how its review stands"),
    (
        "state",
        "whether it is open, merged or closed; it moves only as it merges or closes",
    ),
    ("threads", "how many of its threads stand unresolved"),
];

/// What `updated` of `changes` holds.
const CHANGES_UPDATED: (&str, &str) = ("updated", "when it last changed");

/// A source the node reads of itself, as it is said to whoever asks.
struct Kept {
    /// The source's name.
    source: &'static str,
    /// What it is and how its units are read.
    about: &'static str,
    /// The levels a unit of it goes through, each by the capitals the
    /// pages write it in.
    levels: &'static [&'static str],
    /// What each field of it holds, by the field's name.
    means: &'static [(&'static str, &'static str)],
}

/// What each source the node reads of itself is, and what its fields
/// hold.
const KEPT_SAID: [Kept; 2] = [
    Kept {
        source: kept::CELLS,
        about: "The sessions a node lists, from its own records. cells/NODE is every session \
                that node lists and cells/NODE/MACHINE/ADDRESS one.",
        levels: &["NODE", "MACHINE", "ADDRESS"],
        means: &[
            ("machine", "the machine it runs on"),
            ("quest", "the hypha it works on, where it says one"),
            ("state", "how its presence stands"),
            ("title", "its window's title, where it has one"),
        ],
    },
    Kept {
        source: kept::MACHINES,
        about: "The machines a node lists, from its own records. machines/NODE is every machine \
                that node lists and machines/NODE/NAME one.",
        levels: &["NODE", "NAME"],
        means: &[
            (
                "disk",
                "the hundredths in use of the disk its account's home is on",
            ),
            (
                "harness",
                "the commit the harness its sessions start under was built from",
            ),
            (
                "lay",
                "how its holds follow the harness laid for its sessions",
            ),
            ("layhold", "the hold that went first on that harness"),
            ("laywhy", "why its lay stopped"),
            ("reach", "how the node's links reach it"),
            (
                "revision",
                "the time of the commit its node's build was made from",
            ),
            ("sessions", "how many sessions on it are busy or idle"),
            ("started", "when its node started"),
            ("system", "the commit its system was built from"),
            ("updated", "when its last update ended"),
            (
                "workdisk",
                "the hundredths in use of the disk its node's data home is on",
            ),
        ],
    },
];

/// What may be sensed on the machine whose node goes by `node`, under
/// the table `open`, by an asker judged by `fence`, or by the person
/// where none is given: `fence`, the fence the rows were judged by,
/// and `sources`, each source by name with its `units`, its `fields`,
/// what it says of itself as `about` and `means`, and `open`, the
/// rows of the table open to the asker that are of it.
///
/// A source the node reads of itself is open to every asker, by its
/// node's name. `changes` and each source the table says are said
/// only where a row open to the asker is of them, and a row of a
/// source nothing says is said with its rows alone.
#[must_use]
pub fn senseable(open: &Open, fence: Option<Kind>, node: &str) -> Value {
    let mut sources = Map::new();
    for own in &KEPT_SAID {
        let rows = vec![json!(format!("{}/{node}", own.source))];
        sources.insert(own.source.to_owned(), said(kept_described(own), rows));
    }
    let mut rows: Vec<(&str, Vec<Value>)> = Vec::new();
    for row in open.rows(fence) {
        let row: &Unit = row;
        match rows.iter_mut().find(|(source, _)| *source == row.source()) {
            Some((_, of)) => of.push(json!(row.to_string())),
            None => rows.push((row.source(), vec![json!(row.to_string())])),
        }
    }
    for (source, rows) in rows {
        let described = if source == changes::SOURCE {
            changes_described()
        } else {
            open.sources().described(source).unwrap_or_default()
        };
        sources.insert(source.to_owned(), said(described, rows));
    }
    json!({"fence": fence, "sources": sources})
}

/// `described`, a source as it is said, with `rows`, the units of it
/// open to the asker.
fn said(mut described: Map<String, Value>, rows: Vec<Value>) -> Value {
    described.insert("open".to_owned(), Value::Array(rows));
    Value::Object(described)
}

/// A source said by its `units`, its `fields`, what it is `about` and
/// what each field `means`.
fn described(
    units: &[&[&str]],
    fields: Map<String, Value>,
    about: &str,
    means: &[(&str, &str)],
) -> Map<String, Value> {
    let means: Map<String, Value> = (means.iter())
        .map(|(field, sentence)| ((*field).to_owned(), json!(sentence)))
        .collect();
    let mut described = Map::new();
    described.insert("units".to_owned(), json!(units));
    described.insert("fields".to_owned(), Value::Object(fields));
    described.insert("about".to_owned(), json!(about));
    described.insert("means".to_owned(), Value::Object(means));
    described
}

/// The source `changes` as it is said: a repository's changes and one
/// change, and each field a line of it may hold.
fn changes_described() -> Map<String, Value> {
    let mut fields = Map::new();
    for (field, words) in changes::WORDS {
        fields.insert(field.to_owned(), json!(words));
    }
    for field in changes::COUNTS {
        fields.insert(field.to_owned(), json!("count"));
    }
    fields.insert("head".to_owned(), json!("hex"));
    fields.insert("updated".to_owned(), json!("time"));
    fields.insert(changes::FAILED.to_owned(), json!("names"));
    let means: Vec<(&str, &str)> = (CHANGES_MEANS.into_iter())
        .chain([CHANGES_UPDATED])
        .collect();
    described(
        &[
            &["HOST", "OWNER", "NAME"],
            &["HOST", "OWNER", "NAME", "NUMBER"],
        ],
        fields,
        CHANGES_ABOUT,
        &means,
    )
}

/// The source `own`, one the node reads of itself, as it is said:
/// each depth a unit of it may go to, and each field a line of it may
/// hold.
fn kept_described(own: &Kept) -> Map<String, Value> {
    let Kept {
        source,
        about,
        levels,
        means,
    } = *own;
    let mut fields = Map::new();
    for (_, field, words) in kept::WORDS.iter().filter(|(of, ..)| *of == source) {
        fields.insert((*field).to_owned(), json!(words));
    }
    let kinds: [(&[(&str, &str)], &str); 4] = [
        (&kept::NAMES, "name"),
        (&kept::COUNTS, "count"),
        (&kept::COMMITS, "hex"),
        (&kept::TIMES, "time"),
    ];
    for (held, kind) in kinds {
        for (_, field) in held.iter().filter(|(of, _)| *of == source) {
            fields.insert((*field).to_owned(), json!(kind));
        }
    }
    let units: Vec<&[&str]> = (1..=levels.len()).map(|deep| &levels[..deep]).collect();
    described(&units, fields, about, means)
}
