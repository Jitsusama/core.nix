//! What each session asks Joel, as For You's Needs You lists it: one
//! `want` record per session running or parked whose want is truly his
//! (`joels::asks_joel`), never one whose want is an action, since that's
//! one of its own items, which For You lists itself (Holding.wanting),
//! nor one asking for a secret, which is put to him where his yes
//! releases it, wherever that is set up (joels.rs says where).
//! Each says what it asked, since when, whether it's parked, and the
//! answers it offers to a single question (harness #1394), the one it
//! recommends first, so the shell reads them rather than parsing every
//! session's presence (KRINS0 item 2). Answering is asked of the daemon
//! too (`answer_of`), which finds the want by the session's address; the
//! shell names the want it was shown, and one the session no longer asks
//! is refused. Each says too whether it rings the
//! shell's bell (`rings`) and who it is (`known`), by which the shell
//! rings once for each (Sessions.qml's stopped), so the shell judges no
//! want itself (KRINS0 item 4, ending #3853's stopgap). The mark a
//! session leaves where a panel went unanswered says so as served, and
//! rings for nothing where its panel reached here (`unanswered`). Joel
//! may put one
//! off for an hour (`PutOff`), and it says so and rings for none of it, so
//! the shell leaves it out of what needs him until then. He may save one
//! for later too, which is put off with no hour: until he brings it back
//! or it asks something new (`NotNow`).
//!
//! What a rehearsal asks is none of his (joels/rehearsed.rs): the same
//! making makes it a record of a kind of its own, held apart from his
//! and answered by a hand (rehearsed.rs).
//!
//! Long because a want's record, its putting off, its ring and the
//! answer steered to it are each read from the same session's presence,
//! and their cases share its stand-in sessions.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::acts;
use crate::address::{asked_by, capitals};
use crate::by_page;
use crate::clock;
use crate::joels::rehearsed::row_says;
use crate::joels::{self, JoelCan};
use crate::receipts;
use crate::session::{Lives, Session};

mod bid;
mod gave_way;
pub mod kept;
mod own_words;
pub(crate) mod parts;
pub mod pressed;
pub mod rehearsed;
pub mod relayed;
mod summed;
pub mod unanswered;

/// The kind of a session's want record.
pub const KIND: &str = "want";

/// The place its keys are under, Agents'.
const PLACE: &str = "agents";

/// The want records served last, for answering one, with what the
/// journal was told of them: shared between the daemon's loop, which
/// holds them, and its asks.
#[derive(Clone, Default)]
pub struct Wants(Arc<Mutex<Held>>);

/// What `Wants` keeps under its lock.
#[derive(Default)]
struct Held {
    /// The want records of the last making.
    records: Vec<Value>,
    /// What the journal was told of the things they ask.
    said: Said,
}

impl Wants {
    /// Holds the wants among `records` from now on, and says a line for
    /// the journal of each thing asked that wasn't held until now, at
    /// `now_ms` (`reached`).
    #[must_use = "its lines are the journal's"]
    pub fn hold<'a>(&self, records: impl Iterator<Item = &'a Value>, now_ms: i64) -> Vec<String> {
        let held: Vec<Value> = records
            .filter(|record| record["kind"] == KIND)
            .cloned()
            .collect();
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Held { records, said } = &mut *kept;
        let lines = said.reached(records, &held, now_ms);
        *records = held;
        lines
    }

    /// As [`Self::hold`], of what rehearsals ask among `records`
    /// (rehearsed.rs), held apart from what he is asked: its lines
    /// say each that came, changed what it would serve or left, one
    /// that left said with whether its `known` is among `answered`.
    #[must_use = "its lines are the journal's"]
    pub fn hold_rehearsed<'a>(
        &self,
        records: impl Iterator<Item = &'a Value>,
        answered: &[String],
        now_ms: i64,
    ) -> Vec<String> {
        let held: Vec<Value> = records
            .filter(|record| record["kind"] == rehearsed::KIND)
            .cloned()
            .collect();
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Held { records, said } = &mut *kept;
        let lines = rehearsed::moved(said, (records, &held), answered, now_ms);
        *records = held;
        lines
    }

    /// Whether a record held asks under `address`, in capitals.
    #[must_use]
    pub fn asks_under(&self, address: &str) -> bool {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let under = |one: &Value| one["address"].as_str().map(capitals).as_deref() == Some(address);
        held.records.iter().any(under)
    }

    /// Answers a want, steered through the node at `node`, refused where
    /// there's none; None for any ask but an answer.
    pub fn answer(&self, said: &Value, node: Option<&Path>, now_ms: u128) -> Option<Value> {
        self.answer_by(said, node, now_ms, None)
    }

    /// [`Self::answer`] for an answer pressed on `surface`, the surface
    /// the shell, proved the sender, says a key pressed it on, none where
    /// none, which the node is told with the steer (acts.rs's `done_by`).
    ///
    /// What the choice it picks bids of a post in his name is the
    /// node's to keep first (bid.rs), and the answer goes only once the
    /// node says it keeps the bidding; else it is refused for the bid,
    /// saying why.
    pub fn answer_by(
        &self,
        said: &Value,
        node: Option<&Path>,
        now_ms: u128,
        surface: Option<&str>,
    ) -> Option<Value> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let steer = answer_of(said, &held.records, now_ms)?;
        if let Some(line) = gave_way::line(said, &held.records, &steer) {
            crate::rehearsal::say(&line);
        }
        let bid = steer.as_ref().ok().and_then(|steer| {
            let address = steer["address"].as_str().unwrap_or("");
            bid_of(&held.records, address, said, &steer["steer"]["value"])
        });
        let steer = match steer {
            Ok(steer) => steer,
            Err(why) => return Some(gave_way::refused(said, &held.records, &why)),
        };
        drop(held);
        if let Some(unkept) =
            rehearsed::unbid(bid.as_ref()).or_else(|| bid::unkept(bid, node, surface))
        {
            return Some(unkept);
        }
        // A pick for a session this machine only hears of goes by the
        // node's interface, which alone says its three answers apart,
        // naming its surface as that road takes one (relayed.rs).
        let afar = self.relayed_from(said).is_some();
        Some(match node {
            Some(node) if afar => acts::done(Ok(relayed::asked_on(steer, surface)), node),
            Some(node) => acts::done_by(Ok(steer), node, surface),
            None => json!({"error": {"code": "unsteered",
                "message": "this machine runs no node to steer it through"}}),
        })
    }

    /// The machine the session the answer `said` is for lives on,
    /// where its want's record says this machine only hears of it
    /// (relayed.rs); none for any other session, and for one that
    /// asks nothing held here.
    #[must_use]
    pub fn relayed_from(&self, said: &Value) -> Option<String> {
        let address = asked_by("answer", &said["address"]).ok()?;
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let record = held.records.iter().find(|one| {
            one["address"]
                .as_str()
                .is_some_and(|own| capitals(own) == address)
        })?;
        relayed::of(record).map(str::to_owned)
    }

    /// [`Self::kept_answer`] for an answer pressed on `surface`, each
    /// refusal as the answer the shell is given. What the choice it
    /// picks bids of a post in his name is the node's at `node` to keep
    /// first, as an answer steered is held to (`answer_by`), though
    /// nothing hears its session: what he bid is his say now, and the
    /// node holds it whoever reads it next. So his answer is kept here
    /// only once the node says it keeps the bidding. Words a page
    /// pressed are kept with the page beside them (`by_page.rs`), so
    /// they are handed later as a page's and never naming no surface.
    pub fn kept_answer_by(
        &self,
        said: &Value,
        node: Option<&Path>,
        now_ms: u128,
        surface: Option<&str>,
    ) -> Option<Result<(String, Value), Value>> {
        let (address, answer) = match self.kept_answer(said, now_ms)? {
            Ok(kept) => kept,
            Err(why) => {
                let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                return Some(Err(gave_way::refused(said, &held.records, &why)));
            }
        };
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let bid = bid_of(&held.records, &address, said, &answer["value"]);
        drop(held);
        let unkept = rehearsed::unbid(bid.as_ref()).or_else(|| bid::unkept(bid, node, surface));
        Some(match unkept {
            Some(unkept) => Err(unkept),
            None => Ok((address, by_page::kept_as(answer, surface))),
        })
    }

    /// His answer `said` to what a session that is heard asks, as
    /// [`Self::kept_answer`] gives one to a session unheard: that
    /// session's address and the `{ want, value | other }` to keep.
    /// For one the node wouldn't hand its session (unreached.rs),
    /// which `answer_by` had steered, so it is held to its ask as
    /// that steer was (`answer_of`); none where it answers nothing
    /// held so. It bears the raising it was pressed on (`raised`),
    /// where its ask counts one: the count the press named, else the
    /// one its ask stood at as that steer was made. The steer itself
    /// went with only what the press named (`answer_of`); here the
    /// daemon keeps, and what it keeps it answers for, as it does
    /// where it hands one on (`handed_of`). The keep takes it a turn
    /// of the loop later, and holds it for that raising alone
    /// (kept/unreached.rs).
    ///
    /// His own words to a line that lists no choice bear the count
    /// they named where that line says one for his words (`ownRaised`,
    /// `own_words::offered`): it is the one witness of the raising
    /// his row showed once the keep holds a later one, and the keep
    /// reads it against that count, letting them go for none
    /// (kept/unreached.rs's `laid`). Where the line says no count
    /// the keep can read theirs by nothing, and they bear none.
    #[must_use]
    pub fn answer_told(&self, said: &Value, now_ms: u128) -> Option<(String, Value)> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let ask = answer_of(said, &held.records, now_ms)?.ok()?;
        let address = ask["address"].as_str()?.to_owned();
        let asked = held
            .records
            .iter()
            .find(|one| {
                one["address"]
                    .as_str()
                    .is_some_and(|own| capitals(own) == address)
            })
            .map(|record| offered(record, &said["want"]));
        let stood = asked.and_then(|asked| raising(&asked["raised"]));
        let own = asked.and_then(|asked| raising(&asked["ownRaised"]));
        drop(held);
        let mut answer = json!({});
        for field in ["want", "value", "other", "raised"] {
            if !ask["steer"][field].is_null() {
                answer[field] = ask["steer"][field].clone();
            }
        }
        let words = answer.get("value").is_none();
        match (answer.get("raised"), stood) {
            (None, Some(stood)) => answer["raised"] = json!(stood),
            (Some(_), None) if words && own.is_none() => {
                answer.as_object_mut()?.remove("raised");
            }
            _ => {}
        }
        Some((address, answer))
    }

    /// His answer to what a session asks while it is unheard, as
    /// `{ want, value | other }`, with that session's address: kept
    /// for when it says the ask again (kept.rs), never steered at a
    /// session nothing hears. It answers the thing it names, the
    /// record's first or one beside that, what is kept holding an
    /// answer for each thing a session asks. Refused as an answer to
    /// any want is (`answer_of`), and where it names a value to a
    /// thing that offered none to choose, which takes his own words
    /// alone (kept.rs's `own_words`); None for any other ask, and for
    /// an answer to a session that is heard, which is steered
    /// (`answer_by`).
    pub fn kept_answer(
        &self,
        said: &Value,
        now_ms: u128,
    ) -> Option<Result<(String, Value), String>> {
        let address = asked_by("answer", &said["address"]).ok()?;
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let record = held.records.iter().find(|one| {
            one["unheard"] == true
                && one["address"]
                    .as_str()
                    .is_some_and(|own| capitals(own) == address)
        })?;
        let steer = answer_of(said, std::slice::from_ref(record), now_ms)?;
        // Only one refused: his words naming an earlier raising are kept
        // here, sent nowhere yet, and say how they went as they are handed.
        let told = gave_way::line(said, std::slice::from_ref(record), &steer);
        if let Some(line) = told.filter(|_| steer.is_err()) {
            crate::rehearsal::say(&line);
        }
        // What the thing it names offers, the first or one beside it.
        let chose = |ask: &Value| {
            let choices = &offered(record, &ask["steer"]["want"])["choices"];
            let unoffered = choices.as_array().is_some_and(Vec::is_empty);
            unoffered && ask["steer"]["value"].is_string()
        };
        if steer.as_ref().is_ok_and(chose) {
            return Some(Err(format!(
                "{address} offers no answers to choose from, so only Joel's own words are kept \
                 for it"
            )));
        }
        Some(steer.map(|ask| {
            let mut answer = json!({});
            for field in ["want", "value", "other"] {
                if ask["steer"][field].is_string() {
                    answer[field] = ask["steer"][field].clone();
                }
            }
            (address, answer)
        }))
    }

    /// Who the want `{ "ask": "not-now", "address", "known" }` names is
    /// (`known`), refused where it names no ask Joel saw, where its session
    /// wants nothing, or where it asks other than the `known` he saw, which
    /// still needs him; None for any other ask. Each thing a session asks
    /// him is put off by itself, so the name is that of its first want or
    /// of one served beside it (`also`). With the name comes the sum of
    /// all that ask says, as its record serves it, which what is put off
    /// is kept with (`PutOff`), and what the ask means for it (`NotNow`),
    /// refused where it says two things at once. One to save an ask for
    /// later, with `SAVED_AT_MOST` of the things served saved already
    /// and this none of them, means only that it is refused for that
    /// (`NotNow::Full`). One for an hour on a thing saved already means
    /// it stays saved: only his word that it is back ends a save.
    pub fn put_off(&self, said: &Value) -> Option<Result<(String, String, NotNow), String>> {
        if said["ask"] != "not-now" {
            return None;
        }
        let how = match NotNow::asked(said) {
            Ok(how) => how,
            Err(why) => return Some(Err(why)),
        };
        // Only by an address of an address's shape, as an act is asked
        // (acts.rs): the long s reads as S in Unicode's capitals.
        let address = match asked_by("not-now", &said["address"]) {
            Ok(address) => address,
            Err(why) => return Some(Err(why)),
        };
        let Some(seen) = said["known"].as_str().filter(|seen| !seen.is_empty()) else {
            return Some(Err("not-now names no ask Joel saw".to_owned()));
        };
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(record) = held.records.iter().find(|one| {
            one["address"]
                .as_str()
                .is_some_and(|own| capitals(own) == address)
        }) else {
            return Some(Err(format!("{address} wants nothing of Joel to put off")));
        };
        let beside = record["also"].as_array().into_iter().flatten();
        let asked = std::iter::once(record)
            .chain(beside)
            .find(|one| one["known"].as_str() == Some(seen));
        let saved = things(&held.records).filter(|(_, thing)| thing["later"] == true);
        let full = how == NotNow::Later && saved.count() >= SAVED_AT_MOST;
        Some(asked.map_or_else(
            || {
                Err(format!(
                    "{address} asks something new, which still needs Joel"
                ))
            },
            |one| {
                let saved = one["later"] == true;
                let how = match how {
                    NotNow::Later if full && !saved => NotNow::Full,
                    NotNow::Hour if saved => NotNow::Later,
                    how => how,
                };
                let sum = one["sum"].as_str().unwrap_or("");
                Ok((seen.to_owned(), sum.to_owned(), how))
            },
        ))
    }
}

/// What a Not Now means for the ask it names (`Wants::put_off`). With
/// no more said it puts the ask off for an hour, as it always did. One
/// that says `"later": true` saves the ask for later: put off with no
/// hour, until he brings it back or it asks something new, since For
/// You's Later is a list he comes back to and an hour's end put what
/// he had saved there among what needs him now. One that says
/// `"back": true` brings back an ask he put off, either way, which
/// needs him again from the next making: without it, one he took out
/// of Later stayed hidden for the rest of its hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotNow {
    /// Put off for `PUT_OFF_FOR_MS`.
    Hour,
    /// Saved for later, with no hour.
    Later,
    /// Brought back: put off no longer.
    Back,
    /// Asked to be saved for later and refused, `SAVED_AT_MOST` being
    /// saved already: nothing changes, and the ask needs him still.
    Full,
}

impl NotNow {
    /// What `said`, a not-now, means for its ask, refused where it says
    /// both `later` and `back`. Only a field that is true says a thing.
    fn asked(said: &Value) -> Result<Self, String> {
        match (said["later"] == true, said["back"] == true) {
            (true, true) => Err("not-now says both later and back, which no ask means".to_owned()),
            (true, false) => Ok(Self::Later),
            (false, true) => Ok(Self::Back),
            (false, false) => Ok(Self::Hour),
        }
    }

    /// What a not-now of this meaning is answered for the ask `known`:
    /// that it is put off, for how long where it has an hour and that
    /// it is saved for later where it has none; that it is back; or,
    /// refused for the most saved, an error of a code of its own with
    /// that most (`most`), which the shell words for him.
    #[must_use]
    pub fn answered(self, known: &str) -> Value {
        match self {
            Self::Hour => {
                json!({"putOff": known, "forMs": u64::try_from(PUT_OFF_FOR_MS).unwrap_or(0)})
            }
            Self::Later => json!({"putOff": known, "later": true}),
            Self::Back => json!({"back": known}),
            Self::Full => json!({"error": {"code": "later-full", "most": SAVED_AT_MOST,
                "message": format!("{SAVED_AT_MOST} are saved for later, the most")}}),
        }
    }
}

/// The journal's line of an ask saved for later, by the name it was
/// saved under as `named` says it, that is saved no longer, and `why`.
/// A row of his that leaves Later or comes back to what needs him
/// says here which it was, so someone asked why can tell him from the
/// journal (DM2UB0's ruling, 2026-12-18).
fn saved_no_longer(name: &str, why: &str) -> String {
    format!(
        "agents: {} is saved for later no longer: {why}",
        named(name)
    )
}

/// Each thing the want `records` ask, with its session's address: the
/// record's own want, then those beside it (`also`).
fn things(records: &[Value]) -> impl Iterator<Item = (&str, &Value)> {
    records.iter().flat_map(|record| {
        let beside = record["also"].as_array().into_iter().flatten();
        std::iter::once(record)
            .chain(beside)
            .map(|thing| (record["address"].as_str().unwrap_or(""), thing))
    })
}

/// How long a thing asked stays said after it was last seen standing,
/// and how long a session's count of lines runs: an hour, as a want
/// put off is held.
const SAID_FOR_MS: i64 = 3_600_000;

/// The most lines a session's wants are given in an hour, after which
/// one says no more will be: a session asks a handful of things in an
/// hour, and nine can stand at once (its first and `ALSO_AT_MOST`).
const LINES_AN_HOUR: usize = 32;

/// The most lines every session's wants together are given in an hour,
/// after which one says no more will be: a session's own count is
/// kept by its address, a word its presence picks, so one spelling
/// its address anew was given `LINES_AN_HOUR` more each time. Sixteen
/// sessions' worth, more than ask him anything in an hour.
const LINES_AN_HOUR_IN_ALL: usize = 512;

/// The most things kept as come here (`Said::stood`) that no line
/// said, lines being held back when they came: a session renaming
/// its want at every making adds one each time, and each is kept an
/// hour. Past it one that comes is kept nowhere, and is said as come
/// when lines are given again.
const UNSAID_AT_MOST: usize = 4_096;

/// The longest kind a line says, in letters: the harness's longest is
/// ten (`secret-ask`).
const KIND_AT_MOST: usize = 24;

/// What the journal was told of the things sessions ask, so each is
/// said once and a presence can't fill the journal.
#[derive(Default)]
struct Said {
    /// When this daemon began, near enough, and when its last making
    /// was held: its beginning is its first making's time, since it
    /// makes as it starts, moved back as far as the clock was wherever
    /// a making finds the clock behind the making before.
    made: Option<(i64, i64)>,
    /// Each thing come here, by who it is (`known`), with when it was
    /// last seen standing: those said, and those that came while
    /// lines were held back, up to `UNSAID_AT_MOST` of them.
    stood: BTreeMap<String, i64>,
    /// Each session's lines in its hour running, by its address: when
    /// the hour began and how many were given. Sessions of no address
    /// share one count.
    lines: BTreeMap<String, (i64, usize)>,
    /// Every session's lines together in the hour running: when it
    /// began and how many were given.
    all: (i64, usize),
}

impl Said {
    /// A line for the journal of each thing asked in `held` not said
    /// yet, by who it is (`known`): whose it is, its kind, and how
    /// long after it began it reached this daemon, at `now_ms`.
    ///
    /// The bell rang 15.7 s after an ask began (Joel's desktop,
    /// 2026-12-12) and only the shell said a time, as it rang, so
    /// nothing told the harness's wait before a panel is a want from
    /// the room's link, the node and this daemon; the link's pace was
    /// found by reading its source. With this line beside the shell's,
    /// each ring parts itself.
    ///
    /// One is said once while it stands and for an hour after the
    /// making that found it gone: one that left and came back was said
    /// as one come late, a line of minutes that matched no ring. The
    /// shell's bell keeps what it rang for longer, while the ask
    /// stands and then among the newest names of asks gone (its
    /// WantRaisings.js), so one back after its hour here is said
    /// again though no ring answers it. What stood in `before` stood until
    /// now, however long ago that making was, since one is made only
    /// as something moves. A session is given `LINES_AN_HOUR` lines an
    /// hour and told of once more, so one renaming its want at every
    /// making writes no more than that, and all of them together
    /// `LINES_AN_HOUR_IN_ALL`, so one spelling its address anew
    /// doesn't either (two councils, 2026-12-12).
    ///
    /// One that comes while lines are held back is kept as come and
    /// never said: kept nowhere, it was said when the hour turned as
    /// one come that late. And what is kept is let go by how far the
    /// clock stands from it, behind as ahead: let go only as the clock
    /// ran on, a clock set back kept a name said and a session silent
    /// until it caught up, and each new want was marked as begun
    /// before the daemon, whose beginning stood where the old clock
    /// had it.
    ///
    /// The time is the making's, so up to the second this daemon
    /// keeps between makings (floor.rs) is inside the figure, and it is this
    /// machine's clock against the stamp the session wrote on its own:
    /// across machines it holds their clocks' difference too.
    fn reached(&mut self, before: &[Value], held: &[Value], now_ms: i64) -> Vec<String> {
        let began = self
            .made
            .map_or(now_ms, |(began, last)| began + (now_ms - last).min(0));
        self.made = Some((began, now_ms));
        for (_, thing) in things(before) {
            if let Some(at) = thing["known"]
                .as_str()
                .and_then(|who| self.stood.get_mut(who))
            {
                *at = now_ms;
            }
        }
        let near = |at: i64| (now_ms - at).abs() < SAID_FOR_MS;
        self.stood.retain(|_, at| near(*at));
        self.lines.retain(|_, (hour, _)| near(*hour));
        if !near(self.all.0) {
            self.all = (now_ms, 0);
        }
        let mut lines = Vec::new();
        for (address, thing) in things(held) {
            let Some(who) = thing["known"].as_str() else {
                continue;
            };
            if self.stood.contains_key(who) {
                continue;
            }
            match self.given(address, now_ms) {
                Ok(()) => {
                    self.stood.insert(who.to_owned(), now_ms);
                    lines.push(reaching(address, thing, now_ms, began));
                }
                Err(no_more) => {
                    if self.stood.len() < UNSAID_AT_MOST {
                        self.stood.insert(who.to_owned(), now_ms);
                    }
                    lines.extend(no_more);
                }
            }
        }
        lines
    }

    /// Counts a line for a thing of the session at `address` at
    /// `now_ms`, where one is still given this hour; else the line
    /// that says no more will be, the once it is said, and after it
    /// nothing. The hour of all runs from its first line, as a
    /// session's does.
    fn given(&mut self, address: &str, now_ms: i64) -> Result<(), Option<String>> {
        if self.all.1 > LINES_AN_HOUR_IN_ALL {
            return Err(None);
        }
        let (_, given) = self.lines.entry(address.to_owned()).or_insert((now_ms, 0));
        if *given > LINES_AN_HOUR {
            return Err(None);
        }
        if self.all.1 == 0 {
            self.all.0 = now_ms;
        }
        *given += 1;
        self.all.1 += 1;
        if self.all.1 > LINES_AN_HOUR_IN_ALL {
            return Err(Some(format!(
                "agents: says no more this hour of wants reaching here, \
                 {LINES_AN_HOUR_IN_ALL} said"
            )));
        }
        if *given > LINES_AN_HOUR {
            return Err(Some(format!(
                "agents: says no more this hour of wants of {} reaching here, \
                 {LINES_AN_HOUR} said",
                whose(address)
            )));
        }
        Ok(())
    }
}

/// A session as a line names it: its address, or that it has none.
fn whose(address: &str) -> &str {
    if address.is_empty() {
        "a session of no address"
    } else {
        address
    }
}

/// The line of one `thing` of the session at `address` first held at
/// `now_ms`, by a daemon that `began` then.
///
/// Its kind is its session's own word, so it is said only where it is
/// a short plain word, as the harness's kinds are, and as "a want"
/// otherwise: said as written, a presence wrote lines of its own into
/// the journal through it (a council, 2026-12-12). One whose machine's
/// clock runs ahead of this one's says so rather than a time before
/// none, and one begun before this daemon says that, so a want that
/// stood through a restart isn't read as one that came late.
///
/// A look that asks nothing back is said as a look and by no kind: it
/// is served as an approval so that it reaches his launcher at all,
/// and said by that kind its line read as an ask for his yes that had
/// rung no bell (a finding, 2026-12-16, taken back once the session's
/// own log showed a look).
fn reaching(address: &str, thing: &Value, now_ms: i64, began: i64) -> String {
    let plain = |kind: &&str| {
        (1..=KIND_AT_MOST).contains(&kind.len())
            && kind
                .bytes()
                .all(|one| one.is_ascii_lowercase() || one == b'-')
    };
    let kind = thing["wants"].as_str().filter(plain).unwrap_or("a want");
    let since = clock::ms_of(&thing["since"]);
    let after = match since.map(|since| now_ms - since) {
        Some(ms) if ms < 0 => format!(" {} ms before the time it says it began", -ms),
        Some(ms) => format!(" {ms} ms after it began"),
        None => ", saying no time it began".to_owned(),
    };
    let older = if since.is_some_and(|since| since < began) {
        ", having begun before this daemon did"
    } else {
        ""
    };
    if shown_alone(thing) {
        return format!(
            "agents: a look of {} reached here{after}{older}",
            whose(address)
        );
    }
    format!(
        "agents: a want of {} ({kind}) reached here{after}{older}",
        whose(address)
    )
}

/// Whether a thing served only shows Joel something, as its session's
/// record said it (`joels::only_shows`): an approval offering the one
/// answer that it was seen and taking no words of his. Read from what
/// is served, which is all a line is made from. The bell is asked
/// too: the answers served leave out a choice of no value, which the
/// record's own count holds, so a want that rings is no look whatever
/// its answers read as here.
fn shown_alone(thing: &Value) -> bool {
    let answers = &thing["answers"];
    let seen_alone = answers["choices"]
        .as_array()
        .is_some_and(|choices| choices.len() == 1 && choices[0]["value"] == joels::SEEN);
    thing["wants"] == "approval" && seen_alone && answers["own"] != true && thing["rings"] != true
}

/// How long Not Now puts a want off: an hour, after which it needs Joel
/// again if it still stands (WCJQSG, 2026-11-16, on Joel's "i can't get
/// this highlighted notice to go away" of a yes waiting five hours).
pub const PUT_OFF_FOR_MS: u128 = 3_600_000;

/// The file beside the daemon's others that keeps the wants put off, so a
/// daemon started again within the hour still holds them off, and holds
/// one saved for later however long it was down.
pub const PUT_OFF_FILE: &str = "wants-put-off.json";

/// How long an ask put off is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Until {
    /// Until this moment, in milliseconds: Not Now's hour.
    Hour(u128),
    /// Until he brings it back or it asks something new: saved for
    /// later, which no clock ends. The longer of any two.
    Later,
}

impl Until {
    /// Whether it still holds at `now_ms`.
    fn holds(self, now_ms: u128) -> bool {
        match self {
            Self::Hour(until) => until > now_ms,
            Self::Later => true,
        }
    }

    /// The moment its hour ends, none for one with no hour.
    fn hour(self) -> Option<u128> {
        match self {
            Self::Hour(until) => Some(until),
            Self::Later => None,
        }
    }
}

/// The most asks he may have saved for later at once, as his list
/// shows them: past these another is refused, in words his launcher
/// can show, and stays among what needs him until he brings one back
/// or answers one. None saved is ever let go to make room, which
/// would drop an ask of his or put back a row that had not changed
/// (DM2UB0's ruling, 2026-12-18).
pub const SAVED_AT_MOST: usize = 64;

