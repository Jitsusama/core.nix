//! One reading: what GitHub says of each wanted unit, as the lines
//! sense-reader takes.
//!
//! A unit GitHub can't answer is refused on a line of its own, which
//! says why in this program's words. Once GitHub can't be asked, it
//! isn't asked again in the reading, and each unit still unasked is
//! refused, so a GitHub that is down costs one wait and not one a query.

use std::collections::BTreeSet;

use sense_reader::unit::{Unit, cover};
use serde_json::{Value, json};

use crate::asked::Asked;
use crate::change::Change;
use crate::open::Open;
use crate::query::{PER_QUERY, query};

/// The most changes no longer open that are read once more for one
/// repository in a reading; the rest wait for the next.
const MOST_ENDED: usize = 50;

/// How a unit left unasked is refused.
const UNASKED: &str = "GitHub couldn't be asked";

/// What a reading gave.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reading {
    /// The lines for sense-reader, in the order they are said.
    pub lines: Vec<Value>,
    /// How many wanted units GitHub answered.
    pub answered: usize,
    /// How many it didn't, each refused on a line.
    pub refused: usize,
    /// Why GitHub couldn't be asked, where it couldn't.
    pub unasked: Option<String>,
}

impl Reading {
    fn holds(&mut self, unit: &Unit, change: &Change) {
        self.lines.push(json!({
            "unit": unit.as_str(), "fields": change.fields, "ends": change.ended,
        }));
    }

    fn refuses(&mut self, unit: &Unit, why: &str) {
        self.lines
            .push(json!({"unit": unit.as_str(), "refused": why}));
        self.refused += 1;
    }
}

/// What GitHub said of one unit.
enum Said {
    Changes(Vec<Change>),
    Refused(String),
    Unasked,
}

/// Reads `wanted` by asking GitHub with `ask`, which answers a query
/// with GitHub's whole answer or why there is none. `open` is what the
/// last reading saw open, and is left as what this one did.
pub fn read(
    wanted: Vec<Unit>,
    open: &mut Open,
    ask: &mut dyn FnMut(&str) -> Result<Value, String>,
) -> Reading {
    let mut reading = Reading::default();
    let mut asking = Vec::new();
    for unit in cover(wanted) {
        match Asked::of(&unit) {
            Ok(asked) => asking.push((unit, asked)),
            Err(why) => reading.refuses(&unit, why),
        }
    }
    let mut seen = Open::default();
    let mut ended = Vec::new();
    for ((unit, asked), said) in asking.iter().zip(answers(&asking, ask, &mut reading)) {
        let was = open.of(unit.as_str());
        match (asked, said) {
            (_, Said::Refused(why)) => reading.refuses(unit, &why),
            (_, Said::Unasked) => {
                reading.refuses(unit, UNASKED);
                seen.add(unit.as_str(), was);
            }
            (Asked::Change(..), Said::Changes(changes)) => {
                reading.answered += 1;
                for change in changes {
                    reading.holds(unit, &change);
                }
            }
            (Asked::Open(repository), Said::Changes(changes)) => {
                reading.answered += 1;
                let now: BTreeSet<u64> = changes.iter().map(|change| change.number).collect();
                // The newest first, which are the likeliest just ended.
                let mut gone = was
                    .iter()
                    .rev()
                    .copied()
                    .filter(|number| !now.contains(number));
                for number in gone.by_ref().take(MOST_ENDED) {
                    if let Some(beneath) = beneath(unit, number) {
                        ended.push((beneath, Asked::Change(repository.clone(), number), unit));
                    }
                }
                seen.add(unit.as_str(), now.iter().copied().chain(gone));
                for change in changes {
                    if let Some(beneath) = beneath(unit, change.number) {
                        reading.holds(&beneath, &change);
                    }
                }
            }
        }
    }
    let again: Vec<(Unit, Asked)> = ended
        .iter()
        .map(|(unit, asked, _)| (unit.clone(), asked.clone()))
        .collect();
    for ((unit, asked, repository), said) in ended.iter().zip(answers(&again, ask, &mut reading)) {
        match (asked, said) {
            (_, Said::Changes(changes)) => {
                for change in changes {
                    reading.holds(unit, &change);
                }
            }
            // It is asked again at the next reading.
            (Asked::Change(_, number), Said::Unasked) => seen.add(repository.as_str(), [*number]),
            // A change GitHub no longer shows has nothing left to say.
            _ => {}
        }
    }
    *open = seen;
    reading
}

/// The unit of the change `number` in the repository `unit` is of.
fn beneath(unit: &Unit, number: u64) -> Option<Unit> {
    Unit::parse(&format!("{}/{number}", unit.as_str()))
}

/// What GitHub says of each of `asking`, in their order, asked a few to
/// a query.
fn answers(
    asking: &[(Unit, Asked)],
    ask: &mut dyn FnMut(&str) -> Result<Value, String>,
    reading: &mut Reading,
) -> Vec<Said> {
    let mut all = Vec::new();
    for some in asking.chunks(PER_QUERY) {
        let asked: Vec<Asked> = some.iter().map(|(_, asked)| asked.clone()).collect();
        let answer = match &reading.unasked {
            Some(_) => None,
            None => ask(&query(&asked))
                .and_then(with_data)
                .map_err(|why| reading.unasked = Some(why))
                .ok(),
        };
        all.extend(asked.iter().enumerate().map(|(at, asked)| match &answer {
            Some(answer) => said(answer, at, asked),
            None => Said::Unasked,
        }));
    }
    all
}

/// An answer holding data, or the kind of error GitHub gave in its place.
fn with_data(answer: Value) -> Result<Value, String> {
    if answer["data"].is_object() {
        return Ok(answer);
    }
    let kind = kind(&answer["errors"][0]);
    Err(format!("GitHub answered no data, but {kind}"))
}

/// The kind of one of GitHub's errors, such as `NOT_FOUND`: its own
/// word where it is one of capitals, and never its message.
fn kind(error: &Value) -> &str {
    let plain = |kind: &&str| {
        !kind.is_empty()
            && kind.len() <= 40
            && kind
                .bytes()
                .all(|each| each.is_ascii_uppercase() || each == b'_')
    };
    error["type"]
        .as_str()
        .filter(plain)
        .unwrap_or("an error of no kind")
}

/// What `answer` says of the unit asked under the alias `u{at}`.
fn said(answer: &Value, at: usize, asked: &Asked) -> Said {
    let alias = format!("u{at}");
    let erred = answer["errors"].as_array().and_then(|errors| {
        errors
            .iter()
            .find(|error| error["path"][0] == alias.as_str())
    });
    if let Some(error) = erred {
        return Said::Refused(match kind(error) {
            "NOT_FOUND" => "not there, or not readable here".to_owned(),
            kind => format!("GitHub answered {kind}"),
        });
    }
    let repository = &answer["data"][&alias];
    let changes = match asked {
        Asked::Open(_) => repository["pullRequests"]["nodes"]
            .as_array()
            .map(|nodes| nodes.iter().filter_map(Change::read).collect()),
        Asked::Change(_, number) => Change::read(&repository["pullRequest"])
            .filter(|change| change.number == *number)
            .map(|change| vec![change]),
    };
    changes.map_or_else(
        || Said::Refused("GitHub said nothing of it".to_owned()),
        Said::Changes,
    )
}
