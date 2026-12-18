//! Where other accounts may write in the messages' folder it is
//! closed, and a listing of it names each copy this account keeps,
//! whatever became of its file. While the store's watch hears the
//! copies' folder their names are read from the disk once and kept:
//! each copy this store keeps or lets go is told as it is, and each
//! another store of the account moves is told by the watch. With no
//! watch hearing them, or once one ended, failed, overflowed, named
//! nothing or told of the folder itself going, and a minute after
//! they were read, the next ask lists them from the disk.
//!
//! The measure these hold: a node of 5,075 messages at the top and
//! some 61,000 in the week's folders spent a sixth of its one thread
//! naming its messages, most of it listing the copies' folder whole
//! at every ask and sorting what it read. Each case shuts that
//! folder to a listing under a standing watch, so an ask that lists
//! it reads no message there and names none: each is red where the
//! copies are listed at an ask, and says beside it the fault of its
//! own that turns it red. They are a Linux's alone: what a Mac's
//! watch tells of a folder whose mode moves is not known here.
//!
//! A watch tells of each copy the store itself moves as well, a
//! moment after, so under one a case can't tell the store's own
//! word of a copy from the watch's. The cases named for no watch
//! telling hold the names as a watch does and make none: there,
//! only what the store tells of itself moves a name.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use notify::event::{AccessKind, Flag, MetadataKind, ModifyKind, RemoveKind};
use notify::{Event, EventKind};
use serde_json::json;

use super::super::{Folders, lists};
use crate::store::folder::copied::Heard;
use crate::store::{Change, Changes, Store};

/// A week, in milliseconds: how long the mesh keeps a message.
const WEEK: i64 = 7 * 24 * 60 * 60 * 1000;

/// How long a case here waits for the watch to tell of a change.
/// Each wait ends as the watch tells, so only a watch that never
/// tells pays it: long enough that a machine building on every
/// core, which keeps a watch's word back, turns no case red.
const PATIENCE: Duration = Duration::from_secs(30);

/// Whether the watch behind `changes` tells of the message `id`
/// before `PATIENCE` is spent or the changes end.
async fn message_told(changes: &mut Changes, id: &str) -> bool {
    let wanted = Change::Message(id.to_owned());
    let told = async {
        while let Some(change) = changes.changes.recv().await {
            if change == wanted {
                return true;
            }
        }
        false
    };
    matches!(tokio::time::timeout(PATIENCE, told).await, Ok(true))
}

/// A worker machine's mesh that no store has opened: its messages'
/// folder is one its group may write in, the rest the account's
/// alone, and an answering end of a build that keeps copies has
/// answered on it, so the folder is closed at its strictest. With
/// it, the messages' folder and the one that keeps their copies.
struct Mesh {
    /// What holds it all, taken away with this.
    dir: tempfile::TempDir,
    /// The messages' folder.
    messages: PathBuf,
    /// The folder of the account's own that keeps their copies.
    own: PathBuf,
    /// When the first message here is stamped, a minute ago, and how
    /// far before it the last ask asked from.
    began: i64,
    before: Cell<i64>,
}

