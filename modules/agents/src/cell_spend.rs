//! What spend-watch says one cell spent over a span, read once for the
//! cell's page, for its row in a list and for its drawer, so no two of
//! them say different amounts of one reading. Whether the collection read a day
//! at all is the rule a network's and a machine's page read
//! (`surveyed.rs`'s `spend_seen`); what it says of this cell is its
//! book of spans, or for today its book of days where that names a
//! session the spans don't.
//!
//! A cell is its address, and a session's id is not: the watch keeps a
//! book by session (`sessionsOver`) and one by quest (`questsOver`),
//! which sums a quest's own spend whatever ids spent it. A cell on its
//! own quest, one whose id ends in the cell's address, is read by that
//! quest where the book by quest names it (`Who`), and by its id
//! otherwise (B3QV1X's ruling, 2026-12-15). Read by its id, a cell whose
//! address an earlier id held says a floor over each span that id began
//! inside (`resumed`, `inside`): a watch from before the book by quest,
//! or a quest that book doesn't name.
//!
//! Where the watch says nothing of a cell's day, its row and its
//! drawer say what its own harness counts, as its page does (`today`).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ready_rows::money::{dollars, maybe_about};
use serde_json::Value;

use crate::clock;
use crate::inputs::Inputs;
use crate::own_cost;
use crate::realm::Realm;
use crate::session::Session;
use crate::survey::{NO_USAGE, SpendSeen};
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
    /// The trust the collection `inputs` hold earns at `now_ms`, or why
    /// it earns none: the first cause that holds, in this order.
    fn of(inputs: &'a Inputs, now_ms: i64) -> Result<Self, Untrusted> {
        let spend = inputs.spend.as_ref().ok_or(UNHELD)?;
        let here = inputs.measured.here().map(|machine| &machine["name"]);
        let here = here.and_then(Value::as_str).ok_or(UNHELD)?;
        if !inputs.spend_watch.vouched() {
            return Err(UNVOUCHED);
        }
        if spend["sessionsOverNames"] != NAMED {
            return Err(UNNAMED);
        }
        // The watch's status alone says it. Its collection said it too
        // until 15 December, and a watch that still does is of a build
        // older than this reader, which that build doesn't run beside.
        let stamp = inputs.spend_watch.logs_read_at();
        let read_at = stamp.and_then(clock::ms_of).ok_or(UNSTAMPED)?;
        let age = now_ms.checked_sub(read_at);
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
    quiet_of(realm.inputs, realm.now_ms)
}

/// The same of the sessions `inputs` hold at `now_ms`, for a reader
/// that is made of no realm, as the rows a realm is made knowing: each
/// record that says an address is a cell, as a realm takes them.
#[must_use]
pub fn quiet_of(inputs: &Inputs, now_ms: i64) -> HashSet<&str> {
    let Ok(trust) = Trust::of(inputs, now_ms) else {
        return HashSet::new();
    };
    let cells = || inputs.sessions.records().map(|(_, record)| Session(record));
    let sessions = || cells().filter(|session| !session.address().is_empty());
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
    Trust::of(realm.inputs, realm.now_ms).err()
}

/// Whether none of `watch`'s books names `who`: its spans' by quest or
/// by session, nor its day's. One the day's book names spent today, so
/// a book of spans that leaves it out is trusted of nothing about it.
#[must_use]
pub fn unnamed(watch: &Value, who: Who) -> bool {
    let (spans, day) = (&watch["sessionsOver"][who.id], &watch["sessions"][who.id]);
    !spans.is_object() && day.is_null()
}

/// Whether `who`, which no book of `watch`'s names, is read as having
/// spent nothing: its session is `quiet`, and where the watch keeps a
/// book by quest and the cell is on its own, that book too says it
/// names the month's spenders, as the book by session must.
#[must_use]
pub fn nothing(watch: &Value, who: Who, quiet: bool) -> bool {
    // Its own quest, under a watch that keeps a book by quest: none
    // only where that book says it names the month's spenders and
    // leaves the quest out. One it names spent, under some session.
    let own = who.quest.zip(watch.get("questsOver"));
    let none = own
        .is_none_or(|(quest, book)| watch["questsOverNames"] == NAMED && !book[quest].is_object());
    quiet && none && unnamed(watch, who)
}

/// The vocabulary's word for why a span is a floor of an address an
/// earlier id held: what that id spent isn't counted.
pub const EARLIER: &str = "agents:spend/earlier";

