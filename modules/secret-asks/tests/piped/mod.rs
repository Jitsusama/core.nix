//! What stands at an ask's path and is no file of the folder's own. An
//! asker writes the folder, so it can leave a pipe there, or a link to
//! a file elsewhere. A pipe opened as a file is holds its reader until
//! something writes to it, and the engine reads an ask's file with the
//! asks held: read so, a pipe nobody writes holds up every answer
//! until the daemon starts again (a review, 2026-12-13). Each case has
//! a writer wait at the pipe with an ask's own words, so an engine
//! that reads the pipe reads an ask and goes on, and the case says
//! what it took, where a pipe nobody wrote would end no case at all.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::JoinHandle;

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
        let kept = stood.folder.join(format!("{id}.pipe"));
        let made = Command::new("mkfifo")
            .arg(&kept)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "no pipe was made at {}", kept.display());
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
        // Nothing stood there for a path never written.
        let _ = std::fs::remove_file(path);
        std::fs::hard_link(&self.kept, path).expect("the pipe is linked at the ask's path");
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

impl Stood {
    /// The path of the ask `id`'s file.
    fn file_of(&self, id: &str) -> PathBuf {
        self.folder.join("asks").join(format!("{id}.ask.json"))
    }

    /// The first ask's words as they would read under `id`.
    fn said_under(&self, id: &str) -> String {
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
fn a_yes_whose_ask_became_a_pipe_as_it_read_holds_nothing_up() {
    // The ask is read once more with the asks held. An asker that put
    // a pipe over its ask once the yes had read it, and wrote nothing
    // to it, held that reading, and with it every yes, no and look,
    // until the daemon started again. Here the pipe gives the ask's
    // own words, so an engine that reads it finds its ask unchanged
    // and releases it.
    let stood = Stood::with_an_ask("piped-read");
    let yes = stood.yes();
    let words = std::fs::read_to_string(stood.file()).expect("the ask reads");
    let pipe = Piped::waiting(&stood, &stood.id, words);
    let (kept, file) = (pipe.kept.clone(), stood.file());
    *stood
        .once_read
        .lock()
        .expect("what happens once the ask is read is held by a thread that failed") =
        Some(Box::new(move || {
            std::fs::remove_file(&file).expect("the ask is taken away");
            std::fs::hard_link(&kept, &file).expect("the pipe is linked at the ask's path");
        }));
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

    // The pipe is what the next yes reads, and ends the ask there.
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "refused",
        "the next yes to an ask whose path holds a pipe: {answer}"
    );
    stood.waits_no_more();
    stood.told_no_file(&stood.id, "that became a pipe once drawn");
}
