//! What a rehearsal asks: made, kept, answered, owed and given by the
//! code that serves what the person is asked, and none of it his.
//!
//! A session started as a rehearsal proves the road an ask takes to
//! him (joels/rehearsed.rs). So its ask is made by the making his is
//! made by (`records`), kept by the keep his is kept by, over a file
//! of its own beside his (`FILE`, kept/apart.rs), and answered on the
//! road his answer takes (pressed.rs). What sets it apart is where it
//! ends: a record of a kind of its own (`KIND`) that bears the word
//! (`rehearsal: true`), which no watch of the shell's names, so no
//! list, count or bell of his holds it; and the journal, which says
//! what it would have served.
//!
//! The journal says a rehearsal's ask as it comes, at each change of
//! what it would serve and as it leaves (`moved`): its kind, since
//! when, what it offers, whether its session is heard, whether it is
//! put off, and the daemon's own word on the bell. Each line the keep
//! itself says of one goes out in a rehearsal's words too (the
//! crate's `rehearsal.rs`). None opens as a line of his does, so no
//! count of his day reads one, and each ends on what a rehearsal
//! shows: the daemon's serving, never the drawing or the bell.
//!
//! It is answered by a hand: a program that is no surface of his. An
//! answer to it from the launcher, a page or a portal is refused
//! (`answer`), and so is one whose sender can't be shown to be none
//! of those. A choice that bids of a post in his name is refused
//! too: nothing a rehearsal does is done in his name.
//!
//! An answer names a session by its address, and sessions of one
//! hypha share one, so an ask of his may stand under the address a
//! rehearsal's is held under. No answer of his is refused or taken
//! for a rehearsal standing beside it (`Asks::whose`): an answer is a
//! rehearsal's only where it can be none of his. One that names no
//! want while both stand, from a program that is no surface of his,
//! is refused and sent to neither.
//!
//! Where the two words of a rehearsal disagree, all its session asks
//! is his as any want is, and the journal says the disagreement once
//! while the daemon runs (`Rehearsals::weighs`).
//!
//! What it doesn't do, each known:
//! - An answer owed a rehearsal does not outlive a start of the
//!   daemon (kept/apart.rs).
//! - A rehearsal's ask can't be put off: Not Now finds only his.
//! - The node's taking of a hand's answer is read by the keep at the
//!   next turn that moves something, where his is read at the next.
//! - An answer that names no want, from a program that is no surface
//!   of his, sent while no ask of his stands under its address, is
//!   taken as the rehearsal's, where it was refused as answering
//!   nothing: a program that names its want never meets it.
//! - A program's answer that names no want is refused while both
//!   stand under its address, though it was meant for what he is
//!   asked: it is sent again naming its want.

use std::collections::{BTreeSet, HashMap};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::PoisonError;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use super::kept::{Give, Kept, quoted};
use super::{KIND_AT_MOST, PLACE, PutOff, SAID_FOR_MS, Said, Wants, pressed, whose};
use crate::address::{asked_by, capitals};
use crate::asker;
use crate::clock;
use crate::joels::rehearsed::{self as judged, Fault, Rehearsed, WORD};
use crate::peered::Presses;
use crate::rehearsal;
use crate::served::Served;
use crate::session::{Lives, Session};
use crate::sources::Heard;

/// The kind of the record a rehearsal's ask is served as: never a
/// want, so nothing that lists what he is asked reads it.
pub const KIND: &str = "rehearsal-want";

/// The file beside the keep's own (`kept::FILE`) that keeps what
/// rehearsals ask, so no count of that file holds one, and a daemon
/// from before this kind never reads one as his.
pub const FILE: &str = "wants-rehearsed.json";

/// The most disagreements said while the daemon runs, each once.
const FAULTS_AT_MOST: usize = 64;

/// A record per session whose asks are a rehearsal's, as [`super::records`]
/// makes one per session asking him, at `now_ms`: the same making,
/// each then a record of this kind, keyed by it and bearing the word.
/// None can be put off, so each is made as one never was.
#[must_use]
pub fn records(sessions: &[Session], now_ms: u128) -> Vec<Value> {
    let marked = |one: &Session| judged::of(one.0) == Rehearsed::Marked;
    let mut made = super::made(sessions, marked, (&PutOff::default(), now_ms));
    for record in &mut made {
        let address = record["address"].as_str().unwrap_or("").to_owned();
        record["key"] = json!(format!("{KIND}:{PLACE}:{address}"));
        record["kind"] = json!(KIND);
        record[WORD] = json!(true);
    }
    made
}

