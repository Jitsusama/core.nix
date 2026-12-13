//! How many of the other end's sessions an end keeps: the few a
//! worker keeps of another worker's, what an earlier link left
//! counted against them, and the letting go of those past the few.

use crate::link::End;
use crate::store::Store;
use std::io;

/// How many of the other end's sessions an end keeps
/// ([`End::past_few`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::link) enum Keeps {
    /// Every one it is told: its way in makes the other end its worker
    /// or releases it.
    Every,
    /// No more than [`stubs::MOST_FROM`] of a worker's, where this end
    /// keeps what a worker would ([`Homed::keeps_few`]), with none left
    /// out yet.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    /// [`Homed::keeps_few`]: crate::link::Homed::keeps_few
    Few,
    /// The same, the log having heard of one left out.
    FewSaid,
}

impl Keeps {
    /// By a way in that makes the other end this machine's `own`, its
    /// worker or one it releases, or doesn't.
    pub(in crate::link) const fn of(own: bool) -> Self {
        if own { Self::Every } else { Self::Few }
    }
}

/// Whether what an earlier link left of the other end's sessions is
/// counted against what this end keeps of them ([`End::count_left`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::link) enum Earlier {
    /// Not yet: no Have has settled it, and the store wasn't read.
    Uncounted,
    /// By the link's Have, or read from the store the once.
    Counted,
}

impl<S: Store> End<S> {
    /// Whether `session`, which the other end tells, is one more than
    /// this end keeps of another worker's ([`Homed::keeps_few`]): the
    /// store keeps [`stubs::MOST_FROM`] through that machine already,
    /// those this link put and those an earlier one left
    /// ([`Self::count_left`]), `session` is none of them, and its id
    /// comes after theirs. One whose id comes before the last kept
    /// takes that one's place: a worker that links again tells by ids
    /// alone and ends what it now leaves out only once it hears this
    /// end is a worker ([`Self::fewer`]), so the new one comes ahead of
    /// that end, and left out it would stay unseen here until its
    /// presence next changed.
    ///
    /// Never so of a machine this end's way in makes its worker or
    /// releases, whose every session its maker keeps whatever either
    /// declares. One left out is said once a link, is kept when it is
    /// told again with room, and what it says it is reached by counts
    /// all the same ([`Self::spoke`]).
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    /// [`Homed::keeps_few`]: crate::link::Homed::keeps_few
    pub(in crate::link) fn past_few(&mut self, session: &str) -> bool {
        if matches!(self.keeps, Keeps::Every) || !self.homed.keeps_few() {
            return false;
        }
        self.count_left();
        let most = self.most_between_workers();
        if self.carried.contains(session)
            || self.lived.contains(session)
            || self.carried.union(&self.lived).count() < most
        {
            return false;
        }
        let last = self.carried.union(&self.lived).max().cloned();
        if let Some(last) = last.filter(|last| session < last.as_str())
            && self.let_go_kept(&last).is_ok()
        {
            return false;
        }
        if matches!(
            std::mem::replace(&mut self.keeps, Keeps::FewSaid),
            Keeps::Few
        ) {
            said!(
                "{}, a worker, told more than the {} of its sessions {} keeps: \
                 {} and each past them is left out, and kept if told again once one ends",
                self.other,
                most,
                self.keeps_as(),
                crate::declared::controls_escaped(session)
            );
        }
        true
    }

    /// What this end is said to be where it keeps few of a worker's
    /// sessions ([`Homed::keeps_few`]): a worker, or a machine held
    /// by its reach, which keeps what a worker would.
    ///
    /// [`Homed::keeps_few`]: crate::link::Homed::keeps_few
    fn keeps_as(&self) -> &'static str {
        if self.homed.works_here() == Some(true) {
            "another worker"
        } else {
            "a machine held to a worker's rules"
        }
    }

    /// Lets go `session`, one kept of the other end's past what a
    /// worker keeps of another worker's, as its end would
    /// ([`Self::hear_ended`]), but for what it says it is reached by,
    /// which counts while it lives there ([`Self::spoke`]).
    fn let_go_kept(&mut self, session: &str) -> io::Result<()> {
        let spoke = self.spoken.remove(session);
        let gone = self.hear_ended(session);
        if let Some(spoke) = spoke {
            self.spoken.insert(session.to_owned(), spoke);
        }
        gone
    }

    /// Counts among `lived` each session the store keeps through the
    /// other end's machine, once, on a link whose Have hasn't settled
    /// them ([`Self::take_have`]): an end that opens with no Have was
    /// else kept [`stubs::MOST_FROM`] more at every link made again.
    /// The store is read the once, never as each presence comes, since
    /// a read is of every presence.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    fn count_left(&mut self) {
        if matches!(
            std::mem::replace(&mut self.earlier, Earlier::Counted),
            Earlier::Counted
        ) {
            return;
        }
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() == Some(self.other.as_str()) {
                self.lived.insert(presence.session);
            }
        }
    }

    /// Lets go what this end keeps of the other's sessions past
    /// [`stubs::MOST_FROM`] once both are heard to be workers
    /// ([`Homed::keeps_few`]): what was told before either said so, or
    /// an earlier link left, was kept whole, as a lasting machine's is.
    /// The first by id stay, and one let go is kept if told again with
    /// room. What each says it is reached by counts all the same
    /// ([`Self::spoke`]).
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    /// [`Homed::keeps_few`]: crate::link::Homed::keeps_few
    pub(in crate::link) fn keep_few(&mut self) -> io::Result<()> {
        if matches!(self.keeps, Keeps::Every) || !self.homed.keeps_few() {
            return Ok(());
        }
        self.count_left();
        let most = self.most_between_workers();
        let mut kept: Vec<String> = self.carried.union(&self.lived).cloned().collect();
        if kept.len() <= most {
            return Ok(());
        }
        kept.sort();
        let past = kept.split_off(most);
        said!(
            "{}, a worker, had {} of its sessions kept here past the {} {} keeps, and \
             each is let go, and kept if told again once one ends",
            self.other,
            past.len(),
            most,
            self.keeps_as()
        );
        for session in past {
            self.let_go_kept(&session)?;
        }
        Ok(())
    }
}
