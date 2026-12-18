//! Why a sprout's session stays on the machine it starts on: laid
//! in the seed its start hands its session, of either shape, and
//! nowhere else, whatever else the sprout names; and said where
//! the seed that would carry it is left out.

use super::quest::its_seed;
use super::{SEED_VARIABLE, Sprouted};
use crate::wire::WhyItStays;

/// What a seed left out says of the why its sprout said: it went
/// with the seed, so its session knows no reason to stay and leaves
/// its machine as any other does.
pub(super) const WHY_GOES_WITH_ITS_SEED: &str = "why it stays goes with its seed, so its \
                                                 session is carried as any other";

impl Sprouted {
    /// Says why its session stays on the machine it starts on,
    /// where its sprout says `why`, in the seed of its start's
    /// command and of the one written beside it for a zone that
    /// isn't checked out here, of whichever shape, and nowhere
    /// else: which sessions leave a machine is settled there, by
    /// what each says of itself, and a session knows why it stays
    /// only by what its start handed it. So a node the start is
    /// handed on to needs no word of it, and none keeps one. It is
    /// said whatever else the sprout names, a model among them.
    /// Where a command has no seed, what it left out says the why
    /// went with it.
    pub(super) fn stays_by(&mut self, why: Option<&WhyItStays>) {
        let Some(why) = why else {
            return;
        };
        if !says_why(&mut self.start.command, why) {
            let went = WHY_GOES_WITH_ITS_SEED.to_owned();
            self.left_out.reasons.push(went);
        }
        if let Some(out) = &mut self.out
            && !says_why(&mut out.command, why)
        {
            out.reasons.push(WHY_GOES_WITH_ITS_SEED.to_owned());
        }
    }
}

/// Has the seed `command` hands its session say `why` under the
/// key a sprout says it by ([`WhyItStays::KEY`]), and says whether
/// it has a seed to say it: one of either shape, since a session
/// stays for its reason whether it makes a quest or works one
/// named. It is laid in a seed and nowhere else, and a seed's hash
/// is of its words and its link, so it stands as it was
/// ([`super::seed_hash`]).
fn says_why(command: &mut [String], why: &WhyItStays) -> bool {
    let Some((word, mut data)) = its_seed(command) else {
        return false;
    };
    data.insert(WhyItStays::KEY.to_owned(), why.as_str().into());
    *word = format!("{SEED_VARIABLE}={}", serde_json::Value::Object(data));
    true
}
