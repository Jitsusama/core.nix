//! What a released command may write of the history of the repository
//! its tree is in, as bubblewrap's arguments: the parts git writes as it
//! commits, and never what runs code in Joel's later git runs.

use std::ffi::OsString;
use std::path::Path;

use secret_asks::tree::{Checkout, checkout};

use super::{bound, is_file, is_folder};

/// The parts of a git folder git writes as it commits, fetches and
/// rebases, bound back writable in a read-only one, as the fence's
/// `GIT_WRITTEN` are: never its settings or hooks, which run code.
const GIT_WRITTEN: [&str; 5] = ["objects", "refs", "logs", "lfs", "rr-cache"];

/// The files in a worktree's own git folder that say where its
/// repository and its tree are, kept read-only in a folder otherwise
/// written, since one pointed elsewhere would bring another's settings
/// to every later git run in the tree.
const WORKTREE_POINTERS: [&str; 2] = ["commondir", "gitdir"];

/// bubblewrap's arguments for what the command may write of the history
/// of the repository its tree is in: never `.git` itself, nor its
/// settings or hooks, which run code in Joel's later git runs. A tree
/// in a repository's own checkout writes its objects and refs alone,
/// since its index sits beside its settings, where a written folder
/// could gain a `commondir` leading git elsewhere. One in a worktree
/// writes those and the worktree's own folder too, so it can commit.
pub(super) fn history(tree: &Path) -> Vec<OsString> {
    let mut args = Vec::new();
    let (common, own) = match checkout(tree) {
        Checkout::None => return args,
        // Held where it's a file, so it can't be pointed elsewhere; a link
        // can't be mounted on, and one repointed is set aside after.
        Checkout::Unvouched { dot_git } => {
            if is_file(&dot_git) {
                bound(&mut args, "--ro-bind", &dot_git);
            }
            return args;
        }
        Checkout::Own { dot_git } => {
            bound(&mut args, "--ro-bind", &dot_git);
            (dot_git, None)
        }
        Checkout::Worktree {
            dot_git,
            common,
            own,
        } => {
            bound(&mut args, "--ro-bind", &dot_git);
            (common, Some(own))
        }
    };
    for written in GIT_WRITTEN {
        let written = common.join(written);
        if is_folder(&written) {
            bound(&mut args, "--bind", &written);
        }
    }
    if let Some(own) = own {
        bound(&mut args, "--bind", &own);
        for pointer in WORKTREE_POINTERS {
            bound(&mut args, "--ro-bind", &own.join(pointer));
        }
        // Read only where the repository's settings ask, but held
        // either way, since those may change after.
        let settings = own.join("config.worktree");
        if is_file(&settings) {
            bound(&mut args, "--ro-bind", &settings);
        } else {
            args.extend(["--ro-bind".into(), "/dev/null".into(), settings.into()]);
        }
    }
    args
}
