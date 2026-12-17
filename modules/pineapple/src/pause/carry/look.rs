//! One look of the carrier as the daemon runs it every few seconds, and
//! the journal lines it makes: each stop given or not, told as [`Told`]
//! says, each machine left out of a stop on everything, each stop on
//! everything left alone a minute under a held lock, each line the
//! carrier tells aside from its gives ([`Carrier::take_aside`]), why the
//! machines couldn't all be listed, told as [`Unlisted`] says, what of
//! its notes the look couldn't go by (`unseen.rs`), rationed as that
//! is ([`Rations`]), and why
//! the waits couldn't be kept when that changes. It hands
//! its lines to the caller rather than printing them, and takes its clock
//! and its runs from the caller, so a case can step the clock between two
//! looks and see what each says, and when, and what each leaves on disk.
//!
//! Each look reads every stamp later than its clock as now, the journal's
//! and the carrier's alike, whether or not anything fails in it, and keeps
//! the waits before any lot runs, since its lots may run for minutes: a
//! restart within it then takes a wait up where it stood rather than
//! beginning it again, whether the step was seen at a restart or by a
//! carrier running. Why that keep failed is told before the lots too, so
//! the warning reaches the journal ahead of the restart it warns of, and
//! so is what of its notes the look can't go by: a give writes afresh a
//! note that read as none before it asks a machine, so a restart among
//! the lots would find nothing left to tell of. The
//! failures the lots meet are kept only once they have all answered, so a
//! restart among them still tries those machines again at once; they are
//! kept before any line about the lots is told, so a caller that stalls or
//! fails on a line can't keep them from disk. The early keep's line and
//! the notes' are the ones told ahead of the lots, so a caller stalled on
//! one holds back that look's gives: a warning that a restart now loses
//! the waits, or what a note named, is worth that.

use std::collections::BTreeMap;
use std::path::Path;

use super::{AGAIN_MOST_MS, Carried, Carrier, Gift, Here, Landed, Noted, left, unseen};
use crate::pause::tending::{TELL_AGAIN_MS, TELLS_AN_HOUR, spent_said};
use crate::pause::words::near;
use crate::pause::{Plan, Reached, Runs, one_line};

/// What a journal line tells where a line of why a give failed broke.
pub(super) const BROKE: &str = "; ";

/// The carrier as the daemon holds it from one look to the next, with
/// what the journal was last told.
#[derive(Default)]
pub struct Looking {
    carrier: Carrier,
    told: Told,
    unlisted: Unlisted,
    /// What of the carrier's notes a look couldn't go by, as told.
    unseen: Rations,
    /// Why the waits couldn't be kept, as last told; empty when they were.
    unkept: String,
}

impl Looking {
    /// Takes up the waits kept under `state`, as [`Carrier::kept`] does at
    /// `at`, and answers the journal line saying why they couldn't be read
    /// when they couldn't, when each machine a look reaches is tried
    /// at once: a look under a plan that reaches none tries none.
    #[must_use]
    pub fn kept(state: &Path, at: u64) -> (Self, Option<String>) {
        match Carrier::kept(state, at) {
            Ok(carrier) => (
                Self {
                    carrier,
                    ..Self::default()
                },
                None,
            ),
            Err(error) => (
                Self::default(),
                Some(format!(
                    "<4>couldn't read how long each machine waits to be given a stop again, \
                     so each a look reaches is tried at once: {error}"
                )),
            ),
        }
    }

