//! How one machine was judged for work, as the placements log keeps
//! it for each machine of a decision.

use serde::{Deserialize, Serialize};

/// How one machine was judged for work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a field of the placement log apart, so a record kept before one was \
              judged still reads, and replay and hindsight read each by name"
)]
pub struct Judgement {
    /// The machine.
    pub machine: String,
    /// Whether it could take the work at all.
    pub qualifies: bool,
    /// Whether it was past a limit of its queue's the work minds.
    pub over: bool,
    /// Whether what it can take hadn't been said lately.
    pub unheard: bool,
    /// Whether its processors were saturated, as it said lately.
    /// Records kept before it was judged read as not.
    #[serde(default)]
    pub saturated: bool,
    /// Whether it was kept lively, so ranked after machines that weren't,
    /// and not where the work tolerated
    /// [`KEPT_LIVELY`](super::KEPT_LIVELY). Records kept before it was
    /// judged read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept_lively: bool,
    /// Whether it carried [`CORDONED`](super::CORDONED) and the work
    /// didn't tolerate it, so it went after machines as good but for
    /// headroom. Records kept before it was judged read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cordoned: bool,
    /// How many of the work's preferences it met, each count of cores
    /// or of memory the work needs being one more, met where the
    /// machine had them free of the runs counted there too
    /// ([`Load::cores`](super::Load::cores)).
    pub preferred: usize,
    /// Which of them it met, in the order placing weighs them,
    /// earliest most: each count the work needs first, as the work
    /// names them, then each preference in the work's order. Left out
    /// where there are none. Records kept before it was kept read as
    /// none, and are judged by the count.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub met: Vec<bool>,
    /// The space it had for more work, as [`headroom`](super::headroom)
    /// weighs it.
    pub headroom: f64,
    /// The chance it was the one chosen: one in as many as the draw was
    /// among, those near the best or, where machines that cost money are
    /// filled tightest first, the tightest and those near it, and none
    /// for the rest.
    pub chance: f64,
    /// Whether the draw fell among it as a machine that costs money
    /// filled tightest first while one less full near the best was
    /// passed for it on purpose: not where the tightest are the very
    /// machines drawn among before. Records kept before it was judged
    /// read as not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filled: bool,
}

impl Judgement {
    /// Whether this machine met the work's preferences as well as
    /// `chosen` did, as placing ranks them: by which each met,
    /// earliest most, and by how many where neither says which.
    #[must_use]
    pub fn met_as_well_as(&self, chosen: &Self) -> bool {
        (&self.met, self.preferred) >= (&chosen.met, chosen.preferred)
    }
}
