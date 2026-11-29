//! Discovery: which machines a node should link with, as they are found.
//! Today that is a list given to the node ([`Listed`]), and a file of
//! more read again as it runs ([`Filed`]); machines found on the network,
//! or made by a provider, plug in behind the same trait.

use std::collections::HashSet;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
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
/// with `#` are passed over, a last line with no newline is taken only
/// once a second read finds it unchanged, since it may be a write still
/// under way, and a line that isn't `PROGRAM:PLACE` is said on the log
/// once. Since each line names a program the node runs, a file owned by
/// any user but the node's own or root, or that its group or anyone may
/// write, is refused, saying so on the log, as SSH refuses a key file
/// others may write. Root may own it, as a file a Nix build put in the
/// store, linked from where the node reads it, is owned.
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
        let every = self.every;
        tokio::spawn(async move {
            let mut misread: HashSet<String> = HashSet::new();
            let mut unreadable: Option<String> = None;
            let mut lines = Lines::default();
            let mut each = tokio::time::interval(every);
            loop {
                tokio::select! {
                    _ = each.tick() => {}
                    () = sender.closed() => return,
                }
                // Read on a thread of its own, so a file on a stalled
                // disk holds up no link.
                let reading = file.clone();
                let said = tokio::task::spawn_blocking(move || read(&reading))
                    .await
                    .unwrap_or_else(|error| Err(error.to_string()));
                let said = match said {
                    Ok(said) => said,
                    Err(error) => {
                        if unreadable.as_ref() != Some(&error) {
                            eprintln!("the links file {} can't be read: {error}", file.display());
                            unreadable = Some(error);
                        }
                        continue;
                    }
                };
                if unreadable.take().is_some() {
                    eprintln!("the links file {} can be read again", file.display());
                }
                for line in lines.read(&said) {
                    let way = match Program::parse(&line) {
                        Ok(program) => Way::Program(program),
                        Err(why) => {
                            if misread.insert(line) {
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

/// What the links file at `file` says, refused where a user other than
/// this one or root owns it, or its group or anyone may write it.
fn read(file: &Path) -> Result<String, String> {
    let about = std::fs::metadata(file).map_err(|error| error.to_string())?;
    if ![0, rustix::process::getuid().as_raw()].contains(&about.uid()) {
        return Err("another user owns it".to_owned());
    }
    if about.mode() & 0o022 != 0 {
        return Err("its group or anyone may write it".to_owned());
    }
    std::fs::read_to_string(file).map_err(|error| error.to_string())
}

/// The lines a links file says, read after read: each whole line, and a
/// last line with no newline once a second read finds it unchanged.
#[derive(Debug, Default)]
struct Lines {
    /// The last line with no newline the read before found.
    unended: Option<String>,
}

impl Lines {
    /// The lines `said` names to dial, trimmed, past blanks and comments.
    fn read(&mut self, said: &str) -> Vec<String> {
        let (whole, unended) = said.rsplit_once('\n').unwrap_or(("", said));
        let unended = Some(unended.trim()).filter(|line| !line.is_empty());
        let settled = unended.filter(|line| self.unended.as_deref() == Some(*line));
        self.unended = unended.map(str::to_owned);
        whole
            .lines()
            .map(str::trim)
            .chain(settled)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads `found` until it has `count` dials, described, failing past
    /// ten seconds rather than waiting on a dial that never comes.
    async fn described(found: &mut mpsc::UnboundedReceiver<Way>, count: usize) -> Vec<String> {
        let mut said = Vec::new();
        while said.len() < count {
            let way = tokio::time::timeout(Duration::from_secs(10), found.recv())
                .await
                .expect("a dial within ten seconds")
                .expect("a dial");
            said.push(way.describe());
        }
        said
    }

    #[test]
    fn a_last_line_with_no_newline_is_taken_once_it_reads_the_same_twice() {
        let mut lines = Lines::default();

        let first = lines.read("# links\naquifer-link:tern\n\naquifer-link:sk");
        let grown = lines.read("aquifer-link:tern\naquifer-link:skiff");
        let settled = lines.read("aquifer-link:tern\naquifer-link:skiff");

        assert_eq!(first, ["aquifer-link:tern"]);
        assert_eq!(grown, ["aquifer-link:tern"], "a line still growing waits");
        assert_eq!(settled, ["aquifer-link:tern", "aquifer-link:skiff"]);
    }

    #[test]
    fn a_links_file_others_may_write_is_refused() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias");
        std::fs::write(&file, "aquifer-link:tern\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o664)).expect("set");

        let refused = read(&file);
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");

        assert_eq!(refused, Err("its group or anyone may write it".to_owned()));
        assert_eq!(read(&file), Ok("aquifer-link:tern\n".to_owned()));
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
            "aquifer-link:tern\naquifer-link:kestrel\nnot a via\naquifer-link:osprey\n",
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
            "only the new line, the rest dialled already"
        );
        std::fs::write(&aside, "aquifer-link:osprey\naquifer-link:skiff").expect("written");
        std::fs::rename(&aside, &file).expect("moved in");
        assert_eq!(
            described(&mut found, 1).await,
            ["aquifer-link skiff"],
            "a last line with no newline, once it reads the same twice"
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