/// The daemon's own word on the bell for a `record` served: that it
/// rings, or why it rings for nothing.
fn bell(record: &Value) -> &'static str {
    let kind = record["wants"].as_str().unwrap_or("");
    if record["rings"] == true {
        "rings"
    } else if record["putOff"] == true {
        "no ring, being put off"
    } else if record["unheard"] == true {
        "no ring, its session being unheard"
    } else if kind == "question" {
        "no ring, having rung before"
    } else {
        "no ring, a run that ended blocked ringing for nothing"
    }
}

/// What a `record` would serve, were it his: its kind, since when,
/// what it offers, whether its session is heard, whether it is put
/// off, what stands beside it and the bell. Its kind and its start
/// are its session's own words, so the kind is said only where it is
/// a short plain word and the start on one line.
fn would_serve(record: &Value) -> String {
    let plain = |kind: &&str| {
        (1..=KIND_AT_MOST).contains(&kind.len())
            && kind
                .bytes()
                .all(|one| one.is_ascii_lowercase() || one == b'-')
    };
    let kind = record["wants"].as_str().filter(plain).unwrap_or("a want");
    let since = quoted(record["since"].as_str().unwrap_or(""));
    let answers = &record["answers"];
    let choices = answers["choices"].as_array().map_or(0, Vec::len);
    let offers = match (choices, answers["own"] == true) {
        (0, true) => "taking the person's words".to_owned(),
        (0, false) => "offering no answer".to_owned(),
        (1, false) => "offering 1 answer".to_owned(),
        (1, true) => "offering 1 answer and taking the person's words".to_owned(),
        (many, false) => format!("offering {many} answers"),
        (many, true) => format!("offering {many} answers and taking the person's words"),
    };
    let heard = if record["unheard"] == true {
        "its session unheard"
    } else {
        "its session heard"
    };
    let off = if record["putOff"] == true {
        "put off"
    } else {
        "not put off"
    };
    let beside = record["also"].as_array().map_or(0, Vec::len);
    let more = if beside == 0 {
        String::new()
    } else {
        format!(", {beside} more beside it")
    };
    format!(
        "({kind}) since {since}, {offers}, {heard}, {off}{more}; the bell: {}",
        bell(record)
    )
}

/// `line`, of the session at `address`, where one is still given this
/// hour (`Said::given`), else the line that says no more will be, the
/// once it is said, in a rehearsal's words. The hours turn here as
/// they do where his lines are counted (`Said::reached`).
fn bounded(said: &mut Said, address: &str, line: String, now_ms: i64) -> Vec<String> {
    let near = |at: i64| (now_ms - at).abs() < SAID_FOR_MS;
    said.lines.retain(|_, (hour, _)| near(*hour));
    if !near(said.all.0) {
        said.all = (now_ms, 0);
    }
    match said.given(address, now_ms) {
        Ok(()) => vec![line],
        Err(no_more) => no_more
            .map(|line| rehearsal::during(|| rehearsal::worded(&line)))
            .into_iter()
            .collect(),
    }
}

/// The journal's lines of what moved from the records `before` to
/// those `held` now, each a rehearsal's ask: one that came, with what
/// it would serve; one that would serve otherwise, saying whether its
/// start was kept or moved; and one served no more, saying whether an
/// answer to it is held (its `known` among `answered`). Each change
/// is read from the records the real making and keep made, so a line
/// shows the road his own ask takes. Bounded as his lines are
/// (`bounded`).
pub(super) fn moved(
    said: &mut Said,
    (before, held): (&[Value], &[Value]),
    answered: &[String],
    now_ms: i64,
) -> Vec<String> {
    let address = |record: &Value| record["address"].as_str().unwrap_or("").to_owned();
    let among = |records: &[Value], at: &str| -> Option<Value> {
        records.iter().find(|one| address(one) == at).cloned()
    };
    let mut lines = Vec::new();
    for record in held {
        let at = address(record);
        let now = would_serve(record);
        let line = match among(before, &at) {
            None => Some(format!(
                "a rehearsal's want of {} arrived: it would serve as {now}",
                whose(&at)
            )),
            Some(was) if would_serve(&was) == now => None,
            Some(was) => {
                let since = if was["since"] == record["since"] {
                    "kept".to_owned()
                } else {
                    format!("moved from {}", quoted(was["since"].as_str().unwrap_or("")))
                };
                Some(format!(
                    "a rehearsal's want of {} changed, its since {since}: it would serve as \
                     {now}, where it served as {}",
                    whose(&at),
                    would_serve(&was)
                ))
            }
        };
        let line = line.map(|line| rehearsal::sentence(&line));
        lines.extend(
            line.into_iter()
                .flat_map(|line| bounded(said, &at, line, now_ms)),
        );
    }
    for was in before {
        let at = address(was);
        if among(held, &at).is_some() {
            continue;
        }
        let named = was["known"].as_str().unwrap_or("");
        let answer = if answered.iter().any(|known| known == named) {
            "an answer to it held"
        } else {
            "no answer to it held"
        };
        let line = format!(
            "a rehearsal's want of {} is served no more, {answer}: it served as {}",
            whose(&at),
            would_serve(was)
        );
        lines.extend(bounded(said, &at, rehearsal::sentence(&line), now_ms));
    }
    lines
}

