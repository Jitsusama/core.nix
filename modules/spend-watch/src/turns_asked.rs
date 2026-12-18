//! One session's turns, one by one, as the socket's ask `turns` answers
//! them. The watch keeps a turn eight days (`aged`) and served none:
//! the collection says what a session spent over a span and nothing of
//! a single call, so the launcher could not show where a session's
//! money went turn by turn (B3QV1X's audit of 18 December).
//!
//! It is the local socket's alone. Nothing of it is written to
//! `collection.json` or `budgets.json`, which go on to other machines:
//! a session's turns never leave the machine the watch runs on. And it
//! adds nothing to a pass: the history is opened and read when asked,
//! off the hub's lock, by the index that begins with the session
//! (`turns_once`), and only that session's kept turns are read.
//!
//! A turn is priced when asked, from its own row. The hours' pieces
//! (`series`) price an hour over every session in it, which is far too
//! much to read for one ask, so a turn's dollars are: nought on a plan,
//! whose turns cost nothing past its price; else its list price times
//! its model's ratio of bill to list as the last pass learned it, said
//! as estimated, since no bill names a turn; else its list price, where
//! nothing ever billed. A model with no ratio of its own takes the
//! ratio of everything together, as the hours do (`Ratios::of`), so
//! list is said only where none is learned at all. Known wrong by that choice: over an hour the
//! bill has settled, a session's turns sum to the estimate and not to
//! its share of the bill, so they need not add up to the session's
//! figure in the collection. The budget is the one the cuts work out
//! (`Budgets::of_turn`, else the default), but for a run's agent whose
//! log names none, which the cuts put on its starter's budget at that
//! hour and this puts on the default.

use crate::acts::Refusal;
use crate::budgets::Budgets;
use crate::estimate::Ratios;
use crate::history::{History, sql as fail};
use crate::time::DAY;
use serde_json::{Value, json};

/// The turns answered where the ask says no limit.
pub const LIMIT: usize = 50;
/// The most turns one answer holds, so it stays small.
pub const MOST: usize = 200;

/// The fewest turns a median and a ninety-fifth percentile are said of.
const FEW: usize = 5;

/// A session's kept turns, newest first.
pub(crate) const KEPT: &str = "SELECT at, model, provider, kind, budget, input, output, \
                               cache_read, cache_write, cost FROM turns \
                               WHERE session = ?1 ORDER BY at DESC";

/// What one `turns` ask names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The session, by its whole id.
    pub session: String,
    /// How many turns to answer.
    pub limit: usize,
    /// A turn's `at`, in milliseconds: only turns older than it are
    /// answered. An ask that said one that is no whole number holds
    /// what it said, and is refused: answered as though it named none,
    /// a reader paging by it would be told the newest page for ever.
    pub before: Result<Option<i64>, String>,
}

impl Asked {
    /// What an ask's line names: fifty turns unless it says a whole
    /// number of them, two hundred at most. Nought is a limit said, for
    /// an ask that wants only what the turns are over.
    pub fn of(said: &Value) -> Asked {
        let limit = said["limit"].as_u64().map_or(LIMIT, |limit| {
            usize::try_from(limit).map_or(MOST, |limit| limit.min(MOST))
        });
        let before = match &said["before"] {
            Value::Null => Ok(None),
            before => before.as_i64().map(Some).ok_or_else(|| before.to_string()),
        };
        Asked {
            session: said["session"].as_str().unwrap_or_default().to_owned(),
            limit,
            before,
        }
    }
}

/// What the last pass learned that prices a turn: each model's ratio of
/// bill to list, and whether any feed has ever billed anything.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prices {
    pub ratios: Ratios,
    pub fed: bool,
}

/// Reads a session's turns for the socket, saying why where it can't.
pub type Reader = Box<dyn Fn(&Asked, &Prices) -> Result<Value, Refusal> + Send + Sync>;

/// What answers the ask for the daemon `config` runs: the history is
/// opened as the ask comes, as a reader beside the watch opens it, and
/// never built here, since the run holds it open (`daemon::doer`).
pub fn reader(config: &crate::config::Config) -> Reader {
    let path = config.history();
    let budgets = Budgets::of(config);
    Box::new(move |asked, prices| {
        let history = History::open_taking(&path, || Ok(None::<()>)).map_err(unread)?;
        answer(&history, &budgets, prices, asked, crate::time::now())
    })
}

/// A history that couldn't be read, as a refusal.
fn unread(why: String) -> Refusal {
    Refusal {
        code: "not-done",
        message: why,
    }
}

/// A time in seconds as the answer says it, in whole milliseconds.
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounding to a whole millisecond is the intent, and no time nears i64's limit"
)]
pub(crate) fn milliseconds(at: f64) -> i64 {
    (at * 1000.0).round() as i64
}

/// A count of tokens as the answer says it, whole.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a count of tokens is whole and far inside i64"
)]
fn whole(count: f64) -> i64 {
    count.round() as i64
}

/// One kept turn, priced. It is said as JSON only where a page holds
/// it (`Kept::said`): every kept turn is priced at each ask, for what
/// they are over, and a long session's would else each be built and
/// dropped.
struct Kept {
    at: i64,
    model: String,
    kind: String,
    budget: String,
    dollars: f64,
    estimated: bool,
    /// Input, output, the cache's read and its written.
    tokens: [i64; 4],
}