/// The table of names the put-off file at `path` holds, none where
/// there is no file, or why it can't be read.
fn tabled(path: &Path) -> Result<Option<serde_json::Map<String, Value>>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    match serde_json::from_slice(&bytes) {
        Ok(Value::Object(by)) => Ok(Some(by)),
        Ok(_) => Err("it holds no table of names".to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// What one entry of the put-off file keeps at `now_ms`, how long it is
/// held and its sum, or none where it is left out. One kept as a time
/// alone is read with no sum. One kept in braces whose sum is no sum as
/// the daemon writes one, or that says none, is left out, as one that
/// says no time is: read with no sum it held every ask under its name,
/// where its writer meant one (a council, 2026-12-12).
///
/// One in braces that says `later` is saved for later: it says no time
/// and is held to none, so no hour's cap from this start ends it. It
/// alone may say no sum, which is how the daemon writes one saved by
/// its name, there being no time to write bare; one whose sum is said
/// and is no sum is left out as any is.
fn entry(kept: &Value, now_ms: u128) -> Option<(Until, String)> {
    if kept["later"] == true {
        let sum = match &kept["sum"] {
            Value::Null => "",
            sum => sum.as_str().filter(|sum| summed::is_sum(sum))?,
        };
        return Some((Until::Later, sum.to_owned()));
    }
    let (until, sum) = match kept {
        Value::Object(_) => {
            let sum = kept["sum"].as_str().filter(|sum| summed::is_sum(sum));
            (&kept["until"], sum?)
        }
        _ => (kept, ""),
    };
    let until = u128::from(until.as_u64()?).min(now_ms + PUT_OFF_FOR_MS);
    Some((Until::Hour(until), sum.to_owned()))
}

/// How many characters of a name from the put-off file a line takes,
/// each then said as Rust escapes it, ten letters for one at the most.
/// Past the longest name the daemon puts in the file (`known`) of a
/// session's usual id: an address of twelve letters (`ADDRESS_MOST`),
/// an id of a kind and its start, thirty-three for an approval or a
/// question, and a `raised:` mark of twenty-three at the greatest
/// count, seventy with their spaces (a case builds it). A secret's
/// ask would make seventy-two, and is never put off, no record being
/// served for one (`joels::asks_joel`). At forty-eight the daemon's
/// own names were cut, and in the mark that tells one raising from
/// the next (a council, 2026-12-12). The kind and the id are the
/// session's own words, held to no length here, so a longer one,
/// like a name made from a want's own line, may still pass it, and
/// is cut before its mark.
const NAME_AT_MOST: usize = 96;

/// A name from the put-off file as a journal line says it: as Rust
/// escapes it, since the file is one anyone under his user may write
/// and the journal is read in a terminal, and cut to its first
/// characters where it is long, with how many those are of how many
/// it had: escaped, a cut name can show as many letters as the whole
/// had, so its length alone told nobody it was cut short (a later
/// council, that day). Said whole, one
/// name was a line as long as its writer chose, at every start; and
/// by journald's manual a line past its limit is broken into records
/// of its own, so the later ones would begin with whatever the name
/// holds there, which no escape stops (a council, 2026-12-12; the
/// breaking was read, not tried).
fn named(name: &str) -> String {
    let long = name.chars().count();
    if long <= NAME_AT_MOST {
        return format!("{name:?}");
    }
    let cut: String = name.chars().take(NAME_AT_MOST).collect();
    format!("{cut:?} (the first {NAME_AT_MOST} of {long} characters)")
}

/// Whether an entry of the put-off file says a time that is over at
/// `now_ms`. Left out, such a one is no news: read whole it would ask
/// again all the same, and said with the rest it stood among the
/// three named, ahead of the one that rang (a council, 2026-12-12).
/// Never one that says `later`, whose time, if it says one, is not
/// what it is held by.
fn over(kept: &Value, now_ms: u128) -> bool {
    kept["later"] != true
        && kept["until"]
            .as_u64()
            .is_some_and(|until| u128::from(until) <= now_ms)
}

/// What a line says of the `spent` entries a reading left out whose
/// hour was already over.
fn spent_said(spent: usize) -> String {
    format!("and left out {spent} more whose hour was already over")
}

/// What a line says of the `others` it counts among those left out
/// and doesn't name. They were "more" too, so one line said the word
/// of two counts, these inside the count it opens with and those of
/// `spent_said` beside it, and its sum was the reader's to work out (a
/// council, 2026-12-12).
fn others_said(others: usize) -> String {
    match others {
        1 => "1 other".to_owned(),
        others => format!("{others} others"),
    }
}

/// The journal's one line for the entries named `names` that a reading
/// of `path` left out, none where it left none. It names three at
/// most, each as `named` says it, counts the rest of them as others
/// (`others_said`), and counts after them the `spent`
/// it left out whose hour was already over (`over`): unsaid, the line
/// read as the whole account and counted one where the file held
/// three that are no entry (a council, 2026-12-12). They are said as
/// left out too: "beside 2" read as two that were kept. Those alone
/// are no news and make no line.
fn left_out(path: &Path, names: &[&str], spent: usize) -> Option<String> {
    let first: Vec<String> = names.iter().take(3).map(|name| named(name)).collect();
    let more = match (names.len().saturating_sub(first.len()), spent) {
        (0, 0) => String::new(),
        (0, spent) => format!(", {}", spent_said(spent)),
        (more, 0) => format!(" and {}", others_said(more)),
        (more, spent) => format!(" and {}, {}", others_said(more), spent_said(spent)),
    };
    (!names.is_empty()).then(|| {
        format!(
            "agents: left out {} of the entries in the wants put off, {}, each with no time \
             or no sum as this daemon writes one, so each asks again as though never put \
             off: {}{more}",
            names.len(),
            path.display(),
            first.join(", ")
        )
    })
}

/// The wants Joel put off, by who each is (`known`), each until when
/// (`Until`: an hour's end in milliseconds, or, saved for later, until
/// he brings it back), and with the sum of all it said as he put it off
/// (`summed::summed`), "" where it said none. A want that offers no
/// answers keeps its name through every ask its session raises over
/// it, so held by the name alone a new question under the name of one
/// he put off was put off too, with its row quiet and no bell (a
/// council, 2026-12-12). One with no sum is still held by its name
/// alone, and by choice: it is what this daemon keeps for a want that
/// says nothing to sum, and the one form a daemon from before sums
/// reads. That daemon's reader, the one at `5ef9206a`'s parent, took
/// the file entry by entry and each as a time alone, so it reads none
/// of those its file keeps with a sum and every one kept without: a
/// switch back inside the hour shows each summed one as needing him
/// again, and its next put-off writes the file without them.
///
/// One saved for later is kept in braces saying `later` and no time. A
/// daemon from before that, the one at `b16a4459`, reads each entry in
/// braces for a time and leaves out one that says none, naming it in
/// its line of what it left out: a switch back shows each saved ask as
/// needing him again at once, and its next put-off writes the file
/// without them.
///
/// No clock lets a saved one go. One leaves as he brings it back
/// (`take_back`), and once no ask stands that it holds, made of a
/// session now or kept through its silence (`let_go_unasked`): he
/// answered it, its session took it back, or it asks something new
/// under its name. A session that is only unheard keeps its save,
/// since wants/kept.rs keeps what it asks however long it is unheard,
/// and the same ask said on its return is the one he saved. So there are
/// never more saved than things asked of him that stand, which that
/// keep bounds.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PutOff(BTreeMap<String, (Until, String)>);

/// How far past the count of an ask he put off another raising of its
/// want counts from a later start of its session. A harness counts its
/// raisings from its start's clock in milliseconds, one more for each
/// (its internal/session/wants.ts, read 2026-12-16), so only another
/// start puts this many between two, and one start would have to
/// raise a thousand asks under one want inside the hour to pass it.
/// The shell's bell reads a start by the same count
/// (modules/quickshell's WantRaisings.js).
const START_APART: u64 = 1_000;

/// The name and the count of an ask known by which raising it is
/// (`offering`), none of one known otherwise.
fn numbered(known: &str) -> Option<(&str, u64)> {
    let (named, count) = known.rsplit_once(" raised:")?;
    Some((named, count.parse().ok()?))
}

impl PutOff {
    /// What `path` keeps at `now_ms`, each with an hour held at most an
    /// hour from then whatever the file says or the clock did, or none
    /// put off when it isn't there or can't be read whole; what each
    /// entry is read as, `entry` says. The cases' alone: it says nothing
    /// of what it left out, and the daemon's start reading through it
    /// again would be silent with nothing red (a council, 2026-12-12).
    #[cfg(test)]
    pub fn read(path: &Path, now_ms: u128) -> Self {
        Self::read_noting(path, now_ms).0
    }

    /// As `read`, with what the journal is to say of it: one line
    /// where entries were left out, however many, and one where a file
    /// that is there can't be read, with why; none where there is no
    /// file, as on a first start. Said nowhere, a want he put off that
    /// stood again after a switch explained itself to nobody (a
    /// council, 2026-12-12). An entry left out whose own time is over
    /// is not among those named (`over`), only counted after them. The
    /// attribute stops a call written as a statement with its answer
    /// unbound, and no more: `let _ =` passes it. What keeps the
    /// daemon's start from the silent reader is `read` being the
    /// cases' alone, and a start that takes these lines and says none
    /// is stopped by nothing, no case running it.
    #[must_use = "its lines are the journal's"]
    pub fn read_noting(path: &Path, now_ms: u128) -> (Self, Vec<String>) {
        let by = match tabled(path) {
            Ok(Some(by)) => by,
            Ok(None) => return (Self::default(), Vec::new()),
            Err(why) => {
                let file = path.display();
                let cant = format!("can't read the wants put off, {file}, so none is held");
                return (Self::default(), vec![format!("agents: {cant}: {why}")]);
            }
        };
        let (mut left, mut spent) = (Vec::new(), 0);
        let kept = by
            .iter()
            .filter_map(|(known, kept)| {
                let entry = entry(kept, now_ms);
                match (entry.is_none(), over(kept, now_ms)) {
                    (true, false) => left.push(known.as_str()),
                    (true, true) => spent += 1,
                    (false, _) => {}
                }
                Some((known.clone(), entry?))
            })
            .collect();
        let said = left_out(path, &left, spent).into_iter().collect();
        (Self(kept), said)
    }

    /// Writes what's put off to `path` whole, renamed into place: each
    /// name with its time and its sum, or with its time alone where it
    /// has no sum, as the file kept every one before sums; and one
    /// saved for later with `later` in its time's place, in braces
    /// with or without a sum.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        let said: serde_json::Map<String, Value> = self
            .0
            .iter()
            .map(|(known, (until, sum))| {
                let count = |ms: u128| u64::try_from(ms).unwrap_or(0);
                let kept = match (*until, sum.is_empty()) {
                    (Until::Hour(until), true) => json!(count(until)),
                    (Until::Hour(until), false) => json!({"until": count(until), "sum": sum}),
                    (Until::Later, true) => json!({"later": true}),
                    (Until::Later, false) => json!({"later": true, "sum": sum}),
                };
                (known.clone(), kept)
            })
            .collect();
        fs::write(&writing, Value::Object(said).to_string())?;
        fs::rename(&writing, path)
    }

    /// Joel puts off the want `known`, which sums as `sum`, at `now_ms`,
    /// for an hour; those whose hour is over are let go, so what's kept
    /// never grows. It hands back the journal's line where the sum said
    /// was kept as none, none otherwise: held by its name alone, the
    /// want holds every ask under that name, the reading `entry`
    /// refuses for the same sum, and taken in silence the day a sum is
    /// shaped otherwise than `is_sum` takes, every Not Now would quiet
    /// a name with nothing to show it (a council, 2026-12-12). The
    /// attribute stops a call written as a statement with its answer
    /// unbound, and no more, and only at the lint check: `let _ =`
    /// passes it, as the cases here do, and a press that takes the
    /// line and says nothing passes everything, no case reading what
    /// the press prints.
    #[must_use = "its line is the journal's"]
    pub fn put(&mut self, known: &str, sum: &str, now_ms: u128) -> Option<String> {
        self.keep(known, sum, Until::Hour(now_ms + PUT_OFF_FOR_MS), now_ms)
    }

    /// Keeps the want `known`, which sums as `sum`, put off `until`,
    /// from `now_ms`, letting go those whose hour is over, with the
    /// line `put` says of. An hour never shortens what he saved for
    /// later under the same name and sum, which stays saved: put off
    /// for the hour in its place, a save left with no word of his
    /// that it was back and no line of the journal's.
    fn keep(&mut self, known: &str, sum: &str, until: Until, now_ms: u128) -> Option<String> {
        self.0.retain(|_, (until, _)| until.holds(now_ms));
        // A sum that is no sum as one is written is kept as none: kept
        // as said it held by that sum until the daemon started again
        // and was left out of the reading after, so his press held for
        // less than its hour (a council, 2026-12-12).
        let kept = Some(sum).filter(|sum| summed::is_sum(sum)).unwrap_or("");
        let saved = |(held, as_sum): &(Until, String)| *held == Until::Later && as_sum == kept;
        let until = if self.0.get(known).is_some_and(saved) {
            Until::Later
        } else {
            until
        };
        self.0.insert(known.to_owned(), (until, kept.to_owned()));
        let how_long = match until {
            Until::Hour(_) => "for the hour",
            Until::Later => "until the person brings it back",
        };
        (kept != sum).then(|| {
            format!(
                "agents: put off {} by its name alone, the sum said of it being no sum as \
                 this daemon writes one, so every ask under that name is held {how_long}",
                named(known)
            )
        })
    }

    /// Joel saves the want `known`, which sums as `sum`, for later at
    /// `now_ms`: put off as `put` puts one off and with its line, but
    /// with no hour, so only `take_back` and `let_go_unasked` end it.
    #[must_use = "its line is the journal's"]
    pub fn save(&mut self, known: &str, sum: &str, now_ms: u128) -> Option<String> {
        self.keep(known, sum, Until::Later, now_ms)
    }

    /// Joel brings back the want `known`, which sums as `sum`: what
    /// he put off under its name is put off no longer, for an hour or
    /// saved for later, and neither is one of an earlier start of its
    /// session that held it by that sum (`earlier_starts`), so the
    /// next making serves it as needing him. It hands back the
    /// journal's line for each saved for later that this ended.
    #[must_use = "its lines are the journal's"]
    pub fn take_back(&mut self, known: &str, sum: &str) -> Vec<String> {
        let mut held: Vec<String> = self
            .earlier_starts(known, 0)
            .filter(|(_, (_, kept))| kept == sum)
            .map(|(other, _)| other.clone())
            .collect();
        held.push(known.to_owned());
        let gone = held.iter().filter_map(|name| {
            let (until, _) = self.0.remove(name)?;
            (until == Until::Later).then(|| saved_no_longer(name, "the person brought it back"))
        });
        gone.collect()
    }

    /// What a Not Now that means `how` does with the want `known`,
    /// which sums as `sum`, at `now_ms` (`put`, `save`, `take_back`),
    /// with the journal's lines of it. One refused for the most saved
    /// changes nothing and is said.
    #[must_use = "its lines are the journal's"]
    pub fn heard(&mut self, how: NotNow, known: &str, sum: &str, now_ms: u128) -> Vec<String> {
        match how {
            NotNow::Hour => self.put(known, sum, now_ms).into_iter().collect(),
            NotNow::Later => self.save(known, sum, now_ms).into_iter().collect(),
            NotNow::Back => self.take_back(known, sum),
            NotNow::Full => vec![format!(
                "agents: refused to save {} for later, {SAVED_AT_MOST} being saved already, \
                 the most, so it needs the person still, and can be saved once the person \
                 brings one back or answers one",
                named(known)
            )],
        }
    }

    /// Whether any ask is saved for later, which most makings find
    /// none is, so what `let_go_unasked` reads is gathered only then.
    #[must_use]
    pub fn saves(&self) -> bool {
        self.0.values().any(|(until, _)| *until == Until::Later)
    }

    /// Lets go each ask saved for later that stands no more: none of
    /// `records`, the want records made of the sessions now and those
    /// kept through their silence (wants/kept.rs), says a thing under
    /// its name that it holds, nor a later start's saying of it. It
    /// hands back the journal's line of each, which says how it was
    /// read to have left: he answered it, where its name is among
    /// `answered`, read of the asks kept before any left; it asks
    /// something new under its name, or its session says it again
    /// under another, either of which needs him and is saved no
    /// longer though it is worded back; its session, `there` by its
    /// address in capitals, asks it no more; or its session is unheard
    /// and the keep let its ask go.
    ///
    /// One whose session is only unheard is never let go here: parked,
    /// moving, out of reach or between two harnesses, what it asks is
    /// kept, and the same ask said on its return is the one he saved,
    /// which nothing but his word brings back to what needs him
    /// (DM2UB0's ruling, 2026-12-18).
    #[must_use = "its lines are the journal's"]
    pub fn let_go_unasked<'a>(
        &mut self,
        records: impl Iterator<Item = &'a Value>,
        answered: &[String],
        there: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let things: Vec<(&str, [&str; 2])> = records
            .flat_map(|record| {
                let beside = record["also"].as_array().into_iter().flatten();
                std::iter::once(record).chain(beside)
            })
            .filter_map(|thing| {
                let sums = [&thing["sum"], &thing["sumWas"]].map(|sum| sum.as_str().unwrap_or(""));
                Some((thing["known"].as_str()?, sums))
            })
            .collect();
        let mut asked: Vec<&String> = Vec::new();
        for (known, sums) in &things {
            let alike = |kept: &str| kept.is_empty() || sums[0].is_empty() || sums.contains(&kept);
            let own = self.0.get_key_value(*known);
            asked.extend(
                own.filter(|(_, (_, kept))| alike(kept))
                    .map(|(name, _)| name),
            );
            let earlier = self.earlier_starts(known, 0);
            let held = earlier.filter(|(_, (_, kept))| sums.contains(&kept.as_str()));
            asked.extend(held.map(|(name, _)| name));
        }
        let saved = self
            .0
            .iter()
            .filter(|(_, (until, _))| *until == Until::Later);
        let gone: Vec<(String, String)> = saved
            .filter(|(name, _)| !asked.contains(name))
            .map(|(name, (_, sum))| {
                let address = name.split(' ').next().unwrap_or("");
                let its = |other: &str| other.split(' ').next() == Some(address);
                let again = |(other, sums): &&(&str, [&str; 2])| {
                    !sum.is_empty() && its(other) && sums.contains(&sum.as_str())
                };
                let why = if answered.contains(name) {
                    "the person answered it".to_owned()
                } else if things.iter().any(|(other, _)| other == name) {
                    "it asks something new under its name, so it needs the person again".to_owned()
                } else if let Some((other, _)) = things.iter().find(again) {
                    format!(
                        "its session says it again under another name, {}, so it needs the \
                         person again",
                        named(other)
                    )
                } else if there(&capitals(address)) {
                    "its session asks it no more".to_owned()
                } else {
                    "its session is unheard and what it asked is kept no more".to_owned()
                };
                (name.clone(), why)
            })
            .collect();
        let said = gone.iter().map(|(name, why)| saved_no_longer(name, why));
        let lines = said.collect();
        for (name, _) in gone {
            let _ = self.0.remove(&name);
        }
        lines
    }

    /// Whether a want's hour ended after `after_ms` and by `by_ms`, so it
    /// needs Joel again though no wait for it ended, as a sleep or a
    /// session said first leaves it. One saved for later has no hour
    /// and ends none.
    pub fn ended_between(&self, after_ms: u128, by_ms: u128) -> bool {
        self.0
            .values()
            .filter_map(|(until, _)| until.hour())
            .any(|until| until > after_ms && until <= by_ms)
    }

    /// Whether the want `known`, which sums as `sum`, is put off at
    /// `now_ms`: one under a name he put off, unless each says a sum and
    /// the two are apart, which is another ask under that name. Where
    /// either says none the name holds it, as it did before sums.
    pub fn holds(&self, known: &str, sum: &str, now_ms: u128) -> bool {
        self.holds_by(known, || sum.to_owned(), now_ms)
    }

    /// As `holds`, the ask's sum made by `sum` only where the name is
    /// kept with a sum inside its time, since nothing else reads it: a
    /// sum reads all an ask says, a look's carried text too, and each
    /// making asks this of every session that needs him, most often
    /// with nothing put off (a council, 2026-12-12).
    ///
    /// An ask whose name isn't kept is held all the same where it is
    /// one he put off, said again by a later start of its session
    /// (`before_this_start`): the harness keeps what a session asks
    /// through a start and says it again under the same want, counted
    /// from the new start's clock, so by its name alone the ask he had
    /// put off came back as another, needing him and ringing inside
    /// its hour, each time its cloud machine took a new harness
    /// (K205V7's read at home, 2026-12-16, three raisings of one
    /// approval in 79 minutes). It is held for what is left of the hour
    /// he gave the first, and no longer, or, the first saved for later,
    /// for as long as that one is.
    pub fn holds_by(&self, known: &str, sum: impl FnOnce() -> String, now_ms: u128) -> bool {
        self.held_until(known, sum, now_ms).is_some()
    }

    /// Until when the want `known` is put off at `now_ms`, as
    /// `holds_by` reads whether it is, none where it isn't: the time
    /// of its own name's entry, else the longest of those an earlier
    /// start's saying of it is held for.
    fn held_until(&self, known: &str, sum: impl FnOnce() -> String, now_ms: u128) -> Option<Until> {
        if let Some((until, kept)) = self.0.get(known).filter(|(until, _)| until.holds(now_ms)) {
            let holds = kept.is_empty() || {
                let sum = sum();
                sum.is_empty() || *kept == sum
            };
            return holds.then_some(*until);
        }
        let mut before = self.earlier_starts(known, now_ms).peekable();
        before.peek()?;
        let sum = sum();
        before
            .filter(|(_, (_, kept))| *kept == sum)
            .map(|(_, (until, _))| *until)
            .max()
    }

    /// Until when the want `known` is put off at `now_ms`, by the sum
    /// it has (`sum`) or by the one it had (`was`, `summed::summed_was`),
    /// none where it is put off by neither.
    fn held_as(&self, known: &str, sum: &str, was: Option<&str>, now_ms: u128) -> Option<Until> {
        let by = |sum: &str| self.held_until(known, || sum.to_owned(), now_ms);
        by(sum).or_else(|| was.and_then(by))
    }

    /// The asks he put off, each inside its time at `now_ms`, that the
    /// ask `known` may be, said again by a later start of its session:
    /// those under its want, kept with a sum, whose count this one's
    /// is past by `START_APART`. One kept with no sum holds its own
    /// name alone, so a new ask under another count is never held for
    /// saying nothing to tell it by; and an ask the same start raises
    /// again, worded as one he put off, counts a few past it and needs
    /// him as ever, the same call asked anew being another ask (a
    /// council, 2026-12-12).
    fn earlier_starts(
        &self,
        known: &str,
        now_ms: u128,
    ) -> impl Iterator<Item = (&String, &(Until, String))> {
        let later = numbered(known);
        self.0.iter().filter(move |(other, (until, kept))| {
            let earlier = later.zip(numbered(other));
            until.holds(now_ms)
                && !kept.is_empty()
                && earlier.is_some_and(|((named, raised), (name, went))| {
                    let apart = raised.checked_sub(went);
                    name == named && apart.is_some_and(|apart| apart >= START_APART)
                })
        })
    }

    /// Whether what `one` wants of Joel now is put off at `now_ms`, by
    /// the sum it has or by the one it had (`summed::summed_was`).
    pub fn holds_for(&self, one: Session, now_ms: u128) -> bool {
        self.holds_for_by(one, summed::summed, now_ms)
            || one
                .presence()
                .and_then(|presence| presence.get("wants"))
                .is_some_and(|wants| {
                    let was = summed::summed_was(wants);
                    self.holds_as_it_was(&known(one.address(), wants), was.as_deref(), now_ms)
                })
    }

    /// Whether the want `known` is put off at `now_ms` under `was`,
    /// the sum it had while a look's kind of notice was summed with
    /// the rest: never an ask that had no other sum than it has.
    fn holds_as_it_was(&self, known: &str, was: Option<&str>, now_ms: u128) -> bool {
        was.is_some_and(|was| self.holds(known, was, now_ms))
    }

    /// As `holds_for`, the ask's sum made by `sum`, and only where
    /// `holds_by` makes it, which a case counts.
    fn holds_for_by(&self, one: Session, sum: impl Fn(&Value) -> String, now_ms: u128) -> bool {
        one.presence()
            .and_then(|presence| presence.get("wants"))
            .filter(|wants| wants.is_object())
            .is_some_and(|wants| {
                let known = known(one.address(), wants);
                self.holds_by(&known, || sum(wants), now_ms)
            })
    }

    /// How long from `now_ms` until the soonest want still put off needs
    /// Joel again, so its record is made anew then, and at most a minute,
    /// since a sleep stops the wait's clock but not the hour's; none while
    /// none is. One saved for later has no hour, so nothing waits for it.
    pub fn wait(&self, now_ms: u128) -> Option<Duration> {
        self.0
            .values()
            .filter_map(|(until, _)| until.hour())
            .filter(|until| *until > now_ms)
            .min()
            .map(|until| Duration::from_millis(u64::try_from(until - now_ms).unwrap_or(u64::MAX)))
            .map(|wait| wait.min(Duration::from_mins(1)))
    }
}

/// A want record per session asking Joel, the oldest ask first, by
/// when it was first asked where it says so (`first_since`), one Joel
/// put off saying so at `now_ms`. Each is the want its presence leads
/// with, the longest standing of his, and says beside it what else the
/// session asks him (`also`).
pub fn records(sessions: &[Session], joel_can: &JoelCan, put_off: (&PutOff, u128)) -> Vec<Value> {
    let his = |one: &Session| joels::asks_joel(one.presence(), row_says(one.0), joel_can);
    made(sessions, his, put_off)
}

/// The making behind [`records`], of each session `asking` says asks:
/// his own, and by the same making what rehearsals ask, which are
/// none of his (rehearsed.rs).
fn made(
    sessions: &[Session],
    asking: impl Fn(&Session) -> bool,
    (put_off, now_ms): (&PutOff, u128),
) -> Vec<Value> {
    let mut wanting: Vec<(String, Value)> = sessions
        .iter()
        .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
        .filter(|one| asking(one))
        .filter_map(|one| {
            let wants = one.presence()?.get("wants")?;
            if wants["kind"] == "action" {
                return None;
            }
            let title = one.named().0;
            let said = line(wants);
            let asked = if said.is_empty() {
                title.as_str()
            } else {
                said
            };
            let since = first_since(wants)
                .or_else(|| wants["since"].as_str())
                .unwrap_or("")
                .to_owned();
            let mut record = asks(one.address(), wants, (put_off, now_ms));
            let also = also(*one, &record["known"], (put_off, now_ms));
            // One this machine only hears of serves what crosses to
            // it and no more, which the fields below leave as made.
            let far = relayed::on(one.presence());
            let also = if far.is_some() { Vec::new() } else { also };
            if let Some(on) = &far {
                relayed::served(&mut record, one.0, wants, on);
            }
            for (field, value) in [
                ("key", json!(format!("{KIND}:{PLACE}:{}", one.address()))),
                ("kind", json!(KIND)),
                ("address", json!(one.address())),
                ("asked", json!(asked)),
                ("title", json!(title)),
                ("parked", json!(one.lives() == Lives::Parked)),
                ("also", Value::Array(also)),
            ] {
                record[field] = value;
            }
            Some((since, record))
        })
        .collect();
    wanting.sort_by(|a, b| a.0.cmp(&b.0));
    wanting.into_iter().map(|(_, record)| record).collect()
}

/// When a question or an approval was first asked, where its session
/// says it asks the same thing again (the harness's `firstSince`,
/// written on a question his own line ended and its session asked
/// again inside the hour, and on an approval its session raises again
/// once its harness began again inside the call that asked it): a
/// time, as text, earlier than this asking's start. An approval said
/// again so was served by its new start alone, and one he had left 83
/// minutes read a minute old (2026-12-18). Anything else under that
/// name says nothing, and none is read on another kind, since a
/// presence is another program's writing and what is served here
/// orders and ages his list.
pub(crate) fn first_since(wants: &Value) -> Option<&str> {
    let first = wants["firstSince"].as_str()?;
    let since = wants["since"].as_str().map(|since| json!(since))?;
    let earlier = clock::ms_of(&json!(first))? < clock::ms_of(&since)?;
    let said_again = matches!(wants["kind"].as_str(), Some("question" | "approval"));
    (said_again && earlier).then_some(first)
}

/// When a line of Joel's own reached the session of a question, or of
/// a run that ended blocked, where the session says one came and its
/// reply hasn't settled the ask yet (the harness's `writtenTo`, which
/// its lib/mesh/want.ts says on those two kinds, each standing through
/// a line written to it): a time, as text. Read on a question alone, a
/// block he had typed to stayed counted as needing him until the run
/// his line began ended (2026-12-18). Anything else under that name
/// says nothing, and none is read on another kind, for the reason
/// `first_since` gives: what is served here keeps an ask out of his
/// pile.
pub(crate) fn written_to(wants: &Value) -> Option<&str> {
    let came = wants["writtenTo"].as_str()?;
    clock::ms_of(&json!(came))?;
    let stands_through = matches!(wants["kind"].as_str(), Some("question" | "blocked"));
    stands_through.then_some(came)
}

