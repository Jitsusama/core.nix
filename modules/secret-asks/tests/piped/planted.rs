//! What an asker leaves where the engine itself writes: at an ask's
//! mark, at its answer, and at the name the answer is written under
//! before it is put in place. The engine opened each of the three to
//! write as any file is opened, so a pipe there held it until
//! something read, with the asks held at a yes and at a tidy, and a
//! link there had it write a file elsewhere, which an asker shut in
//! its own folder couldn't (a council, 2026-12-13).
//!
//! Each kind is laid at each path by rote, the ones that changed
//! nothing with the ones that did, so a later way of writing is held
//! to all of them.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::{Stood, linked, pipe_for, socket_at, unheld};

/// What a yes is told where its ask's mark can't be left.
const UNMARKED: &str = "its mark can't be left";

/// What a file elsewhere holds, which nothing an asker leaves in the
/// asks' folder may have the engine change.
const KEPT: &str = "words of a file elsewhere";

impl Stood {
    /// The path of the drawn ask's mark.
    fn mark(&self) -> PathBuf {
        self.folder
            .join("asks")
            .join(format!("{}.releasing", self.id))
    }

    /// The path of the ask `id`'s answer.
    fn answer_of(&self, id: &str) -> PathBuf {
        self.folder.join("asks").join(format!("{id}.answer.json"))
    }

    /// The name the ask `id`'s answer is written under before it is
    /// put in place.
    fn writing_of(&self, id: &str) -> PathBuf {
        self.folder
            .join("asks")
            .join(format!(".{id}.answer.json.writing"))
    }

    /// Puts up what is no ask under `id`, which a look refuses and so
    /// answers.
    fn no_ask(&self, id: &str) {
        std::fs::write(self.file_of(id), "no ask").expect("what is no ask is put up");
    }

    /// A file elsewhere than the asks' folder, holding [`KEPT`].
    fn elsewhere(&self, name: &str) -> PathBuf {
        let elsewhere = self.folder.join(name);
        std::fs::write(&elsewhere, KEPT).expect("a file is written elsewhere");
        elsewhere
    }

    /// Says the yes answered `answer`, to an ask whose mark `laid`,
    /// was told the mark couldn't be left, that the journal was told
    /// so as an error, and that the ask waits on.
    fn unmarked(&self, answer: &Value, laid: &str) {
        let told = format!("<3>secret-asks: can't mark {} as releasing: ", self.id);
        let lines = self
            .told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .clone();
        assert!(
            lines.iter().any(|line| line.starts_with(&told)),
            "the journal isn't told as an error that a mark which {laid} can't be left: \
             {lines:?}"
        );
        assert_eq!(
            (
                answer["error"]["code"].as_str(),
                answer["error"]["message"].as_str()
            ),
            (Some("failed"), Some(UNMARKED)),
            "a yes to an ask whose mark {laid}: {answer}"
        );
        let row = self.row();
        assert_eq!(
            row["state"], "waiting",
            "an ask whose mark {laid} doesn't wait on after a yes: {row}"
        );
    }

    /// Says the asker of what was no ask under `id`, with `laid`, was
    /// answered refused in a plain file of the folder's own, and that
    /// nothing is left under the name it was written by.
    fn answered_plainly(&self, id: &str, laid: &str) {
        let answer = self.answer_of(id);
        let plain = std::fs::symlink_metadata(&answer).is_ok_and(|meta| meta.file_type().is_file());
        assert!(
            plain,
            "with {laid}, the answer is no plain file of the folder's own"
        );
        let answered = std::fs::read_to_string(&answer).unwrap_or_default();
        let written: Value = serde_json::from_str(&answered).unwrap_or_default();
        assert_eq!(
            written["state"], "refused",
            "with {laid}, the asker isn't told it was refused: {answered:?}"
        );
        self.left_nothing_written_by(id, laid);
    }

    /// Says nothing is left under the name the ask `id`'s answer is
    /// written by.
    fn left_nothing_written_by(&self, id: &str, laid: &str) {
        assert!(
            std::fs::symlink_metadata(self.writing_of(id)).is_err(),
            "with {laid}, what the answer is written under was left in the folder"
        );
    }

    /// How often the journal was told, as an error, that the ask
    /// `id` couldn't be answered.
    fn unanswerable(&self, id: &str) -> usize {
        let told = format!("<3>secret-asks: can't answer {id}: ");
        self.told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .iter()
            .filter(|line| line.starts_with(&told))
            .count()
    }
}

/// Says the file `elsewhere` still holds what it held.
fn untouched(elsewhere: &Path, laid: &str) {
    let held = std::fs::read_to_string(elsewhere).unwrap_or_default();
    assert_eq!(
        held, KEPT,
        "with {laid}, a file elsewhere than the asks' folder was written"
    );
}

