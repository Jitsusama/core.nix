//! The node's own link to the mycelium it runs, and what it named before.
//!
//! The node's unit starts `links/mycelium/bin/mycelium` where that link
//! resolves into the store, and the image's own mycelium otherwise. A
//! take points the link at a new build: a sibling link is written, then
//! moved over it, so the unit never reads a link half made.
//!
//! Before it is pointed, what it named is recorded beside it, in links
//! and an empty file that a unit's own script reads as well as a node
//! does, so either can count a start and point back:
//!
//! - `mycelium.was` names the build the link named, the build on trial
//!   being the one the link names while it is there. Where there was no
//!   link it names the build the node ran, and `none` where that is no
//!   build of the store.
//! - `mycelium.started` is there once a start on the build on trial has
//!   been counted, so a second is told from the first.
//! - `mycelium.linked` is there where the node stood linked with
//!   another machine as it took the build on trial, which then proves
//!   itself only once a link stands again.
//! - `mycelium.onward` is a link to the build on trial where its take
//!   asked for it to go onward, which the node that proves it reads as
//!   it starts. It counts for the build it names and no other: a node
//!   older than the word lays none and takes none away, so one it
//!   left standing through a take of its own names a build that isn't
//!   the one on trial, and sends that one no further.
//! - `mycelium.pointed-back` names a build on trial that what starts the
//!   node pointed back from, left for the node it then starts to say
//!   ([`super::started`]).
//! - `mycelium.unproved` names a build whose trial ended with the link
//!   still naming it, since it couldn't be pointed back or was the
//!   build before that trial too, until a trial passes, of it or of a build taken after it. The node's alone: no
//!   unit's script reads it.
//!
//! Nix collects a build nothing roots, and a link in a state folder
//! roots none. So a take has nix make two roots beside the link,
//! [`BEFORE`] naming the build the link named and [`TAKEN`] the build
//! taken, and whichever the link ends up naming is held. Both are made
//! only once the build has passed every check, so a build refused
//! moves neither; while it is checked it is held by [`FETCHED`], which
//! is taken away once the check ends either way.

use std::io;
use std::path::{Path, PathBuf};

use super::told;
use super::word::{self, Onward};

/// The link's name in the folder of links.
pub const LINK: &str = "mycelium";

/// The name beside it of nix's root for the build it named before the
/// last take.
pub const BEFORE: &str = "mycelium.before";

/// The name beside it of nix's root for the build taken last.
pub const TAKEN: &str = "mycelium.taken";

/// The name beside it of nix's root for a build while a take checks
/// it, there only as long as the check runs.
pub const FETCHED: &str = "mycelium.fetched";

/// The name beside it of the link to the build it named before a take
/// that has yet to prove itself.
const WAS: &str = "mycelium.was";

/// The name beside it of the file that says a start on the build on
/// trial was counted.
const STARTED: &str = "mycelium.started";

/// The name beside it of the file that says the node stood linked with
/// another machine as it took the build on trial.
const LINKED: &str = "mycelium.linked";

/// The name beside it of the link to the build on trial that says its
/// take asked for it to go onward to every machine, as a build from
/// before a take named its machines reads it. It counts only where it
/// names that build, and goes with the trial however that ends. This
/// build reads the word of a take in the file a take keeps
/// ([`word::NAMED`]), and the link with no file as the bare word of
/// a node from before, which goes to no machine.
const ONWARD: &str = "mycelium.onward";

/// The name beside it of the link to a build pointed back from by what
/// starts the node.
const POINTED_BACK: &str = "mycelium.pointed-back";

/// The name beside it of the link to a build that stands unproved.
const UNPROVED: &str = "mycelium.unproved";

/// The sibling a new link is written as before it is moved into place.
const NEXT: &str = ".mycelium.new";

/// What [`WAS`] names where the link named nothing a node could be
/// pointed back to.
const NONE: &str = "none";

