//! A carry settled now, as its session asks of the machine it left.
//!
//! The day's settling asks `pi-carry` a day after a carry was ordered,
//! and only of a carry its node saw arrive. A session that runs on
//! another machine and wants the trees it left gone, or one of them,
//! asks its own node, which asks this machine's; once this machine's
//! node judges the ask may be honoured, the carry is settled here at
//! once, whatever line of it stands, and what `pi-carry` says of each
//! tree and each scratch folder is answered. Two things refuse it
//! here: a carry kept for good, whose trees are its session's again
//! or can't be named to `pi-carry`, and a settling of the same carry
//! under way, since two at once could each judge a tree the other
//! lets go.
//!
//! An ask of the whole carry keeps the line the day's settling would,
//! so the day's doesn't ask again what was answered, but never over a
//! line that says the carry settled, which stands for good. An ask
//! of one tree keeps none: it says nothing of the carry's other trees.

use std::sync::PoisonError;

use serde_json::Value;

use super::asks::Ran;
use super::{LOCK_WAITED_APART, Outcome, Settler, judged};
use crate::carry::kept::Kept;
use crate::carry::{PI_CARRY, shown};
use crate::wire::{Settled, SettledScratch, SettledTree, TreeDid};

mod landed;
mod whole_first;

/// The most characters of why a carry is kept for good that its
/// refusal quotes, the mark of a cut being one more: with them, and
/// a machine's name at its longest said twice, the refusal says its
/// way on whole within the 240 a refusal has.
const MOST_KEPT: usize = 58;

/// The most characters of why a tree or a scratch folder stays that
/// an answer gives, within what its asker's node hands a session
/// ([`Settled::WHY_MOST`]), and of what `pi-carry` said that a
/// refusal quotes, the mark of a cut among them: what it says of a
/// tree the carry left none at names the trees it did, and a
/// shorter cut would end before them.
const MOST_ANSWERED: usize = 240;

/// `why` as a refusal quotes it, last of its words: no control
/// character as itself, and cut to [`MOST_ANSWERED`] characters,
/// with a mark where it was cut.
fn quoted(why: &str) -> String {
    cut(why, MOST_ANSWERED - 1)
}

/// `why` with no control character as itself, cut to `most`
/// characters, with a mark where it was cut.
fn cut(why: &str, most: usize) -> String {
    let why = shown(why);
    match why.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", &why[..at]),
        None => why,
    }
}

/// Why `carry`'s trees stay for good, `why` quoted, in words for
/// whoever asked them let go.
fn for_good(carry: &Kept, why: &str) -> String {
    let here = carry.said("from");
    format!(
        "{here} keeps that carry's trees for good ({why}); they stay until that session, \
         carried back to {here}, lets them go there itself"
    )
}

/// What `pi-carry settle` wrote, read for its asker.
#[derive(Default)]
struct Said {
    /// Each tree and scratch folder it spoke of, and how many trees
    /// it said it let go where it said it settled.
    rows: Settled,
    /// Whether it said it settled.
    settled: bool,
    /// Why it kept every tree, where it said.
    failed: Option<String>,
    /// How many lines of a tree or a scratch folder this build can't
    /// read.
    unread: usize,
}

