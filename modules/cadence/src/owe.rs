//! `cadence owe`: a must a quest files in the loop's ledger itself, such
//! as a known exposure, so the loop's axes read it beside cadence's own
//! findings. It carries no date of its owner's: Joel works by order of
//! importance, not dates (4 December), so a must is its owner's while
//! their session takes turns; only an outside time it must beat, a
//! lender's stop or an expiry,
//! is given with `--due`, and filing again without one keeps it. No
//! day's read finds one, so `cadence day` never closes it; its owner
//! does, with `--done`. The owner
//! of a finding of cadence's own says what fixed it the same way, with the
//! change or why it's expected after its key, and it closes once its
//! figure is back two days, never on its figure alone. One that was no
//! finding is withdrawn by cadence's keeper with `--withdraw` and why,
//! which closes it at once as no fix (findings/withdrawn.rs). Once its owner
//! isn't on it, or its outside time passes, the orchestrator hears of it
//! once, as of any finding, and its owner, who filed it, is told
//! nothing. On 12 November the security owner asked for a way to file its
//! plan's musts this way. Long because its cases are over half of it:
//! each way a must is filed, closed alone or under a prefix, refused or
//! held by its fix is pinned beside the code that reads it.

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use terminal_kit::{Exit, Failure};

use crate::findings::shown::{How, Said, Shown, Word};
use crate::findings::{self, Entry};
use crate::{failed, folders, hour, wrongly};

/// A must as its owner files it, with the outside time it must beat, in
/// seconds since the epoch, when it has one.
#[derive(Debug, PartialEq, Eq)]
pub struct Owed {
    pub key: String,
    pub axis: String,
    pub owner: String,
    pub due: Option<i64>,
    pub says: String,
    pub kind: String,
}

/// What `cadence owe` was asked: to file a must, to close one, or a
/// finding with what fixed it, or to withdraw a finding that was none.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    Owe(Owed),
    Done { key: String, fix: Option<String> },
    Withdraw { key: String, why: String },
}

/// Reads what was asked, its due read as a time in `zone`. A must is
/// `must` unless a kind is given.
pub fn parse(mut args: impl Iterator<Item = String>, zone: &TimeZone) -> Result<Asked, String> {
    let key = args.next().ok_or("it needs a key")?;
    if key == "--done" {
        let key = args.next().ok_or("--done needs a key")?;
        let fix: Vec<String> = args.collect();
        if let Some(flag) = fix.iter().find(|word| word.starts_with("--")) {
            return Err(format!(
                "--done takes no {flag}: what follows its key is the fix"
            ));
        }
        let fix = fix.join(" ");
        let fix = (!fix.trim().is_empty()).then_some(fix);
        return Ok(Asked::Done { key, fix });
    }
    if key == "--withdraw" {
        let key = args.next().ok_or("--withdraw needs a key")?;
        let why: Vec<String> = args.collect();
        if let Some(flag) = why.iter().find(|word| word.starts_with("--")) {
            return Err(format!(
                "--withdraw takes no {flag}: what follows its key is why it was no finding"
            ));
        }
        let why = why.join(" ");
        if why.trim().is_empty() {
            return Err(format!(
                "--withdraw {key} needs why it was no finding after its key"
            ));
        }
        return Ok(Asked::Withdraw { key, why });
    }
    // The hour files its asks under `hour:`, each under a key it chose,
    // and Joel's order ranks them by it. A must filed over one made it a
    // session's own, of no rank, and one filed first under a key the
    // hour would use kept the hour from asking at all (#8213's second
    // round, F44).
    if key.starts_with(HOURS) {
        return Err(format!(
            "{key} opens {HOURS}, as only the hour's own asks do: answer one with --done, \
             and file yours under a key of your own"
        ));
    }
    let (mut axis, mut owner, mut due, mut says) = (None, None, None, None);
    let mut kind = "must".to_owned();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} has no value"))?;
        match flag.as_str() {
            "--axis" => axis = Some(value),
            "--owner" => owner = Some(value),
            "--due" => due = Some(due_at(&value, zone)?),
            "--says" => says = Some(value),
            "--kind" => kind = value,
            _ => return Err(format!("{flag} isn't a flag it takes")),
        }
    }
    Ok(Asked::Owe(Owed {
        key,
        axis: axis.ok_or("it needs --axis")?,
        owner: owner.ok_or("it needs --owner")?,
        due,
        says: says.ok_or("it needs --says")?,
        kind,
    }))
}

/// How the key of each ask the hour files opens.
const HOURS: &str = "hour:";

/// `when`, as `2026-11-14T18:00` in `zone`, in seconds since the epoch.
fn due_at(when: &str, zone: &TimeZone) -> Result<i64, String> {
    DateTime::strptime("%Y-%m-%dT%H:%M", when)
        .and_then(|at| at.to_zoned(zone.clone()))
        .map(|at| at.timestamp().as_second())
        .map_err(|_| format!("--due {when} isn't a time such as 2026-11-14T18:00"))
}

/// Files `owed` in `ledger` on `date`, at `now`, as its owner filed it
/// with `cadence owe`, as [`file`] does.
pub fn owe(ledger: &mut Vec<Entry>, owed: Owed, date: &str, now: i64) {
    let evidence = match owed.due {
        None => format!("{}{NO_OUTSIDE}", filed_by(&owed.owner)),
        Some(_) => filed_by(&owed.owner),
    };
    file(ledger, owed, evidence, date, now);
}

/// How a must filed with no outside time to beat ends its evidence. One
/// filed before musts could go without ends with no mark, as every one
/// then had a `--due`, so it keeps that time as one to beat.
const NO_OUTSIDE: &str = ", with no outside time";

/// Whether `entry` is a must its owner filed with an outside time to
/// beat, so its `due` is that time rather than when it was filed.
#[must_use]
pub fn beats_an_outside_time(entry: &Entry) -> bool {
    entry.kind.is_some() && entry.evidence.ends_with(" with `cadence owe`")
}

/// Whether `entry` is a must a session filed itself with `cadence owe`,
/// with an outside time to beat or none, so its key, its owner and its
/// words are that session's word alone, which the hour's own asks aren't.
#[must_use]
pub fn filed_by_a_session(entry: &Entry) -> bool {
    let evidence = entry.evidence.as_str();
    entry.kind.is_some()
        && evidence
            .strip_suffix(NO_OUTSIDE)
            .unwrap_or(evidence)
            .ends_with(" with `cadence owe`")
}

