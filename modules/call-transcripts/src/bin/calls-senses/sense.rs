//! What cells sense of Joel's calls: the lines calls-senses (main.rs)
//! hands the calls' reader for the units the realm's cells want, made
//! from the calls call-transcripts' daemon already holds. A cell waiting
//! on a call is told when it ended and its transcript stands, and when
//! its summary does, and reads the transcript itself once told, on the
//! machine that holds it.
//!
//! A unit is `calls/WORD/calls`, the calls whole, which `calls/WORD`
//! alone names too: `underway`, how many are being written down now,
//! `latest`, the call that ended last of those whose transcript stands,
//! by the stamp its own unit goes by, `ended`, when that one ended,
//! `sort`, which sort of call that one was, and `summed`, the call that
//! ended last of those summed up, by its stamp too.
//! Or it is one call, `calls/WORD/calls/STAMP`, STAMP the moment it
//! started as seconds, a dot and milliseconds, as the book keeps it:
//! `starts` and `ends`, its `sort`, and `state`, which is `on` until it
//! ends, `writing` until its transcript stands, `written` until its
//! summary does, `summed` after, and `gone` for one the book doesn't
//! hold. A call's `sort` is `meet` for one at a meeting of his calendar,
//! `tuple` for one with a person on Tuple and `other` for one with
//! neither, so a cell that works on one sort of call is told of no
//! other (`on=latest sort=tuple`). WORD
//! is the one word the machine gives its calls (home.nix's
//! `senseWord`); a unit of any other word or shape is read by nothing
//! here.
//!
//! Only times, a count, those words and the stamps leave: a line is
//! built from when a call started and ended, whether its transcript
//! and its summary stand and whether its record names a meeting or a
//! person at all, never which ([`Call`] reads nothing else of one), so
//! no title, person, folder or word said on a call is ever a field or a
//! line for the node. Nothing is kept between rounds: every field is
//! read off what the daemon holds now.

use serde_json::{Value, json};

/// The source, as its units open.
pub const SOURCE: &str = "calls";

/// The longest a stamp may be, as mycelium takes one.
const LONGEST_STAMP: usize = 30;

/// One call as the daemon's record tells it, of which only this is
/// read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    /// When it started and ended, in milliseconds since 1970.
    pub started: u64,
    pub ended: Option<u64>,
    /// Whether it is the call being written down now.
    pub recording: bool,
    /// Whether its transcript stands whole, and its summary.
    pub written: bool,
    pub summed: bool,
    /// Which sort of call it was.
    pub sort: Sort,
}

/// Which sort of call one was, as the book keys it: at a meeting of the
/// calendar, with a person on Tuple, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Meet,
    Tuple,
    Other,
}

impl Sort {
    /// The sort of the call `record` tells: a meeting's first, as the
    /// book keys a call that names both, then a person's.
    fn read(record: &Value) -> Self {
        let names = |field: &str| {
            record
                .get(field)
                .and_then(Value::as_str)
                .is_some_and(|said| !said.is_empty())
        };
        if names("event") {
            Self::Meet
        } else if names("person") {
            Self::Tuple
        } else {
            Self::Other
        }
    }

    /// The word a field says it as.
    fn word(self) -> &'static str {
        match self {
            Self::Meet => "meet",
            Self::Tuple => "tuple",
            Self::Other => "other",
        }
    }
}

impl Call {
    /// The call `record` tells, or none where it is no call or says no
    /// start. A transcript still being written doesn't stand, and a
    /// summary is one only where it says something.
    pub fn read(record: &Value) -> Option<Self> {
        if record.get("kind").and_then(Value::as_str) != Some("call") {
            return None;
        }
        let said = |field: &str| record.get(field).is_some_and(|value| !value.is_null());
        let yes = |field: &str| record.get(field).and_then(Value::as_bool) == Some(true);
        Some(Self {
            started: record.get("started").and_then(Value::as_u64)?,
            ended: record.get("ended").and_then(Value::as_u64),
            recording: yes("recording"),
            written: said("transcript") && !yes("transcribing"),
            summed: record
                .get("summary")
                .and_then(Value::as_str)
                .is_some_and(|summary| !summary.trim().is_empty()),
            sort: Sort::read(record),
        })
    }

    /// How it stands.
    fn state(&self) -> &'static str {
        match (self.ended, self.recording) {
            (None, _) | (_, true) => "on",
            _ if self.summed => "summed",
            _ if self.written => "written",
            _ => "writing",
        }
    }
}

