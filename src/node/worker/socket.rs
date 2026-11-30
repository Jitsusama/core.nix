//! The worker socket's binding: where it goes, who may change its folder,
//! and how its clients are taken, kept apart from what they say on it.

use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::Path;

use tokio::net::{UnixListener, UnixStream};

use super::super::{Socket, in_use, no_socket, staged, sweep_staged, take_over};
use super::Worker;

/// The worker socket, bound, with the account it answers.
pub(in crate::node) struct Listening {
    socket: Socket,
    uid: u32,
}

/// Binds `worker`'s socket: in a folder only the node's account or the
/// system's may change, which is made if it isn't there, open for any
/// account to connect to, since the account is judged by the kernel's
/// word as each connects. A socket a live node still serves, or a path
/// that isn't a socket, is refused, as the node's own are.
pub(in crate::node) fn bind(worker: &Worker) -> io::Result<Listening> {
    let path = &worker.socket;
    let Some(folder) = path.parent() else {
        return Err(no_socket(format!(
            "{} has no folder, so the worker socket can't go there",
            path.display()
        )));
    };
    unchangeable_folder(folder)?;
    sweep_staged(folder);
    take_over(path)?;
    let staged = staged(path);
    let _ = fs::remove_file(&staged);
    let listener = UnixListener::bind(&staged)?;
    let placed = fs::set_permissions(&staged, fs::Permissions::from_mode(0o666))
        .and_then(|()| fs::hard_link(&staged, path).map_err(|error| in_use(error, path)));
    let _ = fs::remove_file(&staged);
    placed.map(|()| Listening {
        socket: Socket {
            listener,
            path: path.clone(),
            also: None,
        },
        uid: worker.uid,
    })
}

/// Makes `folder` if it isn't there, refusing one an account other than
/// the node's or the system's owns, or any other account may change, where
/// a socket could be put in the worker socket's place.
fn unchangeable_folder(folder: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(folder)?;
    let made = fs::metadata(folder)?;
    let owner = made.uid();
    if (owner != rustix::process::geteuid().as_raw() && owner != 0) || made.mode() & 0o022 != 0 {
        return Err(no_socket(format!(
            "{} may be changed by others, so the worker socket can't go there",
            folder.display()
        )));
    }
    Ok(())
}

/// The next client of the worker socket, with the account it answers;
/// never, for a node with none.
pub(in crate::node) async fn accept(
    listening: Option<&Listening>,
) -> io::Result<(UnixStream, u32)> {
    match listening {
        Some(listening) => Ok((listening.socket.accept().await?, listening.uid)),
        None => std::future::pending().await,
    }
}