    /// Gives the other machines, from `host`, the stops under `state` they
    /// lack at `at`, in milliseconds, handing `tell` each journal line the
    /// look makes: why the waits couldn't be kept, and what of its notes
    /// it can't go by, before the lots run, and the rest once they have
    /// answered and their waits are kept.
    pub fn look(
        &mut self,
        plan: &Plan,
        state: &Path,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
        tell: &mut dyn FnMut(String),
    ) {
        self.told.read_as_now(at);
        self.unlisted.0.read_as_now(at);
        self.unseen.read_as_now(at);
        self.carrier.read_as_now(at);
        if let Some(line) = self.keep_waits(state) {
            tell(line);
        }
        let seen = self.carrier.begin(plan, state, at);
        for (nth, why) in self.unseen.fresh(&seen.unseen, at) {
            tell(unseen::told(nth, &why));
        }
        let here = Here {
            plan,
            state,
            host,
            at,
        };
        let (gives, listing) = self.carrier.give(seen, here, runs);
        let unkept = self.keep_waits(state);
        for line in self.unlisted.tells(&listing, at) {
            tell(line);
        }
        // Told ahead of what was given: a machine left out of a stop
        // pressed here is asked it by the press's road in the same
        // look, which reads rightly only after why no copy was given.
        for one in self.carrier.take_left_out() {
            tell(one.line());
        }
        for line in self.carrier.take_aside() {
            tell(line);
        }
        // A machine let go is owed nothing of its stop, so what was
        // told of it failing there holds back no later line.
        for (machine, name) in self.carrier.take_let_go() {
            self.told.forget(&machine, &name);
        }
        for one in gives {
            if self.told.tells(&one, at) {
                let wait = self
                    .carrier
                    .again_in((&one.machine, one.realm.as_deref()), one.gift, &one.name)
                    .unwrap_or(0);
                tell(self.told.ending(&one, carried_line(&one, wait)));
            }
        }
        for one in self.carrier.take_passed_over() {
            tell(one.line());
        }
        if let Some(line) = unkept {
            tell(line);
        }
    }

    /// Keeps how long each machine waits under `state`, and answers why it
    /// couldn't when that differs from the reason last told.
    fn keep_waits(&mut self, state: &Path) -> Option<String> {
        let keeping = match self.carrier.keep(state) {
            Ok(()) => String::new(),
            Err(error) => error.to_string(),
        };
        let line = (!keeping.is_empty() && keeping != self.unkept).then(|| {
            format!(
                "<4>couldn't keep how long each machine waits, so a restart takes up the \
                 waits last kept, or none, rather than these: {keeping}"
            )
        });
        self.unkept = keeping;
        line
    }
}

/// Each line told within the hour of what a look couldn't do, by what
/// it is of: the words of the line before its first ": ", which name
/// the realm whose machines couldn't be listed, or the path of what
/// couldn't be gone by (`unseen.rs`), so one's failing words hold back
/// none of another's. What is said here of a realm holds of such a
/// path too.
#[derive(Default)]
pub(super) struct Rations {
    said: BTreeMap<String, Vec<Said>>,
}

/// One line told of a realm's listing, of a path, or of a give
/// that failed: when, and whether it still holds back the same
/// words, as it does until a look in which its realm, or its path,
/// doesn't fail, or until the note it is of is kept in mind no
/// longer.
struct Said {
    line: String,
    at: u64,
    holds: bool,
}

impl Rations {
    /// Reads each line told later than `at` as told at `at`, as
    /// [`Told::read_as_now`] does.
    pub(super) fn read_as_now(&mut self, at: u64) {
        for said in self.said.values_mut().flatten() {
            said.at = said.at.min(at);
        }
    }

