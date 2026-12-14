//! What a hold's record says its viewers say: the names every terminal
//! joined to it said of what its viewer draws, kept as `viewers_say`.
//!
//! A terminal names them in a frame of its own, before its size. The
//! cases write that frame by hand and read the record as JSON, so each
//! holds what crosses the socket and what lies on disk.
//!
//! One that isn't the holder reads those names of the record through
//! [`kept`], as a terminal about to join does: the last cases hold what
//! it reads of a record a holder wrote and of what no holder would.

use std::io;
use std::path::{Path, PathBuf};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::super::super::viewers::{Kept, kept};
use super::super::super::{Said, watch};
use super::{PATIENCE, WINDOW, holding_sh, socket};

/// The frame a terminal names what its viewer draws in: the tag 3, a
/// length of two bytes, and the names with a comma between.
fn names(list: &[u8]) -> Vec<u8> {
    let length = u16::try_from(list.len()).expect("a list under a frame's length");
    let mut frame = vec![3];
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(list);
    frame
}

/// The frame a terminal says its size in, which counts it as joined.
fn size() -> Vec<u8> {
    Said::Size(WINDOW).encode()
}

/// Types `text` into `terminal` and waits until it has shown `wanted`,
/// failing past the test's patience with what it did show.
async fn shows(terminal: &mut UnixStream, text: &str, wanted: &str) {
    let typed = Said::Typed(text.as_bytes().to_vec()).encode();
    terminal.write_all(&typed).await.expect("keys are typed");
    let mut seen = String::new();
    let mut buffer = [0u8; 4096];
    let found = tokio::time::timeout(PATIENCE, async {
        while !seen.contains(wanted) {
            match terminal.read(&mut buffer).await {
                Ok(read) if read > 0 => seen += &String::from_utf8_lossy(&buffer[..read]),
                _ => return false,
            }
        }
        true
    })
    .await;
    assert!(
        matches!(found, Ok(true)),
        "the terminal never showed {wanted:?}, so its holder stopped serving it; it showed {seen:?}"
    );
}

/// A hold of `sh` that nobody has joined, with its record read again
/// as its folder changes.
struct Hold {
    record: PathBuf,
    socket: PathBuf,
    changes: mpsc::UnboundedReceiver<()>,
    holder: JoinHandle<io::Result<Option<i32>>>,
    _watching: notify::RecommendedWatcher,
    _root: tempfile::TempDir,
}

impl Hold {
    async fn begun() -> Self {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (watching, changes) = watch(&dir).expect("the folder is watched");
        Self {
            record: dir.join(format!("{}.json", held.id)),
            socket: socket(&dir, &held.id),
            changes,
            holder,
            _watching: watching,
            _root: root,
        }
    }

