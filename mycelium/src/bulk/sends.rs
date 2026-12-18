//! The sends a node has in hand: each session's parts it was asked
//! to send a machine, begun once and carried on apart from whoever
//! asked, with how each part fares kept for the asks that follow.
//!
//! A carry asks its machine's node to send a session's parts and
//! then asks, again and again, how they fared: the node, not the
//! carry, holds the ways out and the turn each dial waits. So a send
//! is taken at once and answered with its parts as they stand, each
//! sent nought, and goes on by itself ([`resumed::sent`]). One stream
//! at a time goes to a machine: a second session's send to the same
//! machine waits behind the first, taken all the same, in the order
//! the two were asked. A send asked again while it is in hand, or
//! once every part of it landed, starts nothing and is answered as
//! it stands; one that was given up is begun again, and goes on from
//! what the landing end holds staged.
//!
//! The one file an act handed its asker is sent the same way
//! ([`Sends::hand`]), with two differences: no carry's mark is read
//! for it, since the node itself says where it goes, and one handed
//! again by the same name is refused while the first is in hand and
//! begun anew once it is over, landed or not, since each run of an
//! act leaves a file of its own.
//!
//! A pass ahead of a session is a send of its own ([`Of::pass`]),
//! taken where the session's ahead file stands at that pass and is
//! bound to the machine ([`ahead::bound_to`]), with no carry's mark
//! read for it. It waits its turn to the machine as any send does,
//! so a carry ordered while a pass crosses is sent behind it, and it
//! ends no send in hand. A session is sent ahead pass after pass, so
//! a pass that is over takes the place of the session's pass before
//! it to that machine among those a node answers for, and passes
//! crowd out no other session's send ([`Kept::over`]).
//!
//! A send is taken only for a session whose carry is marked as going
//! to the machine ([`going::goes_to`]), and is counted among what the
//! node's machine holds from then until it is over
//! ([`crate::hold::in_hand`]), so no link with a machine that still
//! sends is let rest, and none is stopped, for holding nothing.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;

use super::ground::{Folder, Ground};
use super::lines::is_name;
use super::resumed::{self, Dials};
use super::sending::{Fared, Faring, Sending};
use super::{ahead, going, unsent};
use crate::carry::through::short_host;
use crate::hold::in_hand::{self, InHand};

/// The most sends a node has in hand at once, those that wait behind
/// another among them.
pub const IN_HAND_MOST: usize = 64;

/// How many sends that are over a node still answers for: past it
/// the one that ended first is forgotten, and asked after as one
/// never asked.
pub const OVER_KEPT: usize = 256;

/// A session's parts and the machine they go to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Of {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
    /// The machine its parts go to.
    pub to: String,
    /// The pass ahead the parts are of, where they are sent before
    /// any carry of the session; none for a carry's parts and for a
    /// handed file.
    pub pass: Option<u64>,
}

impl Of {
    /// Whether `other` is a pass ahead of the same session to the
    /// same machine, numbered before this one.
    fn follows_the_pass(&self, other: &Self) -> bool {
        let same =
            (&self.quest, &self.session, &self.to) == (&other.quest, &other.session, &other.to);
        same && other.pass.is_some() && other.pass < self.pass
    }
}

/// The sends a node has in hand, and those over it still answers
/// for.
#[derive(Debug, Default)]
pub struct Sends(Mutex<Kept>);

/// Every send taken and not forgotten, and the order they go in.
#[derive(Debug, Default)]
struct Kept {
    sends: BTreeMap<Of, Begun>,
    /// The sends that are over, the one that ended first in front.
    over: VecDeque<Of>,
    /// By machine, what ends as the last send asked to it does, and
    /// that send's number.
    last_to: BTreeMap<String, (u64, oneshot::Receiver<()>)>,
    /// How many sends were begun, which numbers the next.
    asked: u64,
}

/// One send taken: how its parts fare, and whether it is over.
#[derive(Debug)]
struct Begun {
    faring: Faring,
    over: bool,
}

