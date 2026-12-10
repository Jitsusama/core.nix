//! What a disk's account is held to: the most its machine says the
//! disk may have in use, each class and each folder of a class may hold
//! of its own, the classes may share, and no class may have counted.
//!
//! Judged where the account is read, against the count kept and the
//! disk as it is, so a budget changed holds from the next reading with
//! no count between. A disk the machine's guard hasn't counted is held
//! to none: with no class counted, all it stores would read as what no
//! class has.

use crate::accounting::Account;
use crate::config::Budgets;
use serde_json::{Value, json};

/// What a budget is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// All of the disk that's in use.
    Used,
    /// What a class holds of its own.
    Class(String),
    /// The folder holding most of its own in a class that counts each
    /// apart: the one every other is within its budget if it is.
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

/// Everything `budgets` holds `account` to, with what each holds: the
/// disk's use first, then each class by name with the largest of its
/// folders and each folder past what one may hold, the one holding
/// most first, then what the classes share and what none has counted.
/// A class with a budget that the count kept doesn't hold, declared
/// since, is judged once it's counted.
#[must_use]
pub fn held(account: &Account, budgets: &Budgets) -> Vec<Held> {
    if account.counted_at.is_none() {
        return Vec::new();
    }
    let of = |size: &crate::units::Size| size.of(account.size);
    let mut all = Vec::new();
    let mut hold = |what: What, holds: u64, may: u64| all.push(Held { what, holds, may });
    if let Some(may) = &budgets.used {
        hold(What::Used, account.used(), of(may));
    }
    for class in &account.classes {
        if let Some(may) = budgets.classes.get(&class.name) {
            hold(What::Class(class.name.clone()), class.own, of(may));
        }
        let Some(may) = budgets.each.get(&class.name).map(of) else {
            continue;
        };
        let most = class.items.iter().map(|item| item.own).max().unwrap_or(0);
        hold(What::Largest(class.name.clone()), most, may);
        let mut past: Vec<_> = class.items.iter().filter(|item| item.own > may).collect();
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
