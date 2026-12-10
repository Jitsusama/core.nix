//! What `disk-guard account` says of the budgets its machine holds a
//! disk to: each thing held to one, what it holds, what it may, and
//! how far past that it is.

use super::Env;
use crate::accounting::Account;
use crate::budgets::{Held, Lines, What, held, need_a_count};
use crate::config::Config;
use crate::units::shown as size;
use serde_json::Value;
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
    })
}

/// What the account's JSON says of its budgets: each thing held to
/// one as `budgets`, or null there and why as `budgets_unread` where
/// the machine's config can't say.
pub(super) fn json(env: &Env, account: &Account, answer: &mut Value) {
    match of(env, account) {
        Ok(judged) => answer["budgets"] = judged.held.iter().map(Held::json).collect(),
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
    }
    if judged.uncounted {
        blocks.push(prose(
            "What its classes may hold isn't judged until the machine's guard has counted \
             this disk.",
        ));
    }
    blocks
}
