//! What `mycelium attach` takes: which session it joins, and where.

use mycelium::{hold, rejoin};

/// Which session `attach` joins, and where.
#[derive(clap::Args)]
pub(super) struct Attaching {
    /// A held session's id, as `holds` lists it; or a cell's name, its
    /// address or words of its title, as `cells` finds it. None joins
    /// the cell that has needed you longest.
    #[arg(conflicts_with = "host")]
    pub(super) id: Vec<String>,
    /// The pi host holding the conversation, by its key, such as
    /// `work-attended`.
    #[arg(long, requires = "session")]
    pub(super) host: Option<String>,
    /// The conversation's pi session id within that host.
    #[arg(long, requires = "host")]
    pub(super) session: Option<String>,
    /// The machine it runs on, when it isn't this one.
    #[arg(long)]
    pub(super) on: Option<String>,
    /// With `--on`, the words that join it from here, after `--`.
    #[arg(last = true, requires = "on")]
    pub(super) words: Vec<String>,
    /// With `--on`, the first wait to join again, in milliseconds.
    #[arg(long, hide = true, requires = "on")]
    pub(super) first_wait: Option<u64>,
    /// A machine this node's link reaches, to open the cell named through
    /// while no link of this node's reaches the machine that holds it.
    #[arg(long, conflicts_with_all = ["on", "host"])]
    pub(super) through: Option<String>,
    /// With `--on` and a hold's id, joins it by the words this
    /// machine's node says join it over its own link, as a machine
    /// that reaches this one by its provider's program asks it to
    /// for `attach --through`. It is that machine's word and no
    /// person's, so the help lists it nowhere.
    #[arg(
        long,
        hide = true,
        requires = "on",
        conflicts_with_all = ["words", "host", "first_wait"]
    )]
    pub(super) through_here: bool,
    /// With `--on` and a hold's id, first asks this machine's node
    /// to have the window joined back by the machine that dialled
    /// their link, and joins as it does without this word where the
    /// node has it joined back by none. A row's word for a session
    /// on such a machine, so the help lists it nowhere.
    #[arg(
        long,
        hide = true,
        requires = "on",
        conflicts_with_all = ["host", "through_here"]
    )]
    pub(super) joined_back: bool,
    /// Joins the hold named for a terminal on another machine: this
    /// command's input goes to its holder and what the holder shows
    /// comes out. A node's word, never the person's.
    #[arg(
        long,
        hide = true,
        requires = "id",
        conflicts_with_all = ["on", "host", "through"]
    )]
    pub(super) piped: bool,
    /// Joins back the window that waits here by this token: this
    /// command's input goes to the window and what the window says
    /// comes out. A node's word, never the person's.
    #[arg(
        long,
        hide = true,
        value_name = "TOKEN",
        conflicts_with_all = ["id", "on", "host", "through", "piped"]
    )]
    pub(super) back: Option<String>,
}

/// The hold a window asks to be joined back to: the one `target`
/// names, where its row said the word (`asked`,
/// [`Attaching::joined_back`]), as a node says it of a session on a
/// machine that dialled this one's link. Any other join asks its
/// node nothing more than it did, a session within a pi host among
/// them.
pub(super) fn asked_back(asked: bool, target: &rejoin::Target) -> Option<String> {
    // The word isn't weighed yet.
    let _ = asked;
    match target {
        rejoin::Target::Held(id) if hold::is_an_id(id) => Some(id.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    /// `mycelium attach` as a command line of its own.
    #[derive(Parser)]
    struct Attach {
        #[command(flatten)]
        asked: Attaching,
    }

    /// Whether `words`, said after `attach`, say the word that asks
    /// to be joined back, or none where they are refused.
    fn says_the_word(words: &[&str]) -> Option<bool> {
        let said = ["attach"].iter().chain(words);
        Attach::try_parse_from(said)
            .ok()
            .map(|attach| attach.asked.joined_back)
    }

    // Every join by words asked its node to be joined back first:
    // a hold's own program that follows a carry and each join begun
    // again, as much as a person's window. Only a row for a session
    // on a machine that dialled this one's link has that to ask, so
    // the ask is made behind the row's word and by no other join.
    #[test]
    fn a_join_asks_to_be_joined_back_only_where_its_row_said_the_word() {
        let held = rejoin::Target::Held("5e55".to_owned());
        assert_eq!(
            asked_back(false, &held),
            None,
            "a join without the word asks its node nothing more"
        );
        assert_eq!(
            asked_back(true, &held).as_deref(),
            Some("5e55"),
            "the word asks for the hold"
        );
        let hosted = rejoin::Target::Hosted {
            host: "work-attended".to_owned(),
            conversation: "0a1b".to_owned(),
        };
        assert_eq!(asked_back(true, &hosted), None, "a pi host's is no hold");
        let unshaped = rejoin::Target::Held("5e55; reboot".to_owned());
        assert_eq!(asked_back(true, &unshaped), None, "nor is a word no id");
    }

    // The word is a row's, of a hold on another machine: it is taken
    // with `--on` alone, and a join that says none of it is as it was.
    #[test]
    fn the_word_that_asks_to_be_joined_back_is_taken_with_a_machine_alone() {
        assert_eq!(says_the_word(&["--on", "skiff", "5e55"]), Some(false));
        let with_it = ["--on", "skiff", "5e55", "--joined-back"];
        assert_eq!(says_the_word(&with_it), Some(true));
        assert_eq!(says_the_word(&["5e55", "--joined-back"]), None);
        let through = ["--on", "skiff", "5e55", "--through-here", "--joined-back"];
        assert_eq!(says_the_word(&through), None);
    }
}
