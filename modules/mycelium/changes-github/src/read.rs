//! One reading: what GitHub says of each wanted unit, as the lines
//! sense-reader takes.
//!
//! A unit GitHub can't answer is refused on a line of its own, which
//! says why in this program's words. Once GitHub can't be asked, it
//! isn't asked again in the reading, and each unit still unasked is
//! refused, so a GitHub that is down costs one wait and not one a query.
//!
//! Each wanted unit is asked once, a change wanted beside its repository
//! by its number too, since a repository is answered with its open
//! changes alone; a change both answer is said once.
//!
//! A repository's changes that are no longer shown open are asked after
//! by number, and what is kept of each repository between readings says
//! which (open.rs). Only a repository GitHub says isn't there loses what
//! was kept of it: one refused for another reason or left unasked keeps
//! it for as long as that lasts, and one left out of the reading for a
//! day, so a change that ends meanwhile is still heard of.

use std::collections::BTreeSet;

use sense_reader::unit::Unit;
use serde_json::{Value, json};

use crate::asked::{Asked, Repository};
use crate::change::Change;
use crate::open::{Kept, Open, SAID_ENDED};
use crate::query::{PER_QUERY, query};

/// The most changes no longer shown open that are asked after for one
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

/// How a reading ended. sense-reader takes a program's lines only where
/// it ended well or as having failed, so a reading that GitHub answered
/// any of never ends as one that couldn't ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// Everything wanted was read.
    Whole,
    /// Something wasn't read, and what was is still to be taken.
    Short,
    /// GitHub couldn't be asked, and answered nothing.
    Unasked,
}

impl Reading {
    /// How it ended, with `unread` lines of its input naming no unit.
    pub fn ended(&self, unread: usize) -> Ended {
        match &self.unasked {
            Some(_) if self.answered == 0 => Ended::Unasked,
            // Cut short, if only in asking after what had ended.
            Some(_) => Ended::Short,
            None if self.refused + unread > 0 => Ended::Short,
            None => Ended::Whole,
        }
    }

    fn holds(&mut self, unit: &Unit, change: &Change) {
        self.lines.push(json!({
            "unit": unit.as_str(), "fields": change.fields, "ends": change.ended,
        }));
    }

    /// Says `change` as [`Reading::holds`] does, unless the reading has
    /// said `unit` already, as where a change is wanted by its number
    /// beside the repository that shows it.
    fn holds_once(&mut self, unit: &Unit, change: &Change) {
        if !self.said(unit) {
            self.holds(unit, change);
        }
    }