/// When a word of Joel's own reached a question's session, where the
/// session says this ask is one it raised in place of another, saying
/// something else after that word: a line he typed there, a pick or
/// his key (its `changedAfterPersonsWord`): a time, as text. He has
/// reason to think the ask done, so his row says it changed (VV0WMB's
/// ruling, 2026-12-17). Anything else under that name says nothing,
/// and none is read on another kind, for the reason `first_since`
/// gives: what is served here words his row.
pub(crate) fn changed_after_word(wants: &Value) -> Option<&str> {
    let came = wants["changedAfterPersonsWord"].as_str()?;
    clock::ms_of(&json!(came))?;
    (wants["kind"] == "question").then_some(came)
}

/// What one want asks, as its session's record and each thing beside it
/// (`also`) say it: its own kind and words, as the bell's notice says
/// them, since the presence may let them go before this does; since
/// when, and since when it was first asked where that is earlier
/// (`firstSince`, there only then); when a line of his own reached its
/// session, until the reply settles it (`writtenTo`, there only
/// then); when a word of his came that it was raised changed after
/// (`changedAfterPersonsWord`, there only then); the answers it offers; the parts
/// it says apart, what led to it among them (`parts`, there only
/// where it says one); whether it rings; who it is; and a sum of all it says (`summed::summed`), by
/// which the shell tells an ask raised anew that is the one he put off
/// from one that isn't; and, for a look that says a kind of notice,
/// the sum it had while that was summed (`sumWas`,
/// `summed::summed_was`), which what was kept of it then is under.
/// One he put off says so (`putOff`) and rings for nothing, and one
/// of those he saved for later says that too (`later`, there only
/// then), by which the shell tells what is held until he brings it
/// back from what an hour brings back.
fn asks(address: &str, wants: &Value, (put_off, now_ms): (&PutOff, u128)) -> Value {
    let Weighed {
        line: said,
        whole,
        withheld,
        ..
    } = weighed(wants);
    let known = known(address, wants);
    let sum = summed::summed(wants);
    let was = summed::summed_was(wants);
    let held = put_off.held_as(&known, &sum, was.as_deref(), now_ms);
    let held_off = held.is_some();
    let mut record = json!({
        "wants": wants["kind"].as_str().unwrap_or(""),
        "said": said,
        "whole": whole,
        "withheld": withheld,
        "since": wants["since"].as_str().unwrap_or(""),
        "answers": answers(wants),
        "rings": rings(wants) && !held_off,
        "putOff": held_off,
        "known": known,
        "sum": sum,
    });
    if let Some(first) = first_since(wants) {
        record["firstSince"] = json!(first);
    }
    if let Some(came) = written_to(wants) {
        record["writtenTo"] = json!(came);
    }
    if let Some(came) = changed_after_word(wants) {
        record["changedAfterPersonsWord"] = json!(came);
    }
    if let Some(was) = was {
        record["sumWas"] = json!(was);
    }
    if let Some(parts) = parts::parts(wants) {
        record["parts"] = parts;
    }
    if held == Some(Until::Later) {
        record["later"] = json!(true);
    }
    unanswered::said(&mut record, wants);
    record
}

/// The most things served beside a session's first (`also`): each is
/// weighed at every making and rung for by the shell, and a presence
/// is another program's writing, so one listing any number is held to
/// the first this many.
const ALSO_AT_MOST: usize = 8;

/// What else a session asks Joel beside the want its record is of
/// (`first`, who that one is), in the order its presence lists
/// everything standing (the harness's `wanting`, which it writes the
/// oldest first), at most `ALSO_AT_MOST`: each want there said
/// his to answer, but an action, which is an item of its own, and a
/// secret's ask, which is put to him where his yes releases it
/// (`joels::asks_joel`). What is its orchestrator's, and what it only
/// wants word of from outside, says no such mark and is left.
///
/// A presence leads with one want, and a record was made of that one
/// alone, so what a session put up while its first still stood was
/// served nowhere: the bell, which rings once for each want it knows,
/// never rang for it. A presence that lists nothing, as an older
/// harness's, asks its first alone.
///
/// Who each is is told before it is weighed: the first stands in the
/// list too, and weighing reads a want's whole ask, up to 4,000
/// characters, which was done for the first a second time at every
/// making and thrown away (a council, 2026-12-12).
///
/// One want is served once. A thing is told from the first by who it
/// is, its address and the id its presence says, but an answer finds
/// a thing by its want, its kind and when it began (`want_id`), and
/// a session holds one want of a kind (the harness's `wanting`, read
/// at 659a251e). So an entry listed under another id with the first's
/// kind and start was served beside it and took the answers meant
/// for the first, which was refused for as long as that entry stood
/// (a later council that day): one whose want is the first's, or
/// that of one listed before it, is left.
fn also(one: Session, first: &Value, put_off: (&PutOff, u128)) -> Vec<Value> {
    let presence = one.presence();
    let standing = presence.and_then(|presence| presence.get("wanting"));
    let lead = presence.and_then(|presence| presence.get("wants"));
    let mut wants_said: Vec<String> = lead.and_then(want_id).into_iter().collect();
    let mut said: Vec<Value> = Vec::new();
    for wants in standing.and_then(Value::as_array).into_iter().flatten() {
        if said.len() == ALSO_AT_MOST {
            break;
        }
        let his = his_beside(wants);
        let who = json!(known(one.address(), wants));
        let want = want_id(wants);
        let served = want.as_ref().is_some_and(|want| wants_said.contains(want));
        if his && !served && who != *first && said.iter().all(|other| other["known"] != who) {
            said.push(asks(one.address(), wants, put_off));
            wants_said.extend(want);
        }
    }
    said
}

/// Whether a want its session lists beside the one it leads with
/// (`wanting`) is Joel's to answer: put to him, no action, and no ask
/// for a secret.
pub(crate) fn his_beside(wants: &Value) -> bool {
    wants["forPerson"] == true && wants["kind"] != "action" && !joels::asks_a_secret(wants)
}

/// The most of a want's whole question read, in characters, as the
/// harness writes it: one past this is none of its writing, so it's left
/// for the short line (85PKB2, 2026-11-24).
const WHOLE_AT_MOST: usize = 4000;

/// A want's short line as its writer gave it, or none where that is a
/// payload and no words (`a_payload`). The harness's one writer of a
/// secret ask says a line of its own, but its reading side takes any
/// string as any kind's line, folded to one line of 120 characters,
/// and drops a whole ask that says no more than its line. So a
/// payload another writer raises, or the start of a longer one, comes
/// as the line alone, and was served unweighed where a row says what
/// its session asks (a council, 2026-12-11, and the harness's keeper's
/// reading of its source at 5033d4c8 that day). What a want is known
/// by asks here (`known`); its want records, its drawer and the
/// Agents row's note (`row.rs`) are served the same line by
/// `weighed`. The row took the presence's line as it is written and
/// so served, one file over, the very letters held back here (a
/// second council that day). The shell's own readings of a presence
/// are not held by it.
pub(crate) fn line(wants: &Value) -> &str {
    let said = wants["said"].as_str().unwrap_or("");
    if unserved(said) { "" } else { said }
}

/// A want's two texts as every reader here is served them, and what
/// of them is held back, from one reading ([`weighed`]).
pub(crate) struct Weighed<'a> {
    /// Its short line as `line` serves it: "" where it says none or
    /// the one it says is held back.
    pub line: &'a str,
    /// Whether it says a short line that is held back, so a row and a
    /// drawer can say an ask is there that they can't show. With only
    /// the line to read, a held line was no line: the Agents row of a
    /// session needing his yes said what the session works on in the
    /// ask's place, which read as a yes asked about that work, and
    /// nothing on the row said a line was held (three readers of a
    /// council, 2026-12-11). A want that says no line holds none back.
    pub held: bool,
    /// What it asks beside its short line, as the harness keeps it
    /// (`asked`: paragraphs, list lines and indentation kept), so
    /// Talk and For You show the whole question with its choices
    /// (Joel's bar of 2026-11-24, that any surface he is in answers a
    /// question in full), and its session's drawer reads it under
    /// what it needs him for. "" where it asks no more than the line,
    /// trimmed, or the ask is held back: one past `WHOLE_AT_MOST`, or
    /// a payload and no words (`a_payload`), whatever kind its want
    /// says. The drawer alone refused a payload, so a secret's under
    /// a kind spelt another way, which `joels::asks_joel` takes for a
    /// want of his, was still served as the want's whole question,
    /// the item it names and the command it's for drawn where he
    /// answers (a council, 2026-12-11). Every reader in this daemon
    /// reads it here, the want record, the drawer and the row, so the
    /// refusal is here. The shell's reading of a look
    /// (launcher/LookWants.js) takes the presence's own `asked` and
    /// is not held by it.
    pub whole: &'a str,
    /// Whether something it asks is served nowhere, its line or its
    /// whole ask.
    pub withheld: bool,
}

/// A want's short line and what it asks beside it, each as it is
/// served, with whether the line is held back and whether something
/// it asks is served nowhere: an ask past `WHOLE_AT_MOST` or a
/// payload, or a short line that is one (`line`), so where he answers
/// can say there is more it can't show rather than nothing. One
/// reading gives all four, so no two can come apart, and the word
/// means the same whichever way the ask was dropped: read as a
/// payload alone, an ask past the most said nothing was held back
/// with its whole text gone (a council, 2026-12-11). The harness
/// writes no payload as the whole ask of a question or a yes (read in
/// its source at 5222958f, 2026-12-11, by its keeper), but a
/// session's own words may be bare JSON, and a look said as a want
/// carries whatever its session wrote.
///
/// An ask that is its own short line says no more than that line, so
/// it is none beside it, and held back only where the line is.
///
/// The line is weighed once here. A row and a drawer asked first
/// whether the line was held and then for the line, and the want's
/// record for the line and then for what stood beside it, each ask a
/// walk of the same text, which is not linear in what it reads
/// (`unserved`); and they asked nothing of the whole ask, so a held
/// line beside an ask that is served was said to be one that can't be
/// shown, over the ask itself (three readers of a council,
/// 2026-12-11).
pub(crate) fn weighed(wants: &Value) -> Weighed<'_> {
    let written = wants["said"].as_str().unwrap_or("");
    let held = unserved(written);
    let line = if held { "" } else { written };
    let said = written.trim();
    let asked = wants["asked"]
        .as_str()
        .filter(|asked| !asked.trim().is_empty() && asked.trim() != said);
    let (whole, withheld) = match asked {
        Some(asked) if unserved(asked) => ("", true),
        Some(asked) => (asked, held),
        None => ("", held),
    };
    Weighed {
        line,
        held,
        whole,
        withheld,
    }
}

/// Whether a text a want says, its short line or its whole ask, is
/// served to no reader: one past `WHOLE_AT_MOST`, which is no writing
/// of the harness's (it folds a line to 120 characters) and is held
/// unread, or a payload. The walk is not linear in what it reads,
/// each string in it walked again as what it spells, and it ran over
/// a line of any length at every making of the records. So it is
/// given only a text `within` the most, and no order of two tests
/// stands to be swapped (two councils, 2026-12-11).
///
/// The text is weighed as it is written, blanks at its ends and all,
/// since that is what is served: weighed trimmed, a few words ahead
/// of any run of blanks were served with the run. The line was
/// weighed as written where it is served and trimmed where the record
/// says what was held back, so one a blank took past the most was
/// dropped with nothing saying so (the second council).
fn unserved(text: &str) -> bool {
    within(text).is_none_or(a_payload)
}

/// A text of a want's where it is no longer than the most read.
fn within(text: &str) -> Option<&str> {
    (text.chars().count() <= WHOLE_AT_MOST).then_some(text)
}

/// Whether what a want asks in full is no words of its session's but a
/// payload, as the node reads a secret ask: read from its start as
/// JSON, an object opens before anything stands that JSON doesn't
/// write. So an object is one, a list holding one however deep, one
/// behind a number or a sentence in quotes, and any of those written
/// as a string, whole or cut short and whatever follows. It is read as
/// the kit puts words on a line and with every letter that takes no
/// cell left out, so nothing unseen standing against a brace hides
/// it: read as written, a byte-order mark ahead of it failed the
/// reading and the payload was drawn with the mark dropped, and with
/// only the kit's unseen letters dropped a joiner, a soft hyphen or a
/// variation selector did the same (two councils, 2026-12-11).
///
/// One walk holds every form, where a rule for each let any two
/// together through: a payload written as a string and cut short, one
/// written so in a list that never closes, one cut short behind a
/// number. And nothing is held by its first letter alone: under a rule that
/// a text led by a bracket and anywhere opening an object was a
/// payload, a question led by a tag in brackets and naming an object
/// further on lost its whole text, with nothing where he answers
/// saying so (a third council, 2026-12-11).
///
/// It keeps a harness's payload from being drawn as a question and is
/// no wall against a session set on showing one: a word ahead of the
/// brace, or an object written as JSON doesn't, is prose and served.
/// What it costs is a question that opens with an object and asks
/// about it after, held back as a payload with more after it is, and
/// one that puts only what JSON writes ahead of an object: a box or a
/// count in brackets, a bare count, or an object's braces in quotes.
/// A numbered list's "1." is no number of JSON's, so that is served.
fn a_payload(asked: &str) -> bool {
    let mut letter = [0; 4];
    let seen: String = terminal_kit::layout::spaced(asked)
        .chars()
        .filter(|one| terminal_kit::layout::width(one.encode_utf8(&mut letter)) > 0)
        .collect();
    let mut rest = seen.trim_start();
    while let Some(lead) = rest.chars().next() {
        rest = match lead {
            '{' => return opens_an_object(&rest[1..]),
            '[' | ']' | ',' => &rest[1..],
            '"' => {
                let (written, after) = string(&rest[1..]);
                if a_payload(&spelt(written)) {
                    return true;
                }
                after
            }
            _ => {
                let end = rest
                    .find(|one: char| {
                        !(one.is_ascii_alphanumeric() || matches!(one, '.' | '+' | '-'))
                    })
                    .unwrap_or(rest.len());
                if !a_scalar(&rest[..end]) {
                    return false;
                }
                &rest[end..]
            }
        }
        .trim_start();
    }
    false
}

/// Whether a token is what a writer of JSON puts where no string,
/// list or object stands: true, false or null, a number as JSON's
/// grammar writes one, or what JavaScript's and Python's writers put
/// for a number JSON has none for. A word is none of them, nor is
/// what only starts as a number, a date or a version, nor a count
/// written with zeros ahead of it, which JSON's grammar refuses. It is
/// weighed by how it is written and not by the reader whose JSON this
/// is, which refuses a number too large to hold: a payload behind one
/// in a list was then prose, and served (a council, 2026-12-11).
fn a_scalar(token: &str) -> bool {
    const NAMED: [&str; 7] = [
        "true",
        "false",
        "null",
        "NaN",
        "Infinity",
        "-Infinity",
        "undefined",
    ];
    /// What follows a run of digits, or none where no digit leads.
    fn digits(text: &str) -> Option<&str> {
        let end = text
            .find(|one: char| !one.is_ascii_digit())
            .unwrap_or(text.len());
        (end > 0).then(|| &text[end..])
    }
    let unsigned = token.strip_prefix('-').unwrap_or(token);
    let padded = |rest: &&str| unsigned.starts_with('0') && unsigned.len() - rest.len() > 1;
    let whole = digits(unsigned).filter(|rest| !padded(rest));
    let part = whole.and_then(|rest| rest.strip_prefix('.').map_or(Some(rest), digits));
    let power = part.and_then(|rest| {
        rest.strip_prefix(['e', 'E']).map_or(Some(rest), |power| {
            digits(power.strip_prefix(['+', '-']).unwrap_or(power))
        })
    });
    NAMED.contains(&token) || power == Some("")
}

/// Whether what follows a brace opens an object as JSON writes one:
/// its close, or a key in quotes and its colon, whatever follows or
/// doesn't.
fn opens_an_object(after: &str) -> bool {
    let after = after.trim_start();
    after.starts_with('}')
        || after
            .strip_prefix('"')
            .is_some_and(|key| string(key).1.trim_start().starts_with(':'))
}

/// A JSON string from just past its opening quote: what is written up
/// to its closing quote and what follows that, or all of it and
/// nothing where it never closes.
fn string(text: &str) -> (&str, &str) {
    let mut escaped = false;
    for (end, letter) in text.char_indices() {
        match letter {
            '\\' if !escaped => escaped = true,
            '"' if !escaped => return (&text[..end], &text[end + 1..]),
            _ => escaped = false,
        }
    }
    (text, "")
}

/// What a JSON string spells, as far as it was written: each escape
/// its letter, a pair of them the one letter they write, a blank for
/// one that parts words, and nothing for an escape cut short or half
/// of a pair. A pair once spelt nothing, so an emoji a writer escaped
/// ahead of an object was dropped and the question read as a payload,
/// where the same one written raw was served (a council, 2026-12-11).
/// Read here and not by the JSON reader, which reads no string that
/// is cut short.
fn spelt(written: &str) -> String {
    let mut spelt = String::new();
    let mut letters = written.chars();
    while let Some(letter) = letters.next() {
        if letter != '\\' {
            spelt.push(letter);
            continue;
        }
        match letters.next() {
            Some('u') => {
                let code = hex(&mut letters);
                let mut ahead = letters.clone();
                let low = (ahead.next() == Some('\\') && ahead.next() == Some('u'))
                    .then(|| hex(&mut ahead))
                    .flatten();
                let pair = code.zip(low).filter(|(high, low)| {
                    (0xD800..0xDC00).contains(high) && (0xDC00..0xE000).contains(low)
                });
                if let Some((high, low)) = pair {
                    letters = ahead;
                    let one = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
                    spelt.extend(char::from_u32(one));
                } else {
                    spelt.extend(code.and_then(char::from_u32));
                }
            }
            Some('n' | 't' | 'r' | 'b' | 'f') => spelt.push(' '),
            Some(other) => spelt.push(other),
            None => {}
        }
    }
    spelt
}

/// The four hex digits of a `\u` escape, or none where it was cut
/// short or is written with anything else.
fn hex(letters: &mut std::str::Chars) -> Option<u32> {
    let code: String = letters.by_ref().take(4).collect();
    let whole = code.len() == 4 && code.bytes().all(|one| one.is_ascii_hexdigit());
    whole.then(|| u32::from_str_radix(&code, 16).ok()).flatten()
}

/// Whether a want stops its session on Joel's keys now, a question or a
/// yes, which the shell's bell rings for: never a run that ended blocked
/// while he was away, which waits for him to look (WCJQSG's pivot,
/// 2026-11-12, on Joel's "my computer constantly dinging instead of being
/// brought to what i need to interact with"), nor a look that asks
/// nothing back, which is a thing to read (`joels::only_shows`). The
/// mark of a panel that went unanswered rings here as any approval,
/// and is silenced after, where what was kept shows its panel reached
/// this daemon (`unanswered::heard`).
fn rings(wants: &Value) -> bool {
    matches!(wants["kind"].as_str(), Some("question" | "approval")) && !joels::only_shows(wants)
}

/// Who a want is, whatever its words say as they count up, so one
/// rewording itself doesn't ring again: its session's address and the
/// harness's own id for it, else its kind and when it began, and its
/// words only when it says no start, as `line` serves them.
///
/// A line held back is known by a mark of its own and none of its
/// letters: with nothing in its place every held line of a kind from
/// a session was one want, so putting one off put off the next for
/// its hour and the shell's bell, which rings once for each it knows,
/// never rang for a second (a council, 2026-12-11). A start said
/// empty is none, as an id said empty is: taken as a start, it made
/// every held line one want again (a second council that day). So
/// did one of blanks, or of any words that are no time, so a start
/// counts only where it is text that reads as one (`clock::ms_of`),
/// and is then said as written (a third). One said as a count was
/// never a start here and is none still.
///
/// The mark is a sum of the line, so none of its letters are written
/// where who a want is goes: every want record, the answer to Not
/// Now, the file of what he put off, and the shell's own file of asks
/// left, which keeps a name past its hour. A sum is no lock: whoever
/// holds one can check a guess at the line against it, and since a
/// payload is mostly fixed keys around a few names and each step of
/// the sum can be undone, can work those names out. It is left
/// unkeyed all the same. A key made at each start would stop the
/// mark being the same at every making, which the files rest on; one
/// kept beside the file of what he put off would hold, but it is one
/// more file to keep and to lose, and all it would guard is whatever
/// a held line says, from whoever reads the records or those two
/// files (the second council asked for the real reason, which is
/// this one). For the harness's own payload that is the name of a
/// secret's item and its command, never the secret; a session's own
/// words written as an object are held and summed the same way, and
/// a short value between keys that are known can be worked out of
/// the sum, so the risk taken is what such a line holds, by one who
/// already reads this user's files (a later council, the same day).
///
/// Three things it doesn't reach. The harness folds a line to 120
/// characters, so two payloads alike that far are one line, one sum
/// and one want. A want put off under the name it had before the
/// mark is put off no longer once the daemon starts on this: it needs
/// him once more, and its next Not Now is kept under the new name.
/// And a want that says a start that is no time is named anew the
/// same way, held or not, and from then by its words, so one that
/// rewords itself as it counts up is a new want at each rewording.
/// The harness says no such start: its reader takes a want only
/// where its start reads as a time, and writes it as RFC 3339 (read
/// in its source at 0b5b0c65, 2026-12-11). What reads as a time here
/// is narrower than most readers take: seconds and a zone must both
/// be said, as `Z` or an offset, so a start with no seconds or no
/// zone is none, and nothing yet says in the journal that one was
/// refused (a later council, the same day).
///
/// An ask that offers answers says which raising it is after all that
/// (`offering`). The harness keeps one want a kind, under one id,
/// through every ask of the kind raised while another stands, and
/// says the topmost (read in its source at 659a251e, 2026-12-12), so
/// by the id alone an ask raised over one he had put off was the one
/// put off, silent for its hour, and one raised over an ask that had
/// rung never rang. The harness counts each raising (`ask.raised`),
/// and that count is the name: two asks under one want are two, the
/// same call asked anew among them. A mark of what an ask says and
/// offers stood here in the count's place, since wants made anew, as
/// after a park or a host's restart, count anew from the clock; but
/// they say again only a question and a block (the harness's
/// internal/session/kept-wants.ts, read at the same commit), which
/// offer no answers and say no count, and under the mark a call
/// asked anew was the call before it, put off with it and silent
/// where that one had rung (a council, 2026-12-12). A session whose
/// harness counts none says a mark still, of everything the ask
/// says. A want that offers no answers says neither and is known as
/// it was. And as with a held line's mark, an ask put off under the
/// name it had before this is put off no longer once the daemon
/// starts on it.
fn known(address: &str, wants: &Value) -> String {
    let said = |field: &str| wants[field].as_str().filter(|said| !said.is_empty());
    let named = said("id").map_or_else(
        || {
            let kind = wants["kind"].as_str().unwrap_or("");
            let started = said("since").filter(|_| clock::ms_of(&wants["since"]).is_some());
            let begun = started.map_or_else(
                || match (line(wants), said("said")) {
                    ("", Some(held)) => marked(held),
                    (line, _) => line.to_owned(),
                },
                str::to_owned,
            );
            format!("{address} {kind} {begun}")
        },
        |id| format!("{address} {id}"),
    );
    match offering(wants) {
        Some(mark) => format!("{named} {mark}"),
        None => named,
    }
}

/// A held line's mark in who its want is: a sum of its bytes, none of
/// its letters.
fn marked(held: &str) -> String {
    format!("held:{:016x}", sum(held))
}

/// Which ask an ask that offers answers is, in who its want is, none
/// where it offers none (`answers`): the count of its raising where
/// its session says one, else a mark, a sum of its line and its whole
/// question as its session said them, whether his own words are
/// taken, and each answer's value, label and description in the order
/// served. Each is led by its length, so no ask can be worded to sum
/// as another whose words fall otherwise, which a character set
/// between them, one an ask may hold itself, let through. None of its
/// letters are written, as with a held line's.
fn offering(wants: &Value) -> Option<String> {
    let offered = answers(wants);
    let choices = offered["choices"].as_array()?;
    // One that offers no choice, only his own words, is known as it
    // was before it offered them (wants/own_words.rs).
    if choices.is_empty() {
        return None;
    }
    if let Some(raised) = offered["raised"].as_u64() {
        return Some(format!("raised:{raised}"));
    }
    let mut summed = String::new();
    let mut add = |text: &str| {
        summed.push_str(&text.len().to_string());
        summed.push(':');
        summed.push_str(text);
    };
    for field in ["said", "asked"] {
        add(wants[field].as_str().unwrap_or(""));
    }
    add(if offered["own"] == true { "own" } else { "" });
    for one in choices {
        for field in ["value", "label", "description"] {
            add(one[field].as_str().unwrap_or(""));
        }
    }
    Some(format!("asks:{:016x}", sum(&summed)))
}

/// A sum of some text's bytes (FNV-1a, 64 bits), the same at every
/// making and on every machine, which the standard hasher doesn't
/// promise from one build to the next.
fn sum(of: &str) -> u64 {
    of.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// What a want offers, as the shell once read it for itself: null when
/// it offers no answers, else the want's id as the session knows it,
/// `<kind>@<since>`, its answers with the one it recommends first and the
/// rest in its order, each `{ value, label, description, recommended }`,
/// and whether it takes Joel's own words. A session elsewhere with them is
/// one Joel can answer from here (`Session::actionable`). An answer that
/// says what picking it bids of a post in his name says so here too
/// (`bid`, bid.rs's `served`), which his pick is held to (`answer_by`).
///
/// With them the count of its raising, `raised`, where its session names
/// one (the harness's `ask.raised`): the id is its kind's, kept through
/// every ask of the kind raised while another stands, so only the count
/// tells one ask from the next, two alike among them. A session that
/// names none, as one started before its harness counted, has none here.
///
/// [`raising`] reads the count.
pub(crate) fn answers(wants: &Value) -> Value {
    let ask = &wants["ask"];
    let (Some(given), Some(want)) = (ask["choices"].as_array(), want_id(wants)) else {
        return Value::Null;
    };
    let recommended = ask["recommended"].as_str().unwrap_or("");
    let choices: Vec<Value> = given
        .iter()
        .filter_map(|one| {
            let value = one["value"].as_str().filter(|value| !value.is_empty())?;
            let label = one["label"]
                .as_str()
                .filter(|label| !label.is_empty())
                .unwrap_or(value);
            let mut choice = json!({
                "value": value,
                "label": label,
                "description": one["description"].as_str().unwrap_or(""),
                "recommended": !recommended.is_empty() && value == recommended,
            });
            if let Some(bid) = bid::served(one) {
                choice["bid"] = bid;
            }
            Some(choice)
        })
        .collect();
    if choices.is_empty() {
        return own_words::offered(ask, &want).unwrap_or(Value::Null);
    }
    let (first, rest): (Vec<Value>, Vec<Value>) = choices
        .into_iter()
        .partition(|one| one["recommended"] == true);
    let mut offered = json!({
        "want": want,
        "choices": first.into_iter().chain(rest).collect::<Vec<_>>(),
        "own": ask["allowOther"] == true,
    });
    if let Some(raised) = raising(&ask["raised"]) {
        offered["raised"] = json!(raised);
    }
    offered
}

/// The id a want is known to its session by: its kind and when it
/// began, to the millisecond (`<kind>@<since>`, as the harness makes
/// one). None where it says no time that can be read.
pub(crate) fn want_id(wants: &Value) -> Option<String> {
    let since = clock::ms_of(&wants["since"])?;
    let kind = wants["kind"].as_str().unwrap_or("");
    Some(format!("{kind}@{}", clock::text_of(since)))
}

/// What the choice of `value` an answer picks bids (bid.rs's `picked`),
/// among what the session at `address` offers in `records` for the
/// thing `said` answers (`offered`); none where it picks nothing that
/// bids.
fn bid_of(
    records: &[Value],
    address: &str,
    said: &Value,
    value: &Value,
) -> Option<Result<Value, Value>> {
    let record = records.iter().find(|one| {
        one["address"]
            .as_str()
            .is_some_and(|own| capitals(own) == address)
    })?;
    bid::picked(offered(record, &said["want"]), value, &said["bid"])
}

/// What the thing an answer is for offers, among what a session's
/// `record` asks: a thing beside its first (`also`) where the answer
/// names that thing's want (`named`), else the first's own, which an
/// answer naming another want is then refused against (`answer_of`).
///
/// Each thing beside the first is served with the answers it offers,
/// and the shell takes those as a way to act on it from here, but an
/// answer was looked for among the first's alone: one to a thing
/// beside was refused as asking something else, so the bell rang for
/// what nothing here could answer (a council, 2026-12-12). The
/// session finds the want an answer names among all it has standing
/// (the harness's `answer`, its internal/session/wants.ts), so the id
/// served here is all it needs. No thing beside is of the first's
/// want (`also`), so the order looked in finds no other.
fn offered<'a>(record: &'a Value, named: &Value) -> &'a Value {
    let beside = record["also"].as_array().into_iter().flatten();
    beside
        .map(|thing| &thing["answers"])
        .find(|answers| answers["want"].is_string() && answers["want"] == *named)
        .unwrap_or(&record["answers"])
}

/// The most a raising counts to: the harness counts in JavaScript, whose
/// whole numbers are exact only this far.
const RAISED_MOST: u64 = (1 << 53) - 1;