    /// Those of `failing` that are told, each made plain by
    /// [`one_line`], beside where in its realm's four it stands.
    /// `failing` is what a look couldn't do at `at`, each opening with
    /// what it is of and ": ": why the machines of a realm couldn't be
    /// listed, or what of its notes the look couldn't go by, and what
    /// is said below of a realm holds of such a path as well. One is
    /// told
    /// when it wasn't within the hour and fewer than [`TELLS_AN_HOUR`] of
    /// its realm's were, as [`Told`] holds a failing give, so a failure
    /// that lasts is told hourly and words that change at every look cost
    /// a few lines an hour, not one a look. A look in which a realm doesn't
    /// fail, as one with no stop standing doesn't list at all, lets the
    /// same words be told again but keeps its count, unlike a give that
    /// works: a failure that comes back, or meets a new stop, is told, while
    /// a node that fails and lists by turns costs four lines an hour, not
    /// one every other look. A fifth within the hour waits it out, untold
    /// if it ends sooner, so each line says both ways it is rationed and
    /// where in its realm's four it stands: one line and then quiet, or the
    /// fourth and then quiet, would otherwise read as a realm that came
    /// back. The hour is the one before each line, not a clock's hour, so
    /// once four are spent each later line, told as the oldest ages out, is
    /// again the fourth in its last hour. The count is this run's, so a
    /// restart begins a fresh four.
    pub(super) fn fresh(&mut self, failing: &[String], at: u64) -> Vec<(usize, String)> {
        let failing: Vec<(String, String)> = failing
            .iter()
            .map(|why| {
                let line = one_line(why, BROKE);
                let what = line
                    .split_once(": ")
                    .map_or(line.as_str(), |(what, _)| what)
                    .to_owned();
                (what, line)
            })
            .collect();
        self.said.retain(|what, said| {
            said.retain(|one| at < one.at.saturating_add(TELL_AGAIN_MS));
            if !failing.iter().any(|(realm, _)| realm == what) {
                for one in said.iter_mut() {
                    one.holds = false;
                }
            }
            !said.is_empty()
        });
        let mut lines = Vec::new();
        for (what, line) in failing {
            let said = self.said.entry(what).or_default();
            if said.len() < TELLS_AN_HOUR && !said.iter().any(|one| one.holds && one.line == line) {
                lines.push((said.len() + 1, line.clone()));
                said.push(Said {
                    line,
                    at,
                    holds: true,
                });
            }
        }
        lines
    }
}

/// What the journal was told within the hour of why the machines
/// couldn't all be listed, each realm's rationed as [`Rations`] says.
#[derive(Default)]
struct Unlisted(Rations);

impl Unlisted {
    /// The journal lines for `listing`, the reasons the machines
    /// couldn't all be listed at `at`: each that is told
    /// ([`Rations::fresh`]), saying both ways it is rationed and where
    /// in its realm's four it stands.
    fn tells(&mut self, listing: &[String], at: u64) -> Vec<String> {
        let told = |(nth, line): (usize, String)| {
            format!(
                "<4>couldn't list every machine to give a stop, told again hourly while it \
                 fails the same way, line {nth} of at most {TELLS_AN_HOUR} in the last hour \
                 for its realm: {line}"
            )
        };
        self.0.fresh(listing, at).into_iter().map(told).collect()
    }
}

/// What the journal was told within the hour of each machine failing to
/// take a stop, by the machine, the realm it was asked in and the
/// stop's name, and of a give that couldn't be noted here apart
/// from every machine's, one of no name among them. A machine asked
/// in two realms is told of in each apart,
/// so what fails in one isn't held back as the other's words changed.
#[derive(Default)]
struct Told {
    last: BTreeMap<(bool, Named), Telling>,
}

/// A machine, the realm it was asked in and a stop's name.
type Named = (String, Option<String>, String);

/// What failed for one machine, in one realm, and stop, and each line
/// told of it within the hour, as the journal shows it, with when;
/// and, of a note's alone, whether any was told since the note was
/// last kept in mind no longer, which is what that note's last line
/// answers and so outlasts the hour. A machine's is never marked
/// so, and is forgotten with its hour.
struct Telling {
    gift: Gift,
    said: Vec<Said>,
    told: bool,
}

/// The machine, realm and stop `one` is told under, apart for the
/// note's own lines.
fn told_under(one: &Carried) -> (bool, Named) {
    let named = (one.machine.clone(), one.realm.clone(), one.name.clone());
    (one.of_note.is_some(), named)
}

/// Whether `one` is the note kept in mind no longer: written or
/// forgotten, with nothing said to have failed. A note said as
/// unwritten is its failure whether or not a reason is given, as
/// its line has it ([`carried_line`]), and so is one said as over
/// beside a reason.
fn over(one: &Carried) -> bool {
    one.failed.is_none() && matches!(one.of_note, Some(Noted::Written | Noted::Forgotten))
}

/// What a note's failure reads as where no reason was given.
const UNSAID: &str = "for a reason left unsaid";

