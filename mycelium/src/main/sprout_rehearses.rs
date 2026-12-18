//! What `mycelium sprout --rehearsal` asks, and what the command says
//! of a node from before a sprout said it. The option says that the
//! session a sprout starts is a rehearsal: a run of the true road that
//! is no real work, whose asks its person's machine hides. Which
//! session is one is the node's to keep and to say, and this is the
//! option alone and the refusal of a node that reads no such key.
//!
//! A start read without the word begins a session whose asks reach
//! the person, which is what a rehearsal is started not to do. So a
//! node that refuses the key is asked nothing in its stead, at either
//! socket, and neither is one from before a sprout was a node's own
//! to judge, which would be asked a start it reads without the word.

use std::io;

use mycelium::wire::{Answer, NO_SUCH_ASK};

/// The key a sprout says the word under, at either socket.
const KEY: &str = "rehearsal";

/// Whether a sprout says its session is a rehearsal.
#[derive(clap::Args)]
pub(crate) struct Rehearses {
    /// Says its session is a rehearsal.
    ///
    /// Its session is a rehearsal: a run of the true road that is no
    /// real work. What it asks of the person is kept and answered as
    /// any ask is, and no list, bell or count of theirs shows it. The
    /// node that keeps its session keeps the word and says it of the
    /// session. A lane sprouted from a rehearsal is kept so without
    /// this. A node older than the option starts nothing for it, and
    /// this command says so.
    #[arg(long, hide_short_help = true)]
    pub(crate) rehearsal: bool,
}

/// What `mycelium sprout --rehearsal` says where the node it asked is
/// from before a sprout said its session is a rehearsal, at either
/// socket: that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// word starts a session whose asks reach the person. No call mends
/// it, so it says what would and whose that is to bring about, and
/// who is told ends it ([`before`]).
const BEFORE: &str = "the node here is older than --rehearsal, so nothing was started: it \
                      would start the lane as a session whose asks reach the person. What \
                      mends it is a build of mycelium here that keeps the word, this \
                      command's build or a later, which is for whoever keeps this machine to \
                      bring about. No call starts a rehearsal on this machine until then: ";

/// What refuses a sprout that said its session is a rehearsal, once
/// a node from before the word has refused it ([`BEFORE`], then who
/// is told).
fn before() -> io::Error {
    io::Error::other(format!("{BEFORE}{}", mycelium::acts::TELLS))
}

impl Rehearses {
    /// What refuses a sprout that said the word, where the node's own
    /// socket answered `answer`: that node is from before the word,
    /// which it says as a request it can't read, naming the key, or,
    /// where it is from before a sprout was a node's own to judge,
    /// naming the sprout itself, so that node is asked no start
    /// either. No other refusal is this, nor this one of a sprout
    /// that said no such word.
    pub(super) fn before(&self, answer: &Answer) -> Option<io::Error> {
        let unread = format!("not a request: unknown field `{KEY}`");
        let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
        let refused =
            matches!(answer, Answer::Err(why) if why.starts_with(&unread) || no_sprouts(why));
        (self.rehearsal && refused).then(before)
    }

    /// Says the word in `more`, what a sprout names to a worker
    /// socket beside its words, only where its asker said it: a node
    /// from before the word refuses an ask that holds the key, so
    /// one that leaves it out starts there as it did.
    pub(super) fn named_in(&self, more: &mut serde_json::Map<String, serde_json::Value>) {
        if self.rehearsal {
            more.insert(KEY.to_owned(), true.into());
        }
    }
}

/// What refuses a sprout a worker socket was asked as `ask`, where
/// `answer` says its node is from before the word `ask` said: an
/// ask it can't read, naming the key, so nothing of it began.
pub(super) fn below_before(
    ask: &serde_json::Value,
    answer: &serde_json::Value,
) -> Option<io::Error> {
    let unread = format!("{NO_SUCH_ASK}: unknown field `{KEY}`");
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    let older = refused.is_some_and(|why| why.starts_with(&unread));
    (ask["Sprout"].get(KEY).is_some() && older).then(before)
}
