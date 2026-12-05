//! How the tray reads each source: the node's own `changes` by what is
//! built in, and any other by the machine's table of senses
//! ([`Sources`](crate::sense::Sources)), where it says that source.

use serde_json::{Value, json};

use crate::sense::changes::{self, Fields, Said};
use crate::sense::{Open, Sense, Sources, Unit};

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
    /// table could say any, word for word.
    pub(super) fn of(source: &'a str, open: Option<&'a Open>) -> Result<Self, String> {
        if source == changes::SOURCE {
            return Ok(Self::Changes);
        }
        let said = open.map(Open::sources);
        if let Some(table) = said.filter(|said| said.says(source)) {
            return Ok(Self::Said(table, source));
        }
        let own = changes::SOURCE;
        Err(if said.is_some_and(|said| *said != Sources::default()) {
            format!(
                "this node keeps what a receptor finds of {own} and of each source its table of \
                 senses says"
            )
        } else {
            format!("this node keeps what a receptor finds of {own} alone")
        })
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

/// Whether what rested of `unit`, holding `fields`, is kept under
/// `open`: a change always, having been read as a line of its source
/// is, and a unit of another source only where the table still says
/// that source and would take those fields of it.
pub(super) fn kept(open: &Open, unit: &Unit, fields: &Fields) -> bool {
    unit.source() == changes::SOURCE || open.sources().keeps(unit, fields)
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
