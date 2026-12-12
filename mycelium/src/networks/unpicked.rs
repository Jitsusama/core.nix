//! What is said where a name asked picks no one cell or network: that
//! none goes by it, or which several do. As each refusal does, it ends
//! with the call that works from where its asker stands, or says that
//! none does and who is told (the lead's rule of 11 December 2026).
//!
//! Where none goes by the name, the call is the one that lists every
//! one this command reads, at the node it read. Where several do, it
//! is the same ask again by a word that picks one of them alone, and
//! each word is tried against the judge that refused before it is
//! said, so no refusal names an ask that is refused the same way. A
//! name is a peer's text and the word is typed into a shell, so one a
//! shell would split, act on or read an option from is never said as
//! what to ask by.

use std::io;
use std::path::Path;
use std::time::Duration;

use super::{Cell, Mycelium, Network};
use crate::acts::TELLS;
use crate::link::dial::quoted;
use crate::swarm;

impl Mycelium {
    /// This mycelium as read of the node at `socket`, where its asker
    /// named one that isn't the realm's own; none where the realm's
    /// own was asked, or the worker socket a session is told, since
    /// the same call from the same place takes the same road. What it
    /// refuses then names the call that asks that node again.
    #[must_use]
    pub fn asked_at(mut self, socket: Option<&Path>) -> Self {
        self.asked_at = socket.map(Path::to_path_buf);
        self
    }

    /// The words that ask the node this was read of, after its realm:
    /// the socket where one was named ([`Mycelium::asked_at`]), as a
    /// shell reads it back whole, and nothing where none was. A call
    /// is written whole where it is said, its program and realm
    /// first, so the check of the calls the sources name reads it
    /// (tests/calls.md).
    fn at(&self) -> String {
        (self.asked_at.as_deref())
            .map(|socket| format!(" --socket {}", quoted(&socket.to_string_lossy())))
            .unwrap_or_default()
    }

    /// What [`Mycelium::named_cell`] says where no cell goes by
    /// `asked`, whole, so a caller tells none from several by it. It
    /// ends with the call that lists each cell by its name, every one
    /// and not the first of a long list.
    #[must_use]
    pub fn no_cell_named(&self, asked: &str) -> String {
        let (realm, at) = (&self.realm, self.at());
        format!(
            "no cell is named {asked}; `mycelium --realm {realm}{at} cells --all` lists each \
             cell this command reads, by its name"
        )
    }

    /// What [`Mycelium::named_network`] says where no network goes by
    /// `asked`, ending as [`Mycelium::no_cell_named`] does.
    pub(super) fn no_network_named(&self, asked: &str) -> String {
        let (realm, at) = (&self.realm, self.at());
        format!(
            "no network is named {asked}; `mycelium --realm {realm}{at} networks --all` lists \
             each network this command reads, by its name"
        )
    }

    /// That `asked` could be any of the cells `many`, and the word
    /// that asks for each alone: its name, else the last eight letters
    /// of its session's id, in capitals as its harness says them; a
    /// word a shell reads as more than one name is passed over. A
    /// receptor has no session and is named by its source `@` its
    /// machine, so the `@` is let through: a shell reads it plain.
    pub(super) fn several_cells(&self, asked: &str, many: &[&Cell]) -> String {
        let each = |cell: &&Cell| {
            let own = (cell.id.as_deref())
                .map(|id| swarm::unmarked(&crate::record::own_address(id)).to_ascii_uppercase());
            let name = swarm::unmarked(&cell.name);
            let alone = |word: &String| {
                swarm::shell_word(word, &['@'])
                    && matches!(self.cells_going_by(word).as_slice(), [one] if std::ptr::eq(*one, *cell))
            };
            let word = [Some(name.clone()), own].into_iter().flatten().find(alone);
            (name, word)
        };
        several(asked, &many.iter().map(each).collect::<Vec<_>>())
    }

    /// That `asked` could be any of the networks `many`, and the word
    /// that asks for each alone: its name, where a shell reads it as
    /// one, a group's `/`, a tree's `@` and a share's `:` among it.
    pub(super) fn several_networks(&self, asked: &str, many: &[&Network]) -> String {
        let each = |network: &&Network| {
            let name = swarm::unmarked(&network.name);
            let alone = swarm::shell_word(&name, &['/', '@', ':'])
                && matches!(
                    self.networks_going_by(&name).as_slice(),
                    [one] if std::ptr::eq(*one, *network)
                );
            (name.clone(), alone.then_some(name))
        };
        several(asked, &many.iter().map(each).collect::<Vec<_>>())
    }

    /// That `asked` could be `cell` or another whose name is its own
    /// but for its case, where one is: a session says its own
    /// address, and one saying another's in another case would else
    /// take from it whatever its name is asked for. Each word that
    /// finds one of them finds this, so no word picks one alone, and
    /// it says so and who is told. None where no other cell is named
    /// so.
    #[must_use]
    pub fn case_twins(&self, asked: &str, cell: &Cell) -> Option<String> {
        let mut alike: Vec<(String, Option<String>)> = (self.cells.iter())
            .filter(|each| each.name.eq_ignore_ascii_case(&cell.name))
            .map(|each| (swarm::unmarked(&each.name), None))
            .collect();
        alike.sort_unstable();
        (alike.len() > 1).then(|| several(asked, &alike))
    }
}

/// That `asked` could be any of `many`, each by its name, held to one
/// line, since a cell's name is a peer's text; then the words that
/// each ask for one of them alone, and which of them no word does.
/// Where no word asks for any, no call works, and it says who is told.
pub(super) fn several(asked: &str, many: &[(String, Option<String>)]) -> String {
    let said = |words: Vec<&str>| swarm::either(&words);
    let names = said(many.iter().map(|(name, _)| name.as_str()).collect());
    let alone: Vec<&str> = many
        .iter()
        .filter_map(|(_, word)| word.as_deref())
        .collect();
    let by_none: Vec<&str> = many
        .iter()
        .filter(|(_, word)| word.is_none())
        .map(|(name, _)| name.as_str())
        .collect();
    if alone.is_empty() {
        return format!(
            "{asked} could be {names}, and no word picks one of them alone. It isn't the \
             person's to mend: {TELLS}"
        );
    }
    let again = format!(
        "{asked} could be {names}; ask again by {}, whole",
        said(alone)
    );
    if by_none.is_empty() {
        return again;
    }
    format!("{again}; no word picks {} alone", said(by_none))
}

/// The mycelium read of the node at `socket` for `realm`, as
/// [`super::read`] reads it, told where it was asked
/// ([`Mycelium::asked_at`]): at `socket` where that isn't the one the
/// realm's node is found at, as one named with `--socket` is, so what
/// it refuses names the call that asks the same node again.
///
/// # Errors
///
/// As [`super::read`].
pub fn read_asked(socket: &Path, realm: &str, within: Duration) -> io::Result<Mycelium> {
    let named = (socket != crate::place::reach(realm)).then_some(socket);
    Ok(super::read(socket, realm, within)?.asked_at(named))
}
