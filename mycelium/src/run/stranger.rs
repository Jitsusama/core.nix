//! A stranger's run: a command whose code is not the person's own,
//! as a change another person wrote is. A run says it is one
//! ([`crate::wire::Run::stranger`]), and a run at a commit of a
//! repository others push to is one by its machine's own word
//! ([`crate::repositories::Repository::others_push`]). Whoever asks
//! it, it is fenced strictly and goes through the words its
//! machine's strict fence declares for one, `runs_stranger`
//! ([`crate::declared::launcher_stranger`]), which run it with
//! nothing of the person's in reach; a machine that declares none
//! refuses it. It begins in a scratch its machine makes for it
//! alone and removes as it ends, so nothing it writes is where a
//! later run begins. Where the words run it as another account
//! than the node's, what it wrote is that account's, so the node
//! has those same words clear the scratch before it removes it
//! ([`CLEARS`]). One that is laid goes on past its node's wait on
//! it, so its node keeps that scratch as a live run's
//! ([`crate::run::laid::scratch`]), and its laying rides under a
//! key of its own, which a node that would remove the scratch
//! under it reads past ([`crate::wire::Laid::stranger`]).
//!
//! A node from before the word reads past it on a run and would run
//! the command as the person's own. So the word is read on the
//! sending side: a run said a stranger's is handed on, and asked of
//! a node at all, only where the machine it goes to says the words
//! for one ([`says`]), which a node from before the word never says.

use serde::{Deserialize, Serialize};

use crate::declared::Kind;
use crate::facts::Machine;
use crate::placement::Need;

/// Whose code a run runs, as it says on the wire: `true` where it
/// is a stranger's, and no word where it is the person's own, as
/// every run was before the word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Whose {
    /// The person's own.
    #[default]
    Own,
    /// Not the person's own.
    Strangers,
}

impl Whose {
    /// Whether it is the person's own, so nothing is said of it.
    #[must_use]
    pub fn is_own(&self) -> bool {
        *self == Self::Own
    }

    /// Whether it is a stranger's.
    #[must_use]
    pub fn is_strangers(self) -> bool {
        self == Self::Strangers
    }
}

impl From<bool> for Whose {
    fn from(strangers: bool) -> Self {
        if strangers {
            Self::Strangers
        } else {
            Self::Own
        }
    }
}

impl From<Whose> for bool {
    fn from(whose: Whose) -> Self {
        whose.is_strangers()
    }
}

/// The command that clears the scratch made for a stranger's run,
/// run in that scratch through the words its machine declares for
/// such a run, so as the account and in the fence the run wrote
/// in: it makes what is there its owner's to write and enter, then
/// deletes all under the folder it begins in. It is told that
/// scratch's whole path after these words ([`clears_in`]), and
/// where the words it goes through began it anywhere else, as a
/// launcher that can't enter a folder starts in another, or it is
/// told no path at all, it ends 64 saying where and deletes
/// nothing. It follows no link and
/// names nothing the stranger's run wrote.
pub const CLEARS: [&str; 3] = [
    "sh",
    "-c",
    "[ -n \"$1\" ] && [ \"$(pwd -P)\" = \"$1\" ] || { echo \"it began in $(pwd -P), which is not \
     the scratch it clears\" >&2; exit 64; }; chmod -R u+rwX . 2>/dev/null; \
     find . -mindepth 1 -delete",
];

/// What follows [`CLEARS`] to clear the scratch at `whole`, its
/// path with every link in it read: the name the command goes by
/// and the one folder it may begin in.
#[must_use]
pub fn clears_in(whole: &std::path::Path) -> [String; 2] {
    ["clears".to_owned(), whole.display().to_string()]
}

/// How long the command that clears a stranger's scratch has, which
/// may hold a whole build, before it is stopped.
pub const CLEARED_WITHIN: std::time::Duration = std::time::Duration::from_secs(900);

/// What follows a launcher's refusal of the words a machine declares
/// for a stranger's run, so its reader knows which words were read.
pub const ITS_WORDS: &str =
    " (these are its `runs_stranger`, the words a stranger's run goes through)";