/// What a must `owner` filed with `cadence owe` says it was filed by.
fn filed_by(owner: &str) -> String {
    format!("filed by {owner} with `cadence owe`")
}

/// Files `owed` in `ledger` on `date`, at `now`, with `evidence` saying who
/// filed it, since the hour files asks its owners never typed: a must
/// already open under its key takes the new words and outside time, and
/// is said again should its owner leave it or that time pass.
pub fn file(ledger: &mut Vec<Entry>, owed: Owed, evidence: String, date: &str, now: i64) {
    // One with no outside time is answered as it's filed, so the day judges
    // it by its owner being on it alone.
    let due = owed.due.unwrap_or(now);
    let fell_when = format!("its owner's `cadence owe --done {}`", owed.key);
    // A finding of cadence's own under the key stays as it is, so a must
    // filed over it can't close it without its owner's word of the fix.
    if let Some(entry) = ledger
        .iter_mut()
        .find(|e| e.open && e.key == owed.key && e.kind.is_some())
    {
        // Filed again with no outside time, one it had stays, so new
        // words never drop a time it must beat.
        let kept = owed.due.is_none() && beats_an_outside_time(entry);
        let due = if kept { entry.due } else { due };
        entry.late = entry.late && entry.due == due;
        entry.axis = owed.axis;
        entry.owner = Some(owed.owner);
        entry.due = due;
        entry.words = owed.says;
        entry.kind = Some(owed.kind);
        entry.evidence = match evidence.strip_suffix(NO_OUTSIDE) {
            Some(filed) if kept => filed.to_owned(),
            _ => evidence,
        };
        entry.fell_when = fell_when;
        date.clone_into(&mut entry.last);
        entry.last_to = now;
        return;
    }
    // A drag that closed and is due again is the same drag come back, so
    // its line reopens, counted, rather than a second line that reads as
    // new. Unlike a finding of cadence's own, it takes today as its first
    // day, as a new line would, so an ask made once a day still reads as
    // made today; when it first opened is lost, and `reopened` says how
    // often it has come back.
    if drags(&owed.kind)
        && let Some(entry) = ledger
            .iter_mut()
            .rev()
            .find(|e| e.key == owed.key && e.kind.as_deref().is_some_and(drags))
    {
        entry.open = true;
        entry.kind = Some(owed.kind);
        entry.reopened += 1;
        entry.late = false;
        entry.said_past = None;
        entry.told = Some(date.to_owned());
        date.clone_into(&mut entry.first);
        entry.axis = owed.axis;
        entry.owner = Some(owed.owner);
        entry.due = due;
        entry.words = owed.says;
        entry.evidence = evidence;
        entry.fell_when = fell_when;
        date.clone_into(&mut entry.last);
        entry.last_to = now;
        entry.hub = None;
        entry.put_to.clear();
        entry.back = None;
        entry.fixed = None;
        entry.closed = None;
        // A reply sent before now spoke of its closed run, so it would read
        // as the word of this run's fix and close it at once: only one sent
        // since is heard. Its questions stay, since they tell cadence's
        // hourly questions from a stranger's.
        entry.shown = Shown {
            fell_at: Some(now),
            ..Shown::default()
        };
        return;
    }
    ledger.push(Entry {
        key: owed.key,
        owner: Some(owed.owner),
        first: date.to_owned(),
        last: date.to_owned(),
        last_to: now,
        due,
        words: owed.says,
        axis: owed.axis,
        evidence,
        fell_when,
        open: true,
        // Its owner filed it, so it needn't be told of it.
        told: Some(date.to_owned()),
        late: false,
        kind: Some(owed.kind),
        reopened: 0,
        hub: None,
        put_to: Vec::new(),
        back: None,
        fixed: None,
        asked: Vec::new(),
        names: std::collections::BTreeMap::new(),
        red: false,
        closed: None,
        unasked: None,
        moved: None,
        said_past: None,
        shown: Shown::default(),
        most_told: None,
        withdrawn: None,
    });
}

/// Closes the open must filed as `key`, saying whether there was one. A
/// finding of cadence's own isn't closed this way: its owner says what
/// fixed it (`findings::fixed`), and it closes once its figure is back.
/// The hour closes its lines in place, so only the tests close one so.
#[cfg(test)]
pub fn settle(ledger: &mut [Entry], key: &str) -> bool {
    ledger
        .iter_mut()
        .find(|e| e.open && e.kind.is_some() && e.key == key)
        .map(|entry| entry.open = false)
        .is_some()
}

/// Whether a line of `kind` is one of the hour's: a drag, or a red line,
/// which is filed as a drag marked red, so either may come back as the
/// other.
fn drags(kind: &str) -> bool {
    kind == "drag"
}

/// How a line filed as `key` with its fix named closes other than back in:
/// a switch hold's once its hold is forgotten, as no day after it was last
/// red closes it while the hour remembers the hold.
fn closes_fixed_else(key: &str) -> String {
    if hour::hold_holder(key).is_some() {
        hour::hold_forgotten_by()
    } else {
        "carries it no more once it reads its source or a day after it was last red".to_owned()
    }
}