impl Mesh {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        for (folder, mode) in [
            (mesh.clone(), 0o755),
            (mesh.join("presence"), 0o755),
            (mesh.join("messages"), 0o770),
            (claims.clone(), 0o700),
        ] {
            fs::create_dir_all(&folder).expect("the folder");
            fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("its mode");
        }
        fs::write(claims.join("ends.keep-copies"), "0").expect("its end's mark");
        // As a store names them, whatever link leads to the folder: a
        // watch's word of the copies' folder names it so.
        let whole = |folder: &Path| folder.canonicalize().expect("the folder stands");
        let (mesh, claims) = (whole(&mesh), whole(&claims));
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = i64::try_from(since.expect("after the epoch").as_millis()).expect("fits");
        Self {
            messages: mesh.join("messages"),
            own: claims.join("messages-own"),
            dir,
            began: now - 60_000,
            before: Cell::new(0),
        }
    }

    /// A store on this mesh, its messages opened as a node's start
    /// opens them, so what a case lays stands as laid since.
    fn opened(&self) -> Folders {
        let (mesh, claims) = (self.dir.path().join("mesh"), self.dir.path().join("claims"));
        let store = Folders::open(&mesh, &claims).expect("the folders open");
        store.message_ids(0);
        store
    }

    /// A store on this mesh with its changes watched, and what keeps
    /// them coming.
    fn watched(&self) -> (Folders, Changes) {
        let store = self.opened();
        let changes = store.changes().expect("the store tells its changes");
        (store, changes)
    }

    /// A store on this mesh whose copies' names are held as a watch
    /// holds them, with no watch made: nothing tells of a copy that
    /// moves but the store that moves it.
    fn unwatched(&self) -> (Folders, Heard) {
        let store = self.opened();
        let heard = store.listing.copies().hear(self.own.clone());
        (store, heard)
    }

    /// The id of the message stamped `seconds` after the first here.
    fn id(&self, seconds: i64) -> String {
        format!("{}-TIDE01-1-{seconds:04x}", self.began + 1000 * seconds)
    }

    /// Puts into `store` the message stamped `seconds` after the
    /// first here, and gives its id.
    fn put(&self, store: &Folders, seconds: i64) -> String {
        let id = self.id(seconds);
        let put = store.put_message(&id, &json!({"id": id}));
        assert!(put.expect("the message is kept"), "and is new");
        id
    }

    /// Lays the file of the message `id` as another account's, which
    /// a test's build reads by a mode any may execute, from nobody:
    /// refused once read, with no copy kept of it.
    fn lay(&self, id: &str) {
        let file = self.messages.join(format!("{id}.json"));
        fs::write(&file, json!({"id": id}).to_string()).expect("laid");
        set(&file, 0o645);
    }

    /// Takes the file of the message `id` out of the folder, as any
    /// account that may write there can: its copy alone names it.
    fn take_away(&self, id: &str) {
        fs::remove_file(self.messages.join(format!("{id}.json"))).expect("its file taken away");
    }

    /// The messages `store` names, asked from two weeks before the
    /// first here and a millisecond before the ask before: no
    /// listing kept answers an ask from before it, so each of these
    /// reads the folder anew.
    fn asked(&self, store: &Folders) -> Vec<String> {
        self.before.set(self.before.get() + 1);
        store.message_ids(self.began - 2 * WEEK - self.before.get())
    }

    /// Asks `store` anew until it names `wanted`, for a change only
    /// its watch tells of.
    fn asked_until(&self, store: &Folders, wanted: &[String], what: &str) {
        let by = Instant::now() + PATIENCE;
        while self.asked(store) != wanted {
            assert!(Instant::now() < by, "{what}, within {PATIENCE:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Shuts the copies' folder to a listing, a file in it opened by
    /// its name still, until what this answers is dropped.
    fn shut(&self) -> Shut<'_> {
        set(&self.own, 0o300);
        Shut(&self.own)
    }
}

/// The copies' folder shut to a listing, opened again as this goes,
/// so what holds it can be taken away.
struct Shut<'mesh>(&'mesh Path);

impl Drop for Shut<'_> {
    fn drop(&mut self) {
        set(self.0, 0o700);
    }
}

/// Gives `folder` the `mode`.
fn set(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("its mode");
}

// Its own fault: the copies' names kept by no ask, so each ask lists
// their folder; or kept without those that stood before the store
// was opened.
#[tokio::test]
async fn copies_standing_as_a_store_opens_are_read_once_and_named_from_what_is_kept() {
    let mesh = Mesh::new();
    let before = mesh.opened();
    let stood = [mesh.put(&before, 0), mesh.put(&before, 1)];
    drop(before);
    mesh.take_away(&stood[0]);
    let (store, _changes) = mesh.watched();
    assert_eq!(mesh.asked(&store), stood, "the first ask lists the copies");
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        stood,
        "an ask that reads the folder anew lists the copies again, or names other than \
         each that stood as the store opened"
    );
}

// Its own fault: a copy this store keeps told to nothing as it is
// kept, one written with its file or one kept of words that stand,
// so the names kept lack it until the watch tells of it.
#[tokio::test]
async fn a_copy_this_store_keeps_is_named_at_the_next_ask() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    assert!(mesh.asked(&store).is_empty(), "the first ask lists none");
    let put = mesh.put(&store, 0);
    // Words another account laid, put here after: only a copy is
    // kept of them, and the file is left as it stands.
    let stood = mesh.id(1);
    mesh.lay(&stood);
    let kept = store.put_message(&stood, &json!({"id": stood}));
    assert!(!kept.expect("its copy is kept"), "the words are not new");
    mesh.take_away(&put);
    mesh.take_away(&stood);
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        [put, stood],
        "a copy this store kept isn't named at the next ask without listing the copies"
    );
}

