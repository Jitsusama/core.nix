//! The repositories a machine declares: each a name, and the words
//! that lay one of its commits in a folder. A run at a commit
//! ([`crate::run::at_commit`]) names a repository by that name alone,
//! so where a commit is fetched from, and by what, is the machine's
//! own word and never its asker's.
//!
//! The words are read from the declaration only root writes
//! ([`crate::declared::text_sealed`]), as a machine's acts are
//! ([`crate::acts`]), and believed as the rest of that file is: their
//! first is a program by its whole path, and the node looks at no
//! program they name. It runs them exactly, as its own account,
//! through no shell, handing them the commit's id and then the folder
//! to lay it in, which isn't there yet. The node runs no git of its
//! own: a machine's configuration writes the program that does.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::acts::TELLS;
use crate::declared::Kept;
use crate::run::at_commit::named;

/// The most characters of the names a machine declares that a
/// refusal says, whole names only; how many more there are follows.
pub const SAID_MOST: usize = 240;

/// A repository as a machine declares it: a row of these keys and no
/// other, since a key read past may be one of them misspelt.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    /// The words that lay a commit of it, the first a program by its
    /// whole path: run with the commit's id and the folder after them.
    pub lays: Vec<String>,
    /// What it is, in a line, for whoever lists the repositories.
    #[serde(default)]
    pub says: Option<String>,
    /// Whether others than the person push to it, so what a commit
    /// of it holds is a stranger's code and a run at one a stranger's
    /// run ([`crate::run::stranger`]). Read as a machine kept is: any
    /// shape but `false` and nothing says so, since read as the
    /// person's own it is a stranger's commit run with their grants.
    #[serde(default)]
    pub others_push: Kept,
}

/// The one key of a machine's declaration this reads, beside all a
/// [`crate::declared::Declared`] holds, which it leaves unread.
#[derive(Deserialize)]
struct Said {
    #[serde(default, deserialize_with = "rows")]
    repositories: BTreeMap<String, Option<Repository>>,
}

/// The repositories a declaration says, each row read apart from
/// the others ([`crate::heard::word`]), so one in no shape costs
/// only itself: none where the key holds no rows by name, and no
/// row whose name is none a repository goes by.
fn rows<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<BTreeMap<String, Option<Repository>>, D::Error> {
    let said = crate::heard::word(said)?;
    let said = said.as_object().cloned().unwrap_or_default();
    let named = said.into_iter().filter(|(name, _)| named(name));
    Ok(named.map(|(name, row)| (name, read(row))).collect())
}

/// `row` as a repository, where it is one: in shape, its words
/// opening with a program by its whole path.
fn read(row: serde_json::Value) -> Option<Repository> {
    let repository = serde_json::from_value::<Repository>(row).ok()?;
    let program = repository.lays.first()?;
    Path::new(program).is_absolute().then_some(repository)
}

/// The repository `name` as the configuration at `file` declares it
/// for `machine`: its `repositories`, each `{"lays": [words], "says":
/// "a line", "others_push": true}`, each of the last two left out
/// where it says none. They are taken
/// only from a file no account but `declarers` can change. A row
/// whose name is none a repository goes by is left out, never the
/// others; a file that says no `repositories`, or isn't JSON,
/// declares none.
///
/// # Errors
///
/// In the words that refuse a run at a commit of it, `machine`
/// first: when the file isn't sealed so, can't be read or has given
/// the node no answer yet; when it declares no repository of that
/// name, naming those it does; and when the row of that name is in no
/// shape the node reads.
pub fn asked(
    file: &Path,
    name: &str,
    declarers: &[u32],
    machine: &str,
) -> Result<Repository, String> {
    let text = crate::declared::text_sealed(file, declarers)
        .map_err(|why| untaken(file, &why, machine))?;
    let mut rows = serde_json::from_slice::<Said>(&text)
        .map_or_else(|_| BTreeMap::new(), |said| said.repositories);
    match rows.remove(name) {
        Some(Some(repository)) => Ok(repository),
        Some(None) => Err(unread(machine, name)),
        None => Err(undeclared(machine, name, rows.keys())),
    }
}

/// What refuses a run at a commit on `machine` whose declaration at
/// `file` isn't taken, for `why`: what would mend it, whose that is
/// and who is told.
fn untaken(file: &Path, why: &str, machine: &str) -> String {
    format!(
        "{machine} lays no commit while what {} declares can't name a repository: {why}. \
         That file, and the disk it lies on answering {machine}'s node, are for whoever \
         keeps {machine} to mend. No ask runs at a commit there until then: {TELLS}",
        file.display()
    )
}

/// What refuses a run at a commit of `name` on `machine`, whose row
/// of that name is none the node reads.
fn unread(machine: &str, name: &str) -> String {
    format!(
        "{machine} declares a repository named {name} that its node doesn't read, so no \
         commit of it is laid: its row holds \"lays\", the words that lay one, the first a \
         program by its whole path, \"says\" and \"others_push\", and no other. What mends it is \
         {machine}'s configuration declaring it so, which is for whoever keeps {machine} \
         to bring about. No ask runs at a commit of it there until then: {TELLS}"
    )
}

/// What refuses a run at a commit of `name` on `machine`, which
/// declares `all` and none of that name: those it declares, as they
/// sort, whole names to [`SAID_MOST`] characters and then how many
/// more, and the ask that works for one of them; where it declares
/// none no ask works, so it says what would mend that, whose it is
/// and who is told.
fn undeclared<'a>(
    machine: &str,
    name: &str,
    all: impl ExactSizeIterator<Item = &'a String>,
) -> String {
    let count = all.len();
    if count == 0 {
        return format!(
            "{machine} declares no repositories, so none named {name}, and nothing was laid \
             and nothing ran. What mends it is {machine}'s configuration declaring one, \
             which is for whoever keeps {machine} to bring about. No ask runs at a commit \
             there until then: {TELLS}"
        );
    }
    let mut said = String::new();
    let mut named = 0;
    for one in all {
        let longer = said.len() + one.len() + if named == 0 { 0 } else { 2 };
        if longer > SAID_MOST {
            break;
        }
        if named > 0 {
            said.push_str(", ");
        }
        said.push_str(one);
        named += 1;
    }
    // A name is far shorter than what is said, so one at least is.
    let more = match count - named {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!(
        "{machine} declares no repository named {name}; it declares: {said}{more}; ask at \
         a commit of one of those by its name, as `mycelium run --need machine={machine} \
         --commit NAME@ID -- COMMAND`"
    )
}
