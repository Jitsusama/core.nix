//! What `disk-guard account` says of the budgets its machine holds a
//! disk to: each thing held to one, what it holds, what it may, and
//! how far past that it is.

use super::Env;
use crate::accounting::Account;
use crate::budgets::{Held, What, held};
use crate::units::shown as size;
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

/// What the machine's config holds `account` to, with what each holds.
pub(super) fn of(env: &Env, account: &Account) -> Vec<Held> {
    // A machine with no guard of its own has no config, and so no
    // budget: its disks are held to nothing, as before there were any.
    let Ok(config) = super::read_config(&env.system_config) else {
        return Vec::new();
    };
    held(account, &config.account.budgets)
}

/// What one thing held is called in the table.
fn named(what: &What) -> String {
    match what {
        What::Used => "the disk, in use".to_owned(),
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

/// The table's rows. A class's largest folder is left out where
/// folders past their budget are listed, the first of which it is, and
/// those past the first few are said as how many more.
fn rows(held: &[Held]) -> Vec<Vec<String>> {
    let past = |class: &String| {
        let of_it =
            |one: &&Held| matches!(&one.what, What::Item { class: its, .. } if its == class);
        held.iter().filter(of_it).count()
    };
    let mut rows = Vec::new();
    let mut listed = 0;
    for one in held {
        match &one.what {
            What::Largest(class) if past(class) > 0 => listed = 0,
            What::Item { class, .. } => {
                listed += 1;
                if listed <= LISTED {
                    rows.push(row(named(&one.what), one));
                } else if listed == past(class) {
                    let more = format!("{class}: {} more past it", listed - LISTED);
                    rows.push(vec![more, String::new(), size(one.may), String::new()]);
                }
            }
            _ => rows.push(row(named(&one.what), one)),
        }
    }
    rows
}

/// Whether anything is past its budget, in a sentence.
fn said(held: &[Held]) -> String {
    let largest = |one: &&Held| matches!(one.what, What::Largest(_));
    let over = held.iter().filter(|one| one.over() > 0 && !largest(one));
    match over.count() {
        0 => "Each is within what its machine says it may hold.".to_owned(),
        1 => "One holds more than its machine says it may.".to_owned(),
        over => format!("{over} hold more than their machine says they may."),
    }
}

/// What the account says of its budgets in words: the table and the
/// sentence under it, or nothing where the machine holds it to none.
pub(super) fn blocks(env: &Env, account: &Account, context: &Context) -> Vec<Vec<String>> {
    let held = of(env, account);
    if held.is_empty() {
        return Vec::new();
    }
    let table = layout::table_in(&BUDGETS, &rows(&held), &context.out, context.room, &[]);
    let said = layout::paragraph(&said(&held), 0, context.room.for_prose());
    vec![table, said]
}