/// The count of a raising, as the harness says one: a whole number from
/// one up. Anything else names none: a want's is left out of what it
/// offers, and an answer naming one is refused (`answer_of`).
fn raising(said: &Value) -> Option<u64> {
    said.as_u64()
        .filter(|count| (1..=RAISED_MOST).contains(count))
}

/// The node's ask that answers a session's want, as `acts::done` takes
/// it, from `{ "ask": "answer", "address", "want", "value" }` or `"other"`
/// for Joel's own words: the want found among `wants` by its address, so a
/// want gone or answered since is refused rather than answered, as is one
/// naming another `want` than it asks, so words given to what he was
/// shown never answer a newer ask. One naming none, or a `want` that's
/// no words, answers the one thing its session asks, as before shells
/// named it. Where a thing beside its first can be answered too it's
/// refused, saying so and where to answer: every shell names the want
/// now, and one that failed to, with several things asked, sent his
/// yes to whatever its session led with, an `Allow bash?` among them
/// (a council, 2026-12-12). None for any other ask.
///
/// One naming the raising he was shown, `raised`, is steered with the
/// count it named, which the session checks against the one standing as
/// the answer arrives: the id alone held his answer to a session's first
/// ask to be one to its next. A pick naming one is refused the same way
/// here where its session's ask now counts another. His own words are
/// not: a raising moves where what is asked does not, as at a session's
/// start, and which ask his words answer is the session's to read, by
/// the count beside what it asked then, so none of his words are turned
/// back for a count (VV0WMB's ruling, 2026-12-17). One naming none goes
/// naming none: which
/// raising he read is its asker's to say, the row that drew it, and the
/// count this ask says here by the time he presses is only what stands
/// now. Filled in here, as it was, it told the session he had read a
/// raising no row had shown him, so the session could refuse no pick for
/// naming none (F31DTY's read, 2026-12-17). Only an answer the daemon
/// kept goes with the count held here ([`handed_of`]). One naming a
/// `raised` that's no count is refused here, saying
/// so: left out, as it was, it went as an answer to whatever its session
/// asked by then, the very thing a count is named to stop (#9167's
/// round).
///
/// One naming a talk, `talk` (receipts.rs), is steered with it as the
/// steer's `id`, so its session says how the answer went on that talk's
/// lines; one naming a talk that's no answer's is refused, saying so.
///
/// One naming a want served beside its session's first answers that
/// thing, held to the raising it says (`offered`).
pub fn answer_of(said: &Value, wants: &[Value], now_ms: u128) -> Option<Result<Value, String>> {
    if said["ask"] != "answer" {
        return None;
    }
    // Only by an address of an address's shape, as an act is asked
    // (acts.rs): this is the steer that carries Joel's answer, and the
    // long s reads as S in Unicode's capitals.
    let address = match asked_by("answer", &said["address"]) {
        Ok(address) => address,
        Err(why) => return Some(Err(why)),
    };
    let Some(record) = wants.iter().find(|one| {
        one["address"]
            .as_str()
            .is_some_and(|own| capitals(own) == address)
    }) else {
        return Some(Err(format!(
            "{address} asks Joel nothing he can answer here"
        )));
    };
    if let Some(why) = relayed::words_refused(record, said, &address) {
        return Some(Err(why));
    }
    let named = said["want"].as_str().filter(|named| !named.is_empty());
    let beside = record["also"].as_array().into_iter().flatten();
    if named.is_none() && beside.into_iter().any(|thing| thing["answers"].is_object()) {
        return Some(Err(format!(
            "{address} asks more than one thing and the answer didn't say which it's \
             for, so it wasn't sent: answer it in its session"
        )));
    }
    let offered = offered(record, &said["want"]);
    let Some(want) = offered["want"].as_str() else {
        return Some(Err(format!(
            "{address} asks Joel nothing he can answer here"
        )));
    };
    let raised = raising(&said["raised"]);
    if raised.is_none() && !said["raised"].is_null() {
        return Some(Err(format!(
            "the answer to {address} named a raising that's no count, so it wasn't sent"
        )));
    }
    let Ok(talk) = receipts::id_of(&said["talk"]) else {
        return Some(Err(format!(
            "the answer to {address} named a talk that's no answer's, so it wasn't sent"
        )));
    };
    let standing = raising(&offered["raised"]);
    let other_want = named.is_some_and(|named| named != want);
    // Only a pick is held to the raising standing: his words go on
    // with the count they name, and its session reads which ask they
    // answer.
    let picks = said["value"]
        .as_str()
        .is_some_and(|value| !value.is_empty());
    let other_raising = picks
        && raised
            .zip(standing)
            .is_some_and(|(named, now)| named != now);
    if other_want || other_raising {
        return Some(Err(format!("{address} asks something else now")));
    }
    // One kept while its session is unheard says so in its own words
    // (`kept_answer`).
    let heard = record["unheard"] != true;
    if let Some(why) = own_words::picked(offered, said, &address).filter(|_| heard) {
        return Some(Err(why));
    }
    let mut steer = json!({
        "act": "answer",
        "want": want,
        "from": "joel",
        "at": clock::text_of(i64::try_from(now_ms).unwrap_or(0)),
    });
    if let Some(raised) = raised {
        steer["raised"] = json!(raised);
    }
    if let Some(talk) = talk {
        steer["id"] = json!(talk);
    }
    if let Some(value) = said["value"].as_str().filter(|value| !value.is_empty()) {
        steer["value"] = json!(value);
    } else if let Some(other) = said["other"]
        .as_str()
        .map(str::trim)
        .filter(|o| !o.is_empty())
    {
        steer["other"] = json!(other);
    } else {
        return Some(Err("an answer needs a value or Joel's own words".to_owned()));
    }
    Some(Ok(
        json!({"ask": "steer", "address": address, "steer": steer}),
    ))
}