#[test]
fn a_pipe_nobody_reads_at_an_asks_mark_holds_no_yes_up() {
    // A pipe opened to write waits until something has it open to
    // read, and the mark is left with the asks held.
    let stood = Stood::with_an_ask("marked-pipe");
    let kept = pipe_for(&stood, &stood.id);
    linked(&kept, &stood.mark());
    let (engine, yes) = (Arc::clone(&stood.engine), stood.yes());
    let answer = unheld(&kept, "a yes", move || engine.release(&yes));
    stood.unmarked(&answer, "is a pipe nobody reads");
}

#[test]
fn a_pipe_something_reads_at_an_asks_mark_is_no_mark() {
    // Read at its other end, the pipe opens to write at once, and an
    // engine that took that for its mark released an ask no daemon
    // started anew would know as released.
    let stood = Stood::with_an_ask("marked-read-pipe");
    let kept = pipe_for(&stood, &stood.id);
    let read = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&kept)
        .expect("the pipe opens to read and write");
    linked(&kept, &stood.mark());
    let answer = stood.engine.release(&stood.yes());
    drop(read);
    stood.unmarked(&answer, "is a pipe something reads");
}

#[test]
fn a_link_at_an_asks_mark_has_nothing_written_where_it_leads() {
    // Leaving a mark as a file is written emptied the file a link
    // led to, and made the one a link named that wasn't there.
    let stood = Stood::with_an_ask("marked-link");
    let elsewhere = stood.elsewhere("kept.txt");
    std::os::unix::fs::symlink(&elsewhere, stood.mark()).expect("the link is made");
    let answer = stood.engine.release(&stood.yes());
    stood.unmarked(&answer, "is a link to a file elsewhere");
    untouched(&elsewhere, "a link at an ask's mark");

    let stood = Stood::with_an_ask("marked-link-nowhere");
    let nowhere = stood.folder.join("nowhere.txt");
    std::os::unix::fs::symlink(&nowhere, stood.mark()).expect("the link is made");
    let answer = stood.engine.release(&stood.yes());
    stood.unmarked(&answer, "is a link to no file");
    assert!(
        !nowhere.exists(),
        "a link to no file at an ask's mark had the file it names made"
    );
}

#[test]
fn what_stands_at_an_asks_mark_already_is_no_mark_of_this_yes() {
    // The mark says a release begun by this daemon. One that stands
    // before the yes was left by something else, and a hard link
    // there is another file's name.
    let stood = Stood::with_an_ask("marked-file");
    let elsewhere = stood.elsewhere("kept.txt");
    std::fs::hard_link(&elsewhere, stood.mark()).expect("the file is linked at the mark");
    let answer = stood.engine.release(&stood.yes());
    stood.unmarked(&answer, "is a file that stood there already");
    untouched(&elsewhere, "another file's name at an ask's mark");

    let stood = Stood::with_an_ask("marked-socket");
    let bound = socket_at(&stood, &stood.mark());
    let answer = stood.engine.release(&stood.yes());
    drop(bound);
    stood.unmarked(&answer, "is a socket");
}

#[test]
fn a_pipe_nobody_reads_where_an_answer_is_written_holds_no_look_up() {
    let stood = Stood::with_an_ask("writing-pipe");
    let id = "a1".repeat(16);
    let kept = pipe_for(&stood, &id);
    linked(&kept, &stood.writing_of(&id));
    stood.no_ask(&id);
    let engine = Arc::clone(&stood.engine);
    unheld(&kept, "a look", move || engine.look());
    stood.answered_plainly(&id, "a pipe nobody reads where an answer is written");
}

#[test]
fn a_pipe_something_reads_where_an_answer_is_written_is_not_written() {
    // Read at its other end, the pipe took the answer's words and
    // was then put in place as the answer.
    let stood = Stood::with_an_ask("writing-read-pipe");
    let id = "a2".repeat(16);
    let kept = pipe_for(&stood, &id);
    let read = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&kept)
        .expect("the pipe opens to read and write");
    linked(&kept, &stood.writing_of(&id));
    stood.no_ask(&id);
    stood.engine.look();
    drop(read);
    stood.answered_plainly(&id, "a pipe something reads where an answer is written");
}

