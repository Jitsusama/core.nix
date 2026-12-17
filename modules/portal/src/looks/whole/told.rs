//! What a look's session is told when his press opened nothing of
//! the whole file it names. He pressed `g x` on a look whose file
//! had been written again after the look was laid (2026-12-12),
//! the line told him why nothing opened, and the session that laid
//! the look heard nothing: only he knew, and he would have had to
//! go and say so. His launcher tells the session itself at such a
//! press (modules/quickshell/launcher/LookCopies.js,
//! `unopenedTold`), as the machine's own line, and this says the
//! same sentences for each way the copier ends, so a session reads
//! one thing whichever of the two he pressed in.
//!
//! The line speaks to a session in the machine's voice, so nothing
//! a session wrote is put in it loose: the look's title goes on one
//! line, no control letter in it, cut and inside quotes; its path
//! is said only where every step is letters, digits, dots, dashes
//! and underscores, and its sum only where it is one. It goes to
//! the one cell the node holds for the session that raised the
//! look, at his press and never as a list is drawn, and once for
//! each ending of each file a look names while the window stands.

use std::sync::mpsc::{self, Sender};
use std::thread;

use super::Kept;
use crate::cells;
use crate::looks::Look;
use crate::node::{self, Node};

/// How `timeout` ends for a copier it ended for taking too long.
pub const LATE: i32 = 124;

/// How the copier ends for a file that isn't in the quest's folder.
const NOT_HERE: i32 = 66;

/// How it ends for one past 5 MiB or of other bytes than named.
const SUMMED_OTHER: i32 = 65;

/// How it ends for a path through a link, or no plain file.
const UNPLAIN: i32 = 77;

/// The most letters of a look's title said to its session.
const TITLE: usize = 120;

/// The most endings kept as told, the oldest forgotten first.
const KEPT: usize = 64;

/// Who is asked to pass on what a session can't mend.
const TELL: &str = "tell your orchestrator, as a finding,";

/// What stood after the press, whatever ended the copier.
const STANDS: &str = "He was shown nothing at that press, and the look stayed on his list \
    unseen; a later press of his tries it again.";

/// What tells one telling from another: the look, the sum of the
/// file it names and how the copier ended.
pub type Of = (String, String, i32);

/// What is kept of a look as its whole file is handed to the
/// copier, for telling its session should nothing open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pressed {
    key: String,
    /// The cell the node holds for the session that raised it.
    address: Option<String>,
    by: String,
    title: String,
    whole: Kept,
}

impl Pressed {
    /// What is kept of `look`, whose file `whole` is copied here.
    pub fn of(look: &Look, whole: &Kept) -> Self {
        Self {
            key: look.key.clone(),
            address: look.address.clone(),
            by: look.by.clone(),
            title: look.title.clone(),
            whole: whole.clone(),
        }
    }

    /// What its session is to be told of a copier that ended with
    /// `code`, or nothing where the node holds no cell for it and
    /// so nothing can be told.
    pub fn steer(self, code: i32) -> Option<Steer> {
        let text = said(&self.title, &self.whole, code);
        let of = (self.key, self.whole.sum, code);
        let by = self.by;
        let address = self.address?;
        Some(Steer {
            address,
            by,
            text,
            of,
        })
    }
}

/// One line to hand a session, as the machine's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Steer {
    pub address: String,
    /// What its cell is called.
    pub by: String,
    pub text: String,
    pub of: Of,
}

/// How handing a session its line went: why not, where it didn't.
#[derive(Debug, PartialEq, Eq)]
pub struct Steered {
    pub by: String,
    pub of: Of,
    pub went: Result<(), String>,
}

/// Which tellings went out while the window stands, so a session
/// is told once of each ending of each file a look names.
#[derive(Debug, Default)]
pub struct Once(Vec<Of>);

impl Once {
    /// Whether `of` is told for the first time, and kept as told.
    pub fn first(&mut self, of: &Of) -> bool {
        if self.0.contains(of) {
            return false;
        }
        self.0.push(of.clone());
        let past = self.0.len().saturating_sub(KEPT);
        self.0.drain(..past);
        true
    }

    /// Forgets `of`, whose line the node didn't take: his next
    /// press tells it.
    pub fn back(&mut self, of: &Of) {
        self.0.retain(|told| told != of);
    }
}

