//! What stands at an ask's path and is no file of the folder's own. An
//! asker writes the folder, so it can leave a pipe there, or a link to
//! a file elsewhere, or a folder, or a socket. A pipe opened as a
//! file holds its reader until something opens it to write, and the
//! engine reads an ask's file with the asks held: read so, a pipe
//! nobody writes holds up every answer until the daemon starts again
//! (a review, 2026-12-13). What it leaves where the engine writes is
//! the next file's.
//!
//! Two kinds of case lay a pipe. Where a writer waits at it with an
//! ask's own words, an engine that reads the pipe reads an ask and
//! goes on, and the case says what it took. A writer lets an engine
//! that waits to open the pipe go on too, though, so those cases
//! can't say whether it waits. Where nothing writes, the engine works
//! on a thread of its own, and one that waits fails the case after a
//! minute rather than never ending it (a council, 2026-12-13).

mod planted;

use std::io::Write;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{Value, json};

use super::Stood;

/// What an asker is told of a path that holds no plain file.
const NO_FILE: &str = "not an ask: its file is no plain file";

/// A pipe kept under a name of the test's own, which no answer's
/// writing takes away, with a writer waiting at it.
struct Piped {
    kept: PathBuf,
    writer: JoinHandle<()>,
}

impl Piped {
    /// Makes a pipe in `stood`'s folder, named for `id`, and has a
    /// writer wait at it to give `words` to whatever first opens it to
    /// read.
    fn waiting(stood: &Stood, id: &str, words: String) -> Piped {
        let kept = pipe_for(stood, id);
        let at = kept.clone();
        let writer = std::thread::spawn(move || {
            // A pipe opened to write waits until something has it
            // open to read.
            let mut pipe = std::fs::OpenOptions::new()
                .write(true)
                .open(&at)
                .expect("the pipe opens to write");
            // A reader gone by now takes nothing, which is as it
            // should be, so what the writing came to isn't judged.
            let _ = pipe.write_all(words.as_bytes());
        });
        Piped { kept, writer }
    }

    /// Has the pipe stand at `path` too, in place of what stood there.
    fn stands_at(&self, path: &Path) {
        linked(&self.kept, path);
    }

    /// Lets the writer go where it still waits, and waits for it to
    /// end: a pipe opened to read and write waits for nothing.
    fn let_go(self) {
        let opened = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.kept)
            .expect("the pipe opens to read and write");
        self.writer.join().expect("the pipe's writer failed");
        drop(opened);
    }
}

/// A pipe made in `stood`'s folder under a name of the test's own,
/// for `id`, which no answer's writing takes away.
fn pipe_for(stood: &Stood, id: &str) -> PathBuf {
    let kept = stood.folder.join(format!("{id}.pipe"));
    let made = Command::new("mkfifo")
        .arg(&kept)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "no pipe was made at {}", kept.display());
    kept
}

/// Has the pipe kept at `kept` stand at `path` too, in place of what
/// stood there.
fn linked(kept: &Path, path: &Path) {
    // Nothing stood there for a path never written.
    let _ = std::fs::remove_file(path);
    std::fs::hard_link(kept, path).expect("the pipe is linked at the ask's path");
}

/// A socket bound under a short name of the test's own and moved to
/// `path`: the path a socket is bound at may be no longer than some
/// hundred bytes, which an ask's path in a deep folder passes.
fn socket_at(stood: &Stood, path: &Path) -> UnixListener {
    let short = stood.folder.join("s");
    // Nothing stood there for a socket never bound.
    let _ = std::fs::remove_file(&short);
    let bound = UnixListener::bind(&short).expect("a socket is bound");
    std::fs::rename(&short, path).expect("the socket is moved to its path");
    bound
}

/// What `does` answers, done on a thread of its own while nothing
/// else has the pipe kept at `kept` open. An engine that opens such a
/// pipe with waiting waits for another end that never comes. A minute
/// bounds the wait only so that such an engine fails here, said as
/// `what`, rather than never ends: the pipe is then opened to read and
/// write, which waits for nothing and lets whatever waits at it go.
/// The thread is left to itself then, so one that waits at anything
/// else ends no case later than the minute, and work that failed
/// with words of its own fails the case with those, not as a wait (a
/// council, 2026-12-13).
fn unheld<T: Send + 'static>(
    kept: &Path,
    what: &str,
    does: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (done, heard) = mpsc::channel();
    let worked = std::thread::spawn(move || {
        // Nothing hears the answer of a case that has failed.
        let _ = done.send(does());
    });
    match heard.recv_timeout(Duration::from_secs(60)) {
        Ok(answered) => answered,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let freed = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(kept);
            drop(freed);
            panic!("{what} waited at a pipe nothing else has open")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(why) = worked.join() {
                std::panic::resume_unwind(why);
            }
            panic!("{what} ended and answered nothing")
        }
    }
}