    /// Whether the reading has a line of `unit` already.
    fn said(&self, unit: &Unit) -> bool {
        self.lines.iter().any(|line| line["unit"] == unit.as_str())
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
    /// It answered nothing of the unit, and why; `gone` where it said the
    /// unit isn't there, rather than that it couldn't be read this time.
    Refused {
        why: String,
        gone: bool,
    },
    Unasked,
}

/// One change asked after by its number, since its repository no longer
/// shows it open.
struct After {
    /// The change's own unit.
    unit: Unit,
    asked: Asked,
    /// Its repository's unit, which what is kept of it goes by.
    repository: Unit,
    number: u64,
    /// How many more readings it was to be said in, where it had ended
    /// by an earlier one; none where it was last seen open.
    more: Option<u8>,
}

/// Reads `wanted` by asking GitHub with `ask`, which answers a query
/// with GitHub's whole answer or why there is none. `open` is what the
/// last reading kept, and is left as what this one keeps.
pub fn read(
    wanted: Vec<Unit>,
    open: &mut Open,
    ask: &mut dyn FnMut(&str) -> Result<Value, String>,
) -> Reading {
    let mut reading = Reading::default();
    let mut asking = Vec::new();
    // Each once, a repository before the changes wanted beside it.
    let wanted: BTreeSet<Unit> = wanted.into_iter().collect();
    for unit in wanted {
        match Asked::of(&unit) {
            Ok(asked) => asking.push((unit, asked)),
            Err(why) => reading.refuses(&unit, why),
        }
    }
    let mut seen = Open::default();
    let mut after = Vec::new();
    for ((unit, asked), said) in asking.iter().zip(answers(&asking, ask, &mut reading)) {
        let was = open.kept(unit.as_str());
        match (asked, said) {
            // A change its repository has answered needs no more said.
            (Asked::Change(..), Said::Refused { .. } | Said::Unasked) if reading.said(unit) => {
                reading.answered += 1;
            }
            (_, Said::Refused { why, gone }) => {
                reading.refuses(unit, &why);
                // It is still wanted, so what was kept stays for however
                // long GitHub refuses it.
                if !gone {
                    seen.put(unit.as_str(), was);
                }
            }
            (_, Said::Unasked) => {
                reading.refuses(unit, UNASKED);
                seen.put(unit.as_str(), was);
            }
            (Asked::Change(..), Said::Changes(changes)) => {
                reading.answered += 1;
                for change in changes {
                    reading.holds_once(unit, &change);
                }
            }
            (Asked::Open(repository), Said::Changes(changes)) => {
                reading.answered += 1;
                after.extend(unshown(unit, repository, &changes, &was, &mut seen));
                for change in changes {
                    if let Some(beneath) = beneath(unit, change.number) {
                        reading.holds(&beneath, &change);
                    }
                }
            }
        }
    }
    let again: Vec<(Unit, Asked)> = after
        .iter()
        .map(|after| (after.unit.clone(), after.asked.clone()))
        .collect();
    for (after, said) in after.iter().zip(answers(&again, ask, &mut reading)) {
        asked_after(after, said, &mut reading, &mut seen);
    }
    // A repository this reading wasn't asked of keeps what it had, for
    // a while.
    let asked: BTreeSet<&str> = asking.iter().map(|(unit, _)| unit.as_str()).collect();
    for repository in open.repositories() {
        if !asked.contains(repository) {
            seen.unread(repository, open.kept(repository));
        }
    }
    *open = seen;
    reading
}

/// The changes of `repository`, whose unit is `unit`, to ask after by
/// number: each that `was` kept and `shown`, the changes it now shows
/// open, doesn't hold. `seen` is left keeping those shown, what a
/// reading has no room to ask after as it was, and whose turn is next.
fn unshown(
    unit: &Unit,
    repository: &Repository,
    shown: &[Change],
    was: &Kept,
    seen: &mut Open,
) -> Vec<After> {
    let now: BTreeSet<u64> = shown.iter().map(|change| change.number).collect();
    let unshown = |number: &u64| !now.contains(number);
    // Those said ended already come first: each leaves in a few
    // readings, and would never if it waited behind the open ones.
    let ended = was.ended.iter().rev();
    let ended = ended.map(|(number, more)| (*number, Some(*more)));
    // The open ones take turns, the newest first, which are the
    // likeliest just ended, on from where the last reading stopped and
    // round again.
    let reached = was.reached.unwrap_or(u64::MAX);
    let open = || was.open.iter().rev().copied().filter(unshown);
    let on = open().filter(|number| *number < reached);
    let round = open().filter(|number| *number >= reached);
    let mut waiting = ended
        .filter(|(number, _)| unshown(number))
        .chain(on.chain(round).map(|number| (number, None)));
    let after: Vec<After> = waiting
        .by_ref()
        .take(MOST_ENDED)
        .filter_map(|(number, more)| {
            Some(After {
                unit: beneath(unit, number)?,
                asked: Asked::Change(repository.clone(), number),
                repository: unit.clone(),
                number,
                more,
            })
        })
        .collect();
    seen.add(unit.as_str(), now.iter().copied());
    let mut left = false;
    for (number, more) in waiting {
        left |= more.is_none();
        keep(seen, unit, number, more);
    }
    // With every open one asked after, the next reading starts afresh.
    let last = after.iter().rev().find(|after| after.more.is_none());
    let reached = last.map(|after| after.number).or(was.reached);
    seen.turn(unit.as_str(), reached.filter(|_| left));
    after
}

/// Takes what GitHub `said` of a change asked `after` by number: its
/// line into `reading`, and into `seen` whether it is asked after again.
fn asked_after(after: &After, said: Said, reading: &mut Reading, seen: &mut Open) {
    let After {
        unit,
        repository,
        number,
        more,
        ..
    } = after;
    match said {
        Said::Changes(changes) => {
            for change in changes {
                reading.holds_once(unit, &change);
                if change.ended {
                    let more = more.unwrap_or(SAID_ENDED).saturating_sub(1);
                    seen.ended(repository.as_str(), *number, more);
                } else {
                    seen.add(repository.as_str(), [*number]);
                }
            }
        }
        // It is asked after again at the next reading.
        Said::Unasked => keep(seen, repository, *number, *more),
        // A change GitHub no longer shows has nothing left to say.
        Said::Refused { gone: true, .. } => {}
        // One GitHub couldn't read this time is asked after again: for as
        // long as it takes where it was last seen open, and no longer
        // than an ended one is said where it had ended.
        Said::Refused { gone: false, .. } => {
            let more = more.map(|more| more.saturating_sub(1));
            keep(seen, repository, *number, more);
        }
    }
}

/// Keeps `number` of `repository` in `seen` as it was: open where `more`
/// is none, and ended with that many readings more to be said in
/// otherwise.
fn keep(seen: &mut Open, repository: &Unit, number: u64, more: Option<u8>) {
    match more {
        None => seen.add(repository.as_str(), [number]),
        Some(more) => seen.ended(repository.as_str(), number, more),
    }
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
///
/// An error on the unit itself refuses it. One within a change leaves
/// unsaid what GitHub erred on, or the change unread where GitHub then
/// answers none of it, and the rest of the unit is still read. GitHub
/// answers what it erred on as nothing, which of a queue, a review or
/// checks would read as there being none, so what it erred on is taken
/// out of the change before it is read.
fn said(answer: &Value, at: usize, asked: &Asked) -> Said {
    let alias = format!("u{at}");
    let errors: Vec<&Value> = answer["errors"]
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .filter(|error| error["path"][0] == alias.as_str())
                .collect()
        })
        .unwrap_or_default();
    let refused = |error: &Value, gone: bool| Said::Refused {
        why: match kind(error) {
            "NOT_FOUND" => "not there, or not readable here".to_owned(),
            kind => format!("GitHub answered {kind}"),
        },
        gone,
    };
    if let Some(error) = errors.iter().find(|error| of_the_unit(&error["path"])) {
        return refused(error, kind(error) == "NOT_FOUND");
    }
    let repository = &answer["data"][&alias];
    let changes = match asked {
        Asked::Open(_) => repository["pullRequests"]["nodes"].as_array().map(|nodes| {
            let read = |(at, node)| Change::read(&without(node, &erred(&errors, Some(at))));
            nodes.iter().enumerate().filter_map(read).collect()
        }),
        Asked::Change(_, number) => {
            Change::read(&without(&repository["pullRequest"], &erred(&errors, None)))
                .filter(|change| change.number == *number)
                .map(|change| vec![change])
        }
    };
    match (changes, errors.first()) {
        (Some(changes), _) => Said::Changes(changes),
        (None, Some(error)) => refused(error, false),
        (None, None) => Said::Refused {
            why: "GitHub said nothing of it".to_owned(),
            gone: false,
        },
    }
}

