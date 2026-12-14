//! What a carry says of the sessions it told that hadn't carried
//! when its patience ended.

use std::fmt::Write as _;

use super::{Hands, session_id};
use crate::record::Session;

/// What a carry whose patience ended says of `sessions`, told, whose
/// ids are still `left`: that each didn't carry in time, and of one
/// whose done file is in the handover but starts nothing as it stands
/// ([`Hands::unread`]), why. Such a file is waited on as one not yet
/// written, since one left by an earlier carry is written afresh by
/// the session told, so only a carry that waited it out fails for it.
/// And of one whose refusal the last look couldn't read
/// ([`Hands::refusals_unread`]), that and why: it may have refused,
/// and until the change after 7 December 2026's a carry that waited
/// such a file out said only that its session was late. It says
/// what is known and no more: something stands at the refusal's
/// name, and whether its session refused isn't known. Until the
/// change after that one it said the session `left a refusal nobody
/// could read`, which nothing had shown, ahead of a reason that said
/// it couldn't be read again.
pub(super) fn not_in_time(hands: &mut impl Hands, sessions: &[Session], left: &[&str]) -> String {
    let unread = hands.unread();
    let refusals = hands.refusals_unread();
    let late: Vec<(&Session, &str)> = sessions
        .iter()
        .filter_map(|one| Some((one, session_id(one)?)))
        .filter(|(_, id)| left.contains(id))
        .collect();
    let names: Vec<&str> = late.iter().map(|(one, _)| one.address.as_str()).collect();
    let whys: String = late
        .iter()
        .filter_map(|(one, id)| {
            let (_, why) = unread.iter().find(|(filed, _)| filed == id)?;
            Some(format!(
                "; {} left a done file nothing starts from, since {why}",
                one.address
            ))
        })
        .chain(late.iter().filter_map(|(one, id)| {
            let (_, why) = refusals.iter().find(|(filed, _)| filed == id)?;
            Some(format!(
                "; whether {} refused isn't known: something stands at its refusal's \
                 name, and {why}",
                one.address
            ))
        }))
        .collect();
    format!("{} didn't carry its work in time{whys}", names.join(", "))
}

/// What a carry whose patience ended says of each of `sessions` whose
/// id is among `before`: one whose done file its last look read in
/// the handover, not yet started from, that the hands don't read as
/// left since the carry was ordered ([`Hands::left_since_told`]):
/// dated before it, or one they couldn't open again to date, of
/// which the same is said. By the clock that file is
/// one an earlier carry left, which the session told writes afresh, so
/// it was waited on. Written after this machine's clock went back,
/// the carry's own done file is dated so too, and nothing here tells
/// the two apart: it says how the file is dated and what it may be
/// where the clock went back. The command's hands date a file by the time
/// it says, or by when it last changed where it says none they can
/// read or one too far ahead of this machine's clock
/// ([`crate::carry::through::left_at`]). It names no call, since it
/// holds as well of a session that runs here still over a file an
/// earlier carry left.
pub(super) fn dated_before(sessions: &[Session], before: &[&str]) -> String {
    let mut said = String::new();
    for one in sessions {
        if session_id(one).is_some_and(|id| before.contains(&id)) {
            let _ = write!(
                said,
                "; {}'s done file in the handover is dated before this carry was ordered, \
                 so it was waited on as one an earlier carry left; where this machine's \
                 clock went back since, it may be this carry's",
                one.address
            );
        }
    }
    said
}
