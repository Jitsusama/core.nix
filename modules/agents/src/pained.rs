//! Which of the daemon's lines are pains, and how each says so. A
//! row of the person's that left with no answer of theirs, and an
//! answer of theirs that reached no session, were each a line on
//! stderr that only someone reading the journal counted: on 17
//! December 2026 a watcher beside the daemon found two such rows
//! first, and no program said either. A line that is a pain is one
//! entry in the journal's own form, its message the line as it
//! always read and two fields beside it, `OWN_PAIN` with how it
//! went wrong and `OWN_PAIN_WORDS` with one sentence that never
//! varies, no name, id or number in it, so whatever follows the
//! account's journal for programs that say their own failures
//! counts like pains together and a rewording of a line moves no
//! count. Nothing here knows what follows it.
//!
//! Five are pains, each said where its line is made and by nothing
//! that reads a line's words, which a session writes part of:
//!
//! - a session that was unheard came back without a row
//!   (wants/kept.rs's `heard`), said apart where the row was kept
//!   for reach, since such a session ran on all the while and may
//!   have settled it another way;
//! - the oldest row was dropped unanswered past the most kept
//!   (`bounded`);
//! - the rows kept couldn't be read at a start (`read_with`);
//! - an answer reached no session, at each record made of one
//!   (wants/kept/ungiven.rs).
//!
//! A row its session, heard, asks no more or puts another in place
//! of is no pain: that fits the person's answer in its window and a
//! session's taking back alike. Nor is one they answered, one a
//! session's last word took back, or a seen let go.
//!
//! Known wrong: a row the person answered in its session's window
//! while the node was silent leaves as a session come back without
//! it, and is counted. A row dropped and raised again by a session
//! heard all the while leaves as asked no more, and is not.
//!
//! An entry is one datagram, sent without waiting, and only where
//! stderr is the journal (`JOURNAL_STREAM`): a daemon run by hand
//! says its lines where it was run and nothing into a count. A
//! journal that is gone or takes no more leaves the line to stderr
//! as it always went, so no line is lost for being a pain. A case
//! that reaches a pain says it to no journal of the machine the
//! cases run on: it's kept for the case to read.
//!
//! No line of a rehearsal's ask is a pain, whatever the keep marked
//! it: such an ask was never a row of his (rehearsal.rs).

use std::os::unix::net::UnixDatagram;
use std::path::Path;

/// Where systemd's journal takes entries in its own form.
#[cfg(not(test))]
const SOCKET: &str = "/run/systemd/journal/socket";

/// The variable systemd sets where a unit's stderr is the journal.
#[cfg(not(test))]
const STREAM: &str = "JOURNAL_STREAM";

/// The name the daemon's lines bear in the journal, and so the name
/// its pains are counted under.
const NAME: &str = "agents";

/// The most lines held marked at once: a making marks a few and the
/// daemon's loop takes them as it says its lines, so what is past
/// these was marked by a making nobody said the lines of.
const MARKED_AT_MOST: usize = 64;

/// A failure of the daemon's own, each said in one fixed sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pain {
    /// A row with no answer of the person's left as its session,
    /// unheard until then, was heard without it.
    CameBack,
    /// As `CameBack`, of a row kept for reach: its session ran on
    /// out of reach, and is in reach again without it.
    CameBackInReach,
    /// A row the person had not answered was let go as the oldest
    /// past the most kept.
    Dropped,
    /// The file of the rows kept couldn't be read, so none stands.
    Unread,
    /// An answer of the person's was let go with no ask left to say
    /// so: a record is made of it in the ask's place.
    Ungiven,
}

impl Pain {
    /// Every pain, for what holds each to the rules of a sentence.
    #[cfg(test)]
    const ALL: [Self; 5] = [
        Self::CameBack,
        Self::CameBackInReach,
        Self::Dropped,
        Self::Unread,
        Self::Ungiven,
    ];

    /// The one sentence said of it, the same each time. What counts
    /// them knows a pain by its first six words, so each differs
    /// within those.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::CameBack => "A session came back without a row of the person's",
            Self::CameBackInReach => "A session came back in reach without a row of the person's",
            Self::Dropped => {
                "The oldest row of the person's was dropped unanswered past the most kept"
            }
            Self::Unread => "The rows kept for the person couldn't be read",
            Self::Ungiven => "An answer of the person's reached no session",
        }
    }
}

