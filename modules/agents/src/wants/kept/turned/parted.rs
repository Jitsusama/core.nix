//! An answer whose ask left before its session said how it took
//! it.
//!
//! A session lowers its ask, or says another, and only then reads
//! the steer of his answer to it: what it says of that answer comes
//! after the ask left, when no ask is kept to tie its talk to. That
//! is the common order, and nothing read it. An answer its session
//! took nothing of was said only where the node's word of the talk
//! and of the session reached the daemon in one waking of its loop
//! (main, 2026-12-18).
//!
//! So the tie of an ask that leaves with its last talk unread is
//! kept apart, and read at each making as an ask's is
//! (`Tie::read_of`). Turned back, it is said once in the line of an
//! answer to an ask asked no more (`lowered`), which is all the
//! reading in one making does, there being no row to mark and no
//! keep to end, and stands as a record that asks nothing, for the
//! person to read and clear (`ungiven/turned.rs`). Taken, the
//! leaving already said so.
//!
//! An answer read as taken while its ask stood has nothing to wait
//! for, and its receipt may be gone by the time its ask leaves, as
//! where its session ended: its talk is remembered while its ask
//! bears it (`Parted::took`), and that ask's tie is not kept apart.
//!
//! Kept in memory alone, `AT_MOST` of them and each for `FOR_MS`: a
//! receipt follows its steer in seconds, and the journal says when
//! one is read no more, so the hour's count hears it (DM2UB0,
//! 2026-12-18).
//!
//! What it doesn't do, each known:
//! - A daemon started again waits on none, so what a session says
//!   after is said by nothing. It remembers no taking either: an
//!   answer taken before the start whose receipt is gone by the
//!   next making is waited on as its ask leaves, and said an hour
//!   on as one nothing was said of.
//! - It says «asks no more» of an ask its session may have raised
//!   anew since: true of the ask he answered.
//! - One read no more, for the hour or the count, makes no record:
//!   nothing says that answer failed.

use serde_json::{Value, json};

use super::super::ungiven::Ungiven;
use super::super::{Kept, Stood, capitals};
use super::{Mark, Read, Tie, letters};
use crate::receipts::{self, Went};

/// The most ties waited on apart, the newest.
const AT_MOST: usize = 32;

/// How long one is waited on, an hour.
const FOR_MS: i64 = 60 * 60 * 1000;

/// An ask that left with its last talk unread, as it was kept, and
/// when it left.
#[derive(Clone, Debug)]
struct Left {
    was: Stood,
    at: i64,
}

/// The ties of asks that left with a talk unread, oldest first, and
/// the talks read as taken that an ask kept still bears as its last.
#[derive(Clone, Debug, Default)]
pub(super) struct Parted(Vec<Left>, Vec<String>);

/// The journal's line of an answer the session at `address` turned
/// back for `why`, to an ask it asks no more.
pub(super) fn lowered(address: &str, why: &str) -> String {
    format!(
        "agents: {address} turned back an answer of the person's to an ask it asks no more: {}",
        letters(why)
    )
}

/// The journal's line of one read no more, its session at `address`
/// having said nothing of it `so_far`, and `why` where more is said.
fn read_no_more(address: &str, so_far: &str, why: &str) -> String {
    format!(
        "agents: {address} said nothing {so_far} of an answer of the person's to an ask it \
         asks no more, and what it says of it later is not read{why}"
    )
}

impl Tie {
    /// Whether its session's word of the talk handed last is still
    /// to read: one handed, and not the one its mark counted last.
    fn unread(&self) -> bool {
        let counted = |mark: &Mark| self.handed.last() == Some(&mark.last);
        !self.handed.is_empty() && !self.mark.as_ref().is_some_and(counted)
    }

    /// When the person gave the answer handed last, where it says
    /// (one kept, by the keep, and one steered at once, by its
    /// talk), and what they answered where it was steered at once
    /// and the keep was told.
    pub(super) fn gave(&self) -> (Option<i64>, Option<&Value>) {
        let steered = || receipts::answered_at(self.handed.last()?);
        (self.of.or_else(steered), self.gave.as_ref())
    }
}

