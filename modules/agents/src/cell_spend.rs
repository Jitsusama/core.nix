//! What spend-watch says one cell spent over a span, read once for the
//! cell's page, for its row in a list and for its drawer, so no two of
//! them say different amounts of one reading. Whether the collection read a day
//! at all is the rule a network's and a machine's page read
//! (`surveyed.rs`'s `spend_seen`); what it says of this cell is its
//! book of spans, or for today its book of days where that names a
//! session the spans don't.

use std::collections::HashSet;

use serde_json::Value;

use crate::clock;
use crate::inputs::Inputs;
use crate::realm::Realm;
use crate::session::Session;
use crate::survey::SpendSeen;
use crate::surveyed::spend_seen;

/// What a book says it names the spenders of, for a cell it leaves out
/// to have spent nothing: the month, which a watch from before
/// 15 December doesn't say, and whose book named only the last seven
/// days' spenders.
const NAMED: &str = "month";

/// How long ago the watch's last whole read of the logs may have begun
/// (`logsReadAt`) for a cell begun before it to be trusted. The stamp
/// says a cell had spent nothing by then, and a later pass names what
/// it has spent since only if it reads that cell's log, so this is
/// how far behind a cell's spending its "none" may run. It is the
/// span a watch may go with no pass that worked and still be vouched
/// for: it beats no more once a pass is at work eleven minutes after
/// the last that worked, and is taken as running for two minutes
/// after its last beat (`spend_beat.rs`), and two more are a pass's
/// own length. A heartbeat vouches over a far older book just after a
/// suspend, and passes that keep passing over a log leave the stamp
/// to age, so the stamp's own age is weighed, on the wall's clock as
/// the stamp is written: a step back of that clock while no read is
/// whole can count a cell begun since the read as begun before it.
const STALE_MS: i64 = 15 * 60 * 1000;

/// When the cell of `presence` began, as its harness stamps it: a
/// conversation held in pi's host by when the host opened it, since
/// its owner is the host, which began long before; any other by its
/// own process's start.
fn began(presence: &Value) -> &Value {
    let hosted = &presence["hosted"];
    if matches!(hosted, Value::Null | Value::Bool(false)) {
        &presence["owner"]["startedAt"]
    } else {
        &hosted["openedAt"]
    }
}

/// What lets a cell the book leaves out be taken as having spent
/// nothing this month, where anything does: the book says it names
/// the month's spenders, a heartbeat vouches for its watch, and the
/// watch says when its last read that passed over no log began, not
/// long ago. A watch from before that word says no such moment, as
/// does one that has read no pass whole, and either is trusted of
/// nothing; the moment is text, so a number there is none.
#[derive(Debug, Clone, Copy)]
struct Trust<'a> {
    /// The machine the watch runs on, as the node names it: the one
    /// whose logs it surely reads.
    here: &'a str,
    /// When the read began that a cell must have begun before, in
    /// milliseconds since 1970.
    read_at: i64,
}

/// Why a collection earns no trust, as the vocabulary's word that says
/// it: what a sum short of a cell on the watch's own machine says as
/// its cause.
pub type Untrusted = &'static str;

/// No collection is held, or the node names no machine as its own.
const UNHELD: Untrusted = "agents:spend/noReading";

/// No heartbeat vouches for the watch.
const UNVOUCHED: Untrusted = "agents:spend/unvouched";

/// The book doesn't say it names the month's spenders.
const UNNAMED: Untrusted = "agents:spend/unnamed";

/// The watch says no read that passed over no log, as text.
const UNSTAMPED: Untrusted = "agents:spend/unstamped";

/// That read began over fifteen minutes ago, or ahead of now.
const STALE: Untrusted = "agents:spend/stale";

