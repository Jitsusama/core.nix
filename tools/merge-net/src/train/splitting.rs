//! What the train knows of its riders from the candidates it ran: which
//! of them a red candidate lies among, and since when no builder has
//! taken a candidate, so a run that checked nothing neither loses that
//! search nor holds the riders aboard for ever.

/// How long, in seconds, candidates may go untaken before the last one's
/// riders fall back to running again alone: as long as the net's watch
/// sends a run again for (15 sends two minutes apart). A count would be
/// gone in two minutes when nix-offload refuses at once, and the upload
/// hold of 16 November kept a candidate untaken for 22 minutes.
pub(super) const UNTAKEN_FOR: u64 = 30 * 60;

/// What follows a red candidate.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum After {
    /// The next candidate takes fewer riders.
    Narrows,
    /// The one rider that rode it alone falls.
    Falls,
    /// Every rider falls, since the train is red for more than one of them.
    AllFall,
}

/// What the train knows of its riders from the candidates it ran, so it
/// finds the rider that breaks a candidate by halves. A front half that
/// lands leaves the break among the riders after it, so the next takes
/// half of those rather than all of them again: forgetting that took
/// seven runs to find the fourth or fifth of five riders. A second rider
/// falling alone with nothing landed between says the train is red for
/// more than its riders, as for a main that broke or a gate that failed
/// to run, so every rider falls back to running again alone rather than
/// the train halving through each of them: about twice their number in
/// runs, where falling costs one each. Two riders that each break it,
/// boarded one after the other, read the same, and the riders behind
/// them fall back too: telling the two apart takes a run of main alone,
/// and falling back costs only what each paid before the train. The
/// riders a red lies among are kept by head, not counted, since one may
/// leave the train other than by landing, as one whose merge conflicts
/// with main, or whose pull request closed, does: a count went on
/// narrowing to riders that boarded after the red, which no search had
/// run.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Splitting {
    /// The heads of the riders a red candidate is known to lie among, in
    /// the order they ride; none while no red is being searched.
    suspects: Vec<String>,
    /// Whether a rider fell riding alone since the train last landed.
    fell_alone: bool,
    /// Whether GitHub refused the last candidate's first rider, nothing
    /// landing since.
    turned: bool,
    /// When the first of the candidates in a row no builder took ended;
    /// none since one was taken.
    untaken_since: Option<u64>,
    /// When the train first yielded to a run another checkout says
    /// since a candidate last went untaken; none where it hasn't.
    yielded_since: Option<u64>,
    /// Whether the candidate riding now is an urgent rider's, ahead of the
    /// search ([`Splitting::ahead`]).
    riding_ahead: bool,
}

impl Splitting {
    /// How many riders, the first to ride, the next candidate takes.
    pub(super) fn take(&self) -> usize {
        match self.suspects.len() {
            0 => usize::MAX,
            suspects => (suspects / 2).max(1),
        }
    }

    /// Whether `head` may ride the next candidate: any rider while no red
    /// is searched, else only one the red lies among.
    pub(super) fn may_ride(&self, head: &str) -> bool {
        self.suspects.is_empty() || self.suspects.iter().any(|suspect| suspect == head)
    }

    /// The riders `waiting` are those aboard now, so a suspect that left
    /// the train other than by landing is searched no more, and a search
    /// none of whose riders is left ends.
    pub(super) fn aboard(&mut self, waiting: &[String]) {
        self.suspects.retain(|suspect| waiting.contains(suspect));
    }

    /// Of the heads of the urgent riders aboard, `urgent`, the one that
    /// rides a candidate of its own ahead of the search: the first the red
    /// doesn't lie among that can board now, among `boarding`, while one
    /// is searched. A revert mends main, and a search takes about as many
    /// runs as the halvings of its suspects, near an hour for eleven
    /// riders, which a revert waiting behind it would add to main's
    /// breakage; riding with the suspects would make the search blame it
    /// for their red. One at a time, so one urgent rider's red never fells
    /// another, and only one that can board, so one waiting on GitHub
    /// never stalls the search. None while no red is searched, since then
    /// urgent riders go first in the candidate every rider may ride. The
    /// next candidate is that rider's alone, or the search's when none.
    pub(super) fn ahead(&mut self, urgent: &[String], boarding: &[String]) -> Option<String> {
        let ahead = urgent
            .iter()
            .filter(|_| !self.suspects.is_empty())
            .find(|head| !self.suspects.contains(head) && boarding.contains(head))
            .cloned();
        self.riding_ahead = ahead.is_some();
        ahead
    }

