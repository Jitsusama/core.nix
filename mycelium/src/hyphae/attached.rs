//! What the command says where a quest's attachments are refused as a
//! name no hypha holds. A node from before attachments were read
//! refuses their list, and every file of it, in the words a node
//! refuses a name that is no document of a quest. Their list is never
//! refused so by a node that reads them, so that refusal of it tells
//! a node from before; of one file it may as well tell that the quest
//! holds none so named, and the command says both and ends on the
//! call that tells which.

use std::io;

/// The name a quest's list of attachments is asked by.
const LIST: &str = "attachments";

/// What the name of a file of that list opens with.
const BELOW: &str = "attachments/";

/// What a node that holds a hypha says of a name that is no document
/// of it, and what a worker machine's node says of one no record
/// could hold, before it asks any machine. Each is here twice: as a
/// node says it, and as one said it while it called a hypha a quest,
/// which is how the node from before that this reads for says it.
const UNNAMED: [&str; 4] = [
    "the hypha's record names no such document",
    "no hypha's record names a document so",
    "the quest's hypha names no such document",
    "no quest's hypha names a document so",
];

/// The refusal `error` of an ask for `name` of the quest `quest`, said
/// in this command's words where `name` asks for the quest's
/// attachments and the refusal is that no hypha names such a document.
pub(super) fn unnamed(quest: &str, name: Option<&str>, error: io::Error) -> io::Error {
    let why = error.to_string();
    if !UNNAMED.iter().any(|said| why.contains(said)) {
        return error;
    }
    match name {
        Some(LIST) => io::Error::other(format!(
            "{quest}'s attachments are not listed: a node asked for them answered that no \
             hypha's record names such a document, as a node from before a hypha's \
             attachments were listed answers: `mycelium hyphae show {quest} --open` reads \
             what the hypha leaves open"
        )),
        Some(file) if file.starts_with(BELOW) => io::Error::other(format!(
            "{file} of {quest} is not printed: either {quest} holds no attachment so named \
             or a node asked is from before an attachment was read by name, and the answer \
             is the same for both: `mycelium hyphae show {quest} attachments` lists the \
             attachments it holds, or says that a node is from before"
        )),
        _ => error,
    }
}
