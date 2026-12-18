//! What stands laid here of a scratch a carried session's carry
//! brought, counted outside every fence and handed with the ask
//! that the scratch left be taken.
//!
//! The arrival file a landing hands is the session's word: a fenced
//! command of its hypha writes it, so the machine left lets go of
//! nothing that only that file vouches for. This node's own word is
//! what it heard `pi-carry counts` say, run as a session of this
//! machine runs in no fence ([`super::fixed_word`]): for each part
//! the carry's done file names, how many of its entries stand laid,
//! their bytes and one sum over them. The hypha, the session and
//! the machine left are those of this node's own hold of the
//! arrival, and nothing an asker says.
//!
//! The node judges nothing of the sums: it holds what was said to
//! its shape and its bounds ([`FromCounted::past`]), and the
//! machine left holds each part's count against its own copy. A
//! run that fails, says what is no count or is too slow fails no
//! ask: the ask goes with no count, as one from before the count
//! does, and no count proves nothing laid.
//!
//! What is kept is in memory alone and goes with this run of the
//! node: for each arrival held, the count of one writing of its
//! file, or how many runs of that writing counted nothing. A
//! writing is counted once where a run counts it and tried
//! [`TRIES_MOST`] times where none does; a new writing is counted
//! anew. At most [`KEPT_MOST`] arrivals' counts are kept at once,
//! each no more than [`FromCounted::WRITTEN_MOST`] bytes as
//! written, and an arrival past that many is counted at each ask.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;

use super::super::Shared;
use super::fixed_word::{Ended, Unrun, Word};
use crate::carry::shown;
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{CountedPart, FromCounted};

/// The word of `pi-carry` that counts what stands laid.
const COUNTS: &str = "counts";

/// How long a run of it is waited on: it reads no file's bytes, so
/// tens of thousands of entries are seconds.
const COUNTED_WITHIN: Duration = Duration::from_secs(60);

/// The most of what it writes that is kept: a line a part, and the
/// most parts a count names.
const SAID_MOST: usize = 512 * 1024;

/// How many runs of one writing of an arrival's file may count
/// nothing before that writing is counted no more.
const TRIES_MOST: u32 = 3;

/// The most arrivals whose counts are kept at once.
const KEPT_MOST: usize = 32;

/// The most characters of why nothing was counted the log says.
const WHY_MOST: usize = 240;

/// What is kept of the counting of one arrival.
struct Tried {
    /// Which writing of its arrival file was counted, by its hash.
    arrival: blake3::Hash,
    /// How many runs of that writing counted nothing.
    tries: u32,
    /// What a run of it counted.
    counted: Option<FromCounted>,
}

/// What this node keeps, in memory alone, of what it counted laid
/// for the arrivals it holds.
#[derive(Default)]
pub(in crate::node) struct Counts {
    /// Each session's counting, by its id.
    kept: Mutex<HashMap<String, Tried>>,
    /// Whether the log was told this machine runs nothing in no
    /// fence, which it is told once in a run of the node.
    no_fence_said: AtomicBool,
}

/// What is known of one writing of an arrival's file.
enum Known {
    /// It was counted, and this is the count.
    Counted(FromCounted),
    /// It is to be counted, so many runs having counted nothing.
    Due(u32),
    /// Every run it is given counted nothing.
    Spent,
}

impl Counts {
    /// What is kept of the writing `arrival` of `session`'s file.
    fn known(&self, session: &str, arrival: blake3::Hash) -> Known {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        match kept.get(session) {
            Some(tried) if tried.arrival == arrival => match &tried.counted {
                Some(counted) => Known::Counted(counted.clone()),
                None if tried.tries >= TRIES_MOST => Known::Spent,
                None => Known::Due(tried.tries),
            },
            _ => Known::Due(0),
        }
    }

    /// Keeps what a run of the writing `arrival` of `session`'s
    /// file `counted`, or that it counted nothing, where a count of
    /// that session is kept or there is room for one more.
    fn keep(&self, session: &str, arrival: blake3::Hash, counted: Option<FromCounted>) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if !kept.contains_key(session) && kept.len() >= KEPT_MOST {
            return;
        }
        let before = kept.get(session).filter(|tried| tried.arrival == arrival);
        let tries = before.map_or(0, |tried| tried.tries) + u32::from(counted.is_none());
        let tried = Tried {
            arrival,
            tries,
            counted,
        };
        kept.insert(session.to_owned(), tried);
    }

    /// Forgets every session's count but those of `held`, the
    /// arrivals this node holds now.
    pub(super) fn keep_only(&self, held: &[&str]) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|session, _| held.contains(&session.as_str()));
    }
}

/// Why a run counted nothing.
enum Uncounted {
    /// This machine declares no run in no fence.
    NoFence(String),
    /// Any other reason, in words for the log.
    Other(String),
}