/// What `machine` refuses a stranger's run with where its strict
/// fence declares no words for one.
#[must_use]
pub fn declares_none(machine: &str) -> String {
    format!(
        "{machine} runs no stranger's code: its strict fence declares no `runs_stranger`, \
         so nothing ran; ask it on a machine that declares one, and say the lack here as \
         a finding"
    )
}

/// What `machine` refuses a stranger's run that names no commit
/// with where it keeps no scratch to make one's own folder in: it
/// begins in none another run begins in.
#[must_use]
pub fn no_scratch(machine: &str) -> String {
    format!(
        "{machine} keeps no scratch to begin a stranger's run in, so nothing ran; ask it \
         on a machine that keeps one, and say the lack here as a finding"
    )
}

/// What `machine` refuses a stranger's run that names no commit
/// with where the scratch it keeps couldn't hold one's own folder:
/// `why` it couldn't be made.
#[must_use]
pub fn unmade(machine: &str, why: &str) -> String {
    format!(
        "{machine} couldn't make a scratch to begin a stranger's run in, so nothing ran; \
         ask it on another machine, and say the lack here as a finding: {why}"
    )
}

/// What refuses a stranger's run that would be handed on to
/// `machine`, which says no words for one.
#[must_use]
pub fn says_none(machine: &str) -> String {
    format!(
        "{machine} says no `runs_stranger`, as a node from before the word or one that \
         declares none does, so this stranger's run went nowhere; ask it on a machine \
         that says one, and say the lack there as a finding"
    )
}

/// What refuses an act of `machine` that its ask says is a
/// stranger's run.
#[must_use]
pub fn no_act(machine: &str) -> String {
    format!(
        "{machine} takes no act as a stranger's run, since an act runs only words \
         {machine} declares: ask the act alone, as `mycelium act NAME --on {machine}`"
    )
}

/// Whether `machine` says the words a stranger's run goes through
/// in its strict fence, as only a node that reads them says.
#[must_use]
pub fn says(machine: &Machine) -> bool {
    let fences = machine
        .declared
        .as_ref()
        .and_then(|said| said.fence.as_ref());
    fences
        .and_then(|fences| fences.get(&Kind::Strict))
        .is_some_and(|strict| strict.runs_stranger.is_some())
}

/// The machine `needs` name, where they name one.
#[must_use]
pub fn named(needs: &[Need]) -> Option<&str> {
    needs.iter().find_map(|need| match need {
        Need::Machine(named) => Some(named.as_str()),
        _ => None,
    })
}

/// Why a stranger's run isn't handed on to `machine`, where it
/// isn't: `machines` as this node keeps them say no words for one
/// of it.
#[must_use]
pub fn unsaid(machines: &[Machine], machine: &str) -> Option<String> {
    let says = machines.iter().any(|one| one.name == machine && says(one));
    (!says).then(|| says_none(machine))
}

/// Why a command asks its node no stranger's run, where it asks
/// none: `named` the one machine it names, of `machines` as its
/// node lists them.
#[must_use]
pub fn unasked(machines: &[Machine], named: Option<&str>) -> Option<String> {
    match named {
        Some(named) => unsaid(machines, named),
        None if machines.iter().any(says) => None,
        // Its node's own machine is listed first.
        None => Some(says_none(
            machines.first().map_or("this machine", |one| &one.name),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // KP0L6A's terms for each refusal: the machine first, under 240
    // characters with a name as long as a made machine's, and ending
    // on what a session can do, never on whose it is to mend.
    #[test]
    fn each_refusal_of_a_strangers_run_opens_with_its_machine_and_ends_on_a_way() {
        let long = format!("kestrel-{}", "9".repeat(27));
        let acts = format!("as `mycelium act NAME --on {long}`");
        let each = [
            (declares_none(&long), "and say the lack here as a finding"),
            (says_none(&long), "and say the lack there as a finding"),
            (no_act(&long), acts.as_str()),
        ];
        for (refusal, way) in each {
            assert!(
                refusal.starts_with(&long) && refusal.ends_with(way),
                "its machine first, and a way last: {refusal}"
            );
            assert!(
                refusal.chars().count() < 240,
                "under 240 characters with a name of 35: {refusal}"
            );
        }
    }
}
