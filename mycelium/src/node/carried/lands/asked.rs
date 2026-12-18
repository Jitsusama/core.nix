//! Whether a carry would land here, as the machine its session
//! runs on asks before that session quits.
//!
//! A carry that this machine refuses once the session has quit
//! costs that session the minutes until it is brought back where it
//! left. What refuses it is mostly a tree: one that stands here on
//! the branch carried with commits the carried one lacks, or holding
//! work no commit has. That is this machine's to say, and it can say
//! it while the session still runs. So the node of the machine the
//! session runs on asks this one over their link
//! ([`crate::wire::Request::LandsAsked`]), and this node asks its
//! own `pi-carry`, which reads what stands here, changes nothing and
//! reaches no origin.
//!
//! This node answers the ask by four things of its own, each read
//! here and none taken from the asker's word: the asker is proved
//! the end of this node's link with the machine it names; what it
//! names is within its bounds, since a program is handed it; this
//! node itself sees the session running on the machine that asks;
//! and the hypha asked of is the one this node hears that session
//! say there that it extends. What it gives: a machine learns of trees
//! here only what `pi-carry` says of a carry of a session this node
//! sees it run, and has a program run here for no hypha but the one
//! that carry would bring.
//!
//! The word runs as the session would once it arrived: as a
//! session's own account, through the launcher of the fence the
//! asking node says the session runs in, never a looser one than
//! this machine runs sessions in, and told that hypha's scratch as
//! its temporary folder ([`Shared::runs_fixed`]). A run in a fence
//! makes that folder where it isn't yet and leaves it, empty, for
//! the arrival. One runs at once for a machine that asks, since the
//! asker chooses how often it asks and each ask is a program run.
//! It is given a sixth of what a settling is given before the log
//! speaks of it, ten seconds of the node's minute, and is ended
//! there with all it started.
//!
//! Whatever is no answer of `pi-carry`'s is said as that, in one
//! line that opens the same way, and is never a refusal of the
//! carry: its asker carries on as it would have with no ask.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::super::Shared;
use super::super::fixed_word::{Ended, OUT_MOST, Unrun, Word};
use super::asks::fence_said;
use crate::carry::{PI_CARRY, shown};
use crate::declared::Kind;
use crate::placement::FenceKind;
use crate::store::Store;
use crate::wire::{Lands, LandsAsked, LandsTree, Reply, Response, WouldLand};

/// The most characters of why this machine ran nothing that its
/// asker is told.
const WHY_MOST: usize = 240;

/// The most bytes the program is handed on its input, which is the
/// most it reads.
const BODY_MOST: usize = 256 * 1024;

/// How long the program is given where this node settles no
/// carries, and so is given no time for a settling.
const WITHIN: Duration = Duration::from_secs(10);

/// Which part of the time a settling is given before the log says
/// it is waited on ([`crate::carry::settle::Settles::answers_within`])
/// the program is given before it is ended: a sixth, ten seconds of
/// the node's minute.
const PART: u32 = 6;

/// Why no answer came of asking the program.
enum Unsaid {
    /// What it would be handed is past [`BODY_MOST`] bytes, so it
    /// was asked nothing.
    Long,
    /// One runs for the machine that asks, so it was asked nothing.
    Busy,
    /// This machine runs nothing in the session's fence, and why.
    NoFence(String),
    /// The hypha's scratch can't be had for it to run in, and why.
    NoScratch(String),
    /// It didn't run, and why.
    NotRun(String),
    /// It took longer than it may and was ended.
    Slow(Duration),
    /// It ended 64: it is from before this ask, and knows no such
    /// word.
    FromBefore,
    /// It ended otherwise than an answer does, with this code.
    Ended(i32),
    /// It ended as an answer does and said no line of one, one past
    /// what an answer holds, or refusals its end disagrees with.
    Misread,
}