impl Stood {
    /// Has the pipe kept at `kept` put over the drawn ask's file once
    /// the next yes has read it, with the asks not yet held.
    fn piped_once_read(&self, kept: &Path) {
        let (kept, file) = (kept.to_owned(), self.file());
        *self
            .once_read
            .lock()
            .expect("what happens once the ask is read is held by a thread that failed") =
            Some(Box::new(move || linked(&kept, &file)));
    }

    /// The path of the ask `id`'s file.
    pub(super) fn file_of(&self, id: &str) -> PathBuf {
        self.folder.join("asks").join(format!("{id}.ask.json"))
    }

    /// The first ask's words as they would read under `id`.
    pub(super) fn said_under(&self, id: &str) -> String {
        let first = std::fs::read_to_string(self.file()).expect("the ask reads");
        let mut ask: Value = serde_json::from_str(&first).expect("the ask is JSON");
        ask["id"] = json!(id);
        ask.to_string()
    }

    /// Says the ask `id`, `laid` so, was refused unseen for a file
    /// that is no plain file: no row is drawn for it, and its asker is
    /// told so.
    fn refused_no_file(&self, id: &str, laid: &str) {
        let (rows, _) = self.engine.rows();
        assert!(
            !rows.iter().any(|row| row["thing"] == format!("ask:{id}")),
            "an ask {laid} was drawn: {rows:?}"
        );
        self.told_no_file(id, laid);
    }

    /// Says the asker of the ask `id`, `laid` so, is told it was
    /// refused for a file that is no plain file.
    fn told_no_file(&self, id: &str, laid: &str) {
        let answer = self.folder.join("asks").join(format!("{id}.answer.json"));
        let answered = std::fs::read_to_string(answer).unwrap_or_default();
        let written: Value = serde_json::from_str(&answered).unwrap_or_default();
        assert_eq!(
            (written["state"].as_str(), written["why"].as_str()),
            (Some("refused"), Some(NO_FILE)),
            "the asker of an ask {laid} isn't told it was refused, and why: {answered:?}"
        );
    }
}

#[test]
fn a_pipe_at_an_asks_path_is_refused_and_never_read() {
    let stood = Stood::with_an_ask("piped-looked");
    let id = "c".repeat(32);
    let pipe = Piped::waiting(&stood, &id, stood.said_under(&id));
    pipe.stands_at(&stood.file_of(&id));
    stood.engine.look();
    pipe.let_go();
    stood.refused_no_file(&id, "whose path holds a pipe");
}

#[test]
fn a_link_at_an_asks_path_is_refused_and_never_followed() {
    // A link is followed to wherever it leads, which may be a file
    // that is slow to read or a pipe, so what a link leads to is no
    // ask whatever it says.
    let stood = Stood::with_an_ask("linked-looked");
    let id = "d".repeat(32);
    let elsewhere = stood.folder.join("elsewhere.json");
    std::fs::write(&elsewhere, stood.said_under(&id)).expect("an ask is written elsewhere");
    std::os::unix::fs::symlink(&elsewhere, stood.file_of(&id)).expect("the link is made");
    stood.engine.look();
    stood.refused_no_file(&id, "whose path holds a link to an ask elsewhere");
}

#[test]
fn a_socket_at_an_asks_path_is_refused_as_no_plain_file() {
    // A socket can't be opened as a file at all, which the system
    // says in words of its own that name no ask.
    let stood = Stood::with_an_ask("socketed");
    let id = "b".repeat(32);
    let bound = socket_at(&stood, &stood.file_of(&id));
    stood.engine.look();
    drop(bound);
    stood.refused_no_file(&id, "whose path holds a socket");
}

#[test]
fn a_pipe_put_over_an_ask_as_its_yes_read_it_isnt_read_as_the_ask() {
    // The ask is read once more with the asks held. Here the pipe put
    // over it gives the ask's own words, so an engine that reads the
    // pipe finds its ask unchanged and releases it. Whether it waits
    // at a pipe is the next case's to say, where nothing writes.
    let stood = Stood::with_an_ask("piped-read");
    let yes = stood.yes();
    let words = std::fs::read_to_string(stood.file()).expect("the ask reads");
    let pipe = Piped::waiting(&stood, &stood.id, words);
    stood.piped_once_read(&pipe.kept);
    let answer = stood.engine.release(&yes);
    pipe.let_go();
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes whose ask became a pipe once it was read: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "after a yes whose ask became a pipe, its row doesn't wait: {row}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file changed as the yes read it"
    );
}

