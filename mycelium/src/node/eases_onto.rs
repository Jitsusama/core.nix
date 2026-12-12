//! Where a node's looks may carry to ease its machine: the workers it
//! was told by name and the file it may be held to, read anew at each
//! look.

use std::path::{Path, PathBuf};

use crate::link;

/// Where a node's looks may carry to ease its machine: the workers it
/// was told by name, and, where it is held to a file, only the machines
/// the file names, read anew at each look, so a machine lent to work,
/// which sheds onto others lent as it is, is told which as they come
/// and go, and never carries onto the person's own. The file is a
/// machine's name a line, past blank lines and those opening `#`, and
/// is trusted as the links file is ([`link::discovery::read`]). While
/// it can't be read, or names none, the node carries nowhere.
pub(super) struct EasesOnto {
    /// The workers it was told by name.
    pub(super) workers: std::collections::BTreeSet<String>,
    /// The file it is held to, if any.
    pub(super) file: Option<PathBuf>,
    /// What the file last said, or why it couldn't be read, as the log
    /// was last told.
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
        let named = tokio::task::spawn_blocking(move || link::discovery::read(&reading))
            .await
            .unwrap_or_else(|error| Err(error.to_string()))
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

/// What a node held to `file` for where it eases onto says in its log:
/// the machines `named` in it, the only ones it carries onto, or that it
/// carries nowhere, and why.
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
        Err(why) => {
            format!("to ease its machine this node carries nowhere: {file} can't be read ({why})")
        }
    }
}