impl Parted {
    /// Whether none is waited on.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Takes that the session of `one` took the answer handed last
    /// for it, so that answer is not waited on once its ask leaves.
    pub(super) fn took(&mut self, one: &Stood) {
        let last = one.turned.handed.last();
        if let Some(talk) = last.filter(|talk| !self.1.contains(talk)) {
            self.1.push(talk.clone());
        }
    }

    /// Keeps apart, from `now_ms`, the tie of each ask kept `before`
    /// that none of `asks` bears now, its last talk unread and not
    /// read as taken: the ask left, or says otherwise. Gives the
    /// line of each let go for being past the most.
    fn part(&mut self, before: &[Stood], asks: &[Stood], now_ms: i64) -> Vec<String> {
        for was in before.iter().filter(|was| was.turned.unread()) {
            let borne =
                |one: &Stood| one.address == was.address && one.turned.handed == was.turned.handed;
            let taken = was
                .turned
                .handed
                .last()
                .is_some_and(|talk| self.1.contains(talk));
            if !taken && !asks.iter().any(borne) {
                self.0.push(Left {
                    was: was.clone(),
                    at: now_ms,
                });
            }
        }
        let last = |talk: &String| {
            asks.iter()
                .any(|one| one.turned.handed.last() == Some(talk))
        };
        self.1.retain(last);
        let over = self.0.len().saturating_sub(AT_MOST);
        let why = format!(": more than {AT_MOST} such are waited on");
        let gone = self.0.drain(..over);
        gone.map(|left| read_no_more(&left.was.address, "yet", &why))
            .collect()
    }

    /// Reads among `went` what each session said of its answer, at
    /// `now_ms`, and gives the journal's lines: one turned back is
    /// said and kept in `records` as one that reached nobody, one
    /// taken is not, and each is waited on no more; so is one
    /// nothing was said of for `FOR_MS`, which is said.
    pub(super) fn read(&mut self, went: &[Went], records: &Ungiven, now_ms: i64) -> Vec<String> {
        let mut lines = Vec::new();
        self.0.retain(|Left { was, at }| {
            let (tie, address) = (&was.turned, &was.address);
            let last = tie.handed.last();
            let said = |one: &Went| one.address == *address && Some(&one.id) == last;
            if went.iter().any(said) {
                if let Read::Back(why) = tie.read_of(address, went) {
                    lines.push(lowered(address, &why));
                    records.made_turned(was, tie.gave(), now_ms);
                }
                return false;
            }
            let aged = now_ms - at >= FOR_MS;
            if aged {
                lines.push(read_no_more(address, "in an hour", ""));
            }
            !aged
        });
        lines
    }
}

impl Kept {
    /// Takes what the person answered under `talk`, to the ask of
    /// the session at `address` tied to that talk, as the node took
    /// it steered at once: what they chose or typed and no more,
    /// held in memory alone and written to no file, for the record
    /// of that answer turned back once its ask is gone.
    pub fn gave(&mut self, address: &str, talk: Option<&str>, answer: &Value) {
        let address = capitals(address);
        let tied = |one: &&mut Stood| {
            let last = one.turned.handed.last().map(String::as_str);
            one.address == address && talk.is_some() && last == talk
        };
        if let Some(one) = self.asks.iter_mut().find(tied) {
            let mut gave = json!({});
            for part in ["value", "other"] {
                if !answer[part].is_null() {
                    gave[part] = answer[part].clone();
                }
            }
            one.turned.gave = Some(gave);
        }
    }

    /// Keeps apart the ties of the asks kept `before` that left at
    /// this hearing, at `now_ms`, or say otherwise now
    /// (`Parted::part`), and gives the journal's lines of it.
    pub(in super::super) fn parts(&mut self, before: &[Stood], now_ms: i64) -> Vec<String> {
        self.unsaid.2.part(before, &self.asks, now_ms)
    }
}