/// Closes the must filed as `key` at `now`, or says the finding filed as
/// `key` was fixed by `fix`, saying which; a finding with no fix said is
/// refused, since its figure gone quiet shows no fix. A drag closed this
/// way keeps when, and the fix its owner named; so does a class of cause
/// the hour already closed, when its fix is named, since a root fix often
/// lands after its class dips under the bar, and its old cases still
/// count. A line the hour holds to a fix shown keeps the fix named and
/// stays open until an hour finds it back in, since the fix is shown only
/// by its figure then, or carries it no more, as soon as it has read the
/// line's source or a day after it last found it red; one the hour closed back
/// unexplained takes a fix named after. Another drag the hour closed holds
/// nothing, so it is unfiled. A
/// key ending in `:` that names the asks about claims of his rule, as
/// [`hour::closed_together`] holds it, closes every open must under it, as
/// [`done_under`] does, unless a must is filed as that key itself, which
/// then closes alone. Any other key ending in `:` is read as a key, so a
/// finding filed as one still closes by its fix, and one matching nothing
/// is refused as a prefix that closes nothing at once.
pub(crate) fn done(
    ledger: &mut [Entry],
    key: &str,
    fix: Option<&str>,
    now: i64,
) -> Result<String, Failure> {
    if let Some(entry) = ledger
        .iter_mut()
        .find(|e| e.open && e.kind.is_some() && e.key == key)
    {
        let held =
            entry.kind.as_deref().is_some_and(drags) && hour::held_to_a_fix(key, &entry.axis);
        if let Some(fix) = fix.filter(|_| held) {
            entry.shown.word = Some(Word {
                said: Said::Fix(fix.to_owned()),
                at: now,
            });
            return Ok(format!(
                "cadence: {key} is fixed by {fix}, closing once an hour finds it back in, or {}",
                closes_fixed_else(key)
            ));
        }
        let drag = close(entry, fix, now);
        // A class closed with no fix named is held by nothing, so the next
        // hour that still finds it asks again: the owner is told so, rather
        // than reading "done" as the week's hold.
        return Ok(match fix {
            Some(fix) => format!("cadence: {key} is done, by {fix}"),
            None if drag && hour::held_when_fixed(key) => format!(
                "cadence: {key} is done, but with no fix named the next hour that still \
                 finds it asks again"
            ),
            None => format!("cadence: {key} is done"),
        });
    }
    // The exact key is tried first, so a must filed as a key ending in `:`
    // can still be closed by it, rather than only ever with all under it.
    if key.ends_with(':') && hour::closed_together(key) {
        return done_under(ledger, key, fix, now);
    }
    let unfiled = || {
        // Another key ending in `:` that matches nothing was most likely
        // meant as a prefix, so its sender is told only the asks about
        // claims close together, rather than that no such key is filed.
        if key.ends_with(':') {
            return wrongly(
                "owe",
                format!(
                    "{key} closes nothing at once: only the asks about claims of his rule do, \
                     so close each must under it by its own key"
                ),
            );
        }
        Failure::new(
            Exit::NotFound,
            format!("no open must or finding is filed as {key}"),
        )
    };
    let unexplained = |e: &Entry| {
        e.shown
            .ended
            .is_some_and(|ended| ended.how == How::Unexplained)
    };
    let settled = ledger.iter_mut().rev().find(|e| e.key == key).filter(|e| {
        !e.open
            && e.kind.as_deref().is_some_and(drags)
            && (hour::held_when_fixed(&e.key) || unexplained(e))
    });
    if let (Some(entry), Some(fix)) = (settled, fix) {
        return Ok(fixed_after(entry, key, fix, now));
    }
    // The hour closes an ask of a measure cadence makes no more, so its
    // owner's word on it afterwards is told that, not that no such key
    // is filed, which reads as a key mistyped.
    if hour::withdrawn(key) && ledger.iter().any(|e| !e.open && e.key == key) {
        return Ok(format!(
            "cadence: {key} was closed already, as cadence makes its measure no more, so \
             nothing is held"
        ));
    }
    // So with an ask of a measure the hour still makes and asks no one
    // of now: the hour closed it saying so to its journal alone, and its
    // owner was asked before to say what fixed it.
    if hour::unasked_now(key) && ledger.iter().any(|e| !e.open && e.key == key) {
        return Ok(format!(
            "cadence: {key} was closed already, as the hour asks no one of its measure now, \
             so nothing is held"
        ));
    }
    let Some(fix) = fix else {
        if ledger.iter().any(|e| e.open && e.key == key) {
            return Err(wrongly(
                "owe",
                format!("{key} is a finding, so it needs what fixed it after its key"),
            ));
        }
        return Err(unfiled());
    };
    match findings::fixed(ledger, key, fix) {
        Some(true) => Ok(format!("cadence: {key} is closed, fixed by {fix}")),
        Some(false) => Ok(format!(
            "cadence: {key} is fixed by {fix}, closing once its figure is back two days"
        )),
        None => Err(unfiled()),
    }
}

/// Takes `fix`, named at `now`, for the drag `entry` filed as `key` that the
/// hour already closed: one closed back unexplained is counted fixed by it
/// instead, and a class of cause is held by it for the week; says which.
fn fixed_after(entry: &mut Entry, key: &str, fix: &str, now: i64) -> String {
    if let Some(ended) = entry
        .shown
        .ended
        .as_mut()
        .filter(|e| e.how == How::Unexplained)
    {
        ended.how = How::Fixed;
        entry.shown.word = Some(Word {
            said: Said::Fix(fix.to_owned()),
            at: now,
        });
        return format!(
            "cadence: {key} was closed back unexplained, and is now counted fixed by {fix}"
        );
    }
    entry.closed = Some(now);
    entry.fixed = Some(fix.to_owned());
    format!("cadence: {key} was closed already, and is now held by {fix}")
}

/// Closes the open must `entry` at `now`, saying whether it was a drag;
/// a drag keeps when, and the fix its owner named, so one its measure
/// counts over a week isn't filed again from the cases the fix came after.
fn close(entry: &mut Entry, fix: Option<&str>, now: i64) -> bool {
    entry.open = false;
    let drag = entry.kind.as_deref().is_some_and(drags);
    if drag {
        entry.closed = Some(now);
        entry.fixed = fix.map(str::to_owned);
    }
    drag
}

/// Closes every open must whose key opens with `prefix`, at `now`, each as
/// its own key would close it, naming each. The hour files an ask a
/// message about each claim of his rule, so settling a backlog, or the
/// measure's revert, would otherwise take a `--done` for every one. Only
/// that family closes this way, as [`done`] holds it with
/// [`hour::closed_together`], since a prefix such as `hour:` would close
/// every owner's musts, each told nothing. A finding of cadence's own
/// under it is left open, since each closes only on its own fix.
fn done_under(
    ledger: &mut [Entry],
    prefix: &str,
    fix: Option<&str>,
    now: i64,
) -> Result<String, Failure> {
    let mut closed = Vec::new();
    for entry in ledger
        .iter_mut()
        .filter(|e| e.open && e.kind.is_some() && e.key.starts_with(prefix))
    {
        close(entry, fix, now);
        closed.push(entry.key.clone());
    }
    if closed.is_empty() {
        return Err(Failure::new(
            Exit::NotFound,
            format!("no open must is filed under {prefix}"),
        ));
    }
    let (count, named) = (closed.len(), closed.join(", "));
    let are = if count == 1 { "is" } else { "are" };
    Ok(match fix {
        Some(fix) => format!("cadence: {count} open under {prefix} {are} done, by {fix}: {named}"),
        None => format!("cadence: {count} open under {prefix} {are} done: {named}"),
    })
}

