//! Where a node's looks may carry to ease its machine: the workers it
//! was told by name and the file it may be held to, read anew at each
//! look.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::link::discovery::{self, Untaken};

/// Where a node's looks may carry to ease its machine: the workers it
/// was told by name, and, where it is held to a file, only the machines
/// the file names, read anew at each look, so a machine lent to work,
/// which sheds onto others lent as it is, is told which as they come
/// and go, and never carries onto the person's own. The file is a
/// machine's name a line, past blank lines and those opening `#`, and
/// is trusted as the links file is ([`discovery::read_within`]). While
/// it can't be read, or names none, the node carries nowhere; one
/// that isn't there names none, as a node's is before any hand or
/// program writes it, and is said so and not as one that can't be
/// read.
pub(super) struct EasesOnto {
    /// The workers it was told by name.
    pub(super) workers: std::collections::BTreeSet<String>,
    /// The file it is held to, if any.
    pub(super) file: Option<PathBuf>,
    /// What the file last said, or why it names no machine
    /// ([`unnamed`]), as the log was last told.
    pub(super) said: Option<Result<std::collections::BTreeSet<String>, String>>,
}

impl EasesOnto {
    /// The workers a look may carry to now, and, where the node is held
    /// to a file, the only machines it may: those the file names now,
    /// each a worker it may carry to as one told by name is. The log is
    /// told what the file says whenever that changes.
    pub(super) async fn looked(
        &mut self,
    ) -> (
        std::collections::BTreeSet<String>,
        Option<std::collections::BTreeSet<String>>,
    ) {
        let Some(file) = self.file.clone() else {
            return (self.workers.clone(), None);
        };
        let reading = file.clone();
        let named = tokio::task::spawn_blocking(move || discovery::read_within(&reading, u64::MAX))
            .await
            .map_or_else(
                |error| Err(format!("can't be read ({error})")),
                |read| read.map_err(|why| unnamed(&why)),
            )
            .map(|said| {
                said.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(str::to_owned)
                    .collect::<std::collections::BTreeSet<String>>()
            });
        if self.said.as_ref() != Some(&named) {
            said!("{}", eases_onto_said(&file, &named));
            self.said = Some(named.clone());
        }
        let only = named.unwrap_or_default();
        (self.workers.union(&only).cloned().collect(), Some(only))
    }
}

/// Why a file that wasn't taken names no machine, in the words the log
/// is told after the file's name: that it isn't there, or `why` it
/// can't be read.
fn unnamed(why: &Untaken) -> String {
    match why {
        Untaken::Unread(error) if error.kind() == ErrorKind::NotFound => {
            "isn't there, and so names no machine to ease onto".to_owned()
        }
        why => format!("can't be read ({why})"),
    }
}

/// What a node held to `file` for where it eases onto says in its log:
/// the machines `named` in it, the only ones it carries onto, or that it
/// carries nowhere, and why ([`unnamed`]).
fn eases_onto_said(
    file: &Path,
    named: &Result<std::collections::BTreeSet<String>, String>,
) -> String {
    let file = file.display();
    match named {
        Ok(named) if named.is_empty() => {
            format!("to ease its machine this node carries nowhere: {file} names no machine")
        }
        Ok(named) => format!(
            "to ease its machine this node carries only onto the machines {file} names: {}",
            named
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Err(why) => format!("to ease its machine this node carries nowhere: {file} {why}"),
    }
}
