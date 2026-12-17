//! A repository named as a tree's record spells one,
//! `<host>:<owner>/<repo>`: the parts such a word names, and the one
//! way a start carries it to the machine that cuts a tree of it.
//!
//! The person's sprout takes the word at the node's own socket, and a
//! session's takes it at a worker socket. A session's word goes on to
//! a program its machine declares, run as the sessions' account, so
//! what is carried is held to one spelling a node makes itself: no
//! asker's letters reach that program but as plain parts in small
//! letters behind a host.

use std::path::Path;

use super::{is_host, is_plain};
use crate::flow::{Code, Refusal};

/// The most bytes of a repository as a start carries one
/// ([`carried`]): enough for any host with the longest owner and name
/// a forge of today takes. A longer word is no repository to a node.
pub const MOST_CARRIED: usize = 160;

/// A repository's host, owner and name.
pub(super) type Parts<'a> = (&'a str, &'a str, &'a str);

/// The host, owner and name `said` spells as a tree's record does,
/// `<host>:<owner>/<repo>`: none where it is no such spelling.
///
/// The part before the colon is a host where it holds a dot, held to
/// the letters an origin's host is, and the one word `github` is
/// `github.com`, as the harness spells its repositories' keys.
///
/// # Errors
///
/// When that part is any other word, naming it, since no forge is
/// guessed.
pub(super) fn parts(said: &str) -> Option<Result<Parts<'_>, Refusal>> {
    let (before, path) = said.split_once(':')?;
    let (owner, name) = path.split_once('/')?;
    if before.is_empty() || before.contains('/') || !is_plain(owner) || !is_plain(name) {
        return None;
    }
    let host = match before {
        "github" => "github.com",
        host if host.contains('.') && is_host(host) => host,
        word => {
            return Some(Err(Refusal::new(
                Code::NoSuchPlace,
                format!(
                    "{word} in {said} is no host and no forge this node knows: name the \
                     repository by its host, as `<host>:<owner>/<repo>`, or its folder"
                ),
            )));
        }
    };
    Some(Ok((host, owner, name)))
}

/// The repository `said` spells ([`parts`]) as a start carries one to
/// the machine that cuts a tree of it: `<host>:<owner>/<repo>`, its
/// host whole and every letter small, so two askers' spellings of one
/// repository are one word. None where it spells none, where it is
/// past [`MOST_CARRIED`] bytes, or where its host opens with anything
/// but a letter or a digit, which a program handed the word could
/// read as an option.
///
/// # Errors
///
/// Those of [`parts`].
pub fn carried(said: &str) -> Option<Result<String, Refusal>> {
    let spelled = match parts(said)? {
        Ok((host, owner, name)) => format!("{host}:{owner}/{name}").to_ascii_lowercase(),
        Err(refused) => return Some(Err(refused)),
    };
    let opens_plainly = spelled.starts_with(|first: char| first.is_ascii_alphanumeric());
    (opens_plainly && spelled.len() <= MOST_CARRIED).then_some(Ok(spelled))
}

/// Whether `word` is a repository as a start carries one, letter for
/// letter what [`carried`] makes: all a machine cuts a repository's
/// tree for, whatever node asked it.
#[must_use]
pub fn is_carried(word: &Path) -> bool {
    let said = word.to_str();
    said.is_some_and(|said| matches!(carried(said), Some(Ok(made)) if made == said))
}
