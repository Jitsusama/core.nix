//! What `mycelium sprout --stays` says, and what the command says of
//! a node from before a sprout said it. The option says why the
//! session the sprout starts stays on the machine it starts on;
//! whether it may start there is the asked node's to judge, and this
//! is the option alone, how it goes to either socket, and the
//! refusal of a node that reads no such key.

use std::io;

use mycelium::wire::{Answer, NO_SUCH_ASK, WhyItStays};

/// Why a sprout says its session stays on the machine it starts on.
#[derive(clap::Args)]
pub(crate) struct Stays {
    /// Why its session stays on the machine it starts on.
    ///
    /// One sentence, of 1 to 240 characters with a letter among
    /// them, saying why its session must not leave the machine it
    /// starts on, as work that only that machine serves. Its
    /// session is handed it in its seed, and what keeps the session
    /// there by it is its harness's. The node starts it only on a
    /// machine a person works at, the one `--on` names or its
    /// asker's own, and anywhere else starts nothing. A node from
    /// before the word starts nothing for it either, and this
    /// command says so, since a session started without the word
    /// leaves as any other does. Any other shape is refused and
    /// nothing asked.
    #[arg(long = "stays", value_name = "WHY", hide_short_help = true)]
    pub(crate) why: Option<WhyItStays>,
}

/// What `mycelium sprout --stays` says where the node it asked, at
/// either socket, is from before a sprout said why its session
/// stays: that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// word starts a session that leaves its machine as any other does,
/// which is what the word was said to prevent. It says the two
/// things its asker can do, and ends on the one it can do now.
const BEFORE: &str = "this machine's node is from before --stays, so nothing was started, \
                      since without the word its session would be carried as any other. Ask \
                      again with --stays once that node is newer, or without it for such a \
                      session";

impl Stays {
    /// Lays the why among what a worker socket is asked beside a
    /// sprout's words, `more`, under the key both sockets read it
    /// by, and only where it is said: a node from before the key
    /// refuses an ask that holds it.
    pub(super) fn named(&self, more: &mut serde_json::Map<String, serde_json::Value>) {
        if let Some(why) = &self.why {
            more.insert(WhyItStays::KEY.to_owned(), why.as_str().into());
        }
    }

    /// What refuses a sprout that said it, where the node's own
    /// socket answered `answer`: that node is from before the word,
    /// which it says as a request it can't read, naming the key, or,
    /// where it is from before a sprout was a node's own to judge,
    /// naming the sprout itself, so that node is asked no start
    /// either.
    pub(super) fn before(&self, answer: &Answer) -> Option<io::Error> {
        let unread = "not a request: unknown field `stays`";
        let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
        let before =
            matches!(answer, Answer::Err(why) if why.starts_with(unread) || no_sprouts(why));
        (self.why.is_some() && before).then(|| io::Error::other(BEFORE))
    }
}

/// What refuses a sprout a worker socket was asked as `ask`, where
/// `answer` says its node is from before the word `ask` said: an
/// ask it can't read, naming the key.
pub(super) fn below_before(
    ask: &serde_json::Value,
    answer: &serde_json::Value,
) -> Option<io::Error> {
    let unread = format!("{NO_SUCH_ASK}: unknown field `{}`", WhyItStays::KEY);
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    let before = refused.is_some_and(|why| why.starts_with(&unread));
    (ask["Sprout"].get(WhyItStays::KEY).is_some() && before).then(|| io::Error::other(BEFORE))
}