impl Told {
    /// Reads each line told later than `at`, as before the clock was
    /// stepped back, as told at `at`, as the carrier reads its failures.
    /// It runs at every look, whether or not anything fails in it, and at
    /// each telling too, so a failure tried only hourly is told again an
    /// hour from the step, not an hour from its next try. A clock that
    /// comes forward again then shortens each such hour by the step, so
    /// each line the step outlasts is told once more at its next try.
    /// What was told an hour ago is forgotten here too, and with it
    /// what is held of a machine or a note that has no line of the
    /// hour left, but for a note whose failure was told and whose
    /// end wasn't yet: nothing held waits on some later failure to
    /// go. A look read an hour or more ahead of a line forgets it
    /// too, whether or not anything fails in it, so a clock that
    /// then comes back has the same words told afresh.
    fn read_as_now(&mut self, at: u64) {
        for said in self.last.values_mut().flat_map(|telling| &mut telling.said) {
            said.at = said.at.min(at);
        }
        self.last.retain(|_, telling| {
            telling
                .said
                .retain(|said| at < said.at.saturating_add(TELL_AGAIN_MS));
            !telling.said.is_empty() || telling.told
        });
    }

    /// Whether `one`, tried at `at`, is journalled: each give that worked,
    /// and a failure when what failed has changed, or when its line, as
    /// [`one_line`] makes it, wasn't told within the hour and fewer than
    /// [`TELLS_AN_HOUR`] were. A give that worked starts its machine and
    /// stop afresh in the realm it was asked in, and in no other, and
    /// what was told an hour ago is forgotten at each look
    /// ([`Told::read_as_now`]), so a stop
    /// gone or a machine no longer listed holds nothing for long. The
    /// note kept in mind no longer lets its own failure be told again
    /// in the same words, within the hour's count (`noted_since` in
    /// `note.rs`), by [`Told::noted`], and a machine
    /// let go unasked is forgotten by [`Told::forget`]. A line
    /// told ahead of the clock is read as told at the look after, by
    /// [`Told::read_as_now`], which it runs itself as well. A
    /// failure's words are its reason alone: what its line says of
    /// the machine holding the stop ([`Landed::said`]) is no part
    /// of them, so a line that would say so first under a reason
    /// told within the hour is held back. The ask that made it so
    /// failed in words of its own, and its line said it where the
    /// hour's lines weren't spent (`tests/pause/node/may.rs`).
    fn tells(&mut self, one: &Carried, at: u64) -> bool {
        self.read_as_now(at);
        if over(one) {
            return self.noted(one);
        }
        let key = told_under(one);
        let line = match (&one.failed, one.of_note) {
            (Some(why), _) => one_line(why, BROKE),
            (None, Some(_)) => UNSAID.to_owned(),
            (None, None) => {
                self.last.remove(&key);
                return true;
            }
        };
        let of_note = key.0;
        let telling = self.last.entry(key).or_insert_with(|| Telling {
            gift: one.gift,
            said: Vec::new(),
            told: false,
        });
        if telling.gift != one.gift {
            telling.gift = one.gift;
            telling.said.clear();
        }
        let fresh = telling.said.len() < TELLS_AN_HOUR
            && !telling
                .said
                .iter()
                .any(|said| said.holds && said.line == line);
        if fresh {
            telling.said.push(Said {
                line,
                at,
                holds: true,
            });
            telling.told = of_note;
        }
        fresh
    }