    /// The urgent rider ridden ahead of the search failed: a builder took
    /// the candidate, and the search stands as it was, since its red says
    /// nothing of the suspects.
    pub(super) fn red_ahead(&mut self) {
        self.taken();
    }

    /// Whether a red is being searched, so the riders of the candidate
    /// that failed were built apart already, as the first red's were.
    pub(super) fn searching(&self) -> bool {
        !self.suspects.is_empty()
    }

    /// A candidate of the riders `riding` failed.
    pub(super) fn red(&mut self, riding: &[String]) -> After {
        if riding.len() > 1 {
            self.suspects = riding.to_vec();
            return After::Narrows;
        }
        let twice = self.fell_alone;
        *self = Self {
            suspects: Vec::new(),
            fell_alone: !twice,
            turned: false,
            untaken_since: None,
            yielded_since: None,
            riding_ahead: false,
        };
        if twice { After::AllFall } else { After::Falls }
    }

    /// A candidate no builder took ended `now`: whether the train tries
    /// again with its riders aboard and its search as it was, rather than
    /// that candidate's riders falling. Once candidates have gone untaken
    /// for `UNTAKEN_FOR` the search starts afresh, as those riders fall.
    /// A train that yields tries no builder, so the time it yielded
    /// isn't counted (`yield_ends`): a run elsewhere that outlasts the
    /// wait would else fall them after two tries a yield apart.
    pub(super) fn untaken(&mut self, now: u64) -> bool {
        let since = *self.untaken_since.get_or_insert(now);
        if now.saturating_sub(since) < UNTAKEN_FOR {
            return true;
        }
        *self = Self::default();
        false
    }

    /// Whether the train searches no red, waits on no builder, and is one
    /// red or refusal from nothing that would empty it, so a change that
    /// boards now rides a run that could land it, rather than one that
    /// could drop it for a red or an outage not its own. After a rider
    /// fell alone, or GitHub refused the first rider, the next red or
    /// refusal drops every rider, a boarder whose red it isn't among them.
    pub(super) fn clear(&self) -> bool {
        self.suspects.is_empty() && !self.fell_alone && !self.turned && self.untaken_since.is_none()
    }

    /// The train yielded at `now` to the run another checkout says,
    /// so the wait for a builder stands still from the first such
    /// yield until the train yields no more (`yield_ends`).
    pub(super) fn yields(&mut self, now: u64) {
        self.yielded_since.get_or_insert(now);
    }

    /// The train yields to no run at `now`: the time since it first
    /// yielded is taken off the wait for a builder, which goes on
    /// from here. Taken off at the next candidate none took, what
    /// the train's own candidate waited after the yield went with it.
    pub(super) fn yield_ends(&mut self, now: u64) {
        // A stand-in for the red: a yield that ended is ended again.
        let Some(at) = self.yielded_since else {
            return;
        };
        let yielded = now.saturating_sub(at);
        self.untaken_since = self.untaken_since.map(|since| since + yielded);
    }

    /// A builder took a candidate, whatever it found.
    pub(super) fn taken(&mut self) {
        self.untaken_since = None;
    }

    /// The riders `left` left the front of the train, landed or refused.
    pub(super) fn landed(&mut self, left: &[String]) {
        self.suspects.retain(|suspect| !left.contains(suspect));
        self.fell_alone = false;
        self.turned = false;
    }

    /// GitHub refused a passing candidate's first rider, which leaves the
    /// front as a landing would: whether it refused the one before it too,
    /// nothing landing between. A refusal no rider earns, as for a token
    /// that can't merge or a rule GitHub added, refuses each in turn, and
    /// one gate run each, about 13 minutes, would empty the train.
    /// One refused riding ahead of the search counts toward no run, since
    /// a second would end the search it stood apart from.
    pub(super) fn turned(&mut self, refused: &str) -> bool {
        if self.riding_ahead {
            return false;
        }
        self.suspects.retain(|suspect| suspect != refused);
        let twice = self.turned;
        self.turned = !twice;
        twice
    }
}
