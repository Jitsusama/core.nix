//! A range a term's value may say: `LEAST..MOST`, either end left
//! out, its ends included, so `70..` is 70 or more, `..70` is 70 or
//! fewer and `50..70` is 50 to 70.
//!
//! Only a field that holds a count or a time is held to a range, each
//! end written as that field holds a value: a count as its digits, a
//! time to the second. So a range is read from a value by its shape
//! alone, and a value whose ends are neither is no range but the
//! value it spells, as is one whose least is past its most. A field
//! that holds names keeps such a value as a name, and whether any
//! other field could be held to it is judged where senses are
//! answered ([`none_could`]).

use std::fmt;

/// The longest a time is read, in bytes: one with nine digits to its
/// second, though one is held with none.
const LONGEST_TIME: usize = 30;

/// What parts a range's least from its most.
const TO: &str = "..";

/// What a range is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    /// Counts, each where its number puts it.
    Counts,
    /// Times, each at its second.
    Times,
}

impl Of {
    /// Where `said` stands among its kind, where it is written as a
    /// field of that kind holds a value.
    fn at(self, said: &str) -> Option<i64> {
        match self {
            Self::Counts => count(said),
            Self::Times => second(said),
        }
    }
}

/// From a least to a most of one kind, either left out, ends included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Range {
    of: Of,
    least: Option<i64>,
    most: Option<i64>,
}

impl Range {
    /// The range `value` says, where it is shaped as one: two ends
    /// about `..`, not both left out, each a count or each a time as
    /// a field holds one, the least no later than the most.
    pub(super) fn said(value: &str) -> Option<Self> {
        let (least, most) = value.split_once(TO)?;
        [Of::Counts, Of::Times].into_iter().find_map(|of| {
            let end = |said: &str| match said {
                "" => Some(None),
                said => of.at(said).map(Some),
            };
            let (least, most) = (end(least)?, end(most)?);
            let ordered = least.zip(most).is_none_or(|(least, most)| least <= most);
            let sound = (least.is_some() || most.is_some()) && ordered;
            sound.then_some(Self { of, least, most })
        })
    }

    /// Whether `held`, a value as a field holds it, is within the
    /// range: a count for a range of counts, a time for one of times.
    pub(super) fn holds(&self, held: &str) -> bool {
        self.of.at(held).is_some_and(|at| {
            self.least.is_none_or(|least| least <= at) && self.most.is_none_or(|most| at <= most)
        })
    }
}

/// The count `said` is, where it is written as a field holds one:
/// its digits, below a thousand million, with no nought before them.
fn count(said: &str) -> Option<i64> {
    let digits = said.len() <= 9 && said.bytes().all(|each| each.is_ascii_digit());
    let count = said.parse::<i64>().ok().filter(|_| digits)?;
    (count.to_string() == said).then_some(count)
}

/// The second the time `said` is at, where it is written as a field
/// holds one: to the second, as `2026-12-04T19:00:00Z`.
fn second(said: &str) -> Option<i64> {
    let time = Some(said).filter(|time| time.len() <= LONGEST_TIME && time.ends_with('Z'))?;
    let time: jiff::Timestamp = time.parse().ok()?;
    let second = jiff::Timestamp::from_second(time.as_second()).ok()?;
    (second.to_string() == said).then(|| second.as_second())
}

/// Whether `value` is a range a field could be held to: one of counts
/// where the field holds a count (`counts`), one of times where it
/// holds a time (`times`).
pub(super) fn could(value: &str, counts: bool, times: bool) -> bool {
    Range::said(value).is_some_and(|range| match range.of {
        Of::Counts => counts,
        Of::Times => times,
    })
}

/// Why a term of `field`, which holds `holds`, is refused where none
/// of its `values` is one the field could hold: that only a count or
/// a time is held to a range, where a value is one and the field
/// holds neither (`ranged` says whether it holds either), and
/// otherwise that the term names none it could.
pub(super) fn none_could<'a>(
    field: &dyn fmt::Display,
    holds: &dyn fmt::Display,
    values: impl IntoIterator<Item = &'a String>,
    ranged: bool,
) -> String {
    let mut values = values.into_iter();
    if !ranged && values.any(|value| Range::said(value).is_some()) {
        return format!(
            "the field {field} holds {holds}, and only a count or a time is held to a range"
        );
    }
    format!("the field {field} holds {holds}, and its term names none it could")
}