    /// What the record says now, or nothing where it can't be read.
    fn said(&self) -> serde_json::Value {
        std::fs::read(&self.record)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Waits until the record counts `count` terminals joined and says
    /// its viewers say `wanted`, failing past the test's patience with
    /// what it says.
    async fn says(&mut self, count: u64, wanted: &[&str]) {
        let found = tokio::time::timeout(PATIENCE, async {
            loop {
                let now = self.said();
                if now["joined"] == count && now["viewers_say"] == serde_json::json!(wanted) {
                    return;
                }
                self.changes.recv().await;
            }
        })
        .await;
        assert!(
            found.is_ok(),
            "the record never said {count} joined whose viewers say {wanted:?}: {}",
            self.said()
        );
    }

    /// A terminal joined to the holder, having said `frames`.
    async fn joined(&self, frames: &[Vec<u8>]) -> UnixStream {
        let mut terminal = UnixStream::connect(&self.socket)
            .await
            .expect("the holder is reached");
        for frame in frames {
            terminal.write_all(frame).await.expect("a frame is said");
        }
        terminal
    }

    /// Ends the hold as its program's own exit does, so no case leaves
    /// a holder or its program behind.
    async fn ends(self) {
        let typed = Said::Typed(b"exit\r".to_vec()).encode();
        let _last = self.joined(&[size(), typed]).await;
        let _ = tokio::time::timeout(PATIENCE, self.holder)
            .await
            .expect("the holder ends with its program");
    }
}

#[tokio::test]
async fn a_hold_none_has_joined_says_its_viewers_say_nothing() {
    let hold = Hold::begun().await;
    let record = hold.said();

    assert_eq!(
        record.get("viewers_say"),
        Some(&serde_json::json!([])),
        "the key is there from the start, saying none, which is how one joining \
         tells a holder that reads the names: {record}"
    );
    hold.ends().await;
}

#[tokio::test]
async fn a_hold_says_what_its_one_terminal_said_and_nothing_once_it_left() {
    let mut hold = Hold::begun().await;

    let terminal = hold.joined(&[names(b"status,title"), size()]).await;
    hold.says(1, &["status", "title"]).await;
    drop(terminal);
    hold.says(0, &[]).await;
    hold.ends().await;
}

#[tokio::test]
async fn a_hold_says_only_what_every_terminal_said_as_the_longest_joined_orders_it() {
    let mut hold = Hold::begun().await;

    let first = hold.joined(&[names(b"status,title,keys"), size()]).await;
    hold.says(1, &["status", "title", "keys"]).await;
    let second = hold.joined(&[names(b"keys,bell,status"), size()]).await;
    hold.says(2, &["status", "keys"]).await;

    // The one joined longest of those joined now gives the order.
    drop(first);
    hold.says(1, &["keys", "bell", "status"]).await;
    drop(second);
    hold.ends().await;
}

#[tokio::test]
async fn a_terminal_that_names_nothing_leaves_a_hold_saying_none_until_it_goes() {
    let mut hold = Hold::begun().await;

    let naming = hold.joined(&[names(b"status"), size()]).await;
    hold.says(1, &["status"]).await;
    // One that says its size alone, as a terminal with no viewer does.
    let plain = hold.joined(&[size()]).await;
    hold.says(2, &[]).await;
    drop(plain);
    hold.says(1, &["status"]).await;
    drop(naming);
    hold.ends().await;
}

#[tokio::test]
async fn names_that_break_their_shape_are_read_as_none_and_their_terminal_stays_joined() {
    let mut hold = Hold::begun().await;
    // A capital, a name attach says for itself, a name said twice, nine
    // names, a name of 33 bytes, and bytes that are no text.
    let broken: [&[u8]; 6] = [
        b"Status",
        b"status,edit",
        b"status,status",
        b"a,b,c,d,e,f,g,h,i",
        b"a-name-of-thirty-three-bytes-long",
        b"status,\xff",
    ];

    for (at, list) in broken.into_iter().enumerate() {
        let mut terminal = hold.joined(&[names(list), size()]).await;
        let typed = format!("echo kept-$(({at} + 40))\r");
        shows(&mut terminal, &typed, &format!("kept-{}", at + 40)).await;
        hold.says(1, &[]).await;
        drop(terminal);
        hold.says(0, &[]).await;
    }
    hold.ends().await;
}

#[tokio::test]
async fn names_said_after_a_terminals_size_are_passed_over() {
    let mut hold = Hold::begun().await;

    let mut terminal = hold.joined(&[names(b"status"), size()]).await;
    hold.says(1, &["status"]).await;
    terminal
        .write_all(&names(b"title"))
        .await
        .expect("a frame is said");
    // What it types after is served, so the late names were read.
    shows(&mut terminal, "echo late-$((40 + 2))\r", "late-42").await;

    assert_eq!(
        hold.said()["viewers_say"],
        serde_json::json!(["status"]),
        "what it said as it joined stands"
    );
    drop(terminal);
    hold.ends().await;
}

/// A record as `hold`'s holder wrote it, laid in `folder` at a path
/// of its own with `viewers_say` saying `names`, or with no such key
/// where it is none, and then spaces, as JSON lets a record end,
/// until it is `long` bytes.
fn laid(folder: &Path, hold: &Hold, names: Option<serde_json::Value>, long: usize) -> PathBuf {
    let mut record = hold.said();
    let keys = record.as_object_mut().expect("a record of keys");
    match names {
        Some(names) => keys.insert("viewers_say".to_owned(), names),
        None => keys.remove("viewers_say"),
    };
    let mut bytes = serde_json::to_vec(&record).expect("a record");
    bytes.resize(bytes.len().max(long), b' ');
    let at = folder.join("laid.json");
    std::fs::write(&at, bytes).expect("it is written");
    at
}

// A terminal about to join reads the record beside its holder's
// socket through a reader of its own, which is no holder: it reads
// what the holder wrote, none from the start and then the names the
// terminal joined said, in its order.
#[tokio::test]
async fn one_that_isnt_the_holder_reads_the_names_its_record_says() {
    let mut hold = Hold::begun().await;
    assert_eq!(
        kept(&hold.record),
        Some(Kept::Names(Vec::new())),
        "wanted a hold none has joined read as naming none, a holder's word that it reads names"
    );

    let terminal = hold.joined(&[names(b"status,title"), size()]).await;
    hold.says(1, &["status", "title"]).await;
    assert_eq!(
        kept(&hold.record),
        Some(Kept::Names(vec!["status".to_owned(), "title".to_owned()])),
        "wanted the names its one terminal said, in the order it said them"
    );
    drop(terminal);
    hold.ends().await;
}

// A terminal says names only to a holder whose record is its own word
// that it reads them. So a record with no such key, which a holder
// that reads none writes, is told from one whose names no holder
// would write: the first says nothing of names, and the second is
// read as no hold's record. Names at the most a viewer says are read.
#[tokio::test]
async fn a_record_saying_nothing_of_names_is_told_from_one_no_holder_wrote() {
    let hold = Hold::begun().await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let read = |names: Option<serde_json::Value>| kept(&laid(folder.path(), &hold, names, 0));
    let longest = "a".repeat(32);
    let eight = ["a", "b", "c", "d", "e", "f", "g", longest.as_str()];

    assert_eq!(
        read(None),
        Some(Kept::Unsaid),
        "wanted a record with no such key read as saying nothing of names"
    );
    assert_eq!(
        read(Some(serde_json::Value::Null)),
        Some(Kept::Unsaid),
        "wanted nothing for a list read as no such key is"
    );
    assert_eq!(
        read(Some(serde_json::json!(eight))),
        Some(Kept::Names(eight.map(str::to_owned).to_vec())),
        "wanted eight names, one of 32 bytes, read as written: the most a viewer says"
    );
    for (names, why) in [
        (
            serde_json::json!(["a", "b", "c", "d", "e", "f", "g", "h", "i"]),
            "a ninth name",
        ),
        (serde_json::json!(["a".repeat(33)]), "a name of 33 bytes"),
        (serde_json::json!([""]), "a name of no bytes"),
        (serde_json::json!(["a,b"]), "a comma in a name"),
        (serde_json::json!(["Status"]), "an upper-case letter"),
        (serde_json::json!(["edit"]), "a name attach says for itself"),
        (serde_json::json!(["a", "a"]), "a name said twice"),
        (serde_json::json!("status"), "a word for a list"),
        (serde_json::json!([["status"]]), "a list for a name"),
    ] {
        assert_eq!(
            read(Some(names)),
            None,
            "{why}: wanted it read as no hold's record, since no holder writes such names"
        );
    }
    hold.ends().await;
}

// The record is read as every reader of holds reads one: whole at the
// most bytes a record may have and not at all a byte past it, through
// no link, and as none where nothing stands.
#[tokio::test]
async fn names_are_read_of_a_record_only_so_long_and_through_no_link() {
    // The most bytes of a record that are read.
    const MOST: usize = 8 << 20;
    let hold = Hold::begun().await;
    let folder = tempfile::tempdir().expect("a temporary folder");
    let named = Some(serde_json::json!(["status"]));
    let read_whole = Some(Kept::Names(vec!["status".to_owned()]));

    let at_most = laid(folder.path(), &hold, named.clone(), MOST);
    assert_eq!(
        kept(&at_most),
        read_whole,
        "wanted a record of the most bytes one may have read whole"
    );
    let past = laid(folder.path(), &hold, named.clone(), MOST + 1);
    assert_eq!(
        kept(&past),
        None,
        "wanted a record a byte past the most read as none"
    );

    let plain = laid(folder.path(), &hold, named, 0);
    let link = folder.path().join("link.json");
    std::os::unix::fs::symlink(&plain, &link).expect("a link made");
    assert_eq!(kept(&plain), read_whole, "wanted the plain record read");
    assert_eq!(
        kept(&link),
        None,
        "wanted a link to that record read as none, as nothing a holder writes is one"
    );
    assert_eq!(
        kept(&folder.path().join("none.json")),
        None,
        "wanted a path nothing stands at read as none"
    );
    hold.ends().await;
}

// A pipe a held program left where a record goes would hold a read
// that waits for its writer, and with it the terminal about to join.
#[test]
fn names_are_read_with_no_wait_where_a_pipe_stands_for_a_record() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let pipe = folder.path().join("ab12.json");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "wanted a pipe made");
    let (told, heard) = std::sync::mpsc::channel();
    // On a thread of its own, left behind where it waits on the pipe:
    // the case fails then, and the thread ends with the tests' process.
    std::thread::spawn(move || {
        let _ = told.send(kept(&pipe));
    });

    assert_eq!(
        heard.recv_timeout(PATIENCE),
        Ok(None),
        "wanted the pipe read as none, with no wait for one that writes to it"
    );
}