impl Unsaid {
    /// Why `here` can't say whether a carry from `from` would land,
    /// as its asker is told it, the cause alone.
    fn said(&self, (here, from): (&str, &str)) -> String {
        match self {
            Self::Long => format!(
                "what it would bring is past {BODY_MOST} bytes said whole, and {PI_CARRY} \
                 reads no more"
            ),
            Self::Busy => format!(
                "{here} is answering another such ask of {from} now, and answers one at once"
            ),
            Self::NoFence(why) => format!(
                "it has no way to run {PI_CARRY} in that session's fence: {}",
                cut(why)
            ),
            Self::NoScratch(why) => format!(
                "it has no scratch of that hypha to run {PI_CARRY} in: {}",
                cut(why)
            ),
            Self::NotRun(why) => format!("{PI_CARRY} didn't run on {here} ({why})"),
            Self::Slow(within) => format!(
                "{PI_CARRY} on {here} gave no answer in {} seconds and was ended",
                within.as_secs()
            ),
            Self::FromBefore => format!("{PI_CARRY} on {here} is from before this ask"),
            Self::Ended(code) => format!("{PI_CARRY} on {here} ended {code}, which is no answer"),
            Self::Misread => format!("{PI_CARRY} on {here} gave no answer its node can read"),
        }
    }
}

/// `why` as an asker is told it: with no control character as
/// itself, and cut to [`WHY_MOST`] characters.
fn cut(why: &str) -> String {
    shown(why).chars().take(WHY_MOST).collect()
}

/// The asks running now in this process, each by its node's socket
/// and the machine that asks.
static RUNNING: Mutex<BTreeSet<(PathBuf, String)>> = Mutex::new(BTreeSet::new());

/// One ask running, which runs no more once this is let go.
struct Running((PathBuf, String));

impl Running {
    /// Begins the one ask `of` a node and a machine, or none where
    /// one runs.
    fn begin(of: (PathBuf, String)) -> Option<Self> {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        // Made only where it began: one made and let go here would
        // take the lock it is made under, and the first ask's place.
        running.insert(of.clone()).then(|| Self(of))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        running.remove(&self.0);
    }
}

/// What the program is handed on its input, one JSON object.
#[derive(Serialize)]
struct Handed<'a> {
    /// The machine the session would leave.
    from: &'a str,
    /// The fence it would run in here, left out for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    fence: Option<FenceKind>,
    /// Each tree the carry would bring.
    trees: &'a [LandsTree],
}

/// The line the program answers in: each thing it would refuse and
/// how many trees it could tell nothing of, both said, since a line
/// that leaves its count out is from a program that counted none
/// and can't say none went unjudged.
#[derive(Deserialize)]
struct Line {
    /// Each refusal, in the program's words.
    refusals: Vec<String>,
    /// How many of the trees it was asked of it could tell nothing
    /// of.
    unjudged: u64,
}

/// The answer in what the program wrote, `output`, having ended
/// with `code`: its first `lands` line, where that says its
/// refusals and its count, no more than an answer holds, and its
/// end agrees, 0 with no refusal and 1 with any.
fn answered(code: i32, output: &[u8]) -> Option<WouldLand> {
    let output = String::from_utf8_lossy(output);
    let line = (output.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["kind"] == "lands")?;
    let Line { refusals, unjudged } = serde_json::from_value(line).ok()?;
    let said = WouldLand { refusals, unjudged };
    let agrees = said.refusals.is_empty() == (code == 0);
    (said.said_within() && agrees).then_some(said)
}

impl<S: Store> Shared<S> {
    /// The hypha this node hears `session` say it extends, on the
    /// machine `from`, and none where it hears no such session there
    /// or one that says none.
    fn hypha_said_on(&self, session: &str, from: &str) -> Option<String> {
        let sessions = self.lock().state.shared_sessions();
        let said = (sessions.iter())
            .find(|one| one.machine == from && crate::carry::easing::id(one) == session);
        said.and_then(|one| one.quest.clone())
    }