#[test]
fn a_link_where_an_answer_is_written_has_nothing_written_where_it_leads() {
    // The answer's words were written to the file a link led to, made
    // where it wasn't there, and the link put in place as the answer.
    let stood = Stood::with_an_ask("writing-link");
    let (there, nowhere) = ("a3".repeat(16), "a4".repeat(16));
    let elsewhere = stood.elsewhere("kept.txt");
    std::os::unix::fs::symlink(&elsewhere, stood.writing_of(&there)).expect("the link is made");
    let unmade = stood.folder.join("nowhere.txt");
    std::os::unix::fs::symlink(&unmade, stood.writing_of(&nowhere)).expect("the link is made");
    stood.no_ask(&there);
    stood.no_ask(&nowhere);
    stood.engine.look();
    untouched(&elsewhere, "a link where an answer is written");
    assert!(
        !unmade.exists(),
        "a link to no file where an answer is written had the file it names made"
    );
    stood.answered_plainly(
        &there,
        "a link to a file elsewhere where an answer is written",
    );
    stood.answered_plainly(&nowhere, "a link to no file where an answer is written");
}

#[test]
fn a_socket_where_an_answer_is_written_is_taken_away_and_the_answer_written() {
    let stood = Stood::with_an_ask("writing-socket");
    let id = "a5".repeat(16);
    let bound = socket_at(&stood, &stood.writing_of(&id));
    stood.no_ask(&id);
    stood.engine.look();
    drop(bound);
    stood.answered_plainly(&id, "a socket where an answer is written");
}

#[test]
fn an_empty_folder_where_an_answer_is_written_is_taken_away_and_the_answer_written() {
    // A folder isn't taken away as a file is, so one left there cost
    // an ask its answer, after its command had run where it was a
    // yes's (a read of the change before this one, 2026-12-13).
    let stood = Stood::with_an_ask("writing-empty-folder");
    let id = "a7".repeat(16);
    std::fs::create_dir(stood.writing_of(&id)).expect("a folder is made");
    stood.no_ask(&id);
    stood.engine.look();
    stood.answered_plainly(&id, "an empty folder where an answer is written");
}

#[test]
fn a_folder_that_holds_something_where_an_answer_is_written_costs_that_answer_alone() {
    // Only an empty folder is taken away: nothing an asker fills one
    // with is removed for it. The answer can't be written, so the
    // journal is told so once, and what was put up is taken away, so
    // no later look meets it again.
    let stood = Stood::with_an_ask("writing-folder");
    let id = "a6".repeat(16);
    std::fs::create_dir(stood.writing_of(&id)).expect("a folder is made");
    std::fs::write(stood.writing_of(&id).join("held"), KEPT).expect("the folder is filled");
    stood.no_ask(&id);
    stood.engine.look();
    stood.engine.look();
    assert_eq!(
        stood.unanswerable(&id),
        1,
        "the journal isn't told once that an answer couldn't be written past a folder"
    );
    assert!(
        !stood.file_of(&id).exists() && !stood.answer_of(&id).exists(),
        "what was put up stayed, or an answer was written past a folder"
    );
    let held = std::fs::read_to_string(stood.writing_of(&id).join("held")).unwrap_or_default();
    assert_eq!(
        held, KEPT,
        "what a folder left where an answer is written held was removed or written"
    );
}

#[test]
fn a_folder_at_an_answers_path_leaves_nothing_behind_in_the_asks() {
    // The answer can't be put in place over a folder. What it was
    // written under stayed in the folder at each such answer.
    let stood = Stood::with_an_ask("answer-folder");
    let id = "a7".repeat(16);
    std::fs::create_dir(stood.answer_of(&id)).expect("a folder is made");
    stood.no_ask(&id);
    stood.engine.look();
    stood.engine.look();
    assert_eq!(
        stood.unanswerable(&id),
        1,
        "the journal isn't told once that an answer couldn't be put over a folder"
    );
    assert!(
        !stood.file_of(&id).exists(),
        "what was put up under an answer that can't be written stayed"
    );
    stood.left_nothing_written_by(&id, "a folder at an answer's path");
}

#[test]
fn what_stands_at_an_answers_path_is_written_over_and_never_into() {
    let stood = Stood::with_an_ask("answer-planted");
    let (piped, there) = ("a8".repeat(16), "a9".repeat(16));
    let kept = pipe_for(&stood, &piped);
    linked(&kept, &stood.answer_of(&piped));
    let elsewhere = stood.elsewhere("kept.txt");
    std::os::unix::fs::symlink(&elsewhere, stood.answer_of(&there)).expect("the link is made");
    stood.no_ask(&piped);
    stood.no_ask(&there);
    let engine = Arc::clone(&stood.engine);
    unheld(&kept, "a look", move || engine.look());
    untouched(&elsewhere, "a link at an answer's path");
    stood.answered_plainly(&piped, "a pipe at an answer's path");
    stood.answered_plainly(&there, "a link at an answer's path");
}
