//! The place `cell/<ADDRESS>/turns`, which Return on A Turn of a
//! cell's page steps to: what the spend watch keeps of its session's
//! model calls, one by one.
//!
//! First one row of what they are over: how many and since when, and
//! where five or more are kept what one comes to at the median and at
//! the 95th in a hundred. Then a row a turn, newest first, named for
//! what it was (an answer, a rebuild, a side call), saying when, about
//! what it came to, and its model in few words, with the rest in its
//! drawer. A turn that read nothing from the cache and wrote to it
//! says its cache had gone cold, unless it is the first the watch
//! keeps on its model. Last, where the watch keeps older ones,
//! Earlier, whose Return asks the page before.
//!
//! The one rule of the page's figures holds here too: the unread mark
//! only of turns that exist and can't be said, with why in the row's
//! drawer, and words where none exists, a session the watch holds no
//! log of or a cell that says no session id. No amount is said while
//! the screen is shared: the watch's ask has no quiet form, so each is
//! left out here, and when, which model and how many tokens stay.

use ready_rows::money::{dollars, grouped, maybe_about};
use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use super::{LIST, Over, Page, Read, Turn, Unsaid};
use crate::cell_page::PLACE;
use crate::page::{self, Row};
use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::spoken::Spoken;

/// The vocabulary's thing whose words these are, and under which each
/// row's and each fact's name is a thing of its own.
const THING: &str = "agents:spend:turns";

/// The act Earlier's row serves, by the vocabulary's thing that names
/// and marks it.
const EARLIER: &str = "verb:agent:earlier";

/// The least amount said as dollars: under it a turn cost under a
/// cent, which "$0.00" would say as nothing.
const A_CENT: f64 = 0.005;

/// The place of the turns of the cell at `address`.
#[must_use]
pub fn named(address: &str) -> String {
    ready::named(&[PLACE, address, LIST])
}

/// A model's name in few words: without its maker's name before it and
/// the day it was cut after it, `claude-opus-4-7-20260101` as
/// `opus-4-7`.
fn brief(model: &str) -> &str {
    let model = model.strip_prefix("claude-").unwrap_or(model);
    match model.rsplit_once('-') {
        Some((before, day)) if day.len() == 8 && day.bytes().all(|one| one.is_ascii_digit()) => {
            before
        }
        _ => model,
    }
}

/// A page being made.
struct Turns<'r> {
    spoken: &'r Spoken,
    place: String,
    address: &'r str,
    /// spend-watch's budgets, where they are read.
    budgets: Option<&'r Value>,
    /// Whether the screen is shared, so no amount is said.
    sharing: bool,
}

