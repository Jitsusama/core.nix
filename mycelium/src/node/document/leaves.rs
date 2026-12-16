//! Whether what a session of this machine wrote may leave it: the
//! one judge for a road that sends a session's words to another
//! machine. A node keeps sessions that are no work of the realm it
//! serves, since a session presents to its machine's first realm
//! unless it is told another, and what one wrote can't be taken
//! back once it is sent. So a session's words leave only where the
//! session is shown to be the realm's work by its quest: this
//! node's own record lists the session on a quest, that quest's
//! README names this node's own realm as its realm
//! ([`realm_named`]), and the quest is one whose documents this
//! node sends by name ([`super::kept_home`]). The realm is asked
//! as well as the mark because a store holds quests that say no
//! realm, a person's own among them, and few of those are marked
//! to stay: what isn't said to be this realm's is not shown to be.
//! Everything else stays, and what can't be read is read as
//! staying: a session on no quest, one the record doesn't list, a
//! quest that names no realm or another's, one that keeps its
//! documents home, and one whose README or store can't be read.
//! Nothing is asked of which machine would be sent them.

use std::fs;
use std::io::Read as _;

use super::{README_READ, opened};
use crate::node::Shared;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Whether what `session` wrote may be sent to another machine:
    /// this node's record lists it on a quest whose README names
    /// this node's realm and whose documents this node sends by
    /// name. No where that can't be shown.
    pub(in crate::node) fn words_may_leave(&self, session: &str) -> bool {
        let quest = (self.lock().state.each_session())
            .find(|one| one.id == session)
            .and_then(|one| one.quest.clone());
        let (Some(quest), Some(places)) = (quest, self.shares.as_deref()) else {
            return false;
        };
        if super::kept_home(&places.quests, &quest) {
            return false;
        }
        let named = opened(&places.quests, &quest)
            .ok()
            .and_then(|(_, readme)| realm_named(readme));
        named.as_deref() == Some(self.realm.as_str())
    }
}

/// The realm `readme`, a quest's as [`opened`], names as the
/// quest's: what follows `realm:` on the one line of its front
/// matter that begins so, read to the letter. None where that
/// can't be told for sure: a README that isn't text, one with no
/// front matter on its first line or whose front matter doesn't
/// close within what is read, and one that says the key on no
/// line, on more than one, or with nothing after it. A word quoted
/// or followed by a note is no realm's name, so it names none this
/// node is.
fn realm_named(readme: fs::File) -> Option<String> {
    const KEY: &str = "realm:";
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front).ok()?;
    let text = std::str::from_utf8(&front).ok()?;
    let mut lines = text.split('\n');
    if text.contains('\0') || lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut said = Vec::new();
    let closed = lines.any(|line| {
        let closes = line.trim_end() == "---";
        said.extend(line.strip_prefix(KEY).filter(|_| !closes));
        closes
    });
    match said[..] {
        [one] if closed && !one.trim().is_empty() => Some(one.trim().to_owned()),
        _ => None,
    }
}
