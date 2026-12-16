//! The last words of a worker's sessions gone from it.
//!
//! Only a session a worker holds a presence for speaks through it, and
//! a message whose sender holds none waits two minutes for one
//! ([`super::waiting`]). A session that ended on its worker says its
//! presence no more, so what it said last, reaching this machine once
//! its end was carried out, waited those minutes and was let go:
//! twenty such at the owner's desk on 8 December 2026, each of a seat
//! gone from its room, kept nowhere.
//!
//! This machine keeps each session a worker ran for a week after it
//! let its presence go, as that worker last said it
//! ([`Store::gone`]). So a message signed by a name such a session
//! answered to, which no session living elsewhere answers to now, is
//! taken as that session's. The worker said the presence that listed
//! the name and could say one again, so this gives it no word it
//! couldn't say with a presence standing; and only the worker that
//! ran the session says them.
//!
//! The names are read from the store at a link's first need of them,
//! and that reading stands a minute ([`READ_EVERY`]) or until the
//! link itself lets a session of the worker's go. The record is every
//! machine's week of sessions on disk, read on the thread every link
//! shares, and a worker says what it likes: each line signed by a
//! name nobody holds would else read it, as one read whenever
//! presence had moved would at a desk, where presence moves many
//! times a second and a worker's own presence moves it (council
//! 000150). While a link to a worker stands it is that link that
//! lets the worker's sessions go, each kept as gone as it is let
//! go, so none it lets go is missed by a reading held. An end the
//! worker says of a session never kept lets nothing go, so it drops
//! no reading either (council 000151). One another
//! hand let go is known within the minute, and a line that came
//! before it was known waits its two minutes as before.
//!
//! A session carried from a worker to one beside it, with no machine
//! between that kept its lines, is the other way about: it lives
//! here now, and the answers it gave are on the worker it left. That
//! worker's word of one is signed with a name a session here holds,
//! which a worker's word may not be, so the session held its
//! questions here and none of its answers. Such a word is taken
//! where it answers something, the link proved the worker one
//! beside, and each session that holds the name lives here in a
//! hold this machine's own node started as an arrival from that
//! worker ([`crate::carry::arrives`]). That record is this node's,
//! made as it let the arrival in, so the worker signs so only for a
//! session it carried here itself, whose every line before was its
//! own to say. Kept as the worker's word, it is passed on to no
//! machine, and it steers nothing. A hold started again says no
//! arrival, so a word the worker signs so after that is refused as
//! any is.

use std::collections::BTreeSet;
use std::collections::HashSet;
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use super::{End, answers_to, cut, holds_name, id_said, now, stub_naming};
use crate::hold;
use crate::store::{self, Store};

/// How long what was read of a worker's sessions gone stands, where
/// the link let none go since.
const READ_EVERY: Duration = Duration::from_secs(60);

/// How many senders a link's log names as taken so, the first line of
/// each: a worker signs as many names as it has had sessions.
const SAID_OF: usize = 64;

/// What a link to a worker knows of that worker's sessions gone.
#[derive(Default)]
pub(super) struct LastWords {
    /// Each name a session gone from the worker answered to, in lower
    /// case, as of `read`.
    names: HashSet<String>,
    /// When `names` was read, where it has been and the link let no
    /// session go since.
    read: Option<Instant>,
    /// The names whose first line taken so was said.
    said: BTreeSet<String>,
    /// Each session a hold here runs as an arrival from the worker,
    /// as the holds last read say.
    arrived: HashSet<String>,
}

impl LastWords {
    /// Whether a session `store` keeps as gone from `worker` answered
    /// to `name`, by what was read of them no longer before `now`
    /// than [`READ_EVERY`].
    pub(super) fn answers(
        &mut self,
        store: &impl Store,
        worker: &str,
        name: &str,
        now: Instant,
    ) -> bool {
        let stands =
            (self.read).is_some_and(|read| now.saturating_duration_since(read) < READ_EVERY);
        if !stands {
            self.names = (store.gone().into_iter())
                .filter(|gone| gone.elsewhere.as_deref() == Some(worker))
                .flat_map(|gone| super::names(&gone.session, &gone.body))
                .map(|name| name.to_ascii_lowercase())
                .collect();
            self.read = Some(now);
        }
        self.names.contains(&name.to_ascii_lowercase())
    }

    /// Reads the sessions gone anew at the next need of them: the
    /// link let one of the worker's go.
    pub(super) fn let_go(&mut self) {
        self.read = None;
    }

    /// Whether a line taken as `name`'s is the first such of that
    /// name this link says, of the [`SAID_OF`] it says.
    pub(super) fn first(&mut self, name: &str) -> bool {
        self.said.len() < SAID_OF && self.said.insert(name.to_ascii_lowercase())
    }

    /// Keeps, of `held`, the holds here as last read, each session
    /// one runs as an arrival from `worker`.
    pub(super) fn arrived_from(&mut self, held: &[hold::Held], worker: &str) {
        self.arrived = (held.iter())
            .filter_map(|one| crate::carry::arrives(&one.command))
            .filter(|arrives| arrives.from == worker)
            .map(|arrives| arrives.session.to_owned())
            .collect();
    }
}

impl<S: Store> End<S> {
    /// Whether `body`, a worker's message `id` signed `from`, is an
    /// answer of a session the other end carried here: it answers
    /// something, the link proved that end a worker beside
    /// ([`Self::hears_a_proven_sibling`]), and each session among
    /// `presences` that holds the name against it lives here in a
    /// hold that runs its arrival from that end. The log says the
    /// first such line of a name.
    pub(super) fn came_after_its_sayer(
        &mut self,
        id: &str,
        body: &Value,
        from: &str,
        presences: &[store::Presence],
    ) -> bool {
        let answers = body.get("re").and_then(Value::as_str);
        if !(answers.is_some_and(|re| !re.is_empty()) && self.hears_a_proven_sibling()) {
            return false;
        }
        let (now, other) = (now(), self.other.as_str());
        let mut holds = (presences.iter())
            .filter(|one| one.elsewhere.as_deref() != Some(other))
            .filter(|one| answers_to(one, from) && holds_name(one, from, now))
            .filter(|one| !stub_naming(one, other))
            .peekable();
        let arrived = &self.last_words.arrived;
        let carried = holds.peek().is_some()
            && holds.all(|one| one.elsewhere.is_none() && arrived.contains(&one.session));
        if carried && self.last_words.first(from) {
            said!(
                "{} said {} as {}, which a session it carried here answers to, by the hold \
                 this machine's node started for its arrival, so it is taken as an answer \
                 that session gave there, as each more it signs so over this link is, unsaid",
                self.other,
                id_said(id),
                cut(from)
            );
        }
        carried
    }
}