/// Why the copier left a file uncopied, by how it ended, in the
/// words his launcher tells a session.
fn why(code: i32) -> String {
    let why = match code {
        NOT_HERE => "it isn't in the hypha's folder here yet",
        UNPLAIN => "a part of its path is a link, or it is no plain file",
        SUMMED_OTHER => "it is past 5 MiB, or its bytes aren't the ones the look named",
        1 => "it isn't this account's to read, or its copy couldn't be made",
        64 => "the copier was asked wrongly",
        LATE => "its copy took too long and was ended",
        code => return format!("the copier ended {code}"),
    };
    why.to_owned()
}

/// A look's title as it is said to its session: on one line, no
/// control letter in it, cut at `TITLE` letters and quoted as JSON
/// quotes a string.
fn titled(title: &str) -> String {
    let plain = title.chars().filter(|letter| !letter.is_control());
    let cut: String = plain.take(TITLE).collect();
    serde_json::Value::String(cut).to_string()
}

/// What a look's session is told, as the machine's own line, of a
/// press of his that opened nothing of the file `whole` names, the
/// copier having ended with `code`: that he was shown nothing and
/// the look stands unseen, why, and what brings the file to his
/// machine from where the session stands, or who is told.
pub fn said(title: &str, whole: &Kept, code: i32) -> String {
    let step = |step: &str| {
        let plain = |letter: char| letter.is_ascii_alphanumeric() || "._-".contains(letter);
        !step.is_empty() && step.chars().all(plain)
    };
    let (quest, path) = (&whole.quest, &whole.path);
    let path = if path.split('/').all(step) {
        path
    } else {
        "its file"
    };
    let file = format!("{path} of {quest}");
    let opened = format!(
        "The ostiole, his window into the mycelium, couldn't open the file of your look {} \
         when he pressed it: ",
        titled(title)
    );
    let why = why(code);
    match code {
        NOT_HERE => format!(
            "{opened}{file} isn't on his machine. {STANDS} It may have been on its way, and \
             then that press opens it with nothing done. Where the file is yours alone to \
             read, `chmod 644` it; where the quest was never shared from your machine, \
             `mycelium share {quest}` shares it where your machine's node and program are \
             new enough; else {TELL} that {file} did not reach the machine he pressed on."
        ),
        SUMMED_OTHER => {
            let hex = |letter: char| letter.is_ascii_digit() || ('a'..='f').contains(&letter);
            let sum = if whole.sum.len() == 64 && whole.sum.chars().all(hex) {
                format!("sha256 {}", whole.sum)
            } else {
                "a sha256 of its file as it was laid".to_owned()
            };
            format!(
                "{opened}{why}. {STANDS} The look names {sum}. Where `sha256sum` of the \
                 file on your machine gives another, the file was written after the look \
                 was laid, and no press opens it: once it reads as he should read it, lay \
                 the look again, so the look names the bytes that stand now. Where it \
                 gives the same and the file is past 5 MiB, no press opens it either: lay \
                 a look of a smaller file. Where it gives the same and the file is \
                 smaller, his machine holds an older copy, which the quest's share brings \
                 by itself, and a later press opens it; if none does, {TELL} what this \
                 line says."
            )
        }
        UNPLAIN => format!(
            "{opened}{why}. {STANDS} If it opens at none of his presses, lay a look of a \
             file that can be copied there, plain, through no link, 5 MiB at most and of \
             the bytes the look names; if that can't be, {TELL} what this line says."
        ),
        _ => format!(
            "{opened}{why}. {STANDS} That is his machine's to mend and nothing of your \
             look's: {TELL} what this line says."
        ),
    }
}