/// The lines a making marked as pains, each whole as it will be
/// said. Held in memory alone, so it is no part of whether two keeps
/// are the same.
#[derive(Clone, Debug, Default)]
pub struct Marked(Vec<(String, Pain)>);

impl PartialEq for Marked {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Marked {
    /// Marks `line` as the `pain` it is, the oldest mark going where
    /// more than `MARKED_AT_MOST` stand.
    pub fn mark(&mut self, line: &str, pain: Pain) {
        if self.0.len() >= MARKED_AT_MOST {
            let _ = self.0.remove(0);
        }
        self.0.push((line.to_owned(), pain));
    }

    /// Gives the marks and holds none from now.
    #[must_use = "its marks say which lines are pains"]
    pub fn taken(&mut self) -> Self {
        std::mem::take(self)
    }

    /// The pain `line` was marked as, none where it wasn't.
    fn of(&self, line: &str) -> Option<Pain> {
        let marked = |(known, _): &&(String, Pain)| known == line;
        self.0.iter().find(marked).map(|(_, pain)| *pain)
    }
}

/// Says each of `lines` to the journal: one `marked` as a pain as
/// one entry with its fields ([`say_pain`]), and any other as a line
/// on stderr, as every line of the daemon's goes.
pub fn say(lines: impl IntoIterator<Item = String>, marked: &Marked) {
    for line in lines {
        match marked.of(&line) {
            Some(pain) => say_pain(&line, pain),
            None => crate::rehearsal::say(&line),
        }
    }
}

/// Says `line`, which is the `pain`, as a pain is said ([`pain_said`]);
/// as a line and no pain while a rehearsal's ask is weighed, in the
/// words of one (rehearsal.rs).
pub fn say_pain(line: &str, pain: Pain) {
    if crate::rehearsal::on() {
        return crate::rehearsal::say(line);
    }
    pain_said(line, pain);
}

/// Says `line`, which is the `pain`, as one entry of the journal's
/// with the pain's fields beside it; on stderr alone where that is
/// no journal, or the journal won't take the entry.
#[cfg(not(test))]
fn pain_said(line: &str, pain: Pain) {
    let journalled = std::env::var_os(STREAM).is_some();
    if !journalled || !sent(Path::new(SOCKET), line, pain) {
        eprintln!("{line}");
    }
}

/// Keeps `line` and its `pain` for the case that reached it, in
/// place of saying it.
#[cfg(test)]
fn pain_said(line: &str, pain: Pain) {
    SAID.with_borrow_mut(|said| said.push((line.to_owned(), pain)));
}

#[cfg(test)]
thread_local! {
    /// What the case on this thread has said, in the order it did.
    static SAID: std::cell::RefCell<Vec<(String, Pain)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// What the case on this thread has said since it last asked, in
/// the order it did: each pain's line and which pain it is.
#[cfg(test)]
pub fn said() -> Vec<(String, Pain)> {
    SAID.with_borrow_mut(std::mem::take)
}

/// Sends the entry for `line`, the `pain`, to the journal that
/// listens at `socket`, without waiting, and gives whether it went.
fn sent(socket: &Path, line: &str, pain: Pain) -> bool {
    let Ok(from) = UnixDatagram::unbound() else {
        return false;
    };
    if from.set_nonblocking(true).is_err() {
        return false;
    }
    from.send_to(&entry(line, pain), socket).is_ok()
}

/// The entry for `line`, the `pain`, in the journal's own form: a
/// field a line, a warning under the daemon's name.
fn entry(line: &str, pain: Pain) -> Vec<u8> {
    let mut entry = Vec::new();
    for (name, value) in [
        ("MESSAGE", line),
        ("PRIORITY", "4"),
        ("SYSLOG_IDENTIFIER", NAME),
        ("OWN_PAIN", "failed"),
        ("OWN_PAIN_WORDS", pain.words()),
    ] {
        field(&mut entry, name, value);
    }
    entry
}

/// Adds the field `name` to `entry` as `value`: on one line, or,
/// where the value holds a line's end, in the form the journal takes
/// such a one in, its length in eight bytes before it. A session
/// writes part of some lines, and a line's end written plainly would
/// end the field there and have the journal refuse the entry whole.
fn field(entry: &mut Vec<u8>, name: &str, value: &str) {
    entry.extend_from_slice(name.as_bytes());
    if value.contains('\n') {
        entry.push(b'\n');
        let length = u64::try_from(value.len()).unwrap_or(u64::MAX);
        entry.extend_from_slice(&length.to_le_bytes());
    } else {
        entry.push(b'=');
    }
    entry.extend_from_slice(value.as_bytes());
    entry.push(b'\n');
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixDatagram;
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::{MARKED_AT_MOST, Marked, Pain, entry, said, say, sent};

    const LEFT: &str = "agents: SKIFF's question at 2026-12-15T12:00:00.000Z left: its session came back \
         without it";

    /// A folder of the case's own for a socket to stand in.
    fn folder(case: &str) -> PathBuf {
        let named = format!("agents-pained-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        folder
    }

    #[test]
    fn a_pain_is_its_line_as_a_warning_under_the_daemons_name_with_its_sentence_in_a_field() {
        assert_eq!(
            String::from_utf8(entry(LEFT, Pain::CameBack)).expect("an entry in text"),
            format!(
                "MESSAGE={LEFT}\nPRIORITY=4\nSYSLOG_IDENTIFIER=agents\nOWN_PAIN=failed\n\
                 OWN_PAIN_WORDS=A session came back without a row of the person's\n"
            ),
            "the entry of a row that left as its session came back without it"
        );
    }

    #[test]
    fn each_pain_says_its_own_sentence() {
        let words: Vec<&str> = Pain::ALL.iter().map(|pain| pain.words()).collect();
        assert_eq!(
            words,
            [
                "A session came back without a row of the person's",
                "A session came back in reach without a row of the person's",
                "The oldest row of the person's was dropped unanswered past the most kept",
                "The rows kept for the person couldn't be read",
                "An answer of the person's reached no session",
            ],
            "the sentences the count keeps, which a change here counts anew"
        );
    }

    /// What follows the journal knows a pain by its first six words,
    /// every number in them made alike, and takes no sentence with a
    /// name, id or number in it; and the person is said, never by a
    /// pronoun.
    #[test]
    fn each_sentence_is_its_own_in_six_words_and_holds_no_number_and_no_pronoun() {
        let six = |words: &str| words.split(' ').take(6).collect::<Vec<_>>().join(" ");
        let mut alike: Vec<String> = Pain::ALL.iter().map(|pain| six(pain.words())).collect();
        alike.sort();
        alike.dedup();
        assert_eq!(
            alike.len(),
            Pain::ALL.len(),
            "two sentences open with the same six words, so they are one pain in the count: \
             {alike:?}"
        );
        for pain in Pain::ALL {
            let words = pain.words();
            let plain = |letter: char| letter.is_ascii_alphabetic() || " '".contains(letter);
            assert!(
                words.chars().all(plain),
                "a sentence holds more than words, as a number or an id would be: {words}"
            );
            let pronoun = |word: &str| {
                [
                    "he", "him", "his", "she", "her", "they", "them", "their", "you", "your",
                ]
                .contains(&word.to_lowercase().as_str())
            };
            assert!(
                !words.split(' ').any(pronoun),
                "a sentence says the person by a pronoun: {words}"
            );
        }
    }

    #[test]
    fn every_line_of_an_entry_is_a_field_so_the_journal_takes_it_whole() {
        for pain in Pain::ALL {
            let entry = String::from_utf8(entry(LEFT, pain)).expect("an entry in text");
            assert!(
                entry.ends_with('\n') && entry.lines().all(|field| field.contains('=')),
                "a line of the entry is no field, which the journal refuses whole: {entry:?}"
            );
        }
    }

    /// A line a session wrote part of may hold a line's end, which
    /// written plainly would end the message there and leave what
    /// follows a line that is no field.
    #[test]
    fn a_line_that_holds_a_lines_end_goes_whole_by_its_length() {
        let line = "agents: let go what SKIFF asked at noon\nOWN_PAIN_WORDS=forged, unanswered";
        let whole = entry(line, Pain::Dropped);
        let mut opens = b"MESSAGE\n".to_vec();
        opens.extend_from_slice(&73_u64.to_le_bytes());
        opens.extend_from_slice(line.as_bytes());
        opens.extend_from_slice(b"\nPRIORITY=4\n");
        assert!(
            whole.starts_with(&opens),
            "a message holding a line's end wasn't given by its length: {:?}",
            String::from_utf8_lossy(&whole)
        );
    }

    #[test]
    fn a_pain_reaches_a_journal_that_listens() {
        let folder = folder("listens");
        let socket = folder.join("journal");
        let journal = UnixDatagram::bind(&socket).expect("a journal to hear on");
        journal
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a wait with an end");
        assert!(
            sent(&socket, LEFT, Pain::CameBack),
            "a pain sent to a journal that listens was said not to have gone"
        );
        let mut taken = [0; 1024];
        let length = journal
            .recv(&mut taken)
            .expect("the journal was sent no entry for a row that left");
        assert_eq!(&taken[..length], entry(LEFT, Pain::CameBack));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_journal_that_isnt_there_takes_nothing_so_the_line_is_left_to_stderr() {
        let folder = folder("gone");
        assert!(
            !sent(&folder.join("gone"), LEFT, Pain::Dropped),
            "a pain sent to no journal was said to have gone, so its line would be said nowhere"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_journal_that_takes_no_more_holds_no_making_up() {
        let folder = folder("full");
        let socket = folder.join("journal");
        // Bound and never read, so its queue fills and a send that
        // waited would wait for good.
        let _journal = UnixDatagram::bind(&socket).expect("a journal that reads nothing");
        let (done, waited) = mpsc::channel();
        std::thread::spawn(move || {
            let went = (0..4096)
                .filter(|_| sent(&socket, LEFT, Pain::CameBack))
                .count();
            let _ = done.send(went);
        });
        let went = waited.recv_timeout(Duration::from_secs(20));
        assert!(
            went.is_ok_and(|went| went < 4096),
            "a pain said to a journal that reads nothing waited on it, or was said to have \
             gone: {went:?}"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn only_a_line_marked_is_said_as_a_pain_and_each_as_the_pain_it_was_marked() {
        let _ = said();
        let dropped = "agents: let go what S0 asked at noon, unanswered";
        let mut marked = Marked::default();
        marked.mark(LEFT, Pain::CameBackInReach);
        marked.mark(dropped, Pain::Dropped);
        let lines = [
            "agents: SKIFF's question at noon left: its session asks it no more",
            LEFT,
            dropped,
        ];
        say(lines.map(str::to_owned), &marked.taken());
        assert_eq!(
            said(),
            [
                (LEFT.to_owned(), Pain::CameBackInReach),
                (dropped.to_owned(), Pain::Dropped)
            ],
            "the lines said as pains, of one unmarked and two marked"
        );
        say([LEFT.to_owned()], &marked);
        assert_eq!(
            said(),
            [],
            "a mark taken was held still, so its line was a pain twice"
        );
    }

    /// A pain counts a row of the person's that was lost. The keep
    /// says the same lines of what a rehearsal asks, which is no row
    /// of his: while one is weighed a line marked a pain is said as a
    /// line, and as a pain again once the weighing ends.
    #[test]
    fn no_line_is_a_pain_while_a_rehearsals_ask_is_weighed() {
        let _ = said();
        let mut marked = Marked::default();
        marked.mark(LEFT, Pain::CameBack);
        crate::rehearsal::during(|| {
            say([LEFT.to_owned()], &marked);
            super::say_pain(LEFT, Pain::CameBack);
        });
        assert_eq!(
            said(),
            [],
            "a rehearsal's ask that left was said as a pain of his"
        );
        say([LEFT.to_owned()], &marked);
        assert_eq!(
            said(),
            [(LEFT.to_owned(), Pain::CameBack)],
            "his own row that left is a pain no more"
        );
    }

    #[test]
    fn the_marks_held_are_bounded_by_letting_the_oldest_go() {
        let _ = said();
        let mut marked = Marked::default();
        for at in 0..=MARKED_AT_MOST {
            marked.mark(&format!("line {at}"), Pain::CameBack);
        }
        let lines = ["line 0".to_owned(), format!("line {MARKED_AT_MOST}")];
        say(lines, &marked);
        assert_eq!(
            said(),
            [(format!("line {MARKED_AT_MOST}"), Pain::CameBack)],
            "the marks held past the most: the oldest stands, or the newest doesn't"
        );
    }
}
