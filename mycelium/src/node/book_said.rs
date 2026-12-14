//! What a node says of its book of starts to whoever asks at its
//! socket.

use super::{First, Shared, claims};
use crate::declared::Kind;
use crate::store::{Presence, Store};
use crate::wire::{ReadsAs, ReadsAsHere, Response};

impl<S: Store> Shared<S> {
    /// The cell this node's book says started each session held here
    /// under one of `held` ([`crate::wire::Request::StartedBy`]),
    /// shared starts left to whoever claims them; a hold it says no
    /// starter of is left out.
    pub(super) fn started_by(&self, held: Vec<String>) -> Response {
        let sessions = self.lock().state.sessions();
        let starters = self.starts.starters().but_shared(claims(&sessions));
        let by = |held: String| {
            let by = starters.of(&self.machine, &held)?.to_owned();
            Some((held, by))
        };
        Response::StartedBy(held.into_iter().filter_map(by).collect())
    }

    /// Tells the book what a judgement found: each session the node
    /// holds a presence of, with the hold it names
    /// ([`super::starts::Starts::names`]), then the holds that live
    /// ([`super::starts::Starts::lives`]); `first` is what the
    /// judgement made of each presence and `holds` those held on this
    /// machine. A presence in `presences`, each the one `first` was
    /// made of at its place, that neither lives nor waits parked
    /// names no hold to the book: the process it names has gone, and
    /// whatever holds that number since is another's. The log is
    /// told of a session a start keeps the most without, once a
    /// hold, and of starts let go for being too many past the bound.
    pub(super) fn tell_book(
        &self,
        first: &[First<'_>],
        presences: &[Presence],
        holds: &[crate::hold::Held],
    ) {
        let now = jiff::Timestamp::now().as_millisecond();
        let here = &self.machine;
        let named = first.iter().zip(presences).filter_map(|(first, presence)| {
            let one = first.session()?;
            let machine = one.machine.as_str();
            let told = super::stands_or_parked(presence);
            let held = one.held.as_deref().filter(|_| told);
            Some((one.id.as_str(), held.map(|held| (machine, held))))
        });
        for ninth in self.starts.names(named, now) {
            let (machine, held, session) = (&ninth.machine, &ninth.held, &ninth.session);
            said!(
                "{machine}'s hold {held} is named by the session {session:?}, and {here}'s \
                 book of starts keeps eight sessions for a hold and keeps these eight for \
                 it already. {session:?} is found by no start of this book once it runs \
                 in another hold, until {here} brings it in or back. This is said once \
                 of each hold while this node runs."
            );
        }
        let own = holds.iter().map(|one| (here.as_str(), one.id.as_str()));
        let claims = first.iter().filter_map(First::claim);
        let let_go = self.starts.lives(claims.chain(own), now);
        if let_go > 0 {
            said!(
                "the book of starts held more starts past its bound than it may, so it let \
                 go of {let_go}, those of the holds started or named longest ago: a cell \
                 whose start was among them is told as started and asked for by nobody"
            );
        }
    }

    /// Whether a session in the hold `asked` names reads a quest here
    /// as it would here ([`crate::wire::Request::ReadsAsHere`]): by
    /// the starts this node's book let begin as that hold on that
    /// machine, or that brought in or back the session said to run
    /// in it, and by the strictest fence among them
    /// ([`super::starts::Starts::strictest`]). The book is this node's
    /// own writing; no word of the other machine's is weighed.
    pub(super) fn reads_as_here(&self, asked: &ReadsAsHere) -> Response {
        let ReadsAsHere {
            machine,
            held,
            session,
        } = asked;
        let here = &self.machine;
        let read = match self.starts.strictest(machine, held, session.as_deref()) {
            None => ReadsAs::No(format!("{here}'s book holds no start of that hold")),
            Some(fence) if fence >= Kind::Strict => {
                ReadsAs::No("that hold was started strict".to_owned())
            }
            Some(_) => ReadsAs::Yes,
        };
        Response::ReadsAsHere(read)
    }
}
