//! What a session's cell says of what it asks its person: the one line
//! it asks in, the whole text where its want says more, when what it
//! asks began, and what a person may answer it by from away from its
//! window.
//!
//! A want is a stranger's words, so the whole text is cleaned and held
//! to its bound here, where every cell is made, and what it is
//! answered by is read as a record keeps a want's ask
//! ([`crate::record::Ask`]), within that reading's bounds.
//!
//! A cell says what it is answered by only of a want the launcher
//! puts to its person with answers to pick from, so a page that draws
//! the map offers a person no answer the launcher would not: a
//! question or an approval, which a secret ask and a run that ended
//! blocked are not; one that does not only show something, as a look
//! asking nothing back does; one that says when it began, which its
//! id is made of; and one that offers at least one choice saying a
//! value. Neither of a want's marks is read, `held` or `answer`, as
//! the launcher's rule reads neither: the harness says no ask beside
//! a mark, so a want that bears one offers nothing here and nothing
//! there.

use serde::Serialize;
use serde_json::Value;

use crate::record::Ask;

/// The most characters of a cell's `asked`: what the harness sends, and
/// its own mark where it cut besides.
pub const ASKED_MOST: usize = 4096;

/// What a cut [`asked_whole`] makes ends in, so it reads as cut.
const ASKED_CUT: &str = " [...]";

/// The kinds of want a person answers by a pick or by words.
const ANSWERED: [&str; 2] = ["question", "approval"];

/// The one answer a look that asks nothing back offers, as the harness
/// says it: that it was seen.
const SEEN: &str = "seen";

/// What a session's cell says it asks its person. Each half is held
/// as a box, the two in less than one string, since ten thousand cells
/// are held at once and few ask: a cell that asks nothing pays for no
/// word it might have said.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Asking {
    /// What it asks, in its own words, and since when.
    #[serde(flatten)]
    pub said: Option<Box<Said>>,
    /// What a person answers it by, where it asks what one can answer
    /// from away from its window.
    #[serde(flatten)]
    pub answered_by: Option<Box<AnsweredBy>>,
}

/// What a session's want says of its ask: its words, and when it
/// began.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Said {
    /// What a session asks its person, in its own words. A cell's
    /// `doing` carries the same words for a session that asks, as the
    /// line a person reads; this is the ask alone, for a reader that
    /// draws it apart, so keep both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks: Option<Box<str>>,
    /// The whole text a session asks its person in, where its want says
    /// more than `asks`' one line: its paragraphs and lines kept, at most
    /// [`ASKED_MOST`] characters, so a reader can show the question whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Box<str>>,
    /// When what a session asks began, the instant as its want says it:
    /// when its ask first stood, where its person's words ended it and
    /// it was asked again, else its want's own start. A cell's `since`
    /// is its session's start, so a reader that says how long a person
    /// has been asked reads this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks_since: Option<Box<str>>,
}

impl Asking {
    /// What `session`'s record says it asks and, where `reached` says
    /// a steer reaches it, what it is answered by: a session out of
    /// reach asks as it did and is answered by nothing.
    pub(super) fn of(session: &Value, reached: bool) -> Self {
        let wants = &session["wants"];
        let said = Said {
            asks: wants["said"].as_str().map(Box::from),
            asked: (wants["asked"].as_str())
                .and_then(asked_whole)
                .map(String::into_boxed_str),
            asks_since: began(wants).map(Box::from),
        };
        Self {
            said: (said != Said::default()).then(|| Box::new(said)),
            answered_by: reached.then(|| AnsweredBy::of(wants)).flatten(),
        }
    }
}

/// When what `wants` asks began, as it says the instant: its
/// `firstSince`, where that is an instant and its `since` is none or a
/// later one, as the harness reads a first start, else its `since`.
/// None where neither is an instant.
fn began(wants: &Value) -> Option<&str> {
    let instant = |key: &str| {
        let said = wants[key].as_str()?;
        Some((said, said.parse::<jiff::Timestamp>().ok()?))
    };
    match (instant("firstSince"), instant("since")) {
        (Some((first, at)), Some((_, since))) if at < since => Some(first),
        (Some((first, _)), None) => Some(first),
        (_, since) => since.map(|(said, _)| said),
    }
}

