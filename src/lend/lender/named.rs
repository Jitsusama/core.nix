//! Which lend of a lend file is a machine's own.
//!
//! A lend says the machines it is for by the `prefix` their names
//! start with, as the machines one provider makes, or by the `name`
//! of one machine, whole. A machine's lend is the one naming it
//! whole, and where none does, the one whose prefix is the longest
//! that starts its name; where more than one lend says that, none is
//! its own, and it is lent by none.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use super::{Budget, LENT_BY_NONE, Written, unparsed};

/// What may be lent as its file says it, before each of its lends is
/// held to saying a prefix or a name ([`Written::of`]).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Said {
    /// The machines lent to.
    vms: Vec<VmSaid>,
    /// The budgets they may be lent through, by name.
    budgets: BTreeMap<String, Budget>,
}

impl Written {
    /// What `text`, a lend file's, lends, beside the JSON it is. Where
    /// it isn't JSON, or the JSON is no lend, why says the kind of
    /// fault and the line and column it is at, never the words found
    /// there; where one of its lends says no prefix or name it can be
    /// held to, which lend and what it says wrong ([`Self::of`]).
    pub(super) fn of_text(text: &[u8]) -> Result<(serde_json::Value, Self), String> {
        let raw: serde_json::Value =
            serde_json::from_slice(text).map_err(|error| unparsed(&error))?;
        // A lend is read of the JSON, as it always was, so what is
        // taken is unchanged; what is read so has no place in the text,
        // so a fault is found again in the text for where it is. The
        // text is read in its own order and stops at a key said twice,
        // which the JSON keeps the last of, so its place is said only
        // where it stops at a fault that reads as this one does.
        let said = Said::deserialize(&raw).map_err(|unplaced| {
            let placed = serde_json::from_slice::<Said>(text)
                .err()
                .filter(|placed| reads_alike(placed, &unplaced));
            unparsed(placed.as_ref().unwrap_or(&unplaced))
        })?;
        Self::held(said).map(|written| (raw, written))
    }

    /// What `raw` lends, where it is a lend and each of its lends says
    /// a prefix or a name; why otherwise, as [`Self::of_text`] says it
    /// with no place, JSON read already having none.
    pub(super) fn of(raw: &serde_json::Value) -> Result<Self, String> {
        Said::deserialize(raw)
            .map_err(|error| unparsed(&error))
            .and_then(Self::held)
    }

