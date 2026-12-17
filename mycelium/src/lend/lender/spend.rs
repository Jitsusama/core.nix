//! What a model call lent may spend: each model's price, as the lend
//! file says it, the most a request may cost, reserved before it is
//! sent, and what its answer says it used, read as it streams, to
//! settle it by; and spend-watch's word on the budget it spends.

use std::path::Path;

use serde::Deserialize;

use crate::plain_file;

use super::{Price, Refusal, refused, unparsed};

/// Where spend-watch says how each budget stands, within the account's
/// runtime folder.
pub(super) const SPEND_WATCH: &str = "spend-watch/budgets.json";

/// How old spend-watch's word may be before it reads as silent, which
/// refuses every model lend. It writes every few minutes.
const SPEND_WATCH_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_mins(15);

/// How far ahead of this machine's clock spend-watch's word may say it
/// was written, as two clocks a moment apart.
const SPEND_WATCH_AHEAD: jiff::SignedDuration = jiff::SignedDuration::from_mins(1);

/// The most of a model's answer that isn't streamed read for its usage;
/// a longer one is charged its reservation.
const MOST_METERED: usize = 8 * 1024 * 1024;

/// The most of one line of a model's streamed answer read for its usage;
/// a longer one is passed over. As long as an answer that isn't
/// streamed, since the line a responses stream says its usage on holds
/// the whole answer again and the tools it was asked with.
const MOST_METERED_LINE: usize = MOST_METERED;

/// The events that say a stream is done: a message's last, and a
/// response's where it was made whole or stopped short of whole, each
/// saying all it used. A response that failed says neither.
const DONE: [&str; 3] = ["message_stop", "response.completed", "response.incomplete"];

/// Where an answer's JSON says what it used: at its top, or in its
/// `message` or its `response`.
const USAGE: [&str; 3] = ["/usage", "/message/usage", "/response/usage"];

/// Where an answer's JSON says the service tier it was made at, as the
/// requests that name one say it: at its top, or in its `response`.
const TIER: [&str; 2] = ["/service_tier", "/response/service_tier"];

/// Where a usage that counts its cache's tokens within those asked
/// says how many they were.
const WITHIN: [&str; 2] = ["input_tokens_details", "prompt_tokens_details"];

/// The service tiers an answer may say it was made at and be charged
/// by the lend's prices: none costs more than they say.
const PRICED_TIERS: [&str; 3] = ["auto", "default", "flex"];

/// The service tiers a request may name: those an answer may say, and
/// the one a messages request names to be made at no dearer one.
const ASKED_TIERS: [&str; 4] = ["auto", "default", "flex", "standard_only"];

/// Whether a request naming the service `tier` can be charged by the
/// lend's prices: one of [`ASKED_TIERS`], or none. Any other is made at
/// a price the lend doesn't hold, as `priority` costs twice a model's
/// own or more.
pub(super) fn tier_priced(tier: &serde_json::Value) -> bool {
    match tier {
        serde_json::Value::Null => true,
        serde_json::Value::String(tier) => ASKED_TIERS.contains(&tier.as_str()),
        _ => false,
    }
}

/// What a model's tokens cost, each in millionths of a dollar a million
/// tokens, so every charge is whole numbers, worked out exactly.
#[derive(Clone, Copy)]
struct Rates {
    input: u64,
    output: u64,
    cache_write: u64,
    cache_read: u64,
}

impl Price {
    /// Its prices in whole millionths, where every one is a price: a cache
    /// write a quarter more than `input` where none is given, rounded up,
    /// and a cache read `input`.
    fn rates(self) -> Option<Rates> {
        let input = millionths(self.input)?;
        let cache_write = match self.cache_write {
            Some(given) => millionths(given)?,
            None => input.checked_add(input.div_ceil(4))?,
        };
        let cache_read = match self.cache_read {
            Some(given) => millionths(given)?,
            None => input,
        };
        Some(Rates {
            input,
            output: millionths(self.output)?,
            cache_write,
            cache_read,
        })
    }

    /// The most tokens a request may ask it to answer with.
    pub(super) const fn most_output(self) -> u64 {
        self.most_output
    }

    /// Whether every price is one: finite, not below nothing and within
    /// what a count of millionths holds, so none can reserve less than a
    /// request may cost.
    pub(super) fn is_one(self) -> bool {
        self.rates().is_some()
    }