/// [`answer_of`] for an answer the daemon kept and hands now, `said`
/// what is kept of it as an ask (kept.rs's `to_give`) and `record` the
/// ask its session says again: steered with the count that record says,
/// where it says one. What is kept names no raising, and no row is
/// pressed as it goes; the keep hands it only where the ask said again
/// shows him what the one he answered did (kept.rs's `said_again`), so
/// the count is one the daemon answers for (DM2UB0's ruling,
/// 2026-12-17), where at a press it would be a guess at what he read.
pub fn handed_of(said: &Value, record: &Value, now_ms: u128) -> Option<Result<Value, String>> {
    let mut ask = answer_of(said, std::slice::from_ref(record), now_ms)?;
    let standing = raising(&offered(record, &said["want"])["raised"]);
    if let (Ok(ask), Some(standing)) = (&mut ask, standing)
        && ask["steer"].get("raised").is_none()
    {
        ask["steer"]["raised"] = json!(standing);
    }
    Some(ask)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking(address: &str, standing: &str, wants: &Value) -> Value {
        json!({"standing": standing, "presence": {"addresses": [address],
            "questInfo": {"title": format!("{address} Quest")}, "wants": wants}})
    }

    fn served(sessions: &[Value]) -> Vec<Value> {
        served_at(sessions, &PutOff::default(), 0)
    }

    /// A running session whose presence leads with `lead` and says
    /// `standing` as everything it has standing, as the harness lists
    /// it: each want with whether it is the person's, then its senses.
    fn asking_all(address: &str, lead: &Value, standing: &[Value]) -> Value {
        let mut session = asking(address, "running", lead);
        session["presence"]["wanting"] = json!(standing);
        session
    }

    /// A want as a presence lists it standing, the person's or not.
    fn standing(want: &Value, for_person: bool) -> Value {
        let mut one = want.clone();
        one["forPerson"] = json!(for_person);
        one
    }

    /// A session with a question standing put up a look that asks, twenty
    /// minutes on: its presence still led with the question, the one
    /// record served for it was the question's, and the bell, which rings
    /// once for each want it knows, never rang for the look (Joel's
    /// desktop, 2026-12-12, 01:26 UTC: he made eleven trips to a session
    /// that had asked him and been silent). Each thing it asks him beside
    /// the first is served on its record, known by itself, so each rings
    /// for itself: never its orchestrator's, an action, a secret's ask or
    /// what it only wants word of from outside.
    #[test]
    fn what_a_session_asks_beside_its_first_is_served_each_known_by_itself() {
        let question = json!({"id": "question@2026-12-12T01:06:10.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-12T01:06:10.000Z"});
        let look = json!({"id": "approval@2026-12-12T01:26:11.000Z", "kind": "approval",
            "said": "Look: the chart", "since": "2026-12-12T01:26:11.000Z",
            "ask": {"choices": [{"value": "Keep It"}, {"value": "Roll It Back"}],
                "raised": 7}});
        let stuck = json!({"id": "blocked@2026-12-12T01:30:00.000Z", "kind": "blocked",
            "said": "no road on", "since": "2026-12-12T01:30:00.000Z"});
        let of_kind = |kind: &str| {
            json!({"id": format!("{kind}@2026-12-12T01:10:00.000Z"),
            "kind": kind, "said": "not his", "since": "2026-12-12T01:10:00.000Z"})
        };
        let all = [
            standing(&question, true),
            standing(&of_kind("question"), false),
            standing(&of_kind("action"), true),
            standing(&of_kind("secret-ask"), true),
            standing(&look, true),
            standing(&stuck, true),
            json!({"unit": "changes/github.com/o/r/1", "id": "s1"}),
        ];
        let mut put_off = PutOff::default();
        let wants = served_at(&[asking_all("SKIFF", &question, &all)], &put_off, 0);
        let known: Vec<&Value> = wants.iter().map(|one| &one["known"]).collect();
        assert_eq!(
            known,
            [&json!("SKIFF question@2026-12-12T01:06:10.000Z")],
            "a session is one record still, the one its presence leads with"
        );
        assert_eq!(
            wants[0]["also"],
            json!([{"wants": "approval", "said": "Look: the chart", "whole": "",
                "withheld": false, "since": "2026-12-12T01:26:11.000Z",
                "answers": {"want": "approval@2026-12-12T01:26:11.000Z", "own": false,
                    "raised": 7, "choices": [
                        {"value": "Keep It", "label": "Keep It", "description": "",
                            "recommended": false},
                        {"value": "Roll It Back", "label": "Roll It Back", "description": "",
                            "recommended": false}]},
                "rings": true, "putOff": false, "sum": summed::summed(&look),
                "known": "SKIFF approval@2026-12-12T01:26:11.000Z raised:7"},
                {"wants": "blocked", "said": "no road on", "whole": "", "withheld": false,
                "since": "2026-12-12T01:30:00.000Z", "answers": null, "rings": false,
                "putOff": false, "sum": summed::summed(&stuck),
                "known": "SKIFF blocked@2026-12-12T01:30:00.000Z"}]),
            "what else it asks him isn't served beside its first, each as its first is, \
             in the order its presence lists them, and nothing that isn't his to answer"
        );
        let _ = put_off.put(
            "SKIFF approval@2026-12-12T01:26:11.000Z raised:7",
            "",
            1_000,
        );
        let later = served_at(&[asking_all("SKIFF", &question, &all)], &put_off, 2_000);
        assert_eq!(
            (
                &later[0]["rings"],
                &later[0]["also"][0]["rings"],
                &later[0]["also"][0]["putOff"]
            ),
            (&json!(true), &json!(false), &json!(true)),
            "one of them put off rings for nothing and says so, its session's first as it was"
        );
        let alone = served(&[asking("KELP", "running", &question)]);
        assert_eq!(
            alone[0]["also"],
            json!([]),
            "a presence that lists nothing standing, as an older harness's, asks its first alone"
        );
    }

    /// A session whose ask his own line ended, and which asks the same
    /// thing again inside the hour, says when it first asked beside the
    /// new asking's start (the harness's `firstSince`, on a question
    /// or an approval alone). Served by its new start alone, the ask
    /// he had left for an hour stood in For You as a minute old, under
    /// asks that had waited less. The record carries the first asking,
    /// and the records
    /// come by it; who the ask is, its sum and the want an answer names
    /// are of the new asking still, so the bell and a row he put off
    /// read what they did.
    #[test]
    fn a_question_asked_again_says_when_it_was_first_asked() {
        let again = json!({"kind": "question", "said": "which tide?",
            "since": "2026-12-16T01:10:00.000Z", "firstSince": "2026-12-16T00:20:00.000Z"});
        let mut plain = again.clone();
        let _ = plain.as_object_mut().expect("a want").remove("firstSince");
        let other = json!({"kind": "question", "said": "which sail?",
            "since": "2026-12-16T01:00:00.000Z"});
        let wants = served(&[
            asking("KELP", "running", &other),
            asking("SKIFF", "running", &again),
        ]);
        let order: Vec<&Value> = wants.iter().map(|one| &one["address"]).collect();
        assert_eq!(
            (order, &wants[0]["firstSince"], &wants[0]["since"]),
            (
                vec![&json!("SKIFF"), &json!("KELP")],
                &json!("2026-12-16T00:20:00.000Z"),
                &json!("2026-12-16T01:10:00.000Z")
            ),
            "an ask first made fifty minutes before its new start isn't served ahead of \
             one made after that, saying both its first asking and its new one"
        );
        let as_plain = served(&[asking("SKIFF", "running", &plain)]);
        for part in ["known", "sum", "answers", "rings"] {
            assert_eq!(
                wants[0][part], as_plain[0][part],
                "saying when it was first asked changed the ask's `{part}`"
            );
        }
        assert_eq!(
            as_plain[0].get("firstSince"),
            None,
            "an ask that says no first asking is served one"
        );
        let said = |first: Value, kind: &str| {
            let mut want = again.clone();
            want["firstSince"] = first;
            want["kind"] = json!(kind);
            served(&[asking("SKIFF", "running", &want)])[0]
                .get("firstSince")
                .cloned()
        };
        let at = |time: &str| json!(format!("2026-12-16T{time}:00.000Z"));
        for (first, kind, why) in [
            (at("01:10"), "question", "the new asking's own start"),
            (at("02:00"), "question", "a time after the new asking"),
            (json!("an hour ago"), "question", "no time"),
            (json!(1_797_380_400_000_i64), "question", "a number"),
            (json!(""), "question", "nothing"),
            (Value::Null, "question", "null"),
            (at("00:20"), "blocked", "on a block"),
            (at("01:10"), "approval", "an approval's own start"),
        ] {
            assert_eq!(
                said(first, kind),
                None,
                "a first asking that is {why} isn't dropped"
            );
        }
        assert_eq!(
            said(at("00:20"), "approval"),
            Some(at("00:20")),
            "an approval said again doesn't say when it was first asked"
        );
        let lead = json!({"kind": "approval", "said": "Run it",
            "since": "2026-12-16T00:50:00.000Z"});
        let beside = served(&[asking_all(
            "SKIFF",
            &lead,
            &[standing(&lead, true), standing(&again, true)],
        )]);
        assert_eq!(
            beside[0]["also"][0]["firstSince"],
            json!("2026-12-16T00:20:00.000Z"),
            "an ask beside its session's first doesn't say when it was first asked"
        );
    }

    /// A line Joel writes to an asking session doesn't end its ask: the
    /// session says when his line came (the harness's `writtenTo`, on a
    /// question and on a block) until its reply settles the ask. The record
    /// carries that time, so his list can show the ask as written to
    /// and keep it out of the pile. Who the ask is, its sum, its
    /// answers and its ring are as before his line, so the mark's
    /// coming and going rings nothing and lifts no putting off.
    #[test]
    fn a_question_he_wrote_to_says_when_his_line_came() {
        let came = json!("2026-12-16T01:30:00.000Z");
        let written = json!({"kind": "question", "said": "which tide?",
            "since": "2026-12-16T01:10:00.000Z", "writtenTo": came});
        let mut plain = written.clone();
        let _ = plain.as_object_mut().expect("a want").remove("writtenTo");
        let wants = served(&[asking("SKIFF", "running", &written)]);
        let as_plain = served(&[asking("SKIFF", "running", &plain)]);
        assert_eq!(
            (wants[0].get("writtenTo"), as_plain[0].get("writtenTo")),
            (Some(&came), None),
            "an ask he wrote to doesn't say when his line came, or one he didn't says one"
        );
        for part in ["known", "sum", "answers", "rings", "since", "said"] {
            assert_eq!(
                wants[0][part], as_plain[0][part],
                "his line to an ask changed its `{part}`"
            );
        }
        let said = |at: Value, kind: &str| {
            let mut want = written.clone();
            want["writtenTo"] = at;
            want["kind"] = json!(kind);
            served(&[asking("SKIFF", "running", &want)])[0]
                .get("writtenTo")
                .cloned()
        };
        for (at, kind, why) in [
            (json!("a minute ago"), "question", "no time"),
            (json!(1_797_380_400_000_i64), "question", "a number"),
            (json!(""), "question", "nothing"),
            (Value::Null, "question", "null"),
            (came.clone(), "approval", "on an approval"),
        ] {
            assert_eq!(
                said(at, kind),
                None,
                "a time his line came that is {why} isn't dropped"
            );
        }
        let lead = json!({"kind": "approval", "said": "Run it",
            "since": "2026-12-16T00:50:00.000Z"});
        let beside = served(&[asking_all(
            "SKIFF",
            &lead,
            &[standing(&lead, true), standing(&written, true)],
        )]);
        assert_eq!(
            beside[0]["also"][0]["writtenTo"], came,
            "an ask beside its session's first doesn't say when his line came"
        );
    }

    /// A line Joel writes to a session that rests blocked ends no block
    /// either: its harness marks the block as it marks a question, and
    /// the run his line starts settles it. Read on a question alone, the
    /// mark left a block he had just typed to in his pile until that run
    /// ended (PN2VZC's, 2026-12-18, 17:27:00Z to 17:27:32Z). Its record
    /// carries the time as a question's does, first or beside another,
    /// and is otherwise the record it was before his line, to the
    /// letter: who the ask is and its sum with the rest, so what is kept
    /// of it, a putting off or an answer owed, is kept of the same ask.
    #[test]
    fn a_block_he_wrote_to_says_when_his_line_came_and_is_the_ask_it_was() {
        let came = json!("2026-12-18T17:27:00.000Z");
        let written = json!({"id": "blocked@2026-12-18T17:20:00.000Z", "kind": "blocked",
            "said": "on the key only you hold", "since": "2026-12-18T17:20:00.000Z",
            "ask": {"choices": [], "allowOther": true, "raised": 3},
            "writtenTo": came});
        let unmarked = |want: &Value| {
            let mut plain = want.clone();
            let _ = plain.as_object_mut().expect("a record").remove("writtenTo");
            plain
        };
        let plain = unmarked(&written);
        let wants = served(&[asking("SKIFF", "running", &written)]);
        let as_plain = served(&[asking("SKIFF", "running", &plain)]);
        assert_eq!(
            (wants[0].get("writtenTo"), as_plain[0].get("writtenTo")),
            (Some(&came), None),
            "a block he wrote to doesn't say when his line came, or one he didn't says one"
        );
        assert_eq!(
            (&wants[0]["known"], &wants[0]["sum"], &wants[0]["rings"]),
            (
                &json!("SKIFF blocked@2026-12-18T17:20:00.000Z"),
                &json!(summed::summed(&plain)),
                &json!(false)
            ),
            "who a block he wrote to is, its sum and that it rings for nothing moved by his line"
        );
        assert_eq!(
            unmarked(&wants[0]),
            as_plain[0],
            "his line to a block changed something of its record beside the mark"
        );
        for (at, why) in [
            (json!("a minute ago"), "no time"),
            (json!(1_797_614_820_000_i64), "a number"),
            (json!(""), "nothing"),
            (Value::Null, "null"),
        ] {
            let mut want = written.clone();
            want["writtenTo"] = at;
            assert_eq!(
                served(&[asking("SKIFF", "running", &want)]),
                as_plain,
                "a block whose time his line came is {why} isn't served as one he never wrote to"
            );
        }
        let lead = json!({"kind": "question", "said": "which tide?",
            "since": "2026-12-18T17:00:00.000Z"});
        let beside = |block: &Value| {
            let all = [standing(&lead, true), standing(block, true)];
            served(&[asking_all("SKIFF", &lead, &all)])[0]["also"][0].clone()
        };
        assert_eq!(
            (
                beside(&written)["writtenTo"].clone(),
                unmarked(&beside(&written))
            ),
            (came, beside(&plain)),
            "a block beside its session's first doesn't say when his line came, or says \
             something else beside it"
        );
    }

    /// A question its session raises in place of one that stood, saying
    /// something else after a line, a pick or a key of Joel's reached
    /// it, says when that came (`changedAfterPersonsWord`, on a question
    /// alone): he has reason to think the ask done, so his row says it
    /// changed (VV0WMB's ruling, 2026-12-17). The record carries that
    /// time and nothing else moves by it: who the ask is, its answers
    /// and its ring are the raising's own.
    #[test]
    fn a_question_changed_after_his_word_says_when_that_came() {
        let came = json!("2026-12-17T21:20:00.000Z");
        let changed = json!({"kind": "question", "said": "which tide now?",
            "since": "2026-12-17T21:23:28.000Z", "changedAfterPersonsWord": came});
        let mut plain = changed.clone();
        let _ = plain
            .as_object_mut()
            .expect("a want")
            .remove("changedAfterPersonsWord");
        let wants = served(&[asking("SKIFF", "running", &changed)]);
        let as_plain = served(&[asking("SKIFF", "running", &plain)]);
        assert_eq!(
            (
                wants[0].get("changedAfterPersonsWord"),
                as_plain[0].get("changedAfterPersonsWord")
            ),
            (Some(&came), None),
            "an ask changed after his word doesn't say when that came, or a plain one says one"
        );
        for part in ["known", "answers", "rings", "since", "said"] {
            assert_eq!(
                wants[0][part], as_plain[0][part],
                "saying it changed after his word moved an ask's `{part}`"
            );
        }
        let said = |at: Value, kind: &str| {
            let mut want = changed.clone();
            want["changedAfterPersonsWord"] = at;
            want["kind"] = json!(kind);
            served(&[asking("SKIFF", "running", &want)])[0]
                .get("changedAfterPersonsWord")
                .cloned()
        };
        for (at, kind, why) in [
            (json!("after his line"), "question", "no time"),
            (json!(true), "question", "a yes"),
            (json!(""), "question", "nothing"),
            (came.clone(), "approval", "on an approval"),
        ] {
            assert_eq!(
                said(at, kind),
                None,
                "a time his word came that is {why} isn't dropped"
            );
        }
        let lead = json!({"kind": "approval", "said": "Run it",
            "since": "2026-12-17T20:50:00.000Z"});
        let beside = served(&[asking_all(
            "SKIFF",
            &lead,
            &[standing(&lead, true), standing(&changed, true)],
        )]);
        assert_eq!(
            beside[0]["also"][0]["changedAfterPersonsWord"], came,
            "an ask beside its session's first doesn't say it changed after his word"
        );
    }

    /// The harness keeps one want a kind, under one id, through every
    /// ask of the kind raised while another stands, and says the topmost
    /// (read in its source at 659a251e, 2026-12-12). Known by that id
    /// alone, an ask raised over one Joel had put off was the one put
    /// off, held silent for its hour, and one raised over one that had
    /// rung never rang. So an ask that offers answers is known by the
    /// count of its raising beside the id, as its harness counts one:
    /// another raising is another name, the same call asked anew among
    /// them, which a mark of its words held to be the ask before it,
    /// silent for good while its want stood (a council, 2026-12-12). A
    /// want that offers none is known as it was, so one rewording
    /// itself as it counts up is one want still.
    #[test]
    fn an_ask_raised_over_another_of_its_kind_is_known_by_itself() {
        let id = "approval@2026-12-12T03:12:00.000Z";
        let ask = |said: &str, offered: &[&str], raised: u64| {
            let choices: Vec<Value> = offered.iter().map(|one| json!({"value": one})).collect();
            json!({"id": id, "kind": "approval", "said": said,
                "since": "2026-12-12T03:12:00.000Z",
                "ask": {"choices": choices, "raised": raised}})
        };
        let look = ask("Look: the chart", &["Keep It", "Roll It Back"], 7);
        let call = ask("Allow bash?", &["yes", "no"], 8);
        let again = ask("Allow bash?", &["yes", "no"], 9);
        let who = |want: &Value| known("SKIFF", want);
        assert_eq!(
            [who(&look), who(&call), who(&again)],
            [
                format!("SKIFF {id} raised:7"),
                format!("SKIFF {id} raised:8"),
                format!("SKIFF {id} raised:9")
            ],
            "who an ask, the one raised over it and the same call asked anew are, their \
             want's id one: each by the count of its raising"
        );
        let reworded = ask("Look: the chart, redrawn", &["Keep It"], 7);
        let stuck = json!({"id": "blocked@2026-12-12T03:20:00.000Z", "kind": "blocked",
            "said": "no road on", "since": "2026-12-12T03:20:00.000Z"});
        let lead_and_copy = served(&[asking_all(
            "SKIFF",
            &look,
            &[
                standing(&reworded, true),
                standing(&call, true),
                standing(&stuck, true),
            ],
        )]);
        assert_eq!(
            lead_and_copy[0]["also"]
                .as_array()
                .map(|beside| beside.iter().map(|one| &one["known"]).collect::<Vec<_>>()),
            Some(vec![&json!("SKIFF blocked@2026-12-12T03:20:00.000Z")]),
            "what is served beside a first whose list says its copy worded otherwise \
             under the same raising, another raising of its want and a want of another \
             kind: the last alone, a session holding one want of a kind"
        );
        let counting = |said: &str| {
            json!({"id": id, "kind": "approval", "said": said,
            "since": "2026-12-12T03:12:00.000Z"})
        };
        assert_eq!(
            [
                who(&counting("Holds 2 calls")),
                who(&counting("Holds 3 calls"))
            ],
            [format!("SKIFF {id}"), format!("SKIFF {id}")],
            "who a want that offers no answers is, reworded or not: its id alone"
        );
        let mut put_off = PutOff::default();
        let _ = put_off.put(&who(&look), "", 1_000);
        let said = |want: &Value, put_off: &PutOff| {
            let wants = served_at(&[asking("SKIFF", "running", want)], put_off, 2_000);
            (wants[0]["putOff"].clone(), wants[0]["rings"].clone())
        };
        assert_eq!(
            [said(&look, &put_off), said(&call, &put_off)],
            [(json!(true), json!(false)), (json!(false), json!(true))],
            "whether the ask he put off and the one raised over it say so and ring"
        );
        let _ = put_off.put(&who(&call), "", 1_000);
        assert_eq!(
            [said(&call, &put_off), said(&again, &put_off)],
            [(json!(true), json!(false)), (json!(false), json!(true))],
            "whether a call he put off and the same call asked anew say so and ring"
        );
    }

    /// A session whose harness counts no raising, as one started before
    /// it did, says none: its ask is known by a mark of all it says and
    /// offers, a sum and none of its letters, the same at every making.
    /// The mark summed the short line and each answer's value and label
    /// alone, set off by control characters an ask may itself hold, so
    /// two asks alike in those and unlike in the whole question, an
    /// answer's description or whether his own words are taken were
    /// one, and one could be worded to sum as another (a council,
    /// 2026-12-12).
    #[test]
    fn an_ask_of_a_harness_that_counts_no_raising_is_known_by_all_it_says() {
        let id = "approval@2026-12-12T03:12:00.000Z";
        let ask = |said: &str, whole: &str, choices: Value, own: bool| {
            json!({"id": id, "kind": "approval", "said": said, "asked": whole,
                "since": "2026-12-12T03:12:00.000Z",
                "ask": {"choices": choices, "allowOther": own}})
        };
        let offers = json!([{"value": "yes", "label": "Yes", "description": "runs it"},
            {"value": "no"}]);
        let (line, whole) = ("Allow bash?", "Allow bash?\n\nls");
        let call = ask(line, whole, offers.clone(), false);
        let who = |want: &Value| known("SKIFF", want);
        let mark = who(&call);
        assert!(
            mark.starts_with(&format!("SKIFF {id} asks:")) && mark.len() == id.len() + 28,
            "who an ask that says no count is: its want's id and a mark of sixteen \
             letters, not {mark}"
        );
        let mut counted = call.clone();
        counted["ask"]["raised"] = json!(0);
        let other = |field: usize, with: Value| {
            let mut offers = offers.clone();
            offers[field / 3][["value", "label", "description"][field % 3]] = with;
            ask(line, whole, offers, false)
        };
        let others = [
            ask(line, whole, offers.clone(), false),
            counted,
            ask(line, "Allow bash?\n\nrm -r .", offers.clone(), false),
            ask("Allow sh?", whole, offers.clone(), false),
            ask(line, whole, offers.clone(), true),
            other(0, json!("aye")),
            other(1, json!("Yes, run it")),
            other(2, json!("runs it once")),
            other(3, json!("nay")),
            ask(line, whole, json!([offers[0]]), false),
            ask(line, whole, json!([offers[1], offers[0]]), false),
        ];
        let mut same = vec![true, true];
        same.resize(others.len(), false);
        assert_eq!(
            others
                .iter()
                .map(|other| who(other) == mark)
                .collect::<Vec<_>>(),
            same,
            "whether it is the same ask: made again, and saying a count that is none; \
             then with another whole question, another line, his own words taken, \
             and another value, label, description, second value, one answer fewer \
             and the answers the other way round"
        );
        let parted = |said: &str, choices: Value| who(&ask(said, "", choices, false));
        let two = json!([{"value": "a", "label": "b"}, {"value": "c", "label": "d"}]);
        assert_ne!(
            parted("p", two),
            parted("p\u{1f}a\u{1e}b", json!([{"value": "c", "label": "d"}])),
            "an ask worded with the marks that set fields apart was known as another \
             whose fields fall otherwise"
        );
        assert_ne!(
            parted("ab", json!([{"value": "c", "label": "d"}])),
            parted("a", json!([{"value": "bc", "label": "d"}])),
            "an ask whose line ends as another's first answer begins was known as that \
             other, their letters run together"
        );
    }

    /// Each want record's session and the whole question it serves, "?"
    /// where it serves none as words.
    fn wholes(wants: &[Value]) -> Vec<(&str, &str)> {
        wants
            .iter()
            .map(|one| {
                (
                    one["address"].as_str().unwrap_or(""),
                    one["whole"].as_str().unwrap_or("?"),
                )
            })
            .collect()
    }

    /// The want records of sessions each asking one whole ask beside
    /// the same short line, under its address and its want's kind.
    fn asked_whole(rows: &[(&str, &str, String)]) -> Vec<Value> {
        let sessions: Vec<Value> = rows
            .iter()
            .map(|(address, kind, asked)| {
                let want = json!({"kind": kind, "said": "a secret for gh", "asked": asked,
                    "since": "2026-12-11T05:00:00Z"});
                asking(address, "running", &want)
            })
            .collect();
        served(&sessions)
    }

    /// A secret's ask as the node reads one to release it.
    const PAYLOAD: &str = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;

    /// Holds that each whole ask of `held` is served to no reader: its
    /// record serves no whole question and says one was held back, and
    /// nothing of a secret's item or its command is in any record.
    fn never_served(held: &[(&str, &str, String)]) {
        let wants = asked_whole(held);
        let wanted: Vec<(&str, &str)> = held.iter().map(|(address, _, _)| (*address, "")).collect();
        assert_eq!(
            wholes(&wants),
            wanted,
            "a payload is served as a want's whole question"
        );
        assert_eq!(
            held_back(&wants),
            vec![true; held.len()],
            "a payload held back isn't said so on its record"
        );
        let said = Value::Array(wants).to_string();
        assert!(
            !said.contains("op://") && !said.contains("argv"),
            "a secret's item or its command is somewhere in the want records: {said}"
        );
    }

    /// Sessions' addresses, for asks that nothing else tells apart.
    const BERTHS: [&str; 13] = [
        "SKIFF", "MAST", "BUOY", "KELP", "HULL", "SPAR", "BOOM", "YARD", "STAY", "KNOT", "DECK",
        "BILGE", "CLEAT",
    ];

    /// Holds that each of these whole asks, a question of a session of
    /// its own, is served to no reader (`never_served`).
    fn none_served(asks: &[String]) {
        assert!(
            asks.len() <= BERTHS.len(),
            "more asks than sessions to ask them"
        );
        let held: Vec<(&str, &str, String)> = BERTHS
            .iter()
            .zip(asks)
            .map(|(address, asked)| (*address, "question", asked.clone()))
            .collect();
        never_served(&held);
    }

    /// Whether each want record says an ask was held back.
    fn held_back(wants: &[Value]) -> Vec<bool> {
        wants.iter().map(|one| one["withheld"] == true).collect()
    }

    fn served_at(sessions: &[Value], put_off: &PutOff, now_ms: u128) -> Vec<Value> {
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        records(&sessions, &JoelCan::default(), (put_off, now_ms))
    }

    #[test]
    fn a_want_put_off_rings_for_nothing_for_an_hour_then_needs_joel_again() {
        let approval = json!({"kind": "approval", "said": "Run it",
            "since": "2026-11-16T08:32:01.765Z"});
        let sessions = [
            asking("KQL3KB", "running", &approval),
            asking("SKIFF", "running", &json!({"kind": "question"})),
        ];
        let mut put_off = PutOff::default();
        let _ = put_off.put("KQL3KB approval 2026-11-16T08:32:01.765Z", "", 1_000);
        let said = |now_ms| -> Vec<(Value, Value)> {
            served_at(&sessions, &put_off, now_ms)
                .iter()
                .map(|one| (one["putOff"].clone(), one["rings"].clone()))
                .collect()
        };
        // Served oldest asked first, SKIFF's, saying no time, before it.
        assert_eq!(
            said(1_000),
            [(json!(false), json!(true)), (json!(true), json!(false))],
            "the one put off says so and rings for nothing, and the other is as it was"
        );
        assert_eq!(
            said(1_000 + PUT_OFF_FOR_MS - 1),
            said(1_000),
            "for all of the hour"
        );
        assert_eq!(
            said(1_000 + PUT_OFF_FOR_MS),
            [(json!(false), json!(true)), (json!(false), json!(true))],
            "and once it's over the want needs Joel again"
        );
        let held = |at: usize, now_ms| put_off.holds_for(Session(&sessions[at]), now_ms);
        assert_eq!(
            [
                held(0, 1_000),
                held(1, 1_000),
                held(0, 1_000 + PUT_OFF_FOR_MS)
            ],
            [true, false, false],
            "a session's own want is put off for the hour, as its row reads it"
        );
    }

    /// A want that offers no answers keeps its name through every ask
    /// raised over it (`known`), so by the name alone a new question
    /// raised under the name of one he put off was the one put off:
    /// served as put off, ringing for nothing, its row quiet, and the
    /// shell, which holds it by that name too, said it on no surface
    /// (a council, 2026-12-12). What he put off is kept with the sum of
    /// all it said, and one under its name that sums otherwise needs
    /// him. One kept with no sum, as a file from before this keeps it
    /// and as a want that says nothing is, is held by its name alone,
    /// and so is a want that says nothing under a name kept with one.
    #[test]
    fn a_want_put_off_is_held_by_what_it_said_and_not_by_its_name_alone() {
        let question = |said: &str| {
            json!({"id": "question@2026-12-12T09:00:00.000Z", "kind": "question",
                "said": said, "since": "2026-12-12T09:00:00.000Z"})
        };
        let first = served(&[asking("SKIFF", "running", &question("Which tide?"))]);
        let known = first[0]["known"].as_str().expect("who it is");
        let sum = first[0]["sum"].as_str().expect("its sum");
        let said = |want: &Value, put_off: &PutOff| {
            let session = asking("SKIFF", "running", want);
            let wants = served_at(std::slice::from_ref(&session), put_off, 2_000);
            (
                wants[0]["known"] == known,
                wants[0]["putOff"] == true,
                wants[0]["rings"] == true,
                put_off.holds_for(Session(&session), 2_000),
            )
        };
        let mut put_off = PutOff::default();
        let _ = put_off.put(known, sum, 1_000);
        assert_eq!(
            ["Which tide?", "Which boat?", ""].map(|words| said(&question(words), &put_off)),
            [
                (true, true, false, true),
                (true, false, true, false),
                (true, true, false, true)
            ],
            "whether each is under the name he put off, says it is put off, rings, and is \
             put off as its row reads it: the question he put off, another under its name, \
             and one there that says nothing"
        );
        let mut unsummed = PutOff::default();
        let _ = unsummed.put(known, "", 1_000);
        assert_eq!(
            said(&question("Which boat?"), &unsummed),
            (true, true, false, true),
            "one put off with no sum holds whatever stands under its name, as it did"
        );
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-summed-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        let _ = put_off.put("BUOY approval-1", "", 1_000);
        put_off.write(&path).expect("kept");
        let until = u64::try_from(1_000 + PUT_OFF_FOR_MS).unwrap_or(0);
        assert_eq!(
            fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok()),
            Some(json!({known: {"until": until, "sum": sum}, "BUOY approval-1": until})),
            "what the file says of one put off with a sum and of one with none, which a \
             daemon from before sums reads as it always did"
        );
        let read = PutOff::read(&path, 1_000);
        assert_eq!(
            (
                &read,
                said(&question("Which boat?"), &read),
                read.holds("BUOY approval-1", sum, 2_000)
            ),
            (&put_off, (true, false, true, false), true),
            "what is put off is read back as it was written, each with the sum kept of it"
        );
        let until = u64::try_from(PUT_OFF_FOR_MS).unwrap_or(0);
        let older = json!({"A q": until, "B q": {"until": until, "sum": "ghijklmnopqrstuv"},
            "C q": {"sum": sum}, "D q": {"until": until, "sum": sum}, "E q": [until],
            "F q": {"until": until}, "G q": {"until": until, "sum": 7},
            "H q": {"until": until, "sum": ""}});
        fs::write(&path, older.to_string()).expect("written");
        let read = PutOff::read(&path, 0);
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        let other = "00000000000000b2";
        assert_eq!(
            ["A q", "B q", "C q", "D q", "E q", "F q", "G q", "H q"]
                .map(|name| [other, sum, ""].map(|said| read.holds(name, said, 1))),
            [
                [true; 3],
                [false; 3],
                [false; 3],
                [false, true, true],
                [false; 3],
                [false; 3],
                [false; 3],
                [false; 3]
            ],
            "whether each read from a file holds an ask that sums otherwise, one that sums \
             as the fourth was kept, and one that says no sum: one kept as a time alone, \
             as before sums were, by its name; one whose sum is sixteen letters that \
             are no hex, held for nothing, since by its name it would hide every ask \
             there; one that says no time; one kept with a sum; one that is a list; one \
             kept as a time in braces with no sum, one whose sum is a number and one \
             whose sum is empty, each as the one of letters"
        );
        let mut odd = PutOff::default();
        let _ = odd.put(known, "its words", 1_000);
        assert_eq!(
            odd, unsummed,
            "one put off with a sum that is no sum is kept with none, so it is held by \
             its name before the daemon starts again and after"
        );
    }

    /// A want put off with a sum that is no sum is held by its name
    /// alone, which holds every ask under it: the reading the reader
    /// refuses for the same sum, taken here in silence. Nothing the
    /// daemon sums is shaped so, and the day one is, each Not Now
    /// would quiet a name with nothing in the journal (a council,
    /// 2026-12-12). The press leaves a line, its name cut and escaped
    /// as one left out is.
    #[test]
    fn a_want_put_off_by_its_name_for_want_of_a_sum_is_said() {
        let (known, sum) = ("SKIFF question-1", "00000000000000a1");
        let said = ["its words", sum, ""].map(|sum| PutOff::default().put(known, sum, 1_000));
        let long = PutOff::default().put(&"L".repeat(1_000), "its words", 1_000);
        let line = |name: &str| {
            Some(format!(
                "agents: put off {name} by its name alone, the sum said of it being no sum \
                 as this daemon writes one, so every ask under that name is held for the hour"
            ))
        };
        assert_eq!(
            (said, long),
            (
                [line("\"SKIFF question-1\""), None, None],
                line(&format!(
                    "{:?} (the first 96 of 1000 characters)",
                    "L".repeat(96)
                ))
            ),
            "what the journal is told of a want put off with a sum that is no sum, one \
             with a sum and one with none said, and of one under a name of a thousand \
             letters with a sum that is no sum"
        );
    }

    /// A name is cut past the longest the daemon makes itself, between
    /// characters, and counted in characters. Cut at forty-eight, an
    /// ask that offers answers lost the mark that tells one raising
    /// from the next, its name being forty-nine and more, so two left
    /// out read as the same name twice; and every long name a case
    /// read was of one-byte letters, so a cut or a count made by bytes
    /// passed them all, the first of which stops the daemon at each
    /// start on a name of longer letters (a council, 2026-12-12). The
    /// cut is made before the escape, so no escape is cut in two, and
    /// it says how many characters it took of how many, since escaped
    /// a cut name can show as many letters as the whole had. The
    /// longest is made by `known` itself from the bounds the daemon
    /// holds, the address's and the count's: typed out here, a mark
    /// grown past the cut moved no case, nor did an address (later
    /// councils, that day). The kind is typed, being the harness's
    /// word, of which the daemon holds no list: an approval, as long
    /// as a question and the longest that is put off, a secret's ask
    /// never being. The same ask from a session that counts no raising
    /// is read beside it, its mark a sum, shorter by two.
    #[test]
    fn a_name_is_cut_between_characters_past_the_longest_the_daemon_makes() {
        let address = "A".repeat(crate::address::ADDRESS_MOST);
        let id = "approval@2026-12-12T01:26:11.000Z";
        let asked = |ask: Value| {
            known(
                &address,
                &json!({"id": id, "kind": "approval", "said": "Allow it?",
                    "since": "2026-12-12T01:26:11.000Z", "ask": ask}),
            )
        };
        let longest = asked(json!({"choices": [{"value": "yes"}], "raised": RAISED_MOST}));
        let uncounted = asked(json!({"choices": [{"value": "yes"}]}));
        let whole = "é".repeat(96);
        let past = format!("\n{whole}");
        assert_eq!(
            (
                [longest.chars().count(), uncounted.chars().count()],
                uncounted.starts_with(&format!("{address} {id} asks:")),
                [named(&longest), named(&whole), named(&past)]
            ),
            (
                [70, 68],
                true,
                [
                    format!("\"{address} {id} raised:{RAISED_MOST}\""),
                    format!("\"{whole}\""),
                    format!("\"\\n{}\" (the first 96 of 97 characters)", "é".repeat(95))
                ]
            ),
            "how long the longest name the daemon puts off of a session's usual id is, \
             an address of the most letters with an approval's id and the greatest \
             count's mark, and the same ask's with no count, whether that one bears a \
             sum's mark, and how a line says the longest, one of ninety-six two-byte \
             letters, and one of ninety-seven characters, its first a line's end"
        );
    }

    /// The line a reading says of the `many` entries it left out of
    /// `file`, `names` being those it names and what it says after.
    fn left_said(file: &Path, many: &str, names: &str) -> Vec<String> {
        vec![format!(
            "agents: left out {many} of the entries in the wants put off, {}, each with no \
             time or no sum as this daemon writes one, so each asks again as though never \
             put off: {names}",
            file.display()
        )]
    }

    /// An entry left out whose hour is over by its own time is not
    /// named, since read whole it would ask again all the same, and is
    /// counted after the names as left out too, so the line accounts
    /// for every entry the reading left out: said as "beside 2", the
    /// two read as kept (councils, 2026-12-12). An entry kept whole
    /// whose hour is over is the file's ordinary state an hour after
    /// his last press, and is not counted; those over alone make no
    /// line. No reading held a kept one that was over, more than three
    /// named with some over, or over ones alone, so a count keyed on
    /// the hour alone, a tail that dropped its count and a line of
    /// nothing named each passed. The readings' counts differ from one
    /// another and from one: with one unnamed and two over in each, a
    /// count of the unnamed that was one whenever any were passed too
    /// (a later council, that day).
    #[test]
    fn what_a_reading_left_out_whose_hour_was_over_is_counted_after_the_names() {
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-over-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        fs::create_dir_all(path.parent().expect("its folder")).expect("made");
        let reads = [
            json!({"A q": {"until": 4, "sum": "its words"}, "B q": {"until": 5},
                "C q": {"until": 6, "sum": "its words"},
                "D q": {"until": 4, "sum": "00000000000000a1"}}),
            json!({"A q": "soon", "B q": "soon", "C q": "soon", "D q": "soon",
                "E q": "soon", "F q": {"until": 5}}),
            json!({"A q": {"until": 4}, "B q": {"until": 5, "sum": "its words"}}),
        ]
        .map(|text| {
            fs::write(&path, text.to_string()).expect("written");
            let (read, said) = PutOff::read_noting(&path, 5);
            (read.0.len(), said)
        });
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        let over = |spent: u8| format!("and left out {spent} more whose hour was already over");
        assert_eq!(
            reads,
            [
                (1, left_said(&path, "1", &format!("\"C q\", {}", over(2)))),
                (
                    0,
                    left_said(
                        &path,
                        "5",
                        &format!("\"A q\", \"B q\", \"C q\" and 2 others, {}", over(1))
                    )
                ),
                (0, Vec::new())
            ],
            "how many each reading kept and what it said, read at five: a file with one \
             left out whose hour is long over, one whose hour ends as it is read, one \
             whose is not, which alone is named, and one kept whole whose hour is over, \
             which is not counted; one with five left out that say no time and one whose \
             hour is over; and one whose two are both over, which says nothing"
        );
    }

    /// A reading that left an entry out, or could not read the file,
    /// said nothing: a want he put off twenty minutes before stood in
    /// For You and rang again after a switch, and the journal told
    /// nobody why (a council, 2026-12-12). It is said in one line
    /// however many were left out, the file being one anyone may
    /// write, each name as Rust escapes it and cut where it is long: a
    /// name said whole was a line as long as its writer chose, at every
    /// start. A file of no bytes is what a rename that reaches the
    /// disk before its data leaves where power is lost, `write` asking
    /// neither to be made safe first (read, not tried).
    #[test]
    fn what_a_reading_leaves_out_is_said_in_one_line() {
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-said-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        fs::create_dir_all(path.parent().expect("its folder")).expect("made");
        let until = u64::try_from(PUT_OFF_FOR_MS).unwrap_or(0);
        let long: Value = [("L".repeat(1_000), json!("soon"))].into_iter().collect();
        let reads = [
            json!({"A q": until, "B\nq": {"until": until}, "C\"\r\u{1b}q": [until],
                "D q": "soon", "E q": {"sum": "00000000000000a1"}}),
            json!({"A q": until, "B q": "soon"}),
            json!({"A q": until}),
            long,
            json!([until]),
        ]
        .map(|text| {
            fs::write(&path, text.to_string()).expect("written");
            let (read, said) = PutOff::read_noting(&path, 0);
            (read.0.len(), said)
        });
        let mut unread = Vec::from(["{", ""].map(|text| {
            fs::write(&path, text).expect("written");
            PutOff::read_noting(&path, 0)
        }));
        fs::remove_file(&path).expect("taken away");
        fs::create_dir_all(&path).expect("a folder in the file's place");
        unread.push(PutOff::read_noting(&path, 0));
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        let gone = PutOff::read_noting(&path, 0);
        let file = path.display();
        let left = |many: &str, names: &str| left_said(&path, many, names);
        let cant = format!("agents: can't read the wants put off, {file}, so none is held: ");
        let cut = format!("{:?} (the first 96 of 1000 characters)", "L".repeat(96));
        assert_eq!(
            (&reads[..], gone),
            (
                &[
                    (
                        1,
                        left("4", "\"B\\nq\", \"C\\\"\\r\\u{1b}q\", \"D q\" and 1 other")
                    ),
                    (1, left("1", "\"B q\"")),
                    (1, Vec::new()),
                    (0, left("1", &cut)),
                    (0, vec![format!("{cant}it holds no table of names")])
                ][..],
                (PutOff::default(), Vec::new())
            ),
            "how many each reading kept and what it said: a file with four entries that \
             are no entry, said in one line with the first three by name, a quote, a \
             line's end and an escape in them escaped; one with one; one that is whole; \
             one whose name is a thousand letters, cut; and one that is a list; and \
             what no file reads as"
        );
        let said: Vec<bool> = unread
            .iter()
            .map(|(read, said)| {
                *read == PutOff::default()
                    && said.len() == 1
                    && said[0]
                        .strip_prefix(cant.as_str())
                        .is_some_and(|why| !why.is_empty())
            })
            .collect();
        assert_eq!(
            said,
            [true, true, true],
            "whether each keeps none and says so in one line with why: a file that is no \
             JSON, one of no bytes, as power lost after the rename may leave, and a \
             folder where the file should be, which can't be opened: {unread:?}"
        );
    }

    /// A making asks of every session that needs him whether its want
    /// is put off, for its row and for how it counts, and the sum of
    /// an ask reads all of it, a look's carried text too: summed before
    /// its name was looked up, each of those summed every ask for an
    /// answer thrown away, with nothing put off (a council,
    /// 2026-12-12). There the sum is made only for a name kept with a
    /// sum inside its hour. The record's own sum is still made once a
    /// making for each want, since the record serves it.
    #[test]
    fn an_ask_is_summed_only_under_a_name_kept_with_a_sum() {
        let sum = "00000000000000a1";
        let mut put_off = PutOff::default();
        let _ = put_off.put("SKIFF question-1", sum, 1_000);
        let _ = put_off.put("BUOY approval-1", "", 1_000);
        let summed = std::cell::Cell::new(0);
        let held = |known: &str, now_ms: u128| {
            let before = summed.get();
            let holds = put_off.holds_by(
                known,
                || {
                    summed.set(summed.get() + 1);
                    sum.to_owned()
                },
                now_ms,
            );
            (holds, summed.get() - before)
        };
        assert_eq!(
            [
                held("KELP approval-2", 2_000),
                held("BUOY approval-1", 2_000),
                held("SKIFF question-1", 1_000 + PUT_OFF_FOR_MS),
                held("SKIFF question-1", 2_000)
            ],
            [(false, 0), (true, 0), (false, 0), (true, 1)],
            "whether each is held and how many times its ask was summed to say so: a \
             name not put off, one put off with no sum, one whose hour is over, and one \
             kept with a sum inside its hour"
        );
        // The fault was in what the row asks, `holds_for`, which the
        // case above never went through: summing first there again
        // passed every case (a council, 2026-12-12).
        let question = json!({"id": "question@2026-12-12T09:00:00.000Z", "kind": "question",
            "said": "Which tide?", "since": "2026-12-12T09:00:00.000Z"});
        let session = asking("SKIFF", "running", &question);
        let first = served(std::slice::from_ref(&session));
        let known = first[0]["known"].as_str().expect("who it is");
        let sum = first[0]["sum"].as_str().expect("its sum");
        let asked = |put_off: &PutOff| {
            let summed = std::cell::Cell::new(0);
            let holds = put_off.holds_for_by(
                Session(&session),
                |wants| {
                    summed.set(summed.get() + 1);
                    summed::summed(wants)
                },
                2_000,
            );
            (holds, summed.get())
        };
        let mut other = PutOff::default();
        let _ = other.put("BUOY approval-1", sum, 1_000);
        let mut kept = PutOff::default();
        let _ = kept.put(known, sum, 1_000);
        assert_eq!(
            [&PutOff::default(), &other, &kept].map(asked),
            [(false, 0), (false, 0), (true, 1)],
            "whether a session's want is held as its row asks, and how many times it was \
             summed to say so: with nothing put off, with another name put off, and with \
             its own kept with a sum"
        );
    }

    /// The harness keeps what a session asks through a start and says
    /// it again under the same want, counted from the new start's
    /// clock. Held by its name alone, an ask he had put off came back
    /// at each start as another, needing him and ringing inside its
    /// hour (K205V7's read at home, 2026-12-16: one approval raised
    /// three times in 79 minutes as its cloud machine took a new
    /// harness). It is held where its want and its sum are those of
    /// one he put off and its count is past that one's by what only
    /// another start puts between two, for what is left of that hour.
    #[test]
    fn an_ask_put_off_is_held_when_a_later_start_says_it_again() {
        let (sum, other) = ("717057cbada7d7c5", "00000000000000b2");
        let want = "NW0KRT approval@2026-12-16T10:30:48.000Z";
        let at = |raised: u64| format!("{want} raised:{raised}");
        let first = 1_797_425_627_088;
        let buoys = "BUOY approval@2026-12-16T10:30:48.000Z raised:1797429089435";
        let mut put_off = PutOff::default();
        let _ = put_off.put(&at(first), sum, 1_000);
        let _ = put_off.put("NW0KRT question-1", sum, 1_000);
        let held = |known: &str, said: &str, now_ms: u128| put_off.holds(known, said, now_ms);
        assert_eq!(
            [
                held(&at(first + 3_462_347), sum, 2_000),
                held(&at(first + START_APART), sum, 2_000),
                held(&at(first + START_APART - 1), sum, 2_000),
                held(&at(first + 3_462_347), other, 2_000),
                held(&at(first + 3_462_347), "", 2_000),
                held(&at(first - START_APART), sum, 2_000),
                held(&at(first + 3_462_347), sum, 1_000 + PUT_OFF_FOR_MS),
                held(buoys, sum, 2_000),
                held("NW0KRT question-2", sum, 2_000),
            ],
            [true, true, false, false, false, false, false, false, false],
            "whether an ask is held with one of its want put off under a sum: said again \
             by a later start, and at the least count a start puts between two; raised \
             again by the same start; a later start's under another sum, and under none; \
             one counted before it; a later start's once the hour is over; another \
             session's of the same count; and a want known by no count"
        );
        let mut unsummed = PutOff::default();
        let _ = unsummed.put(&at(first), "", 1_000);
        assert_eq!(
            [
                (first, sum),
                (first + 3_462_347, sum),
                (first + 3_462_347, "")
            ]
            .map(|(raised, said)| unsummed.holds(&at(raised), said, 2_000)),
            [true, false, false],
            "whether an ask put off with no sum holds its own name, and a later start's \
             ask under its want, summed and not, which nothing tells from a new one"
        );
    }

    #[test]
    fn what_is_put_off_is_kept_waited_for_and_let_go_once_over() {
        let mut put_off = PutOff::default();
        let _ = put_off.put("SKIFF question-1", "", 0);
        let _ = put_off.put("BUOY approval-1", "", 600_000);
        assert_eq!(
            put_off.wait(PUT_OFF_FOR_MS - 10_000),
            Some(Duration::from_secs(10)),
            "the soonest still put off is waited for"
        );
        assert_eq!(
            put_off.wait(600_000),
            Some(Duration::from_mins(1)),
            "a minute at most, lest a sleep carry the wait past its hour"
        );
        assert_eq!(
            put_off.wait(PUT_OFF_FOR_MS + 600_000),
            None,
            "and none once all are over"
        );
        let _ = put_off.put("KELP approval-2", "", PUT_OFF_FOR_MS);
        assert!(
            !put_off.0.contains_key("SKIFF question-1"),
            "one whose hour is over is let go as another is put off"
        );
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        put_off.write(&path).expect("kept");
        assert_eq!(
            PutOff::read(&path, PUT_OFF_FOR_MS),
            put_off,
            "read back as it was written"
        );
        let stepped_back = PutOff::read(&path, 0);
        assert!(
            stepped_back.holds("KELP approval-2", "", PUT_OFF_FOR_MS - 1)
                && !stepped_back.holds("KELP approval-2", "", PUT_OFF_FOR_MS),
            "read with the clock stepped back, held only an hour from then"
        );
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        assert_eq!(
            PutOff::read(&path, 0),
            PutOff::default(),
            "and none when there's no file"
        );
    }

    /// An ask he saved for later is held with no hour: nothing brings
    /// it back to what needs him but his own word or what it asks
    /// becoming something new, so its entry in the file says `later`
    /// and no time. Read as any entry was, it was left out for saying
    /// no time, and kept with a time it needed him again an hour on,
    /// woke the daemon each minute until then, and was let go as the
    /// next ask was put off.
    #[test]
    fn an_ask_saved_for_later_is_held_past_any_hour_and_wakes_nothing() {
        let question = |said: &str| {
            json!({"id": "question@2026-12-18T09:00:00.000Z", "kind": "question",
                "said": said, "since": "2026-12-18T09:00:00.000Z"})
        };
        let first = served(&[asking("SKIFF", "running", &question("Which tide?"))]);
        let known = first[0]["known"].as_str().expect("who it is");
        let sum = first[0]["sum"].as_str().expect("its sum");
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-later-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        fs::create_dir_all(path.parent().expect("its folder")).expect("a folder");
        let saved = json!({known: {"later": true, "sum": sum},
            "KELP question-1": {"later": true}});
        fs::write(&path, saved.to_string()).expect("written");
        let read = PutOff::read(&path, 1_000);
        let day = 24 * PUT_OFF_FOR_MS;
        let said = |words: &str, put_off: &PutOff, now_ms: u128| {
            let session = asking("SKIFF", "running", &question(words));
            let wants = served_at(std::slice::from_ref(&session), put_off, now_ms);
            (
                wants[0]["putOff"].clone(),
                wants[0]["later"].clone(),
                wants[0]["rings"].clone(),
                put_off.holds_for(Session(&session), now_ms),
            )
        };
        assert_eq!(
            [
                said("Which tide?", &read, 2_000),
                said("Which tide?", &read, 1_000 + day),
                said("Which boat?", &read, 1_000 + day),
            ],
            [
                (json!(true), json!(true), json!(false), true),
                (json!(true), json!(true), json!(false), true),
                (json!(false), Value::Null, json!(true), false),
            ],
            "whether an ask read from the file as saved for later says it is put off, says \
             it is saved, rings, and is put off as its row reads it: at once, a day on, \
             and once it asks something else under its name"
        );
        assert_eq!(
            (
                read.wait(1_000),
                read.ended_between(0, 1_000 + day),
                read.holds("KELP question-1", sum, 1_000 + day)
            ),
            (None, false, true),
            "one saved for later is waited for by nothing and ends no hour, and one saved \
             with no sum is held by its name"
        );
        let mut on = read.clone();
        let _ = on.put("BUOY approval-1", "", 1_000 + day);
        on.write(&path).expect("kept");
        let until = u64::try_from(1_000 + day + PUT_OFF_FOR_MS).unwrap_or(0);
        let written = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let again = PutOff::read(&path, 1_000 + day);
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        assert_eq!(
            (written, again == on),
            (
                Some(json!({known: {"later": true, "sum": sum},
                    "KELP question-1": {"later": true}, "BUOY approval-1": until})),
                true
            ),
            "what the file says once another ask is put off a day on, each saved one \
             still there with no time, and whether it is read back as it was written"
        );
    }

    /// The bell rang 15.7 s after an ask began (Joel's desktop,
    /// 2026-12-12) and no line said where the seconds went: the
    /// harness's wait before a panel is a want, the room's link, the
    /// node, or here. Only the shell said a time, as it rang. So each
    /// thing a session asks says once, as this daemon first holds it,
    /// whose it is, its kind and how long after it began it came, and
    /// that line beside the shell's parts each later ring by itself.
    ///
    /// One that left and came back, and each standing as the daemon
    /// started, was said in the same words as one come late, a line
    /// of minutes or hours that matched no ring (a council,
    /// 2026-12-12). So one is said once while it stands and for an
    /// hour after it last did, and one begun before this daemon says
    /// so. The shell's bell keeps what it rang for longer: while the
    /// ask stands, and then among the newest names of asks gone.
    #[test]
    fn a_want_says_how_long_after_it_began_it_reached_here() {
        let question = json!({"kind": "question", "id": "question@2026-12-12T01:06:00.000Z",
            "said": "Which one?", "since": "2026-12-12T01:06:00.000Z"});
        let look = json!({"kind": "approval", "id": "approval@2026-12-12T01:26:11.000Z",
            "said": "Look: the chart", "since": "2026-12-12T01:26:11.000Z"});
        let began = clock::ms_of(&question["since"]).expect("a time");
        let alone = served(&[asking("SKIFF", "running", &question)]);
        let both = served(&[asking_all(
            "SKIFF",
            &question,
            &[standing(&question, true), standing(&look, true)],
        )]);
        let none: Vec<Value> = Vec::new();
        let held = Wants::default();
        assert_eq!(
            [
                held.hold(none.iter(), began - 5_000),
                held.hold(alone.iter(), began + 9_512),
                held.hold(alone.iter(), began + 20_000),
                held.hold(both.iter(), began + 1_211_040),
                held.hold(none.iter(), began + 1_300_000),
                held.hold(alone.iter(), began + 1_400_000),
                held.hold(alone.iter(), began + 40_000_000),
                held.hold(both.iter(), began + 40_000_001),
            ],
            [
                vec![],
                vec!["agents: a want of SKIFF (question) reached here 9512 ms after it began"],
                vec![],
                vec!["agents: a want of SKIFF (approval) reached here 40 ms after it began"],
                vec![],
                vec![],
                vec![],
                vec!["agents: a want of SKIFF (approval) reached here 38789001 ms after it began"],
            ],
            "what the journal is told as a daemon holds nothing, then a question, held \
             still, joined by a look, gone with it, back inside the hour, standing through \
             eleven hours this machine slept, and joined by the look again"
        );
        let back_after = |gap: i64| {
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            let _ = held.hold(alone.iter(), began + 10);
            let _ = held.hold(none.iter(), began + 20);
            held.hold(alone.iter(), began + 20 + gap)
        };
        assert_eq!(
            [back_after(3_599_999), back_after(3_600_000)],
            [
                vec![],
                vec!["agents: a want of SKIFF (question) reached here 3600020 ms after it began"],
            ],
            "what is told of a want back a millisecond short of an hour after it was found \
             gone, and at the hour"
        );
    }

    /// What the line says where a want's time can't be said as a plain
    /// wait: begun on a clock ahead of this one's, begun before this
    /// daemon did, or saying none; and of a thing of no kind, and of a
    /// record that is no want's.
    #[test]
    fn a_want_reaching_here_says_what_its_time_is_read_against() {
        let question = json!({"kind": "question", "id": "question-1", "said": "Which one?",
            "since": "2026-12-12T01:06:00.000Z"});
        let began = clock::ms_of(&question["since"]).expect("a time");
        let alone = served(&[asking("SKIFF", "running", &question)]);
        let none: Vec<Value> = Vec::new();
        let later = |records: &[Value], now_ms: i64| {
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            held.hold(records.iter(), now_ms)
        };
        let timeless = served(&[asking(
            "KELP",
            "running",
            &json!({"kind": "approval", "id": "approval-1"}),
        )]);
        assert_eq!(
            [
                later(&alone, began - 300),
                later(&alone, began),
                later(&timeless, began),
            ],
            [
                vec![
                    "agents: a want of SKIFF (question) reached here 300 ms before the time it \
                     says it began"
                ],
                vec!["agents: a want of SKIFF (question) reached here 0 ms after it began"],
                vec!["agents: a want of KELP (approval) reached here, saying no time it began"],
            ],
            "what is told of a want whose machine's clock runs ahead of this one's, of one \
             held the millisecond it began, and of one that says no time"
        );
        assert_eq!(
            [
                Wants::default().hold(alone.iter(), began + 9_512),
                Wants::default().hold(alone.iter(), began),
                Wants::default().hold(timeless.iter(), began),
            ],
            [
                vec![
                    "agents: a want of SKIFF (question) reached here 9512 ms after it began, \
                     having begun before this daemon did"
                ],
                vec!["agents: a want of SKIFF (question) reached here 0 ms after it began"],
                vec!["agents: a want of KELP (approval) reached here, saying no time it began"],
            ],
            "what a daemon's first making tells of a want begun before it, of one begun \
             that millisecond, and of one that says no time"
        );
        let kindless = json!({"id": "odd-1", "said": "And this?",
            "since": "2026-12-12T01:06:00.000Z"});
        let odd = served(&[asking_all(
            "REEF",
            &question,
            &[standing(&question, true), standing(&kindless, true)],
        )]);
        let row = json!({"kind": "session", "address": "BUOY", "known": "BUOY row",
            "wants": "question", "since": "2026-12-12T01:06:00.000Z"});
        assert_eq!(
            [
                later(&odd, began + 5),
                later(std::slice::from_ref(&row), began + 5),
            ],
            [
                vec![
                    "agents: a want of REEF (question) reached here 5 ms after it began",
                    "agents: a want of REEF (a want) reached here 5 ms after it began",
                ],
                vec![],
            ],
            "what is told of a session's first and a thing beside it that says no kind, \
             and of a record that is no want's"
        );
    }

    /// A look that asks nothing back reaches a launcher as an approval
    /// offering the one answer that it was seen, and its line said it
    /// by that kind: "a want of R (approval)" read as an ask for his
    /// yes that rang no bell, and was raised as a ring gone missing (a
    /// finding, 2026-12-16, taken back once the session's own log showed
    /// a look). A look is said as a look; one with a choice of its own,
    /// or taking his words, asks him and is a want still, put off or
    /// not, as is one whose record counts a choice of no value beside
    /// seen, which rings though what is served of it reads as a look.
    #[test]
    fn a_look_reaching_here_is_said_as_a_look() {
        let since = "2026-12-12T01:26:11.000Z";
        let began = clock::ms_of(&json!(since)).expect("a time");
        let none: Vec<Value> = Vec::new();
        let told_of = |kind: &str, ask: Value, off: bool| {
            let look = json!({"kind": kind, "id": format!("{kind}@{since}"),
                "said": "Look: the chart", "since": since, "ask": ask});
            let mut put_off = PutOff::default();
            if off {
                let _ = put_off.put(&known("SKIFF", &look), "", 1_000);
            }
            let made = served_at(&[asking("SKIFF", "running", &look)], &put_off, 2_000);
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            held.hold(made.iter(), began + 40)
        };
        let told = |ask: Value, off: bool| told_of("approval", ask, off);
        let seen = json!({"value": "seen", "label": "Seen"});
        let no = json!({"value": "no", "label": "No"});
        let look = vec!["agents: a look of SKIFF reached here 40 ms after it began"];
        let want = vec!["agents: a want of SKIFF (approval) reached here 40 ms after it began"];
        assert_eq!(
            [
                told(json!({"choices": [seen]}), false),
                told(json!({"choices": [seen]}), true),
                told(json!({"choices": [seen, no]}), false),
                told(json!({"choices": [seen, no]}), true),
                told(json!({"choices": [seen], "allowOther": true}), false),
                told(json!({"choices": [seen], "allowOther": true}), true),
                told(json!({"choices": [seen, {"value": ""}]}), false),
            ],
            [&look, &look, &want, &want, &want, &want, &want].map(Clone::clone),
            "what the journal is told of a look that asks nothing back, and of one \
             offering a choice beside seen, of one taking his words, each as it stands \
             and put off, and of one whose record counts a choice of no value"
        );
        assert_eq!(
            told_of("question", json!({"choices": [seen]}), true),
            ["agents: a want of SKIFF (question) reached here 40 ms after it began"],
            "what the journal is told of a question put off that offers seen alone, which \
             is no look, since a look is raised as an approval"
        );
        let shown = json!({"kind": "approval", "id": format!("approval@{since}"),
            "said": "Look: the chart", "since": since, "ask": {"choices": [seen]}});
        let made = served(&[asking("SKIFF", "running", &shown)]);
        assert_eq!(
            Wants::default().hold(made.iter(), began + 9_512),
            [
                "agents: a look of SKIFF reached here 9512 ms after it began, \
                 having begun before this daemon did"
            ],
            "what a daemon's first making tells of a look begun before it, whose line \
             ends as a want's does"
        );
    }

    /// A want's kind is its session's own word, and it went into the
    /// journal as written: any length, line breaks and all, so a
    /// presence could write lines of its own there, and one renaming
    /// its want at every making got a line each time, with no end (a
    /// council, 2026-12-12). A kind is said only where it is a short
    /// plain word, a session of no address is said as one, and a
    /// session is given so many lines an hour, then told of once more.
    #[test]
    fn a_want_reaching_here_is_said_in_the_daemons_own_words_and_so_often() {
        let since = "2026-12-12T01:06:00.000Z";
        let began = clock::ms_of(&json!(since)).expect("a time");
        let want = |kind: Value, id: String| -> Value {
            json!({"kind": kind, "id": id, "said": "And this?", "since": since})
        };
        let question = want(json!("question"), "question-1".to_owned());
        let kinds = [
            json!("question\n<3>agents: forged"),
            json!("x".repeat(25)),
            json!("Question"),
            json!("a b"),
            json!(7),
            json!("x".repeat(24)),
            json!("needs-word"),
        ];
        let listed: Vec<Value> = std::iter::once(standing(&question, true))
            .chain(
                kinds
                    .iter()
                    .enumerate()
                    .map(|(at, kind)| standing(&want(kind.clone(), format!("odd-{at}")), true)),
            )
            .collect();
        let odd = served(&[
            asking_all("REEF", &question, &listed),
            asking("", "running", &question),
        ]);
        let none: Vec<Value> = Vec::new();
        let held = Wants::default();
        let _ = held.hold(none.iter(), began - 5_000);
        let line = |whose: &str, kind: &str| {
            format!("agents: a want of {whose} ({kind}) reached here 5 ms after it began")
        };
        assert_eq!(
            [
                held.hold(odd.iter(), began + 5),
                held.hold(odd.iter(), began + 900),
            ],
            [
                vec![
                    line("REEF", "question"),
                    line("REEF", "a want"),
                    line("REEF", "a want"),
                    line("REEF", "a want"),
                    line("REEF", "a want"),
                    line("REEF", "a want"),
                    line("REEF", &"x".repeat(24)),
                    line("REEF", "needs-word"),
                    line("a session of no address", "question"),
                ],
                vec![],
            ],
            "what is told of a session's first and of seven beside it, five of a kind no \
             plain word of twenty-four letters, and of a session of no address; then of \
             them all held again"
        );
        let renamed = |at: i64| {
            let again = want(json!("question"), format!("again-{at}"));
            served(&[asking("KELP", "running", &again)])
        };
        let no_more = "agents: says no more this hour of wants of KELP reaching here, 32 said";
        let said: Vec<Vec<String>> = (0..40)
            .map(|at| held.hold(renamed(at).iter(), began + 1_000 + at))
            .collect();
        assert_eq!(
            (
                said.iter().map(Vec::len).collect::<Vec<_>>(),
                said[31..=32].concat(),
            ),
            (
                [vec![1; 33], vec![0; 7]].concat(),
                vec![
                    "agents: a want of KELP (question) reached here 1031 ms after it began"
                        .to_owned(),
                    no_more.to_owned(),
                ],
            ),
            "how many lines a session renaming its want at each of forty makings is given, \
             its thirty-second and the one after it"
        );
        let skiff = served(&[asking("SKIFF", "running", &question)]);
        assert_eq!(
            [
                held.hold(skiff.iter(), began + 2_000),
                held.hold(renamed(40).iter(), began + 1_000 + 3_599_999),
                held.hold(renamed(41).iter(), began + 1_000 + 3_600_000),
            ],
            [
                vec!["agents: a want of SKIFF (question) reached here 2000 ms after it began"],
                vec![],
                vec!["agents: a want of KELP (question) reached here 3601000 ms after it began"],
            ],
            "what is told of another session's want meanwhile, of the renaming one's a \
             millisecond short of an hour after its first line, and at the hour"
        );
    }

    /// The hour's lines were counted by a session's address alone, a
    /// word its presence picks, so one spelling its address anew at
    /// each making was given a line each time with no end, and what is
    /// kept of lines grew with it (a council, 2026-12-12). So every
    /// session's lines together are held to so many an hour and told
    /// of once more, and what is kept is bounded whatever is spelt.
    #[test]
    fn every_sessions_lines_together_are_held_to_so_many_an_hour() {
        let since = "2026-12-12T01:06:00.000Z";
        let began = clock::ms_of(&json!(since)).expect("a time");
        let question = json!({"kind": "question", "id": "question-1", "said": "And this?",
            "since": since});
        let respelt = |at: i64| served(&[asking(&format!("KELP{at}"), "running", &question)]);
        let none: Vec<Value> = Vec::new();
        let held = Wants::default();
        let _ = held.hold(none.iter(), began - 5_000);
        let said: Vec<Vec<String>> = (0..5_000)
            .map(|at| held.hold(respelt(at).iter(), began + at))
            .collect();
        assert_eq!(
            (
                said.iter().map(Vec::len).sum::<usize>(),
                said[511..=512].concat(),
            ),
            (
                513,
                vec![
                    "agents: a want of KELP511 (question) reached here 511 ms after it began"
                        .to_owned(),
                    "agents: says no more this hour of wants reaching here, 512 said".to_owned(),
                ],
            ),
            "how many lines a session spelling its address anew at each of five thousand \
             makings is given, its five hundred and twelfth and the one after it"
        );
        let kept = {
            let kept = held.0.lock().unwrap_or_else(PoisonError::into_inner);
            (kept.said.lines.len(), kept.said.stood.len())
        };
        assert_eq!(
            kept,
            (513, 4_096),
            "how many sessions' counts and how many things come are kept after them"
        );
        assert_eq!(
            [
                held.hold(respelt(5_000).iter(), began + 3_599_999),
                held.hold(respelt(5_001).iter(), began + 3_600_000),
            ]
            .map(|lines| lines.len()),
            [0, 1],
            "how many lines one more spelling is given a millisecond short of an hour \
             after the first line, and at the hour"
        );
    }

    /// A want that reached here while its session's lines were held
    /// back was kept nowhere, so the hour's turn said it as one come
    /// that late, a line of an hour that matched no ring (a council,
    /// 2026-12-12). It is kept as come, unsaid. And a session held
    /// back costs the one beside it in a making nothing, nor does one
    /// of no address go unnamed in the line that says no more.
    #[test]
    fn a_want_come_while_lines_are_held_back_is_never_said_as_late() {
        let since = "2026-12-12T01:06:00.000Z";
        let began = clock::ms_of(&json!(since)).expect("a time");
        let of = |address: &str, id: &str| {
            let want = json!({"kind": "question", "id": id, "said": "And this?", "since": since});
            asking(address, "running", &want)
        };
        let none: Vec<Value> = Vec::new();
        let renaming = |address: &str, times: i64| {
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            let told: Vec<String> = (0..times)
                .flat_map(|at| {
                    let again = served(&[of(address, &format!("again-{at}"))]);
                    held.hold(again.iter(), began + at)
                })
                .collect();
            (held, told)
        };
        let line = |whose: &str, ms: i64| {
            format!("agents: a want of {whose} (question) reached here {ms} ms after it began")
        };
        let no_more = |whose: &str| {
            format!("agents: says no more this hour of wants of {whose} reaching here, 32 said")
        };
        let (held, _) = renaming("KELP", 32);
        let last = served(&[of("KELP", "last"), of("SKIFF", "one")]);
        let late = served(&[of("KELP", "late"), of("SKIFF", "two")]);
        assert_eq!(
            [
                held.hold(last.iter(), began + 40),
                held.hold(late.iter(), began + 50),
                held.hold(late.iter(), began + 3_599_999),
                held.hold(late.iter(), began + 3_600_000),
                held.hold(late.iter(), began + 7_300_000),
            ],
            [
                vec![no_more("KELP"), line("SKIFF", 40)],
                vec![line("SKIFF", 50)],
                vec![],
                vec![],
                vec![],
            ],
            "what is told as a session's thirty-third want comes beside another \
             session's, then of a want of each come after, and of those two standing \
             still a millisecond short of the hour, at it, and an hour on"
        );
        let (_, nameless) = renaming("", 34);
        assert_eq!(
            (nameless.len(), nameless.last()),
            (33, Some(&no_more("a session of no address"))),
            "how many lines a session of no address renaming its want thirty-four times \
             is given, and the last of them"
        );
    }

    /// What is kept of lines was let go by how far the clock had run
    /// on, and the daemon's beginning was its first making's time for
    /// good: a clock set back kept a name said and a session silent
    /// until it caught up, and marked each new want as begun before
    /// the daemon (a council, 2026-12-12). So each is let go by how
    /// far the clock stands from it either way, and the beginning is
    /// moved back as far as the clock was. With it, the mark of one
    /// begun before the daemon where it comes at a later making than
    /// the first, as after a restart it does.
    #[test]
    fn what_is_kept_of_lines_is_let_go_by_how_far_the_clock_stands_from_it() {
        let since = "2026-12-12T01:06:00.000Z";
        let began = clock::ms_of(&json!(since)).expect("a time");
        let asked = |address: &str, id: &str, at: i64| {
            let want = json!({"kind": "question", "id": id, "said": "And this?",
                "since": clock::text_of(at)});
            served(&[asking(address, "running", &want)])
        };
        let none: Vec<Value> = Vec::new();
        let held = Wants::default();
        let _ = held.hold(none.iter(), began);
        let back = began - 7_200_000;
        assert_eq!(
            [
                held.hold(asked("SKIFF", "old", began - 60_000).iter(), began + 10_000),
                held.hold(asked("SKIFF", "new", began + 9_000).iter(), began + 10_000),
                held.hold(asked("REEF", "newer", back + 5).iter(), back + 10),
            ],
            [
                vec![
                    "agents: a want of SKIFF (question) reached here 70000 ms after it began, \
                     having begun before this daemon did"
                ],
                vec!["agents: a want of SKIFF (question) reached here 1000 ms after it began"],
                vec!["agents: a want of REEF (question) reached here 5 ms after it began"],
            ],
            "what is told of a want begun before the daemon that comes at a later making, \
             of one begun since, and, the clock set back two hours, of one begun then"
        );
        let gone_and_back = |to: i64| {
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            let _ = held.hold(asked("SKIFF", "one", began).iter(), began + 10);
            let _ = held.hold(none.iter(), began + 20);
            held.hold(asked("SKIFF", "one", began).iter(), to)
        };
        assert_eq!(
            [
                gone_and_back(began + 20 - 3_599_999),
                gone_and_back(began + 20 - 3_600_000),
            ],
            [
                vec![],
                vec![
                    "agents: a want of SKIFF (question) reached here 3599980 ms before the \
                     time it says it began"
                ],
            ],
            "what is told of a want gone and back with the clock set back a millisecond \
             short of an hour from when it was found gone, and an hour"
        );
        let past_its_lines = |to: i64| {
            let held = Wants::default();
            let _ = held.hold(none.iter(), began - 5_000);
            for at in 0..33 {
                let _ = held.hold(
                    asked("KELP", &format!("again-{at}"), began).iter(),
                    began + at,
                );
            }
            held.hold(asked("KELP", "after", to).iter(), to).len()
        };
        assert_eq!(
            [
                past_its_lines(began + 40),
                past_its_lines(began - 3_599_999),
                past_its_lines(began - 3_600_000),
            ],
            [0, 0, 1],
            "how many lines a session past its hour's lines is given at once, with the \
             clock set back a millisecond short of an hour from its first line, and an hour"
        );
    }

    #[test]
    fn not_now_names_the_want_its_session_asks() {
        let held = Wants::default();
        let _ = held.hold(
            served(&[asking(
                "SKIFF",
                "running",
                &json!({"kind": "approval", "id": "approval-1"}),
            )])
            .iter(),
            0,
        );
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "skiff",
                "known": "SKIFF approval-1"})),
            Some(Ok((
                "SKIFF approval-1".to_owned(),
                String::new(),
                NotNow::Hour
            ))),
            "the ask Joel saw, by its address whatever its case, and no sum of one that \
             says nothing"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "SKIFF"})),
                Some(Err(_))
            ),
            "one naming no ask he saw is refused"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "BUOY",
                    "known": "BUOY approval-1"})),
                Some(Err(_))
            ),
            "a session wanting nothing is refused"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "SKIFF",
                    "known": "SKIFF approval-0"})),
                Some(Err(_))
            ),
            "a newer ask than the one he saw still needs him"
        );
        assert!(
            matches!(held.put_off(&json!({"ask": "not-now"})), Some(Err(_))),
            "and one naming no session is refused"
        );
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "\u{17f}kiff",
                "known": "SKIFF approval-1"})),
            Some(Err(
                "not-now names \"\\u{17f}kiff\", which has no address's shape, so it's for no \
                 session"
                    .to_owned()
            )),
            "as is one naming it by a long s, which only Unicode's capitals read as SKIFF"
        );
        let mut odd = served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "approval", "id": "approval-1"}),
        )]);
        odd[0]["address"] = json!("\u{17f}kiff");
        let _ = held.hold(odd.iter(), 0);
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "SKIFF",
                "known": "SKIFF approval-1"})),
            Some(Err("SKIFF wants nothing of Joel to put off".to_owned())),
            "nor is a want held at a long s the one SKIFF is asked for"
        );
        assert_eq!(
            held.put_off(&json!({"ask": "answer"})),
            None,
            "another ask is none of this"
        );
    }

    #[test]
    fn not_now_puts_off_each_thing_a_session_asks_by_itself() {
        let question = json!({"id": "question-1", "kind": "question", "said": "which tide?"});
        let look = json!({"id": "approval-2", "kind": "approval", "said": "Look: the chart",
            "ask": {"choices": [{"value": "Keep It"}]}});
        let all = [standing(&question, true), standing(&look, true)];
        let both = Wants::default();
        let _ = both.hold(served(&[asking_all("BUOY", &question, &all)]).iter(), 0);
        assert_eq!(
            ["BUOY question-1", "BUOY approval-2", "BUOY approval-3"].map(|known| {
                both.put_off(&json!({"ask": "not-now", "address": "BUOY", "known": known}))
            }),
            [
                Some(Ok((
                    "BUOY question-1".to_owned(),
                    summed::summed(&question),
                    NotNow::Hour
                ))),
                Some(Ok((
                    "BUOY approval-2".to_owned(),
                    summed::summed(&look),
                    NotNow::Hour
                ))),
                Some(Err(
                    "BUOY asks something new, which still needs Joel".to_owned()
                )),
            ],
            "each thing a session asks him is put off by itself, its first or one beside \
             it, named with the sum of all it says, and one it doesn't ask is refused as ever"
        );
    }

    /// A Not Now says what it means for its ask: nothing more, the
    /// hour it always gave; `later`, saved until he brings it back;
    /// `back`, put off no longer. Only a field that is true says a
    /// thing, and one that says both is refused. With as many saved
    /// as may be, another is refused for that, but one saved already.
    #[test]
    fn not_now_says_whether_it_saves_an_ask_for_later_or_brings_it_back() {
        let question = json!({"id": "question-1", "kind": "question", "said": "which tide?"});
        let sum = summed::summed(&question);
        let held = Wants::default();
        let _ = held.hold(served(&[asking("SKIFF", "running", &question)]).iter(), 0);
        let meant = |held: &Wants, address: &str, more: Value| {
            let mut said = json!({"ask": "not-now", "address": address,
                "known": format!("{address} question-1")});
            for (field, value) in more.as_object().into_iter().flatten() {
                said[field] = value.clone();
            }
            held.put_off(&said)
                .map(|named| named.map(|(_, _, how)| how))
        };
        let both = "not-now says both later and back, which no ask means".to_owned();
        assert_eq!(
            [
                json!({}),
                json!({"later": true}),
                json!({"back": true}),
                json!({"later": false, "back": "yes"}),
                json!({"later": true, "back": true}),
            ]
            .map(|more| meant(&held, "SKIFF", more)),
            [
                Some(Ok(NotNow::Hour)),
                Some(Ok(NotNow::Later)),
                Some(Ok(NotNow::Back)),
                Some(Ok(NotNow::Hour)),
                Some(Err(both)),
            ],
            "what a Not Now means that says no more, later, back, neither as a truth, \
             and both"
        );
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "SKIFF",
                "known": "SKIFF question-1", "later": true})),
            Some(Ok(("SKIFF question-1".to_owned(), sum, NotNow::Later))),
            "one saved for later is named with its sum as one put off is"
        );
        // As many sessions as may have an ask saved, each with one
        // that is, and two more: one saved too, one not.
        let mut many: Vec<Value> = (0..SAVED_AT_MOST)
            .map(|at| asking(&format!("S{at}"), "running", &question))
            .collect();
        many.push(asking("BUOY", "running", &question));
        let mut records = served(&many);
        for record in &mut records {
            record["later"] = json!(true);
        }
        let most = Wants::default();
        let kelp = served(&[asking("KELP", "running", &question)]);
        let _ = most.hold(records.iter().skip(1).chain(&kelp), 0);
        assert_eq!(
            [
                meant(&most, "KELP", json!({"later": true})),
                meant(&most, "BUOY", json!({"later": true})),
                meant(&most, "KELP", json!({})),
                meant(&most, "BUOY", json!({})),
                meant(&most, "BUOY", json!({"back": true})),
            ],
            [
                Some(Ok(NotNow::Full)),
                Some(Ok(NotNow::Later)),
                Some(Ok(NotNow::Hour)),
                Some(Ok(NotNow::Later)),
                Some(Ok(NotNow::Back)),
            ],
            "with the most saved: what a Not Now means that saves one more, saves one \
             saved already, puts one off for the hour, puts one saved already off for \
             the hour, which stays saved, and brings one back"
        );
        let count = u64::try_from(SAVED_AT_MOST).unwrap_or(0);
        assert_eq!(
            [NotNow::Hour, NotNow::Later, NotNow::Back, NotNow::Full]
                .map(|how| how.answered("A q")),
            [
                json!({"putOff": "A q", "forMs": 3_600_000}),
                json!({"putOff": "A q", "later": true}),
                json!({"back": "A q"}),
                json!({"error": {"code": "later-full", "most": count,
                    "message": "64 are saved for later, the most"}}),
            ],
            "what each is answered: the hour it has, that it is saved, that it is back, \
             and a refusal of its own code that says the most"
        );
    }

    /// The journal's line of `name` leaving what is saved for later,
    /// for `why`, as the cases below hold it word for word.
    fn gone(name: &str, why: &str) -> String {
        format!("agents: {name:?} is saved for later no longer: {why}")
    }

    /// What he saved for later leaves only by his word or as its ask
    /// does, and the journal says which: he brought it back; he
    /// answered it; it asks something new under its name; its session
    /// says it again under another name; its session asks it no more;
    /// or, its session unheard, the keep let its ask go. One a later
    /// start says again stands, as does one whose ask is kept through
    /// its session's silence, and one put off for an hour since stays
    /// saved. Let go by a clock, or with its session only unheard, the
    /// same ask said again came back to what needs him.
    #[test]
    fn a_save_leaves_by_his_word_or_with_its_ask_and_says_which() {
        let sum = "00000000000000a1";
        let other = "00000000000000b2";
        let thing = |known: &str, sum: &str| json!({"known": known, "sum": sum});
        let names = [
            "A q-1",
            "B q-1",
            "C q-1",
            "D q raised:5",
            "E q-1",
            "F q-1",
            "G q-1",
        ];
        let mut put_off = PutOff::default();
        for name in names {
            let _ = put_off.save(name, sum, 1_000);
        }
        let _ = put_off.save("H q-1", "", 1_000);
        let _ = put_off.put("I q-1", sum, 1_000);
        // An hour on one saved already, which stays saved.
        let _ = put_off.put("G q-1", sum, 1_500);
        let mut first = thing("B q-1", other);
        first["also"] = json!([thing("C q-2", sum), thing("H q-1", other)]);
        let standing = [
            first,
            thing("D q raised:1005", sum),
            json!({"known": "G q-1", "sum": other, "sumWas": sum}),
        ];
        let answered = ["A q-1".to_owned()];
        let day = 24 * PUT_OFF_FOR_MS;
        let lines = put_off.let_go_unasked(standing.iter(), &answered, |address| address == "E");
        assert_eq!(
            lines,
            [
                gone("A q-1", "the person answered it"),
                gone(
                    "B q-1",
                    "it asks something new under its name, so it needs the person again"
                ),
                gone(
                    "C q-1",
                    "its session says it again under another name, \"C q-2\", so it needs \
                     the person again"
                ),
                gone("E q-1", "its session asks it no more"),
                gone(
                    "F q-1",
                    "its session is unheard and what it asked is kept no more"
                ),
            ],
            "the journal's line of each save let go, and of none that stands: a later \
             start's saying of one, one whose ask sums as it did, one saved by its name \
             alone, and one put off for an hour"
        );
        assert_eq!(
            [
                "D q raised:1005",
                "D q raised:5",
                "G q-1",
                "H q-1",
                "I q-1",
                "A q-1"
            ]
            .map(|name| put_off.holds(name, sum, 1_000 + day)),
            [true, true, true, true, false, false],
            "whether each is put off a day on: a later start's saying of one saved, that \
             one, one that sums as it did and was put off for an hour since he saved \
             it, one saved by its name alone, one put off for an hour, and one let go"
        );
        let none = put_off.let_go_unasked(standing.iter(), &answered, |_| true);
        assert_eq!(
            none,
            Vec::<String>::new(),
            "asked again, nothing more leaves"
        );
        let back = [
            put_off.take_back("D q raised:1005", sum),
            put_off.take_back("I q-1", sum),
            put_off.take_back("I q-1", sum),
        ];
        assert_eq!(
            (
                back,
                put_off.holds("D q raised:1005", sum, 2_000),
                put_off.holds("I q-1", sum, 2_000)
            ),
            (
                [
                    vec![gone("D q raised:5", "the person brought it back")],
                    Vec::new(),
                    Vec::new()
                ],
                false,
                false
            ),
            "the lines of bringing back a later start's saying of one saved, one put off \
             for an hour, and that one again, and whether either is put off after"
        );
    }

    /// The journal is told what each Not Now did with an ask: saved by
    /// its name alone, refused for the most saved, or brought back.
    #[test]
    fn the_journal_is_told_what_a_not_now_did_with_an_ask_saved() {
        let mut put_off = PutOff::default();
        let said = [NotNow::Later, NotNow::Full, NotNow::Back]
            .map(|how| put_off.heard(how, "K q-1", "its words", 2_000));
        assert_eq!(
            said,
            [
                vec![
                    "agents: put off \"K q-1\" by its name alone, the sum said of it being no \
                     sum as this daemon writes one, so every ask under that name is held \
                     until the person brings it back"
                        .to_owned()
                ],
                vec![
                    "agents: refused to save \"K q-1\" for later, 64 being saved already, the \
                     most, so it needs the person still, and can be saved once the person \
                     brings one back or answers one"
                        .to_owned()
                ],
                vec![gone("K q-1", "the person brought it back")],
            ],
            "what the journal is told of a Not Now that saves an ask whose sum is no sum, \
             one refused for the most saved, which changes nothing, and one that brings \
             the saved ask back"
        );
    }

    #[test]
    fn each_session_asking_joel_is_a_want_the_oldest_first() {
        let question = json!({"kind": "question", "said": "which tide?",
            "since": "2026-11-13T05:00:00Z", "ask": {"recommended": "high",
                "allowOther": true, "choices": [
                    {"value": "low", "label": "Low Tide"},
                    {"value": "high", "label": "High Tide", "description": "at noon"},
                    {"value": ""}]}});
        let approval = json!({"kind": "approval", "since": "2026-11-13T04:00:00Z"});
        let wants = served(&[
            asking("SKIFF", "running", &question),
            asking("BUOY", "parked", &approval),
            asking(
                "KELP",
                "running",
                &json!({"kind": "action", "since": "2026-11-13T03:00:00Z"}),
            ),
            asking("REEF", "closed", &question),
            asking("TIDE", "running", &Value::Null),
        ]);
        let keys: Vec<&str> = wants.iter().filter_map(|one| one["key"].as_str()).collect();
        assert_eq!(
            keys,
            ["want:agents:BUOY", "want:agents:SKIFF"],
            "only those asking Joel, never an action nor one closed, the oldest first"
        );
        assert_eq!(
            wants[0],
            json!({"key": "want:agents:BUOY", "kind": "want", "address": "BUOY",
                "title": "BUOY Quest", "asked": "BUOY Quest", "wants": "approval", "said": "",
                "whole": "", "withheld": false, "since": "2026-11-13T04:00:00Z",
                "parked": true, "answers": null, "rings": true, "putOff": false,
                "known": "BUOY approval 2026-11-13T04:00:00Z", "also": [],
                "sum": ""}),
            "one asking nothing in words is named by its session, offers no answers and \
             says no sum"
        );
        assert_eq!(
            wants[1]["answers"],
            json!({"want": "question@2026-11-13T05:00:00.000Z", "own": true, "choices": [
                {"value": "high", "label": "High Tide", "description": "at noon",
                    "recommended": true},
                {"value": "low", "label": "Low Tide", "description": "", "recommended": false}]}),
            "its answers the recommended first, each labelled, its id as the session knows it"
        );
        assert_eq!(
            (&wants[1]["asked"], &wants[1]["wants"], &wants[1]["said"]),
            (
                &json!("which tide?"),
                &json!("question"),
                &json!("which tide?")
            ),
            "what it asked, in its words, and what kind of want it is"
        );
    }

    /// What a want asks in full is passed on whole, its lines kept, so Talk
    /// and For You say the question as it was put; one longer than the
    /// harness writes, blank, or no more than the short line is none, and
    /// the short line stands. The most is counted in characters, so one
    /// two bytes long fills it exactly. Only the one past the most is
    /// said held back, being the one that asks more than is served.
    /// A short line that ends in a blank is the same words as its ask
    /// without one, so that ask says no more than it either.
    #[test]
    fn a_want_says_its_whole_question_lines_kept() {
        let asked = "Which tide do we sail on?\n\n- Low: calmer\n  - at dawn\n- High: faster";
        let want = |put: &Value| {
            json!({"kind": "question", "said": "Which tide do we sail on?",
                "asked": put, "since": "2026-11-13T05:00:00Z"})
        };
        let wants = served(&[
            asking("SKIFF", "running", &want(&json!(asked))),
            asking(
                "MAST",
                "running",
                &want(&json!("\u{e9}".repeat(WHOLE_AT_MOST))),
            ),
            asking(
                "BUOY",
                "running",
                &want(&json!("\u{e9}".repeat(WHOLE_AT_MOST + 1))),
            ),
            asking("KELP", "running", &want(&json!(" \n "))),
            asking("REEF", "running", &want(&json!(7))),
            asking(
                "KEEL",
                "running",
                &want(&json!(" Which tide do we sail on?\n")),
            ),
            asking(
                "HULL",
                "running",
                &json!({"kind": "question", "said": "Which way?\n", "asked": "Which way?",
                    "since": "2026-11-13T05:00:00Z"}),
            ),
        ]);
        let most = "\u{e9}".repeat(WHOLE_AT_MOST);
        assert_eq!(
            wholes(&wants),
            [
                ("SKIFF", asked),
                ("MAST", most.as_str()),
                ("BUOY", ""),
                ("KELP", ""),
                ("REEF", ""),
                ("KEEL", ""),
                ("HULL", "")
            ],
            "the whole as written, else none"
        );
        assert_eq!(
            held_back(&wants),
            [false, false, true, false, false, false, false],
            "an ask past the most isn't said held back, or one served or saying no more is"
        );
        assert_eq!(
            wants[0]["asked"], "Which tide do we sail on?",
            "its short line is still what it asked"
        );
    }

    /// A whole ask that is a payload is served to no reader, and its
    /// record says one was held back: the one a node reads to release a
    /// secret, under a kind spelt another way, behind a letter unseen or
    /// a blank that is no space, or in a list. Nor behind a letter the
    /// kit keeps that takes no cell, against its braces or inside them;
    /// nor where a reading to its end would fail, with more after it, a
    /// second on the next line, cut short, in a list nested deeper than
    /// the reader goes, or written as a string, more after that too.
    #[test]
    fn a_whole_ask_that_is_a_payload_is_never_served() {
        let payload = PAYLOAD;
        let marked = format!("\u{feff}\u{2800}{payload}\u{200b}\n");
        let deep = format!("{}{payload}{}", "[".repeat(200), "]".repeat(200));
        let held = [
            ("SKIFF", "secret_ask", payload.to_owned()),
            ("MAST", "question", marked),
            ("BUOY", "question", format!("[1, [{payload}]]")),
            ("KELP", "approval", " {\"target\": 1}\n".to_owned()),
            ("HULL", "secret_ask", format!("\u{200d}{payload}\u{fe0f}")),
            ("SPAR", "question", format!("\u{ad}{payload}")),
            ("BOOM", "question", payload.replacen('{', "{\u{200d}", 1)),
            ("YARD", "approval", format!("{payload};")),
            ("STAY", "question", format!("{payload}\n{payload}")),
            ("KNOT", "question", payload[..payload.len() - 9].to_owned()),
            ("DECK", "question", deep),
            ("BILGE", "question", format!("{};", Value::from(payload))),
        ];
        never_served(&held);
    }

    /// Nor is a payload served where two of those meet or it is spaced
    /// as a person reads JSON: written as a string and cut short, so
    /// written in a list that never closes, cut short behind a number,
    /// whole behind one or behind a sentence in quotes, after a list
    /// that closed, indented over lines, a blank each side of its
    /// first key, a quote escaped in that key, or an object holding
    /// nothing. Nor one whose brace is written as an escape, or that
    /// follows an escape parting words. A question that opens with an
    /// object and asks about it after is held back with them, which is
    /// what refusing a payload with more after it costs.
    #[test]
    fn a_payload_is_refused_where_its_disguises_meet_and_however_it_is_spaced() {
        let payload = PAYLOAD;
        let cut = &payload[..payload.len() - 9];
        let written = Value::from(payload).to_string();
        let indented = "{\n  \"kind\": \"secret-ask\",\n  \"item\": \"op://v/i/f\",\n  \"argv\": [";
        let escaped = r#""\u007b\"kind\":\"secret-ask\",\"item\":\"op://v/i/f\"}""#;
        let parted = r#""\n{\"kind\":\"secret-ask\",\"item\":\"op://v/i/f\"}""#;
        let held = [
            ("SKIFF", "question", written[..written.len() - 1].to_owned()),
            ("MAST", "question", format!("[{written}")),
            ("BUOY", "question", format!("1 {cut}")),
            ("KELP", "approval", format!("7 {payload}")),
            ("HULL", "question", format!("\"Which?\" {payload}")),
            ("SPAR", "question", format!("[] {payload}")),
            ("BOOM", "question", indented.to_owned()),
            ("YARD", "question", "{ \"kind\" : \"secret-ask\"".to_owned()),
            ("STAY", "question", r#"{"it\"em":"op://v/i/f"#.to_owned()),
            ("KNOT", "question", "[{ }".to_owned()),
            ("DECK", "question", escaped.to_owned()),
            ("BILGE", "question", parted.to_owned()),
            (
                "CLEAT",
                "question",
                "{\"retries\": 3} or {\"retries\": 5}?".to_owned(),
            ),
        ];
        never_served(&held);
    }

    /// Nor is one served that only one step of the walk tells: written
    /// as a string and in a list there, behind a number there, written
    /// so twice, whole or cut short, or indented with tabs over lines
    /// that end as Windows ends them; behind null, true or false,
    /// behind what JavaScript's and Python's writers put for a number
    /// JSON has none for, behind a number too large for a reader to
    /// hold; and after a string that ends in a backslash.
    #[test]
    fn a_payload_is_refused_by_each_step_of_the_walk() {
        let payload = PAYLOAD;
        let string = |text: &str| Value::from(text).to_string();
        let twice = string(&string(payload));
        let tabbed = "{\r\n\t\"kind\": \"secret-ask\",\r\n\t\"item\": \"op://v/i/f\"}";
        none_served(&[
            string(&format!("[{payload}]")),
            string(&format!("7 {payload}")),
            twice.clone(),
            twice[..twice.len() - 12].to_owned(),
            string(tabbed),
            format!("[null, {payload}]"),
            format!("true {payload}"),
            format!("false {payload}"),
            format!("[NaN, {payload}]"),
            format!("-Infinity {payload}"),
            format!("undefined {payload}"),
            format!("[1e999, -0.5E+3, {payload}]"),
            format!(r#"["C:\\", {payload}]"#),
        ]);
        // And behind Infinity bare, a power written with a minus, and
        // a nought alone, signed or not.
        none_served(&[
            format!("Infinity {payload}"),
            format!("[2.5e-3, {payload}]"),
            format!("0 {payload}"),
            format!("-0 {payload}"),
        ]);
    }

    /// What the refusal costs is held back with them and said so: a
    /// question that puts only what JSON writes ahead of an object, a
    /// box or a count in brackets, a bare count, or an object's braces
    /// in quotes.
    #[test]
    fn a_question_led_by_what_json_writes_ahead_of_an_object_is_held_back() {
        none_served(&[
            "[ ] {\"retries\": 3}\n[ ] {\"retries\": 5}".to_owned(),
            "[1] {\"strict\": true} or [2] {\"strict\": false}?".to_owned(),
            "3 {\"retries\": 3}?".to_owned(),
            "\"{}\" or \"null\" for the default?".to_owned(),
        ]);
    }

    /// A string spells each escape as its letter, a pair of them as
    /// the one letter they write, one that parts words as a blank, and
    /// one cut short, or half of a pair, as nothing.
    #[test]
    fn a_string_spells_what_its_escapes_write() {
        for (written, spells) in [
            (r#"a\"b\\c\/d"#, r#"a"b\c/d"#),
            (r"a\nb\tc\rd\be\ff", "a b c d e f"),
            (r"\u007bx\u007D", "{x}"),
            (r"\ud83d\ude80 up", "\u{1f680} up"),
            (r"a\ud83db", "ab"),
            (r"a\ude80b", "ab"),
            (r"a\ud83d\u0041", "aA"),
            (r"a\u7", "a"),
            (r"a\u+07b", "a"),
            (r"a\", "a"),
        ] {
            assert_eq!(spelt(written), spells, "what {written} spells");
        }
    }

    /// Words that only look like a payload are a session's own, served
    /// whole with nothing said held back: a sentence in quotes, a list
    /// of words, prose led by a brace, and prose that names an object
    /// in passing, whether it leads with a letter, a tag or a box in
    /// brackets, a count, a name in braces, a word in quotes, a dash,
    /// a numbered list's count, an emoji written raw or as its pair of
    /// escapes, or a word that starts as JSON's null does.
    #[test]
    fn words_that_name_an_object_in_passing_are_served_whole() {
        let words = [
            ("REEF", "\"Left, or right after the gate?\""),
            ("KEEL", "[\"left\", \"right\"]"),
            ("HELM", "{ left } or { right }?"),
            ("TILLER", "Say {\"left\": 1} or {\"right\": 2}?"),
            ("SKIFF", "[BUOY] Should the config be {\"mode\": \"fast\"}?"),
            (
                "MAST",
                "[ ] Ship with {\"retries\": 3}\n[ ] Ship with {\"retries\": 5}",
            ),
            ("BUOY", "[2/3] Keep {\"strict\": true} in tsconfig?"),
            ("KELP", "{name} maps to {\"id\": 1}?"),
            ("HULL", "\"Left\" or {\"right\": 1}?"),
            ("SPAR", "- {\"left\": 1}\n- {\"right\": 2}"),
            ("BOOM", "nullable {\"left\": 1}?"),
            ("STAY", "1. {\"left\": 1}\n2. {\"right\": 2}"),
            ("KNOT", "\u{1f680} {\"mode\": \"fast\"}?"),
            ("DECK", r#""\ud83d\ude80 {\"mode\": \"fast\"}?""#),
            // What only starts as a number: a date, a version, a power
            // with no digits, and a count with noughts ahead of it.
            ("BILGE", "2026-12-11 {\"level\": \"error\"} again?"),
            ("CLEAT", "1.2.3 {\"left\": 1}?"),
            ("HAWSE", "1e {\"left\": 1}?"),
            ("LARCH", "007 {\"left\": 1}?"),
            // The shortest such count, one signed, and an object
            // behind one in a list.
            ("ALDER", "01 {\"left\": 1}?"),
            ("BIRCH", "-007 {\"left\": 1}?"),
            ("CEDAR", "[007, {\"left\": 1}]"),
        ];
        let wants =
            asked_whole(&words.map(|(address, asked)| (address, "question", asked.to_owned())));
        assert_eq!(
            wholes(&wants),
            words,
            "words that are no payload are held back from a want's whole question"
        );
        assert_eq!(
            held_back(&wants),
            vec![false; words.len()],
            "words served whole are said held back"
        );
    }

    /// What the refusal lets through, knowing it: a secret's payload a
    /// session writes behind words of its own, or in a list behind a
    /// count with noughts ahead of it, which no writer of JSON puts,
    /// is served whole. It is no wall against a writer set on it, and
    /// this case says where it stops, apart from the words it guards:
    /// one that goes red as the refusal is drawn tighter is a leak
    /// closed, and is then to be turned round, where a red case among
    /// a session's own words reads as prose lost (a council,
    /// 2026-12-11).
    #[test]
    fn a_payload_behind_words_or_a_padded_count_is_let_through() {
        let behind = format!("Secret for gh: {PAYLOAD}");
        let listed = format!("[007, {PAYLOAD}]");
        let let_through = [("YARD", behind.as_str()), ("CEDAR", listed.as_str())];
        let wants = asked_whole(
            &let_through.map(|(address, asked)| (address, "question", asked.to_owned())),
        );
        assert_eq!(
            (wholes(&wants), held_back(&wants)),
            (let_through.to_vec(), vec![false, false]),
            "a payload behind words, and one behind a padded count in a list, are held back \
             now: turn this case round"
        );
    }

    /// A short line that is a payload is in no want record either,
    /// its record saying its session's title in the line's place and
    /// that something was held back: one that is its own whole ask,
    /// one the harness dropped the whole ask of for saying no more,
    /// the start of one cut to a line, one that says no start, and one
    /// beside words, which are still served. A line of words that is
    /// its own ask is served as that line, nothing said held back.
    #[test]
    fn a_short_line_that_is_a_payload_is_in_no_want_record() {
        let cut = format!("{}\u{2026}", &PAYLOAD[..40]);
        let over = "{\n  \"kind\": \"secret-ask\",\n  \"item\": \"op://v/i/f\"\n}";
        let since = Some("2026-12-11T05:00:00Z");
        let sessions: Vec<Value> = [
            ("SKIFF", PAYLOAD, Some(PAYLOAD), since),
            ("MAST", PAYLOAD, None, since),
            ("BUOY", cut.as_str(), Some(over), since),
            ("KELP", PAYLOAD, None, None),
            ("HULL", PAYLOAD, Some("Which way?"), since),
            ("SPAR", "Which way?", Some("Which way?"), since),
        ]
        .iter()
        .map(|(address, said, asked, since)| {
            let want = json!({"kind": "secret_ask", "said": said, "asked": asked,
                "since": since});
            asking(address, "running", &want)
        })
        .collect();
        let wants = served(&sessions);
        let fields = ["address", "asked", "said", "whole", "withheld"];
        let said: Vec<Value> = wants
            .iter()
            .map(|one| fields.iter().map(|field| one[*field].clone()).collect())
            .collect();
        assert_eq!(
            said,
            [
                json!(["KELP", "KELP Quest", "", "", true]),
                json!(["SKIFF", "SKIFF Quest", "", "", true]),
                json!(["MAST", "MAST Quest", "", "", true]),
                json!(["BUOY", "BUOY Quest", "", "", true]),
                json!(["HULL", "HULL Quest", "", "Which way?", true]),
                json!(["SPAR", "Which way?", "Which way?", "", false]),
            ],
            "each record's line, as it asked and as said, its whole ask and whether held back"
        );
        let all = Value::Array(wants).to_string();
        assert!(
            !all.contains("op://") && !all.contains("argv"),
            "a payload written as a short line is somewhere in the want records: {all}"
        );
    }

    #[test]
    fn a_session_asking_for_a_secret_has_no_want_record() {
        let secret = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
            "since": "2026-12-04T21:00:00Z", "said": "a secret for gh"});
        let wants = served(&[
            asking("ROOM", "running", &secret),
            asking("MOORED", "parked", &secret),
            asking("SKIFF", "running", &json!({"kind": "approval"})),
        ]);
        let served: Vec<&Value> = wants.iter().map(|one| &one["address"]).collect();
        assert_eq!(
            served,
            [&json!("SKIFF")],
            "Needs You lists the yes alone, a secret asked for running or parked left out"
        );
    }

    #[test]
    fn a_question_and_a_yes_ring_and_a_run_stuck_does_not() {
        let kinds = ["question", "approval", "blocked", "action"];
        let rang: Vec<bool> = kinds
            .iter()
            .map(|kind| rings(&json!({ "kind": kind })))
            .collect();
        assert_eq!(
            rang,
            [true, true, false, false],
            "only a question and a yes"
        );
        assert!(!rings(&Value::Null), "nor does no want");
        let wants = served(&[
            asking("SKIFF", "running", &json!({"kind": "question"})),
            asking("KELP", "running", &json!({"kind": "blocked"})),
        ]);
        let served: Vec<(&Value, &Value)> = wants
            .iter()
            .map(|one| (&one["address"], &one["rings"]))
            .collect();
        assert_eq!(
            served,
            [
                (&json!("SKIFF"), &json!(true)),
                (&json!("KELP"), &json!(false))
            ],
            "each want served says whether it rings, a run stuck listed but silent"
        );
    }

    #[test]
    fn a_look_asking_nothing_back_is_served_to_be_answered_and_rings_for_nothing() {
        let look = |choices: Value| {
            json!({"kind": "approval", "said": "Look: A review posted",
                "since": "2026-12-08T20:27:17.701Z", "ask": {"choices": choices}})
        };
        let wants = served(&[
            asking(
                "SKIFF",
                "running",
                &look(json!([{"value": "seen", "label": "Just See"}])),
            ),
            asking("KELP", "running", &look(json!([{"value": "Post It"}]))),
        ]);
        let served: Vec<(&Value, &Value, &Value)> = wants
            .iter()
            .map(|one| {
                (
                    &one["address"],
                    &one["rings"],
                    &one["answers"]["choices"][0]["value"],
                )
            })
            .collect();
        assert_eq!(
            served,
            [
                (&json!("SKIFF"), &json!(false), &json!("seen")),
                (&json!("KELP"), &json!(true), &json!("Post It")),
            ],
            "one that only shows him something is still served, so opening it answers it as \
             seen, but rings no bell; one with a choice of its own rings"
        );
    }

    #[test]
    fn a_want_is_known_by_who_it_is_never_by_its_words() {
        let since = "2026-11-06T21:00:00.000Z";
        let approval = |fields: Value| {
            let mut wants = json!({"kind": "approval", "since": since});
            if let (Some(wants), Some(fields)) = (wants.as_object_mut(), fields.as_object()) {
                wants.extend(fields.clone());
            }
            known("8IDU4E", &wants)
        };
        assert_eq!(
            approval(json!({"said": "Holds 2 calls"})),
            approval(json!({"said": "Holds 3 calls"})),
            "a want reworded is the same want"
        );
        assert_ne!(
            approval(json!({})),
            approval(json!({"since": "2026-11-06T21:05:00.000Z"})),
            "one raised again later is another"
        );
        assert_ne!(
            approval(json!({})),
            approval(json!({"kind": "question"})),
            "as is another kind begun at once"
        );
        assert_eq!(
            approval(json!({"id": "approval-1"})),
            "8IDU4E approval-1",
            "the harness's own id comes first"
        );
        assert_eq!(
            known("8IDU4E", &json!({"kind": "question", "said": "Push it?"})),
            "8IDU4E question Push it?",
            "its words only when it gives no start"
        );
    }

    /// Two held lines that say no start are two wants, each known by
    /// a mark of its own and none of its letters, the same at every
    /// making; one that says a start is known by that, and a want of
    /// no words by none. A start that is no time is none: said empty,
    /// as blanks, as words, as an hour alone or as a count. So is an
    /// id said empty. A start with an offset is a time and is kept as
    /// written; one with no seconds or no zone is none.
    #[test]
    fn a_held_line_is_known_by_a_mark_of_its_own() {
        let other = PAYLOAD.replace("gh", "op");
        let who = |want: Value| known("KELP", &want);
        let line = |said: &str| who(json!({"kind": "question", "said": said}));
        assert_eq!(
            [line(PAYLOAD), line(&other), line(PAYLOAD)],
            [
                "KELP question held:a0ee9caa2a7ed1c3",
                "KELP question held:2c9b1c82a8f58da3",
                "KELP question held:a0ee9caa2a7ed1c3"
            ],
            "who two held lines and one of them again are, with no start said"
        );
        let begun = "2026-12-11T05:00:00Z";
        assert_eq!(
            [
                who(json!({"kind": "question", "said": PAYLOAD, "since": begun})),
                who(json!({"kind": "question"})),
                who(json!({"kind": "question", "said": ""})),
            ],
            [
                "KELP question 2026-12-11T05:00:00Z",
                "KELP question ",
                "KELP question "
            ],
            "who a held line that says its start is, and a want of no words"
        );
        // The empty start and the count were no start before a start
        // had to read as a time, and stand here to hold that they are
        // none still; the other three are what that rule refuses. The
        // count is where `known` and `clock::ms_of` part on purpose:
        // `ms_of` reads a count as a time, and `answers` names what a
        // want offers by one, while who a want is takes text alone.
        for since in [
            json!(""),
            json!(" "),
            json!("unknown"),
            json!("05:00"),
            json!(5),
        ] {
            let unstarted =
                |said: &str| who(json!({"kind": "question", "said": said, "since": since}));
            assert_eq!(
                [unstarted(PAYLOAD), unstarted(&other), unstarted("Push it?")],
                [
                    line(PAYLOAD),
                    line(&other),
                    "KELP question Push it?".to_owned()
                ],
                "who a want that says {since} as its start is: as one that says none"
            );
        }
        assert_eq!(
            who(json!({"kind": "question", "id": "", "said": PAYLOAD})),
            line(PAYLOAD),
            "who a want that says its id empty is: as one that says none"
        );
        let started =
            |since: &str| who(json!({"kind": "question", "said": "Push it?", "since": since}));
        assert_eq!(
            [
                started("2026-12-11T05:00:00+01:00"),
                started("2026-12-11T05:00Z"),
                started("2026-12-11T05:00:00"),
            ],
            [
                "KELP question 2026-12-11T05:00:00+01:00",
                "KELP question Push it?",
                "KELP question Push it?"
            ],
            "who a want is whose start says an offset, no seconds, and no zone"
        );
        let long = line(&"\u{e9}".repeat(WHOLE_AT_MOST + 1));
        assert_eq!(
            (long.len(), long.starts_with("KELP question held:")),
            (35, true),
            "a line past the most with no start is known by its mark, not its letters"
        );
    }

    /// One held want put off leaves the next its session raises
    /// needing him: each is put off by who it is, as its record and
    /// its row read it, where both were one want and the second never
    /// rang. So it is whether they say no start, an empty one or one
    /// that is no time, each of which once made the two one want.
    #[test]
    fn a_held_want_put_off_leaves_the_next_needing_him() {
        let other = PAYLOAD.replace("gh", "op");
        for since in [Value::Null, json!(""), json!(" "), json!("soon")] {
            let raised = |said: &str| {
                let want = json!({"kind": "question", "said": said, "since": since});
                asking("KELP", "running", &want)
            };
            let first = served(&[raised(PAYLOAD)]);
            let mut put_off = PutOff::default();
            let _ = put_off.put(first[0]["known"].as_str().expect("who it is"), "", 1_000);
            let said = |session: &Value| {
                let wants = served_at(std::slice::from_ref(session), &put_off, 2_000);
                (
                    wants[0]["putOff"].clone(),
                    wants[0]["rings"].clone(),
                    put_off.holds_for(Session(session), 2_000),
                )
            };
            assert_eq!(
                [said(&raised(PAYLOAD)), said(&raised(&other))],
                [
                    (json!(true), json!(false), true),
                    (json!(false), json!(true), false)
                ],
                "whether the want put off and the next raised say so, ring, and are held on \
                 a row, their start said as {since}"
            );
        }
    }

    /// A want holds a line back where it says one that is a payload
    /// or past the most; one that says words, an empty line or none
    /// holds nothing back.
    #[test]
    fn only_a_line_said_and_unserved_is_held() {
        let long = "\u{e9}".repeat(WHOLE_AT_MOST + 1);
        let said = |said: &str| weighed(&json!({"kind": "question", "said": said})).held;
        assert_eq!(
            [
                said(PAYLOAD),
                said(&long),
                said("Push it?"),
                said(""),
                weighed(&json!({"kind": "question"})).held,
            ],
            [true, true, false, false, false],
            "whether a payload, a line past the most, words, an empty line and no line are held"
        );
    }

    /// One reading gives a want's line, whether that line is held,
    /// what it asks beside it and whether anything it asks is served
    /// nowhere. A held line beside words is held and its words are
    /// served all the same, so a reader can say the ask and not that
    /// it can't be shown; a line of words beside a payload is served
    /// and says something was held; an ask that is its own line is
    /// none beside it.
    #[test]
    fn one_reading_gives_a_wants_line_its_ask_and_what_is_held() {
        let read = |said: &str, asked: Option<&str>| {
            let want = json!({"kind": "question", "said": said, "asked": asked});
            let Weighed {
                line,
                held,
                whole,
                withheld,
            } = weighed(&want);
            (line.to_owned(), held, whole.to_owned(), withheld)
        };
        let more = "Which way? Port or starboard?";
        let own = str::to_owned;
        assert_eq!(
            [
                read(PAYLOAD, Some("Which way?")),
                read("Which way?", Some(PAYLOAD)),
                read(PAYLOAD, Some(PAYLOAD)),
                read("Which way?", Some(more)),
                read(" Which way? ", Some("Which way?")),
                read("Which way?", None),
            ],
            [
                (own(""), true, own("Which way?"), true),
                (own("Which way?"), false, own(""), true),
                (own(""), true, own(""), true),
                (own("Which way?"), false, own(more), false),
                (own(" Which way? "), false, own(""), false),
                (own("Which way?"), false, own(""), false),
            ],
            "a want's line, whether it is held, its whole ask and whether anything is held: \
             a held line beside words, words beside a payload, a payload as both, words \
             beside more words, an ask that is its line but for blanks, and a line alone"
        );
    }

    /// A line past the most a whole ask may be is no line of the
    /// harness's and is held back unread, its record saying so; one at
    /// the most is served. It is weighed as written: a blank that
    /// takes it past the most holds it, the record saying so, and one
    /// that brings it to the most is served with it.
    #[test]
    fn a_line_past_the_most_is_held_back() {
        let line = |said: String| {
            let want = json!({"kind": "question", "said": said,
                "since": "2026-12-11T05:00:00Z"});
            let wants = served(&[asking("SKIFF", "running", &want)]);
            let said = wants[0]["said"].as_str().unwrap_or("?").chars().count();
            (said, wants[0]["withheld"].clone())
        };
        let letters = |long: usize| "\u{e9}".repeat(long);
        assert_eq!(
            [
                line(letters(WHOLE_AT_MOST)),
                line(letters(WHOLE_AT_MOST + 1)),
                line(format!("{} ", letters(WHOLE_AT_MOST))),
                line(format!("{}\n", letters(WHOLE_AT_MOST - 1))),
            ],
            [
                (WHOLE_AT_MOST, json!(false)),
                (0, json!(true)),
                (0, json!(true)),
                (WHOLE_AT_MOST, json!(false))
            ],
            "how long a line at the most, one past it, and one a blank takes past it or to it \
             are served, and whether held back"
        );
    }

    /// What the refusal costs on a short line is the question itself:
    /// one the walk misreads, raised as its line alone, has a record
    /// that says its session's title and that something was held back,
    /// and it rings and offers its answers still. Nothing in the shell
    /// reads `withheld` yet, so he is rung for a question said nowhere;
    /// this holds what the record says until a reader of it lands.
    #[test]
    fn a_question_misread_as_a_payload_keeps_its_bell_and_its_answers() {
        let want = json!({"kind": "question", "said": "3 {\"retries\": 3}?",
            "since": "2026-12-11T05:00:00Z",
            "ask": {"choices": [{"value": "yes"}, {"value": "no"}]}});
        let wants = served(&[asking("SKIFF", "running", &want)]);
        let fields = ["asked", "said", "whole", "withheld", "rings"];
        let said: Value = fields
            .iter()
            .map(|field| wants[0][*field].clone())
            .collect();
        let offered = wants[0]["answers"]["choices"].as_array();
        let offered = offered.into_iter().flatten();
        let values: Value = offered.map(|one| one["value"].clone()).collect();
        assert_eq!(
            (said, values),
            (
                json!(["SKIFF Quest", "", "", true, true]),
                json!(["yes", "no"])
            ),
            "what a misread line's record asks, says, holds back and rings, and what it offers"
        );
    }

    /// SKIFF, running, asking a question since 05:00 that offers `high`.
    fn skiff_asks() -> Vec<Value> {
        served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "question", "since": "2026-11-13T05:00:00Z",
                "ask": {"choices": [{"value": "high"}]}}),
        )])
    }

    /// A thing a session asks beside its first is served with the
    /// answers it offers, and the shell takes those as a way to act on
    /// it from here; but an answer was looked for among the first's
    /// alone, so one naming the thing beside was refused as asking
    /// something else, and the bell rang for a thing nothing here could
    /// answer (a council, 2026-12-12). An answer naming a want served
    /// beside the first is steered to it, held to the raising that
    /// thing says where it names one, and naming none where it names
    /// none; one naming no want, where more than one thing can be
    /// answered, is refused, as is one naming a want the session
    /// doesn't ask.
    #[test]
    fn an_answer_reaches_a_thing_asked_beside_the_first() {
        let question = json!({"id": "question@2026-12-12T01:06:10.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-12T01:06:10.000Z",
            "ask": {"choices": [{"value": "high"}], "raised": 4}});
        let held = json!({"id": "approval@2026-12-12T01:26:11.000Z", "kind": "approval",
            "said": "Allow bash?", "since": "2026-12-12T01:26:11.000Z",
            "ask": {"choices": [{"value": "yes"}, {"value": "no"}], "raised": 6}});
        let wants = served(&[asking_all(
            "SKIFF",
            &question,
            &[standing(&question, true), standing(&held, true)],
        )]);
        let answer = |want: Value, value: &str, raised: Value| {
            let said = json!({"ask": "answer", "address": "skiff", "value": value,
                "want": want, "raised": raised});
            answer_of(&said, &wants, 0)
                .expect("an answer")
                .map(|ask| ask["steer"].clone())
        };
        let steer = |want: &str, value: &str, raised: Value| {
            let mut steer = json!({"act": "answer", "want": want, "from": "joel",
                "at": "1970-01-01T00:00:00.000Z", "value": value});
            if !raised.is_null() {
                steer["raised"] = raised;
            }
            Ok(steer)
        };
        let other = || Err("SKIFF asks something else now".to_owned());
        let which = || {
            Err(
                "SKIFF asks more than one thing and the answer didn't say which it's \
                 for, so it wasn't sent: answer it in its session"
                    .to_owned(),
            )
        };
        assert_eq!(
            [
                answer(json!("approval@2026-12-12T01:26:11.000Z"), "yes", json!(6)),
                answer(
                    json!("approval@2026-12-12T01:26:11.000Z"),
                    "no",
                    json!(null)
                ),
                answer(json!("approval@2026-12-12T01:26:11.000Z"), "yes", json!(4)),
                answer(json!("question@2026-12-12T01:06:10.000Z"), "high", json!(4)),
                answer(json!(null), "high", json!(4)),
                answer(json!(""), "high", json!(6)),
                answer(json!(3), "high", json!(null)),
                answer(
                    json!("blocked@2026-12-12T01:30:00.000Z"),
                    "yes",
                    json!(null)
                ),
            ],
            [
                steer("approval@2026-12-12T01:26:11.000Z", "yes", json!(6)),
                steer("approval@2026-12-12T01:26:11.000Z", "no", json!(null)),
                other(),
                steer("question@2026-12-12T01:06:10.000Z", "high", json!(4)),
                which(),
                which(),
                which(),
                other(),
            ],
            "what is steered for an answer naming the thing beside at its raising, at \
             none, and at the first's; naming the first; naming no want, an empty one \
             and one that's no words; and naming a want the session doesn't ask"
        );
        let stuck = json!({"id": "blocked@2026-12-12T01:30:00.000Z", "kind": "blocked",
            "said": "no road on", "since": "2026-12-12T01:30:00.000Z"});
        let beside_none = served(&[asking_all(
            "KELP",
            &question,
            &[standing(&question, true), standing(&stuck, true)],
        )]);
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "KELP", "value": "high"}),
                &beside_none,
                0
            )
            .and_then(Result::ok)
            .map(|ask| ask["steer"]["want"].clone()),
            Some(json!("question@2026-12-12T01:06:10.000Z")),
            "the want steered to by an answer naming none, where the thing beside the \
             first offers no answers"
        );
    }

    /// A presence lists what it has standing, and each thing of Joel's
    /// there is served beside the first. Nothing bounded how many, so
    /// one presence could list any number, each weighed at every making
    /// and each rung for by the shell (a council, 2026-12-12): eight are
    /// served, the first the list says. One the list says twice is
    /// served once, and the list's own order is kept, which the harness
    /// writes oldest first. One that says no time it began has no want
    /// to be told by, so who it is tells it from the first and from one
    /// served already.
    #[test]
    fn what_is_served_beside_the_first_is_bounded_and_said_once() {
        let question = json!({"id": "question@2026-12-12T01:06:10.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-12T01:06:10.000Z"});
        let beside = |at: u32| {
            standing(
                &json!({"id": format!("approval-{at}"), "kind": "approval",
                "said": format!("Look {at}"), "since": format!("2026-12-12T02:{at:02}:00.000Z")}),
                true,
            )
        };
        let names = |all: &[Value]| -> Vec<String> {
            let wants = served(&[asking_all("SKIFF", &question, all)]);
            wants[0]["also"]
                .as_array()
                .expect("a list")
                .iter()
                .map(|one| one["known"].as_str().unwrap_or("").to_owned())
                .collect()
        };
        let twice = [beside(5), standing(&question, true), beside(3), beside(5)];
        assert_eq!(
            names(&twice),
            ["SKIFF approval-5", "SKIFF approval-3"],
            "who is served beside the first where the list says one twice and a newer \
             ahead of an older: each once, in the list's order"
        );
        let many: Vec<Value> = (1..=11).map(beside).collect();
        assert_eq!(
            names(&many),
            (1..=8)
                .map(|at| format!("SKIFF approval-{at}"))
                .collect::<Vec<_>>(),
            "who is served beside the first of eleven listed: the first eight"
        );
        let timeless = json!({"kind": "question", "said": "which tide?"});
        let look = standing(&json!({"kind": "approval", "said": "Look"}), true);
        let wants = served(&[asking_all(
            "SKIFF",
            &timeless,
            &[standing(&timeless, true), look.clone(), look],
        )]);
        assert_eq!(
            wants[0]["also"]
                .as_array()
                .expect("a list")
                .iter()
                .map(|one| &one["known"])
                .collect::<Vec<_>>(),
            ["SKIFF approval Look"],
            "who is served beside a first that says no time it began, where the list \
             says the first again and another, timeless too, twice: the other, once"
        );
    }

    /// What SKIFF is served beside its first, by who each is, and what
    /// an answer to it naming `want` at `raised` comes to, where its
    /// presence leads with `lead` and lists `listed` as standing.
    fn beside_and_answered(
        lead: &Value,
        listed: &[Value],
        (want, raised): (&str, u64),
    ) -> (Vec<String>, Option<Value>) {
        let wants = served(&[asking_all("SKIFF", lead, listed)]);
        let beside = wants[0]["also"].as_array().expect("a list").iter();
        let said = json!({"ask": "answer", "address": "SKIFF", "value": "yes",
            "want": want, "raised": raised});
        (
            beside
                .map(|one| one["known"].as_str().unwrap_or("").to_owned())
                .collect(),
            answer_of(&said, &wants, 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["raised"].clone()),
        )
    }

    /// A thing beside the first is told from the first by who it is,
    /// its session's address and the id its presence says, but an
    /// answer finds a thing by its want, its kind and when it began.
    /// So an entry listed under another id with the first's kind and
    /// start was served beside the first and took the answers meant for
    /// it: an answer to the first was held to the other's raising and
    /// refused for as long as that entry stood (a council, 2026-12-12).
    /// A session holds one want of a kind, so one want is served once:
    /// the first, or the first the list says.
    #[test]
    fn one_want_is_served_once_and_answered_as_itself() {
        let lead = json!({"id": "question@2026-12-12T01:06:10.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-12T01:06:10.000Z",
            "ask": {"choices": [{"value": "yes"}], "raised": 4}});
        let twin = |id: Value, since: &str, said: &str| {
            standing(
                &json!({"id": id, "kind": "question", "said": said, "since": since,
                    "ask": {"choices": [{"value": "yes"}], "raised": 9}}),
                true,
            )
        };
        let first = ("question@2026-12-12T01:06:10.000Z", 4);
        for (what, other) in [
            (
                "another id",
                twin(json!("q2"), "2026-12-12T01:06:10.000Z", "which tide?"),
            ),
            (
                "no id and its start spelt otherwise",
                twin(json!(null), "2026-12-12T01:06:10Z", "which tide?"),
            ),
            (
                "its own id and other words",
                twin(json!(lead["id"]), "2026-12-12T01:06:10.000Z", "which?"),
            ),
        ] {
            assert_eq!(
                beside_and_answered(&lead, &[standing(&lead, true), other], first),
                (Vec::new(), Some(json!(4))),
                "who is served beside the first, and the raising an answer to the first \
                 is steered with, where its want is listed again under {what}"
            );
        }
        let look = |raised: u64| {
            standing(
                &json!({"id": "approval@2026-12-12T01:26:11.000Z", "kind": "approval",
                    "said": format!("Look {raised}"), "since": "2026-12-12T01:26:11.000Z",
                    "ask": {"choices": [{"value": "yes"}], "raised": raised}}),
                true,
            )
        };
        let looks = [standing(&lead, true), look(6), look(7)];
        let named = "approval@2026-12-12T01:26:11.000Z";
        assert_eq!(
            [
                beside_and_answered(&lead, &looks, (named, 6)),
                beside_and_answered(&lead, &looks, (named, 7)),
            ],
            [Some(json!(6)), None].map(|steered| (
                vec!["SKIFF approval@2026-12-12T01:26:11.000Z raised:6".to_owned()],
                steered
            )),
            "who is served beside the first of two raisings listed under one want, and \
             what an answer naming each is steered with: the first listed alone"
        );
    }

    /// The answer path's other roads (a council, 2026-12-12): a first
    /// that offers nothing with a thing beside that does, the shape
    /// the path was written for; and a thing only another session
    /// serves beside its first.
    #[test]
    fn an_answer_finds_its_thing_in_its_own_session_alone() {
        let stuck = json!({"id": "blocked@2026-12-12T01:00:00.000Z", "kind": "blocked",
            "said": "no road on", "since": "2026-12-12T01:00:00.000Z"});
        let held = json!({"id": "approval@2026-12-12T01:26:11.000Z", "kind": "approval",
            "said": "Allow bash?", "since": "2026-12-12T01:26:11.000Z",
            "ask": {"choices": [{"value": "yes"}], "raised": 6}});
        let asks = json!({"id": "question@2026-12-12T02:00:00.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-12T02:00:00.000Z",
            "ask": {"choices": [{"value": "yes"}]}});
        let wants = served(&[
            asking_all(
                "SKIFF",
                &stuck,
                &[standing(&stuck, true), standing(&held, true)],
            ),
            asking("KELP", "running", &asks),
        ]);
        let answer = |address: &str, want: Value| {
            let said = json!({"ask": "answer", "address": address, "value": "yes",
                "want": want, "raised": 6});
            answer_of(&said, &wants, 0)
                .expect("an answer")
                .map(|ask| ask["steer"]["want"].clone())
        };
        assert_eq!(
            [
                answer("SKIFF", json!("approval@2026-12-12T01:26:11.000Z")),
                answer("SKIFF", json!(null)),
                answer("KELP", json!("approval@2026-12-12T01:26:11.000Z")),
            ],
            [
                Ok(json!("approval@2026-12-12T01:26:11.000Z")),
                Err(
                    "SKIFF asks more than one thing and the answer didn't say which it's \
                     for, so it wasn't sent: answer it in its session"
                        .to_owned()
                ),
                Err("KELP asks something else now".to_owned()),
            ],
            "what an answer comes to where the first offers nothing and it names the \
             thing beside, and names none; and where it names a thing another session \
             serves beside its first"
        );
    }

    #[test]
    fn an_answer_is_steered_to_the_want_its_session_asks() {
        let wants = skiff_asks();
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "skiff", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Ok(
                json!({"ask": "steer", "address": "SKIFF", "steer": {"act": "answer",
                "want": "question@2026-11-13T05:00:00.000Z", "from": "joel",
                "at": "1970-01-01T00:00:00.000Z", "value": "high"}})
            )),
            "by its address, whatever its case, the want's id found here"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "other": " both ",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            )
            .and_then(Result::ok)
            .map(|ask| ask["steer"]["other"].clone()),
            Some(json!("both")),
            "Joel's own words, trimmed"
        );
        assert!(
            matches!(
                answer_of(
                    &json!({"ask": "answer", "address": "BUOY", "value": "x",
                        "want": "question@2026-11-13T05:00:00.000Z"}),
                    &wants,
                    0
                ),
                Some(Err(_))
            ),
            "a session asking nothing is refused"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "\u{17f}kiff", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err(
                "answer names \"\\u{17f}kiff\", which has no address's shape, so it's for no \
                 session"
                    .to_owned()
            )),
            "as is one asked by a long s, which only Unicode's capitals read as SKIFF"
        );
        let mut odd = skiff_asks();
        odd[0]["address"] = json!("\u{17f}kiff");
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &odd,
                0
            ),
            Some(Err("SKIFF asks Joel nothing he can answer here".to_owned())),
            "nor is a want served at a long s the one SKIFF is asked for"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err("an answer needs a value or Joel's own words".to_owned())),
            "an answer with no words is refused"
        );
        assert_eq!(
            answer_of(&json!({"ask": "talk"}), &wants, 0),
            None,
            "another ask is none of this"
        );
    }

    /// His answer to what a session asks is kept only while the record
    /// held of it says its session unheard, and is held to the ask as
    /// a steered one is: steered at a session nothing hears, the node
    /// refused it and his words were lost (kept.rs).
    #[test]
    fn an_answer_is_kept_only_for_an_ask_whose_session_is_unheard() {
        let want = "question@2026-11-13T05:00:00.000Z";
        let said = |value: Value| {
            json!({"ask": "answer", "address": "skiff", "value": value, "want": want,
                "talk": "answer-1796800000000-1"})
        };
        let heard = Wants::default();
        let _ = heard.hold(skiff_asks().iter(), 0);
        assert_eq!(
            heard.kept_answer(&said(json!("high")), 0),
            None,
            "an answer to a session that is heard was kept, not steered"
        );
        let mut unheard = skiff_asks();
        unheard[0]["unheard"] = json!(true);
        let held = Wants::default();
        let _ = held.hold(unheard.iter(), 0);
        assert_eq!(
            held.kept_answer(&said(json!("high")), 0),
            Some(Ok((
                "SKIFF".to_owned(),
                json!({"want": want, "value": "high"})
            ))),
            "his answer to an ask whose session is unheard wasn't kept as the want and \
             the value he chose, by its address in capitals"
        );
        assert_eq!(
            held.kept_answer(&said(json!("")), 0),
            Some(Err("an answer needs a value or Joel's own words".to_owned())),
            "an answer with no words was kept for an unheard session"
        );
        let other = json!({"ask": "answer", "address": "SKIFF", "value": "high",
            "want": "approval@2026-11-13T05:00:00.000Z"});
        assert_eq!(
            held.kept_answer(&other, 0),
            Some(Err("SKIFF asks something else now".to_owned())),
            "an answer naming another want than the one kept was kept all the same"
        );
        assert_eq!(
            held.kept_answer(&json!({"ask": "not-now", "address": "SKIFF"}), 0),
            None,
            "another ask of an unheard session was read as an answer"
        );
    }

    /// What an unheard record serves first since he answered its first
    /// (kept.rs's `moved_up`) takes his answer as that first did, and
    /// so does a thing it says beside its first: what is kept holds an
    /// answer for each thing a session asks.
    #[test]
    fn an_answer_to_one_moved_up_or_beside_while_unheard_is_kept() {
        let want = "question@2026-11-13T05:00:00.000Z";
        let mut unheard = skiff_asks();
        unheard[0]["unheard"] = json!(true);
        unheard[0]["movedUp"] = json!(true);
        let held = Wants::default();
        let _ = held.hold(unheard.iter(), 0);
        let said = json!({"ask": "answer", "address": "SKIFF", "value": "high", "want": want});
        let mut two = skiff_asks();
        two[0]["unheard"] = json!(true);
        let other = "question@2026-11-13T05:00:09.000Z";
        two[0]["also"] = json!([{"wants": "question", "since": "2026-11-13T05:00:09.000Z",
            "answers": {"want": other, "raised": 1, "choices": [{"value": "low"}]}}]);
        let both = Wants::default();
        let _ = both.hold(two.iter(), 0);
        let beside = json!({"ask": "answer", "address": "SKIFF", "value": "low", "want": other});
        assert_eq!(
            (held.kept_answer(&said, 0), both.kept_answer(&beside, 0)),
            (
                Some(Ok((
                    "SKIFF".to_owned(),
                    json!({"want": want, "value": "high"})
                ))),
                Some(Ok((
                    "SKIFF".to_owned(),
                    json!({"want": other, "value": "low"})
                )))
            ),
            "an answer to what an unheard record serves moved up, and to a thing it says \
             beside its first, as each is kept"
        );
    }

    /// A line that offers no answers is served taking his own words
    /// while its session is unheard (kept.rs's `standing`): his words
    /// to it are kept, and a value is not, nothing having been offered
    /// to choose.
    #[test]
    fn an_unheard_line_keeps_his_own_words_and_no_value() {
        let want = "question@2026-11-13T05:00:00.000Z";
        let mut unheard = skiff_asks();
        unheard[0]["unheard"] = json!(true);
        unheard[0]["answers"] = json!({"want": want, "choices": [], "own": true});
        let held = Wants::default();
        let _ = held.hold(unheard.iter(), 0);
        let said = |field: &str| {
            let mut said = json!({"ask": "answer", "address": "SKIFF", "want": want});
            said[field] = json!("the blue key");
            said
        };
        assert_eq!(
            held.kept_answer(&said("other"), 0),
            Some(Ok((
                "SKIFF".to_owned(),
                json!({"want": want, "other": "the blue key"})
            ))),
            "his own words to an unheard line that offers no answers weren't kept"
        );
        // Words naming the raising their row drew are kept as any are: a row
        // drawn while its session was heard names one (own_words.rs), and
        // one beside choices may name a raising the ask counts no more.
        let mut counted = said("other");
        counted["raised"] = json!(2);
        let mut listed = skiff_raised(&json!(3));
        listed[0]["unheard"] = json!(true);
        let beside = Wants::default();
        let _ = beside.hold(listed.iter(), 0);
        for wants in [&held, &beside] {
            assert_eq!(
                wants.kept_answer(&counted, 0),
                Some(Ok((
                    "SKIFF".to_owned(),
                    json!({"want": want, "other": "the blue key"})
                ))),
                "his words naming a raising weren't kept, or were kept naming it"
            );
        }
        assert_eq!(
            held.kept_answer(&said("value"), 0),
            Some(Err(
                "SKIFF offers no answers to choose from, so only Joel's own words are kept \
                 for it"
                    .to_owned()
            )),
            "a value was kept for a line that offered none to choose"
        );
    }

    #[test]
    fn an_answer_naming_no_want_answers_what_its_session_asks_now() {
        let wants = skiff_asks();
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high"}),
                &wants,
                0
            ),
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            "one naming no want answers what it asks now, as a shell before a switch names none"
        );
        for named in [json!(""), json!(null), json!(3)] {
            assert_eq!(
                answer_of(
                    &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                        "want": named}),
                    &wants,
                    0
                ),
                answer_of(
                    &json!({"ask": "answer", "address": "SKIFF", "value": "high"}),
                    &wants,
                    0
                ),
                "a want of {named} is one naming none"
            );
        }
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            )
            .and_then(Result::ok)
            .map(|ask| ask["steer"]["want"].clone()),
            Some(json!("question@2026-11-13T05:00:00.000Z")),
            "one naming the want it asks is steered to it"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T04:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err("SKIFF asks something else now".to_owned())),
            "one naming a want it no longer asks is refused"
        );
    }

    /// SKIFF asking as `skiff_asks` has it, its ask the raising counted `raised`.
    fn skiff_raised(raised: &Value) -> Vec<Value> {
        served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "question", "since": "2026-11-13T05:00:00Z",
                "ask": {"choices": [{"value": "high"}], "raised": raised}}),
        )])
    }

    #[test]
    fn an_answer_names_the_raising_he_was_shown() {
        let named = |raised: Value| {
            json!({"ask": "answer", "address": "SKIFF", "value": "high",
                "want": "question@2026-11-13T05:00:00.000Z", "raised": raised})
        };
        let counted = skiff_raised(&json!(1_796_800_000_007_u64));
        assert_eq!(
            counted[0]["answers"]["raised"],
            json!(1_796_800_000_007_u64),
            "a want says the count of its raising with its answers"
        );
        let uncounted = [
            json!("7"),
            json!(-1),
            json!(1.5),
            json!(0),
            json!(RAISED_MOST + 1),
        ];
        for none in uncounted {
            assert_eq!(
                skiff_raised(&none)[0]["answers"].get("raised"),
                None,
                "a raising of {none} is none, so its answers say none"
            );
            assert_eq!(
                answer_of(&named(none.clone()), &counted, 0),
                Some(Err(
                    "the answer to SKIFF named a raising that's no count, so it wasn't sent"
                        .to_owned()
                )),
                "an answer naming {none} is refused, never sent on with no count"
            );
        }
        assert_eq!(
            skiff_raised(&json!(null))[0]["answers"].get("raised"),
            None,
            "a want saying no raising says none with its answers"
        );
        assert_eq!(
            answer_of(&named(json!(null)), &counted, 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("raised").cloned()),
            Some(None),
            "an answer naming no raising was steered naming one, which only its asker \
             can say he was shown"
        );
        assert_eq!(
            answer_of(&named(json!(null)), &skiff_asks(), 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("raised").cloned()),
            Some(None),
            "and with none where its ask says none"
        );
        let handed = |record: &[Value]| {
            handed_of(&named(json!(null)), &record[0], 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("raised").cloned())
        };
        assert_eq!(
            (handed(&counted), handed(&skiff_asks())),
            (Some(Some(json!(1_796_800_000_007_u64))), Some(None)),
            "an answer the daemon kept wasn't handed with the count the ask it is kept \
             for says, or was handed one where that ask says none"
        );
        assert_eq!(
            handed_of(&named(json!(1_796_800_000_006_u64)), &counted[0], 0),
            Some(Err("SKIFF asks something else now".to_owned())),
            "one handed naming a raising since replaced wasn't refused as one pressed is"
        );
        assert_eq!(
            answer_of(&named(json!(1_796_800_000_007_u64)), &counted, 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["raised"].clone()),
            Some(json!(1_796_800_000_007_u64)),
            "one naming the raising it asks is steered with it"
        );
        assert_eq!(
            answer_of(&named(json!(1_796_800_000_006_u64)), &counted, 0),
            Some(Err("SKIFF asks something else now".to_owned())),
            "one naming a raising since replaced under the same id is refused"
        );
        assert_eq!(
            answer_of(&named(json!(7)), &skiff_asks(), 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["raised"].clone()),
            Some(json!(7)),
            "one naming a raising its want no longer counts is the session's to refuse"
        );
    }

    #[test]
    fn an_answer_names_the_talk_its_session_says_how_it_went_on() {
        // The ask's own id is the one its reply is told by, never the talk's.
        let named = |talk: Value| {
            json!({"ask": "answer", "id": "ask-7", "address": "SKIFF", "value": "high",
                "talk": talk})
        };
        let steered = |id: Value| {
            answer_of(&named(id), &skiff_asks(), 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("id").cloned())
        };
        assert_eq!(
            steered(json!("answer-1796800000000-1")),
            Some(Some(json!("answer-1796800000000-1"))),
            "an answer naming its talk is steered with it"
        );
        assert_eq!(
            steered(json!(null)),
            Some(None),
            "one naming none is steered with none, as a shell before this sends it"
        );
        for other in [
            json!("talk-1796800000000-1"),
            json!("answer-a/b"),
            json!("answer-a.b_c"),
            json!(7),
        ] {
            assert_eq!(
                answer_of(&named(other.clone()), &skiff_asks(), 0),
                Some(Err(
                    "the answer to SKIFF named a talk that's no answer's, so it wasn't sent"
                        .to_owned()
                )),
                "an answer naming {other} as its talk is refused, never sent on"
            );
        }
    }
}
