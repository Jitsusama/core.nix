//! What a node says of its book of starts to whoever asks at its
//! socket.

use super::starts::{Ended, Stood};
use super::{First, Shared, claims, stood};
use crate::declared::Kind;
use crate::hold::{self, start::Ends};
use crate::record::Session;
use crate::store::{Presence, Store};
use crate::wire::{ReadsAs, ReadsAsHere, Response};

pub(super) mod relayed;
mod started_on;

impl<S: Store> Shared<S> {
    /// The cell this node says started each session held here under
    /// one of `held` ([`crate::wire::Request::StartedBy`]): the one
    /// its book names, else the one its line keeps as asking a
    /// start relayed here ([`super::starts::Starts::said`]), shared
    /// starts left to whoever claims them; a hold it says no
    /// starter of is left out.
    pub(super) fn started_by(&self, held: Vec<String>) -> Response {
        let sessions = self.lock().state.shared_sessions();
        let claimed = claims(sessions.iter().map(AsRef::as_ref));
        let starters = self.starts.said().but_shared(claimed);
        let by = |held: String| {
            let by = starters.of(&self.machine, &held)?.to_owned();
            Some((held, by))
        };
        Response::StartedBy(held.into_iter().filter_map(by).collect())
    }

    /// `sessions` as this node tells cells of them: each as it was
    /// judged, but one held here names the starter this node's book
    /// counted its start toward ([`super::starts::Starts::starters`]),
    /// and none where the book names none. A judged session names
    /// the cell a line only keeps as asking a relayed start too
    /// ([`Self::started_by`]), and the book grants that cell no end
    /// of the hold, so a notice that went by it would offer the cell
    /// an end this node refuses.
    pub(super) fn as_counted(&self, sessions: &[Session]) -> Vec<Session> {
        let starters = self.starts.starters().but_shared(claims(sessions));
        let counted = |one: &Session| {
            let mut one = one.clone();
            if let Some(held) = one.held.as_deref().filter(|_| one.machine == self.machine) {
                one.started_by = starters.of(&self.machine, held).map(str::to_owned);
            }
            one
        };
        sessions.iter().map(counted).collect()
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
    /// Each judgement then has the book look at the holds here
    /// whose ends nobody told, those that ended while no node ran
    /// and those that still ran as this node started, and say each
    /// whose holder is gone by the outcome that holder kept
    /// ([`super::starts::Starts::looks`]).
    pub(super) fn tell_book(
        &self,
        first: &[First<'_>],
        presences: &[Presence],
        holds: &[hold::Held],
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
        let of = |id: &str| {
            let mut sessions = first.iter().filter_map(First::session);
            sessions.find(|one| one.id == id)
        };
        let goes_by = |id: &str| of(id).map(|one| one.address.as_str());
        for one in self.starts.keeps_first(goes_by, now) {
            let quest = of(&one.first.session).and_then(|session| session.quest.as_deref());
            self.tells_it_stands(&one, quest);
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
        let runs = |held: &str| holds.iter().any(|one| one.id == held);
        self.starts.looks(here, runs, |held| {
            let kept = hold::outcome::read(&self.held, held).ok().flatten()?;
            Ended::kept(&kept)
        });
    }

    /// Tells the cell that asked for the start `one` is of that a
    /// session names its hold ([`stands_said`]), once, as the book
    /// keeps that session as the hold's first; `quest` is the quest
    /// the session says it works in. A start no cell asked for, the
    /// person's among them, is told to nobody: its record says the
    /// same to whoever watches the `start` kind. A telling that
    /// can't be sent is said in the log and not sent again, and the
    /// record stands all the same.
    fn tells_it_stands(&self, one: &Stood, quest: Option<&str>) {
        let Some(asker) = one.asked_by.as_deref() else {
            return;
        };
        if let Err(error) = self.tell_found(asker, stands_said(one, quest)) {
            let (address, machine) = (&one.first.address, &one.machine);
            said!(
                "{asker} isn't told that {address} stands on {machine} as the cell it asked \
                 for: {error}. The start's record says it, and nothing sends this again"
            );
        }
    }

    /// What tells the book how a hold this node begins ended, handed
    /// to the start that begins it ([`hold::start::Starter::start_ending`]):
    /// told once, as the holder ends, the hold's id, how the holder
    /// itself ended and how long after it held. How the program ended
    /// is read of the outcome the holder kept, where it kept one and
    /// it reads, and of the holder's own end otherwise
    /// ([`Ended::read`]); the book decides whether it keeps the end
    /// ([`super::starts::Starts::ended`]).
    pub(super) fn tells_end(&self) -> Ends {
        let (book, machine) = (self.starts.clone(), self.machine.clone());
        let folder = self.held.clone();
        Box::new(move |held, status, after| {
            let kept = hold::outcome::read(&folder, held).ok().flatten();
            book.ended(&machine, held, Ended::read(kept.as_ref(), status, after));
        })
    }

    /// Whether a session in the hold `asked` names reads a quest here
    /// as it would here ([`crate::wire::Request::ReadsAsHere`]): by
    /// the starts this node's book let begin as that hold on that
    /// machine, or that brought in or back the session said to run
    /// in it, and by the strictest fence among them
    /// ([`super::starts::Starts::strictest`]). The book is this node's
    /// own writing; no word of the other machine's is weighed. An ask
    /// that says a session and no hold, as of a conversation a pi
    /// host runs, is read with its hold blank, so the starts that
    /// brought that session in or back are what judge it.
    ///
    /// A hold the book holds no start of reads as here. The link's
    /// end asks only of a machine whose name was proved, so the
    /// machine is the person's whichever book began the hold: a
    /// session a carry's arrival began on another machine, one begun
    /// by hand and one whose start the book let go would each be
    /// refused every quest otherwise, and ask a session at home to
    /// read for them. What a yes opens is a read of a quest's
    /// documents, which sends no scratch and writes nothing.
    pub(super) fn reads_as_here(&self, asked: &ReadsAsHere) -> Response {
        let ReadsAsHere {
            machine,
            held,
            session,
        } = asked;
        let read = match self.starts.strictest(machine, held, session.as_deref()) {
            Some(fence) if fence >= Kind::Strict => {
                ReadsAs::No("that hold was started strict".to_owned())
            }
            Some(_) | None => ReadsAs::Yes,
        };
        Response::ReadsAsHere(read)
    }
}

/// What a cell that asked for a cell is told once a session names
/// the hold its start began: the address that session goes by, the
/// machine and the hold, what the start named the cell where it
/// named it, the quest the session says it works in where that
/// could be a quest's id, and how long after the start was asked
/// the book was told, with the time it was asked where that is a
/// time. The address, the quest and the hold are a presence's own
/// words and prove nothing; a hold that could be no id is said as
/// none ([`stood::repeated`]).
pub(super) fn stands_said(one: &Stood, quest: Option<&str>) -> String {
    let (address, machine) = (&one.first.address, &one.machine);
    let held = stood::repeated(&one.held)
        .map_or_else(|| stood::NO_ID.to_owned(), |held| format!("as {held}"));
    let title = (one.title.as_deref())
        .map(|title| format!(", \"{}\"", stood::plain(title)))
        .unwrap_or_default();
    let quest = quest
        .filter(|quest| crate::forage::is_quest_id(quest))
        .map(|quest| format!(", in {quest}"))
        .unwrap_or_default();
    let after = one.after_s();
    let asked = jiff::Timestamp::from_millisecond(one.asked_at)
        .map(|at| at.strftime(" at %H:%M:%SZ").to_string())
        .unwrap_or_default();
    format!(
        "{address} stands on {machine} as the cell you asked for{title}: held there \
         {held}{quest}, {after} s after you asked{asked}."
    )
}
