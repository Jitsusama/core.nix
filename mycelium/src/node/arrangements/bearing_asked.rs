//! The realm's bearing as it is asked of the node: laid at its socket,
//! and handed it by the end of a link that heard one.
//!
//! A bearing is what every session of the realm holds in its prompt,
//! so who may lay one is held to who may say the person's standing
//! words: the person's own login, or an agent shown unfenced, and
//! only at a node no machine made. The node's judge names every
//! agent as in the agent's fence at the least, so an agent it names
//! short of strictly fenced is put to the second reading, of what
//! each session claiming it says and what the kernel shows
//! ([`Shared::unfenced_asking`]). One that reading doesn't show
//! unfenced is refused, and so is every asker at a machine another
//! made, which takes its bearing from that machine alone, so a realm
//! has one place its bearing is laid and no two machines of it read
//! different words.
//!
//! Known wrong: at the person's own machine the node and each unfenced
//! session run as one account, so any unfenced session there lays one,
//! and the node can't tell the session the person meant from another.
//! Who laid it is said in the node's log and nowhere else.

use jiff::Timestamp;
use serde_json::Value;

use super::super::Shared;
use crate::declared::Kind;
use crate::record::letters::shown;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Bearing, By, LayBearing, Reply, Response};

/// The most letters a refusal shows of words this node didn't write:
/// so few that the refusal whole is under 240 letters where a
/// machine's name is 34 or fewer.
const WHY_SHOWN: usize = 80;

/// The most sessions the log names of those claiming an agent that
/// laid one.
const NAMED_MOST: usize = 3;

/// Who lays one, as a refusal ends on the way that works.
const WAY: &str = "lay it from a session begun outside every fence, or at the person's own login";

impl<S: Store> Shared<S> {
    /// Lays `asked`'s text as the realm's bearing, in place of the one
    /// kept, and answers it as kept: written to the node's file, shown
    /// beside the node's socket and handed to the node's links before
    /// this answers. The log says who laid it.
    ///
    /// Refused, the one kept standing, at a machine another made;
    /// from any asker but the person's own login and an agent shown
    /// unfenced; where the text is empty, past its bound or holds a
    /// letter that doesn't show; and where the node's file can't take
    /// it. Each refusal names this machine first and ends on a way
    /// that works.
    pub(in crate::node) async fn lay_bearing_asked(&self, asked: LayBearing) -> Reply {
        let lays_none = |why: &str| format!("{} lays no bearing: {why}", self.machine);
        match self.made_by() {
            Ok(None) => {}
            Ok(Some(maker)) => {
                return Err(lays_none(&format!(
                    "{maker} made this machine, and a realm's bearing is laid where no \
                     machine made the node; lay it at the person's own machine, whose link \
                     brings it here"
                )));
            }
            Err(why) => {
                return Err(lays_none(&format!(
                    "its record of which machine made it can't be read ({}); put the record \
                     right, then lay it again",
                    shown(&why, WHY_SHOWN)
                )));
            }
        }
        let who = self.lays_bearing().await.map_err(|why| lays_none(&why))?;
        let kept = self.arrangements.bearing();
        if let Some(folder) = self.node.parent() {
            kept.shown_in(folder);
        }
        let (one, moved) =
            (kept.laid(asked.text, Timestamp::now())).map_err(|why| lays_none(&why.to_string()))?;
        if moved {
            self.arrangements.bearing_moved();
        }
        said!(
            "mycelium: {who} laid this realm's bearing, {}: sha256 {}, {} bytes",
            if moved {
                "in place of the one kept"
            } else {
                "which is the one kept"
            },
            one.sha256,
            one.text.len()
        );
        Ok(Response::Bearing(Box::new(one)))
    }