/// What of one change GitHub erred on, by the name its answer gives it:
/// of the change at `place` among a repository's, or of the one change
/// asked by number where there is no place.
fn erred<'a>(errors: &[&'a Value], place: Option<usize>) -> Vec<&'a str> {
    let within = |error: &&'a Value| {
        let path = error["path"].as_array()?;
        let erred = match (place, path.get(1)?.as_str()?) {
            (None, "pullRequest") => path.get(2)?,
            (Some(place), "pullRequests") => {
                let at = usize::try_from(path.get(3)?.as_u64()?).ok()?;
                (path.get(2)? == "nodes" && at == place).then_some(path.get(4)?)?
            }
            _ => return None,
        };
        erred.as_str()
    };
    errors.iter().filter_map(within).collect()
}

/// A change's `node` without what GitHub `erred` on.
fn without(node: &Value, erred: &[&str]) -> Value {
    let mut node = node.clone();
    if let Some(held) = node.as_object_mut() {
        held.retain(|name, _| !erred.contains(&name.as_str()));
    }
    node
}

/// Whether an error's `path` is of a unit itself, its repository or the
/// change or changes asked of it, rather than of something within a
/// change.
fn of_the_unit(path: &Value) -> bool {
    match path.as_array().map(Vec::as_slice) {
        Some([_]) => true,
        Some([_, field]) => field == "pullRequest" || field == "pullRequests",
        _ => false,
    }
}