impl<'a> Trust<'a> {
    /// The trust `realm`'s collection earns, or why it earns none: the
    /// first cause that holds, in this order.
    fn of(realm: &Realm<'a>) -> Result<Self, Untrusted> {
        let inputs = realm.inputs;
        let spend = inputs.spend.as_ref().ok_or(UNHELD)?;
        let here = inputs.measured.here().map(|machine| &machine["name"]);
        let here = here.and_then(Value::as_str).ok_or(UNHELD)?;
        if !inputs.spend_watch.vouched() {
            return Err(UNVOUCHED);
        }
        if spend["sessionsOverNames"] != NAMED {
            return Err(UNNAMED);
        }
        let stamp = &spend["logsReadAt"];
        let read_at = stamp.is_string().then(|| clock::ms_of(stamp)).flatten();
        let read_at = read_at.ok_or(UNSTAMPED)?;
        let age = realm.now_ms.checked_sub(read_at);
        if age.is_some_and(|age| (0..=STALE_MS).contains(&age)) {
            Ok(Self { here, read_at })
        } else {
            Err(STALE)
        }
    }

    /// Whether `session`, which the book doesn't name, is one whose log
    /// the watch has surely read: it runs on the watch's own machine
    /// and began before that read did. The watch names the machines
    /// whose logs it looks at (`machinesRead`), which says where it
    /// looks and not that a brought log had arrived, so a cell on a
    /// machine it is brought the logs of is trusted of nothing. A
    /// session carried in brings its file
    /// (`mycelium/protocol/carrying-a-quest.md`), so the watch reads
    /// its month from the start.
    fn read(&self, session: Session) -> bool {
        let before = |began: &Value| clock::ms_of(began).is_some_and(|at| at < self.read_at);
        session.presence().map(began).is_some_and(before) && self.here == session.machine()
    }
}

/// The sessions of `realm` its collection is trusted to have left out
/// for having spent nothing this month, by pi's id for each, which is
/// what the book names a session by: an id every record that says it
/// earns the trust for, so one a cell elsewhere or a cell just begun
/// says too is trusted of nothing, nor is no id at all. It is the one
/// set a cell's own page and a month's sum over the cell both read, so
/// the two never say different things of one cell's month.
#[must_use]
pub fn quiet<'a>(realm: &Realm<'a>) -> HashSet<&'a str> {
    let Ok(trust) = Trust::of(realm) else {
        return HashSet::new();
    };
    let sessions = || realm.cells().iter().map(|cell| cell.session);
    let mut quiet: HashSet<&str> = sessions().map(Session::id).collect();
    for unread in sessions().filter(|session| !trust.read(*session)) {
        quiet.remove(unread.id());
    }
    quiet.remove("");
    quiet
}

/// Why `realm`'s collection is trusted of no cell it leaves out, where
/// it is of none.
#[must_use]
pub fn untrusted(realm: &Realm) -> Option<Untrusted> {
    Trust::of(realm).err()
}

/// Whether neither of `watch`'s books names `session`: its spans' nor
/// its day's. One the day's book names spent today, so a book of spans
/// that leaves it out is trusted of nothing about it.
#[must_use]
pub fn unnamed(watch: &Value, session: &str) -> bool {
    !watch["sessionsOver"][session].is_object() && watch["sessions"][session].is_null()
}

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
    /// read; what does is `quiet`, and a cell among them says none.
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
fn span<'a>(inputs: &'a Inputs, session: &str, period: &str) -> Span<'a> {
    span_of(inputs.spend.as_ref(), inputs.sharing, session, period)
}

/// What `session` spent over `period`, as its own page says it: what
/// the watch says, and none, in no words, of a session neither of its
/// books names that is `quiet`, among those a month's sum counts as
/// nothing.
pub fn over<'a>(inputs: &'a Inputs, quiet: bool, session: &str, period: &str) -> Span<'a> {
    let unnamed = || read(inputs).is_some_and(|watch| unnamed(watch, session));
    if quiet && unnamed() {
        return Span::Said("", 0.0);
    }
    span(inputs, session, period)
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