// Its own fault: a copy this store writes with its file told to
// nothing as it is written, or one kept of words that stand told to
// nothing as it is kept, each left for a watch to tell of.
#[tokio::test]
async fn a_copy_this_store_keeps_is_named_with_no_watch_telling() {
    let mesh = Mesh::new();
    let (store, _heard) = mesh.unwatched();
    assert!(mesh.asked(&store).is_empty(), "the first ask lists none");
    let put = mesh.put(&store, 0);
    mesh.take_away(&put);
    {
        let _shut = mesh.shut();
        assert_eq!(
            mesh.asked(&store),
            std::slice::from_ref(&put),
            "a copy this store wrote with its file isn't named by the store's own word"
        );
    }
    let stood = mesh.id(1);
    mesh.lay(&stood);
    let kept = store.put_message(&stood, &json!({"id": stood}));
    assert!(!kept.expect("its copy is kept"), "the words are not new");
    mesh.take_away(&stood);
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        [put, stood],
        "a copy this store kept of words that stood isn't named by the store's own word"
    );
}

// Its own fault: a copy another store of the account keeps, as the
// end of a link another machine dialled does, that the watch names
// and nothing takes.
#[tokio::test]
async fn a_copy_another_store_keeps_is_named_once_the_watch_tells_of_it() {
    let mesh = Mesh::new();
    let (store, mut changes) = mesh.watched();
    assert!(mesh.asked(&store).is_empty(), "the first ask lists none");
    let apart = mesh.opened();
    let far = mesh.put(&apart, 0);
    // A copy is placed before its file, and a watch tells in the
    // order things were written: the file told, its copy was.
    assert!(
        message_told(&mut changes, &far).await,
        "the watch didn't tell of the message another store put within {PATIENCE:?}"
    );
    mesh.take_away(&far);
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        [far],
        "a copy another store kept isn't named without listing the copies again"
    );
}

// Its own fault: a copy let go as it is read, since it reads as no
// message, told to nothing, so the names kept hold it until the
// watch tells of it.
#[tokio::test]
async fn a_copy_let_go_as_no_message_is_named_no_more_at_the_next_ask() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    let kept = [mesh.put(&store, 0), mesh.put(&store, 1)];
    mesh.take_away(&kept[0]);
    mesh.take_away(&kept[1]);
    assert_eq!(mesh.asked(&store), kept, "each named by its copy");
    let copy = mesh.own.join(format!("{}.json", kept[0]));
    fs::write(copy, b"{").expect("the copy cut short");
    assert_eq!(store.message(&kept[0]), None, "read as none, and let go");
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        kept[1..],
        "the copy let go is named still, or the copies were listed again"
    );
}

// Its own fault: a copy let go as it is read told to nothing by
// the store that lets it go, and left for a watch to tell of.
#[tokio::test]
async fn a_copy_let_go_as_no_message_is_named_no_more_with_no_watch_telling() {
    let mesh = Mesh::new();
    let (store, _heard) = mesh.unwatched();
    let (cut, whole) = (mesh.put(&store, 0), mesh.put(&store, 1));
    for id in [&cut, &whole] {
        mesh.take_away(id);
    }
    let named = [cut.clone(), whole.clone()];
    assert_eq!(mesh.asked(&store), named, "each by its copy");
    fs::write(mesh.own.join(format!("{cut}.json")), b"{").expect("cut short");
    assert_eq!(store.message(&cut), None, "it reads as none");
    let _shut = mesh.shut();
    let left = mesh.asked(&store);
    assert_eq!(
        left,
        [whole],
        "the copy let go is named still: the store's own word didn't take its name"
    );
}