    /// Lets the failure told of the note `one` is of be told again in
    /// the same words, the note being kept in mind no longer, and
    /// answers whether that is journalled: only where its failure was
    /// told since it last was, however long ago and whatever else
    /// failed between, so a failure the journal was told of is always
    /// told as over. The lines told within the hour keep their count,
    /// as a listing's do (`Rations`), so a note that fails and takes
    /// its write by turns under one gift costs four lines of each an
    /// hour and not two a turn, and past those four neither is told;
    /// under another gift its failure is told afresh, as a machine's
    /// is, and a note said as over under another gift than its lines
    /// were told under has none of them left to count. One over
    /// under another gift with nothing told of it since it last was
    /// is said by no line, and its lines keep their count: only a
    /// line of the note as another's lets the count go. The line that
    /// ends the fourth says the hour's are spent as that gift's, and
    /// what ends that ([`Told::ending`]), which is so only where the
    /// next failure under that gift would go untold. What is held of
    /// a note with no line left to count is dropped; its lines an
    /// hour old went as the telling began ([`Told::read_as_now`]).
    fn noted(&mut self, one: &Carried) -> bool {
        let key = told_under(one);
        let Some(telling) = self.last.get_mut(&key) else {
            return false;
        };
        let told = std::mem::take(&mut telling.told);
        if told && telling.gift != one.gift {
            telling.said.clear();
        }
        for said in &mut telling.said {
            said.holds = false;
        }
        if telling.said.is_empty() {
            self.last.remove(&key);
        }
        told
    }

    /// Whether `one` is the note kept in mind no longer while the
    /// hour's lines of its failing are all told, as of its telling:
    /// its next failure then goes untold whatever its words, until
    /// the oldest of them is an hour old. The lines are those
    /// counted as the gift it is said as over under, and lines
    /// counted as another's are none of its to say spent: a write
    /// under another gift that goes untold leaves those standing
    /// ([`Told::noted`]). A failure under another is told afresh and
    /// lets the count go, so the line names the gift its lines are
    /// counted as, and that failure as what ends them sooner
    /// ([`Told::ending`]).
    fn spent(&self, one: &Carried) -> bool {
        let lines =
            |telling: &Telling| telling.gift == one.gift && telling.said.len() >= TELLS_AN_HOUR;
        over(one) && self.last.get(&told_under(one)).is_some_and(lines)
    }

    /// `line`, the journal's of `one` as just told, saying besides
    /// where the hour's lines of the note's failing are spent
    /// ([`Told::spent`]): the journal's last word of the note would
    /// otherwise be that it is kept in mind no longer while it took
    /// no write again, untold. It names the gift the lines are
    /// counted as, since the note failing as another's is told, and
    /// says that such a failure ends them, naming the two it may
    /// fail as, so that another's doesn't read as another stop's:
    /// the count is one gift's, and is let go as the note is told
    /// of under another, so its failing as the first again is told
    /// from then. The line is a warning, as every line that says an
    /// hour's lines spent is ([`spent_said`]).
    fn ending(&self, one: &Carried, line: String) -> String {
        if self.spent(one) {
            let (whose, others) = match one.gift {
                Gift::Stop => ("the stop's", "the resume's or the end's"),
                Gift::Resume => ("the resume's", "the stop's or the end's"),
                Gift::Removal => ("the end's", "the stop's or the resume's"),
            };
            let spent = spent_said(&line, &format!("the note taking no write as {whose}"));
            format!("{spent} or the note takes no write as {others}")
        } else {
            line
        }
    }

    /// Forgets what was told of `machine` failing to take the stop
    /// kept under `name`, in the realm it was asked in: it was let go
    /// unasked, owed nothing more of that stop, so a stop kept under
    /// the name again that fails there is told at once, and not held
    /// back as the same words of a failure that still stood.
    fn forget(&mut self, machine: &Reached, name: &str) {
        let named = (
            machine.machine.clone(),
            machine.realm.clone(),
            name.to_owned(),
        );
        self.last.remove(&(false, named));
    }
}