    /// Answers whether the carry `asked` names would land here
    /// ([`Response::WouldLand`]): each thing this machine's
    /// `pi-carry` says would refuse it, and none where it would
    /// land.
    ///
    /// It answers only the end of this node's link with the machine
    /// that asks, proved as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]), and only of a session it sees
    /// running on that machine and hears say there that it extends
    /// the hypha named. The log says nothing of an ask it doesn't
    /// answer, since whoever reaches this socket chooses how often
    /// it asks; it says each ask it hands `pi-carry`.
    ///
    /// # Errors
    ///
    /// In one line that opens `MACHINE can't say whether this carry
    /// would land: `: where a client says no `from`; where the asker
    /// isn't proved that end; where the ask names more than its
    /// bounds ([`LandsAsked::within`]); where this node doesn't see
    /// the session running on the machine that asks; where that
    /// session says there that it extends another hypha than the
    /// one asked of, or none; and wherever `pi-carry` gave no
    /// answer ([`Self::lands_now`]).
    pub(in crate::node) async fn lands_asked(&self, asked: LandsAsked) -> Reply {
        let here = &self.machine;
        let unsaid = |why: &str| WouldLand::unsaid(here, why);
        let Some(from) = asked.from.clone() else {
            return Err(unsaid(
                "it answers only the end of its link with the machine the session runs on",
            ));
        };
        let (_, claims) = (self.judged().await)
            .map_err(|why| unsaid(&format!("who asks couldn't be judged ({why})")))?;
        if !self.relays_as_end_of(&from, &claims).await {
            return Err(unsaid(
                "this asker isn't proved the end of its link with the machine that asks",
            ));
        }
        if !asked.within() {
            return Err(unsaid(&format!(
                "the ask names no session or hypha, or one past {} bytes, more than {} \
                 trees, a tree past its bounds, or trees past {} bytes between them",
                Lands::ID_MOST,
                Lands::TREES_MOST,
                Lands::SAID_MOST
            )));
        }
        if self.runs_on().get(&asked.session) != Some(&from) {
            return Err(unsaid(&format!(
                "it doesn't see that session running on {from} now"
            )));
        }
        if self.hypha_said_on(&asked.session, &from).as_deref() != Some(asked.quest.as_str()) {
            return Err(unsaid(&format!(
                "it doesn't hear that session on {from} say it extends the hypha named"
            )));
        }
        match self.lands_now(&asked, &from).await {
            Ok(would) => Ok(Response::WouldLand(would)),
            Err(why) => Err(unsaid(&why.said((here, &from)))),
        }
    }

    /// Asks `pi-carry` whether the carry `asked` names, from the
    /// machine `from`, would land here, as a session in the fence
    /// that carry's session would run in here, handing it on its
    /// input what the carry would bring, and answers each thing it
    /// says would refuse it; or why no answer came, none of which
    /// says the carry would be refused. A program that takes longer
    /// than it may is let go, which ends it and all it started.
    async fn lands_now(&self, asked: &LandsAsked, from: &str) -> Result<WouldLand, Unsaid> {
        let said = asked.fence.map_or(Kind::None, Kind::from);
        let fence = self.fence_here(&asked.session, said);
        let handed = Handed {
            from,
            fence: fence_said(fence),
            trees: &asked.trees,
        };
        let handed = serde_json::to_vec(&handed).unwrap_or_default();
        if handed.is_empty() || handed.len() > BODY_MOST {
            return Err(Unsaid::Long);
        }
        let of = (self.node.clone(), from.to_owned());
        let _running = Running::begin(of).ok_or(Unsaid::Busy)?;
        said!(
            "{}'s node asks whether a carry of its session {} would land here; trees \
             named: {}",
            from.escape_debug(),
            asked.session.escape_debug(),
            asked.trees.len()
        );
        let word = Word {
            words: ["lands", &asked.quest, "--session", &asked.session]
                .map(str::to_owned)
                .to_vec(),
            fence,
            quest: &asked.quest,
            from: None,
            named: ("lands", &asked.session),
            stdin: Some(handed),
            keeps: OUT_MOST,
        };
        let within =
            (self.settles.as_ref()).map_or(WITHIN, |settles| settles.answers_within() / PART);
        let Ok(ended) = tokio::time::timeout(within, self.runs_fixed(word)).await else {
            return Err(Unsaid::Slow(within));
        };
        match ended {
            Ok(Ended {
                code: code @ (0 | 1),
                out,
            }) => answered(code, &out).ok_or(Unsaid::Misread),
            Ok(Ended { code: 64, .. }) => Err(Unsaid::FromBefore),
            Ok(Ended { code, .. }) => Err(Unsaid::Ended(code)),
            Err(Unrun::NoFence(why)) => Err(Unsaid::NoFence(why)),
            Err(Unrun::NoScratch(why)) => Err(Unsaid::NoScratch(why)),
            Err(Unrun::Unstarted(why)) => Err(Unsaid::NotRun(why)),
        }
    }
}
