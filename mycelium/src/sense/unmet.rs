//! What the sessions of a machine want to sense and are refused,
//! counted by source and by field, said to whoever asks what may be
//! sensed there.
//!
//! A source came to a machine's table because somebody guessed it
//! would be wanted, and a session refused a sense was the only one to
//! know. Counted here, what is wanted and can't be had is read in one
//! place: a source no table says, by how many sessions want it; a unit
//! shut to the session that named it; a unit its source has no shape
//! for; and a field its source has none of. So a receptor grows to
//! what is asked of it.
//!
//! The counts are made as they are asked for, from the refused senses
//! the node holds as things stand, and nothing is kept between asks:
//! a sense given up is counted no longer.
//!
//! A source's name and a field's are words a session chose, said back
//! to every asker, a strictly fenced one too. Each is held to the
//! grammar a sense is read by, 1 to 16 lowercase letters, and at most
//! [`MOST_SOURCES`] sources and [`MOST_FIELDS`] fields of each are
//! said. No unit, value, address or session is.
//!
//! A strictly fenced session reads what a stranger wrote, so no word
//! of its choosing is said to anyone: its refused sense is counted
//! only where the node or its table says the source, and names no
//! field. One whose fence can't be told is counted as strictly fenced.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::{ON, Open, Sense, kept};

/// How many sources are said at the most: those most sessions want,
/// then as their names sort.
pub const MOST_SOURCES: usize = 16;

/// How many fields of one source are said at the most: those most
/// senses name, then as their names sort.
pub const MOST_FIELDS: usize = 16;

/// One sense that stands refused, as the node holds it.
#[derive(Debug, Clone, Copy)]
pub struct Refusal<'a> {
    /// The session it is held of.
    pub session: &'a str,
    /// What the sense said.
    pub said: &'a str,
    /// Whether its unit is shut to that session.
    pub shut: bool,
    /// Whether that session is strictly fenced, or its fence can't be
    /// told.
    pub strict: bool,
}

/// What is counted of one source.
#[derive(Default)]
struct Counted<'a> {
    /// The sessions a refused sense of it is held of.
    sessions: BTreeSet<&'a str>,
    /// Its senses refused since their unit is shut to their session.
    shut: u64,
    /// Its senses of a unit it can never answer.
    unshaped: u64,
    /// Each field a refused sense names that it has none of, with how
    /// many senses name it.
    fields: BTreeMap<String, u64>,
}

/// What is wanted and refused among `refused` under the table `open`:
/// each source by name with its `sessions`, `shut`, `unshaped` and
/// `fields`. None where nothing is counted.
///
/// A sense that can't be read as one names no source and is left out.
/// One refused since its unit is shut is counted as `shut` and never
/// as `unshaped`. A field is counted only where the source is one the
/// node or its table says, since nothing is known of another's. A
/// strictly fenced session's sense is left out where nothing says its
/// source, and adds no field where something does.
#[must_use]
pub fn unmet<'a>(refused: impl IntoIterator<Item = Refusal<'a>>, open: &Open) -> Option<Value> {
    let mut sources: BTreeMap<String, Counted<'a>> = BTreeMap::new();
    for Refusal {
        session,
        said,
        shut,
        strict,
    } in refused
    {
        let Ok(sense) = Sense::parse(said) else {
            continue;
        };
        let unit = sense.unit();
        let answered = answers(&unit.to_string(), open);
        if strict && answered.is_none() {
            continue;
        }
        let counted = sources.entry(unit.source().to_owned()).or_default();
        counted.sessions.insert(session);
        counted.shut += u64::from(shut);
        match answered {
            None => {}
            Some(false) => counted.unshaped += u64::from(!shut),
            Some(true) if strict => {}
            Some(true) => {
                let named: BTreeSet<&str> = sense.fields().collect();
                for field in named {
                    if answers(&format!("{unit} {ON}={field}"), open) == Some(false) {
                        *counted.fields.entry(field.to_owned()).or_default() += 1;
                    }
                }
            }
        }
    }
    let mut most: Vec<(String, Counted<'a>)> = sources.into_iter().collect();
    most.sort_by(|(one, a), (other, b)| {
        (b.sessions.len().cmp(&a.sessions.len())).then_with(|| one.cmp(other))
    });
    let said: Map<String, Value> = (most.into_iter().take(MOST_SOURCES))
        .map(|(source, counted)| (source, said(counted)))
        .collect();
    (!said.is_empty()).then_some(Value::Object(said))
}

/// Whether the source of `said`, a sense, could ever answer it: none
/// where it can't be read as a sense, as one too long is, or where its
/// source is one neither the node nor the table `open` says.
fn answers(said: &str, open: &Open) -> Option<bool> {
    let sense = Sense::parse(said).ok()?;
    let answered = kept::node_answers(&sense).or_else(|| open.sources().answers(&sense))?;
    Some(answered.is_ok())
}

/// One source as it is said, from what was `counted` of it.
fn said(counted: Counted<'_>) -> Value {
    let mut most: Vec<(String, u64)> = counted.fields.into_iter().collect();
    most.sort_by(|(one, a), (other, b)| b.cmp(a).then_with(|| one.cmp(other)));
    let fields: Map<String, Value> = (most.into_iter().take(MOST_FIELDS))
        .map(|(field, senses)| (field, json!(senses)))
        .collect();
    json!({
        "sessions": counted.sessions.len(),
        "shut": counted.shut,
        "unshaped": counted.unshaped,
        "fields": fields,
    })
}