    /// The most a request can cost, in millionths of a dollar: each of
    /// the `asked` bytes of its body as a token at the dearest a token
    /// asked can cost, as no token is shorter than a byte, and its `most`
    /// tokens answered. A price that isn't one reserves everything.
    pub(super) fn reserved(self, asked: u64, most: u64) -> u64 {
        let Some(rates) = self.rates() else {
            return u64::MAX;
        };
        let dearest = rates.input.max(rates.cache_write).max(rates.cache_read);
        micros(&[(dearest, asked), (rates.output, most)])
    }

    /// What `usage` cost, in millionths of a dollar, its tokens asked
    /// counted as `asked` where the answer said none. A price that isn't
    /// one charges everything.
    pub(super) fn charged(self, usage: &Usage, asked: u64) -> u64 {
        let Some(rates) = self.rates() else {
            return u64::MAX;
        };
        let output = usage.output;
        let asked = usage.asked(asked);
        micros(&[
            (rates.input, asked.input),
            (rates.cache_write, asked.cache_write),
            (rates.cache_read, asked.cache_read),
            (rates.output, output),
        ])
    }

    /// What a streamed request its upstream never answered is charged, in
    /// millionths of a dollar: each of the `asked` bytes of its body as a
    /// token read from the cache, and none answered. A stream's head comes
    /// before any token of its answer is made, so none was; what its
    /// upstream read of the asking, if any, a session's request mostly
    /// reads from the cache, as it asks again all it asked before. It is
    /// a fair charge, not a bound: an asking read whole and uncached costs
    /// more, and it is let stand short rather than charge every call let
    /// go as though it were. A price that isn't one charges everything.
    pub(super) fn unanswered(self, asked: u64) -> u64 {
        let Some(rates) = self.rates() else {
            return u64::MAX;
        };
        micros(&[(rates.cache_read, asked)])
    }

    /// What an answer cut short can have cost, in millionths of a dollar:
    /// the tokens its upstream said were `asked`, each at its own price,
    /// and its `most` tokens answered, as no answer runs past its most. A
    /// price that isn't one charges everything.
    pub(super) fn cut_short(self, asked: Asked, most: u64) -> u64 {
        let Some(rates) = self.rates() else {
            return u64::MAX;
        };
        micros(&[
            (rates.input, asked.input),
            (rates.cache_write, asked.cache_write),
            (rates.cache_read, asked.cache_read),
            (rates.output, most),
        ])
    }
}

/// Dollars as whole millionths, where they are a price: finite, not
/// below nothing and within a `u64`, rounded to the nearest millionth,
/// as no price or cap is given finer. Read from the dollars written out
/// to six places, so no float is cast.
pub(super) fn millionths(dollars: f64) -> Option<u64> {
    let written = format!("{dollars:.6}");
    let (whole, part) = written.split_once('.')?;
    let digits = |text: &str| {
        text.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| text.parse::<u64>().ok())
            .flatten()
    };
    digits(whole)?
        .checked_mul(1_000_000)?
        .checked_add(digits(part)?)
}

/// Each rate, in millionths of a dollar a million tokens, times its
/// tokens, summed, in millionths of a dollar: rounded up, so a charge is
/// never under what it cost, and saturated past what a `u64` holds.
fn micros(priced: &[(u64, u64)]) -> u64 {
    let cost = priced.iter().fold(0_u128, |sum, &(rate, tokens)| {
        sum.saturating_add(u128::from(rate).saturating_mul(u128::from(tokens)))
    });
    u64::try_from(cost.div_ceil(1_000_000)).unwrap_or(u64::MAX)
}

/// Millionths of a dollar as dollars and cents, for a line or a refusal,
/// the part of a cent past them left off.
pub(super) fn dollars(micros: u64) -> String {
    format!("{}.{:02}", micros / 1_000_000, micros % 1_000_000 / 10_000)
}

/// Millionths of a dollar as a number of dollars, to the millionth, for
/// a lend's line.
pub(super) fn usd(micros: u64) -> serde_json::Value {
    format!("{}.{:06}", micros / 1_000_000, micros % 1_000_000)
        .parse::<serde_json::Number>()
        .map_or(serde_json::Value::Null, serde_json::Value::Number)
}