/// The journal line for `one`, given or not, where one that couldn't be
/// given is tried again `wait` milliseconds after it failed. It is one
/// short line whatever the machine said there or calls itself, each part
/// made plain by [`one_line`], so a far machine's output can't write
/// journal lines, or priorities, of its own here. The machine is said
/// with the realm it was asked in, in brackets after its name, where
/// it was asked in one, in the brackets Joel's row says a realm in,
/// though the row says one of fewer machines. What the machine
/// said comes last, after the way out by hand where there is one and
/// opened then by who said it, so nothing it says reads as this
/// machine's word of what to type; and a line that names words to
/// type says each name, the realm's among them, as a shell takes it,
/// in quotes where it is more than one bare word or reads as no
/// name, and marked where it isn't whole
/// (`words/names.rs`), so no name reads as words of the line's own
/// ahead of them. Where the line names no words to type, a machine and the
/// realm it was asked in are said as the list of machines a resume
/// owes says them ([`Reached::said`]): each run of blanks closed
/// before the name is kept short, in quotes where it is more than
/// one bare word or reads as no name, marked as a line that names
/// words to type marks it, and
/// a machine of whose name nothing is drawn as one of no name, and
/// not as nothing or as blanks. And
/// only what `unnoted` in `note.rs` made is said as the note's own
/// failure, whatever a machine is called and wherever it was asked:
/// it is the note of what was given or tried that took no write,
/// whether or not a give of that look took, and its line says no
/// more than that; a note said as unwritten with no reason given
/// is said as that failure still, never as written. Once the note
/// is kept in mind no longer, a line says so, and which: written as
/// it stands, or forgotten with no note of the stop kept, no
/// machine being left to name, whether one stood until then or not.
/// A machine that took the stop, where only how it took it
/// couldn't be noted ([`Landed::Now`]), is said as given it and
/// asked again while its note fails, and never as one that
/// couldn't be given it; one that couldn't be, where that ask or
/// one before it may have landed, is said as one that may hold it,
/// and from which, or, of a resume or an end, as one whose ask may
/// have landed ([`Landed::said`]). Either is rationed as the
/// failure it tells of ([`Told::tells`]).
fn carried_line(one: &Carried, wait: u64) -> String {
    let what = one.gift.said();
    let asked = one.realm.as_deref();
    let (name, machine) = match one.by_hand {
        Some(_) => (
            near(&one.name),
            left::named_in(near(&one.machine), asked, near),
        ),
        None => (one_line(&one.name, " "), bare(&one.machine, asked)),
    };
    let why = one.failed.as_deref().map(|why| one_line(why, BROKE));
    match (why, one.of_note) {
        (None, Some(Noted::Forgotten)) => format!(
            "what was given or tried of {what} {name} is kept in mind no longer: no machine \
             is left to note of it, so no note of it is kept"
        ),
        (None, Some(Noted::Written)) => format!(
            "noted what was given or tried of {what} {name} as it stands, so it is kept in \
             mind no longer"
        ),
        (None, None) => format!("gave {machine} {what} {name}"),
        (why, Some(_)) => format!(
            "<4>couldn't note what was given or tried of {what} {name}: {}",
            why.unwrap_or_else(|| UNSAID.to_owned())
        ),
        (Some(why), None) if one.landed == Landed::Now => format!(
            "<4>gave {machine} {what} {name}, yet it is asked again in {}, told again \
             hourly while its note fails the same way: {why}",
            waited(wait),
        ),
        (Some(why), None) => format!(
            "<4>couldn't give {machine} {what} {name}{}, tried again in {}, told \
             again hourly while it fails the same way{}: {why}",
            one.landed.said(one.gift),
            waited(wait),
            one.by_hand
                .as_ref()
                .map_or_else(String::new, |drop| format!("; {drop}; its node answered")),
        ),
    }
}

/// `machine`, asked in the realm `asked`, as a line that names no
/// words to type says it: as the list of machines a resume owes does.
fn bare(machine: &str, asked: Option<&str>) -> String {
    let reached = Reached {
        machine: machine.to_owned(),
        realm: asked.map(str::to_owned),
        asked: false,
    };
    reached.said()
}

/// How long a machine waits to be tried again, said in whole minutes
/// rounded up, as a journal line says it: "a minute", "8 minutes" or
/// "an hour".
fn waited(ms: u64) -> String {
    const MINUTE_MS: u64 = 60_000;
    if ms == AGAIN_MOST_MS {
        return "an hour".to_owned();
    }
    match ms.div_ceil(MINUTE_MS).max(1) {
        1 => "a minute".to_owned(),
        minutes => format!("{minutes} minutes"),
    }
}

#[cfg(test)]
mod tests;