impl Said {
    /// What `output` says, a JSON line each; a line that is none is
    /// passed over, as the day's settling passes it.
    fn read(output: &[u8]) -> Self {
        let mut said = Self::default();
        let output = String::from_utf8_lossy(output);
        for line in output.lines() {
            let Ok(line) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            match line["kind"].as_str() {
                // A word a later `pi-carry` says of one is answered as
                // it was said; one past its bound is no word to hand on.
                Some("tree") => match serde_json::from_value::<SettledTree>(line) {
                    Ok(tree) if tree.said_within() => said.rows.trees.push(SettledTree {
                        why: tree.why.map(|why| cut(&why, MOST_ANSWERED - 1)),
                        ..tree
                    }),
                    _ => said.unread += 1,
                },
                // A hypha's temporary folder is said as `scratch` where it
                // lies in its scratch folder and as `temp` where it lies
                // apart; each is answered, as is a `part`, one archive a
                // scratch left packed, which a taking alone speaks of.
                Some("scratch" | "temp" | "part") => {
                    match serde_json::from_value::<SettledScratch>(line) {
                        Ok(scratch) if scratch.said_within() => {
                            said.rows.scratch.push(SettledScratch {
                                why: scratch.why.map(|why| cut(&why, MOST_ANSWERED - 1)),
                                ..scratch
                            });
                        }
                        _ => said.unread += 1,
                    }
                }
                Some("settled") => {
                    said.settled = true;
                    said.rows.let_go = line["let"].as_u64().unwrap_or(0);
                }
                Some("failed") => said.failed = line["why"].as_str().map(str::to_owned),
                _ => {}
            }
        }
        if !said.settled {
            let let_go = |tree: &&SettledTree| tree.did == TreeDid::LetGo;
            let count = said.rows.trees.iter().filter(let_go).count();
            said.rows.let_go = u64::try_from(count).unwrap_or(u64::MAX);
        }
        said
    }

    /// Whether it spoke of no tree and no scratch folder.
    fn names_nothing(&self) -> bool {
        self.rows.trees.is_empty() && self.rows.scratch.is_empty()
    }
}

/// What a carry settled as its session asked came to: what its
/// asker is answered, and what is left for the log to say.
pub struct Asked {
    /// What became of each tree and scratch folder, or why nothing
    /// is known let go, in words for the asker that open with this
    /// machine.
    pub answer: Result<Settled, String>,
    /// How many lines `pi-carry` said of a tree or a scratch folder
    /// in words this build doesn't read, which the answer leaves
    /// out.
    unread: usize,
}

impl Asked {
    /// What the log says of the lines left out of the answer of the
    /// carry that answers to `address`, where any was.
    #[must_use]
    pub fn left_out(&self, address: &str) -> Option<String> {
        let address = address.escape_debug();
        let (lines, is) = match self.unread {
            0 => return None,
            1 => ("1 line".to_owned(), "is"),
            many => (format!("{many} lines"), "are"),
        };
        Some(format!(
            "{lines} {PI_CARRY} said of {address}'s trees and scratch {is} in words this \
             build doesn't read, and {is} left out of what its session is answered"
        ))
    }
}

impl Settler {
    /// Settles `carry`, which this machine ordered from itself, now,
    /// as its session asks: its one tree `tree` where the ask names
    /// one, and every tree it left otherwise. It waits on `pi-carry`
    /// to its end, so it is for a thread apart from the node's loop.
    /// Its answer is an error where nothing is known let go: the
    /// carry is kept for good, a settling of it is under way, what
    /// settling came to can't be read, or `pi-carry` didn't run, was
    /// ended, refused the ask or said nothing of a tree.
    #[must_use]
    pub fn settle_asked(&self, carry: &Kept, tree: Option<&str>) -> Asked {
        let mut unread = 0;
        let answer = self.settled_now(carry, tree, &mut unread);
        Asked { answer, unread }
    }

