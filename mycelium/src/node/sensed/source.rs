//! How the tray reads each source: the node's own `changes` by what is
//! built in, and any other by the machine's table of senses
//! ([`Sources`](crate::sense::Sources)), where it says that source.

use serde_json::{Value, json};

use super::{MOST_UNITS, Tray};
use crate::sense::changes::{self, Fields, Said};
use crate::sense::{Open, Sense, Sources, Unit};

/// The most units held at once of the sources a table says, all of
/// them together and beside the changes: half what changes may hold.
/// A said source's units never end and its reader is another
/// program's, so they are counted apart, and neither a reader that
/// says much nor a busy day of changes takes the other's room.
pub(super) const MOST_SAID: usize = MOST_UNITS / 2;

/// What a cell refused a source is told to do of it: a source is said
/// by the file this node is started with alone, never by an ask nor by
/// the person's hand, so its cell says so to its orchestrator.
const SAID_BY: &str = "no ask of a cell says one; a source is said in this node's table of \
                       senses, a file it is started with, and that isn't the person's to do \
                       by hand: tell your orchestrator, as a finding, naming the source asked";

impl Tray {
    /// Whether the table the node read as it started says `source`;
    /// not until it has read it.
    pub(in crate::node) fn says(&self, source: &str) -> bool {
        self.open
            .get()
            .is_some_and(|open| open.sources().says(source))
    }

    /// Whether the node has read its table, after which what it says
    /// stands for as long as the node runs.
    pub(in crate::node) fn is_opened(&self) -> bool {
        self.open.get().is_some()
    }
}

/// How the lines of one source are read.
pub(super) enum Reads<'a> {
    /// As the node's own source, `changes`.
    Changes,
    /// As the table says the source so named.
    Said(&'a Sources, &'a str),
}

impl<'a> Reads<'a> {
    /// How lines of `source` are read under `open`, the table the node
    /// read as it started, none where it has taken none.
    ///
    /// # Errors
    ///
    /// When `source` is neither `changes` nor one the table says. A
    /// node whose table says no source answers as one built before a
    /// table could say any, word for word, and one that hasn't read
    /// its table yet says that first, so a reader told so knows to
    /// say it again.
    pub(super) fn of(source: &'a str, open: Option<&'a Open>) -> Result<Self, String> {
        if source == changes::SOURCE {
            return Ok(Self::Changes);
        }
        let said = open.map(Open::sources);
        if let Some(table) = said.filter(|said| said.says(source)) {
            return Ok(Self::Said(table, source));
        }
        let own = changes::SOURCE;
        let alone = format!("this node keeps what a receptor finds of {own} alone");
        Err(match said {
            None => format!(
                "this node has yet to read its table of senses, and until then {alone}: say it \
                 again once the table is read, and if the table doesn't say its source, \
                 {SAID_BY}"
            ),
            Some(said) if *said == Sources::default() => format!("{alone}: {SAID_BY}"),
            Some(_) => format!(
                "this node keeps what a receptor finds of {own} and of each source its table of \
                 senses says: {SAID_BY}"
            ),
        })
    }

    /// How many more units of this source may be held beside `held`,
    /// every unit the tray holds: changes are counted against
    /// [`MOST_UNITS`], and the units of every source a table says,
    /// together, against [`MOST_SAID`].
    pub(super) fn room<'u>(&self, held: impl Iterator<Item = &'u Unit>) -> usize {
        let (own, most) = match self {
            Self::Changes => (true, MOST_UNITS),
            Self::Said(..) => (false, MOST_SAID),
        };
        let beside = held.filter(|unit| (unit.source() == changes::SOURCE) == own);
        most.saturating_sub(beside.count())
    }

    /// Why a unit of this source isn't kept where there is no
    /// [`room`](Self::room) for it.
    pub(super) fn full(&self) -> String {
        match self {
            Self::Changes => format!("{MOST_UNITS} changes are held, the most a node holds"),
            Self::Said(..) => format!(
                "{MOST_SAID} units of the sources its table says are held, the most a node \
                 holds of them"
            ),
        }
    }

    /// What `line` holds, read as one of this source.
    ///
    /// # Errors
    ///
    /// When the line is none of its source's, as [`changes::said`] and
    /// [`Sources::said`] say.
    pub(super) fn line(&self, line: &Value) -> Result<Said, String> {
        match self {
            Self::Changes => changes::said(line),
            Self::Said(table, source) => table.said(source, line),
        }
    }
}

/// The `fields` of `unit` as the cell holding `sense` is told them: a
/// change's as its source shows them ([`changes::shown`]), and those
/// of a source the table says whole, each being a kind's value.
pub(super) fn told_of(unit: &Unit, fields: &Fields, sense: &Sense) -> Fields {
    if unit.source() == changes::SOURCE {
        changes::shown(fields, sense)
    } else {
        fields.clone()
    }
}

/// The `fields` of `unit` as a record or the file at rest says them:
/// a list where the field holds one, as a change's failed checks do,
/// and otherwise its one value.
pub(super) fn shown(unit: &Unit, fields: &Fields) -> Value {
    let lists = unit.source() == changes::SOURCE;
    let shown = fields.iter().map(|(field, held)| {
        let value = if lists && field == changes::FAILED {
            json!(held)
        } else {
            json!(held.first())
        };
        (field.clone(), value)
    });
    Value::Object(shown.collect())
}