/// What a link named before a take pointed it, and what the take
/// pointed it at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Was {
    /// What the link named before, or none where it named nothing to
    /// point back to, and pointing back takes the link away.
    pub was: Option<PathBuf>,
    /// The build the take pointed it at, which it names now.
    pub path: PathBuf,
    /// Whether a start on that build has been counted.
    pub started: bool,
    /// Whether the node stood linked with another machine as it took
    /// that build.
    pub linked: bool,
    /// Whether the take of that build asked for it to go onward, and
    /// to which machines.
    pub onward: Onward,
    /// What stood where that take's word would and didn't name the
    /// build, if anything did, and what follows of it: another take's
    /// word, one written by a node from before the word named its
    /// build, or what is no take's word at all.
    pub stray: Option<String>,
}

/// What the link in `links` names, or none where there is no link.
#[must_use]
pub fn named(links: &Path) -> Option<PathBuf> {
    std::fs::read_link(links.join(LINK)).ok()
}

impl Was {
    /// Why a take of `path` is refused while this one is on trial.
    #[must_use]
    pub fn holds_off(&self, path: &Path) -> String {
        format!(
            "the build taken last, {}, hasn't proved itself yet, so {} waits: ask again \
             once the `taken` fact says how that ended",
            self.path.display(),
            path.display()
        )
    }
}

/// Whether the node stands on the build at `path` already: the link
/// in `links` names it and the node `ran` it. Pointed at it again the
/// node would restart and stand trial for nothing, as a machine that
/// follows a record of builds would ask each time it reads one. A
/// build the link names and the node doesn't run is still to restart
/// on, and one the node runs by no link is still to point at, since
/// its unit starts what the link names from then. Nor does it stand
/// on one that stands unproved ([`super::UNPROVED`]): taken again it
/// is tried again, which is the one way it is ever proved. That is
/// said beside the link ([`unproved`]), which outlasts whatever is
/// taken since, and by the fact in `kept` while that is the last
/// ending: the fact holds one, and is all there is where what was
/// beside the link couldn't be written, or a build before this one
/// wrote none.
#[must_use]
pub fn stands(links: &Path, kept: &Path, path: &Path, ran: Option<&Path>) -> bool {
    let said = std::fs::read_link(links.join(UNPROVED)).ok().as_deref() == Some(path);
    let unproved = said
        || super::last(kept).is_some_and(|last| {
            last["ended"] == super::UNPROVED && last["path"].as_str().map(Path::new) == Some(path)
        });
    ran == Some(path) && named(links).as_deref() == ran && !unproved
}

/// Says beside the link in `links` that the build at `path` stands
/// unproved, until a trial passes there ([`passed`]). Whatever is
/// taken meanwhile leaves it: another build pointed back to this one
/// proves nothing of it. Written in its own place and by no sibling,
/// since a sibling in the way may be why the link couldn't be pointed
/// back. What says so of this build already is left as it is, so a
/// second trial of it that ends the same can't lose it to a disk too
/// full to write it again.
///
/// # Errors
///
/// When it can't be written, and only the `taken` fact then says so,
/// while it is the last.
pub fn unproved(links: &Path, path: &Path) -> io::Result<()> {
    let said = links.join(UNPROVED);
    if std::fs::read_link(&said).ok().as_deref() == Some(path) {
        return Ok(());
    }
    gone(&said)?;
    std::os::unix::fs::symlink(path, said)
}

/// Lets go of what says a build stands unproved in `links`, as a
/// trial passed there: of that build, or of one taken after it,
/// which the link names now, so the other stands no more and what
/// was said of it would only mislead whoever reads the folder.
///
/// # Errors
///
/// When it can't be removed, and the build it names is then tried
/// again each time it is taken.
pub fn passed(links: &Path) -> io::Result<()> {
    gone(&links.join(UNPROVED))
}

