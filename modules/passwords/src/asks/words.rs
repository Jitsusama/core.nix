//! What a secret ask refused unseen is told, each a sentence of its own
//! here so the words are read and changed in one place.
//!
//! Each refusal ends on what the asker can do: the call that works from
//! where it stands, or, where none of its own does, that none does and
//! who hears of it (KP0L6A's rule for every refusal, after Joel,
//! 2026-12-11: "we need this entire system to be way less fragile").

/// Why an ask for a reference the managers' file doesn't list is
/// refused. Nothing the asker runs lists a reference, and whether one
/// is listed is the person's to decide, said so the words are no leave
/// to have one added.
pub(super) const NOT_LISTED: &str = "not listed: passwords releases only the references its \
     settings name, and no ask adds one; listing one is the person's decision, so tell \
     your orchestrator, as a finding, which one you need";

/// Why an ask for a listed reference no manager reads is refused: the
/// settings list it and name no manager for its kind, which is theirs
/// to mend and not a reference to ask for.
pub(super) const NO_READER: &str = "listed, but no password manager in passwords' settings \
     reads references of its kind, and no ask changes that; tell your orchestrator, as a \
     finding";

/// Why an ask to run a program through a path root didn't choose is
/// refused, saying the two ways one is named that root did.
pub(super) const NOT_ROOTS: &str = "not a root-owned program; name one a profile holds by \
     its bare name, or ask for direnv exec . <cmd> to use the project's own tools";

/// Why an ask naming what no profile holds is refused, saying how to ask
/// for a project's own tools: through its dev shell, which direnv, a
/// profile's program, opens.
pub(super) const NOT_IN_A_PROFILE: &str =
    "not in a profile; ask for direnv exec . <cmd> to use the project's own tools";

/// Why an ask is refused while there's no fence list. The harness
/// publishes it, at no ask of a session's.
pub(super) const UNFENCED: &str = "no fence list to hide by, and no ask writes one; tell your \
     orchestrator, as a finding";

/// Why an ask is refused while the fence's list is there but unread, as
/// one from a harness newer than this daemon, told apart from none.
pub(super) const UNREAD: &str = "a fence list this daemon can't read: its journal says why, \
     and no ask mends it; tell your orchestrator, as a finding";

/// Why an ask is refused while a row the machine hides of its own is no
/// path under home (`own::rows`). The settings are the machine's, so no
/// ask mends one.
pub(super) const MISHIDDEN: &str = "a row this machine hides of its own is no path under home: \
     this daemon's journal names it, and no ask mends it; tell your orchestrator, as a finding";