    /// Takes the bearing `told` says, which the end of a link heard
    /// from the machine `from`, and answers the one then kept: that
    /// one, with the machine that told it, where it was laid later
    /// than the one held, and else the one held, which stays. One
    /// kept is shown beside the node's socket and handed on to the
    /// node's links, as one laid here is.
    ///
    /// Its asker is already held to a link's end that hands this node
    /// what `from` told ([`Shared::hands_biddings`]). Refused, the one
    /// kept standing, where `from` is not the machine this node's
    /// record says made it, so a node no machine made takes none;
    /// where that record was kept on an end's own first word, which
    /// a machine beside this one may have said, until its mark is
    /// taken away; where what was told reads as no bearing; where its
    /// sum is not its text's own; where it says it was laid too far
    /// past this node's clock; and where the node's file can't take it.
    pub(super) fn bearing_heard(&self, from: &str, told: &Value) -> Reply {
        let keeps_none =
            |why: &str| format!("{} keeps no bearing {from:?} told: {why}", self.machine);
        if self.made_by().ok().flatten().as_deref() != Some(from) {
            return Err(keeps_none(
                "one is taken from the machine that made this one alone; lay it here where no \
                 machine made this one, or at the machine that did",
            ));
        }
        let laid = |shares: &Places| matches!(shares.maker_said_first(), Ok(false));
        if !self.shares.as_deref().is_some_and(laid) {
            return Err(keeps_none(
                "its record of its maker was kept on an end's own first word, which a machine \
                 beside may have said; it is kept once the mark `said-made-by` is taken from \
                 its state, the node stopped",
            ));
        }
        let one: Bearing = serde_json::from_value(told.clone()).map_err(|error| {
            keeps_none(&format!(
                "it reads as no bearing ({}); it is kept when a node tells one whole",
                shown(&error.to_string(), WHY_SHOWN)
            ))
        })?;
        let kept = self.arrangements.bearing();
        if let Some(folder) = self.node.parent() {
            kept.shown_in(folder);
        }
        let (one, moved) = (kept.heard(one, from, Timestamp::now()))
            .map_err(|why| keeps_none(&why.to_string()))?;
        if moved {
            self.arrangements.bearing_moved();
            said!(
                "mycelium: {from}'s link brought this realm's bearing, kept in place of the \
                 one held: sha256 {}, {} bytes",
                one.sha256,
                one.text.len()
            );
        }
        Ok(Response::Bearing(Box::new(one)))
    }

    /// The machine this node's record says made it, none where no
    /// machine did or the node shares nothing; or why the record can't
    /// be read, as one that names no machine can't.
    fn made_by(&self) -> Result<Option<String>, String> {
        let Some(shares) = &self.shares else {
            return Ok(None);
        };
        if shares.maker_unfit() {
            return Err("it names no machine".to_owned());
        }
        shares.maker().map_err(|error| error.to_string())
    }

    /// Who lays a bearing here, as the log names them, where the asker
    /// may: the person's own login, or an agent the judge names short
    /// of strictly fenced that the second reading shows unfenced
    /// ([`Shared::unfenced_asking`]). Else why not, ending on the way
    /// that works.
    async fn lays_bearing(&self) -> Result<String, String> {
        let (by, _) = self.judged().await.map_err(|why| {
            let why = shown(&why, WHY_SHOWN);
            format!("who asks it can't be told ({why}); {WAY}")
        })?;
        match by {
            By::Person => Ok("the person's own login".to_owned()),
            By::Agent(Kind::Strict) => Err(format!(
                "{by} asks it, and only the person's own login or an unfenced agent lays \
                 one; {WAY}"
            )),
            By::Agent(_) => match self.unfenced_asking(by, None).await {
                Some(sessions) => {
                    let named: Vec<&str> = (sessions.iter().take(NAMED_MOST))
                        .map(|(session, _)| session.as_str())
                        .collect();
                    Ok(format!("an unfenced agent ({})", named.join(", ")))
                }
                None => Err(format!(
                    "an agent asks it that isn't shown unfenced, by each session claiming \
                     it and by the kernel; {WAY}"
                )),
            },
        }
    }
}
