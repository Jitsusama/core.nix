//! A worker's outbox: the files a worker leaves in a quest it was given,
//! in `handover/outbox/`, which the machine that gave it the quest takes
//! back, each as a new file, where the node's list names the worker.
//! Nothing else a worker writes is taken: a worker may run on a machine
//! others administer, so what it sends lands beside the quest's record,
//! never in it, and over nothing but the copy it sent before, renamed
//! over that and never through a link. Taking one is
//! taking a gate's file ([`super::take`]), and refusing one says why in
//! the same words ([`super::Refused`]).

use std::fs;
use std::io;
use std::path::Path;

use super::{GateFile, Refused};

/// The file in the node's state folder naming, one a line, the workers
/// whose outbox it takes, read again at every ask, so a worker taken off
/// it, or the file emptied or taken away, is refused from the next ask.
pub const FROM: &str = "outbox-from";

/// The most one outbox file may hold: a page, its notes or a picture.
pub const LARGEST: u64 = 4 << 20;

/// The most files a quest's outbox holds here, so a worker can't fill
/// the disk with small ones.
pub const MOST: usize = 64;

/// The longest name an outbox file may have.
const LONGEST: usize = 100;

/// The outbox's files, as a quest's ledger keys them.
pub(super) const KEYED: &str = "scratch/handover/outbox/";

/// The outbox file `name` names, the rest of its key past
/// `scratch/handover/outbox/`, if a worker may send it: a name of its
/// own, of letters, digits, dots, dashes and underscores, beginning with
/// a letter or a digit, so it is hidden from no listing, never a folder
/// and never a writing's hidden name.
///
/// # Errors
///
/// When `name` is any other.
pub fn sent(name: &str) -> Result<GateFile, Refused> {
    if !plain(name) {
        return Err(Refused::Name);
    }
    Ok(GateFile {
        folders: KEYED["scratch/".len()..]
            .split_terminator('/')
            .map(str::to_owned)
            .collect(),
        name: name.to_owned(),
        act: None,
        largest: LARGEST,
        outbox: true,
    })
}

/// The folder of a quest's scratch the files of `worker`'s outbox land
/// in here.
///
/// # Errors
///
/// When `worker` is no plain name.
pub fn landing(worker: &str) -> Result<String, Refused> {
    if !plain(worker) {
        return Err(Refused::Name);
    }
    // A `.from-` folder is never shared on (`may_name`), so what a worker
    // sends goes no further than the machine that gave it the quest.
    Ok(format!("outbox.from-{worker}"))
}

/// Whether `name` is plain: at most [`LONGEST`] letters, digits, dots,
/// dashes and underscores, beginning with a letter or a digit, so it is
/// hidden from no listing, never a folder and never a writing's hidden
/// name.
fn plain(name: &str) -> bool {
    name.len() <= LONGEST
        && name
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

/// Whether the node whose state folder is `state` takes `worker`'s
/// outbox, as its list ([`FROM`]) says now; `None` where it keeps no
/// list, so a node that takes none says nothing of each it refuses.
///
/// # Errors
///
/// When the list is there but can't be read.
pub fn lists(state: &Path, worker: &str) -> Result<Option<bool>, String> {
    let names = match fs::read_to_string(state.join(FROM)) {
        Ok(names) => names,
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(why) => return Err(format!("{FROM} won't read: {why}")),
    };
    let mut workers = names.lines().map(str::trim).filter(|name| !name.is_empty());
    let Some(first) = workers.next() else {
        return Ok(None);
    };
    Ok(Some(first == worker || workers.any(|name| name == worker)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outbox_file_is_named_plainly_or_refused() {
        let longest = "x".repeat(LONGEST);
        for name in ["page.html", "0.md", "a_b-c.d", longest.as_str()] {
            assert_eq!(
                sent(name).map(|file| file.name),
                Ok(name.to_owned()),
                "{name} is sent"
            );
        }
        let longer = "x".repeat(LONGEST + 1);
        for name in [
            "",
            ".hidden",
            "..",
            "-dash.md",
            "_under.md",
            "a/b.md",
            "a b.md",
            "\u{fc}.md",
            "a\nb",
            longer.as_str(),
        ] {
            assert_eq!(sent(name), Err(Refused::Name), "{name:?} is refused");
        }
    }

    #[test]
    fn a_worker_s_outbox_lands_in_a_folder_of_its_own_that_never_crosses() {
        assert_eq!(landing("tern").as_deref(), Ok("outbox.from-tern"));
        assert!(
            !crate::share::tree::may_name("outbox.from-tern"),
            "so it is never shared on"
        );
        for worker in ["", "a/b", ".hidden", ".."] {
            assert_eq!(landing(worker), Err(Refused::Name), "{worker:?}");
        }
    }

    #[test]
    fn the_list_names_its_workers_or_none_or_says_it_cant_be_read() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        assert_eq!(lists(dir.path(), "tern"), Ok(None), "with no list");
        for empty in ["", "\n  \n"] {
            fs::write(dir.path().join(FROM), empty).expect("written");
            assert_eq!(lists(dir.path(), "tern"), Ok(None), "emptied: {empty:?}");
        }
        fs::write(dir.path().join(FROM), "wren\n tern \n").expect("written");
        assert_eq!(lists(dir.path(), "tern"), Ok(Some(true)));
        assert_eq!(lists(dir.path(), "skiff"), Ok(Some(false)));
        fs::write(dir.path().join(FROM), b"tern\n\xff\n").expect("written");
        assert!(lists(dir.path(), "tern").is_err(), "one not text is unread");
        fs::remove_file(dir.path().join(FROM)).expect("taken away");
        fs::create_dir(dir.path().join(FROM)).expect("a folder in its place");
        assert!(
            lists(dir.path(), "tern").is_err(),
            "as is one that won't read"
        );
    }
}
