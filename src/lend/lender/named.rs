//! Which lend of a lend file is a machine's own.
//!
//! A lend says the machines it is for by the `prefix` their names
//! start with, as the machines one provider makes, or by the `name`
//! of one machine, whole. A machine's lend is the one naming it
//! whole, and where none does, the one whose prefix is the longest
//! that starts its name; where more than one lend says that, none is
//! its own, and it is lent by none.

use serde::Deserialize;

use super::{LENT_BY_NONE, Written};

impl Written {
    /// Which of its lends is `machine`'s: the one that names it whole,
    /// and where none does, of those whose prefix starts its name, the
    /// one whose prefix is longest. So a lend for one machine stands
    /// beside the lend its provider's machines share, and is no other
    /// machine's, whatever its name starts with. Two prefixes that
    /// start one name differ only in length, so the longest is its own
    /// unless more than one lend says it.
    pub(super) fn names(&self, machine: &str) -> Named<'_> {
        let whole = || {
            self.vms
                .iter()
                .filter(|vm| matches!(&vm.whom, Whom::Name(name) if name == machine))
        };
        match (whole().next(), whole().count()) {
            (Some(vm), 1) => return Named::By(vm),
            (Some(_), lends) => {
                return Named::BySeveral(Doubled {
                    lends,
                    prefix: None,
                });
            }
            (None, _) => {}
        }
        let starting = || {
            self.vms.iter().filter_map(|vm| match &vm.whom {
                Whom::Prefix(prefix) if machine.starts_with(prefix.as_str()) => Some((prefix, vm)),
                Whom::Prefix(_) | Whom::Name(_) => None,
            })
        };
        let Some(longest) = starting().map(|(prefix, _)| prefix.len()).max() else {
            return Named::ByNone;
        };
        let mut longest = starting().filter(|(prefix, _)| prefix.len() == longest);
        match (longest.next(), longest.count()) {
            (None, _) => Named::ByNone,
            (Some((_, vm)), 0) => Named::By(vm),
            (Some((prefix, _)), more) => Named::BySeveral(Doubled {
                lends: more + 1,
                prefix: Some(prefix),
            }),
        }
    }
}

/// Which lend of a file is one machine's ([`Written::names`]).
#[derive(Debug)]
pub(super) enum Named<'a> {
    /// No lend names it whole, and no lend's prefix starts its name.
    ByNone,
    /// The one lend that names it whole, or where none does, the one
    /// whose prefix is the longest that starts its name.
    By(&'a Vm),
    /// More than one lend names it whole, or says the longest prefix
    /// that starts its name, so none of them is its own.
    BySeveral(Doubled<'a>),
}

/// The lends that leave a machine with none of its own, each saying
/// what another says.
#[derive(Debug)]
pub(super) struct Doubled<'a> {
    /// How many say it.
    lends: usize,
    /// The prefix they say, the longest that starts the machine's
    /// name; none where they name the machine whole.
    prefix: Option<&'a str>,
}

impl Doubled<'_> {
    /// Why `machine` is lent by none of them, naming what is said more
    /// than once for whoever mends the file. The lend's refusal and
    /// the hand's say it alike.
    pub(super) fn why(&self, machine: &str) -> String {
        let lends = self.lends;
        match self.prefix {
            Some(prefix) => format!(
                "{lends} lends here say the prefix {prefix:?}, the longest that starts \
                 {machine}{LENT_BY_NONE}"
            ),
            None => format!("{lends} lends here name {machine} whole{LENT_BY_NONE}"),
        }
    }
}

/// Which machines a lend is for, as it says them.
#[derive(Debug)]
pub(super) enum Whom {
    /// Each whose name starts so, as the machines one provider makes.
    Prefix(String),
    /// The one machine named so, whole, and no other its name starts.
    Name(String),
}

/// A lend as its file says it, before it is held to saying a prefix or
/// a name ([`Vm`]).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VmSaid {
    /// The start of the names of the machines it is for.
    #[serde(default)]
    prefix: Option<String>,
    /// The whole name of the one machine it is for.
    #[serde(default)]
    name: Option<String>,
    /// As [`Vm`] keeps it.
    budget: String,
    /// As [`Vm`] keeps it.
    #[serde(default)]
    also: Vec<String>,
    /// As [`Vm`] keeps it.
    requests_a_day: u64,
    /// As [`Vm`] keeps it.
    #[serde(default)]
    usd_a_day: Option<f64>,
    /// As [`Vm`] keeps it.
    #[serde(default)]
    hands: Option<String>,
}

impl TryFrom<VmSaid> for Vm {
    type Error = &'static str;

    /// A lend says a prefix or a name: one that says both can't say
    /// which it means, and one that says neither, or a name that is
    /// empty, is for no machine, so the file that holds it isn't taken.
    fn try_from(said: VmSaid) -> Result<Self, Self::Error> {
        let whom = match (said.prefix, said.name) {
            (Some(prefix), None) => Whom::Prefix(prefix),
            (None, Some(name)) if !name.is_empty() => Whom::Name(name),
            (None, Some(_)) => return Err("a lend's name is a machine's whole name, never empty"),
            (Some(_), Some(_)) => return Err("a lend says a prefix or a name, never both"),
            (None, None) => return Err("a lend says a prefix or a name"),
        };
        Ok(Self {
            whom,
            budget: said.budget,
            also: said.also,
            requests_a_day: said.requests_a_day,
            usd_a_day: said.usd_a_day,
            hands: said.hands,
        })
    }
}

/// The machines one lend is for.
#[derive(Debug, Deserialize)]
#[serde(try_from = "VmSaid")]
pub(super) struct Vm {
    /// Which machines: those a prefix starts, or one named whole.
    pub(super) whom: Whom,
    /// The budget their requests go through where they name none.
    pub(super) budget: String,
    /// The other budgets they may name, as a forge beside their models.
    pub(super) also: Vec<String>,
    /// How many requests each may make a day, through all its budgets.
    pub(super) requests_a_day: u64,
    /// How many dollars of model calls each may spend a day, by UTC,
    /// past which each is refused; none where it may make none.
    pub(super) usd_a_day: Option<f64>,
    /// The budget each is handed to lend itself from, its key with it,
    /// where it takes one ([`super::Lender::handing`]); none where it borrows
    /// every call through this machine.
    pub(super) hands: Option<String>,
}