    /// `said`, each of its lends held to a prefix or a name. The first
    /// that can't be is said by where it stands among them and by a
    /// reason written here, since no parser's words are kept and the
    /// file isn't taken until whoever mends it knows which to mend.
    fn held(said: Said) -> Result<Self, String> {
        let vms = said
            .vms
            .into_iter()
            .enumerate()
            .map(|(before, vm)| {
                Vm::held(vm).map_err(|why| {
                    format!(
                        "it isn't a lend: of its vms, entry {} counting from 1 {why}",
                        before + 1
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            vms,
            budgets: said.budgets,
        })
    }

    /// Why some machine is lent by none whatever it asks, where more
    /// than one lend names one machine whole or says one prefix: the
    /// file says it of itself, so the node's health needn't wait for
    /// that machine to ask.
    pub(super) fn doubled(&self) -> Option<String> {
        self.vms.iter().find_map(|vm| {
            let lends = self
                .vms
                .iter()
                .filter(|other| other.whom == vm.whom)
                .count();
            (lends > 1).then(|| match &vm.whom {
                Whom::Name(name) => {
                    format!("{lends} lends here name {name:?} whole{LENT_BY_NONE}")
                }
                Whom::Prefix(prefix) => format!(
                    "{lends} lends here say the prefix {prefix:?}, so a machine it is the \
                     longest for is lent by none"
                ),
            })
        })
    }

    /// Which of its lends is `machine`'s: the one that names it whole,
    /// and where none does, of those whose prefix starts its name, the
    /// one whose prefix is longest. So a lend for one machine stands
    /// beside the lend its provider's machines share, and is no other
    /// machine's, whatever its name starts with. Two prefixes that
    /// start one name differ only in length, so the longest is its own
    /// unless more than one lend says it.
    pub(super) fn names(&self, machine: &str) -> Named<'_> {
        let mut whole = self
            .vms
            .iter()
            .filter(|vm| matches!(&vm.whom, Whom::Name(name) if name == machine));
        match (whole.next(), whole.count()) {
            (Some(vm), 0) => return Named::By(vm),
            (Some(_), more) => {
                return Named::BySeveral(Doubled {
                    lends: more + 1,
                    prefix: None,
                });
            }
            (None, _) => {}
        }
        // The longest prefix that starts its name, the first lend that
        // says it, and how many do.
        let mut own: Option<(&str, &Vm, usize)> = None;
        for vm in &self.vms {
            let Whom::Prefix(prefix) = &vm.whom else {
                continue;
            };
            if !machine.starts_with(prefix.as_str()) {
                continue;
            }
            own = match own {
                Some((longest, ..)) if longest.len() > prefix.len() => own,
                Some((longest, first, lends)) if longest.len() == prefix.len() => {
                    Some((longest, first, lends + 1))
                }
                Some(_) | None => Some((prefix, vm, 1)),
            };
        }
        match own {
            None => Named::ByNone,
            Some((_, vm, 1)) => Named::By(vm),
            Some((prefix, _, lends)) => Named::BySeveral(Doubled {
                lends,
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

/// Whether `placed`, a fault found reading a lend's text, reads as
/// `unplaced` does, the fault that reading its JSON found: the words
/// a parser says of each are compared and never kept or said.
fn reads_alike(placed: &serde_json::Error, unplaced: &serde_json::Error) -> bool {
    let place = format!(" at line {} column {}", placed.line(), placed.column());
    placed
        .to_string()
        .strip_suffix(&place)
        .is_some_and(|said| said == unplaced.to_string())
}

/// Which machines a lend is for, as it says them.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Whom {
    /// Each whose name starts so, as the machines one provider makes.
    Prefix(String),
    /// The one machine named so, whole, and no other its name starts.
    Name(String),
}

/// A key of a lend as its file says it, a `null` apart from one left
/// out.
#[derive(Debug, Default)]
enum Stated {
    /// The lend doesn't say the key.
    #[default]
    LeftOut,
    /// It says it as `null`.
    Null,
    /// It says it, so.
    Said(String),
}

impl<'de> Deserialize<'de> for Stated {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Option::<String>::deserialize(from).map(|said| said.map_or(Self::Null, Self::Said))
    }
}

/// A lend as its file says it, before it is held to saying a prefix or
/// a name ([`Vm`]).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VmSaid {
    /// The start of the names of the machines it is for.
    #[serde(default)]
    prefix: Stated,
    /// The whole name of the one machine it is for.
    #[serde(default)]
    name: Stated,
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

/// What a lend that says a prefix and a name says wrong.
pub(super) const SAYS_BOTH: &str = "says a prefix and a name, where a lend says one of them";

/// What a lend that says neither says wrong.
pub(super) const SAYS_NEITHER: &str = "says neither a prefix nor a name, so it is for no machine";

/// What a lend whose name is empty says wrong.
pub(super) const SAYS_NO_NAME: &str =
    "says a name that is empty, where a name is a machine's whole name";

/// What a lend whose prefix or name is `null` says wrong.
pub(super) const SAYS_NULL: &str =
    "says a prefix or a name that is null, where each is a string or left out";

impl Vm {
    /// A lend says a prefix or a name: one that says both can't say
    /// which it means, and one that says neither, or a name that is
    /// empty, is for no machine. A `null` is neither said nor left
    /// out, so it is refused rather than read as either. Why is what
    /// the lend says wrong, to follow which lend it is
    /// ([`Written::of`]).
    fn held(said: VmSaid) -> Result<Self, &'static str> {
        let whom = match (said.prefix, said.name) {
            (Stated::Null, _) | (_, Stated::Null) => return Err(SAYS_NULL),
            (Stated::Said(prefix), Stated::LeftOut) => Whom::Prefix(prefix),
            (Stated::LeftOut, Stated::Said(name)) if !name.is_empty() => Whom::Name(name),
            (Stated::LeftOut, Stated::Said(_)) => return Err(SAYS_NO_NAME),
            (Stated::Said(_), Stated::Said(_)) => return Err(SAYS_BOTH),
            (Stated::LeftOut, Stated::LeftOut) => return Err(SAYS_NEITHER),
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
#[derive(Debug)]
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