/// The refusal of an answer that picks a choice bidding of a post in
/// the person's name (`bid`), while a rehearsal's ask is weighed:
/// nothing a rehearsal does is done in his name, so the node is never
/// asked to keep the bidding. It ends on the answer that is taken.
/// None for any other answer, and while no rehearsal is weighed.
pub(super) fn unbid(bid: Option<&Result<Value, Value>>) -> Option<Value> {
    (rehearsal::on() && bid.is_some()).then(|| {
        json!({"error": {"code": "refused", "message": "a rehearsal's answer bids \
            nothing of a post in the person's name, so it wasn't sent: answer it with a \
            choice that posts nothing"}})
    })
}

/// Whether what asked is a hand: a program shown to be no surface of
/// the person's, by what each proof made of its connection, the
/// shell's, the sites' server's and a portal's (asker.rs). Or why not:
/// which surface it is, or what kept it from being shown to be none,
/// since only a hand proved one answers a rehearsal.
fn a_hand(proofs: [Result<(), String>; 3]) -> Result<(), String> {
    let none = [asker::REFUSED, asker::NOT_THE_SITES, asker::UNPROVED];
    let surfaces = ["the launcher", "a page", "a portal"];
    for ((proved, none), surface) in proofs.into_iter().zip(none).zip(surfaces) {
        match proved {
            Ok(()) => return Err(format!("this came from {surface}")),
            Err(why) if why == none => {}
            Err(why) => {
                return Err(format!(
                    "its sender couldn't be shown to be none of the person's surfaces ({})",
                    quoted(&why)
                ));
            }
        }
    }
    Ok(())
}

/// The asks an answer is told apart by: what rehearsals ask and what
/// the person is asked, each as the daemon holds it served.
#[derive(Clone, Default)]
pub struct Asks {
    /// What rehearsals ask.
    pub theirs: Wants,
    /// What the person is asked.
    pub his: Wants,
}

impl Asks {
    /// What rehearsals ask, `theirs`, beside what he is asked, `his`.
    #[must_use]
    pub fn of(theirs: Wants, his: Wants) -> Self {
        Self { theirs, his }
    }

    /// Whose the answer `said` to `address`, in capitals, is. One that
    /// names a want goes by its id: his
    /// wherever an ask of his under that address offers it, the same
    /// id on both being his, and the rehearsal's only where its ask
    /// alone does. One that names none is his wherever an ask of his
    /// is held under that address, served or kept, and the
    /// rehearsal's only where none is: with both held there it is
    /// his from a surface of his and nobody's from a program
    /// (`answered`). A press of his on a row of his own was refused
    /// as a rehearsal's while both stood, by the address alone (a
    /// reading of the head that first kept them apart, 2026-12-18).
    fn whose(&self, said: &Value, address: &str) -> Whose {
        let Some(named) = said["want"].as_str().filter(|named| !named.is_empty()) else {
            let held = |wants: &Wants| wants.asks_under(address);
            return match (held(&self.theirs), held(&self.his)) {
                (false, _) => Whose::His,
                (true, false) => Whose::Theirs,
                (true, true) => Whose::Unsaid,
            };
        };
        let offer = |wants| offers(wants, address, named);
        if offer(&self.theirs) && !offer(&self.his) {
            Whose::Theirs
        } else {
            Whose::His
        }
    }
}

/// Whose an answer is, by the want it names and the asks held under
/// its address.
enum Whose {
    /// The person's, on the road his answers take.
    His,
    /// A rehearsal's, from a hand alone.
    Theirs,
    /// Told by nothing it says: it names no want, and a rehearsal's
    /// ask and an ask of his both stand under its address.
    Unsaid,
}

/// Whether an ask `wants` hold under `address`, in capitals, offers
/// answers to the want `named`: its first, or one beside it.
fn offers(wants: &Wants, address: &str, named: &str) -> bool {
    let held = wants.0.lock().unwrap_or_else(PoisonError::into_inner);
    let named = json!(named);
    let under = |one: &&Value| one["address"].as_str().map(capitals).as_deref() == Some(address);
    let mut asks = held.records.iter().filter(under);
    asks.any(|one| super::offered(one, &named)["want"] == named)
}