impl Kept {
    /// How the parts of `of` fare, where its send is in hand or,
    /// unless it is begun `anew` once over, every part of it landed:
    /// one a new ask starts nothing for.
    fn stands(&self, of: &Of, anew: bool) -> Option<Vec<Fared>> {
        let send = self.sends.get(of)?;
        let fared = send.faring.now();
        let landed = !anew && fared.iter().all(|part| part.landed.is_some());
        (!send.over || landed).then_some(fared)
    }

    /// Notes that the send of `of` is over, forgetting the one that
    /// ended first where more than [`OVER_KEPT`] are; and, where it
    /// is a pass ahead, each pass of its session to that machine
    /// numbered before it that is over, whose place it takes.
    fn over(&mut self, of: &Of) {
        if let Some(send) = self.sends.get_mut(of) {
            send.over = true;
            self.over.push_back(of.clone());
        }
        if of.pass.is_some() {
            let sends = &mut self.sends;
            self.over.retain(|other| {
                let before = of.follows_the_pass(other);
                if before {
                    sends.remove(other);
                }
                !before
            });
        }
        while self.over.len() > OVER_KEPT {
            if let Some(first) = self.over.pop_front() {
                self.sends.remove(&first);
            }
        }
    }
}

impl Sends {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How each part of `of` fares, in its done file's order: none
    /// where no send of it was asked since the node started, or it
    /// ended longer ago than [`OVER_KEPT`] sends.
    #[must_use]
    pub fn fared(&self, of: &Of) -> Option<Vec<Fared>> {
        Some(self.kept().sends.get(of)?.faring.now())
    }

    /// How many sends are in hand.
    #[must_use]
    pub fn in_hand(&self) -> usize {
        self.kept().sends.values().filter(|send| !send.over).count()
    }

    /// Takes the send of `of` from the machine `ground` says this is,
    /// whose holds lie in `held`, over the streams `dials` dials,
    /// and answers its parts as they stand: begun now, behind any
    /// send to the same machine asked before it, unless it is in
    /// hand already or landed whole.
    ///
    /// # Errors
    ///
    /// The words nothing is sent in: where the ask names no quest,
    /// session and machine; the session's carry isn't marked as
    /// going to the machine; this machine holds no done file of its
    /// own that names its parts; as many sends are in hand as may
    /// be; or the send can't be counted among what the machine
    /// holds.
    pub async fn take<G, D>(
        self: &Arc<Self>,
        ground: G,
        held: PathBuf,
        of: Of,
        dials: D,
    ) -> Result<Vec<Fared>, String>
    where
        G: Ground + Send + 'static,
        D: Dials + Send + Sync + 'static,
    {
        let here = short_host(ground.here()).to_owned();
        let named = [&of.quest, &of.session, &of.to]
            .into_iter()
            .all(|name| is_name(name));
        if !named || !of.pass.is_none_or(ahead::numbers_a_pass) {
            return Err(unsent::no_send_said(&here));
        }
        if let Some(stands) = self.kept().stands(&of, false) {
            return Ok(stands);
        }
        if self.in_hand() >= IN_HAND_MOST {
            return Err(unsent::in_hand_most(&here));
        }
        // Read off the node's own threads: a done file and its mark.
        let read = {
            let (of, here) = (of.clone(), here.clone());
            tokio::task::spawn_blocking(move || read(&ground, &held, &of, &here))
        };
        let (sending, counted) = match read.await {
            Ok(read) => read?,
            Err(error) => return Err(unsent::uncounted(&here, &error.to_string())),
        };
        Ok(match self.begun(of, sending, counted, dials, false) {
            Ok(fared) | Err(fared) => fared,
        })
    }

