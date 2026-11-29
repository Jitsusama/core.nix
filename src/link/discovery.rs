//! Discovery: which machines a node should link with, as they are found.
//! Today that is a list given to the node ([`Listed`]), and a file of
//! more read again as it runs ([`Filed`]); machines found on the network,
//! or made by a provider, plug in behind the same trait.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::mpsc;

use super::dial::{Dial, Program, Way};

/// Tells a node of each machine to link with.
pub trait Discovery: Send + 'static {
    /// How each found machine is dialled.
    type Dial: Dial;

    /// Each machine as it is found; a machine found again is a new dial.
    fn found(self) -> mpsc::UnboundedReceiver<Self::Dial>;
}

/// Machines named up front.
#[derive(Debug, Clone)]
pub struct Listed<D>(pub Vec<D>);

impl<D: Dial> Discovery for Listed<D> {
    type Dial = D;

    fn found(self) -> mpsc::UnboundedReceiver<D> {
        let (sender, found) = mpsc::unbounded_channel();
        for dial in self.0 {
            // The receiver is held right here, so the send can't fail.
            let _ = sender.send(dial);
        }
        found
    }
}

/// How often a file of links is read again.
pub const READ_EVERY: Duration = Duration::from_secs(30);

/// Machines named up front, and more named in a file of `PROGRAM:PLACE`
/// lines, as `--via` takes each, read again every [`READ_EVERY`] while
/// the node runs, so a machine added to it is dialled without the node
/// starting again. A line already dialled, by up front or by an earlier
/// read, is dialled no second time; one taken out of the file stays
/// linked until the node starts again. Blank lines and lines starting
/// with `#` are passed over, a last line with no newline yet is left for
/// the next read, since it may be a write still under way, and a line
/// that isn't `PROGRAM:PLACE` is said on the log once.
#[derive(Debug, Clone)]
pub struct Filed {
    /// The machines named up front.
    pub listed: Vec<Way>,
    /// The file of more, where one is given.
    pub file: Option<PathBuf>,
    /// How often the file is read again: [`READ_EVERY`], but where a test
    /// says.
    pub every: Duration,
}

impl Discovery for Filed {
    type Dial = Way;

    fn found(self) -> mpsc::UnboundedReceiver<Way> {
        let (sender, found) = mpsc::unbounded_channel();
        let mut dialled: HashSet<String> = HashSet::new();
        for way in self.listed {
            dialled.insert(way.describe());
            // The receiver is held right here, so the send can't fail.
            let _ = sender.send(way);
        }
        let Some(file) = self.file else {
            return found;
        };
        tokio::spawn(async move {
            let mut misread: HashSet<String> = HashSet::new();
            let mut each = tokio::time::interval(self.every);
            loop {
                each.tick().await;
                // A file of a few lines, so read in place rather than
                // handed to another thread.
                let said = match std::fs::read_to_string(&file) {
                    Ok(said) => said,
                    Err(error) => {
                        if misread.insert(error.to_string()) {
                            eprintln!(
                                "the links file {} can't be read: {error}",
                                file.display()
                            );
                        }
                        continue;
                    }
                };
                let whole = said.rfind('\n').map_or("", |end| &said[..end]);
                for line in whole.lines().map(str::trim) {
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    let way = match Program::parse(line) {
                        Ok(program) => Way::Program(program),
                        Err(why) => {
                            if misread.insert(line.to_owned()) {
                                eprintln!("the links file {}: {why}", file.display());
                            }
                            continue;
                        }
                    };
                    if !dialled.insert(way.describe()) {
                        continue;
                    }
                    eprintln!("the links file names {}, dialled now", way.describe());
                    if sender.send(way).is_err() {
                        // The node has stopped.
                        return;
                    }
                }
            }
        });
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads `found` until it has `count` dials, described.
    async fn described(found: &mut mpsc::UnboundedReceiver<Way>, count: usize) -> Vec<String> {
        let mut said = Vec::new();
        while said.len() < count {
            let way = found.recv().await.expect("a dial");
            said.push(way.describe());
        }
        said
    }

    #[tokio::test]
    async fn a_machine_added_to_the_file_is_dialled_once_without_a_restart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias");
        std::fs::write(&file, "# links\naquifer-link:tern\n\n").expect("written");
        let listed = vec![Way::Program(
            Program::parse("aquifer-link:kestrel").expect("a via"),
        )];
        let mut found = Filed {
            listed,
            file: Some(file.clone()),
            every: Duration::from_millis(10),
        }
        .found();

        let first = described(&mut found, 2).await;
        // Written aside and moved in whole, so no read finds half of it.
        let aside = dir.path().join("vias.new");
        std::fs::write(
            &aside,
            "aquifer-link:tern\naquifer-link:kestrel\nnot a via\naquifer-link:osprey\naquifer-link:sk",
        )
        .expect("written");
        std::fs::rename(&aside, &file).expect("moved in");
        let then = described(&mut found, 1).await;

        assert_eq!(
            first,
            ["aquifer-link kestrel", "aquifer-link tern"],
            "up front first, then the file's"
        );
        assert_eq!(
            then,
            ["aquifer-link osprey"],
            "only the new whole line, the rest dialled already"
        );
        std::fs::write(&aside, "aquifer-link:skiff\n").expect("written");
        std::fs::rename(&aside, &file).expect("moved in");
        assert_eq!(
            described(&mut found, 1).await,
            ["aquifer-link skiff"],
            "the line once its write is whole, never the half before it"
        );
    }

    #[tokio::test]
    async fn with_no_file_only_the_listed_are_found() {
        let listed = vec![Way::Program(
            Program::parse("aquifer-link:kestrel").expect("a via"),
        )];
        let mut found = Filed {
            listed,
            file: None,
            every: READ_EVERY,
        }
        .found();

        assert_eq!(described(&mut found, 1).await, ["aquifer-link kestrel"]);
        assert!(found.recv().await.is_none(), "and nothing after");
    }
}