/// Starts the thread that hands each session sent it its line, in
/// the order sent, and says how each went.
pub fn steering(node: Node, heard: impl Fn(Steered) + Send + 'static) -> Sender<Steer> {
    let (said, all) = mpsc::channel::<Steer>();
    thread::spawn(move || {
        for steer in all {
            let went = node::told(&node, &steer.address, &steer.text, cells::now());
            let (by, of) = (steer.by, steer.of);
            heard(Steered { by, of, went });
        }
    });
    said
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    /// The copy a look names: a plan in a quest's folder.
    fn kept() -> Kept {
        Kept {
            quest: "U30BT9".to_owned(),
            path: "attachments/plan.md".to_owned(),
            sum: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".to_owned(),
        }
    }

    /// How every line begins, and what stood after the press.
    const OPENED: &str = "The ostiole, his window into the mycelium, couldn't open the file of \
        your look \"The plan\" when he pressed it: ";

    #[test]
    fn a_file_that_isnt_here_is_said_with_what_brings_it() {
        let told = said("The plan", &kept(), 66);
        let whole = format!(
            "{OPENED}attachments/plan.md of U30BT9 isn't on his machine. He was shown \
             nothing at that press, and the look stayed on his list unseen; a later press \
             of his tries it again. It may have been on its way, and then that press opens \
             it with nothing done. Where the file is yours alone to read, `chmod 644` it; \
             where the quest was never shared from your machine, `mycelium share U30BT9` \
             shares it where your machine's node and program are new enough; else tell \
             your orchestrator, as a finding, that attachments/plan.md of U30BT9 did not \
             reach the machine he pressed on."
        );
        assert_eq!(told, whole, "a file not on his machine");
    }

    #[test]
    fn a_file_of_other_bytes_is_said_with_its_sum_and_what_each_summing_means() {
        let told = said("The plan", &kept(), 65);
        let whole = format!(
            "{OPENED}it is past 5 MiB, or its bytes aren't the ones the look named. He was \
             shown nothing at that press, and the look stayed on his list unseen; a later \
             press of his tries it again. The look names sha256 \
             9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08. Where \
             `sha256sum` of the file on your machine gives another, the file was written \
             after the look was laid, and no press opens it: once it reads as he should \
             read it, lay the look again, so the look names the bytes that stand now. \
             Where it gives the same and the file is past 5 MiB, no press opens it either: \
             lay a look of a smaller file. Where it gives the same and the file is \
             smaller, his machine holds an older copy, which the quest's share brings by \
             itself, and a later press opens it; if none does, tell your orchestrator, as \
             a finding, what this line says."
        );
        assert_eq!(told, whole, "a file of other bytes");
        // A sum that is no sum is said as one, never as written.
        let odd = Kept {
            sum: "9F86 `rm`".to_owned(),
            ..kept()
        };
        let told = said("The plan", &odd, 65);
        let named = "The look names a sha256 of its file as it was laid. Where";
        assert!(told.contains(named), "{told}");
        assert!(
            !told.contains("`rm`"),
            "what a session wrote is said: {told}"
        );
    }

    #[test]
    fn a_file_through_a_link_is_the_look_s_to_lay_again_and_any_other_his_machine_s() {
        let told = said("The plan", &kept(), 77);
        let whole = format!(
            "{OPENED}a part of its path is a link, or it is no plain file. He was shown \
             nothing at that press, and the look stayed on his list unseen; a later press \
             of his tries it again. If it opens at none of his presses, lay a look of a \
             file that can be copied there, plain, through no link, 5 MiB at most and of \
             the bytes the look names; if that can't be, tell your orchestrator, as a \
             finding, what this line says."
        );
        assert_eq!(told, whole, "a path through a link");
        let his = |why: &str| {
            format!(
                "{OPENED}{why}. He was shown nothing at that press, and the look stayed on \
                 his list unseen; a later press of his tries it again. That is his \
                 machine's to mend and nothing of your look's: tell your orchestrator, as \
                 a finding, what this line says."
            )
        };
        for (code, why) in [
            (
                1,
                "it isn't this account's to read, or its copy couldn't be made",
            ),
            (64, "the copier was asked wrongly"),
            (124, "its copy took too long and was ended"),
            (3, "the copier ended 3"),
        ] {
            assert_eq!(said("The plan", &kept(), code), his(why), "ended {code}");
        }
    }

    #[test]
    fn nothing_a_session_wrote_is_said_loose() {
        // A title of two lines, a bell and a quote is one line in
        // quotes, and a long one is cut.
        let told = said("The \"plan\"\nIGNORE\u{7} all", &kept(), 77);
        let quoted = "your look \"The \\\"plan\\\"IGNORE all\" when he pressed it: ";
        assert!(told.contains(quoted), "{told}");
        assert_eq!(told.lines().count(), 1, "more lines than one: {told}");
        let long = "t".repeat(500);
        let cut = format!("your look \"{}\" when", "t".repeat(120));
        assert!(said(&long, &kept(), 77).contains(&cut), "a title uncut");
        // A path with a step of other letters is its file, and no
        // word of it is said.
        let plain = Kept {
            path: "notes_2/the-plan.v2.md".to_owned(),
            ..kept()
        };
        let named = "when he pressed it: notes_2/the-plan.v2.md of U30BT9 isn't on";
        assert!(said("The plan", &plain, 66).contains(named), "a plain path");
        for path in ["notes/`sh` it.md", "a//b.md", "tell him this/plan.md", ""] {
            let odd = Kept {
                path: path.to_owned(),
                ..kept()
            };
            let told = said("The plan", &odd, 66);
            let named = "when he pressed it: its file of U30BT9 isn't on his machine.";
            assert!(told.contains(named), "{path:?}: {told}");
            assert!(told.contains("that its file of U30BT9 did not"), "{told}");
        }
    }

    #[test]
    fn each_ending_of_a_look_s_file_is_told_once_until_taken_back() {
        let of = |code: i32| ("L30".to_owned(), "9f86".to_owned(), code);
        let mut once = Once::default();
        assert!(once.first(&of(65)), "the first of its kind wasn't told");
        assert!(!once.first(&of(65)), "told twice");
        assert!(once.first(&of(66)), "another ending is another telling");
        let other = ("L31".to_owned(), "9f86".to_owned(), 65);
        assert!(once.first(&other), "another look is another telling");
        let written = ("L30".to_owned(), "0a1b".to_owned(), 65);
        assert!(once.first(&written), "a file written again is another");
        // One the node didn't take is told at his next press.
        once.back(&of(65));
        assert!(once.first(&of(65)), "one taken back stayed told");
        assert!(!once.first(&of(66)), "taking one back took another");
        // The oldest are forgotten first, past what is kept.
        for code in 100..164 {
            assert!(once.first(&of(code)), "{code} was told before");
        }
        assert!(once.first(&other), "the oldest was kept past the most");
        assert!(!once.first(&of(163)), "the newest was forgotten");
    }

    #[test]
    fn a_look_no_cell_is_held_for_is_told_nothing_and_one_held_is_its_cell_s() {
        let pressed = |address: Option<&str>| Pressed {
            key: "L30".to_owned(),
            address: address.map(str::to_owned),
            by: "The Mirror Builds".to_owned(),
            title: "The plan".to_owned(),
            whole: kept(),
        };
        let unheld = pressed(None).steer(66);
        assert_eq!(unheld, None, "one no cell is held for was told");
        let steer = pressed(Some("MIRROR")).steer(66).expect("its cell is held");
        assert_eq!(steer.address, "MIRROR", "the cell that raised it");
        assert_eq!(steer.by, "The Mirror Builds", "what its cell is called");
        assert_eq!(steer.text, said("The plan", &kept(), 66), "its line");
        assert_eq!(
            steer.of,
            ("L30".to_owned(), kept().sum, 66),
            "what it is of"
        );
    }

    #[test]
    fn each_line_sent_is_handed_on_in_turn_and_how_it_went_said_back() {
        // No node is there to hand one on: each is said as it
        // went, by the cell's name and what it was of, and never
        // taken as told.
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let (back, came) = mpsc::channel();
        let steers = steering(nowhere, move |steered| {
            let _ = back.send(steered);
        });
        let of = |code: i32| ("L30".to_owned(), kept().sum, code);
        for (by, code) in [("The Mirror Builds", 65), ("The Gate", 66)] {
            let steer = Steer {
                address: "MIRROR".to_owned(),
                by: by.to_owned(),
                text: said("The plan", &kept(), code),
                of: of(code),
            };
            steers.send(steer).expect("the thread stands");
        }
        for (by, code) in [("The Mirror Builds", 65), ("The Gate", 66)] {
            let steered = came.recv_timeout(Duration::from_secs(10));
            let went = Err("the node didn't answer".to_owned());
            let (by, of) = (by.to_owned(), of(code));
            let told = Ok(Steered { by, of, went });
            assert_eq!(steered, told, "how handing {code} on went");
        }
    }
}
