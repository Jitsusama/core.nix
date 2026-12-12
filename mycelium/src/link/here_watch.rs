//! The watch of the file that says whether the person is at this
//! machine, which has each link the node keeps say its machine anew
//! the moment the file changes.
//!
//! A node told the file (`mycelium node --here-mark`) reads it each
//! time it says its machine, and until 10 December 2026 a link said
//! its machine only as it began and at each keep, a minute apart: a
//! room learnt that the person had left or come back up to a minute
//! late, half a minute on the average (the owner's seat's d3c00ecc,
//! the night the flag went on at home). Nothing polls for it now:
//! the node watches the file's folder, and a change that names the
//! file wakes every link the node keeps in its own process
//! ([`Asks::machine_moved`]), each of which says its machine once,
//! as it does when the machine's health moves. The keep stays
//! beneath as the floor, for a machine whose watch can't be made.
//!
//! The file is read here once a wake, for every link: each is
//! woken with the word it holds, and one that said that word last
//! measures nothing. Until the change after 10 December 2026 each
//! link measured the whole machine to learn the word, so a file
//! written again each second with the word it held cost a measure
//! a link a second and said nothing (our council on the watch,
//! 000010).
//!
//! A file that flaps wakes the links no oftener than once in
//! [`WAKES_APART`], and the last word it holds is always said: a
//! change heard inside that second waits for its end and is said
//! then. A wake says one frame a link and dials nothing: a link at
//! rest has no end to wake, and hears the word as it is dialled
//! again.
//!
//! The end of a link another machine dialled runs apart from the
//! node and isn't woken: it says the word at its next keep. The
//! machine a person works at dials the rooms it made, so the word a
//! room's seat reads comes over a link that is woken.

use std::path::PathBuf;
use std::time::Duration;

use notify::RecursiveMode;
use tokio::sync::mpsc;

use super::starts::Asks;
use crate::facts::HereMark;

/// How far apart two wakes of the node's links are at the least,
/// however often the file changes.
pub const WAKES_APART: Duration = Duration::from_secs(1);

/// Watches `file`'s folder for as long as it is polled, waking the
/// links `asks` knows each time a change names the file, no oftener
/// than once in [`WAKES_APART`]. Where the folder can't be watched
/// it says so once and ends, and the word is said at each keep as
/// before.
pub async fn keep(file: PathBuf, asks: Asks) {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        said!(
            "{} names no file in a folder, so it isn't watched: whether the person is \
             here is said at each keep of a link, a minute apart",
            file.display()
        );
        return;
    };
    let (folder, name) = (folder.to_owned(), name.to_owned());
    // One change waiting is all there is to keep: the file is read
    // as the links are woken, for what it holds then.
    let (wakes, mut changes) = mpsc::channel::<()>(1);
    let hears = move |event: notify::Result<notify::Event>| {
        // A change that can't be read may be the file's.
        let ours = event.map_or(true, |event| {
            event
                .paths
                .iter()
                .any(|path| path.file_name() == Some(&name))
        });
        if ours {
            // One waits already, or the watch is ending.
            let _ = wakes.try_send(());
        }
    };
    let watched = crate::watching::watcher(hears)
        .ok()
        .filter(|_| folder.is_dir());
    let watched = watched.and_then(|mut watcher| {
        let new = [(folder.clone(), RecursiveMode::NonRecursive)];
        crate::watching::watch_all(&mut watcher, &[], &new)
            .first()
            .is_some_and(|watched| *watched)
            .then_some(watcher)
    });
    // Kept until this ends: dropped, it hears nothing more.
    let Some(_watcher) = watched else {
        said!(
            "{} can't be watched, so a change of {} isn't said at once: whether the \
             person is here is said at each keep of a link, a minute apart",
            folder.display(),
            file.display()
        );
        return;
    };
    while changes.recv().await.is_some() {
        // Read away from the node's own work: a file met empty as
        // it is written is read once more, a moment later. And read
        // only once the change is taken: one that comes after the
        // read waits as another, so no word is left unsaid.
        let read = file.clone();
        let here = tokio::task::spawn_blocking(move || HereMark::read(&read)).await;
        asks.machine_moved(here.ok().flatten().map(|mark| mark.mark));
        tokio::time::sleep(WAKES_APART).await;
    }
}
