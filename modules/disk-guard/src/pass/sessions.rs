//! What a pass leaves only for a session that lives, and the lines
//! that say so: the sign by which the time a session keeps a build
//! is set.

use super::{End, Goal, Report, while_band};
use crate::band::Band;
use crate::plan::{Candidate, Class};

/// What a pass left only because a session that lives keeps it: the
/// builds, with their bytes, and the store roots, whose bytes are the
/// store's and no link tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionKept {
    pub builds: usize,
    pub bytes: u64,
    pub roots: usize,
}

/// What among `candidates` a pass that reaches for space in `band`
/// leaves only for a session that lives (`plan::kept_for_a_session`).
#[must_use]
pub fn session_kept(candidates: &[Candidate], band: Band) -> SessionKept {
    let mut kept = SessionKept::default();
    let left = |candidate: &&Candidate| crate::plan::kept_for_a_session(candidate, band);
    for candidate in candidates.iter().filter(left) {
        if matches!(candidate.class, Class::StoreRoot { .. }) {
            kept.roots += 1;
        } else {
            kept.builds += 1;
            kept.bytes = kept.bytes.saturating_add(candidate.size);
        }
    }
    kept
}

/// The line that says what a pass in `band` left only for a session
/// that lives, at `when`: the sign by which the time a session keeps
/// a build is set. A disk no fuller for it after such a pass wants
/// the time shorter; a build gone and made again inside it, longer.
#[must_use]
pub fn session_kept_line(kept: &SessionKept, band: Band, when: &str) -> String {
    let counted = |count: usize, one: &str| match count {
        1 => format!("1 {one}"),
        count => format!("{count} {one}s"),
    };
    format!(
        "disk-guard: at {when} a pass {} left {} of {} and {} only because a session \
         that lives works in their trees; each goes once unused as long as its source's \
         session_keeps says",
        while_band(band),
        counted(kept.builds, "build"),
        crate::units::shown(kept.bytes),
        counted(kept.roots, "store root"),
    )
}

/// The line that says a pass in `band`, at `when`, left nothing only
/// for a session where the pass last said of had: between the two
/// lines is how long builds were held back, which with the band
/// since is what says whether the time wants shortening.
#[must_use]
pub fn session_kept_none_line(band: Band, when: &str) -> String {
    format!(
        "disk-guard: at {when} a pass {} no longer left a build or a store root only \
         because a session that lives works in its tree",
        while_band(band),
    )
}

/// What the pass that `report` tells of, made towards `goal`, has to
/// say of what it left among `candidates` only for a session, and
/// none where it has nothing to say. Only a pass over a survey of
/// every source, a `whole` one, judged every build: a collect's, a
/// producers' and a clear's judge their own offers alone, and say
/// nothing of the rest. A reach that ran out short of its room left
/// what a session keeps for that alone. A healthy disk's upkeep takes
/// by clocks no session moves, so however it ended it left nothing
/// for one, and a reach that got its room wanted no more. A reach
/// that stopped, stalled, waited or ran out of time judged part, and
/// says nothing.
#[must_use]
pub fn left_for_sessions(
    candidates: &[Candidate],
    report: &Report,
    (goal, whole): (Goal, bool),
) -> Option<SessionKept> {
    match (goal, &report.end) {
        _ if !whole => None,
        (Goal::Reach, End::Exhausted) => Some(session_kept(candidates, report.band)),
        (Goal::Upkeep, _) | (Goal::Reach, End::Reached) => Some(SessionKept::default()),
        _ => None,
    }
}
