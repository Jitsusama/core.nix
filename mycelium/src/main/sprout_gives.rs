//! What `mycelium sprout --give` asks, and what the command says of
//! a node from before a sprout asked it. The option says that the
//! machine its session starts on be given the hypha `--quest` names;
//! whether it may be is the asked node's to judge, and this is the
//! option alone and the refusal of a node that reads no such key.

use std::io;

use mycelium::wire::{Answer, NO_SUCH_ASK};

/// Whether a sprout asks that the hypha it names be given.
#[derive(clap::Args)]
pub(super) struct Given {
    /// Gives the machine its session starts on the hypha --quest names.
    ///
    /// Gives the machine its session starts on the hypha --quest
    /// names, to write, before anything starts there: a ramus of the
    /// hypha its asker works, and no other. Where it can't be given,
    /// nothing is started. A node older than the option starts
    /// nothing for it, and this command says so.
    #[arg(long, requires = "quest")]
    pub(super) give: bool,
}

/// What `mycelium sprout --give` says where the node it asked, at
/// either socket, is from before a sprout asked that its quest be
/// given: nothing began, and the same ask without the word would
/// start a session where its quest isn't held.
const BEFORE: &str = "the node here is older than --give, so nothing was started: `mycelium \
                      sprout -- WORDS`, with no --quest and no --give, starts a lane that \
                      makes a hypha of its own";

impl Given {
    /// What refuses a sprout that asked it, where the node's own
    /// socket answered `answer`: that node is from before the word,
    /// which it says as a request it can't read, naming the key.
    pub(super) fn before(&self, answer: &Answer) -> Option<io::Error> {
        let unread = "not a request: unknown field `give`";
        let before = matches!(answer, Answer::Err(why) if why.starts_with(unread));
        (self.give && before).then(|| io::Error::other(BEFORE))
    }
}

/// What refuses a sprout a worker socket was asked as `ask`, where
/// `answer` says its node is from before the word `ask` said: an
/// ask it can't read, naming the key.
pub(super) fn below_before(
    ask: &serde_json::Value,
    answer: &serde_json::Value,
) -> Option<io::Error> {
    let unread = format!("{NO_SUCH_ASK}: unknown field `give`");
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    let before = refused.is_some_and(|why| why.starts_with(&unread));
    (ask["Sprout"].get("give").is_some() && before).then(|| io::Error::other(BEFORE))
}