/// The sixty minutes the watch's last hour is, in milliseconds.
const HOUR_MS: i64 = 60 * 60 * 1000;

/// When the id of `session` began, where an earlier id held its address:
/// it is on its own quest, whose id ends in its address and holds the
/// day that address began, and that day is before the id's own, in UTC
/// and where Joel is alike, since nothing says which the quest's is.
///
/// It is an inference, and wrong three ways, each said in the contract.
/// A second id begun on the quest's own day is taken as the first, so
/// its spans say whole what is short of a day's spend at most. A quest
/// whose id holds no day, as one a presence names bare, is never read
/// as resumed. And a quest filed a day before its cell's first id began
/// reads as resumed, a floor of what is in truth the whole.
#[must_use]
pub fn resumed(session: Session) -> Option<i64> {
    let at = clock::stamped(session.id())?;
    let quest = session.quest();
    let rest = quest
        .strip_prefix("QEST-")
        .or_else(|| quest.strip_prefix("HYPH-"))?;
    let (day, address) = rest.split_once('-')?;
    let dated = day.len() == 8 && day.bytes().all(|digit| digit.is_ascii_digit());
    if !dated || !address.eq_ignore_ascii_case(session.address()) {
        return None;
    }
    let plain = |date: &str| date.replace('-', "");
    let (utc, local) = (plain(&clock::text_of(at)[..10]), plain(&clock::date_of(at)));
    // Where the C library can't say the day, UTC's alone is weighed.
    (day < utc.as_str() && (local.is_empty() || day < local.as_str())).then_some(at)
}

/// Each session of `realm` an earlier id held the address of, by pi's id
/// for it, with when that id began: what a sum over cells weighs.
#[must_use]
pub fn resumed_in<'a>(realm: &Realm<'a>) -> HashMap<&'a str, i64> {
    let sessions = realm.cells().iter().map(|cell| cell.session);
    sessions
        .filter_map(|session| Some((session.id(), resumed(session)?)))
        .collect()
}

/// Whom the watch's books name a cell by: pi's id for its session, and
/// its own quest where it is on one, by which the watch sums a cell's
/// spend whatever ids held its address.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Who<'a> {
    /// Pi's id for its session.
    pub id: &'a str,
    /// Its own quest: the one it is on, where that quest's id ends in
    /// its address. A cell on another's quest has none, and keeps its
    /// id's figure, so a helper's spend under another's quest is in
    /// that quest's cell's figure and in its own.
    pub quest: Option<&'a str>,
}

impl<'a> Who<'a> {
    /// The cell of `session`.
    #[must_use]
    pub fn of(session: Session<'a>) -> Self {
        let quest = session.quest();
        let own = quest.rsplit('-').next().unwrap_or(quest);
        let own = !quest.is_empty() && own.eq_ignore_ascii_case(session.address());
        Self {
            id: session.id(),
            quest: own.then_some(quest),
        }
    }

    /// A session known by pi's id alone, read by that.
    #[must_use]
    pub fn id(id: &'a str) -> Self {
        Self { id, quest: None }
    }

    /// Whether it is read by its own quest: `watch`'s book by quest
    /// names that, and a book of its by session names this session, so
    /// the watch surely reads its log. A quest named from an earlier
    /// session's log says nothing of a session whose log the watch is
    /// never brought.
    #[must_use]
    pub fn by_quest(self, watch: &Value) -> bool {
        let named = |quest| watch["questsOver"][quest].is_object();
        !unnamed(watch, self) && self.quest.is_some_and(named)
    }

    /// What `watch` says it spent over `period`: its quest's figure
    /// where the book by quest names that, else its id's.
    #[must_use]
    pub fn over(self, watch: &'a Value, period: &str) -> &'a Value {
        match self.quest.filter(|_| self.by_quest(watch)) {
            Some(quest) => &watch["questsOver"][quest][period],
            None => &watch["sessionsOver"][self.id][period],
        }
    }
}

/// Each session of `realm` on its own quest, by pi's id for it, with
/// that quest: what a sum over cells reads each by.
#[must_use]
pub fn own_in<'a>(realm: &Realm<'a>) -> HashMap<&'a str, &'a str> {
    let cells = realm.cells().iter().map(|cell| Who::of(cell.session));
    cells.filter_map(|who| Some((who.id, who.quest?))).collect()
}

/// The day a date falls on, counted from 1970's first.
fn day_of(date: &str) -> Option<i64> {
    let midnight = Value::from(format!("{date}T00:00:00Z"));
    clock::ms_of(&midnight).map(|ms| ms.div_euclid(24 * HOUR_MS))
}

