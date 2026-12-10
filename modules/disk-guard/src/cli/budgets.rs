//! What `disk-guard account` says of the budgets its machine holds a
//! disk to: each thing held to one, what it holds, what it may, and
//! how far past that it is; and of the disk's use past a line, since
//! when, by the least it had in use each day its guards kept.

use super::Env;
use crate::accounting::Account;
use crate::budgets::{Held, Lines, What, held, need_a_count};
use crate::config::Config;
use crate::least::{Days, Since, since};
use crate::units::shown as size;
use serde_json::Value;
use std::path::Path;
use terminal_kit::Context;
use terminal_kit::layout::{self, Align};

/// Each thing held to a budget.
const BUDGETS: [(&str, Align); 4] = [
    ("HELD TO A BUDGET", Align::Left),
    ("HOLDS", Align::Right),
    ("MAY HOLD", Align::Right),
    ("OVER BY", Align::Right),
];

/// How many of a class's folders past their budget are listed; the
/// account's JSON holds all.
const LISTED: usize = 5;

/// What a machine holds a disk's account to, as its config says.
pub(super) struct Judged {
    /// Each thing held to a budget, with what it holds.
    held: Vec<Held>,
    /// Whether budgets wait on a count the disk hasn't had.
    uncounted: bool,
    /// The least the disk had in use each day, as the guards that watch
    /// it kept it: no day where none does, or none has beaten yet.
    least: Days,
}

impl Judged {
    /// Since when `one` has been past its line, as far as the days kept
    /// say: of the disk's use alone, which has days, and only past it.
    fn since(&self, one: &Held) -> Option<Since> {
        let of_use = matches!(one.what, What::Healthy | What::Used);
        if !of_use || one.over() == 0 {
            return None;
        }
        since(&self.least, one.may)
    }

    /// As one of the account's `budgets`: what `one` is and holds, and
    /// for a disk past its line the last day kept that it was within
    /// it as `last_within`, with how many days are kept since, each
    /// past it, as `days_past_since`; or, where no day kept had it
    /// within, how many were kept as `days_past` and the oldest of them
    /// as `past_each_day_since`, each a name with the one meaning it
    /// was first given. Either way the oldest day kept is
    /// `oldest_day_kept`: a day and no claim, since a day no guard ran
    /// has no reading.
    fn json(&self, one: &Held) -> Value {
        let since = self.since(one);
        let oldest = since.as_ref().and(self.least.keys().next().cloned());
        let (within, after, each) = match since {
            Some(Since::Within { day, after }) => (Some(day), Some(after), None),
            Some(Since::Each { days, oldest }) => (None, None, Some((days, oldest))),
            None => (None, None, None),
        };
        let mut said = one.json();
        said["last_within"] = within.into();
        said["days_past_since"] = after.into();
        said["days_past"] = each.as_ref().map(|(days, _)| *days).into();
        said["past_each_day_since"] = each.map(|(_, oldest)| oldest).into();
        said["oldest_day_kept"] = oldest.into();
        said
    }

    /// Since when the disk's use has been past each line it's past, a
    /// sentence for each and whose days they are, or nothing where
    /// it's within both or no day was kept. No more is said than the
    /// days do: the oldest was read from when its guard started, and a
    /// day no guard ran has no reading, so a disk past a line on each
    /// day kept says how many those are rather than "since before",
    /// and one last within it says how many days are kept since.
    fn lasting(&self) -> Option<String> {
        let line = |one: &Held| match one.what {
            What::Healthy => "what leaves it healthy",
            _ => "the guard's budget",
        };
        let said: Vec<String> = self
            .held
            .iter()
            .filter_map(|one| match self.since(one)? {
                Since::Within { day, after: 0 } => {
                    Some(format!("The disk was last within {} on {day}.", line(one)))
                }
                Since::Within { day, after: 1 } => Some(format!(
                    "The disk was last within {} on {day}, and past it on the one day \
                     kept since.",
                    line(one)
                )),
                Since::Within { day, after } => Some(format!(
                    "The disk was last within {} on {day}, and past it on each of the \
                     {after} days kept since.",
                    line(one)
                )),
                Since::Each { days: 1, oldest } => Some(format!(
                    "The disk was past {} on {oldest}, the one day its use is kept for.",
                    line(one)
                )),
                Since::Each { days, oldest } => Some(format!(
                    "The disk was past {} on each of the {days} days its use is kept for, \
                     the oldest {oldest}.",
                    line(one)
                )),
            })
            .collect();
        // A day here is UTC's, which west of it ends in the evening.
        (!said.is_empty()).then(|| format!("{} Days are UTC's.", said.join(" ")))
    }
}

/// The least the disk `account` is of had in use each day up to today,
/// from what the machine's guard kept and what the asking account's
/// did, of each place they watch that is on that disk still.
fn days(env: &Env, account: &Account) -> Days {
    // A disk that won't say which it is has no days kept as its own.
    let Ok(disk) = crate::pool::pool(&account.path) else {
        return Days::new();
    };
    let today = crate::swap::day(super::wall());
    // A place that won't say which disk it's on, as one unmounted
    // since, is on none: its days aren't this disk's to say.
    let on = |place: &Path| crate::pool::pool(place).ok();
    crate::least::of(disk, &[&env.system_state, &env.state], &today, on)
}

