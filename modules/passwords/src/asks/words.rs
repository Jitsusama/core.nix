//! What a secret ask refused unseen is told, each a sentence of its own
//! here so the words are read and changed in one place.
//!
//! A refusal over one of the machine's own rows names the row, so its
//! words are made here by a function and not held as one string.
//!
//! Each refusal ends on what the asker can do: the call that works from
//! where it stands, or, where none of its own does, that none does and
//! who hears of it (KP0L6A's rule for every refusal, after Joel,
//! 2026-12-11: "we need this entire system to be way less fragile").

use std::path::Path;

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

/// The setting a machine's own rows come from, which a refusal and a
/// journal line name so whoever mends one has a word to search for.
pub(super) const SETTING: &str = "jitsusama.passwords.alsoHidden";

/// How a refusal over one of the machine's own rows opens: the row as it
/// is written and the setting it came from. The settings lie in the
/// store, where any asker reads them, so naming a row tells it nothing.
fn of_row(row: &str) -> String {
    format!("this machine's own hidden row {row:?} ({SETTING})")
}

/// Why an ask is refused while a row the machine hides of its own is no
/// path under home (`own::rows`): the first such row, and how many more.
/// The settings are the machine's, so no ask mends one.
pub(super) fn mishidden(rows: &[&String]) -> String {
    let first = rows.first().map_or("", |row| row.as_str());
    let more = match rows.len() {
        0 | 1 => String::new(),
        all => format!(", the first of {all} such rows"),
    };
    format!(
        "{} is no path under home{more}, and no ask mends it; tell your orchestrator, as a \
         finding",
        of_row(first)
    )
}

/// Why an ask is refused while a row lies under a cache every released
/// command writes: a command could rename a folder above it, and the
/// next would read it under its new name with the row hiding nothing.
pub(super) fn movable(row: &str, under: &Path) -> String {
    format!(
        "{} lies under {}, which a released command writes, so one could move it from under \
         its name and it can't be kept hidden there; no ask mends it, so tell your \
         orchestrator, as a finding",
        of_row(row),
        under.display()
    )
}

/// Why an ask is refused while a row lies under what this ask's command
/// alone would write, its tree or its repository's history: one from a
/// tree that writes elsewhere is not refused for it.
pub(super) fn in_its_tree(row: &str, under: &Path) -> String {
    format!(
        "{} lies under {}, which this ask's command would write, so it could move it from \
         under its name; ask from a tree whose command wouldn't write there",
        of_row(row),
        under.display()
    )
}

/// Why an ask is refused while a folder row holds the tree it is made
/// from: the row's emptying would lie over the tree, and the command
/// would be started in a folder that is no longer there.
pub(super) fn holds_its_tree(row: &str) -> String {
    format!(
        "{} holds the tree this ask is made from, which its command would find emptied; ask \
         from a tree outside it",
        of_row(row)
    )
}

/// Why an ask is refused while a row's place can't be read to its end,
/// for any reason but that nothing is there: nothing then says what the
/// row would hide.
pub(super) fn unread(row: &str, why: &str) -> String {
    format!(
        "{} can't be read to its end ({why}), so nothing says what it would hide, and no ask \
         mends it; tell your orchestrator, as a finding",
        of_row(row)
    )
}
