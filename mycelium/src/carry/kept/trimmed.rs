//! A machine's record of carries trimmed to the lines a reader of it
//! still reads. Every reader reads the record whole, so a trim is
//! the one thing that bounds what a look at it costs. A trim keeps,
//! whole and in the record's order, each line of a carry ordered as
//! far back as settling looks, of the newest carry of each session
//! and its newest from this machine, and of a failed carry owed a
//! start; a line of the node's own stands with the carry it names
//! and goes with it, and one that names no carry of the record
//! stands as long as settling looks. Every other line goes, each
//! that doesn't read among them. What stands grows by a carry a
//! session ever carried, and by nothing else.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::{Kept, carries, lines, untold};
use crate::carry::ordered::keeps;
use crate::carry::settle;

/// What a trim did to a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trimmed {
    /// The lines the record held, as written.
    pub all: usize,
    /// The lines of it that stand.
    pub stand: usize,
}

/// A carry's own line as a trim reads it: its id as every reader
/// makes it, its session, when it was ordered, and whether it was
/// carried from the machine that trims.
struct Carry<'a> {
    /// Its session's id and when it was ordered, as its line says.
    id: String,
    /// Its session.
    session: &'a str,
    /// When it was ordered.
    at: jiff::Timestamp,
    /// Whether it went from the machine that trims.
    from_here: bool,
}

/// The carry `line` is the line of, read from `machine`; none where
/// it is no carry's line, as one of the node's own isn't.
fn carry<'a>(line: &'a Value, machine: &str) -> Option<Carry<'a>> {
    let said = line.get("at").and_then(Value::as_str)?;
    let session = line.get("session").and_then(Value::as_str)?;
    Some(Carry {
        id: format!("{session}:{said}"),
        session,
        at: said.parse().ok()?,
        from_here: line.get("from").and_then(Value::as_str) == Some(machine),
    })
}

/// The ids of the carries among `read` whose lines a trim on
/// `machine` keeps, and the ids of every carry among them: one
/// ordered since `since`, the newest of its session, the newest of
/// its session from `machine`, and one owed a start
/// ([`untold::owed`]).
fn kept_of(
    read: &[Value],
    machine: &str,
    since: jiff::Timestamp,
) -> (HashSet<String>, HashSet<String>) {
    let found: Vec<Carry<'_>> = (read.iter().filter_map(|line| carry(line, machine))).collect();
    let mut newest: HashMap<(&str, bool), &Carry<'_>> = HashMap::new();
    for one in &found {
        for from_here in [false, one.from_here] {
            let held = newest.entry((one.session, from_here)).or_insert(one);
            if one.at > held.at {
                *held = one;
            }
        }
    }
    let mut kept: HashSet<String> = newest.into_values().map(|one| one.id.clone()).collect();
    kept.extend(
        found
            .iter()
            .filter(|one| one.at >= since)
            .map(|one| one.id.clone()),
    );
    kept.extend(untold::owed(read).into_keys());
    (kept, found.into_iter().map(|one| one.id).collect())
}

/// Whether `line` stands after a trim on `machine` that keeps the
/// carries `kept` of `all` the record holds: a carry's line where
/// its carry is kept; a line of the node's own where it names a
/// kept carry, or names no carry of the record and was said since
/// `since`.
fn stands(
    line: &Value,
    (kept, all): (&HashSet<String>, &HashSet<String>),
    machine: &str,
    since: jiff::Timestamp,
) -> bool {
    if let Some(carry) = carry(line, machine) {
        return kept.contains(&carry.id);
    }
    let own = line.as_object().filter(|own| !own.contains_key("session"));
    let Some(own) = own else {
        return false;
    };
    let names = |ids: &HashSet<String>| {
        let mut said = own.values().filter_map(Value::as_str);
        said.any(|said| ids.contains(said))
    };
    if names(kept) {
        return true;
    }
    let said = own.get("said").and_then(Value::as_str);
    let said = said.and_then(|said| said.parse::<jiff::Timestamp>().ok());
    !names(all) && said.is_some_and(|said| said >= since)
}

/// The text of `line`, a line as written, and what it reads as;
/// none of one that is no whole text or doesn't read.
fn read<'a>(line: &&'a [u8]) -> Option<(&'a str, Value)> {
    let text = std::str::from_utf8(line).ok()?;
    Some((text, serde_json::from_str(text).ok()?))
}

/// Trims `file`, the record of carries of `machine`'s node, where it
/// holds more than `past` lines as written, and says what it did;
/// none where it holds no more, or isn't there. It holds the lock
/// every line kept in a record is written under
/// ([`keeps::holding`]), reads the record, shuts it to other
/// accounts as a line kept does, and puts what stands in its place
/// whole ([`settle::put_whole`]), so a reader sees the record as it
/// was or as it stands, never a part.
///
/// # Errors
///
/// When the record can't be read, or what stands can't be written
/// beside it and moved into its place; the record then stands as it
/// was.
pub fn trim(file: &Path, machine: &str, past: usize) -> io::Result<Option<Trimmed>> {
    let _keeping = keeps::holding();
    let held = lines::held(file)?;
    let written = lines::written(&held);
    if written.len() <= past {
        return Ok(None);
    }
    let now = jiff::Timestamp::now();
    let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
    let (texts, read): (Vec<&str>, Vec<Value>) = written.iter().filter_map(read).unzip();
    let (kept, all) = kept_of(&read, machine, since);
    let standing = |(_, line): &(&&str, &Value)| stands(line, (&kept, &all), machine, since);
    let standing: Vec<&str> = (texts.iter().zip(&read).filter(standing))
        .map(|(text, _)| *text)
        .collect();
    let whole: String = standing.iter().flat_map(|line| [*line, "\n"]).collect();
    keeps::shut_to_others(&File::open(file)?);
    settle::put_whole(file, whole.as_bytes())?;
    Ok(Some(Trimmed {
        all: written.len(),
        stand: standing.len(),
    }))
}

/// The carries `file` keeps that were ordered since `since`, as
/// [`super::read`] reads them, and how many lines the record holds
/// as written: for a look that trims a record its own read finds
/// long, and reads no record a second time to know.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn read_counting(file: &Path, since: jiff::Timestamp) -> io::Result<(Vec<Kept>, usize)> {
    let held = lines::held(file)?;
    let lines = lines::written(&held).len();
    Ok((carries(lines::that_read(&held), since), lines))
}