/// A model's tokens an answer said it used. Its cache's are counted
/// beside those asked, as a message's usage counts them, or within
/// them, as a response's and a chat completion's do.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Usage {
    /// Those asked, where it said: all but those counted beside them.
    input: Option<u64>,
    /// Those written to its cache, counted beside those asked.
    cache_write: u64,
    /// Those read from its cache, counted beside those asked.
    cache_read: u64,
    /// Those of the ones asked that it said were written to its cache.
    written_within: u64,
    /// Those of the ones asked that it said were read from its cache.
    read_within: u64,
    /// Those answered, its reasoning's among them.
    output: u64,
}

impl Usage {
    /// Its tokens asked, each kind apart, those from no cache counted as
    /// `unsaid` where it said none: those it counted within the ones
    /// asked are taken from them and counted with its cache's, so each
    /// is charged once, at its own price. One saying more of its cache
    /// than it asked in all can't have counted them within, so nothing
    /// is taken from those asked and its cache's are charged besides.
    const fn asked(&self, unsaid: u64) -> Asked {
        let input = match self.input {
            Some(input) => input,
            None => unsaid,
        };
        let within = self.written_within.saturating_add(self.read_within);
        Asked {
            input: if within > input {
                input
            } else {
                input - within
            },
            cache_write: self.cache_write.saturating_add(self.written_within),
            cache_read: self.cache_read.saturating_add(self.read_within),
        }
    }
}

/// A model's tokens asked, as its upstream states them before it answers
/// with any: those not from a cache, and those written to and read from
/// its cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Asked {
    input: u64,
    cache_write: u64,
    cache_read: u64,
}

/// A model's answer, read for the tokens it says it used as it streams:
/// in its server-sent events, each `data:` line's JSON, or else in the
/// whole body's. Only `usage` where the upstream's own JSON puts it is
/// read, at the top or in a `message` or a `response`, so nothing a
/// model says in its text, which is always within a string, can stand
/// for it.
#[derive(Debug, Default)]
pub(super) struct Meter {
    /// Whether the answer is a stream of events.
    events: bool,
    /// The line of events being read.
    line: Capped<MOST_METERED_LINE>,
    /// The answer, where it isn't a stream of events.
    body: Capped<MOST_METERED>,
    /// The tokens it says it used, the most each count said.
    usage: Usage,
    /// Whether it said how many it answered with.
    counted: bool,
    /// Whether it said it was done: a stream's `[DONE]` or one of its
    /// [`DONE`] events, or a whole body read.
    finished: bool,
    /// The service tier it said it was made at, as far as the lend's
    /// prices go.
    tier: Tier,
}

/// The service tier an answer said it was made at, as far as the lend's
/// prices go.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Tier {
    /// None, or one of [`PRICED_TIERS`].
    #[default]
    Priced,
    /// One the lend holds no price for.
    Unpriced,
}

impl Meter {
    /// Reads the answer's headers, which say whether it streams events.
    pub(super) fn headed(&mut self, headers: &[(String, String)]) {
        self.events = headers.iter().any(|(name, value)| {
            name == "content-type" && value.to_ascii_lowercase().starts_with("text/event-stream")
        });
    }

    /// Reads a piece of the answer's body.
    pub(super) fn read(&mut self, piece: &[u8]) {
        if !self.events {
            self.body.push(piece);
            return;
        }
        for part in piece.split_inclusive(|byte| *byte == b'\n') {
            if let Some(ended) = part.strip_suffix(b"\n") {
                self.line.push(ended);
                self.line_read();
            } else {
                self.line.push(part);
            }
        }
    }

    /// Reads the event line just ended.
    fn line_read(&mut self) {
        let Some(line) = self.line.take() else {
            return;
        };
        let line = line.strip_suffix(b"\r").unwrap_or(&line);
        let Some(data) = line.strip_prefix(b"data:") else {
            return;
        };
        let data = data.trim_ascii();
        if data == b"[DONE]" {
            self.finished = true;
        } else if let Ok(event) = serde_json::from_slice::<serde_json::Value>(data) {
            self.said(&event);
        }
    }