/// What a person answers a session's ask by: what a steer that answers
/// it names, and what it may give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnsweredBy {
    /// The want, by the id its session knows it by: its kind and when
    /// it began, to the millisecond, `<kind>@<since>`.
    pub want: Box<str>,
    /// Which raising of the want its ask is, where its session names
    /// one: an answer that names it is taken only while it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raised: Option<u64>,
    /// The answers it offers, the one it recommends first and the rest
    /// in its order: one at the least.
    pub choices: Box<[Offered]>,
    /// That an answer in the person's own words is taken. Written out
    /// only where it is.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub other: bool,
}

/// One answer an ask offers: the value an answer gives, and what it
/// reads as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offered {
    /// What an answer that picks it gives.
    pub value: Box<str>,
    /// What it reads as: its value, where it says no label.
    pub label: Box<str>,
}

impl AnsweredBy {
    /// What a person answers `wants` by, a session record's, or none
    /// where the launcher would offer no answer to it, as this file's
    /// opening tells.
    fn of(wants: &Value) -> Option<Box<Self>> {
        let kind = wants["kind"].as_str()?;
        let ask = Ask::said(&wants["ask"]).filter(|_| ANSWERED.contains(&kind))?;
        let other = ask.allow_other == Some(true);
        let seen_alone = matches!(ask.choices.as_slice(), [only] if only.value == SEEN);
        if kind == "approval" && seen_alone && !other {
            return None;
        }
        let want = id_of(kind, wants["since"].as_str()?)?;
        let recommended = ask.recommended.as_deref().filter(|said| !said.is_empty());
        let offered = ask.choices.iter().filter(|choice| !choice.value.is_empty());
        let (first, rest): (Vec<_>, Vec<_>) = offered
            .map(|choice| {
                let label = choice.label.as_deref().filter(|label| !label.is_empty());
                Offered {
                    value: choice.value.as_str().into(),
                    label: label.unwrap_or(&choice.value).into(),
                }
            })
            .partition(|choice| Some(&*choice.value) == recommended);
        let choices: Box<[Offered]> = first.into_iter().chain(rest).collect();
        (!choices.is_empty()).then(|| {
            Box::new(Self {
                want: want.into(),
                raised: ask.raised,
                choices,
                other,
            })
        })
    }
}

/// The id a want of `kind` begun at `since` goes by, as the harness
/// makes one and the launcher makes it again: its kind and its start
/// in UTC to the millisecond, as JavaScript's `toISOString` writes a
/// time. None where `since` is no instant.
fn id_of(kind: &str, since: &str) -> Option<String> {
    let began: jiff::Timestamp = since.parse().ok()?;
    let at = began.to_zoned(jiff::tz::TimeZone::UTC).datetime();
    let (year, month, day) = (at.year(), at.month(), at.day());
    let (hour, minute, second) = (at.hour(), at.minute(), at.second());
    let millisecond = at.millisecond();
    Some(format!(
        "{kind}@{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z"
    ))
}

/// A want's whole question as a cell carries it: its lines and
/// paragraphs kept, each line or paragraph separator a line's end, a
/// carriage return gone, every other control character a space and each
/// mark turning text's direction gone, so it draws as lines of its own
/// and steers no terminal. Past [`ASKED_MOST`] characters it is cut,
/// ending in [`ASKED_CUT`]. None where nothing is left to read.
fn asked_whole(asked: &str) -> Option<String> {
    let kept: String = asked
        .chars()
        .filter(|each| *each != '\r' && !crate::forage::turns_direction(*each))
        .map(|each| match each {
            '\n' | '\u{2028}' | '\u{2029}' => '\n',
            each if each.is_control() => ' ',
            each => each,
        })
        .collect();
    let kept = kept.trim();
    if kept.is_empty() {
        return None;
    }
    if kept.chars().count() <= ASKED_MOST {
        return Some(kept.to_owned());
    }
    let fits = ASKED_MOST - ASKED_CUT.chars().count();
    let cut: String = kept.chars().take(fits).collect();
    Some(format!("{}{ASKED_CUT}", cut.trim_end()))
}
