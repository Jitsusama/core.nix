//! One cell's page, the place `cell/<ADDRESS>`: the same parts the
//! whole has, at the level of one cell (Standing, Work, Cells,
//! Networks, its Machine, AI Spend, Footprint, Landed), each a `part`
//! row with its figures under it by `parent`; then what names it; then
//! its acts as rows. Every figure has a steady id, so the shell keeps
//! his place as the figures move.
//!
//! The page lists three things that grow with the realm, the cells it
//! talks with, the cells it started and the networks holding it, and
//! lists `LISTED_MOST` of each at the most, so a page is no longer in a
//! realm of thousands. The started and the networks past those fold to
//! places of their own, `cell/<ADDRESS>/started` and
//! `cell/<ADDRESS>/networks`, which list them as every list is bound.
//!
//! What a figure names leads to that thing's own place wherever it has
//! one: its quest, its repository and its tree to Code's row for that
//! repository, the cell that started it to that cell's page, what its
//! runs cost to Runs, and under Landed each of its own landings to its
//! row in Landed (`its_landings.rs`). A figure whose far end isn't there,
//! as a cell in no tree or one he started himself, stays a figure: a door
//! is offered only where it leads.
//!
//! A row holds its place whatever it has to say: a figure with nothing
//! to say says "none", one nothing reads yet says "…", and an amount
//! says nothing at all while the screen is shared, so the page never
//! reflows as a source comes or goes. A time is served as the
//! time itself, which the shell words by its own clock.
//!
//! Beside the rows it makes the cell's drawer (`drawer:cell:<ADDRESS>`)
//! from the session's drawer as today's rows make it, so what gives way
//! to an ask and what its prose is are judged once.
//!
//! Long because a page is one place made in one pass: eight parts, each
//! with its figures, read from the one cell, and its cases are in a
//! file of their own already.

use ready_rows::money::{dollars, maybe_about};
use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::address::capitals;
use crate::cell_spend::{self, Span};
use crate::day_figures::{self, Amount, Figure};
use crate::its_landings::Its;
use crate::own_cost::{self, Own};
use crate::realm::{Cell, Realm};
use crate::row::Words;
use crate::session::{self, Session};
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::started_by::{self, Starter};
use crate::survey::SpendSeen;
use crate::tally::Tally;
use crate::{
    answered, cell_ask, cell_row, cell_traffic, cell_uses, cells_place, clock, delivered, drawer,
    figures, last_spoke, mission, page, ready, surveyed,
};

/// The first part of the place's name, ahead of the cell's address.
pub const PLACE: &str = "cell";

/// The start of a cell's drawer's key, ahead of its address.
pub const DRAWER: &str = "drawer:cell:";

/// What ends the key of the drawer of Plan's row on a cell's page, after
/// its address: no address holds a colon, so it is no cell's own.
const PLAN: &str = ":plan";

/// How many of the cells it talks with, of the cells it started and of
/// the networks holding it, the page lists at the most.
pub const LISTED_MOST: usize = 12;

/// The last part of the name of the place listing every network that
/// holds a cell, after the cell's own.
const NETWORKS: &str = "networks";

/// The launcher's own place of the machines' heavy work, which a cell's
/// runs and its place in line lead to.
const QUEUE: &str = "queue";

/// The launcher's own place of pi's runs, which what a cell's runs cost
/// leads to: it lists the runs of the last day, by the cell that started
/// each, and no place lists one cell's alone.
const RUNS: &str = "runs";

/// The last part of the name of the place listing every cell a cell
/// started, after the cell's own.
const STARTED: &str = "started";

/// Those a cell started, and whether they can't be said whole.
struct Started<'r, 'a> {
    cells: Vec<&'r Cell<'a>>,
    /// Some live cell's record holds a word of who started it that
    /// nobody can be named from, so it may be one more of these.
    short: bool,
}

impl Started<'_, '_> {
    /// How many it started as its part counts them: a floor where they
    /// can't be said whole, the unread mark where none is known and one
    /// may be, and no count where the book says none.
    fn counted(&self, unread: &str) -> Option<String> {
        match (self.cells.len(), self.short) {
            (0, false) => None,
            (0, true) => Some(unread.to_owned()),
            (many, false) => Some(many.to_string()),
            (many, true) => Some(format!("{many}+")),
        }
    }
}

/// The live cells the node's book of starts says the cell at `address`
/// started, the one record Started By reads (`started_by.rs`), in the
/// one order of cells, so the most urgent lead.
fn started<'r, 'a>(realm: &'r Realm<'a>, address: &str) -> Started<'r, 'a> {
    let mut cells: Vec<&Cell<'a>> = Vec::new();
    let mut short = false;
    for cell in realm.live() {
        match started_by::of(cell.session) {
            Starter::Cell(by) if by.eq_ignore_ascii_case(address) => cells.push(cell),
            Starter::Unread => short |= started_by::unreadable(cell.session),
            Starter::Cell(_) | Starter::He => {}
        }
    }
    cell_row::in_order(&mut cells, realm);
    Started { cells, short }
}

/// The acts of a cell that its page lists as rows: all but those that
/// only step about the page itself.
const NOT_ROWS: [&str; 3] = ["verb:agent:answer", "verb:details", "verb:more"];

/// What a figure says: words, a time, nothing, the unread mark with
/// why it waits, or no word at all, as an amount does on a shared
/// screen.
enum Says {
    Words(String),
    /// Words in parts, each said apart and all copied as one line.
    Each(Vec<String>),
    /// An amount that is a floor, or no words where the floor is of
    /// nothing: what an earlier id of the cell's address spent isn't in
    /// it, which its drawer says.
    Floor(String),
    /// Words, or none where there are none, of a figure that isn't the
    /// whole of what its name says, with what it is in words, which
    /// its drawer says: what a cell's own harness counts of its spend.
    Noted(String, String),
    At(i64, Form),
    /// A figure that exists and isn't read, with what it waits on in
    /// words, which its drawer says.
    Waits(String),
    Unsaid,
}

impl Says {
    /// Words where there are some, else that there's nothing to say.
    fn words(said: impl Into<String>) -> Self {
        Self::Words(said.into())
    }
}

/// How much an amount in the watch's words is, "about $1,590" as
/// 1590: what a floor its harness counts is weighed against where
/// the book that said the words holds no number beside them.
fn amount_of(said: &str) -> Option<f64> {
    let digits = said.trim_start_matches("about ").strip_prefix('$')?;
    digits.replace(',', "").parse().ok()
}

/// A page being made: the realm, the cell and the place's name.
struct Page<'r, 'a> {
    realm: &'r Realm<'a>,
    cell: &'r Cell<'a>,
    place: String,
}