    /// Reads what one event, or a whole answer, says.
    fn said(&mut self, said: &serde_json::Value) {
        let kind = said.get("type").and_then(serde_json::Value::as_str);
        if kind.is_some_and(|kind| DONE.contains(&kind)) {
            self.finished = true;
        }
        let tiers = TIER.iter().filter_map(|tier| said.pointer(tier));
        for tier in tiers.filter(|tier| !tier.is_null()) {
            if !tier
                .as_str()
                .is_some_and(|tier| PRICED_TIERS.contains(&tier))
            {
                self.tier = Tier::Unpriced;
            }
        }
        for usage in USAGE.iter().filter_map(|usage| said.pointer(usage)) {
            let count = |names: &[&str]| {
                names
                    .iter()
                    .filter_map(|name| usage.get(*name).and_then(serde_json::Value::as_u64))
                    .max()
            };
            let within = |name: &str| {
                WITHIN
                    .iter()
                    .filter_map(|details| usage.get(*details)?.get(name)?.as_u64())
                    .max()
            };
            if let Some(input) = count(&["input_tokens", "prompt_tokens"]) {
                self.usage.input = Some(self.usage.input.unwrap_or_default().max(input));
            }
            if let Some(output) = count(&["output_tokens", "completion_tokens"]) {
                self.usage.output = self.usage.output.max(output);
                self.counted = true;
            }
            if let Some(written) = count(&["cache_creation_input_tokens"]) {
                self.usage.cache_write = self.usage.cache_write.max(written);
            }
            if let Some(read) = count(&["cache_read_input_tokens"]) {
                self.usage.cache_read = self.usage.cache_read.max(read);
            }
            if let Some(written) = within("cache_write_tokens") {
                self.usage.written_within = self.usage.written_within.max(written);
            }
            if let Some(read) = within("cached_tokens") {
                self.usage.read_within = self.usage.read_within.max(read);
            }
        }
    }

    /// Reads what is left once the answer was sent whole.
    pub(super) fn ended(&mut self) {
        if self.events {
            if !self.line.is_empty() {
                self.line_read();
            }
        } else if let Some(body) = self.body.take()
            && let Ok(whole) = serde_json::from_slice::<serde_json::Value>(&body)
        {
            self.said(&whole);
            self.finished = true;
        }
    }

    /// The tokens the answer said it used, where it said so and that it
    /// was done.
    pub(super) fn usage(&self) -> Option<&Usage> {
        (self.finished && self.counted).then_some(&self.usage)
    }

    /// Whether the answer said it was made at a service tier the lend
    /// holds no price for, as an account set to a dearer tier has every
    /// answer say: its tokens then cost more than the lend's prices
    /// say, by how much the lend can't tell.
    pub(super) const fn unpriced(&self) -> bool {
        matches!(self.tier, Tier::Unpriced)
    }

    /// The tokens the answer said were asked, once it said how many came
    /// from no cache, whether or not it was done: a stream's
    /// `message_start` states them before any text, so an answer cut
    /// short can be charged them rather than its whole reservation. An
    /// upstream stating those from no cache states its cache's beside
    /// them, as a `message_start` does, or counts them within them, as a
    /// `prompt_tokens` does, so a cache's count left out is none.
    pub(super) const fn asked(&self) -> Option<Asked> {
        if self.usage.input.is_none() {
            return None;
        }
        Some(self.usage.asked(0))
    }
}

/// Bytes kept up to `MOST`, and once more came, none: what ran past is
/// never read in part.
#[derive(Debug, Default)]
struct Capped<const MOST: usize> {
    /// What was kept.
    bytes: Vec<u8>,
    /// Whether more came than `MOST`.
    over: bool,
}

impl<const MOST: usize> Capped<MOST> {
    /// Keeps `piece`, or none of what came once it runs past `MOST`.
    fn push(&mut self, piece: &[u8]) {
        if self.over {
            return;
        }
        if self.bytes.len() + piece.len() > MOST {
            self.over = true;
            self.bytes = Vec::new();
        } else {
            self.bytes.extend_from_slice(piece);
        }
    }

    /// Whether nothing came since it was last taken.
    const fn is_empty(&self) -> bool {
        self.bytes.is_empty() && !self.over
    }

    /// What came since it was last taken, unless it ran past `MOST`;
    /// either way it starts afresh.
    fn take(&mut self) -> Option<Vec<u8>> {
        let over = std::mem::take(&mut self.over);
        let bytes = std::mem::take(&mut self.bytes);
        (!over).then_some(bytes)
    }
}