impl Kept {
    /// The turn as the answer says it.
    fn said(&self) -> Value {
        let [input, output, cache_read, cache_write] = self.tokens;
        json!({
            "at": self.at, "model": self.model, "kind": self.kind,
            "budget": self.budget, "dollars": self.dollars,
            "estimated": self.estimated,
            "tokens": {"input": input, "output": output,
                "cache_read": cache_read, "cache_write": cache_write},
        })
    }
}

/// The budget a turn drew on, its dollars and whether they are
/// estimated, from its own row, in the order the hours' pieces price a
/// budget no meter reads (`series`): a plan's turn costs nothing, a
/// model is estimated by its learned ratio, or by the ratio of
/// everything together where it has none, once anything has billed,
/// and the rest is its list price.
fn priced(
    budgets: &Budgets,
    prices: &Prices,
    (model, provider, logged): (&str, &str, Option<&str>),
    list: f64,
) -> (String, f64, bool) {
    let budget = budgets
        .of_turn(provider, logged)
        .unwrap_or_else(|| budgets.default.clone());
    if budgets.is_plan(&budget) {
        return (budget, 0.0, false);
    }
    match prices.ratios.of(model).filter(|_| prices.fed) {
        Some(ratio) => (budget, list * ratio, true),
        None => (budget, list, false),
    }
}

/// Every turn the history keeps of `session`, newest first.
fn kept(
    history: &History,
    budgets: &Budgets,
    prices: &Prices,
    session: &str,
) -> Result<Vec<Kept>, String> {
    let mut statement = history.db.prepare_cached(KEPT).map_err(fail)?;
    let rows = statement
        .query_map([session], |row| {
            let (model, provider): (String, String) = (row.get(1)?, row.get(2)?);
            let logged: Option<String> = row.get(4)?;
            let of = (model.as_str(), provider.as_str(), logged.as_deref());
            let (budget, dollars, estimated) = priced(budgets, prices, of, row.get(9)?);
            let tokens = [
                whole(row.get(5)?),
                whole(row.get(6)?),
                whole(row.get(7)?),
                whole(row.get(8)?),
            ];
            Ok(Kept {
                at: milliseconds(row.get(0)?),
                model,
                kind: row.get(3)?,
                budget,
                dollars,
                estimated,
                tokens,
            })
        })
        .map_err(fail)?;
    rows.collect::<Result<_, _>>().map_err(fail)
}

/// Whether the history holds a header of `session`.
fn known(history: &History, session: &str) -> Result<bool, String> {
    let asked = "SELECT EXISTS (SELECT 1 FROM sessions WHERE id = ?1)";
    history
        .db
        .query_row(asked, [session], |row| row.get(0))
        .map_err(fail)
}

/// What a session's kept turns are over: since when, how many, and
/// their median and ninety-fifth percentile in dollars, left out under
/// five turns. With none kept, since the days kept began.
fn over(kept: &[Kept], now: f64) -> Value {
    let days = crate::stats::count(crate::aged::KEPT_DAYS);
    let since = kept
        .last()
        .map_or_else(|| milliseconds(now - days * DAY), |turn| turn.at);
    let mut over = json!({"since": since, "count": kept.len()});
    if kept.len() >= FEW {
        let mut dollars: Vec<f64> = kept.iter().map(|turn| turn.dollars).collect();
        dollars.sort_by(f64::total_cmp);
        over["median"] = json!(crate::stats::quantile_sorted(&dollars, 0.5));
        over["p95"] = json!(crate::stats::quantile_sorted(&dollars, 0.95));
    }
    over
}

/// What `asked` is answered with, from the turns `history` keeps:
/// `turns`, newest first and only those older than `before`; `more`,
/// whether an older one is kept; and `over`, what every kept turn of
/// the session is over, whichever page is asked. Turns of one
/// millisecond are never split between two pages, so a page may hold
/// more than its limit by them. A session known only by its header
/// answers no turn and a count of nought.
///
/// # Errors
///
/// When the history knows neither a header nor a turn of the session,
/// or none is named: an empty list would read as one that spent
/// nothing. When its `before` is no whole number. And when the history
/// can't be read.
pub fn answer(
    history: &History,
    budgets: &Budgets,
    prices: &Prices,
    asked: &Asked,
    now: f64,
) -> Result<Value, Refusal> {
    let unknown = |message: String| Refusal {
        code: "no-session",
        message,
    };
    let session = asked.session.as_str();
    // No id names no session: the turns of a log with no header are
    // kept under it, and are nobody's to ask for.
    if session.is_empty() {
        return Err(unknown("no session is named".into()));
    }
    let before = asked.before.as_ref().map_err(|said| Refusal {
        code: "bad-ask",
        message: format!("before is a turn's at in whole milliseconds, not {said}"),
    })?;
    let kept = kept(history, budgets, prices, session).map_err(unread)?;
    if kept.is_empty() && !known(history, session).map_err(unread)? {
        return Err(unknown(format!("no session {session} here")));
    }
    let from = before.map_or(0, |before| kept.partition_point(|turn| turn.at >= before));
    let mut to = (from + asked.limit.min(MOST)).min(kept.len());
    while to > from && to < kept.len() && kept[to].at == kept[to - 1].at {
        to += 1;
    }
    let turns: Vec<Value> = kept[from..to].iter().map(Kept::said).collect();
    Ok(json!({"turns": turns, "more": to < kept.len(), "over": over(&kept, now)}))
}

#[cfg(test)]
#[path = "turns_asked_tests.rs"]
mod tests;