/// What `out`, written by a `pi-carry counts` of `session` carried
/// from `from` that exited with `code`, counted.
///
/// # Errors
///
/// In words for the log: where it exited with anything but 0, said
/// a line that is no object or a part past the most a count names,
/// ended on no line that says the count is whole, of this session
/// from that machine and of as many parts as it said, or said a
/// count past its bounds.
pub(in crate::node) fn read(
    code: i32,
    out: &[u8],
    session: &str,
    from: &str,
) -> Result<FromCounted, String> {
    let lines = || (out.split(|byte| *byte == b'\n')).filter(|line| !line.is_empty());
    let said = |line: &[u8]| serde_json::from_slice::<Value>(line).ok();
    if code != 0 {
        let failed = lines()
            .filter_map(said)
            .find(|line| line["kind"] == "failed");
        let why = failed.and_then(|line| line["why"].as_str().map(str::to_owned));
        let why = why.unwrap_or_else(|| "it said not why".to_owned());
        return Err(format!("it exited {code}: {why}"));
    }
    let mut parts = Vec::new();
    let mut whole = None;
    for line in lines() {
        let line = said(line).ok_or("it said a line that is no object")?;
        if whole.is_some() {
            return Err("it said a line after the one that ends its count".to_owned());
        }
        match line["kind"].as_str() {
            Some("counts") if parts.len() >= FromCounted::PARTS_MOST => {
                return Err("it counted more parts than an ask hands".to_owned());
            }
            Some("counts") => {
                let text = |key: &str| line[key].as_str().map(str::to_owned);
                let number = |key: &str| line[key].as_u64();
                let part = (text("file").zip(number("entries")))
                    .zip(number("bytes").zip(text("sha256")))
                    .map(|((file, entries), (bytes, sha256))| CountedPart {
                        file,
                        entries,
                        bytes,
                        sha256,
                    });
                parts.push(part.ok_or("it said a part with no file, entries, bytes or sum")?);
            }
            Some("counted") => whole = Some(line),
            _ => {}
        }
    }
    let whole = whole.ok_or("it ended on no line that says its count is whole")?;
    let of_this = whole["session"] == session && whole["from"] == from;
    let as_many = whole["parts"].as_u64() == u64::try_from(parts.len()).ok();
    let (true, true, Some(carry)) = (of_this, as_many, whole["carry"].as_str()) else {
        return Err(
            "its last line is of another session or machine, counts other than the parts it \
             said, or names no carry"
                .to_owned(),
        );
    };
    let counted = FromCounted {
        carry: carry.to_owned(),
        parts,
    };
    match counted.past() {
        Some(past) => Err(format!("what it counted is past a bound: {past}")),
        None => Ok(counted),
    }
}

impl<S: Store> Shared<S> {
    /// What stands laid here of the scratch `session`'s carry of
    /// `quest` brought from `from`, counted outside every fence for
    /// the writing `arrival` of its arrival file: what an earlier
    /// run counted of that writing, or what a run made now counts,
    /// and nothing where none counts it or every run that writing
    /// is given counted nothing. The log says why the first run of
    /// a writing counted nothing, and once in a run of the node
    /// that this machine runs nothing in no fence.
    pub(super) async fn counted_laid(
        &self,
        (quest, session, from): (&str, &str, &str),
        arrival: blake3::Hash,
    ) -> Option<FromCounted> {
        let counts = &self.landings.counts;
        let tries = match counts.known(session, arrival) {
            Known::Counted(counted) => return Some(counted),
            Known::Spent => return None,
            Known::Due(tries) => tries,
        };
        let named = format!(
            "the scratch {}'s carry laid here from {}",
            session.escape_debug(),
            from.escape_debug()
        );
        let counted = match self.counts_laid(quest, session, from).await {
            Ok(counted) => Some(counted),
            Err(Uncounted::NoFence(why)) => {
                if !counts.no_fence_said.swap(true, Ordering::Relaxed) {
                    said!(
                        "{named} is counted by no run outside a fence, as no scratch laid \
                         here is, so each is asked taken with no count, which proves nothing \
                         laid; this is said once in a run of this node: {}",
                        cut(&why)
                    );
                }
                None
            }
            Err(Uncounted::Other(why)) => {
                if tries == 0 {
                    said!(
                        "{named} isn't counted outside a fence, so it is asked taken with no \
                         count, which proves nothing laid; this writing of its arrival is \
                         counted {TRIES_MOST} times at the most: {}",
                        cut(&why)
                    );
                }
                None
            }
        };
        counts.keep(session, arrival, counted.clone());
        counted
    }

    /// Runs `pi-carry counts` for `session` of `quest`, carried
    /// here from `from`, as a session of this machine runs in no
    /// fence, waits [`COUNTED_WITHIN`] for its end, and reads what
    /// it counted ([`read`]).
    async fn counts_laid(
        &self,
        quest: &str,
        session: &str,
        from: &str,
    ) -> Result<FromCounted, Uncounted> {
        let sayable = |name: &str| !name.is_empty() && !name.starts_with('-');
        if !(sayable(quest) && sayable(session) && sayable(from)) {
            let why = "its hypha, its session or the machine it left can't be said to pi-carry";
            return Err(Uncounted::Other(why.to_owned()));
        }
        let words = [COUNTS, quest, "--session", session, "--from", from];
        let word = Word {
            words: words.map(str::to_owned).to_vec(),
            fence: Kind::None,
            quest,
            from: None,
            named: (COUNTS, session),
            stdin: None,
            keeps: SAID_MOST,
        };
        let ran = tokio::time::timeout(COUNTED_WITHIN, self.runs_fixed(word)).await;
        let Ok(ran) = ran else {
            let seconds = COUNTED_WITHIN.as_secs();
            let why = format!("its pi-carry didn't end in {seconds} s, and was stopped");
            return Err(Uncounted::Other(why));
        };
        match ran {
            Ok(Ended { code, out }) => read(code, &out, session, from).map_err(Uncounted::Other),
            Err(Unrun::NoFence(why)) => Err(Uncounted::NoFence(why)),
            Err(Unrun::NoScratch(why) | Unrun::Unstarted(why)) => Err(Uncounted::Other(why)),
        }
    }
}

/// `why` as the log says it: no control character as itself, cut to
/// [`WHY_MOST`] characters.
fn cut(why: &str) -> String {
    shown(why).chars().take(WHY_MOST).collect()
}