/// The take in `links` that has yet to prove itself, or none where
/// none waits. One whose link has since been taken away is none, and
/// what is left of it is let go.
#[must_use]
pub fn read(links: &Path) -> Option<Was> {
    let was = std::fs::read_link(links.join(WAS)).ok()?;
    let Some(path) = named(links) else {
        // Nothing is on trial once the link is gone.
        let _ = proven(links);
        return None;
    };
    // Said of this build, and not what another take left standing,
    // which is read here, while it stands: the proof takes it away.
    let (onward, stray) = match word::kept(links, &path) {
        Some(Ok(onward)) => (onward, None),
        Some(Err(stray)) => (Onward::No, Some(stray)),
        None => bare(links, &path),
    };
    Some(Was {
        was: (was != Path::new(NONE)).then_some(was),
        path,
        started: links.join(STARTED).exists(),
        linked: links.join(LINKED).exists(),
        onward,
        stray,
    })
}

/// How the stray of the link an older node lays ends ([`bare`]).
const OLDER: &str = "so its take is read as asking for no passing; one that did ask was heard \
     by a node from before the word named its build, and each machine is then asked by name";

/// What the link an older node lays for a take's word says of the
/// build at `path` on trial in `links`, no file of a take standing
/// there: the bare word where it names that build, since the node
/// that laid it knew of no machines to name; else what stood there, to
/// be said, if anything did.
fn bare(links: &Path, path: &Path) -> (Onward, Option<String>) {
    let word = links.join(ONWARD);
    match std::fs::read_link(&word) {
        Ok(asked) if asked == path => (Onward::Bare, None),
        Ok(asked) => {
            let stray = format!(
                "{} stood as a link to {}, which isn't it, {OLDER}",
                word.display(),
                told::plain(&asked.display().to_string())
            );
            (Onward::No, Some(stray))
        }
        Err(_) => {
            let stray = std::fs::symlink_metadata(&word).is_ok().then(|| {
                format!(
                    "{} stood as no link, naming no build, {OLDER}",
                    word.display()
                )
            });
            (Onward::No, stray)
        }
    }
}

/// Points the link in `links` at `path`, recording what it named before,
/// or the build the node `ran` where it named nothing, whether the
/// node stood `linked` with another machine, and the word its take
/// said of going `onward`: one that names its machines is kept as a file
/// holding the take ([`word::keep`]), and one that says every machine as
/// that file and as a link that names `path` too, which a build from
/// before a take named its machines reads. A bare word lays nothing.
/// What an earlier take left that says onward is taken away first, so
/// a take says so only for itself. No build may be on trial as this
/// is called, which a take sees to before it asks: a pointing that
/// fails takes away the record of a trial with whatever else it laid.
///
/// # Errors
///
/// When the record can't be written or the link can't be moved; the
/// link then names what it did, and nothing this laid is left: no
/// word of a take that wasn't made, and nothing to say one waits to
/// be proved, each taken away whatever becomes of the others.
pub fn point(
    links: &Path,
    path: &Path,
    ran: Option<&Path>,
    (linked, onward): (bool, &Onward),
) -> io::Result<()> {
    std::fs::create_dir_all(links)?;
    let was = named(links);
    let was = was.as_deref().or(ran).unwrap_or_else(|| Path::new(NONE));
    let pointed = || {
        gone(&links.join(STARTED))?;
        gone(&links.join(LINKED))?;
        gone(&links.join(ONWARD))?;
        gone(&links.join(word::NAMED))?;
        if linked {
            std::fs::File::create(links.join(LINKED))?.sync_all()?;
        }
        if *onward == Onward::All {
            std::os::unix::fs::symlink(path, links.join(ONWARD))?;
        }
        word::keep(links, path, onward)?;
        link(links, WAS, was).and_then(|()| link(links, LINK, path))
    };
    pointed().inspect_err(|_| {
        for laid in [
            ONWARD,
            word::NAMED,
            word::NAMED_NEXT,
            LINKED,
            STARTED,
            NEXT,
            WAS,
        ] {
            let _ = gone(&links.join(laid));
        }
    })
}