/// What the daemon answers the answer `said`, sent over `stream`,
/// where it is to what a rehearsal asks, held among the `presses`,
/// now: refused unless what asked is a hand (`a_hand`, of what the
/// three proofs the presses are told surfaces by make of the
/// connection, asked only of such an answer), and else taken on the
/// road his own answer takes (`pressed::answer`), steered through
/// the node at `node` naming no surface, the loop `told` what it is
/// to keep. The journal says each in one line, bounded as a
/// rehearsal's lines are: that a hand answered and no key of his,
/// and what became of it. An answer that says nothing of whose it is
/// (`Whose::Unsaid`) is refused where what asked is a hand, sent to
/// neither, and the journal says so: passed to his road, a program's
/// words reached a real session as his answer, which nothing undoes
/// (a ruling of 2026-12-18). None for any other ask, and for an
/// answer that is his to answer (`Asks::whose`), as one saying
/// nothing of whose it is that no proof shows to be a hand's is: no
/// answer of his is refused.
pub fn answer(
    presses: &Presses,
    said: &Value,
    stream: &UnixStream,
    (node, told): (Option<&Path>, &mpsc::Sender<Heard>),
) -> Option<Value> {
    let by = || [presses.shell, presses.sites, presses.portal].map(|proof| proof(stream));
    let on = (node, told, clock::now_ms());
    let (answer, lines) = answered(&presses.rehearsals, said, on, by)?;
    for line in lines {
        eprintln!("{line}");
    }
    Some(answer)
}

/// What [`answer`] answers at `now`, of what `by` makes of the
/// connection, with the journal's lines of it.
fn answered(
    asks: &Asks,
    said: &Value,
    (node, told, now): (Option<&Path>, &mpsc::Sender<Heard>, u128),
    by: impl FnOnce() -> [Result<(), String>; 3],
) -> Option<(Value, Vec<String>)> {
    if said["ask"] != "answer" {
        return None;
    }
    let address = asked_by("answer", &said["address"]).ok()?;
    let whose = asks.whose(said, &address);
    if matches!(whose, Whose::His) {
        return None;
    }
    let wants = &asks.theirs;
    let at = i64::try_from(now).unwrap_or(0);
    let date = clock::text_of(at);
    let refused = |message: String| json!({"error": {"code": "refused", "message": message}});
    let hand = a_hand(by());
    // Each refusal ends on what does answer one, as each refusal of
    // an answer of his ends on the way that works.
    let (answer, how) = if matches!(whose, Whose::Unsaid) {
        hand.ok()?;
        let message = format!(
            "a rehearsal's want and a want of the person's both stand under {address}, and \
             this answer from a program names neither, so it wasn't sent: answer it naming \
             its want"
        );
        let how = "stood beside a want of the person's, and a program's answer naming \
                   neither was refused, sent to neither";
        (refused(message), how.to_owned())
    } else if let Err(why) = hand {
        let message = format!(
            "a rehearsal's want is answered by a hand alone, and {why}, so it wasn't sent: \
             answer it from a program that is no launcher, page or portal of the person's"
        );
        (refused(message), format!("was answered and refused: {why}"))
    } else {
        let on = (now, None);
        let answer = rehearsal::during(|| pressed::answer(wants, said, node, on, told))?;
        let became = if answer.get("kept").is_some() {
            format!("its answer is kept for its session from {date}")
        } else if let Some(error) = answer.get("error") {
            let why = error["message"].as_str().unwrap_or("");
            format!("it was refused: {}", quoted(why))
        } else {
            format!("its answer was steered to its session at {date}")
        };
        let how = format!("was answered by a hand, no key of the person's: {became}");
        (answer, how)
    };
    let line = rehearsal::sentence(&format!("a rehearsal's want of {address} {how}"));
    let mut held = wants.0.lock().unwrap_or_else(PoisonError::into_inner);
    let lines = bounded(&mut held.said, &address, line, at);
    Some((answer, lines))
}

/// What rehearsals ask, kept: the keep his asks are kept by, over a
/// file of its own, with who asked each (sources.rs's `want_askers`)
/// and the disagreements the journal was told of.
#[derive(Default)]
pub struct Rehearsals {
    /// Boxed, so what the loop holds of rehearsals is a few words.
    kept: Box<Kept>,
    askers: HashMap<String, Vec<String>>,
    faulted: BTreeSet<String>,
}