// Its own fault: a copy taken away, as another store of the
// account lets one go, that the watch names and nothing takes, so
// its message is named for as long as the names are kept.
#[tokio::test]
async fn a_copy_taken_away_is_named_no_more_with_no_listing() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    let kept = [mesh.put(&store, 0), mesh.put(&store, 1)];
    mesh.take_away(&kept[0]);
    mesh.take_away(&kept[1]);
    assert_eq!(mesh.asked(&store), kept, "each named by its copy");
    fs::remove_file(mesh.own.join(format!("{}.json", kept[0]))).expect("the copy taken away");
    let left = std::slice::from_ref(&kept[1]);
    mesh.asked_until(&store, left, "the copy taken away is named still");
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        left,
        "an ask after a copy went lists the copies again"
    );
}

// Its own fault: a copy the hour lets go, the message being a week
// old, told to nothing, so the names kept hold it until the watch
// tells of it.
#[tokio::test]
async fn a_copy_the_hour_lets_go_is_named_no_more_at_the_next_ask() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    // One stamped eight days ago, and one of now, without which no
    // copy goes.
    let old = mesh.put(&store, -(WEEK / 1000) - 24 * 60 * 60);
    let new = mesh.put(&store, 0);
    mesh.take_away(&old);
    mesh.take_away(&new);
    let both = [old, new];
    assert_eq!(mesh.asked(&store), both, "each named by its copy");
    store.hour_passes();
    assert_eq!(mesh.asked(&store), both, "the ask the hour is done at");
    let _shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        both[1..],
        "the copy the hour let go is named still, or the copies were listed again"
    );
}

// Its own fault: a copy the hour lets go told to nothing by the
// store whose hour it is, and left for a watch to tell of.
#[tokio::test]
async fn a_copy_the_hour_lets_go_is_named_no_more_with_no_watch_telling() {
    let mesh = Mesh::new();
    let (store, _heard) = mesh.unwatched();
    // As the case under a watch: one of eight days ago, one of now.
    let aged = mesh.put(&store, -(WEEK / 1000) - 24 * 60 * 60);
    let fresh = mesh.put(&store, 0);
    for id in [&aged, &fresh] {
        mesh.take_away(id);
    }
    let named = [aged, fresh];
    assert_eq!(mesh.asked(&store), named, "each by its copy");
    store.hour_passes();
    assert_eq!(mesh.asked(&store), named, "the hour is done at this ask");
    let _shut = mesh.shut();
    let left = mesh.asked(&store);
    assert_eq!(
        left,
        named[1..],
        "the copy the hour let go is named still: the store's own word didn't take its name"
    );
}

// Its own fault: a message refused here that another store of the
// account keeps a copy of since, judged by a listing of the copies
// at the ask, or by names kept that the watch's word never reached.
#[tokio::test]
async fn a_message_refused_is_named_once_a_copy_is_kept_of_it_with_no_listing() {
    let mesh = Mesh::new();
    let (store, mut changes) = mesh.watched();
    let (laid, after) = (mesh.id(0), mesh.id(1));
    mesh.lay(&laid);
    assert_eq!(store.message(&laid), None, "one from nobody is refused");
    assert!(
        store.message_ids(mesh.began).is_empty(),
        "and named no more"
    );
    let apart = mesh.opened();
    let put = apart.put_message(&laid, &json!({"id": laid}));
    assert!(!put.expect("its copy is kept"), "the words are not new");
    assert_eq!(mesh.put(&apart, 1), after);
    // The copy of the first was kept before the second's file was
    // written, and a watch tells in the order things were written.
    assert!(
        message_told(&mut changes, &after).await,
        "the watch didn't tell of the message put after it within {PATIENCE:?}"
    );
    let _shut = mesh.shut();
    assert_eq!(
        store.message_ids(mesh.began),
        [laid, after],
        "one a copy is kept of since it was refused isn't named without listing the copies"
    );
}