/// Whether an id begun at `began` began inside the watch's span `period`
/// as it stands at `now_ms`: today, this week from Monday and this
/// month from its first, each where Joel is, and its last hour, which
/// it sums by the clock hour, so from the start of the clock hour
/// before this one. A date the C library can't say is taken as inside,
/// which says a floor. The spans are weighed at the daemon's moment and
/// not the one the book was written at, a pass behind at most.
#[must_use]
pub fn inside(began: i64, now_ms: i64, period: &str) -> bool {
    let (date, today) = (clock::date_of(began), clock::date_of(now_ms));
    match period {
        "hour" => began >= now_ms.div_euclid(HOUR_MS) * HOUR_MS - HOUR_MS,
        "today" => date >= today,
        "week" => day_of(&date)
            .zip(day_of(&today))
            .is_none_or(|(day, today)| {
                // 1970's first day was a Thursday, the week's fourth.
                day >= today - (today + 3).rem_euclid(7)
            }),
        "month" => date.get(..7) >= today.get(..7),
        _ => false,
    }
}

/// Whether the id of `session` began inside the span `period` after an
/// earlier one held its address: what the watch says of that id alone
/// is then short of the address's, as its runs are.
#[must_use]
pub fn began_inside(session: Session, now_ms: i64, period: &str) -> bool {
    resumed(session).is_some_and(|began| inside(began, now_ms, period))
}

/// The same of today, for a reader that holds today's date where Joel
/// is (`clock::date_of`) and no clock: the one rule `inside` weighs
/// today by.
#[must_use]
pub fn began_today(session: Session, today: &str) -> bool {
    resumed(session).is_some_and(|began| clock::date_of(began).as_str() >= today)
}

/// Whether the book by quest of the collection `spend` leaves the cell
/// of `session` to be read by its id.
fn by_id(spend: Option<&Value>, session: Session) -> bool {
    !spend.is_some_and(|watch| Who::of(session).by_quest(watch))
}

/// Whether what `spend` says the cell of `session` spent over `period`
/// is short of what its address spent: it is read by its id, an
/// earlier id held the address, and this one began inside the span.
#[must_use]
pub fn short(spend: Option<&Value>, session: Session, now_ms: i64, period: &str) -> bool {
    by_id(spend, session) && began_inside(session, now_ms, period)
}

/// The same of today, by today's date where Joel is.
#[must_use]
pub fn short_today(spend: Option<&Value>, session: Session, today: &str) -> bool {
    by_id(spend, session) && began_today(session, today)
}

/// An amount as a floor says it.
#[must_use]
pub fn floored(said: &str) -> String {
    format!("{said}+")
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
    /// The same, of a span the cell's id began inside after an earlier
    /// id held its address: a floor, and with no words no figure.
    Short(&'a str, f64),
}

impl Span<'_> {
    /// This, as a floor where `short` and it says anything.
    #[must_use]
    pub fn floor(self, short: bool) -> Self {
        match self {
            Span::Said(said, dollars) if short => Span::Short(said, dollars),
            other => other,
        }
    }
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

/// What the watch says `who` spent over `period`, one of its spans'
/// names: `hour`, `today`, `week`, `month`.
fn span<'a>(inputs: &'a Inputs, who: Who<'a>, period: &str) -> Span<'a> {
    span_of(inputs.spend.as_ref(), inputs.sharing, who, period)
}

/// What `who` spent over `period`, as its own page says it: what the
/// watch says, and none, in no words, of a cell no book of its names
/// whose session is `quiet`, among those a month's sum counts as
/// nothing (`nothing`).
pub fn over<'a>(inputs: &'a Inputs, quiet: bool, who: Who<'a>, period: &str) -> Span<'a> {
    if read(inputs).is_some_and(|watch| nothing(watch, who, quiet)) {
        return Span::Said("", 0.0);
    }
    span(inputs, who, period)
}

/// Whether the collection `spend` says nothing of `who` over
/// `period` as its own page reads it ([`over`]): no words of its
/// span, the day's book's among them, and no trust that a `quiet` one
/// spent nothing. Only then does the cell's own harness speak
/// (`own_cost.rs`), on its page and in a sum over it alike.
#[must_use]
pub fn unread(spend: Option<&Value>, who: Who, quiet: bool, period: &str) -> bool {
    let none = seen(spend, false).is_some_and(|watch| nothing(watch, who, quiet));
    !none && matches!(span_of(spend, false, who, period), Span::Unread)
}

/// What `who` spent today where the watch says an amount of it, in
/// the watch's words, and how much to order by: what its row ends with
/// and its drawer's Spent Today says, and nothing wherever its page's
/// Today says none, unread or nothing at all. A floor where `short`, as
/// its page says it of an id that began today (`short`).
pub fn amount<'a>(
    spend: Option<&'a Value>,
    sharing: bool,
    who: Who<'a>,
    short: bool,
) -> Option<(Cow<'a, str>, f64)> {
    match span_of(spend, sharing, who, "today") {
        Span::Said(said, dollars) if !said.is_empty() && short => {
            Some((Cow::Owned(floored(said)), dollars))
        }
        Span::Said(said, dollars) if !said.is_empty() => Some((Cow::Borrowed(said), dollars)),
        _ => None,
    }
}