/// Whether spend-watch, in `runtime`'s [`SPEND_WATCH`], lets a model's
/// request spend the budget `named` there: refused 503 where it is
/// silent, its word missing, unreadable, more than [`SPEND_WATCH_WITHIN`]
/// old or silent of `named`, 503 too where it has only seen `named`
/// spent and declares no such budget, and 429 where it says `named` is
/// past an allowance, as one its provider refuses or one spent.
pub(super) fn spend_watch_allows(runtime: Option<&Path>, named: &str) -> Result<(), Refusal> {
    let silent = |why: String| {
        refused(
            503,
            format!("spend-watch is silent, so no model is lent: {why}"),
        )
    };
    let file = runtime
        .ok_or_else(|| silent("this machine has no runtime folder to find it in".to_owned()))?
        .join(SPEND_WATCH);
    // Read as a plain file alone, opened without waiting, so a pipe or a
    // device put at its name never holds the lend's thread.
    let text = plain_file::read(&file)
        .map_err(|error| silent(format!("its word can't be read: {error}")))?;
    let said: Said = serde_json::from_slice(&text)
        .map_err(|error| silent(format!("its word {}", unparsed(&error))))?;
    let old = jiff::Timestamp::now().duration_since(said.at);
    if old > SPEND_WATCH_WITHIN || old < -SPEND_WATCH_AHEAD {
        return Err(silent(format!(
            "its word is from {}, not within {} minutes",
            said.at,
            SPEND_WATCH_WITHIN.as_mins()
        )));
    }
    // Every entry of the name is read, so one listed twice can't lend on
    // the strength of its first.
    let standings: Vec<&Standing> = said
        .budgets
        .iter()
        .filter(|budget| budget.name == named)
        .collect();
    if standings.is_empty() {
        return Err(silent(format!("it says nothing of the budget {named}")));
    }
    // spend-watch lists a budget it has seen spent but was never told of,
    // with no allowances, so a misspelt name would otherwise be lent as
    // if nothing capped it.
    if standings.iter().any(|standing| standing.undeclared) {
        return Err(refused(
            503,
            format!(
                "spend-watch declares no budget {named}, so no model is lent; declare it in \
                 spend-watch, or lend under a budget it declares"
            ),
        ));
    }
    match standings
        .iter()
        .flat_map(|standing| &standing.allowances)
        .find(|allowance| allowance.past())
    {
        Some(allowance) => Err(refused(
            429,
            format!(
                "spend-watch says the budget {named} is past its {} allowance",
                allowance.label.as_deref().unwrap_or("own")
            ),
        )),
        None => Ok(()),
    }
}

/// What spend-watch said of the budgets, as far as a lend reads it.
#[derive(Deserialize)]
struct Said {
    at: jiff::Timestamp,
    budgets: Vec<Standing>,
}

/// How one budget stands, as spend-watch says it.
#[derive(Deserialize)]
struct Standing {
    name: String,
    /// Whether spend-watch has only seen it spent, and was never told of
    /// it, so that it is lent nothing: read loosely ([`marked`]), so a
    /// marker of another type refuses only this budget rather than
    /// making the whole word unreadable.
    #[serde(default, deserialize_with = "marked")]
    undeclared: bool,
    #[serde(default)]
    allowances: Vec<Allowance>,
}

/// Whether the marker `said` hands is one: any but none, null or
/// false. It is read as it was written, so a map of the name the
/// library keeps for a word's text is a marker as any other map is,
/// and one written that can't be read at all is held to be one.
fn marked<'de, D: serde::Deserializer<'de>>(said: D) -> Result<bool, D::Error> {
    let (marker, past) = crate::heard::word_or_past(said)?;
    let none = matches!(
        marker,
        serde_json::Value::Null | serde_json::Value::Bool(false)
    );
    Ok(past || !none)
}

/// One of a budget's allowances, as spend-watch says it.
#[derive(Deserialize)]
struct Allowance {
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default, rename = "allowance")]
    most: Option<f64>,
    #[serde(default)]
    spent: Option<f64>,
    #[serde(default)]
    used: Option<f64>,
}

impl Allowance {
    /// Whether it is past: its provider refuses, it is spent, or as a
    /// share it is used whole.
    fn past(&self) -> bool {
        self.state.as_deref() == Some("refused")
            || matches!((self.spent, self.most), (Some(spent), Some(most)) if spent >= most)
            || (self.unit.as_deref() == Some("share") && self.used.is_some_and(|used| used >= 1.0))
    }
}
