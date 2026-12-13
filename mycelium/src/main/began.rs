//! What `mycelium sprout` says of where the session it started began:
//! that it began in a folder other than the one asked, and the line
//! before its last.

use std::path::PathBuf;

use mycelium::wire::Started;

use super::opens;

/// What `mycelium sprout` says where `started` began in none of the
/// `folders` judged here, and nothing where it began in one. A sprout
/// asked for no repository names a folder by an id made here, and the
/// node that judged it by one of its own making
/// ([`mycelium::sprout::own_folder`]): begun in any such folder, it
/// began as asked. Begun elsewhere, it is on a machine that makes no
/// such folder, as a worker machine, whose launcher begins each session
/// with no tree in its sessions' home and passes over the guard: said as
/// that, since the folder asked is none that machine lacked.
pub(super) fn began_elsewhere(folders: &[PathBuf], started: &Started) -> Option<String> {
    use mycelium::sprout::{is_sprout_id, own_folder, own_id};
    let began = &started.folder;
    if folders.iter().any(|judged| began.ends_with(judged)) {
        return None;
    }
    if !folders.iter().any(|judged| own_id(judged).is_some()) {
        return Some(format!(
            "{} began it in {}, not the folder asked; if that is its home, its guard ends it",
            started.machine,
            began.display()
        ));
    }
    let id = began.file_name().and_then(|name| name.to_str());
    if id.is_some_and(|id| is_sprout_id(id) && began.ends_with(own_folder(id))) {
        return None;
    }
    Some(format!(
        "{} makes no folder for work with no repository, so it began in {}, as its sessions \
         with no tree do",
        started.machine,
        began.display()
    ))
}

/// What `mycelium sprout` says of where `started` began, the line
/// before its last: the machine and the folder, and after them the
/// words that join the hold only where the last line has none that
/// open the session ([`opens`]), since it then sends the person to
/// them. On a worker machine they are that machine's program and its
/// whole command, hundreds of letters nobody types, and until 11 December
/// 2026 they stood above the one line the person acts on.
pub(super) fn started_said(started: &Started) -> String {
    let began = format!(
        "started on {} in {}",
        started.machine,
        started.folder.display()
    );
    if opens(started.address.as_deref()) {
        began
    } else {
        format!("{began}; join it with: {}", started.attach.join(" "))
    }
}