/// Runs `cadence owe` on the ledger in cadence's folder at `now`, once
/// what was asked has been read.
pub fn run(args: impl Iterator<Item = String>, now: i64) -> Result<(), Failure> {
    let zone = TimeZone::system();
    let asked = parse(args, &zone).map_err(|why| wrongly("owe", why))?;
    let (_, _, folder) = folders().map_err(failed)?;
    let kept_at = folder.join(findings::KEPT);
    let _held = findings::lock(&kept_at).map_err(|err| {
        Failure::new(Exit::Failed, format!("locking {}", kept_at.display()))
            .because(err.to_string())
    })?;
    let mut ledger = findings::read(&kept_at).map_err(|err| {
        Failure::new(Exit::Failed, format!("reading {}", kept_at.display()))
            .because(err.to_string())
    })?;
    let said = match asked {
        Asked::Owe(owed) => {
            let key = owed.key.clone();
            let date = Timestamp::from_second(now)
                .map(|at| at.to_zoned(zone).date().to_string())
                .unwrap_or_default();
            owe(&mut ledger, owed, &date, now);
            format!("cadence: {key} is owed, open until `cadence owe --done {key}`")
        }
        Asked::Done { key, fix } => done(&mut ledger, &key, fix.as_deref(), now)?,
        Asked::Withdraw { key, why } => {
            if !findings::withdrawn::withdraw(&mut ledger, &key, &why, now) {
                return Err(Failure::new(
                    Exit::NotFound,
                    format!("no open finding of cadence's own is filed as {key}"),
                ));
            }
            format!(
                "cadence: {key} is withdrawn as no finding and closed, counted as no fix; \
                 the day's note says it once"
            )
        }
    };
    findings::keep(&kept_at, &ledger).map_err(|err| {
        Failure::new(Exit::Failed, format!("keeping {}", kept_at.display()))
            .because(err.to_string())
    })?;
    println!("{said}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::DAY;
    use crate::findings::tests::{day, late};

    /// 2026-11-14 18:00 UTC.
    const DUE: i64 = 1_794_679_200;

    fn asked(words: &[&str]) -> Result<Asked, String> {
        parse(words.iter().map(|w| (*w).to_owned()), &TimeZone::UTC)
    }

    #[test]
    fn a_withdrawal_takes_its_key_then_why_and_no_flag() {
        assert_eq!(
            asked(&["--withdraw", "K", "a thin day", "read as a slowdown"]),
            Ok(Asked::Withdraw {
                key: "K".to_owned(),
                why: "a thin day read as a slowdown".to_owned(),
            }),
            "what follows a withdrawal's key wasn't taken whole as its why"
        );
        for (words, refused) in [
            (&["--withdraw"][..], "--withdraw needs a key"),
            (
                &["--withdraw", "K", " "],
                "--withdraw K needs why it was no finding after its key",
            ),
            (
                &["--withdraw", "K", "why", "--owner"],
                "--withdraw takes no --owner: what follows its key is why it was no finding",
            ),
        ] {
            assert_eq!(
                asked(words),
                Err(refused.to_owned()),
                "{words:?} was taken as a withdrawal, or refused in other words"
            );
        }
    }

    /// A switch hold's holder, naming its fix, is told it closes once the
    /// hold is forgotten, not a day after it was last red.
    #[test]
    fn a_holder_naming_a_fix_is_told_it_closes_once_its_hold_is_forgotten() {
        let key = format!("hour:{}:16V6F4", hour::measures::HELD_BY_A_HOLD);
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                axis: crate::hour::measures::Class::Ship.name().to_owned(),
                ..owed(&key, DUE)
            },
            "d1",
            DAY,
        );
        let said = done(&mut ledger, &key, Some("core #6000"), 2 * DAY).map_err(|f| f.exit);
        let hours = hour::measures::LIFTED_FOR / 3600;
        assert_eq!(
            (said, ledger[0].open),
            (
                Ok(format!(
                    "cadence: {key} is fixed by core #6000, closing once an hour finds it \
                     back in, or once its hold is forgotten: the first hour past {hours} hours \
                     after it lifted, whichever came first of a switch carrying core past it \
                     and the hour that found its file gone, or the hour another's hold \
                     replaces it, in an hour that can read the hold's file and what the hour \
                     kept"
                )),
                true
            ),
            "a holder naming a fix was closed at once, or told it closes a day after it was \
             last red"
        );
    }

    fn owed(key: &str, due: i64) -> Owed {
        Owed {
            key: key.to_owned(),
            axis: "security".to_owned(),
            owner: "S".to_owned(),
            due: Some(due),
            says: format!("{key} is still open"),
            kind: "hole".to_owned(),
        }
    }

    #[test]
    fn a_must_is_read_with_its_due_in_the_zone_given() {
        let words = [
            "security:s2",
            "--axis",
            "security",
            "--owner",
            "S",
            "--due",
            "2026-11-14T18:00",
            "--says",
            "s2 open",
        ];
        assert_eq!(
            asked(&words),
            Ok(Asked::Owe(Owed {
                key: "security:s2".to_owned(),
                axis: "security".to_owned(),
                owner: "S".to_owned(),
                due: Some(DUE),
                says: "s2 open".to_owned(),
                kind: "must".to_owned(),
            })),
            "a must wasn't read as filed, or its due not in the zone given"
        );
        assert_eq!(
            asked(&["security:s2", "--done"]),
            Err("--done has no value".to_owned()),
            "a flag with no value was taken"
        );
        assert_eq!(
            asked(&["security:s2", "--axis", "security"]),
            Err("it needs --owner".to_owned()),
            "a must with no owner was filed"
        );
        let over = [
            "hour:drift",
            "--axis",
            "a",
            "--owner",
            "S",
            "--says",
            "mine",
        ];
        assert_eq!(
            (asked(&over), asked(&["--done", "hour:drift"]).is_ok()),
            (
                Err(
                    "hour:drift opens hour:, as only the hour's own asks do: answer one with \
                     --done, and file yours under a key of your own"
                        .to_owned()
                ),
                true
            ),
            "a must was filed under a key of the hour's, which would take its rank or keep \
             the hour from asking, or one of the hour's could no longer be answered"
        );
        assert_eq!(
            asked(&["--done", "security:s2"]),
            Ok(Asked::Done {
                key: "security:s2".to_owned(),
                fix: None,
            }),
            "--done wasn't read as closing the key"
        );
        assert_eq!(
            asked(&["--done", "crashes:tex", "core #6000", "and", "core #6001"]),
            Ok(Asked::Done {
                key: "crashes:tex".to_owned(),
                fix: Some("core #6000 and core #6001".to_owned()),
            }),
            "--done didn't read what fixed it after the key"
        );
    }

    /// A date of the owner's own is no target (Joel, 4 December), so a
    /// must needs none, and one filed with none is answered as it's filed;
    /// only an outside time it must beat is kept as one.
    #[test]
    fn a_must_with_no_outside_time_is_filed_as_its_owner_on_it_now() {
        let words = [
            "security:s2",
            "--axis",
            "security",
            "--owner",
            "S",
            "--says",
            "s2 open",
        ];
        let Ok(Asked::Owe(must)) = asked(&words) else {
            panic!("a must with no --due wasn't read: {:?}", asked(&words));
        };
        assert_eq!(must.due, None, "a must with no --due was given a date");
        let mut ledger = Vec::new();
        owe(&mut ledger, must, "d1", DAY);
        owe(&mut ledger, owed("security:s3", DUE), "d1", DAY);
        assert_eq!(
            ledger
                .iter()
                .map(|e| (e.due, e.evidence.as_str()))
                .collect::<Vec<_>>(),
            [
                (DAY, "filed by S with `cadence owe`, with no outside time"),
                (DUE, "filed by S with `cadence owe`"),
            ],
            "a must with no outside time wasn't its owner's from now, or one with one \
             didn't keep it apart"
        );
        let read: Vec<bool> = ledger.iter().map(beats_an_outside_time).collect();
        assert_eq!(
            read,
            [false, true],
            "a must wasn't read back with the outside time it was filed with, or none"
        );
        // One filed before musts could go without carries no mark, as each
        // had a --due then, so its time stays one to beat; the hour's asks
        // have none.
        let mut legacy = ledger[1].clone();
        "filed by T with `cadence owe`".clone_into(&mut legacy.evidence);
        let mut hours = ledger[1].clone();
        "filed by cadence's hour from its drift measure".clone_into(&mut hours.evidence);
        assert_eq!(
            (
                beats_an_outside_time(&legacy),
                beats_an_outside_time(&hours)
            ),
            (true, false),
            "a must filed before, or an ask the hour filed, was misread"
        );
        // Each of the three a session filed is its word alone, whatever
        // time it has to beat; the hour's ask isn't.
        let own: Vec<bool> = [&ledger[0], &ledger[1], &legacy, &hours]
            .into_iter()
            .map(filed_by_a_session)
            .collect();
        assert_eq!(
            own,
            [true, true, true, false],
            "a must a session filed wasn't read as its own, or the hour's ask was"
        );
    }

    #[test]
    fn filing_a_must_again_with_no_outside_time_keeps_the_one_it_had() {
        let mut ledger = Vec::new();
        owe(&mut ledger, owed("security:s2", DUE), "d1", DAY);
        let again = Owed {
            due: None,
            says: "s2 still open".to_owned(),
            ..owed("security:s2", DUE)
        };
        owe(&mut ledger, again, "d2", 2 * DAY);
        assert_eq!(
            (
                ledger.len(),
                ledger[0].due,
                ledger[0].last_to,
                beats_an_outside_time(&ledger[0]),
                ledger[0].words.as_str(),
            ),
            (1, DUE, 2 * DAY, true, "s2 still open"),
            "a must filed again with no --due dropped its outside time, or not as filed again"
        );
    }

    #[test]
    fn a_must_stays_open_through_days_that_never_find_it_until_done() {
        let mut ledger = Vec::new();
        owe(&mut ledger, owed("security:s2", DUE), "d1", DAY);
        for at in 2..6 {
            findings::update(
                &mut ledger,
                &day("d", at * DAY),
                &[],
                &BTreeMap::new(),
                &BTreeSet::new(),
            );
        }
        assert!(
            ledger[0].open,
            "days that didn't find a must closed it: {ledger:?}"
        );
        assert!(
            settle(&mut ledger, "security:s2"),
            "its owner couldn't close a must"
        );
        assert!(!ledger[0].open, "a must its owner closed stayed open");
    }

    #[test]
    fn a_finding_of_cadences_own_isnt_closed_by_hand() {
        let mut ledger = Vec::new();
        let found = crate::judge::Finding {
            key: "crashes:tex".to_owned(),
            bar: None,
            before: None,
            now: 1.0,
            words: "tex crashed".to_owned(),
        };
        findings::update(
            &mut ledger,
            &day("d1", DAY),
            &[found],
            &BTreeMap::new(),
            &BTreeSet::new(),
        );
        assert!(
            !settle(&mut ledger, "crashes:tex") && ledger[0].open,
            "a finding of cadence's own was closed by hand"
        );
        let unsaid = done(&mut ledger, "crashes:tex", None, DAY).map_err(|f| f.exit);
        assert_eq!(
            unsaid,
            Err(Exit::Usage),
            "a finding closed with no fix said"
        );
        let waits = "cadence: crashes:tex is fixed by core #6000, closing once its figure is back \
                     two days";
        let said = done(&mut ledger, "crashes:tex", Some("core #6000"), DAY).map_err(|f| f.exit);
        assert_eq!(
            said,
            Ok(waits.to_owned()),
            "a fix said wasn't kept, waiting on its figure"
        );
        let nowhere = done(&mut ledger, "crashes:nothing", Some("core #6000"), DAY);
        assert_eq!(
            nowhere.map_err(|f| f.exit),
            Err(Exit::NotFound),
            "a key filed nowhere took a fix"
        );
        ledger[0].fixed = None;
        owe(&mut ledger, owed("crashes:tex", DUE), "d1", DAY);
        let over = done(&mut ledger, "crashes:tex", None, DAY).map_err(|f| f.exit);
        assert_eq!(
            (over, ledger[0].open, ledger[0].kind.as_deref()),
            (Ok("cadence: crashes:tex is done".to_owned()), true, None),
            "a must filed over a finding's key closed the finding with no fix said"
        );
        assert_eq!(
            asked(&["--done", "crashes:tex", "core #6000", "--axis"]),
            Err("--done takes no --axis: what follows its key is the fix".to_owned()),
            "a flag after the key was taken as the fix"
        );
    }

    #[test]
    fn a_must_isnt_told_to_the_owner_who_filed_it_and_is_said_once_past_its_time() {
        // Filed two days before its time, it's checked a day after.
        let said = |ledger: &mut Vec<Entry>, runs: bool, now: i64| {
            let answers = |a: &str| runs && a == "S";
            let (_, lines) =
                findings::hubs::put_late(ledger, &[], |_| true, |_| true, answers, now);
            lines.into_iter().map(|l| l.text).collect::<Vec<_>>()
        };
        let filed = || {
            let mut ledger = Vec::new();
            owe(&mut ledger, owed("security:s2", DUE), "d1", DUE - 2 * DAY);
            ledger
        };
        let mut idle = filed();
        assert_eq!(
            said(&mut idle, false, DUE - DAY / 2),
            vec!["Not on it: security:s2 is still open, open since d1, with S"],
            "a must whose owner's session is gone wasn't said before its time"
        );
        let mut ledger = filed();
        assert!(
            findings::tell(&mut ledger, "d1", Some("W")).is_empty(),
            "a must was told to the owner who filed it"
        );
        assert!(
            said(&mut ledger, true, DUE - DAY / 2).is_empty(),
            "a must before its time, its owner on it, was said"
        );
        assert_eq!(
            said(&mut ledger, true, DUE + 1),
            vec!["Past its outside time: security:s2 is still open, open since d1, with S"],
            "a must past its outside time wasn't said as past it, with its owner"
        );
        assert!(
            said(&mut ledger, true, DUE + 2).is_empty(),
            "a late must was said twice"
        );
    }

    #[test]
    fn filing_a_must_again_moves_its_date_rather_than_adding_one() {
        let mut ledger = Vec::new();
        owe(&mut ledger, owed("security:s2", DUE), "d1", DAY);
        let _ = late(&mut ledger, DUE + 1);
        owe(&mut ledger, owed("security:s2", DUE + DAY), "d2", DUE + 1);
        assert_eq!(
            ledger.len(),
            1,
            "a must filed again was added twice: {ledger:?}"
        );
        assert_eq!(
            (ledger[0].due, ledger[0].first.as_str()),
            (DUE + DAY, "d1"),
            "a must filed again didn't take its new date and keep its first day"
        );
        assert_eq!(
            late(&mut ledger, DUE + DAY + 1).len(),
            1,
            "a must moved to a new date wasn't said late again past it"
        );
    }

    /// One said not on it, filed again, is said again should its owner
    /// still not be on it: filing it again clears what was said.
    #[test]
    fn a_must_said_not_on_it_and_filed_again_is_said_again() {
        let mut ledger = Vec::new();
        let dateless = || Owed {
            due: None,
            ..owed("security:s3", DUE)
        };
        owe(&mut ledger, dateless(), "d1", DAY);
        let first = late(&mut ledger, DAY + 1);
        owe(&mut ledger, dateless(), "d2", 2 * DAY);
        assert_eq!(
            (first.len(), late(&mut ledger, 2 * DAY + 1).len()),
            (1, 1),
            "a must its owner isn't on wasn't said, or wasn't said again once filed again"
        );
    }

    /// A miss's ask and a queue's are drags as a measure's are, so a
    /// repeat of any of them is counted on its own line.
    #[test]
    fn a_drag_of_any_kind_filed_again_after_it_closed_reopens_its_own_line() {
        for key in [
            "hour:miss:the host crashed",
            "hour:queue:core",
            "hour:causes-recurring:racy test",
        ] {
            let drag = || Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            };
            let mut ledger = Vec::new();
            owe(&mut ledger, drag(), "d1", DAY);
            ledger[0].late = true;
            // Said past the very time it's filed again with, so only
            // forgetting it on reopening can say it again.
            ledger[0].said_past = Some(DUE + 3 * DAY);
            ledger[0].put_to = vec!["S".to_owned()];
            let said = done(&mut ledger, key, Some("core #6000"), 2 * DAY).map_err(|f| f.exit);
            assert_eq!(
                (said, ledger[0].closed, ledger[0].fixed.as_deref()),
                (
                    Ok(format!("cadence: {key} is done, by core #6000")),
                    Some(2 * DAY),
                    Some("core #6000")
                ),
                "{key} closed by its owner didn't keep when, or the fix named"
            );
            let again = Owed {
                due: Some(DUE + 3 * DAY),
                says: format!("{key} is back"),
                owner: "T".to_owned(),
                ..drag()
            };
            owe(&mut ledger, again, "d3", 3 * DAY);
            let entry = &ledger[0];
            assert_eq!(
                (
                    ledger.len(),
                    entry.open,
                    entry.reopened,
                    entry.first.as_str()
                ),
                (1, true, 1, "d3"),
                "{key} filed again after it closed opened a second line: {ledger:?}"
            );
            assert_eq!(
                (
                    entry.due,
                    entry.words.as_str(),
                    entry.closed,
                    entry.fixed.as_deref()
                ),
                (DUE + 3 * DAY, format!("{key} is back").as_str(), None, None),
                "{key} reopened kept its closed run's date, words or fix: {entry:?}"
            );
            assert_eq!(
                (entry.owner.as_deref(), entry.evidence.as_str()),
                (Some("T"), "filed by T with `cadence owe`"),
                "{key} reopened with a new owner still named the old: {entry:?}"
            );
            assert!(
                !entry.late && entry.said_past.is_none() && entry.put_to.is_empty(),
                "{key} reopened still read as late or past its time from its closed run: {entry:?}"
            );
        }
    }

    /// A root fix often lands after the hour closed its class, which fell
    /// under the bar; naming it then still holds the class.
    #[test]
    fn a_fix_named_after_the_hour_closed_its_drag_is_kept() {
        let key = "hour:causes-recurring:test passes undone";
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            },
            "d1",
            DAY,
        );
        assert!(settle(&mut ledger, key), "the hour couldn't close its drag");
        let bare = done(&mut ledger, key, None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (bare, ledger[0].closed),
            (Err(Exit::NotFound), None),
            "a bare --done on a closed drag held it, though it named no fix"
        );
        let said = done(&mut ledger, key, Some("core #6000"), 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (said, ledger[0].closed, ledger[0].fixed.as_deref()),
            (
                Ok(format!(
                    "cadence: {key} was closed already, and is now held by core #6000"
                )),
                Some(2 * DAY),
                Some("core #6000")
            ),
            "a fix named after the hour closed the drag wasn't kept"
        );
        assert!(!ledger[0].open, "naming the fix opened the drag again");
    }

    /// A line the hour holds to a fix shown keeps the fix its owner names
    /// and stays open, closing once an hour finds it back in; one the hour
    /// closed back unexplained takes a fix named after, counted fixed.
    #[test]
    fn a_fix_named_for_a_line_held_to_a_fix_waits_for_the_hour() {
        // A drag on a slip the hour holds to a fix, filed on the axis the
        // hour gives it.
        let key = "hour:drift";
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                axis: crate::hour::measures::Class::Slip.name().to_owned(),
                ..owed(key, DUE)
            },
            "d1",
            DAY,
        );
        let said = done(&mut ledger, key, Some("core #6000"), 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (said, ledger[0].open, ledger[0].shown.word.clone()),
            (
                Ok(format!(
                    "cadence: {key} is fixed by core #6000, closing once an hour finds it \
                     back in, or carries it no more once it reads its source or a day after \
                     it was last red"
                )),
                true,
                Some(Word {
                    said: Said::Fix("core #6000".to_owned()),
                    at: 2 * DAY
                })
            ),
            "a fix named for a line held to a fix closed it, or wasn't kept"
        );
        ledger[0].open = false;
        ledger[0].shown.ended = Some(crate::findings::shown::Ended {
            how: How::Unexplained,
            at: 3 * DAY,
        });
        let said = done(&mut ledger, key, Some("core #6001"), 4 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (
                said,
                ledger[0].open,
                ledger[0].shown.ended.map(|ended| ended.how)
            ),
            (
                Ok(format!(
                    "cadence: {key} was closed back unexplained, and is now counted fixed by \
                     core #6001"
                )),
                false,
                Some(How::Fixed)
            ),
            "a fix named for a line closed back unexplained wasn't counted"
        );
    }

    /// The hour files an ask a message about each claim of his rule, so a
    /// key ending in `:` closes every open must under it at once, and
    /// nothing outside it, while an exact key still closes itself alone.
    #[test]
    fn a_key_ending_in_a_colon_closes_every_open_must_under_it() {
        let prefix = "hour:rulings-unsourced:";
        let mut ledger = Vec::new();
        for key in [
            "hour:rulings-unsourced:T6E7X6:0000000a",
            "hour:rulings-unsourced:5UTLKM:0000000b",
            "hour:rulings-unsourcedness",
            "hour:drift",
        ] {
            let drag = Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            };
            owe(&mut ledger, drag, "d1", DAY);
        }
        let mut own = ledger[0].clone();
        own.key = format!("{prefix}A2VLJN:0000000c");
        own.kind = None;
        ledger.push(own);
        let said = done(&mut ledger, prefix, None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            said,
            Ok(format!(
                "cadence: 2 open under {prefix} are done: {prefix}T6E7X6:0000000a, \
                 {prefix}5UTLKM:0000000b"
            )),
            "a key ending in a colon didn't close every must under it, or didn't name each"
        );
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            [
                "hour:rulings-unsourcedness",
                "hour:drift",
                "hour:rulings-unsourced:A2VLJN:0000000c",
            ],
            "a must under the key stayed open, or one outside it, or a finding of cadence's own \
             under it, closed"
        );
        assert_eq!(
            ledger[0].closed,
            Some(2 * DAY),
            "a drag closed under its key's opening didn't keep when"
        );
        let again = done(&mut ledger, prefix, None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            again,
            Err(Exit::NotFound),
            "a key ending in a colon with no must open under it was said done"
        );
        let exact = done(&mut ledger, "hour:drift", None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (exact, ledger[2].open, ledger[3].open),
            (Ok("cadence: hour:drift is done".to_owned()), true, false),
            "an exact key didn't close itself alone"
        );
    }

    /// A must filed as a key ending in `:` is closed by that key alone,
    /// rather than the key only ever closing every must under it, so one
    /// filed so can still be closed and none beside it is closed unasked.
    #[test]
    fn a_must_filed_as_a_key_ending_in_a_colon_closes_alone() {
        let key = "hour:rulings-unsourced:T6E7X6:";
        let mut ledger = Vec::new();
        for filed in [key, "hour:rulings-unsourced:T6E7X6:0000000a"] {
            owe(&mut ledger, owed(filed, DUE), "d1", DAY);
        }
        let said = done(&mut ledger, key, None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (said, ledger[0].open, ledger[1].open),
            (Ok(format!("cadence: {key} is done")), false, true),
            "a must filed as a key ending in a colon wasn't closed by it alone, or one under it \
             closed with it"
        );
    }

    /// A key ending in `:` closes at once only the asks about claims of his
    /// rule, every sender's or one sender's, so a prefix such as `hour:` is
    /// refused rather than closing every owner's musts, and closes nothing.
    #[test]
    fn only_the_asks_about_claims_close_under_a_prefix() {
        let mut ledger = Vec::new();
        for key in [
            "hour:rulings-unsourced:T6E7X6:0000000a",
            "hour:rulings-unsourced:5UTLKM:0000000b",
            "hour:drift",
        ] {
            owe(&mut ledger, owed(key, DUE), "d1", DAY);
        }
        for prefix in [
            "hour:",
            "hour:rulings:",
            "hour:rulings-unsourced:T6E7X6:0000000a:",
        ] {
            let said = done(&mut ledger, prefix, None, 2 * DAY).map_err(|f| f.exit);
            assert!(
                matches!(said, Err(Exit::Usage)) && ledger.iter().all(|e| e.open),
                "a prefix outside the asks about claims closed a must, or wasn't refused: \
                 {prefix} gave {said:?}"
            );
        }
        let one = done(&mut ledger, "hour:rulings-unsourced:T6E7X6:", None, 2 * DAY);
        let open: Vec<bool> = ledger.iter().map(|e| e.open).collect();
        assert_eq!(
            (one.is_ok(), open),
            (true, vec![false, true, true]),
            "one sender's prefix didn't close that sender's asks alone"
        );
    }

    /// A finding of cadence's own filed as a key ending in `:`, outside the
    /// asks about claims, still takes its fix, as any other key does, and
    /// closes once its figure is back, rather than being refused as a prefix.
    #[test]
    fn a_finding_filed_as_a_key_ending_in_a_colon_takes_its_fix() {
        let mut ledger = Vec::new();
        let found = crate::judge::Finding {
            key: "crashes:tex:".to_owned(),
            bar: None,
            before: None,
            now: 1.0,
            words: "tex crashed".to_owned(),
        };
        findings::update(
            &mut ledger,
            &day("d1", DAY),
            &[found],
            &BTreeMap::new(),
            &BTreeSet::new(),
        );
        let fixed = done(&mut ledger, "crashes:tex:", Some("core #6000"), DAY);
        let waits = "cadence: crashes:tex: is fixed by core #6000, closing once its figure is \
                     back two days";
        assert_eq!(
            fixed.map_err(|f| f.exit),
            Ok(waits.to_owned()),
            "a finding filed as a key ending in `:` wasn't taken as fixed by its fix"
        );
        assert_eq!(
            ledger[0].fixed.as_deref(),
            Some("core #6000"),
            "a finding filed as a key ending in `:` didn't keep its fix"
        );
    }

    /// Only a class of cause is held by its fix, so a fix named for another
    /// drag the hour closed is refused, as before, rather than said held.
    #[test]
    fn a_fix_named_after_the_hour_closed_another_drag_is_unfiled() {
        let key = "hour:drift";
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            },
            "d1",
            DAY,
        );
        assert!(settle(&mut ledger, key), "the hour couldn't close its drag");
        let said = done(&mut ledger, key, Some("core #6000"), 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            (said, ledger[0].closed, ledger[0].fixed.as_deref()),
            (Err(Exit::NotFound), None, None),
            "a drag that no fix holds was said held once the hour closed it"
        );
    }

    /// The hour closes an ask of a measure cadence makes no more, and its
    /// owner's word on it afterwards, with a fix or none, is told so
    /// rather than that no such key is filed, which reads as a key
    /// mistyped; one never filed is still no key.
    #[test]
    fn a_word_on_an_ask_of_a_measure_withdrawn_is_told_it_was_closed() {
        let key = "hour:asks-unproven:CELL:0000000a";
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            },
            "d1",
            DAY,
        );
        assert!(settle(&mut ledger, key), "the hour couldn't close its drag");
        let told = format!(
            "cadence: {key} was closed already, as cadence makes its measure no more, so \
             nothing is held"
        );
        for fix in [None, Some("core #6000")] {
            assert_eq!(
                done(&mut ledger, key, fix, 2 * DAY).map_err(|f| f.exit),
                Ok(told.clone()),
                "a word on a withdrawn measure's ask, its fix {fix:?}, read as a key unknown"
            );
        }
        assert_eq!(
            done(&mut ledger, "hour:slips", None, 2 * DAY).map_err(|f| f.exit),
            Err(Exit::NotFound),
            "a withdrawn measure's key that was never filed was said closed"
        );
    }

    /// The hour closes an ask of the pains said again, which it asks no
    /// one of now, saying so to the journal alone. Its owner, asked
    /// before to say what fixed it, is told the same when it does, with
    /// a fix or none, and its fix holds nothing; a key never filed is
    /// still no key (round 20261216T041313, F3, F11, F15).
    #[test]
    fn a_word_on_an_ask_the_hour_asks_no_one_of_now_is_told_it_was_closed() {
        let key = "hour:pains-said-again";
        let told = format!(
            "cadence: {key} was closed already, as the hour asks no one of its measure now, \
             so nothing is held"
        );
        for fix in [None, Some("core #6000")] {
            let mut ledger = Vec::new();
            assert_eq!(
                done(&mut ledger, key, fix, 2 * DAY).map_err(|f| f.exit),
                Err(Exit::NotFound),
                "a key the hour asks no one of, never filed, was said closed"
            );
            owe(
                &mut ledger,
                Owed {
                    kind: "drag".to_owned(),
                    ..owed(key, DUE)
                },
                "d1",
                DAY,
            );
            assert!(settle(&mut ledger, key), "the hour couldn't close its drag");
            assert_eq!(
                (
                    done(&mut ledger, key, fix, 2 * DAY).map_err(|f| f.exit),
                    ledger[0].fixed.as_deref()
                ),
                (Ok(told.clone()), None),
                "a word on an ask the hour asks no one of now, its fix {fix:?}, read as a \
                 key unknown, or its fix was held"
            );
        }
    }

    /// A class of cause closed with no fix named is asked again the next
    /// hour that still finds it, and its owner is told so.
    #[test]
    fn a_class_closed_with_no_fix_says_it_holds_only_till_the_next_hour() {
        let key = "hour:causes-recurring:test passes undone";
        let mut ledger = Vec::new();
        owe(
            &mut ledger,
            Owed {
                kind: "drag".to_owned(),
                ..owed(key, DUE)
            },
            "d1",
            DAY,
        );
        let said = done(&mut ledger, key, None, 2 * DAY).map_err(|f| f.exit);
        assert_eq!(
            said,
            Ok(format!(
                "cadence: {key} is done, but with no fix named the next hour that still \
                 finds it asks again"
            )),
            "a bare close of a class read as the week's hold"
        );
    }
}