impl Rehearsals {
    /// What `path` keeps of what rehearsals asked (`Kept::read_apart`),
    /// each line of reading it said in a rehearsal's words.
    #[must_use]
    pub fn read(path: &Path) -> Self {
        let (kept, lines) = Kept::read_apart(path);
        rehearsal::during(|| lines.iter().for_each(|line| rehearsal::say(line)));
        Self {
            kept: Box::new(kept),
            ..Self::default()
        }
    }

    /// Puts this keep and who asked each of its asks in the place of
    /// `kept` and `askers`, and those in this one's: called again, it
    /// puts each back. So the one code that keeps what he is asked
    /// keeps what rehearsals ask, each in turn (sources.rs).
    pub fn stand_in(&mut self, kept: &mut Kept, askers: &mut HashMap<String, Vec<String>>) {
        std::mem::swap(&mut *self.kept, kept);
        std::mem::swap(&mut self.askers, askers);
    }

    /// Whether anything of a rehearsal's is to be kept now: a session
    /// among `sessions`, running or parked, asks as one, or an ask is
    /// kept still. With neither, the keep has nothing to weigh, and a
    /// turn spends nothing on it. Each disagreement found is said in
    /// the journal, once while the daemon runs.
    pub fn weighs<'a>(&mut self, sessions: impl Iterator<Item = Session<'a>>) -> bool {
        let (asks, lines) = self.weighed(sessions);
        for line in lines {
            eprintln!("{line}");
        }
        asks
    }

    /// What [`Self::weighs`] says, with the journal's lines of each
    /// disagreement found for the first time.
    fn weighed<'a>(&mut self, sessions: impl Iterator<Item = Session<'a>>) -> (bool, Vec<String>) {
        let mut asks = false;
        let mut lines = Vec::new();
        for one in sessions.filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked)) {
            match judged::of(one.0) {
                Rehearsed::No => {}
                Rehearsed::Marked => asks = true,
                Rehearsed::Faulted(fault) => lines.extend(self.faulted(one.address(), fault)),
            }
        }
        (asks || self.kept.records().next().is_some(), lines)
    }

    /// The journal's line of the disagreement `fault` over what the
    /// session at `address` asks, the first time it is found; and the
    /// line that no more are said, the once, past `FAULTS_AT_MOST`.
    fn faulted(&mut self, address: &str, fault: Fault) -> Option<String> {
        let named = format!("{address} {fault:?}");
        if self.faulted.len() > FAULTS_AT_MOST || self.faulted.contains(&named) {
            return None;
        }
        if self.faulted.len() == FAULTS_AT_MOST {
            let _ = self.faulted.insert(String::new());
            return Some(format!(
                "agents: says no more disagreements over a rehearsal while it runs, \
                 {FAULTS_AT_MOST} said"
            ));
        }
        let _ = self.faulted.insert(named);
        Some(format!(
            "agents: a disagreement over a rehearsal: what {} asks is served as any want, \
             since {}",
            whose(address),
            fault.said()
        ))
    }

    /// What is served of what rehearsals ask: the records `made` of
    /// those heard and each kept whose session is unheard, as the
    /// keep says what stands (`Kept::standing`). Never an answer that
    /// reached nobody, nor an ask said held: those are his kinds.
    #[must_use]
    pub fn served(&self, made: Vec<Value>) -> Vec<Value> {
        self.kept.standing(made)
    }

    /// The journal's lines as what is `served` is held from now on,
    /// at `now_ms`: what he is asked by `his` (`Wants::hold`), then
    /// what rehearsals ask by `theirs` (`Wants::hold_rehearsed`), one
    /// that left said with whether a hand's answer to it is kept here.
    #[must_use = "its lines are the journal's"]
    pub fn held(
        &self,
        (his, theirs): (&Wants, &Wants),
        served: &Served,
        now_ms: i64,
    ) -> Vec<String> {
        let mut lines = his.hold(served.but_landed(), now_ms);
        lines.extend(theirs.hold_rehearsed(served.but_landed(), &self.answered(), now_ms));
        lines
    }

    /// Who each ask kept that a hand answered is (`Kept::answered_names`).
    #[must_use]
    pub fn answered(&self) -> Vec<String> {
        self.kept.answered_names()
    }

    /// The answers to hand the node at `now_ms` (`Kept::to_give`).
    #[must_use]
    pub fn to_give(&self, now_ms: i64) -> Vec<Give> {
        self.kept.to_give(now_ms)
    }

    /// How long from `now_ms` until something kept is due
    /// (`Kept::wait`).
    #[must_use]
    pub fn wait(&self, now_ms: i64) -> Option<Duration> {
        self.kept.wait(now_ms)
    }
}

#[cfg(test)]
pub(crate) mod tests;
