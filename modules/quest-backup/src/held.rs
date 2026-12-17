//! How many runs in a row a bundle too heavy for one push has waited for
//! Joel to be away, kept in a file beside the backup's own history.
//!
//! Runs are counted rather than hours since the bundle was sealed, since
//! the laptop sleeps: by its age a bundle held on a Friday evening is days
//! late on Monday morning, and would go up as he sits down, though no run
//! in between ever looked for him. A run that holds it has looked and
//! found him there.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::error::{Doing, Result};
use crate::repository::Repository;

/// How many runs in a row have held a heavy bundle, of the most that may
/// before it goes up whoever is at the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    pub runs: u32,
    pub most: u32,
}

/// The file, in the repository's own folder: the step held and how many
/// runs have held it.
const HELD: &str = "held-for-away";

fn file(repository: &Repository) -> PathBuf {
    repository.git_dir().join(HELD)
}

/// How many runs have held the step so far: none when the count is of
/// another step, or can't be read, so a count lost costs only a wait.
pub fn runs(repository: &Repository, step: &str) -> u32 {
    // A count gone or unreadable is no run counted, so the bundle waits
    // its whole count again rather than going up early.
    fs::read_to_string(file(repository))
        .ok()
        .and_then(|kept| {
            let (held, runs) = kept.trim().split_once(' ')?;
            (held == step).then(|| runs.parse().ok())?
        })
        .unwrap_or(0)
}

/// Count one more run that held the step.
pub fn another(repository: &Repository, step: &str) -> Result<()> {
    let runs = runs(repository, step).saturating_add(1);
    let file = file(repository);
    fs::write(&file, format!("{step} {runs}\n")).doing(|| format!("writing {}", file.display()))
}

/// Forget the count, once a run finds him away or the step it counts has
/// landed.
pub fn forget(repository: &Repository) -> Result<()> {
    let file = file(repository);
    match fs::remove_file(&file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(error).doing(|| format!("removing {}", file.display()))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Tools;
    use crate::scratch::Scratch;

    fn repository(folder: &Scratch) -> Repository {
        Repository::new(folder.path(), &Tools::default())
    }

    #[test]
    fn test_counts_each_run_that_held_a_step() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);

        another(&repository, "abc").unwrap();
        another(&repository, "abc").unwrap();

        assert_eq!(runs(&repository, "abc"), 2);
    }

    #[test]
    fn test_a_count_of_another_step_counts_for_nothing() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        another(&repository, "abc").unwrap();

        assert_eq!(runs(&repository, "def"), 0);
        another(&repository, "def").unwrap();
        assert_eq!(runs(&repository, "def"), 1);
    }

    #[test]
    fn test_a_count_that_cannot_be_read_counts_for_nothing() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        fs::write(folder.join(HELD), "abc many\n").unwrap();

        assert_eq!(runs(&repository, "abc"), 0);
    }

    #[test]
    fn test_forgets_the_count_and_minds_none_being_there() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        another(&repository, "abc").unwrap();

        forget(&repository).unwrap();
        forget(&repository).unwrap();

        assert_eq!(runs(&repository, "abc"), 0);
    }
}