/// What a cell's own harness says it used, and the moment its spans
/// are weighed at: what a reader of its day holds beside the watch's
/// collection.
#[derive(Debug, Clone, Copy)]
pub struct Harness<'a> {
    /// Its presence's `usage`, nothing where it says none.
    pub usage: &'a Value,
    /// Now, in milliseconds since 1970.
    pub now_ms: i64,
}

impl<'a> Harness<'a> {
    /// What `session`'s presence says it used, weighed at `now_ms`.
    #[must_use]
    pub fn of(session: Session<'a>, now_ms: i64) -> Self {
        let usage = session.presence().map_or(NO_USAGE, |said| &said["usage"]);
        Self { usage, now_ms }
    }
}

/// A floor of what a cell's own calls cost as its page says it, at
/// list price and so about: "about $6.42+".
#[must_use]
pub fn own_floor(cost: f64) -> String {
    floored(&maybe_about(dollars(cost), true))
}

/// What `who` is known to have spent today where the watch says
/// nothing of it as its own page reads it ([`unread`]): what its own
/// harness counts of its own calls while its day still runs
/// (`own_cost.rs`), a floor, in its page's words and how much to
/// order by. Nothing where the watch says anything of the cell, where
/// its harness counts nothing or says nothing to read, and on a shared
/// screen. Whether its session is `quiet` is asked only of a cell
/// with such a floor to say, since that reads every cell.
pub fn own_today(
    spend: Option<&Value>,
    sharing: bool,
    who: Who,
    own: Harness,
    quiet: impl FnOnce() -> bool,
) -> Option<(String, f64)> {
    let cost = own_cost::floor(own.usage, own_cost::TODAY, own.now_ms).filter(|_| !sharing)?;
    unread(spend, who, quiet(), own_cost::TODAY).then(|| (own_floor(cost), cost))
}