// Its own fault: the names kept on once the watch that told of them
// has ended, so a copy that moves then is never told of.
#[tokio::test]
async fn the_copies_are_listed_at_each_ask_once_their_watch_has_ended() {
    let mesh = Mesh::new();
    let (store, changes) = mesh.watched();
    let kept = mesh.put(&store, 0);
    mesh.take_away(&kept);
    assert_eq!(
        mesh.asked(&store),
        std::slice::from_ref(&kept),
        "named by its copy"
    );
    let shut = mesh.shut();
    assert_eq!(
        mesh.asked(&store),
        std::slice::from_ref(&kept),
        "an ask under the watch lists the copies again"
    );
    drop(changes);
    assert!(
        mesh.asked(&store).is_empty(),
        "an ask with no watch hearing the copies named them from what was kept"
    );
    drop(shut);
    // One no watch told of, as another store of the account keeps it.
    let unheard = mesh.id(1);
    fs::write(mesh.own.join(format!("{unheard}.json")), b"{}").expect("a copy kept unheard");
    assert_eq!(
        mesh.asked(&store),
        [kept.clone(), unheard.clone()],
        "a copy kept with no watch standing isn't named at the next ask"
    );
    fs::remove_file(mesh.own.join(format!("{unheard}.json"))).expect("the copy taken away");
    assert_eq!(
        mesh.asked(&store),
        [kept],
        "names read with no watch standing were kept, and a copy gone since is named"
    );
}

// Its own fault: a watch that failed, overflowed, named nothing at
// all or told of the copies' folder itself going, read as having
// named every copy that moved.
#[tokio::test]
async fn a_watch_that_may_have_missed_a_copy_has_the_copies_listed_again() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    let kept = mesh.put(&store, 0);
    mesh.take_away(&kept);
    let gone = EventKind::Remove(RemoveKind::Folder);
    let missed = [
        ("failed", Err(notify::Error::generic("the watch failed"))),
        (
            "overflowed",
            Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)),
        ),
        ("named nothing", Ok(Event::new(EventKind::Any))),
        (
            "told of the copies' folder itself going",
            Ok(Event::new(gone).add_path(mesh.own.clone())),
        ),
    ];
    for (how, event) in missed {
        assert_eq!(
            mesh.asked(&store),
            std::slice::from_ref(&kept),
            "named by its copy"
        );
        let _shut = mesh.shut();
        assert_eq!(
            mesh.asked(&store),
            std::slice::from_ref(&kept),
            "an ask lists the copies again, before the watch {how}"
        );
        lists(&store.listing, &mesh.messages, &event);
        assert!(
            mesh.asked(&store).is_empty(),
            "the copies are named from what was kept though the watch {how}"
        );
    }
}

// Its own fault: a watch's word that alters no name, of a file
// opened or of a new mode, the copies' folder's own too, read as
// the folder going or as a copy missed, so the names are let go.
// The store's watch asks for no such word, so only one made up
// shows it.
#[tokio::test]
async fn a_word_that_alters_no_name_leaves_the_copies_named_from_what_is_kept() {
    let mesh = Mesh::new();
    let (store, _heard) = mesh.unwatched();
    let kept = mesh.put(&store, 0);
    let copy = mesh.own.join(format!("{kept}.json"));
    mesh.take_away(&kept);
    let named = mesh.asked(&store);
    assert_eq!(named, std::slice::from_ref(&kept), "by its copy");
    let _shut = mesh.shut();
    let moded = EventKind::Modify(ModifyKind::Metadata(MetadataKind::Permissions));
    let opened = EventKind::Access(AccessKind::Any);
    for (how, kind, path) in [
        ("the folder's new mode", moded, mesh.own.clone()),
        ("a copy's new mode", moded, copy.clone()),
        ("the folder opened", opened, mesh.own.clone()),
        ("a copy opened", opened, copy),
    ] {
        lists(
            &store.listing,
            &mesh.messages,
            &Ok(Event::new(kind).add_path(path)),
        );
        assert_eq!(
            mesh.asked(&store),
            std::slice::from_ref(&kept),
            "the copies are listed again once the watch told of {how}"
        );
    }
}

// Its own fault: names kept for good, so a copy that moved with
// nothing told of it is never read as it stands.
#[tokio::test(start_paused = true)]
async fn the_copies_are_listed_again_a_minute_after_they_were_read() {
    let mesh = Mesh::new();
    let (store, _changes) = mesh.watched();
    let kept = mesh.put(&store, 0);
    mesh.take_away(&kept);
    assert_eq!(
        mesh.asked(&store),
        std::slice::from_ref(&kept),
        "named by its copy"
    );
    let _shut = mesh.shut();
    tokio::time::advance(Duration::from_secs(59)).await;
    assert_eq!(
        mesh.asked(&store),
        [kept],
        "an ask within the minute lists the copies again"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert!(
        mesh.asked(&store).is_empty(),
        "the copies are named from what was kept a minute after they were read"
    );
}
