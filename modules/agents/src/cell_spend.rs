//! What spend-watch says one cell spent over a span, read once for the
//! cell's page, for its row in a list and for its drawer, so no two of
//! them say different amounts of one reading. Whether the collection read a day
//! at all is the rule a network's and a machine's page read
//! (`surveyed.rs`'s `spend_seen`); what it says of this cell is its
//! book of spans, or for today its book of days where that names a
//! session the spans don't.

use serde_json::Value;

use crate::inputs::Inputs;
use crate::survey::SpendSeen;
use crate::surveyed::spend_seen;

/// What a span of a cell's spend says, or what rebuilding its context
/// cost today (`rebuilt`), which is said the same three ways.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Span<'a> {
    /// The screen is shared: no amount is said, and none is.
    Hidden,
    /// Nothing read it: the collection read no day, or names no such
    /// session. Its spans hold only sessions that spent, this month or
    /// in the last seven days, on the machines whose logs it is brought,
    /// so nothing in it tells a cell that spent none from one it never
    /// read.
    Unread,
    /// As the watch words it, with no words for a span under a cent,
    /// and how much, to order by: the amount the book that said the
    /// words holds, so nothing where only the day's book said it, and
    /// never under nothing, which is where a lens orders the unread.
    Said(&'a str, f64),
}

/// The collection, where it read a day that may be shown.
pub fn read(inputs: &Inputs) -> Option<&Value> {
    seen(inputs.spend.as_ref(), inputs.sharing)
}

/// The same of the collection `spend`, for a reader that holds it and
/// whether the screen is shared apart from the rest it reads.
pub fn seen(spend: Option<&Value>, sharing: bool) -> Option<&Value> {
    spend.filter(|_| spend_seen(spend, sharing) == SpendSeen::Read)
}

/// What the watch says `session` spent over `period`, one of its spans'
/// names: `hour`, `today`, `week`, `month`.
pub fn span<'a>(inputs: &'a Inputs, session: &str, period: &str) -> Span<'a> {
    span_of(inputs.spend.as_ref(), inputs.sharing, session, period)
}

/// What `session` spent today where the watch says an amount of it, in
/// the watch's words, and how much to order by: what its row ends with
/// and its drawer's Spent Today says, and nothing wherever its page's
/// Today says none, unread or nothing at all.
pub fn amount<'a>(
    spend: Option<&'a Value>,
    sharing: bool,
    session: &str,
) -> Option<(&'a str, f64)> {
    match span_of(spend, sharing, session, "today") {
        Span::Said(said, dollars) if !said.is_empty() => Some((said, dollars)),
        _ => None,
    }
}

/// What the watch says rebuilding `session`'s context cost today, for
/// its page's Context Rebuilt and its drawer's alike. Its book of today
/// says it of each session that spent a cent today, in words, and in no
/// words where that came under a cent. Of a session that book doesn't
/// name nothing is read, whatever its spans say: one whose turns today
/// drew on a plan spent nothing and may have rebuilt all the same, and
/// one on a machine whose logs weren't brought today can't be told from
/// one at rest. Nothing orders by it, so its amount is nothing.
pub fn rebuilt<'a>(spend: Option<&'a Value>, sharing: bool, session: &str) -> Span<'a> {
    if sharing {
        return Span::Hidden;
    }
    let day = seen(spend, sharing).map(|watch| &watch["sessionsToday"][session]);
    match day.and_then(|day| day["rebuilt"].as_str()) {
        Some(said) => Span::Said(said, 0.0),
        None => Span::Unread,
    }
}

/// A span of the collection `spend`, held as `seen` takes it.
fn span_of<'a>(spend: Option<&'a Value>, sharing: bool, session: &str, period: &str) -> Span<'a> {
    if sharing {
        return Span::Hidden;
    }
    let Some(watch) = seen(spend, sharing) else {
        return Span::Unread;
    };
    let over = &watch["sessionsOver"][session][period];
    if let Some(said) = over["said"].as_str() {
        return Span::Said(said, over["dollars"].as_f64().unwrap_or(0.0).max(0.0));
    }
    // The words and the amount come from one book: a span with an
    // amount and no words orders nothing the day's book then says.
    let day = watch["sessions"][session].as_str();
    day.filter(|_| period == "today")
        .map_or(Span::Unread, |said| Span::Said(said, 0.0))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::contract;

    /// One cell's day, and whether the collection read one that may be
    /// shown.
    fn today(inputs: &Inputs) -> (Span<'_>, bool) {
        (span(inputs, "s-tide01", "today"), read(inputs).is_some())
    }

    // What every row is made knowing of a session's day was read out of
    // the day's book by a rule of its own, as a drawer's was.
    #[test]
    fn what_a_row_is_made_knowing_a_session_spent_is_the_amount_its_page_says() {
        let spent = |inputs: &Inputs, id: &str| inputs.knowing(0, |known| (known.spent)(id));
        let inputs = contract::inputs();
        let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!(null));
        assert_eq!(
            (
                spent(&inputs, "s-reef02"),
                spent(&inputs, "s-skif01"),
                spent(&spanless, "s-reef02"),
            ),
            (Some("$12".to_owned()), None, None),
            "the span's word where the day's book says another, none of a session the \
             watch doesn't name, and none of a day the file didn't read"
        );
    }

    #[test]
    fn a_span_is_said_only_of_a_day_read_and_a_session_the_watch_names() {
        let inputs = contract::inputs();
        assert_eq!(
            (
                span(&inputs, "s-tide01", "today"),
                span(&inputs, "s-tide01", "month"),
                span(&inputs, "s-skif01", "today"),
            ),
            (
                Span::Said("$7.88", 7.88),
                Span::Said("$1,040", 1040.0),
                Span::Unread
            ),
            "its spans as the watch words them, and nothing read of a session it doesn't name"
        );
        let days = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!({}));
        assert_eq!(
            (
                span(&days, "s-tide01", "today"),
                span(&days, "s-tide01", "week")
            ),
            (Span::Said("$7.88", 0.0), Span::Unread),
            "a session only the day's book names says its day, of no amount, and no other span"
        );
        let wordless = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOver"]["s-tide01"]["today"] = json!({"dollars": 9999.0});
            realm["spend"]["sessionsOver"]["s-kelp01"]["today"]["dollars"] = json!(-5.0);
        });
        assert_eq!(
            (today(&wordless).0, span(&wordless, "s-kelp01", "today")),
            (Span::Said("$7.88", 0.0), Span::Said("$3.00", 0.0)),
            "an amount orders only the words its own book said, and never from under nothing"
        );
        let mut shared = contract::inputs();
        shared.sharing = true;
        let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!(null));
        let mut held = contract::inputs();
        held.spend = Some(json!({"findings": [{"key": "held"}], "sessionsOver": {
            "s-tide01": {"today": {"said": "$9.00", "dollars": 9.0}}}}));
        let mut absent = contract::inputs();
        absent.spend = None;
        assert_eq!(
            [
                today(&shared),
                today(&spanless),
                today(&held),
                today(&absent)
            ],
            [
                (Span::Hidden, false),
                (Span::Unread, false),
                (Span::Unread, false),
                (Span::Unread, false)
            ],
            "shared, nothing is said; a file with no cut by session, a hold's and none at \
             all read no day, whatever else they hold"
        );
    }
}
