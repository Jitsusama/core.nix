//! What a disk's account is held to: the most the disk may have in
//! use, which is the guard's own two lines for it, where it stops
//! being healthy and its `budget`, and the most its machine says each
//! class and each folder of a class may hold of its own, the classes
//! may share, and no class may have counted.
//!
//! Judged where the account is read, against the count kept and the
//! disk as it is, so a budget changed holds from the next reading with
//! no count between. The disk's use needs no count, so it is judged on
//! any disk. The rest are judged only once the machine's guard has
//! counted the disk: with no class counted, all it stores would read
//! as what no class has. What is written after a count reads as not
//! yet counted until the next, and what is cleared stays in its class.

use crate::accounting::Account;
use crate::config::Budgets;
use crate::units::Size;
use serde_json::{Value, json};

/// What a budget is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// All of the disk that's in use, against the most that leaves it
    /// healthy: past it the guard reclaims.
    Healthy,
    /// All of the disk that's in use, against the guard's budget: past
    /// it the guard names what holds the disk.
    Used,
    /// What a class holds of its own.
    Class(String),
    /// The folder holding most of its own in a class that counts each
    /// apart, where none is past what each may hold: every other is
    /// within it too.
    Largest(String),
    /// One folder that holds more of its own than each of its class
    /// may.
    Item { class: String, name: String },
    /// What more than one class holds.
    Between,
    /// What no class has counted.
    Uncounted,
}

/// One thing held to a budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub what: What,
    /// What it holds, and the most it may.
    pub holds: u64,
    pub may: u64,
}

impl Held {
    /// How far past its budget it is: nothing while within it.
    #[must_use]
    pub fn over(&self) -> u64 {
        self.holds.saturating_sub(self.may)
    }

    /// As one of the account's `budgets`.
    #[must_use]
    pub fn json(&self) -> Value {
        let (on, class, item) = match &self.what {
            What::Healthy => ("healthy", None, None),
            What::Used => ("used", None, None),
            What::Class(class) => ("class", Some(class), None),
            What::Largest(class) => ("largest", Some(class), None),
            What::Item { class, name } => ("item", Some(class), Some(name)),
            What::Between => ("shared_between_classes", None, None),
            What::Uncounted => ("uncounted", None, None),
        };
        json!({
            "on": on,
            "class": class,
            "item": item,
            "bytes": self.holds,
            "budget_bytes": self.may,
            "over_bytes": self.over(),
        })
    }
}

/// Whether `budgets` holds anything a count is needed to judge.
#[must_use]
pub fn need_a_count(budgets: &Budgets) -> bool {
    budgets != &Budgets::default()
}

/// The guard's own lines for a disk's use, which the account reads
/// beside its budgets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lines {
    /// The free room under which the disk is no longer healthy.
    pub healthy: Option<Size>,
    /// The use past which the guard names what holds the disk.
    pub budget: Option<Size>,
}

/// Everything `account` is held to, with what each holds: the disk's
/// use against each of the guard's own `lines` first; then, from
/// `budgets` and on a disk that was counted, each class as the account
/// lists them, with each folder past what one may hold, the one
/// holding most first, or the largest of its folders where none is;
/// then what the classes share and what none has counted. The count's own rows, for swap
/// files and for what lies in no class, are held as classes are. A
/// class with a budget that the count kept doesn't hold, declared
/// since, is judged once it's counted, and one that counted no folder
/// apart has none to hold to what each may.
#[must_use]
pub fn held(account: &Account, budgets: &Budgets, lines: Lines) -> Vec<Held> {
    let of = |size: &Size| size.of(account.size);
    let mut all = Vec::new();
    let mut hold = |what: What, holds: u64, may: u64| all.push(Held { what, holds, may });
    if let Some(free) = &lines.healthy {
        let may = account.size.saturating_sub(of(free));
        hold(What::Healthy, account.used(), may);
    }
    if let Some(may) = &lines.budget {
        hold(What::Used, account.used(), of(may));
    }
    if account.counted_at.is_none() {
        return all;
    }
    for class in &account.classes {
        if let Some(may) = budgets.classes.get(&class.name) {
            hold(What::Class(class.name.clone()), class.own, of(may));
        }
        let Some(may) = budgets.each.get(&class.name).map(of) else {
            continue;
        };
        let mut past: Vec<_> = class.items.iter().filter(|item| item.own > may).collect();
        if let (true, Some(most)) = (
            past.is_empty(),
            class.items.iter().map(|item| item.own).max(),
        ) {
            hold(What::Largest(class.name.clone()), most, may);
        }
        past.sort_by(|one, other| other.own.cmp(&one.own).then(one.name.cmp(&other.name)));
        for item in past {
            let what = What::Item {
                class: class.name.clone(),
                name: item.name.clone(),
            };
            hold(what, item.own, may);
        }
    }
    if let Some(may) = &budgets.shared_between_classes {
        hold(What::Between, account.between, of(may));
    }
    if let Some(may) = &budgets.uncounted {
        hold(What::Uncounted, account.uncounted(), of(may));
    }
    all
}