/// Takes away what stands in `links` where a take's word would, as a
/// node starts with no build on trial: the word is then nobody's, left
/// by a node from before the word or by a hand going back, and a later
/// take of the build it names would be read as asking a passing it
/// never asked. It says what it took away and what that named, which
/// is all that tells who laid it. One that can't be taken away is said
/// too, with what it holds: each take clears the word before it lays
/// its own ([`point`]), so none is made while it stands.
///
/// Nothing is taken away where the record of a trial stands and can't
/// be read, as one that is no link does: only a record that isn't
/// there says no build is on trial, and a word beside one that may be
/// a trial's is left for whoever reads the folder.
pub fn unsaid(links: &Path) {
    let record = std::fs::symlink_metadata(links.join(WAS));
    if !record.is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
        return;
    }
    let link = std::fs::read_link(links.join(ONWARD)).map(Some);
    let file = word::names(&links.join(word::NAMED));
    for (word, build) in [(ONWARD, link), (word::NAMED, file)] {
        unsaid_at(&links.join(word), build);
    }
}

/// Takes away `word`, a take's word that stands with no build on
/// trial, which names `build` as far as it could be read, and says so
/// ([`unsaid`]); nothing where none stands.
fn unsaid_at(word: &Path, build: io::Result<Option<PathBuf>>) {
    let named = match build {
        // What a file or a link says of a build is said on one line.
        Ok(Some(build)) => told::plain(&build.display().to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Ok(None) | Err(_) => "no build".to_owned(),
    };
    match gone(word) {
        Ok(()) => said!(
            "mycelium: {}, left with no build on trial and naming {named}, is taken away",
            word.display()
        ),
        Err(error) => said!(
            "mycelium: {} isn't taken away, though no build is on trial for it to be said of; \
             it counts only for a build on trial that it names, and no build of mycelium is \
             taken here until a hand takes it away, since each take clears it first: {error}",
            word.display()
        ),
    }
}

/// Counts a start on the build on trial in `links`.
///
/// # Errors
///
/// When the file that says so can't be written.
pub fn count(links: &Path) -> io::Result<()> {
    std::fs::File::create(links.join(STARTED))?.sync_all()
}

/// Lets go of what says a take in `links` waits to be proved, as the
/// build taken has proved itself.
///
/// # Errors
///
/// When any of it can't be removed.
pub fn proven(links: &Path) -> io::Result<()> {
    gone(&links.join(WAS))?;
    gone(&links.join(STARTED))?;
    gone(&links.join(LINKED))?;
    gone(&links.join(ONWARD))?;
    gone(&links.join(word::NAMED))
}

/// Takes away the link in `links`, and then what says a take there
/// waits to be proved or stands unproved and both of nix's roots, so
/// what starts the node starts its unit's own build and nothing
/// there names a build to go back to. Answers what of those couldn't be removed once the link
/// was gone, each with why, since the link is let go all the same.
///
/// # Errors
///
/// When the link itself can't be removed, and nothing else is then.
pub fn let_go(links: &Path) -> io::Result<Vec<(PathBuf, io::Error)>> {
    gone(&links.join(LINK))?;
    let left = [
        WAS,
        STARTED,
        LINKED,
        ONWARD,
        word::NAMED,
        UNPROVED,
        BEFORE,
        TAKEN,
    ]
    .into_iter()
    .filter_map(|name| {
        let file = links.join(name);
        gone(&file).err().map(|error| (file, error))
    })
    .collect();
    Ok(left)
}

/// Lets go of the root a take held a build by while it checked it,
/// where a node stopped in the midst of one left it.
pub fn unfetched(links: &Path) {
    let _ = gone(&links.join(FETCHED));
}

/// Makes the root `name` in `links` name what it `was` naming, or
/// takes it away where there was none, for a take that wasn't made. It
/// is written as a sibling of its own, since the one a link is written
/// as may be what kept the take from being made.
///
/// # Errors
///
/// When it can't be written, moved or removed.
pub(super) fn put_back(links: &Path, name: &str, was: Option<&Path>) -> io::Result<()> {
    let Some(was) = was else {
        return gone(&links.join(name));
    };
    let next = links.join(format!(".{name}.back"));
    gone(&next)?;
    std::os::unix::fs::symlink(was, &next)?;
    std::fs::rename(&next, links.join(name))
}

/// Points the link in `links` back at what `was` says it named, or
/// takes the link away where it named nothing, and with it the root of
/// a build before, which is then no build to go back to. Once the link
/// names the build taken no more, nix's root of that build is let go
/// ([`untaken`]), and then what says a take waits, whether or not
/// either root could be: a trial left behind a link pointed back would
/// have the next start say a build was pointed back from that never
/// was.
///
/// A build that was the one before its trial too, as one tried again
/// is, has no build to go back to. Where its link names it still,
/// nothing is done: nix's root of it stays, and its trial stays for
/// whoever asked to let go once it has said the build stands unproved
/// ([`unproved`]). Where another hand pointed its link away or took
/// it away meanwhile, the link is left as that hand left it, and the
/// root and the trial are let go as of any build its link names no
/// more.
///
/// # Errors
///
/// When the link can't be moved or what says a take waits can't be
/// removed.
pub fn back(links: &Path, was: &Was) -> io::Result<()> {
    let again = was.was.as_deref() == Some(was.path.as_path());
    if again && named(links).as_deref() == Some(was.path.as_path()) {
        return Ok(());
    }
    match &was.was {
        // Tried again, and its link another hand's since: left as it is.
        Some(_) if again => {}
        Some(before) => link(links, LINK, before)?,
        None => {
            gone(&links.join(LINK))?;
            let before = links.join(BEFORE);
            if let Err(error) = gone(&before) {
                said!(
                    "mycelium: {} stays, though no build is gone back to: {error}",
                    before.display()
                );
            }
        }
    }
    if let Err(error) = untaken(links, &was.path) {
        said!(
            "mycelium: {} is held by nix still, though pointed back from: {error}",
            was.path.display()
        );
    }
    proven(links)
}

/// Lets go of nix's root of the build taken in `links` where it names
/// `path`, a build pointed back from, which no start reads again. One
/// naming another build is another take's, and stays.
fn untaken(links: &Path, path: &Path) -> io::Result<()> {
    let root = links.join(TAKEN);
    if std::fs::read_link(&root).ok().as_deref() == Some(path) {
        gone(&root)?;
    }
    Ok(())
}

/// The build on trial that what starts the node pointed back from, if
/// it left one in `links` to be said, which is then let go, as is
/// nix's root of that build ([`untaken`]).
#[must_use]
pub fn pointed_back(links: &Path) -> Option<PathBuf> {
    let left = links.join(POINTED_BACK);
    let trial = std::fs::read_link(&left).ok()?;
    if let Err(error) = untaken(links, &trial) {
        said!(
            "mycelium: {} is held by nix still, though pointed back from: {error}",
            trial.display()
        );
    }
    if let Err(error) = std::fs::remove_file(&left) {
        said!(
            "mycelium: {} isn't let go, so it is said again at the next start: {error}",
            left.display()
        );
    }
    Some(trial)
}

/// Makes `name` in `links` a link to `target`: a sibling link written,
/// then moved into its place.
fn link(links: &Path, name: &str, target: &Path) -> io::Result<()> {
    let next = links.join(NEXT);
    gone(&next)?;
    std::os::unix::fs::symlink(target, &next)?;
    std::fs::rename(&next, links.join(name))
}

/// Removes `file`, which may not be there.
pub(super) fn gone(file: &Path) -> io::Result<()> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
