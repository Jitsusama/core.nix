//! What a hold's record says its viewers say: the names every terminal
//! joined to it said of what its viewer draws, kept as `viewers_say`.
//!
//! A terminal names them in a frame of its own, before its size. The
//! cases write that frame by hand and read the record as JSON, so each
//! holds what crosses the socket and what lies on disk.

use std::io;
use std::path::PathBuf;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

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
