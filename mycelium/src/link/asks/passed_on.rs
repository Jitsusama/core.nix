//! A steer for a session that lives on another machine than the
//! one its link reaches, which the node at the link's far end is to
//! pass on: a pick the person makes where a stub that node told
//! shows them the session. Its frame names the machine the session
//! lives on. Only a pick goes this way, and what the end that
//! hears one answers: it writes none of it into an inbox of its own
//! machine, refuses one for a session it told no stub of from that
//! machine, and passes none on yet.

use serde_json::Value;

use crate::link::{End, cut, stubs};
use crate::steer::Steer;
use crate::store::Store;

/// Why `steer`, said for a session living on the machine `on`, is
/// passed on by nobody, as the end of the machine `here` says it,
/// where it is no pick ([`Steer::picks`]): what the person types
/// stays on the machine they typed it on, and a node passes on for
/// another only a choice they picked of those shown.
fn no_pick(here: &str, steer: &Steer, on: &str) -> Option<String> {
    let (address, on) = (cut(&steer.address), cut(on));
    (!steer.picks()).then(|| {
        format!(
            "{here} passes on only a pick, a choice an ask or a look shows, and this steer \
             for {address} on {on} is none: say it on that machine"
        )
    })
}

/// Why `steer` stays on the machine `here`, where it does: one its
/// node laid a machine on, for the other end to pass it on to
/// ([`Steer::passes_to`]), crosses only where it is a pick. Every
/// other steer is none of this file's to hold.
pub(in crate::link) fn stays_because(steer: &Steer, here: &str) -> Option<String> {
    no_pick(here, steer, steer.passes_to()?)
}

impl<S: Store> End<S> {
    /// Why this end passes on no `steer` the other end said for a
    /// session living on the machine `on`: nothing of such a steer
    /// is written here, since its session has no inbox on this
    /// machine. One that is no pick is refused as such
    /// ([`no_pick`]), and so is one for a session this end told
    /// the other no stub of from that machine
    /// ([`Self::told_living_on`]): the machine is that end's word,
    /// and an end reaches through this one only to a session this
    /// one showed it. A word in any other shape than a name is the
    /// name of no machine this end told a stub from, and is said
    /// back as it was written. A pick for a session it did tell is
    /// refused too, saying that none is passed on yet, which its
    /// hello says as well
    /// ([`crate::link::membership::Hello::steers_on`]).
    pub(super) fn passes_none_on(&self, steer: &Steer, on: &Value) -> String {
        let here = &self.here;
        let named = on.as_str();
        let on = named.map_or_else(|| on.to_string(), str::to_owned);
        if let Some(why) = no_pick(here, steer, &on) {
            return why;
        }
        let told = named.is_some_and(|on| self.told_living_on(&steer.address, on));
        let (address, on) = (cut(&steer.address), cut(&on));
        if !told {
            return format!(
                "{here} told {} of no session {address} living on {on}, so it passes no \
                 steer there and writes none here: make the pick on that machine",
                self.other
            );
        }
        format!(
            "{here} passes no steer on to {on} yet, so this pick for {address} is said to \
             no session: make the pick on that machine"
        )
    }

    /// Whether this link has said, and not said ended since, a stub
    /// of a session that goes by `address` and lives on the machine
    /// `on`, as the stub says both.
    fn told_living_on(&self, address: &str, on: &str) -> bool {
        self.sent.values().any(|said| {
            let lives_on = said.body.get(stubs::RELAYED_FROM).and_then(Value::as_str);
            let addresses = said.body.get("addresses").and_then(Value::as_array);
            let mut goes_by = addresses.into_iter().flatten().filter_map(Value::as_str);
            lives_on == Some(on) && goes_by.any(|its| its.eq_ignore_ascii_case(address))
        })
    }
}