impl Turns<'_> {
    fn word(&self, key: &str) -> String {
        self.spoken.word(&format!("{THING}/{key}"))
    }

    fn say(&self, key: &str, parts: &[(&str, &str)]) -> String {
        self.spoken.say(&format!("{THING}/{key}"), parts)
    }

    /// The name of the thing `id` under these, `""` for these' own.
    fn name(&self, id: &str) -> String {
        if id.is_empty() {
            self.spoken.name(THING)
        } else {
            self.spoken.name(&format!("{THING}:{id}"))
        }
    }

    /// What spend-watch's budgets say of the one the watch names
    /// `name`, where they are read and hold it.
    fn declared(&self, name: &str) -> Option<&Value> {
        let all = self.budgets?["budgets"].as_array()?;
        all.iter().find(|one| one["name"] == name)
    }

    /// A budget as he calls it: its label where spend-watch's budgets
    /// are read and name it, else the name the watch gave.
    fn budget<'a>(&'a self, name: &'a str) -> &'a str {
        let label = self.declared(name).and_then(|one| one["label"].as_str());
        label.filter(|label| !label.is_empty()).unwrap_or(name)
    }

    /// Whether the budget the watch names `name` is known to be no
    /// plan: its budgets say its kind, and another.
    fn metered(&self, name: &str) -> bool {
        let kind = self.declared(name).and_then(|one| one["kind"].as_str());
        kind.is_some_and(|kind| kind != "plan")
    }

    /// An amount as an estimate, "about $0.08", or that it is under a
    /// cent.
    fn about(&self, amount: f64) -> String {
        if amount < A_CENT {
            self.word("underCent")
        } else {
            maybe_about(dollars(amount), true)
        }
    }

    /// What a turn is said to have come to: an estimate, or where the
    /// watch says it as nothing, its budget's name, never nothing
    /// alone. The watch says a plan's turn so, and also one on a key
    /// whose list price is nothing: that one, where its budget is
    /// known to be no plan, is under a cent like any other.
    fn amount(&self, turn: &Turn) -> String {
        if turn.nought() && !self.metered(&turn.budget) {
            self.budget(&turn.budget).to_owned()
        } else {
            self.about(turn.dollars)
        }
    }

    /// The row of what the turns are over, saying `side`.
    fn over(&self, side: Vec<Value>) -> Row {
        Row::new(&self.place, "over", "figure", &self.name("")).side(side)
    }

    /// Why turns that exist can't be said, in words.
    fn why(&self, why: Unsaid) -> String {
        match why {
            // The spend watch's own word for it, as every figure of
            // its that an older watch leaves out says it.
            Unsaid::Older => self.spoken.word("agents:spend/watchOlder"),
            why => self.word(why.word()),
        }
    }

    /// That row of turns that exist and can't be said: the mark, and
    /// why in its drawer.
    fn waits(&self, why: Unsaid) -> Value {
        self.over(vec![page::said(self.spoken.unread())])
            .caused(&self.why(why))
            .made()
    }

    /// That row of a session the watch holds no log of: words, since no
    /// figure exists, and in its drawer whose log is missing, a cell of
    /// another machine's being its own machine's watch's to count.
    fn uncounted(&self, cell: &Cell) -> Value {
        let session = cell.session;
        let why = if session.here() || session.machine().is_empty() {
            self.word("noLog")
        } else {
            self.say("noLogFar", &[("machine", session.machine())])
        };
        let said = self.word("notCounted");
        let row = self
            .over(vec![page::said(&said)])
            .acts(vec![json!({"key": "verb:copy", "copy": said})]);
        row.caused(&why).made()
    }

    /// That row of a page read: how many turns are kept and since
    /// when, then what one comes to at the median and at the 95th
    /// where the watch says them and the screen isn't shared. Neither
    /// is said where the 95th is nothing: nearly every turn drew on a
    /// plan, and its nought is no amount to say. Its drawer says each
    /// apart, and that no turn's amount adds up to what the cell
    /// spent.
    fn read(&self, over: &Over) -> Value {
        let count = grouped(over.count);
        let name = self.name("");
        if over.count == 0 {
            let none = self.spoken.none();
            let copy = json!({"key": "verb:copy", "copy": none});
            let side = vec![page::said(none)];
            return self.over(side).acts(vec![copy]).made();
        }
        let since = self.say("since", &[("count", &count)]);
        let mut side = vec![time::said(over.since, Form::Moment, &since)];
        side[0]["keep"] = json!(2);
        let mut facts = vec![json!({"name": name, "said": since, "at": over.since,
            "as": Form::Moment.name()})];
        let mut copied = vec![count];
        let amounts = over.median.zip(over.p95);
        let amounts = amounts.filter(|(_, high)| !self.sharing && *high > 0.0);
        if let Some((median, high)) = amounts {
            let (usual, high) = (self.about(median), self.about(high));
            let both = [("usual", usual.as_str()), ("high", high.as_str())];
            let said = self.spoken.say("agents:spend/aTurn", &both);
            side.push(page::kept(&said, 1));
            copied.push(said);
            facts.push(json!({"name": self.name("median"), "said": usual}));
            facts.push(json!({"name": self.name("p95"), "said": high}));
        }
        if !self.sharing {
            facts.push(json!({"name": self.name("estimate"), "said": self.word("estimate")}));
        }
        let copy = json!({"key": "verb:copy", "copy": Spoken::dotted(&copied)});
        self.over(side)
            .acts(vec![copy, page::peek()])
            .with("drawer", json!({"title": name, "facts": facts}))
            .made()
    }

    /// What a turn was, as its row is named: an answer, a compaction,
    /// a side call, or a call where its log says another kind.
    fn kind(&self, turn: &Turn) -> String {
        let id = match turn.kind.as_str() {
            "agent" => "answer",
            // The glossary's word for a compaction.
            "compaction" => "rebuild",
            kind if kind.starts_with("side:") => "side",
            _ => "call",
        };
        self.name(id)
    }

    /// One turn's row, keyed by `id`; `first` is whether it is the
    /// first turn on its model that the watch keeps of the session.
    fn turn(&self, id: &str, turn: &Turn, first: bool) -> Value {
        let name = self.kind(turn);
        let cold = turn.cold(first);
        let mut when = time::at(turn.at, Form::Moment);
        when["keep"] = json!(3);
        let mut side = vec![when];
        let mut copied = Vec::new();
        let mut facts = vec![json!({"name": self.name("when"), "said": "{time}",
            "at": turn.at, "as": Form::Dated.name()})];
        if !self.sharing {
            let amount = self.amount(turn);
            side.push(page::kept(&amount, 2));
            facts.push(json!({"name": self.name("amount"), "said": amount}));
            copied.push(amount);
        }
        if cold {
            side.push(page::hued(self.word("cold"), "warning", Some(2)));
        }
        side.push(page::kept(brief(&turn.model), 1));
        copied.push(brief(&turn.model).to_owned());
        let tokens = turn.tokens;
        let counts = [
            ("in", tokens.input),
            ("out", tokens.output),
            ("cache-read", tokens.cache_read),
            ("cache-written", tokens.cache_write),
        ];
        let names = &self.spoken;
        facts.extend([
            json!({"name": names.name("agents:model"), "said": turn.model}),
            json!({"name": names.name("agents:budget"), "said": self.budget(&turn.budget)}),
            json!({"name": self.name("kind"), "said": turn.kind}),
        ]);
        let counted =
            |(id, count): (&str, u64)| json!({"name": self.name(id), "said": grouped(count)});
        facts.extend(counts.into_iter().map(counted));
        if cold {
            let written = grouped(tokens.cache_write);
            let said = self.say("coldFact", &[("written", &written)]);
            let cache = names.name("agents:cache");
            facts.push(json!({"name": cache, "said": said, "hue": "warning"}));
        }
        let copy = json!({"key": "verb:copy", "copy": Spoken::dotted(&copied)});
        Row::new(&self.place, id, "figure", &name)
            .side(side)
            .acts(vec![copy, page::peek()])
            .with("drawer", json!({"title": name, "facts": facts}))
            .made()
    }

    /// Earlier, whose Return asks the page before the turn at `before`;
    /// `asked` is how its last ask stands, the mark while one is out or
    /// wasn't answered, with why in its drawer.
    fn earlier(&self, before: i64, asked: Option<Unsaid>) -> Value {
        let ask = json!({"ask": super::ASK, "address": self.address, "before": before});
        let row = Row::new(&self.place, "earlier", "act", &self.spoken.name(EARLIER))
            .marked(self.spoken.glyph(EARLIER).unwrap_or_default(), "action")
            .acts(vec![json!({"key": EARLIER, "ask": ask})]);
        match asked {
            Some(why) => row
                .side(vec![page::said(self.spoken.unread())])
                .caused(&self.why(why))
                .made(),
            None => row.made(),
        }
    }

    /// The rows of a page read: what its turns are over, each turn, and
    /// Earlier where the watch keeps older ones. A turn is keyed by its
    /// moment, and a further one of the same millisecond by which of
    /// them it is, from 2.
    fn page(&self, page: &Page, asked: Option<Unsaid>) -> Vec<Value> {
        let mut rows = vec![self.read(&page.over)];
        let mut same = (i64::MIN, 0_u32);
        for (index, turn) in page.turns.iter().enumerate() {
            same = if same.0 == turn.at {
                (turn.at, same.1 + 1)
            } else {
                (turn.at, 1)
            };
            let id = match same.1 {
                1 => format!("turn:{}", turn.at),
                nth => format!("turn:{}:{nth}", turn.at),
            };
            // A cache is a model's own, so the first turn on a model
            // had none to read, whatever ran on another before it: a
            // side call logged ahead of a session's first answer
            // leaves that answer its first. Only the watch's last page
            // shows which that is.
            let older = &page.turns[index + 1..];
            let first = !page.more && older.iter().all(|one| one.model != turn.model);
            rows.push(self.turn(&id, turn, first));
        }
        rows.extend(page.before().map(|before| self.earlier(before, asked)));
        rows
    }
}

/// The place of `cell`'s turns as what is held of them reads: the one
/// row of the mark where nothing is, the watch being asked only as the
/// launcher shows the place (`asked.rs`). It has no headline of its
/// own, as no list under a page has.
#[must_use]
pub fn made(realm: &Realm, cell: &Cell) -> Made {
    let inputs = realm.inputs;
    let address = cell.session.address();
    let turns = Turns {
        spoken: &inputs.words.places,
        place: named(address),
        address,
        budgets: inputs.budgets.as_ref(),
        sharing: inputs.sharing,
    };
    let session = cell.session.id();
    // A cell that says no session id has no log the watch could hold,
    // and is asked for nothing.
    let read = if session.is_empty() {
        Some(Read::NoSession)
    } else {
        inputs.turns.wants(address, session);
        inputs.turns.read(address, session)
    };
    let rows = match read.unwrap_or(Read::Unsaid(Unsaid::Asking)) {
        Read::Unsaid(why) => vec![turns.waits(why)],
        Read::NoSession => vec![turns.uncounted(cell)],
        Read::Page(page, asked) => turns.page(&page, asked),
    };
    Made {
        rows,
        beside: Vec::new(),
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
