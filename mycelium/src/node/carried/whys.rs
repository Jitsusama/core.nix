//! Why a session whose carry failed isn't started again: the whys the
//! node says behind the colon of what it tells, which `back.rs` and
//! `failed.rs` both say.

/// Why a session whose carry failed before any start isn't started
/// here once its done file is no longer one nothing has started from.
pub(super) const STARTED_FROM: &str = "its done file has been started from, or is gone, so it may run \
                            where that start went, and nothing is started here";

/// Why a session isn't started here again where the word left for it
/// is gone by the end of its wait: a carry takes the word of each
/// done file it holds, once it holds it, and starts that file where
/// it goes or fails saying so.
pub(super) const WORD_GONE: &str = "the word that its carry failed is gone from its handover, which a carry \
                         takes once it holds its done file, so it may be started where that \
                         carry goes, and nothing is started here";

/// Why nothing is said or started here of a session whose done file
/// another carry holds ([`crate::carry::through::held`]): that carry gathered it
/// and starts its session where it goes, or fails saying so.
pub(super) const HELD_ELSEWHERE: &str = "another carry holds its done file";

/// Why a session whose carry's start never left this machine isn't
/// started again here ([`crate::node::Shared::opens_on`]).
pub(super) const HARNESS_UNSAID: &str = "the harness it last ran under here never said it opens a log on \
                              the word of a start that never left this machine, so starting \
                              it would only be refused; the word stays in its handover for a \
                              harness that knows it";

/// What follows of a done file held elsewhere, or started from.
pub(super) const UNSTARTED_HERE: &str =
    "so it may start it where it goes, and nothing is started here";
