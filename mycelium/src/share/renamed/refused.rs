//! The words that refuse a rename asked on this machine, each in one
//! line that opens on the machine's name, says why nothing is
//! renamed and ends on what works.

use super::{shown, twin};

/// The most letters a refusal says of a word that is no hypha's id,
/// of a session's name, and of where a configuration names an id.
const MOST_SAID: usize = 36;

/// Why a rename is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Why<'a> {
    /// What was asked is no id under the older word.
    Unshaped,
    /// A machine made this one, `by` name.
    Made {
        /// The machine that made this one.
        by: &'a str,
    },
    /// Nothing is kept here under the id.
    Unkept,
    /// Something is kept here under the id it would be given too.
    Both,
    /// The hypha has ended here.
    Ended,
    /// Its record here waits for another machine's copy.
    Waits {
        /// The machine whose copy it waits for, where that is kept.
        on: Option<&'a str>,
    },
    /// A machine that shares it reads no id under the newer word.
    Older {
        /// That machine.
        sharer: &'a str,
    },
    /// No hello of a machine that shares it, read on a link here,
    /// says its end reads a rename.
    Unread {
        /// That machine.
        sharer: &'a str,
    },
    /// A session lives on it.
    Lived {
        /// The session, as the mesh names it.
        session: &'a str,
        /// The machine it lives on.
        on: &'a str,
        /// How many more live on the hypha.
        more: usize,
    },
    /// This account's configuration names it by the older id alone.
    Named {
        /// Where the configuration names it.
        place: &'a str,
    },
    /// The node gave no answer.
    Unanswered,
}

/// The first [`MOST_SAID`] letters of `word`.
fn cut(word: &str) -> String {
    word.chars().take(MOST_SAID).collect()
}

/// The line that refuses, on `machine`, to rename the hypha `was`,
/// as `why` says.
pub(super) fn refused(machine: &str, was: &str, why: Why<'_>) -> String {
    let quest = twin(was).unwrap_or_default();
    match why {
        Why::Unshaped => {
            let said = cut(&shown(was));
            format!(
                "{machine} renames only a hypha's id under QEST, which {said} isn't: \
                 `mycelium hyphae list` names each hypha here by its id."
            )
        }
        Why::Made { by } => format!(
            "{machine} renames no hypha: one is renamed on a machine no machine made, and \
             {by} made this one. Ask a session there to run `mycelium rename {was}`."
        ),
        Why::Unkept => format!(
            "{machine} keeps no record of {was}, so nothing here is renamed: `mycelium \
             hyphae list` names each hypha here by its id."
        ),
        Why::Both => format!(
            "{machine} holds {quest} beside {was} already, and two hyphae are never merged: \
             ask the sessions `mycelium hyphae show {was} --open` names which is the hypha."
        ),
        Why::Ended => format!(
            "{machine} leaves {was} as it is: it has ended here, and the harness gives an \
             ended hypha its HYPH id on each machine apart, which the share never does. No \
             call is owed."
        ),
        Why::Waits { on } => {
            let whose = on.map_or_else(|| "another machine's".to_owned(), |on| format!("{on}'s"));
            format!(
                "{machine} can't rename {was} yet: its record here still waits for {whose} \
                 copy. Say `mycelium rename {was}` again once that copy has come."
            )
        }
        Why::Older { sharer } => format!(
            "{machine} leaves {was} as it is: {sharer} shares it, and its node is from \
             before the rename. Run `mycelium update {sharer}`, then say it again."
        ),
        Why::Unread { sharer } => format!(
            "{machine} leaves {was} as it is: {sharer} shares it, and no hello of its here \
             reads a rename. Run `mycelium update {sharer}`, then say it again."
        ),
        Why::Lived { session, on, more } => {
            let session = cut(&shown(session));
            let lives = match more {
                0 => format!("{session} lives on it on {on}, and a rename takes its folder"),
                more => format!(
                    "{session} lives on it on {on} with {more} more, and a rename takes \
                     their folders"
                ),
            };
            format!("{machine} leaves {was} as it is: {lives}. Say it again once none does.")
        }
        Why::Named { place } => {
            let place = cut(&shown(place));
            format!(
                "{machine} leaves {was} as it is: its configuration names that id and not \
                 {quest}. Name both there and switch it, then say it again. It is named in \
                 {place}"
            )
        }
        Why::Unanswered => format!(
            "{machine}'s node doesn't answer, so who shares {was} and who lives on it can't \
             be read, and nothing is renamed: say `mycelium rename {was}` again once it does."
        ),
    }
}
