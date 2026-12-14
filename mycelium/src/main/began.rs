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
/// that, since the folder asked is none that machine lacked. Nothing
/// either where the node says a launcher began it, or a tree was cut
/// for it: the folder it answers is then not where the session began,
/// which that node can't read, so no folder is judged.
pub(super) fn began_elsewhere(folders: &[PathBuf], started: &Started) -> Option<String> {
    use mycelium::sprout::{is_sprout_id, own_folder, own_id};
    if started.launched || started.tree.is_some() {
        return None;
    }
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

/// What `mycelium sprout` says of where `started` began, asked on
/// the machine `here`, the line before its last: the machine, and the
/// tree cut for it, by its name and its zone, where the node says one;
/// else, where the node says a launcher began it, the folder that
/// launcher was asked to begin it in, said as that; else the folder it
/// began in. A tree said of a start on another machine than `here` is
/// said as asked for and not as cut: that machine's node answered its
/// start before its cut ran, and the node asked here passes that
/// answer on, with no mark of the hold there to read whether the cut
/// made one. Then, where the node says its book names no starter of
/// the start ([`Started::no_starter`]), that it has none, who ends it
/// and the words the person ends it by: no cell's later ask ends such
/// a hold, and its asker is told nothing of that anywhere else. After
/// them come the words that join the hold only where
/// the last line has none that open the session ([`opens`]), since it
/// then sends the person to them. On a worker machine they are that
/// machine's program and its whole command, hundreds of letters nobody
/// types, which would stand above the one line the person acts on.
pub(super) fn started_said(started: &Started, here: &str) -> String {
    let on = &started.machine;
    let folder = started.folder.display();
    let began = match &started.tree {
        Some(tree) if on == here => format!(
            "started on {on} in a tree {} cut for {}",
            tree.name,
            tree.zone.display()
        ),
        Some(tree) => format!(
            "started on {on}, which was asked to cut it a tree {} for {}",
            tree.name,
            tree.zone.display()
        ),
        None if started.launched => {
            format!("started on {on}; its launcher was asked to begin it in {folder}")
        }
        None => format!("started on {on} in {folder}"),
    };
    let began = if started.no_starter {
        format!(
            "{began}; no session is proved to have asked for it, so it has no starter: its own \
             session, its orchestrator or the person ends it, the person with `mycelium holds {} \
             end`",
            started.held
        )
    } else {
        began
    };
    if opens(started.address.as_deref()) {
        began
    } else {
        format!("{began}; join it with: {}", started.attach.join(" "))
    }
}