/// What the machine's config holds `account` to, with what each holds,
/// or why the config can't say.
///
/// # Errors
///
/// When the machine has a config that can't be read, or isn't one the
/// guard reads: what it holds the disk to is then not known, which is
/// another thing than holding it to nothing.
pub(super) fn of(env: &Env, account: &Account) -> Result<Judged, String> {
    let text = match std::fs::read_to_string(&env.system_config) {
        Ok(text) => text,
        // A machine with no guard of its own has no config, and so no
        // budget: its disks are held to nothing, as before there were any.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Judged {
                held: Vec::new(),
                uncounted: false,
                least: Days::new(),
            });
        }
        Err(error) => return Err(format!("{}: {error}", env.system_config.display())),
    };
    let config =
        Config::parse(&text).map_err(|why| format!("{}: {why}", env.system_config.display()))?;
    let budgets = &config.account.budgets;
    let lines = Lines {
        healthy: Some(config.bands.filling),
        budget: config.budget,
    };
    Ok(Judged {
        held: held(account, budgets, lines),
        uncounted: account.counted_at.is_none() && need_a_count(budgets),
        least: days(env, account),
    })
}

/// What the account's JSON says of its budgets: each thing held to
/// one as `budgets`, or null there and why as `budgets_unread` where
/// the machine's config can't say.
pub(super) fn json(env: &Env, account: &Account, answer: &mut Value) {
    match of(env, account) {
        Ok(judged) => {
            answer["budgets"] = judged.held.iter().map(|one| judged.json(one)).collect();
        }
        Err(why) => {
            answer["budgets"] = Value::Null;
            answer["budgets_unread"] = why.into();
        }
    }
}

/// What one thing held is called in the table.
fn named(what: &What) -> String {
    match what {
        What::Healthy => "the disk, to stay healthy".to_owned(),
        What::Used => "the disk, by the guard's budget".to_owned(),
        What::Class(class) => class.clone(),
        What::Largest(class) => format!("{class}: the largest"),
        What::Item { class, name } => format!("{class}: {name}"),
        What::Between => "shared between classes".to_owned(),
        What::Uncounted => "not yet counted".to_owned(),
    }
}

/// One row: the thing, what it holds, what it may and how far past
/// that it is, left empty while it's within it.
fn row(name: String, one: &Held) -> Vec<String> {
    let over = match one.over() {
        0 => String::new(),
        over => size(over),
    };
    vec![name, size(one.holds), size(one.may), over]
}

/// The table's rows. Of a class's folders past their budget, those
/// past the first few are said as how many more.
fn rows(held: &[Held]) -> Vec<Vec<String>> {
    let past = |class: &String| {
        let of_it =
            |one: &&Held| matches!(&one.what, What::Item { class: its, .. } if its == class);
        held.iter().filter(of_it).count()
    };
    let mut rows = Vec::new();
    // How many of the class being listed are, and which class that is.
    let mut listed = (0, None);
    for one in held {
        let What::Item { class, .. } = &one.what else {
            rows.push(row(named(&one.what), one));
            continue;
        };
        if listed.1 != Some(class) {
            listed = (0, Some(class));
        }
        listed.0 += 1;
        if listed.0 <= LISTED {
            rows.push(row(named(&one.what), one));
        } else if listed.0 == past(class) {
            let more = format!("{class}: {} more past it", listed.0 - LISTED);
            rows.push(vec![more, String::new(), size(one.may), String::new()]);
        }
    }
    rows
}

/// Whether anything is past its budget, in a sentence, and where
/// something counted is, that a count is what shows it mended: the
/// classes are as last counted, so what was cleared since still reads
/// as held, and what was written since as not yet counted.
fn said(held: &[Held]) -> String {
    let over = || held.iter().filter(|one| one.over() > 0);
    let said = match over().count() {
        0 => return "Each is within what its machine says it may hold.".to_owned(),
        1 => "One holds more than its machine says it may.".to_owned(),
        over => format!("{over} hold more than their machine says they may."),
    };
    if over().all(|one| matches!(one.what, What::Healthy | What::Used)) {
        return said;
    }
    format!(
        "{said} The classes are as last counted: what was cleared since shows once the \
         disk is counted again, which root can ask with --count."
    )
}

/// What the account says of its budgets in words: the table and the
/// sentence under it, nothing where the machine holds it to none, and
/// why where its config can't say what it holds it to.
pub(super) fn blocks(env: &Env, account: &Account, context: &Context) -> Vec<Vec<String>> {
    let prose = |said: &str| layout::paragraph(said, 0, context.room.for_prose());
    let judged = match of(env, account) {
        Ok(judged) => judged,
        Err(why) => {
            let unread = format!(
                "What this machine holds the disk to couldn't be read, so nothing here is \
                 judged against it: {why}"
            );
            return vec![prose(&unread)];
        }
    };
    let mut blocks = Vec::new();
    if !judged.held.is_empty() {
        let rows = rows(&judged.held);
        blocks.push(layout::table_in(
            &BUDGETS,
            &rows,
            &context.out,
            context.room,
            &[],
        ));
        blocks.push(prose(&said(&judged.held)));
        if let Some(lasting) = judged.lasting() {
            blocks.push(prose(&lasting));
        }
    }
    if judged.uncounted {
        blocks.push(prose(
            "What its classes may hold isn't judged until the machine's guard has counted \
             this disk.",
        ));
    }
    blocks
}