/// What a unit asks of the calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The calls whole.
    Calls,
    /// One call, by when it started in milliseconds.
    Call(u64),
}

/// What `unit` asks of the calls the machine calls `word`, or none where
/// it is another's or names nothing read here.
pub fn wanted(unit: &str, word: &str) -> Option<Wanted> {
    let rest = unit.strip_prefix(SOURCE)?.strip_prefix('/')?;
    let rest = rest.strip_prefix(word)?;
    match rest.strip_prefix('/') {
        None if rest.is_empty() => Some(Wanted::Calls),
        Some("calls") => Some(Wanted::Calls),
        Some(tail) => started(tail.strip_prefix("calls/")?).map(Wanted::Call),
        None => None,
    }
}

/// The stamp a call started at `started` goes by: its seconds, a dot
/// and its milliseconds.
pub fn stamp(started: u64) -> String {
    format!("{}.{:03}", started / 1000, started % 1000)
}

/// When the call `stamp` names started, or none where it is no stamp
/// this would write.
fn started(stamp: &str) -> Option<u64> {
    let (seconds, millis) = stamp.split_once('.')?;
    let plain = |digits: &str| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    if stamp.len() > LONGEST_STAMP || !plain(seconds) || millis.len() != 3 || !plain(millis) {
        return None;
    }
    let started = seconds
        .parse::<u64>()
        .ok()?
        .checked_mul(1000)?
        .checked_add(millis.parse().ok()?)?;
    // Only the one spelling of a moment names a call, so `01.000` is
    // no second name for `1.000`.
    (self::stamp(started) == stamp).then_some(started)
}

/// `at`, milliseconds since 1970, as a field says a time: to the second,
/// in UTC, as mycelium takes one. None past the year 9999.
pub fn time(at: u64) -> Option<String> {
    let seconds = at / 1000;
    let days = seconds / 86_400;
    let within = seconds % 86_400;
    // The civil date of a day count, by the era of 400 years it falls
    // in (Howard Hinnant's `civil_from_days`), for days since 1970.
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let of_era = shifted % 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day_of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year <= 9999).then(|| {
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            within / 3600,
            within % 3600 / 60,
            within % 60
        )
    })
}

/// The lines for `units`, each said once in the order first wanted, of
/// the calls the machine calls `word`, from the `calls` the daemon holds.
pub fn lines(calls: &[Call], units: &[String], word: &str) -> Vec<Value> {
    let mut said: Vec<Wanted> = Vec::new();
    let mut lines = Vec::new();
    for unit in units {
        let Some(wanted) = wanted(unit, word) else {
            continue;
        };
        if said.contains(&wanted) {
            continue;
        }
        let (tail, fields) = match &wanted {
            Wanted::Calls => ("calls".to_owned(), whole(calls)),
            Wanted::Call(started) => (
                format!("calls/{}", stamp(*started)),
                calls
                    .iter()
                    .find(|call| call.started == *started)
                    .map_or_else(|| json!({"state": "gone"}), one),
            ),
        };
        lines.push(json!({"unit": format!("{SOURCE}/{word}/{tail}"), "fields": fields}));
        said.push(wanted);
    }
    lines
}

/// The calls' own fields.
fn whole(calls: &[Call]) -> Value {
    let underway = calls.iter().filter(|call| call.state() == "on").count();
    let mut fields = json!({"underway": underway});
    // The call that ended last of those `stands` holds for.
    let last = |stands: fn(&Call) -> bool| {
        calls
            .iter()
            .filter(|call| call.state() != "on" && stands(call))
            .max_by_key(|call| (call.ended, call.started))
    };
    if let Some(call) = last(|call| call.written) {
        fields["latest"] = json!(stamp(call.started));
        fields["sort"] = json!(call.sort.word());
        if let Some(ended) = call.ended.and_then(time) {
            fields["ended"] = json!(ended);
        }
    }
    if let Some(call) = last(|call| call.summed) {
        fields["summed"] = json!(stamp(call.started));
    }
    fields
}

/// One call's fields.
fn one(call: &Call) -> Value {
    let mut fields = json!({"state": call.state(), "sort": call.sort.word()});
    if let Some(starts) = time(call.started) {
        fields["starts"] = json!(starts);
    }
    if let Some(ends) = call.ended.and_then(time) {
        fields["ends"] = json!(ends);
    }
    fields
}

#[cfg(test)]
mod tests;