/// What a cell's row ends with and its drawer's Spent Today says of
/// `who`, and how much to order by: the watch's amount wherever it
/// says one ([`amount`]), since it alone speaks there, and else the
/// floor its own harness counts ([`own_today`]). Nothing wherever its
/// page's Today says none or the mark of a figure unread.
pub fn today<'a>(
    spend: Option<&'a Value>,
    sharing: bool,
    (who, short): (Who<'a>, bool),
    own: Harness,
    quiet: impl FnOnce() -> bool,
) -> Option<(Cow<'a, str>, f64)> {
    let floor = || own_today(spend, sharing, who, own, quiet);
    amount(spend, sharing, who, short).or_else(|| floor().map(|(said, cost)| (said.into(), cost)))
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
fn span_of<'a>(spend: Option<&'a Value>, sharing: bool, who: Who<'a>, period: &str) -> Span<'a> {
    if sharing {
        return Span::Hidden;
    }
    let Some(watch) = seen(spend, sharing) else {
        return Span::Unread;
    };
    let over = who.over(watch, period);
    if let Some(said) = over["said"].as_str() {
        return Span::Said(said, over["dollars"].as_f64().unwrap_or(0.0).max(0.0));
    }
    // The words and the amount come from one book: a span with an
    // amount and no words orders nothing the day's book then says. That
    // book is by session, so it says nothing of a cell read by quest.
    let day = watch["sessions"][who.id].as_str();
    day.filter(|_| period == "today" && !who.by_quest(watch))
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
        (
            span(inputs, Who::id("s-tide01"), "today"),
            read(inputs).is_some(),
        )
    }

    /// A session at LAMP01 under pi's `id`, with `quest` loaded.
    fn cell(id: &str, quest: &str) -> Value {
        json!({"presence": {
            "addresses": ["LAMP01"], "session": id, "questInfo": {"id": quest}}})
    }

    // A cell was known to the books by pi's id for its session alone.
    #[test]
    fn a_cell_is_on_its_own_quest_where_that_quests_id_ends_in_its_address() {
        let own = |quest: &str| {
            Who::of(Session(&cell("s-lamp", quest)))
                .quest
                .map(str::to_owned)
        };
        assert_eq!(
            [
                own("QEST-20261202-LAMP01"),
                own("LAMP01"),
                own("QEST-20261202-lamp01"),
                own("QEST-20261204-REEF02"),
                own("")
            ],
            [
                Some("QEST-20261202-LAMP01".to_owned()),
                Some("LAMP01".to_owned()),
                Some("QEST-20261202-lamp01".to_owned()),
                None,
                None
            ],
            "a dated id, a bare one and one in another case are its own; another's and \
             none are not"
        );
    }

    // Nothing told the daemon when a cell's id began, or that another
    // had held its address before it.
    #[test]
    fn an_id_begun_after_its_addresss_day_is_one_an_earlier_id_came_before() {
        let noon = contract::now_ms();
        let id = contract::id_begun(noon);
        let began = |id: &str, quest: &str| resumed(Session(&cell(id, quest)));
        assert_eq!(
            clock::stamped("01a27224-b416-77a4-86c2-678378b8a4b6"),
            Some(1_797_211_337_750),
            "an id of pi's opens with the instant it was made"
        );
        assert_eq!(
            [
                began(&id, "QEST-20261202-LAMP01"),
                began(&id, "QEST-20261202-lamp01"),
                began(&id, "QEST-20261214-LAMP01"),
                began(&id, "QEST-20261220-LAMP01"),
                began(&id, "LAMP01"),
                began(&id, "QEST-20261202-REEF01"),
                began(&id, ""),
                began(&id, "QEST-2026122-LAMP01"),
                began("s-lamp01", "QEST-20261202-LAMP01"),
                began(&id.replace("-7000", "-4000"), "QEST-20261202-LAMP01"),
            ],
            [
                Some(noon),
                Some(noon),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None
            ],
            "only an id begun after the day its own quest was, however the address is \
             cased: not one begun that day or before it, one on a quest named bare, on \
             another's quest, on none or on one of no day, nor an id that says no instant"
        );
    }

    #[test]
    fn an_id_began_inside_each_span_that_began_before_it() {
        const DAY: i64 = 24 * HOUR_MS;
        // Noon on Wednesday the 16th of December 2026.
        let now = contract::now_ms() + 2 * DAY;
        let spans = |began: i64| {
            ["hour", "today", "week", "month", "year"].map(|span| inside(began, now, span))
        };
        assert_eq!(
            [
                spans(now - HOUR_MS / 2),
                spans(now - HOUR_MS),
                spans(now - HOUR_MS - 1),
                spans(now - 2 * DAY),
                spans(now - 3 * DAY),
                spans(now - 16 * DAY),
                spans(now + DAY),
            ],
            [
                [true, true, true, true, false],
                [true, true, true, true, false],
                [false, true, true, true, false],
                [false, false, true, true, false],
                [false, false, false, true, false],
                [false, false, false, false, false],
                [true, true, true, true, false],
            ],
            "half an hour ago, at eleven, just before it, Monday, Sunday, the 30th of \
             November and tomorrow, against the hour, the day, the week from Monday, the \
             month and no span"
        );
        let later = now + HOUR_MS / 3;
        assert!(
            inside(later - 75 * 60 * 1000, later, "hour"),
            "at twenty past, an id begun at five past eleven began inside the hour the \
             watch sums: the clock hour before is part of it"
        );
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
                span(&inputs, Who::id("s-tide01"), "today"),
                span(&inputs, Who::id("s-tide01"), "month"),
                span(&inputs, Who::id("s-skif01"), "today"),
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
                span(&days, Who::id("s-tide01"), "today"),
                span(&days, Who::id("s-tide01"), "week")
            ),
            (Span::Said("$7.88", 0.0), Span::Unread),
            "a session only the day's book names says its day, of no amount, and no other span"
        );
        let wordless = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOver"]["s-tide01"]["today"] = json!({"dollars": 9999.0});
            realm["spend"]["sessionsOver"]["s-kelp01"]["today"]["dollars"] = json!(-5.0);
        });
        assert_eq!(
            (
                today(&wordless).0,
                span(&wordless, Who::id("s-kelp01"), "today")
            ),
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