    /// What [`Self::settle_asked`] answers, with how many lines
    /// `pi-carry` said went `unread`.
    fn settled_now(
        &self,
        carry: &Kept,
        tree: Option<&str>,
        unread: &mut usize,
    ) -> Result<Settled, String> {
        let here = carry.said("from");
        let before = self.begins(carry)?;
        let before = before.as_ref();
        let asked = match self.run(carry, tree) {
            Ran::Unnamed(why) => {
                if tree.is_none() {
                    self.keep_asked(carry, &Outcome::Kept(why.clone()));
                }
                Err(for_good(carry, &cut(&why, MOST_KEPT)))
            }
            Ran::NotRun(error) => Err(format!(
                "{here}'s {PI_CARRY} didn't run ({error}), so nothing was let go; ask again \
                 once it does"
            )),
            Ran::Signalled => Err(format!(
                "{here}'s {PI_CARRY} was ended by a signal, so some trees may be gone and \
                 others kept; ask again"
            )),
            Ran::Ended(code @ (2 | 64), output) => Err(format!(
                "{here}'s {PI_CARRY} refused the ask as put, exiting {code}, so nothing was \
                 let go; name a tree the carry left, or ask once it is a build that holds \
                 this ask. It said{}",
                match Said::read(&output).failed {
                    Some(why) => format!(": {}", quoted(&why)),
                    None => " not why.".to_owned(),
                }
            )),
            Ran::Ended(code, output) => {
                if tree.is_none() && before.is_none_or(|said| said["did"] != "settled") {
                    let outcome = self.once_back(carry, judged(code, &output));
                    self.keep_asked(carry, &outcome);
                }
                let said = Said::read(&output);
                *unread = said.unread;
                Self::answered(carry, code, said)
            }
        };
        // Let go last, as the day's settling lets its own go: a line kept
        // is there to read before another settling of the carry begins.
        self.settling().remove(&carry.id);
        asked
    }

    /// Holds `carry` for a settling asked now, and answers the line
    /// the day's settling keeps of it, where it keeps one. Whoever is
    /// answered a hold lets it go as the settling ends.
    ///
    /// # Errors
    ///
    /// In words for the asker: where what settling came to can't be
    /// read, the carry is kept for good, or a settling of it is
    /// under way.
    fn begins(&self, carry: &Kept) -> Result<Option<Value>, String> {
        let here = carry.said("from");
        let settled = self.settled().map_err(|error| {
            format!(
                "{here} can't read what settling its carries came to ({error}), so it settles \
                 none as asked; ask again"
            )
        })?;
        let before = settled.get(&carry.id);
        if let Some(kept) = before.filter(|said| said["did"] == "kept" && said["again"] != true) {
            let why = kept["why"].as_str().unwrap_or("it said not why");
            return Err(for_good(carry, &cut(why, MOST_KEPT)));
        }
        let back = self.back.lock().unwrap_or_else(PoisonError::into_inner);
        if back.contains(&carry.id) {
            let why = format!("its session came back to {here}");
            return Err(for_good(carry, &why));
        }
        drop(back);
        if !self.settling().insert(carry.id.clone()) {
            return Err(format!(
                "{here} is settling that carry now, or lost a settling's answer and asks it \
                 again once its node starts afresh; ask again in a minute"
            ));
        }
        Ok(before.cloned())
    }

    /// What the asker of `carry`'s settling is answered, `pi-carry`
    /// having ended with `code` and said `said`.
    fn answered(carry: &Kept, code: i32, said: Said) -> Result<Settled, String> {
        let here = carry.said("from");
        match code {
            0 if said.settled => Ok(said.rows),
            1 if !said.names_nothing() => Ok(said.rows),
            1 => Err(format!(
                "{here}'s {PI_CARRY} let nothing go: {}",
                quoted(said.failed.as_deref().unwrap_or("it said not why"))
            )),
            code => Err(format!(
                "{here}'s {PI_CARRY} ended with {code} and said nothing it settled, so \
                 nothing is known let go; ask again"
            )),
        }
    }

    /// Keeps what settling `carry` as its session asked came to, as
    /// the day's settling keeps its own; one that can't be kept is
    /// said, and the day's settling goes by what was kept before.
    fn keep_asked(&self, carry: &Kept, outcome: &Outcome) {
        if let Err(error) = self.keep_within(&carry.id, outcome, LOCK_WAITED_APART) {
            said!(
                "what settling {}'s carry as its session asked came to can't be kept \
                 ({error}), so the day's settling goes by what was kept before",
                carry.said("address")
            );
        }
    }
}
