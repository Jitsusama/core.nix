//! The kind of work a sprout hands over: laid in the seed its
//! start hands its session, of either shape, and nowhere else; left
//! out where the sprout names the model its session runs on, which
//! then stands; and said where the seed that would carry it is left
//! out.

use super::quest::its_seed;
use super::{SEED_VARIABLE, Sprouted};
use crate::wire::{KindOfWork, Model, Sprout, WhyItStays};

/// The kind of work a sprout says it hands over and the model it
/// names for its session, each where it says one: what decides
/// whether its seed says the kind ([`Sprouted::hands_over`]).
pub(super) type Handed<'a> = (Option<&'a KindOfWork>, Option<&'a Model>);

/// What a seed left out says of the kind its sprout said: it went
/// with the seed, so its session is handed none and runs on the
/// model its machine chooses for any.
pub(super) const KIND_GOES_WITH_ITS_SEED: &str = "the kind of work it hands over goes with its \
                                                  seed, so its session is handed none";

/// What is said of the kind a sprout said beside a model: the seed
/// says no kind, so no harness moves its session off the model its
/// asker named.
const MODEL_STANDS: &str = "the kind of work it hands over is left out of its seed, since it \
                            names the model its session runs on, and that model stands";

impl Sprouted {
    /// [`Self::seeded_too`] of what the sprout `asked` says of the
    /// kind of work, of the model and of why its session stays.
    pub(super) fn seeded_as(&mut self, under: Option<&str>, asked: &Sprout) {
        let handed = (asked.kind.as_ref(), asked.model.as_ref());
        self.seeded_too(under, handed, asked.stays.as_ref());
    }

    /// Lays in its seed what its sprout says that a seed alone
    /// carries: the id its session's quest is made `under`
    /// ([`Self::made_under`]), the kind of work it hands over
    /// ([`Self::hands_over`]) and why its session `stays` on the
    /// machine it starts on ([`Self::stays_by`]), each where it
    /// says one.
    pub(super) fn seeded_too(
        &mut self,
        under: Option<&str>,
        handed: Handed<'_>,
        stays: Option<&WhyItStays>,
    ) {
        if let Some(under) = under {
            self.made_under(under);
        }
        self.hands_over(handed);
        self.stays_by(stays);
    }

    /// Says the kind of work its sprout hands over, where it says
    /// one, in the seed of its start's command and of the one
    /// written beside it for a zone that isn't checked out here, of
    /// whichever shape, and nowhere else: a harness reads the word
    /// on the machine its session starts on, which alone knows the
    /// model that does that kind of work there, and a node the
    /// start is handed on to needs no word of it. Where the sprout
    /// names a model too, that model is one its asker chose, so
    /// the seed says no kind and what it left out says the model
    /// stands. Where a command has no seed, what it left out says
    /// the kind went with it.
    fn hands_over(&mut self, (kind, model): Handed<'_>) {
        let Some(kind) = kind else {
            return;
        };
        let unsaid = |command: &mut [String]| match model {
            Some(_) => Some(MODEL_STANDS),
            None if of_kind(command, kind) => None,
            None => Some(KIND_GOES_WITH_ITS_SEED),
        };
        if let Some(why) = unsaid(&mut self.start.command) {
            self.left_out.reasons.push(why.to_owned());
        }
        if let Some(out) = &mut self.out
            && let Some(why) = unsaid(&mut out.command)
        {
            out.reasons.push(why.to_owned());
        }
    }
}

/// Has the seed `command` hands its session say `kind` under the
/// key a sprout says it by ([`KindOfWork::KEY`]), and says whether
/// it has a seed to say it: one of either shape, since work has a
/// kind whether its session makes a quest or works one named. It is
/// laid in a seed and nowhere else, and a seed's hash is of its
/// words and its link, so it stands as it was ([`super::seed_hash`]).
fn of_kind(command: &mut [String], kind: &KindOfWork) -> bool {
    let Some((word, mut data)) = its_seed(command) else {
        return false;
    };
    data.insert(KindOfWork::KEY.to_owned(), kind.as_str().into());
    *word = format!("{SEED_VARIABLE}={}", serde_json::Value::Object(data));
    true
}