    /// Takes `sending`, the one file an act handed
    /// ([`Sending::handed`]), as a send from this machine, whose
    /// holds lie in `held`, over the streams `dials` dials, and
    /// answers it as it stands: begun now, behind any send to the
    /// same machine asked before it. `left` is kept until the send
    /// is over and dropped then, or at once where it isn't taken.
    ///
    /// # Errors
    ///
    /// The words nothing is sent in: where a file of that name is in
    /// hand for the same hypha and machine already; as many sends are
    /// in hand as may be; or the send can't be counted among what the
    /// machine holds.
    pub async fn hand<D, L>(
        self: &Arc<Self>,
        sending: Sending,
        held: PathBuf,
        left: L,
        dials: D,
    ) -> Result<Vec<Fared>, String>
    where
        D: Dials + Send + Sync + 'static,
        L: Send + 'static,
    {
        let here = sending.here().to_owned();
        let to = sending.to().to_owned();
        let Some((quest, file)) = sending.first() else {
            return Err(unsent::no_send_said(&here));
        };
        let of = Of {
            quest: quest.to_owned(),
            session: file.to_owned(),
            to,
            pass: None,
        };
        let again = || unsent::handed_in_hand(&here, &of.session, &of.to);
        if self.kept().stands(&of, true).is_some() {
            return Err(again());
        }
        if self.in_hand() >= IN_HAND_MOST {
            return Err(unsent::in_hand_most(&here));
        }
        let counted = match tokio::task::spawn_blocking(move || in_hand::laid(&held)).await {
            Ok(Ok(counted)) => counted,
            Ok(Err(error)) => return Err(unsent::uncounted(&here, &error.to_string())),
            Err(error) => return Err(unsent::uncounted(&here, &error.to_string())),
        };
        (self.begun(of.clone(), sending, (counted, left), dials, true)).map_err(|_| again())
    }

    /// Begins `sending`, the send of `of`, counted as in hand by
    /// `counted`, and answers its parts as they stand; or, where one
    /// of it stands meanwhile ([`Kept::stands`], begun `anew` or
    /// not), begins nothing and answers that one's.
    fn begun<D, C>(
        self: &Arc<Self>,
        of: Of,
        mut sending: Sending,
        counted: C,
        dials: D,
        anew: bool,
    ) -> Result<Vec<Fared>, Vec<Fared>>
    where
        D: Dials + Send + Sync + 'static,
        C: Send + 'static,
    {
        let mut kept = self.kept();
        if let Some(stands) = kept.stands(&of, anew) {
            return Err(stands);
        }
        let faring = sending.faring();
        let fared = faring.now();
        kept.over.retain(|over| *over != of);
        kept.sends.insert(
            of.clone(),
            Begun {
                faring,
                over: false,
            },
        );
        kept.asked += 1;
        let number = kept.asked;
        let (ends, ended) = oneshot::channel();
        let before = kept.last_to.insert(of.to.clone(), (number, ended));
        drop(kept);
        let sends = Arc::clone(self);
        tokio::spawn(async move {
            // Dropped as this ends, however it ends, which begins
            // the send asked next to the same machine.
            let _ends = ends;
            let _counted = counted;
            if let Some((_, before)) = before {
                let _ = before.await;
            }
            resumed::sent(&mut sending, &dials).await;
            let mut kept = sends.kept();
            kept.over(&of);
            if kept
                .last_to
                .get(&of.to)
                .is_some_and(|(last, _)| *last == number)
            {
                kept.last_to.remove(&of.to);
            }
        });
        Ok(fared)
    }
}

/// What the send of `of` from `ground`'s machine, `here`, is read
/// from on its disk, with the mark that counts it among what is held
/// in `held`: a carry's parts where its mark says it goes to the
/// machine, a pass ahead's where its ahead file is bound there.
fn read(
    ground: &impl Ground,
    held: &std::path::Path,
    of: &Of,
    here: &str,
) -> Result<(Sending, InHand), String> {
    let marked = |marked: fn(&Folder, &str, &str, &str) -> bool| {
        Folder::at(ground.scratch())
            .ok()
            .and_then(|scratch| scratch.within(&of.quest).ok())
            .is_some_and(|quest| marked(&quest, here, &of.session, &of.to))
    };
    let sending = match of.pass {
        None if !marked(going::goes_to) => {
            return Err(unsent::not_going(here, &of.session, &of.to));
        }
        None => Sending::of(ground, &of.to, &of.quest, &of.session)?,
        Some(_) if !marked(ahead::bound_to) => {
            return Err(unsent::not_bound(here, &of.session, &of.to));
        }
        Some(pass) => Sending::ahead(ground, &of.to, (&of.quest, &of.session), pass)?,
    };
    let counted =
        in_hand::laid(held).map_err(|error| unsent::uncounted(here, &error.to_string()))?;
    Ok((sending, counted))
}