#[test]
fn a_pipe_nobody_writes_holds_no_look_up() {
    let stood = Stood::with_an_ask("piped-unwritten");
    let id = "e".repeat(32);
    let kept = pipe_for(&stood, &id);
    linked(&kept, &stood.file_of(&id));
    let engine = Arc::clone(&stood.engine);
    unheld(&kept, "a look", move || engine.look());
    stood.refused_no_file(&id, "whose path holds a pipe nobody writes");
}

#[test]
fn a_yes_whose_ask_became_a_pipe_nobody_writes_holds_nothing_up() {
    // The second reading is the one made with the asks held, where an
    // engine that waited held every yes, no and look with it.
    let stood = Stood::with_an_ask("piped-unwritten-read");
    let kept = pipe_for(&stood, &stood.id);
    stood.piped_once_read(&kept);
    let (engine, yes) = (Arc::clone(&stood.engine), stood.yes());
    let answer = unheld(&kept, "a yes", move || engine.release(&yes));
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes whose ask became a pipe nobody writes once it was read: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "after a yes whose ask became a pipe nobody writes, its row doesn't wait: {row}"
    );

    // The pipe is what the next yes reads, and ends the ask there.
    let (engine, yes) = (Arc::clone(&stood.engine), stood.yes());
    let answer = unheld(&kept, "the next yes", move || engine.release(&yes));
    assert_eq!(
        answer["error"]["code"], "refused",
        "the next yes to an ask whose path holds a pipe: {answer}"
    );
    stood.waits_no_more();
    stood.told_no_file(&stood.id, "that became a pipe once drawn");
}

#[test]
fn a_folder_at_an_asks_path_is_passed_over_unanswered() {
    // A folder can't be taken away as an ask's file is. Refused, its
    // answer's writing woke the daemon's next look, which found it
    // still there and refused it again, without end (a council,
    // 2026-12-13). So a look passes it over: no answer is written and
    // the journal is told nothing, however often it looks.
    let stood = Stood::with_an_ask("foldered");
    let id = "f".repeat(32);
    std::fs::create_dir(stood.file_of(&id)).expect("a folder is made at an ask's path");
    stood.engine.look();
    stood.engine.look();
    let answer = stood.folder.join("asks").join(format!("{id}.answer.json"));
    assert!(
        !answer.exists(),
        "a folder at an ask's path was answered, which wakes the look that answers it again"
    );
    let told: Vec<String> = stood
        .told
        .lock()
        .expect("the lines told are held by a thread that failed")
        .iter()
        .filter(|line| line.contains(&id))
        .cloned()
        .collect();
    assert!(
        told.is_empty(),
        "the journal was told of a folder at an ask's path: {told:?}"
    );
    let (rows, _) = stood.engine.rows();
    assert!(
        !rows.iter().any(|row| row["thing"] == format!("ask:{id}")),
        "a folder at an ask's path was drawn: {rows:?}"
    );
}

impl Stood {
    /// Has a folder stand where the drawn ask's file did.
    fn foldered(&self) {
        std::fs::remove_file(self.file()).expect("the ask is taken away");
        std::fs::create_dir(self.file()).expect("a folder is made at the ask's path");
    }
}

#[test]
fn a_waiting_ask_whose_file_became_a_folder_is_let_go_as_one_taken_away() {
    // A folder can only stand at an ask's path once the file is taken
    // away, which a look between the two sees as an ask withdrawn. A
    // look after both says the same, so what its asker is told
    // doesn't turn on when the daemon woke (a council, 2026-12-13).
    let stood = Stood::with_an_ask("foldered-held");
    stood.foldered();
    stood.engine.look();
    let (rows, _) = stood.engine.rows();
    assert!(
        !rows
            .iter()
            .any(|row| row["thing"] == format!("ask:{}", stood.id)),
        "an ask whose file became a folder is still drawn after a look: {rows:?}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask whose file became a folder"
    );
}

#[test]
fn a_yes_to_an_ask_whose_file_became_a_folder_ends_it_once() {
    // A yes that comes before any look writes an answer beside the
    // folder, which nothing takes away. No later look may answer it
    // again.
    let stood = Stood::with_an_ask("foldered-yes");
    let yes = stood.yes();
    stood.foldered();
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "refused",
        "a yes to an ask whose file became a folder: {answer}"
    );
    stood.told_no_file(&stood.id, "that became a folder once drawn");
    let ended = |stood: &Stood| {
        stood
            .told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .iter()
            .filter(|line| line.contains(&format!("{} refused: ", stood.id)))
            .count()
    };
    stood.engine.look();
    stood.engine.look();
    assert_eq!(
        ended(&stood),
        1,
        "an ask whose file became a folder isn't refused once, however often a look comes"
    );
}