impl<'a> Page<'_, 'a> {
    fn words(&self) -> &Words {
        &self.realm.inputs.words
    }

    fn session(&self) -> Session<'a> {
        self.cell.session
    }

    fn presence(&self) -> &'a Value {
        self.session().presence().unwrap_or(&Value::Null)
    }

    fn key(&self, id: &str) -> String {
        ready::key(&self.place, id)
    }

    /// A part's row: `word` names it and marks it, under `agents`.
    fn part(&self, id: &str, word: &str, side: Vec<Value>) -> Value {
        let words = self.words();
        json!({
            "key": self.key(id),
            "place": self.place,
            "kind": "part",
            "name": words.names.word(word),
            "depth": 0,
            "glyph": words.part_glyphs.word(word),
            "hue": "program",
            "side": Value::Array(side),
            "acts": [{"key": "verb:more", "step": "rows"}],
        })
    }

    /// A figure's row under the part `parent`, or under none: `word`
    /// names it, under `agents`. Return copies what it says.
    fn figure(&self, parent: Option<&str>, id: &str, word: &str, says: Says) -> Value {
        let words = self.words();
        // Why it says less than a whole figure: a floor leaves out what
        // an earlier id spent, and a mark waits on what its cause says.
        let why = match &says {
            Says::Floor(_) => Some(words.places.word(cell_spend::EARLIER)),
            Says::Waits(why) | Says::Noted(_, why) => Some(why.clone()),
            _ => None,
        };
        let (side, copy) = match says {
            Says::Floor(said) if said.is_empty() => {
                (vec![json!({"said": words.agents.word("unread")})], None)
            }
            Says::Words(said) | Says::Noted(said, _) if said.is_empty() => {
                let none = words.agents.word("none");
                (vec![json!({ "said": none })], Some(json!(none)))
            }
            Says::Words(said) | Says::Floor(said) | Says::Noted(said, _) => {
                (vec![json!({ "said": said })], Some(json!(said)))
            }
            Says::Each(parts) => {
                let copy = json!(Spoken::dotted(&parts));
                let side = parts.iter().map(|said| json!({ "said": said }));
                (side.collect(), Some(copy))
            }
            Says::At(at, form) => (vec![time::at(at, form)], Some(time::at(at, form))),
            Says::Waits(_) => (vec![json!({"said": words.agents.word("unread")})], None),
            Says::Unsaid => (Vec::new(), None),
        };
        let copy = copy.map(|copy| json!({"key": "verb:copy", "copy": copy}));
        let peek = why.is_some().then(page::peek);
        let acts: Vec<Value> = copy.into_iter().chain(peek).collect();
        let name = words.names.word(word);
        let mut row = json!({
            "key": self.key(id),
            "place": self.place,
            "kind": "figure",
            "name": name,
            "depth": u8::from(parent.is_some()),
            "side": side,
            "acts": acts,
        });
        if let Some(parent) = parent {
            row["parent"] = json!(self.key(parent));
        }
        if let Some(why) = why {
            row["drawer"] = json!({"title": name, "facts": [{"name": name, "said": why}]});
        }
        row
    }

    /// The same, with a step in to `place` ahead of its copy.
    fn door(&self, parent: &str, id: &str, word: &str, says: Says, place: &str) -> Value {
        let mut row = self.figure(Some(parent), id, word, says);
        if let Some(acts) = row["acts"].as_array_mut() {
            acts.insert(0, cells_place::step(place));
        }
        row
    }

    /// What spend-watch says of a span over `period`: its words, none
    /// where it says it in no words, unread with why, and nothing at
    /// all while shared. What its session spent, more than its quest's
    /// book holds, is a floor whose drawer says that it is.
    fn said(&self, span: Span, period: &str) -> Says {
        match span {
            Span::Hidden => Says::Unsaid,
            Span::Unread => Says::Waits(self.unspent()),
            Span::Said(said, _) => Says::words(said),
            Span::Short("", _) => Says::Floor(String::new()),
            Span::Short(said, _) => Says::Floor(cell_spend::floored(said)),
            Span::Session(said, _) => {
                let spend = &self.words().spend;
                let span = spend.word(own_cost::span_word(period));
                let why = spend.fill("sessionMore", &[("span", span)]);
                Says::Noted(cell_spend::floored(said), why)
            }
        }
    }

    /// Why a span the watch gives no words of waits: the watch has no
    /// reading that may be shown, or its reading says no such figure of
    /// the cell, which is all that can be told of one it names for
    /// another span, one it leaves out and one whose logs it wasn't
    /// brought.
    fn unspent(&self) -> String {
        let read = cell_spend::read(self.realm.inputs).is_some();
        let why = if read { "spanUnsaid" } else { "noReading" };
        self.words().spend.word(why).to_owned()
    }

    /// What the cell spent over `period` where the watch says no
    /// figure of it: what its own harness says its own calls cost
    /// (`own_cost.rs`), a floor while the span runs, with what that is
    /// in its drawer after why the watch says none. A span its harness
    /// counts nothing over, or says nothing of, waits on the watch:
    /// what the cell's runs cost is unknown, never nothing, and the
    /// drawer says which of the two its harness says. A floor that is
    /// a span's inside this one, being more than this one's own count,
    /// says last whose count it is.
    ///
    /// `day` is what the watch says of today in words, where it says
    /// so and today is inside the span: the span is never said below
    /// it, so where its harness says no floor, or one that is less, it
    /// says the watch's today as a floor, and that it is.
    fn own_over(&self, period: &str, day: Option<&str>) -> Says {
        let spend = &self.words().spend;
        let span = spend.word(own_cost::span_word(period));
        let with = |key: &str| {
            let word = spend.fill(key, &[("span", span)]);
            Spoken::dotted(&[self.unspent(), word])
        };
        let (usage, now) = (&self.presence()["usage"], self.realm.now_ms);
        let own = own_cost::floor(usage, period, now);
        // Words whose amount can't be read are weighed against no
        // floor its harness says, which then stands.
        let more = |said: &str| own.is_none_or(|own| amount_of(said).is_some_and(|day| day > own));
        if let Some(said) = day.filter(|said| more(said)) {
            return Says::Noted(cell_spend::floored(said), with("watchWithin"));
        }
        let within = || {
            let inner = spend.word(own_cost::span_word(own_cost::within(usage, period, now)?));
            Some(spend.fill("ownWithin", &[("span", span), ("within", inner)]))
        };
        match own_cost::over(usage, period, now) {
            Own::Floor(cost) => {
                let why = [with("ownCalls"), within().unwrap_or_default()];
                Says::Noted(Self::about(cost, true), Spoken::dotted(&why))
            }
            Own::Nothing => Says::Waits(with("ownNone")),
            Own::Older => Says::Waits(with("harnessOlder")),
            Own::Unsaid => Says::Waits(self.unspent()),
        }
    }

    /// An amount the watch's book of today serves (`day_figures.rs`):
    /// its words, a floor where it is one, and none where it is whole
    /// and under a cent. Its drawer says what it is made of, then what
    /// it is short of or leaves out; a floor of nothing is the mark,
    /// with the same causes. Nothing is said while the screen is
    /// shared.
    fn served(&self, amount: Amount) -> Says {
        if self.realm.inputs.sharing {
            return Says::Unsaid;
        }
        let spend = &self.words().spend;
        let notes = amount.notes.iter().map(|note| spend.word(note).to_owned());
        let causes: Vec<String> = amount.parts.into_iter().chain(notes).collect();
        let why = Spoken::dotted(&causes);
        if amount.floor && amount.said.is_empty() {
            Says::Waits(why)
        } else if causes.is_empty() {
            Says::words(amount.said)
        } else {
            Says::Noted(amount.said, why)
        }
    }

    /// What the cell's last answer cost, and when the watch says it
    /// answered: the watch's figure where its ledger holds one, which
    /// then alone speaks, else what its own harness says of it
    /// (`own_cost.rs`), after why the watch says none. The mark where
    /// neither says one, with the watch's cause and then its
    /// harness's: it has counted no answer yet, or is older than the
    /// figure. Nothing at all on a shared screen, an amount or why
    /// there is none, as each figure beside it.
    fn turn(&self) -> (Says, Option<i64>) {
        let inputs = self.realm.inputs;
        if inputs.sharing {
            return (Says::Unsaid, None);
        }
        let word = |key: &str| self.words().spend.word(key).to_owned();
        let cause = match day_figures::turn(inputs.spend.as_ref(), self.session().id()) {
            Ok(amount) => {
                let at = amount.at;
                return (self.served(amount), at);
            }
            Err(cause) => word(cause),
        };
        let with = |key: &str| Spoken::dotted(&[cause.clone(), word(key)]);
        let usage = &self.presence()["usage"];
        let says = match own_cost::last(usage) {
            Some(cost) => Says::Noted(Self::about(cost, false), with("turnOwn")),
            None if own_cost::counts(usage) => Says::Waits(with("turnNone")),
            None if usage.is_object() => Says::Waits(with("harnessOlder")),
            None => Says::Waits(cause),
        };
        (says, None)
    }

    /// An amount at list price, which is about, as a floor where
    /// `floor`; no words for one under a cent.
    fn about(cost: f64, floor: bool) -> String {
        if cost < 0.005 {
            return String::new();
        }
        if floor {
            cell_spend::own_floor(cost)
        } else {
            maybe_about(dollars(cost), true)
        }
    }

    /// What the session's usage says, by the drawer's ids for each.
    fn usage(&self, label: &str) -> String {
        let today = clock::date_of(self.realm.now_ms);
        let usage = self.presence().get("usage");
        figures::figures(usage, &today, &self.words().agents, &|id| id.to_owned())
            .into_iter()
            .find(|fact| fact.label == label)
            .map(|fact| fact.value)
            .unwrap_or_default()
    }

    /// Standing: how it stands, what it does and for how long, over how
    /// full its context is.
    fn standing(&self) -> Vec<Value> {
        const PART: &str = "standing";
        let words = self.words();
        let presence = self.presence();
        let stands = self.cell.stands;
        let doing = drawer::line(Some(presence), "now")
            .map(|(said, _)| said)
            .filter(|said| !said.is_empty())
            .unwrap_or_else(|| drawer::step(presence.get("stepDetail")));
        let since = cell_row::since(self.cell, self.realm);
        let moving = stands == Standing::Moving;
        let mut side = vec![json!({"said": words.agents.word(stands.id()), "keep": 3})];
        if let Some(hue) = stands.hue().filter(|hue| *hue != "muted") {
            side[0]["hue"] = json!(hue);
        }
        if !doing.is_empty() {
            side.push(json!({"said": doing, "keep": 2}));
        }
        if let Some(at) = since {
            let mut lasted = time::at(at, Form::Lasted);
            if moving {
                lasted["said"] = json!(words.agents.word("thisTurn"));
            }
            lasted["keep"] = json!(1);
            side.push(lasted);
        }
        let usage = presence.get("usage");
        let full = figures::fullness(usage);
        let mut part = self.part(PART, PART, side);
        part["glyph"] = json!(words.part_glyphs.word("cells"));
        if let Some(note) = cell_ask::note(self.realm, self.cell) {
            part["note"] = json!(note);
        }
        if full > 0.0 {
            // A bar draws a share, and warns of what it draws: a context
            // four-fifths full, whatever its cell's standing wears.
            part["graph"] = json!({"shape": "bar", "values": [full / 100.0],
                "warn": !figures::full(usage, &words.agents).is_empty()});
        }
        let waits = cell_row::waits_on(self.realm, self.cell)
            .unwrap_or_else(|| words.agents.word("nothing").to_owned());
        // When it came to stand as it does, the moment the part's own
        // lasted counts from, so the two say one reading; unread where
        // its record writes a time that can't be read, and in words
        // where it writes none.
        let stood = match since {
            Some(at) => Says::At(at, Form::Moment),
            None if cell_row::says_since(self.cell, self.realm) => {
                Says::Waits(words.cells.word("sinceUnread").to_owned())
            }
            None => Says::words(words.agents.word("notSaid")),
        };
        let turn = match since {
            Some(at) if moving => Says::At(at, Form::Lasted),
            _ => Says::words(""),
        };
        let last = presence
            .pointer("/usage/turns/last/at")
            .and_then(clock::ms_of)
            .map_or(Says::words(""), |at| Says::At(at, Form::Ago));
        let hears: Vec<&str> = presence["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let figure = |id: &str, word: &str, says: Says| self.figure(Some(PART), id, word, says);
        let inputs = self.realm.inputs;
        let rebuilt =
            cell_spend::rebuilt(inputs.spend.as_ref(), inputs.sharing, self.session().id());
        let mut context = figure("context", "context", Says::words(self.usage("context")));
        if let Some(graph) = part.get("graph") {
            context["graph"] = graph.clone();
        }
        vec![
            part,
            figure("doing", "step", Says::words(doing)),
            figure("waiting-on", "waits-on", Says::words(waits)),
            figure("this-turn", "this-turn", turn),
            figure("last-turn", "last-turn", last),
            figure("turns", "turns", Says::words(self.usage("turns"))),
            context,
            figure("rebuilt", "rebuilt", self.said(rebuilt, own_cost::TODAY)),
            figure("model", "model", Says::words(self.usage("model"))),
            figure("hears", "hears", Says::words(hears.join(" \u{b7} "))),
            figure("since", "since", stood),
        ]
    }

    /// What its record says it is doing, by the field of `doing`, where
    /// it says anything.
    fn doing(&self, field: &str) -> Option<&str> {
        let said = self.presence().pointer(&format!("/doing/{field}"));
        said.and_then(Value::as_str).filter(|said| !said.is_empty())
    }

    /// Plan's row under Work: the plan's id, the next item of it as its
    /// note, and a drawer to peek at where its record says what it last
    /// chose, the newest line of its quest's Journey.
    fn planned(&self) -> Value {
        let mut row = self.figure(
            Some("work"),
            "plan",
            "plan",
            Says::words(self.doing("plan").unwrap_or("")),
        );
        if let Some(next) = self.doing("next") {
            let next = self.words().agents.fill("next", &[("item", next)]);
            row["note"] = json!([{ "said": next }]);
        }
        if self.doing("chose").is_some() {
            row["drawer"] = json!(format!("{DRAWER}{}{PLAN}", self.session().address()));
            if let Some(acts) = row["acts"].as_array_mut() {
                acts.insert(0, json!({"key": "verb:details", "step": "drawer"}));
            }
        }
        row
    }

    /// Work: its quest, what it's for, its plan, the item it's on, what
    /// it works on and where, and its runs in the machine's queue.
    fn work(&self) -> Vec<Value> {
        const PART: &str = "work";
        let words = self.words();
        let session = self.session();
        let presence = self.presence();
        let title = session.quest_title();
        let on = presence["worksOn"].as_str().unwrap_or("");
        let about = drawer::about(on, &[&*title]);
        // The item it is on, as its record numbers it: no record says
        // how many a plan has or how many are done, which its quest's
        // own place reads from the plan.
        let item = presence.pointer("/doing/item").and_then(Value::as_u64);
        let item = item.map(|item| item.to_string()).unwrap_or_default();
        let tree = presence["trees"].get(0);
        let repository = tree.and_then(|tree| tree["repo"].as_str()).unwrap_or("");
        // A tree names its repository by the harness's key
        // (`github:owner/name`, or `local:` and a folder's name), which
        // the step keeps whole. Its short name is cut by the one rule a
        // network of a repository is matched to one by, so a folder's
        // name keeps a colon in it.
        let short = crate::network_repository::named(repository);
        let branch = tree.and_then(|tree| tree["branch"].as_str()).unwrap_or("");
        let jobs: Vec<&Value> = (self.realm.known.jobs.iter())
            .filter(|job| {
                job.pointer("/owner/session").and_then(Value::as_str) == Some(session.id())
            })
            .collect();
        let count = |state: &str| jobs.iter().filter(|job| job["state"] == state).count();
        let (running, waiting) = (count("running"), count("waiting"));
        let runs = match (running, waiting) {
            (0, 0) => String::new(),
            (_, 0) => (words.agents).fill("runningCount", &[("count", &running.to_string())]),
            (0, _) => (words.agents).fill("waitingCount", &[("count", &waiting.to_string())]),
            _ => words.agents.fill(
                "runningWaiting",
                &[
                    ("running", &running.to_string()),
                    ("waiting", &waiting.to_string()),
                ],
            ),
        };
        let queue = session::place_in_line(self.realm.known.jobs, session.id())
            .map(|place| (words.agents).fill("inLine", &[("place", &session::ordinal(place))]))
            .unwrap_or_default();
        let mut side = Vec::new();
        if !about.is_empty() {
            side.push(json!({"said": about, "keep": 1}));
        }
        if !runs.is_empty() {
            side.push(json!({"said": runs, "keep": 2}));
        }
        if side.is_empty() {
            side.push(json!({"said": words.agents.word("none")}));
        }
        let figure = |id: &str, word: &str, says: Says| self.figure(Some(PART), id, word, says);
        // Its heavy work is the queue's to show, so a row that says any
        // leads there, and one that says none leads nowhere.
        let queued = |id: &str, said: String| {
            if said.is_empty() {
                figure(id, id, Says::words(said))
            } else {
                self.door(PART, id, id, Says::words(said), QUEUE)
            }
        };
        // Only by an id of an id's shape, as its row copies one.
        let id = cell_row::quest(session);
        let quest = if id.is_empty() {
            figure("quest", "task", Says::words(""))
        } else {
            let place = ready::named(&["quest", id]);
            let mut row = self.door(PART, "quest", "task", Says::words(&*title), &place);
            row["acts"][1]["copy"] = json!(id);
            row
        };
        let lives = if repository.is_empty() {
            figure("repository", "repo", Says::words(""))
        } else {
            let place = ready::named(&["repository", repository]);
            self.door(PART, "repository", "repo", Says::words(short), &place)
        };
        // Its tree is a checkout of its repository, and Code lists a tree
        // only under its repository's row, so that row is where a tree
        // leads; one that names no tree says none and leads nowhere.
        let checked = if short.is_empty() || branch.is_empty() {
            figure("tree", "tree", Says::words(""))
        } else {
            let place = ready::named(&["repository", repository]);
            let says = Says::words(format!("{short}@{branch}"));
            self.door(PART, "tree", "tree", says, &place)
        };
        vec![
            self.part(PART, PART, side),
            quest,
            figure("mission", "mission", Says::words(mission::purpose(session))),
            self.planned(),
            figure("item", "item", Says::words(item)),
            figure("working-on", "works", Says::words(about)),
            lives,
            checked,
            queued("runs", runs),
            queued("queue", queue),
        ]
    }

    /// The live cells that work together with this one, by the node's
    /// own networks of that shape, in the one order of cells.
    fn talks_with(&self) -> Vec<&Cell<'a>> {
        let address = self.session().address();
        let mut with: Vec<&Cell<'a>> = Vec::new();
        for (_, network) in self.realm.inputs.networks.records() {
            let cells: Vec<&str> = network["cells"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if network["shape"] != "ties"
                || !cells.iter().any(|one| one.eq_ignore_ascii_case(address))
            {
                continue;
            }
            for one in cells {
                let Some(cell) = self.realm.cell(one).filter(|cell| cell.stands.lives()) else {
                    continue;
                };
                let other = cell.session.address();
                if other != address && !with.iter().any(|had| had.session.address() == other) {
                    with.push(cell);
                }
            }
        }
        let mut ordered: Vec<&Cell> = with;
        cell_row::in_order(&mut ordered, self.realm);
        ordered
    }

    /// Those it started, under a heading of their own: each a cell's
    /// row, a door to that cell's page, `LISTED_MOST` of them and past
    /// those one row counting the rest, a step in to the place that
    /// lists them all. A count with nothing under it would be a door to
    /// nowhere. Each is keyed as one started, since the same cell may
    /// stand above among those it talks with.
    fn started(&self, led: &Started<'_, 'a>, parent: &str) -> Vec<Value> {
        let cells = led.cells.as_slice();
        let Some(worst) = cells.get(LISTED_MOST..).and_then(|rest| rest.first()) else {
            return self.started_rows(cells, led.short, parent);
        };
        let words = self.words();
        let mut rows = self.started_rows(&cells[..LISTED_MOST], led.short, parent);
        let count = (cells.len() - LISTED_MOST).to_string();
        let name = words.agents.fill("moreCount", &[("count", &count)]);
        let to = ready::named(&[PLACE, self.session().address(), STARTED]);
        let mark = words.part_glyphs.word("cells");
        // The folded are in the one order, so the first of them is the
        // worst, and the row wears its role while it's awake, as a
        // lens's fold does.
        let hue = match worst.stands {
            stands if stands.rests() => "muted",
            stands => stands.hue().unwrap_or("program"),
        };
        let fold = page::fold(&self.place, "started:rest", &name, mark, &to)
            .under(parent)
            .with("depth", 1)
            .with("hue", hue);
        rows.push(fold.made());
        rows
    }

    /// The heading of those it started and a row for each of `cells`,
    /// or nothing where the book says it started none. Where none is
    /// known and the book holds a word nobody can be named from
    /// (`short`), the heading stands alone and says the unread mark:
    /// unknown is never said as none.
    fn started_rows(&self, cells: &[&Cell<'a>], short: bool, parent: &str) -> Vec<Value> {
        if cells.is_empty() && !short {
            return Vec::new();
        }
        let words = self.words();
        let heading = page::heading(&self.place, "started", words.names.word("started"))
            .under(parent)
            .with("depth", 1);
        let heading = if cells.is_empty() {
            heading.side(vec![json!({"said": words.agents.word("unread")})])
        } else {
            heading
        };
        let rows = cells.iter().map(|cell| {
            let mut row = cell_row::row(self.realm, cell, &self.place, Some(parent));
            row["key"] = json!(self.key(&format!("started:{}", cell.session.address())));
            row["depth"] = json!(1);
            row
        });
        std::iter::once(heading.made()).chain(rows).collect()
    }

    /// Cells: whom it works with, each as its own row, who started it,
    /// and those it started, each as its own row too.
    fn cells(&self) -> Vec<Value> {
        const PART: &str = "cells";
        let words = self.words();
        let address = self.session().address();
        let with = self.talks_with();
        let led = started(self.realm, address);
        let mut side = Vec::new();
        if !with.is_empty() {
            let count = with.len().to_string();
            side.push(
                json!({"said": words.agents.fill("talksWith", &[("count", &count)]),
                "keep": 2}),
            );
        }
        if let Some(count) = led.counted(words.agents.word("unread")) {
            side.push(
                json!({"said": words.agents.fill("startedCount", &[("count", &count)]),
                "keep": 1}),
            );
        }
        if side.is_empty() {
            side.push(json!({"said": words.agents.word("none")}));
        }
        let mut part = self.part(PART, PART, side);
        // None known and one that may be is a mark, which says why.
        if led.cells.is_empty() && led.short {
            let name = part["name"].clone();
            let why = words.cells.word("startedUnread");
            part["drawer"] = json!({"title": name, "facts": [{"name": name, "said": why}]});
            part["acts"] = json!([{"key": "verb:more", "step": "rows"}, page::peek()]);
        }
        let mut rows = vec![part];
        if !with.is_empty() {
            rows.push(json!({
                "key": self.key("heading:talks"),
                "place": self.place,
                "kind": "heading",
                "name": words.names.word("talks-with"),
                "depth": 1,
                "parent": self.key(PART),
                "acts": [],
            }));
        }
        for cell in with.into_iter().take(LISTED_MOST) {
            let mut row = cell_row::row(self.realm, cell, &self.place, Some(&self.key(PART)));
            row["depth"] = json!(1);
            rows.push(row);
        }
        // Who started it is read as the node reads it (started_by.rs).
        // A cell is said by its row's name; an address no cell goes by
        // as an address is said, in capitals. The realm finds a cell
        // by an address it only lists too, which names nobody here:
        // whoever lists another's address would else be said to have
        // started. A starter that has since taken up another address
        // is so said as the address the book holds: the node books a
        // starter by what it went by as it asked and follows it no
        // further.
        // The cell that started it has a page of its own, which the row
        // leads to; he has none, and neither has an address nobody goes
        // by, so those stay figures.
        let mut starter = None;
        let by = match started_by::of(self.session()) {
            Starter::Cell(by) => {
                let found = self.realm.cell(by);
                match found.filter(|cell| cell.session.address().eq_ignore_ascii_case(by)) {
                    Some(cell) => {
                        let row = cell_row::row(self.realm, cell, &self.place, None);
                        starter = Some(cell.session.address());
                        Says::words(row["name"].as_str().unwrap_or(by))
                    }
                    None => Says::words(capitals(by)),
                }
            }
            Starter::He => Says::words(words.agents.word("you")),
            // A word of the node's that names nobody is told apart from
            // a record that says nothing of who started it.
            Starter::Unread => {
                let unread = started_by::unreadable(self.session());
                let why = if unread {
                    "starterUnread"
                } else {
                    "starterUnsaid"
                };
                Says::Waits(words.cells.word(why).to_owned())
            }
        };
        rows.push(match starter {
            Some(address) => {
                let place = ready::named(&[PLACE, address]);
                let mut row = self.door(PART, "started-by", "started-by", by, &place);
                row["thing"] = json!(format!("cell:{address}"));
                row
            }
            None => self.figure(Some(PART), "started-by", "started-by", by),
        });
        rows.extend(self.started(&led, &self.key(PART)));
        rows
    }

    /// Networks: those the node says hold this cell, the first by name
    /// and the rest counted, each its own row under the part as its
    /// place makes it (surveyed.rs): `LISTED_MOST` of them, and past
    /// those one row counting the rest, a step in to the place that
    /// lists them all.
    fn networks(&self) -> Vec<Value> {
        let words = self.words();
        let address = self.session().address();
        let parent = self.key("networks");
        let (mut rows, held) = surveyed::networks_of(self.realm, address, &self.place, &parent);
        if held > LISTED_MOST {
            rows.truncate(LISTED_MOST);
            let count = (held - LISTED_MOST).to_string();
            let name = words.agents.fill("moreCount", &[("count", &count)]);
            let to = ready::named(&[PLACE, address, NETWORKS]);
            let mark = words.part_glyphs.word("networks");
            let fold = page::fold(&self.place, "networks:rest", &name, mark, &to)
                .under(&parent)
                .with("depth", 1);
            rows.push(fold.made());
        }
        let first = rows.first().and_then(|row| row["name"].as_str());
        let mut side = Vec::new();
        if let Some(first) = first {
            side.push(json!({"said": first, "keep": 2}));
        }
        if held > 1 {
            let more = (held - 1).to_string();
            side.push(json!({"said": words.agents.fill("more", &[("count", &more)]), "keep": 1}));
        }
        if side.is_empty() {
            side.push(json!({"said": words.agents.word("none")}));
        }
        let part = self.part("networks", "networks", side);
        std::iter::once(part).chain(rows).collect()
    }

    /// Its machine, a step in to that machine's own page, which says how
    /// the machine stands. Its name is said at the row's right, as every
    /// other part of the page says its value: a note is drawn on the
    /// chosen row alone, so said there the row said nothing at rest.
    /// It is said as its node calls it (called.rs), while its `thing`,
    /// its place and what the row holds keep its whole name.
    fn machine(&self) -> Vec<Value> {
        let words = self.words();
        let name = self.session().machine();
        if name.is_empty() {
            return Vec::new();
        }
        vec![json!({
            "key": self.key("machine"),
            "place": self.place,
            "kind": "machine",
            "name": words.names.word("machine"),
            "depth": 0,
            "thing": format!("machine:{name}"),
            "side": [{"said": self.realm.called(name), "keep": 1}],
            "glyph": words.part_glyphs.word("machines"),
            "hue": "machine",
            "acts": [cells_place::step(&ready::named(&["machine", name])),
                {"key": "verb:details", "step": "drawer"}],
            "drawer": format!("drawer:machine:{name}"),
            "held": {"name": name},
        })]
    }

    /// AI Spend: what spend-watch says this session spent, by the hour,
    /// the day, the week and the month, its own and its runs', and the
    /// budget it draws on. Its amounts stand as a network's and a
    /// machine's do (`surveyed.rs`'s `spend_seen`): nothing is said
    /// while the screen is shared, and a day spend-watch didn't read is
    /// unread. Of a day it read, a cell it says nothing of is unread
    /// too: its book of spans holds only sessions that spent, this
    /// month or in the last seven days, on the machines whose logs it
    /// is brought, so nothing in it tells a cell that spent none from
    /// one it never read. Where a month's sum over the cell counts it
    /// as nothing all the same (`cell_spend.rs`'s `quiet`), each says
    /// none.
    fn spend(&self) -> Vec<Value> {
        const PART: &str = "spend";
        let words = self.words();
        let id = self.session().id();
        let inputs = self.realm.inputs;
        let watch = cell_spend::read(inputs);
        let why = |key: &str| Says::Waits(words.spend.word(key).to_owned());
        // The watch says a span under a cent as no words, which the
        // figure then says as none.
        let quiet = self.realm.quiet(id);
        // A span the cell's id began inside, after an earlier id held
        // its address, is a floor: the book says that id's alone.
        // Where the book by quest names the cell's own quest, the span
        // is that quest's and whole.
        let (session, now) = (self.session(), self.realm.now_ms);
        let who = cell_spend::Who::of(session);
        let short = |period: &str| cell_spend::short(inputs.spend.as_ref(), session, now, period);
        // Where the watch says a figure of the cell it alone speaks;
        // where it says none, the cell's own harness may.
        // Today is inside the week and the month, so neither is said
        // below what the watch says of it, its session's among it.
        let day = match cell_spend::over(inputs, quiet, who, "today") {
            Span::Said(said, _) | Span::Session(said, _) if !said.is_empty() => Some(said),
            _ => None,
        };
        let over = |period: &str| match cell_spend::over(inputs, quiet, who, period)
            .floor(short(period))
        {
            Span::Unread => self.own_over(period, day.filter(|_| period != "hour")),
            span => self.said(span, period),
        };
        let (today, hour) = (over("today"), over("hour"));
        // The row says what its Today under it does, never one unread
        // over the other read.
        let side = match &today {
            Says::Words(today) | Says::Floor(today) | Says::Noted(today, _)
                if !today.is_empty() =>
            {
                vec![json!({"said": words.agents.fill("today", &[("spent", today)]), "keep": 2})]
            }
            Says::Words(_) | Says::Noted(..) => page::unspent(&words.places, SpendSeen::Read),
            Says::Unsaid => page::unspent(&words.places, SpendSeen::Hidden),
            _ => page::unspent(&words.places, SpendSeen::Unread),
        };
        // Its own and its runs are figures of the watch's book of
        // today, by its id alone, so where that id began today after an
        // earlier one they are floors. One the book leaves out says
        // why, and a cell it doesn't name says what its Today does.
        let began = cell_spend::began_inside(session, now, "today");
        let own = self.own_today(&today, began);
        let runs = self.runs_today(&today, began);
        // When the watch says its last answer came is said after what
        // the figure is, in its drawer.
        let (turn, answered) = self.turn();
        let budget = inputs.budgets.as_ref().and_then(|budgets| {
            let name = budgets["sessions"][id].as_str()?;
            let all = budgets["budgets"].as_array()?;
            let label = all.iter().find(|one| one["name"] == name)?["label"].as_str()?;
            Some((name, label))
        });
        let figure = |id: &str, word: &str, says: Says| self.figure(Some(PART), id, word, says);
        let mut part = self.part(PART, PART, side);
        // The part says the mark its Today does, and why with it: what
        // it waits on, or that a floor of nothing leaves out what an
        // earlier id spent. One its own harness says is no whole, and
        // says what it is.
        let cause = match &today {
            Says::Waits(cause) | Says::Noted(_, cause) => Some(cause.clone()),
            Says::Floor(said) if said.is_empty() => Some(words.places.word(cell_spend::EARLIER)),
            _ => None,
        };
        if let Some(cause) = cause {
            let name = part["name"].clone();
            part["drawer"] = json!({"title": name, "facts": [{"name": name, "said": cause}]});
            part["acts"] = json!([{"key": "verb:more", "step": "rows"}, page::peek()]);
        }
        if let Some(graph) = watch.and_then(|watch| watch["sessionsToday"][id].get("graph")) {
            part["graph"] = graph.clone();
        }
        // What its own quest delivered and, under that, what the hyphae
        // under it did, as the daily measure last wrote them. Their
        // rows say counts and no amount, so they stand while the screen
        // is shared too; their drawers then leave their amounts out.
        let parent = self.key(PART);
        let under = (self.place.as_str(), parent.as_str());
        let asked = delivered::Asked {
            quest: who.quest,
            now_ms: now,
            sharing: inputs.sharing,
        };
        let delivered = delivered::rows(&words.places, &inputs.missions, &asked, under);
        let ran = matches!(&runs, Says::Words(said) | Says::Floor(said) | Says::Noted(said, _)
            if !said.is_empty());
        let mut rows = vec![
            part,
            figure("spend:today", "spend:today", today),
            figure("spend:hour", "spend:hour", hour),
            figure("spend:week", "spend:week", over("week")),
            figure("spend:month", "spend:month", over("month")),
            figure("spend:own", "own", own),
            // What its runs cost leads to the runs, where it says they
            // cost anything: one that says none, a mark or nothing at all
            // names no run to find there.
            if ran {
                self.door(PART, "spend:runs", "spend:runs", runs, RUNS)
            } else {
                figure("spend:runs", "spend:runs", runs)
            },
            figure("spend:tokens", "tokens", Says::words(self.usage("tokens"))),
            figure("spend:cache", "cache", Says::words(self.usage("cache"))),
            page::timed(figure("spend:turn", "spend:turn", turn), answered),
            match budget {
                Some((name, label)) => {
                    let place = ready::named(&["budget", name]);
                    self.door(PART, "spend:budget", "budget", Says::words(label), &place)
                }
                // No book of budgets read is told apart from one that
                // names none for this cell.
                None if inputs.budgets.is_none() => {
                    figure("spend:budget", "budget", why("budgetsUnread"))
                }
                None => figure("spend:budget", "budget", why("budgetUnnamed")),
            },
        ];
        rows.extend(delivered);
        rows
    }

    /// Why a figure of the day isn't said, or nothing at all while the
    /// screen is shared: a cause there would say the cell spent.
    fn unseen(&self, why: String) -> Says {
        if self.realm.inputs.sharing {
            Says::Unsaid
        } else {
            Says::Waits(why)
        }
    }

    /// Its Own: what the watch's book of today says the cell's own
    /// calls cost, a floor where its id `began` today after an earlier
    /// one. A cell the book doesn't name says what is known of its
    /// `today`, which is known of its own: none of a day under a cent,
    /// the mark of a floor of nothing, its harness's floor, which
    /// counts its own calls alone, or the cause its Today waits on. An
    /// amount its Today says is no figure of its own: its runs are in
    /// it.
    fn own_today(&self, today: &Says, began: bool) -> Says {
        let spend = self.realm.inputs.spend.as_ref();
        match day_figures::own(spend, self.session().id(), began) {
            Figure::Said(amount) => self.served(amount),
            Figure::Waits(cause) => self.unseen(self.words().spend.word(cause).to_owned()),
            Figure::Unnamed => match today {
                Says::Noted(said, cause) => Says::Noted(said.clone(), cause.clone()),
                Says::Waits(cause) => Says::Waits(cause.clone()),
                Says::Words(said) if said.is_empty() => Says::words(""),
                Says::Floor(said) if said.is_empty() => Says::Floor(String::new()),
                _ => self.unseen(self.unspent()),
            },
        }
    }

    /// Its Runs: what the book of today says the runs the cell started
    /// cost, a floor as its own is. The watch runs on this machine and
    /// reads its run table alone. Its book names each session that
    /// spent a cent, so one it leaves out whose `today` is whole and
    /// under a cent started no run that ended today, where the watch
    /// counts its runs at all: on its own machine. A far cell's are in
    /// no figure of the watch's, a Today under a cent among them, and
    /// its harness counts no run. A floor of nothing leaves out what
    /// an earlier id's runs cost.
    fn runs_today(&self, today: &Says, began: bool) -> Says {
        let words = self.words();
        let session = self.session();
        let far = !session.here();
        let spend = self.realm.inputs.spend.as_ref();
        match day_figures::runs(spend, session.id(), began, far) {
            Figure::Said(amount) => self.served(amount),
            Figure::Waits(cause) => self.unseen(words.spend.word(cause).to_owned()),
            Figure::Unnamed => match today {
                Says::Words(said) if said.is_empty() && !far => {
                    let notes = vec![day_figures::GOING];
                    self.served(Amount {
                        notes,
                        ..Amount::default()
                    })
                }
                Says::Words(said) if said.is_empty() => {
                    Says::Waits(words.spend.word(day_figures::ELSEWHERE).to_owned())
                }
                Says::Floor(said) if said.is_empty() => Says::Floor(String::new()),
                _ => self.unseen(self.unspent()),
            },
        }
    }

    /// Footprint: what the cell uses of its machine, as its node says
    /// it (`cell_uses.rs`): the processor it keeps busy and its memory
    /// on the part, then each figure, and in the part's drawer why one
    /// isn't said. What it uses is asked of the node only while a
    /// place that shows it is watched, so the page asks. Its trees and
    /// its log say what its node says they hold, a measure cut short as a
    /// floor, and Traffic what its machine's firewall counted of it
    /// (`cell_traffic.rs`).
    fn footprint(&self) -> Vec<Value> {
        const PART: &str = "footprint";
        let words = self.words();
        self.realm.inputs.measured.wants_holds();
        let worded = cell_uses::worded(self.realm, self.cell);
        let side = match worded.side.as_slice() {
            [only] => vec![json!({ "said": only })],
            many => {
                let keeps = (1..=many.len()).rev();
                let kept = |(said, keep)| json!({"said": said, "keep": keep});
                many.iter().zip(keeps).map(kept).collect()
            }
        };
        let mut part = self.part(PART, PART, side);
        part["hue"] = json!("machine");
        if let Some(drawer) = worded.drawer(words, words.names.word(PART)) {
            part["drawer"] = drawer;
            if let Some(acts) = part["acts"].as_array_mut() {
                acts.push(page::peek());
            }
        }
        let read = cell_uses::FIGURES.into_iter().zip(worded.figures);
        // A figure with no parts waits on what its part's drawer says.
        let cause = worded.cause.clone().unwrap_or_default();
        let waits = || Says::Waits(cause.clone());
        let read = read.map(|(id, parts)| (id, parts.map_or_else(waits, Says::Each)));
        let kept = |kept: cell_uses::Kept| match (kept.said, kept.why) {
            (Some(said), Some(why)) => Says::Noted(said, why),
            (Some(said), None) => Says::Words(said),
            (None, why) => Says::Waits(why.unwrap_or_default()),
        };
        let disk = [("trees", kept(worded.trees)), ("log", kept(worded.log))];
        std::iter::once(part)
            .chain(read.chain(disk).map(|(id, says)| {
                let id = format!("footprint:{id}");
                self.figure(Some(PART), &id, &id, says)
            }))
            .chain([self.traffic(PART, worded.traffic)])
            .collect()
    }

    /// Traffic, under the part `parent`: what crossed its machine's
    /// edge, sent then received, and since when, with each count, what
    /// stayed on its machine and a day at this rate in its drawer; or
    /// words where no figure exists, and the mark where one does and
    /// can't be said, with why in its drawer. Return copies the two
    /// counts, which stand without the moment they began.
    fn traffic(&self, parent: &str, worded: cell_traffic::Worded) -> Value {
        const ID: &str = "footprint:traffic";
        let (side, since, facts) = match worded {
            cell_traffic::Worded::Counted { side, since, facts } => (side, since, facts),
            cell_traffic::Worded::Words(said, why) => {
                return self.figure(Some(parent), ID, ID, Says::Noted(said, why));
            }
            cell_traffic::Worded::Waits(why) => {
                return self.figure(Some(parent), ID, ID, Says::Waits(why));
            }
        };
        let words = self.words();
        let mut row = self.figure(Some(parent), ID, ID, Says::Each(side));
        let began = time::said(since, Form::Moment, words.footprint.word("trafficSince"));
        if let Some(side) = row["side"].as_array_mut() {
            side.push(began);
        }
        if let Some(acts) = row["acts"].as_array_mut() {
            acts.push(page::peek());
        }
        row["drawer"] = json!({"title": row["name"], "facts": facts});
        row
    }

    /// Landed: how many of today's landings are this cell's, a step in
    /// to Landed.
    fn landed(&self) -> Vec<Value> {
        let words = self.words();
        let records = self.realm.landed();
        let today = clock::date_of(self.realm.now_ms);
        let address = self.session().address();
        let its = Its::of(&records, &today, |by| by == address);
        let count = its.today();
        let said = if count == 0 {
            words.agents.word("noneToday").to_owned()
        } else {
            (words.agents).fill("todayCount", &[("count", &count.to_string())])
        };
        // Its own landings stand under it, each a door to its row in
        // Landed; with none under it the part steps nowhere.
        let mut part = self.part("landed", "landed", vec![json!({ "said": said })]);
        let under = its.rows(&words.places, &self.place, &self.key("landed"));
        if under.is_empty() {
            part["acts"] = json!([]);
        }
        let under = under.into_iter().map(page::Row::made);
        std::iter::once(part).chain(under).collect()
    }

    /// What names it, each to copy, apart from the parts by a gap.
    fn names(&self) -> Vec<Value> {
        let session = self.session();
        let figure = |id: &str, word: &str, said: &str| {
            let mut row = self.figure(None, id, word, Says::words(said));
            row["identifies"] = json!(true);
            row
        };
        let mut rows = vec![
            figure("address", "address", session.address()),
            figure("quest-id", "quest-id", cell_row::quest(session)),
            figure("session", "session", session.id()),
            figure("folder", "folder", session.folder()),
        ];
        rows[0]["gap"] = json!(true);
        rows
    }

    /// Its acts as rows, each doing on Return what the act does on the
    /// cell's own row, apart from what names it by a gap.
    fn acts(&self) -> Vec<Value> {
        let words = self.words();
        let mut rows: Vec<Value> = cell_row::acts_of(self.realm, self.cell)
            .into_iter()
            .filter_map(|act| {
                let key = act["key"].as_str()?.to_owned();
                let id = key.strip_prefix("verb:agent:")?.to_owned();
                (!NOT_ROWS.contains(&key.as_str())).then(|| {
                    json!({
                        "key": self.key(&format!("act:{id}")),
                        "place": self.place,
                        "kind": "act",
                        "name": words.acts.word(&id),
                        "depth": 0,
                        "glyph": words.act_glyphs.word(&id),
                        "hue": "action",
                        "acts": [act],
                    })
                })
            })
            .collect();
        if let Some(first) = rows.first_mut() {
            first["gap"] = json!(true);
        }
        rows
    }
}

/// The page of the cell `rest` names, with its headline: how it stands
/// and what it's called.
pub fn made(realm: &Realm, rest: &[String]) -> Option<ready::Made> {
    let (address, list) = match rest {
        [address] => (address, None),
        [address, list] if list == NETWORKS || list == STARTED => (address, Some(list)),
        _ => return None,
    };
    // A page is told to whoever watches the place it's keyed by, so one
    // asked for by another spelling of its cell's address, or by one the
    // cell only lists after its own, is no page: its watch would be
    // answered nothing.
    let cell = (realm.cell(address)).filter(|cell| cell.session.address() == address)?;
    match list {
        Some(list) if list == NETWORKS => return Some(networks(realm, address)),
        Some(_) => return led(realm, address),
        None => {}
    }
    let page = Page {
        realm,
        cell,
        place: ready::named(&[PLACE, cell.session.address()]),
    };
    let rows: Vec<Value> = [
        page.standing(),
        page.work(),
        page.cells(),
        page.networks(),
        page.machine(),
        page.spend(),
        page.footprint(),
        page.landed(),
        page.names(),
        page.acts(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let row = cell_row::row(realm, cell, &page.place, None);
    let head = json!({
        "said": Tally::said(row["side"].as_array().map_or(&[], Vec::as_slice)),
        "name": row["name"],
    });
    Some(ready::Made {
        rows,
        beside: vec![ready::head(&page.place, &head)],
    })
}

/// Every network holding the cell at `address`, the place its page's
/// fold of them steps in to: each as Networks lists it, a list under a
/// page, which has no headline of its own.
fn networks(realm: &Realm, address: &str) -> ready::Made {
    let place = ready::named(&[PLACE, address, NETWORKS]);
    let (mut rows, _) = surveyed::networks_of(realm, address, &place, "");
    // Under nothing here: the list is the place's own.
    for row in &mut rows {
        row["depth"] = json!(0);
        if let Some(row) = row.as_object_mut() {
            row.remove("parent");
        }
    }
    ready::Made {
        rows,
        beside: Vec::new(),
    }
}

/// Every live cell the cell at `address` started, the place its page's
/// fold of them steps in to: each a cell's row as every list of cells
/// makes it, a list under a page, which has no headline of its own.
/// No place where it started none.
fn led(realm: &Realm, address: &str) -> Option<ready::Made> {
    let place = ready::named(&[PLACE, address, STARTED]);
    let rows: Vec<Value> = (started(realm, address).cells.into_iter())
        .map(|cell| cell_row::row(realm, cell, &place, None))
        .collect();
    (!rows.is_empty()).then(|| ready::Made {
        rows: page::bounded(&place, rows, &realm.inputs.words.places),
        beside: Vec::new(),
    })
}

/// A fact of the session's drawer as the mycelium's places say one: its
/// name and what it says, the rest as it was. One that says when, as an
/// answer does when it came, says it after its words as a place's item
/// says a time: `{time}` where the shell words it, as a moment, so when
/// it came is still read where today's drawer said it.
fn fact(mut fact: Value) -> Value {
    if let Some(said) = fact.as_object_mut() {
        for (old, new) in [("label", "name"), ("value", "said")] {
            if let Some(held) = said.remove(old) {
                said.insert(new.to_owned(), held);
            }
        }
        if let Some(at) = said.remove("at").and_then(|time| time["at"].as_i64()) {
            let words = said.get("said").and_then(Value::as_str).unwrap_or("");
            let timed = if words.is_empty() {
                "{time}".to_owned()
            } else {
                format!("{words} \u{b7} {{time}}")
            };
            said.insert("said".to_owned(), json!(timed));
            said.insert("at".to_owned(), json!(at));
            said.insert("as".to_owned(), json!("moment"));
        }
    }
    fact
}

/// The drawer of Plan's row on the page of the cell at `address`: what
/// it last chose, the newest line of its quest's Journey, which the row
/// has no room for. None where its record says none.
fn plan_drawer(realm: &Realm, address: &str) -> Option<Value> {
    let cell = (realm.cell(address)).filter(|cell| cell.session.address() == address)?;
    let chose = cell.session.presence()?.pointer("/doing/chose")?.as_str()?;
    let names = &realm.inputs.words.names;
    let fact = json!({"name": names.word("journey"), "said": chose, "words": true});
    let drawer = json!({"title": names.word("plan"), "facts": [fact]});
    (!chose.is_empty()).then(
        || json!({"key": format!("{DRAWER}{address}{PLAN}"), "kind": "drawer", "drawer": drawer}),
    )
}

/// The drawer of the cell at `address`: its session's drawer as today's
/// rows make it, under the cell's key, saying where it runs.
pub fn drawer(realm: &Realm, address: &str) -> Option<Value> {
    if let Some(address) = address.strip_suffix(PLAN) {
        return plan_drawer(realm, address);
    }
    // By the address its key is made of alone, as its page is.
    let cell = (realm.cell(address)).filter(|cell| cell.session.address() == address)?;
    let inputs = realm.inputs;
    let words = &inputs.words;
    let needs = |quest: &str| inputs.needs(quest);
    let today = clock::date_of(realm.now_ms);
    let quiet = |id: &str| realm.quiet(id);
    let called = |name: &str| realm.called(name).to_owned();
    let known = drawer::Known {
        needs: &needs,
        spend: inputs.spend.as_ref(),
        budgets: inputs.budgets.as_ref(),
        sharing: inputs.sharing,
        today: &today,
        now_ms: realm.now_ms,
        quiet: &quiet,
        called: &called,
    };
    let mut whole = drawer::drawer(cell.session, false, words, &known);
    // What he asked and its answer lead, as today's rows have them.
    if let Some(answer) = realm.answer(address) {
        let sessions: Vec<Session> = realm.cells().iter().map(|cell| cell.session).collect();
        let called = |name: &str| session::called(&sessions, name);
        let facts = answered::facts(answer, &words.names, &called);
        drawer::talked(&mut whole, facts);
    } else if let Some(waits) = realm.waiting(address) {
        // One still on its way leads the same, with how far it's come.
        let (parts, stages) = (&words.talk_parts, &words.talk_stages);
        let facts = answered::waiting_facts(waits, &words.names, parts, stages);
        drawer::talked(&mut whole, facts);
    }
    let mut drawn = whole["drawer"].take();
    for part in ["facts", "nerd"] {
        if let Some(facts) = drawn[part].as_array_mut() {
            *facts = std::mem::take(facts).into_iter().map(fact).collect();
        }
    }
    // What holds a stuck cell leads what it waits on among its facts,
    // as on its page (`cell_row::waits_on`): ahead of its strip's own
    // line and the time that was said at, which said alone hid why the
    // cell is stuck (B3QV1X, 2026-12-17).
    let waits = words.names.word("waits-on");
    if let Some(held) = cell_row::held_on(realm, cell)
        && let Some(facts) = drawn["facts"].as_array_mut()
    {
        let strip = drawer::line(cell.session.presence(), "waitingOn").map(|(said, _)| said);
        match facts.iter_mut().find(|fact| fact["name"] == waits) {
            Some(_) if strip.as_deref() == Some(held.as_str()) => {}
            Some(fact) => {
                let said = fact["said"].as_str().unwrap_or_default().to_owned();
                fact["said"] = json!(Spoken::dotted(&[held, said]));
            }
            None => facts.push(json!({"name": waits, "said": held})),
        }
    }
    cell_ask::laid(&mut drawn, cell.session, &words.names);
    if let Some(at) = last_spoke::at(cell.session, realm.now_ms) {
        last_spoke::laid(&mut drawn, &words.names, at);
    }
    // What it uses is folded away last, as its page's Footprint says
    // it, and asked of its node while the drawer is watched.
    inputs.measured.wants_holds();
    let names = ["footprint", "footprint:processes"].map(|id| words.names.word(id));
    let used = cell_uses::worded(realm, cell).folded(names[0], names[1]);
    match drawn["nerd"].as_array_mut() {
        Some(fold) => fold.extend(used),
        None => drawn["nerd"] = json!(used),
    }
    // The eyebrow is the word he calls the cell by, then where it runs,
    // as its machine is said everywhere (called.rs): its address alone
    // where no machine is known.
    let address = cell.session.address();
    let machine = realm.called(cell.session.machine());
    let eyebrow = [address, machine].map(|said| json!({"said": said}));
    let eyebrow = eyebrow.iter().filter(|part| part["said"] != "");
    drawn["eyebrow"] = json!(Tally::said(&eyebrow.cloned().collect::<Vec<_>>()));
    // Both are names from the world, which the shell sets as written
    // where told so, and in capitals otherwise.
    drawn["eyebrowNames"] = json!(true);
    let key = format!("{DRAWER}{}", cell.session.address());
    Some(json!({"key": key, "kind": "drawer", "drawer": drawn}))
}

#[cfg(test)]
#[path = "cell_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cell_page_spend_tests.rs"]
mod spend_tests;

#[cfg(test)]
#[path = "cell_page_own_tests.rs"]
mod own_tests;

#[cfg(test)]
#[path = "cell_page_day_tests.rs"]
mod day_tests;

#[cfg(test)]
#[path = "cell_page_quest_tests.rs"]
mod quest_tests;
