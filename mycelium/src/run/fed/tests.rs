//! A run's input where it is run: a command fed while what it says
//! is handed on, the count its input is held to, the most a run is
//! fed, the lines its pieces are sent as, and a login shell's profile
//! kept off it.

use std::time::Duration;

use base64::engine::general_purpose::STANDARD;

use super::*;
use crate::run::{BACKLOG, GRACE, bytes};

// What a log says of runs refused for their input, by a list of
// each case's own.
mod said;

/// How long a case waits on a run that says nothing.
const PATIENCE: Duration = Duration::from_secs(30);

fn sh(script: &str) -> Vec<String> {
    vec!["/bin/sh".to_owned(), "-c".to_owned(), script.to_owned()]
}

/// `long` bytes that repeat at no length a piece or a pipe is cut at.
fn input_of(long: usize) -> Vec<u8> {
    (0..long)
        .map(|at| u8::try_from(at % 251).expect("under 256"))
        .collect()
}

/// Everything the run of `words` says, its output and errors each
/// joined, and its end, fed `input` a [`PIECE`] at a time; the end of
/// its input is said only where `ended`.
async fn fed_all(words: Vec<String>, input: Vec<u8>, ended: bool) -> (Vec<u8>, Vec<u8>, Ran) {
    let (ran, mut said) = mpsc::channel(BACKLOG);
    let (feeder, pieces) = pieces();
    let folder = std::env::temp_dir();
    let run = here(
        words,
        folder,
        (None, None),
        By::Person,
        (&[], true),
        Some(pieces),
        ran,
    );
    tokio::spawn(run);
    tokio::spawn(async move {
        for piece in input.chunks(PIECE) {
            // A run that ended takes no more.
            if feeder.send(Some(piece.to_vec())).await.is_err() {
                return;
            }
        }
        if ended {
            let _ = feeder.send(None).await;
        }
    });
    let (mut out, mut err) = (Vec::new(), Vec::new());
    loop {
        let next = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says more")
            .expect("the run ends with its end");
        match next {
            Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
            Ran::Err(piece) => err.extend(bytes(&piece).expect("base64")),
            ended => return (out, err, ended),
        }
    }
}

// No end waits to write while it has something to read. `cat` says
// each byte back as it reads it, so a step that fed the whole input
// before it handed on what the command said would stand still once
// the command's pipe and its own backlog were full, well short of
// this much.
#[tokio::test]
async fn a_command_that_answers_as_it_reads_is_fed_its_whole_input_and_then_its_end() {
    let input = input_of(4 * 1024 * 1024 + 3);
    let (out, err, ended) = fed_all(sh("cat"), input.clone(), true).await;
    assert_eq!(ended, Ran::Exited(0), "it read its end and ended: {err:?}");
    assert_eq!(out.len(), input.len(), "every byte came back");
    assert!(out == input, "and each as it was sent");
}

#[tokio::test]
async fn a_run_fed_nothing_reads_its_end_at_once() {
    let (out, _, ended) = fed_all(sh("cat; echo read"), Vec::new(), true).await;
    assert_eq!(out, b"read\n", "its input is empty, and ended");
    assert_eq!(ended, Ran::Exited(0), "and the command ended well");
}

// A run whose input came short is stopped and says why, never left
// to read an end its asker didn't say. Its pieces stop the moment it
// starts, so the stop most often reaches the shell before its trap
// is set and ends it there: what holds the input open against a
// command that outlasts its stop is the next case's to show.
#[tokio::test]
async fn input_that_stops_coming_before_its_end_is_said_stops_the_command_which_reads_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let read_its_end = dir.path().join("read-its-end");
    let mut words = sh(r#"trap "" TERM; cat > /dev/null; : > "$0""#);
    words.push(read_its_end.display().to_string());
    let (_, _, ended) = fed_all(words, b"some of it".to_vec(), false).await;
    assert_eq!(
        ended,
        Ran::Failed(
            "the run was stopped: its input stopped coming before its end was said".to_owned()
        ),
        "it is said stopped, and why"
    );
    assert!(
        !read_its_end.exists(),
        "the command read an end its asker never said"
    );
}

// `follow` keeps the input `feed` handed back until the command is
// gone. The command says a word once it ignores the signal that
// stops it, and its pieces stop only then, so it stands a whole
// grace with its input open: had that input been let go before the
// stop, `cat` would have read its end meanwhile and left the file
// that says so.
#[tokio::test]
async fn a_command_that_stands_a_grace_past_its_stop_reads_no_end_before_it_is_killed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let read_its_end = dir.path().join("read-its-end");
    let mut words = sh(r#"trap "" TERM; echo ready; cat > /dev/null; : > "$0""#);
    words.push(read_its_end.display().to_string());
    let (ran, mut said) = mpsc::channel(BACKLOG);
    let (feeder, pieces) = pieces();
    let folder = std::env::temp_dir();
    let told = (None, None);
    let run = here(
        words,
        folder,
        told,
        By::Person,
        (&[], true),
        Some(pieces),
        ran,
    );
    tokio::spawn(run);
    let some = feeder.send(Some(b"some of it".to_vec())).await;
    assert!(some.is_ok(), "a piece is taken while the run stands");
    let first = tokio::time::timeout(PATIENCE, said.recv()).await;
    let ready = match &first {
        Ok(Some(Ran::Out(piece))) => bytes(piece).ok(),
        _ => None,
    };
    assert_eq!(
        ready.as_deref(),
        Some(&b"ready\n"[..]),
        "it says it ignores the signal that stops it: {first:?}"
    );
    let stopped = tokio::time::Instant::now();
    drop(feeder);
    let ended = tokio::time::timeout(GRACE + PATIENCE, said.recv()).await;
    assert_eq!(
        ended,
        Ok(Some(Ran::Failed(UNSAID.to_owned()))),
        "it is said stopped, and why, once it is killed"
    );
    let stood = stopped.elapsed();
    assert!(
        stood >= GRACE.saturating_sub(Duration::from_secs(1)),
        "wanted it to stand a grace past its stop, its input open: it ended after {stood:?}"
    );
    assert!(
        !read_its_end.exists(),
        "the command read an end while it stood through its stop"
    );
}

// A `feed` that let go of the command's input as its pieces stopped
// coming would pass every other case, since each of them stops the
// command in the same breath as that input would close. Nothing
// stops this command: what `feed` hands back is all that keeps it
// from reading an end, and holding it is holding the writing end of
// the command's input, so no look for the file is made while it is
// held; the last look shows the command does leave the file once it
// is let go.
#[tokio::test]
async fn pieces_that_stop_short_hand_the_commands_input_back_open_so_it_reads_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let read_its_end = dir.path().join("read-its-end");
    let mut child = tokio::process::Command::new("/bin/sh")
        .args(["-c", r#"cat > /dev/null; : > "$0""#])
        .arg(&read_its_end)
        .stdin(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let (feeder, pieces) = pieces();
    let feeding = tokio::spawn(feed(child.stdin.take(), pieces));
    let some = feeder.send(Some(b"some of it".to_vec())).await;
    assert!(some.is_ok(), "a piece is taken while the feeding stands");
    drop(feeder);
    let short = tokio::time::timeout(PATIENCE, feeding)
        .await
        .expect("the feeding ends once its pieces stop coming")
        .expect("the feeding ran to its end");
    assert!(
        matches!(short, Err(Some(_))),
        "the command's input is handed back open: {short:?}"
    );
    drop(short);
    let ended = tokio::time::timeout(PATIENCE, child.wait())
        .await
        .expect("the command ends once its input is let go");
    assert!(
        read_its_end.exists(),
        "the command read its end only as what was handed back was let go: {ended:?}"
    );
}

#[tokio::test]
async fn a_command_that_reads_none_of_its_input_ends_as_it_would_have() {
    let input = input_of(1024 * 1024);
    let (out, _, ended) = fed_all(sh("exec 0<&-; echo unread; exit 3"), input, true).await;
    assert_eq!(out, b"unread\n", "what it said is handed on");
    assert_eq!(ended, Ran::Exited(3), "and its own end");
}

// The node's end of a link the other machine dialled answers a fed
// run that link's process can't carry in a few words of its own,
// knowing neither machine's name as its asker would say it; the
// node says them to the asker naming both. That process is run by
// whatever starts the dialling machine's link on the dialled one,
// which may run an older build than its node's: what mends it is
// that running a newer one, and a link that sees its build replaced
// ends by itself for its dialler to dial again, so the words say
// which act is whose and that asking again changes nothing before.
// Any other refusal of a link's is the asker's as it came.
#[test]
fn a_fed_run_for_a_link_an_older_build_runs_is_refused_saying_whose_act_mends_it() {
    assert_eq!(
        afar(FROM_AN_OLDER_LINK.to_owned(), ("kestrel", "skiff")),
        format!(
            "the link kestrel dialled to skiff is run on skiff by a build from before one fed \
             a run over a link another machine dialled, so nothing was started and none of \
             its input was sent: what mends it is what starts kestrel's link on skiff \
             running a build that feeds such a run, which is for whoever keeps skiff to \
             bring about; a link that sees its build replaced ends by itself and kestrel \
             dials again unasked, and where this is still answered then, kestrel dialling \
             skiff again is for whoever keeps kestrel; asking the run again changes nothing \
             until then: {}",
            crate::acts::TELLS
        ),
        "the words of a link an older build runs, each machine in its place"
    );
    assert_eq!(
        afar(
            "kestrel refused the run: no".to_owned(),
            ("kestrel", "skiff")
        ),
        "kestrel refused the run: no",
        "any other refusal is said as it came"
    );
}

// Two roads start a link's process on the dialled machine by no line
// of its authorized keys: a key that machine doesn't pin, and a
// provider's program. The node sees one hello on every road, so the
// words it makes for the asker send nobody to such a line. The
// case above holds those words whole and moves with each rewording
// of them; this one holds what a rewording may not bring back.
#[test]
fn a_fed_run_for_a_link_an_older_build_runs_is_refused_naming_no_key_line() {
    let said = afar(FROM_AN_OLDER_LINK.to_owned(), ("tern", "skiff"));
    for word in ["authorized", "key", "line of"] {
        assert!(
            !said.contains(word),
            "two roads start a link's process by no line of a machine's authorized keys, \
             so the words say {word:?} nowhere: {said}"
        );
    }
}

// A word of the feed this build doesn't know would change what the
// run is, so it is refused rather than read past: the ask fails to be
// read and nothing starts.
#[test]
fn a_fed_ask_that_says_a_word_this_build_does_not_know_is_not_read() {
    let read: Result<Fed, _> =
        serde_json::from_value(serde_json::json!({"command": ["cat"], "bytes": 1, "more": 1}));
    let why = read
        .expect_err("a word unknown here is no feed")
        .to_string();
    assert!(
        why.contains("unknown field `more`"),
        "the refusal names the word it doesn't know: {why}"
    );
}

/// The count of a run asked to be fed `bytes` bytes.
fn counted(bytes: u64) -> Counted {
    let fed = Fed {
        command: sh("cat"),
        bytes,
    };
    Counted::of(&fed).expect("under the most a run is fed")
}

/// A piece carrying `bytes`.
fn piece(bytes: &[u8]) -> Feed {
    Feed::Piece(base64::Engine::encode(&STANDARD, bytes))
}

#[test]
fn a_count_takes_each_piece_and_the_end_only_at_what_its_ask_said() {
    let mut count = counted(5);
    assert_eq!(count.said(), 5, "what its ask said");
    assert_eq!(
        count.takes(piece(b"abc")),
        Ok(Some(b"abc".to_vec())),
        "a piece short of the count"
    );
    assert_eq!(
        count.takes(piece(b"de")),
        Ok(Some(b"de".to_vec())),
        "the piece that reaches it"
    );
    assert_eq!(count.takes(Feed::End), Ok(None), "the end, at the count");
    assert_eq!(
        counted(0).takes(Feed::End),
        Ok(None),
        "nothing said, nothing sent"
    );
}

#[test]
fn an_end_said_short_of_the_count_stops_the_run() {
    let mut count = counted(5);
    let first = count.takes(piece(b"abc"));
    assert_eq!(first, Ok(Some(b"abc".to_vec())), "a piece short of it");
    assert_eq!(
        count.takes(Feed::End),
        Err(format!(
            "the run was stopped: its input was said to end at 3 bytes, short of the 5 its ask \
             said: {}",
            crate::acts::TELLS
        )),
        "an end said at three of five"
    );
}

#[test]
fn input_past_the_count_stops_the_run() {
    let mut count = counted(5);
    let first = count.takes(piece(b"abc"));
    assert_eq!(first, Ok(Some(b"abc".to_vec())), "a piece short of it");
    assert_eq!(
        count.takes(piece(b"def")),
        Err(format!(
            "the run was stopped: its input ran past the 5 bytes its ask said: {}",
            crate::acts::TELLS
        )),
        "a sixth byte of five"
    );
}

#[test]
fn a_piece_that_is_empty_too_long_or_no_base64_stops_the_run() {
    let most = u64::try_from(PIECE).expect("a piece's most") * 2;
    assert_eq!(
        counted(most).takes(piece(b"")),
        Err(format!(
            "the run was stopped: a piece of its input is 0 bytes, and one carries from 1 to \
             65536: {}",
            crate::acts::TELLS
        )),
        "a piece of nothing"
    );
    assert_eq!(
        counted(most).takes(piece(&vec![7; PIECE + 1])),
        Err(format!(
            "the run was stopped: a piece of its input is 65537 bytes, and one carries from 1 \
             to 65536: {}",
            crate::acts::TELLS
        )),
        "a piece one byte past the most"
    );
    assert_eq!(
        counted(most).takes(piece(&vec![7; PIECE])),
        Ok(Some(vec![7; PIECE])),
        "a whole piece is taken"
    );
    assert_eq!(
        counted(most).takes(Feed::Piece("not base64!".to_owned())),
        Err(format!(
            "the run was stopped: a piece of its input isn't base64: {}",
            crate::acts::TELLS
        )),
        "a piece that is no base64"
    );
}

#[test]
fn a_count_past_the_most_a_run_is_fed_is_refused_saying_the_most_in_bytes() {
    let fed = |bytes| Fed {
        command: sh("cat"),
        bytes,
    };
    assert_eq!(
        Counted::of(&fed(INPUT_MOST)).map(|count| count.said()),
        Ok(16_777_216),
        "the most itself is taken"
    );
    assert_eq!(
        Counted::of(&fed(20_000_000)).map(|count| count.said()),
        Err(format!(
            "its input is 20000000 bytes, and a run is fed 16777216 at most, so nothing was \
             started: {}",
            crate::acts::TELLS
        )),
        "a count past the most"
    );
}

/// A reader of `long` bytes that counts how many were read of it.
struct Read<'a> {
    left: u64,
    read: &'a mut u64,
}

impl io::Read for Read<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let most = usize::try_from(self.left).unwrap_or(usize::MAX);
        let read = into.len().min(most);
        into[..read].fill(7);
        self.left -= read as u64;
        *self.read += read as u64;
        Ok(read)
    }
}

// The asker reads its whole input before it asks, and stops a byte
// past the most, so an input without end is never read on.
#[test]
fn an_input_past_the_most_is_read_one_byte_past_it_and_refused() {
    let mut read = 0;
    let endless = Read {
        left: u64::MAX,
        read: &mut read,
    };
    let refused = whole(endless).expect("it is read");
    assert_eq!(
        refused,
        Err(
            "its input is past 16777216 bytes, and a run is fed 16777216 at most, so nothing \
             was asked and nothing started: feed it in runs of 16777216 bytes or fewer"
                .to_owned()
        ),
        "an input without end"
    );
    assert_eq!(read, INPUT_MOST + 1, "read to one byte past the most");
    let mut read = 0;
    let at_most = Read {
        left: INPUT_MOST,
        read: &mut read,
    };
    let taken = whole(at_most).expect("it is read");
    assert_eq!(
        taken.map(|all| all.len() as u64),
        Ok(INPUT_MOST),
        "the most itself is taken whole"
    );
}

#[test]
fn input_is_sent_in_pieces_each_a_line_under_the_most_a_line_is_read_to_then_its_end() {
    let input = input_of(PIECE * 2 + 5);
    let mut written = Vec::new();
    sent(&mut written, &input).expect("a vector takes it");
    let lines: Vec<&[u8]> = written.split_inclusive(|byte| *byte == b'\n').collect();
    let longest = lines.iter().map(|line| line.len()).max();
    assert!(
        longest.is_some_and(|longest| longest <= LINE_MOST),
        "no line is past {LINE_MOST}: {longest:?}"
    );
    let said: Vec<Feed> = lines
        .iter()
        .map(|line| serde_json::from_slice(line).expect("a feed"))
        .collect();
    let mut count = counted(input.len() as u64);
    let mut carried = Vec::new();
    for feed in &said[..said.len() - 1] {
        carried.extend(count.takes(feed.clone()).expect("a piece").expect("bytes"));
    }
    assert!(carried == input, "the pieces carry the input, in order");
    assert_eq!(said.len(), 4, "two whole pieces, the rest, and the end");
    assert_eq!(said.last(), Some(&Feed::End), "its end is said last");
    assert_eq!(
        String::from_utf8_lossy(lines[3]),
        "\"End\"\n",
        "as this line"
    );
    assert!(
        lines[0].starts_with(b"{\"Piece\":\""),
        "and a piece as this one"
    );
}

#[test]
fn a_fed_run_through_the_login_shell_keeps_its_input_aside_while_the_profile_is_read() {
    let launcher: Vec<String> = ["/nix/store/pi-fence/bin/pi-fence", "--kind", "strict", "--"]
        .map(str::to_owned)
        .to_vec();
    let command = sh("cat");
    let fed = words(
        launcher.clone(),
        "work",
        None,
        (command.clone(), true),
        Shell::Login,
    );
    let mut login = crate::hold::start::login_run("work", None);
    login[2].insert_str(0, "exec <&3 3<&-; ");
    let mut said = launcher.clone();
    said.extend(
        [
            "/bin/sh",
            "-c",
            r#"exec 3<&0 </dev/null; exec "$@""#,
            "mycelium",
        ]
        .map(str::to_owned),
    );
    said.extend(login);
    said.extend(command.clone());
    assert_eq!(
        fed, said,
        "after the fence's words, a plain shell that sets the input aside, and the login \
         shell's script takes it back first"
    );
    let unfed = words(
        launcher.clone(),
        "work",
        None,
        (command.clone(), false),
        Shell::Login,
    );
    assert_eq!(
        unfed,
        crate::run::words(
            launcher.clone(),
            "work",
            None,
            command.clone(),
            Shell::Login
        ),
        "a run that isn't fed runs by the words it always did"
    );
    let home = Path::new("/home/kestrel");
    let plain = Shell::Plain { home };
    assert_eq!(
        words(
            launcher.clone(),
            "work",
            None,
            (command.clone(), true),
            plain
        ),
        crate::run::words(launcher, "work", None, command, plain),
        "and a shell that reads no profile is handed the input as it is"
    );
}

// The profile never sees the bytes. Each file a login
// shell may read as its profile takes all of its standard input, as
// one that asks a question would: with the input left there, the
// profile would have it and the command nothing.
#[tokio::test]
async fn a_profile_the_login_shell_reads_takes_none_of_a_fed_runs_input() {
    let home = tempfile::tempdir().expect("a home");
    for profile in [".profile", ".bash_profile", ".zprofile"] {
        std::fs::write(home.path().join(profile), "cat > \"$HOME/profile-read\"\n")
            .expect("a profile is written");
    }
    // As a launcher stands ahead of the shells: here it only names the
    // home whose profile is read.
    let mut launcher = sh(r#"HOME="$0"; export HOME; unset ZDOTDIR ENV; exec "$@""#);
    launcher.push(home.path().display().to_string());
    let input = input_of(PIECE + 9);
    let words = words(launcher, "work", None, (sh("cat"), true), Shell::Login);
    let (out, err, ended) = fed_all(words, input.clone(), true).await;
    let err = String::from_utf8_lossy(&err);
    assert_eq!(ended, Ran::Exited(0), "the command ended: {err}");
    let read = std::fs::read(home.path().join("profile-read"));
    assert_eq!(
        read.as_deref().map_err(ToString::to_string),
        Ok(&[][..]),
        "the profile was read, and read nothing: {err}"
    );
    assert!(out == input, "and the command read all of it: {err}");
}

// A record ends with the count of its input as its last line is
// written, and what takes the pieces may still stand then: its
// asker let go, and the step or the link hears of it a turn later.
// A piece taken in that turn would be fed and in no count, so once
// the record has the count, what waits is handed to nobody.
#[tokio::test]
async fn a_piece_that_waits_as_a_record_takes_the_count_is_handed_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("runs.jsonl");
    let (_says, feeder, mut pieces, heard) = recorded(&file);
    let waits = feeder.send(Some(b"abcd".to_vec())).await;
    waits.expect("a piece waits to be taken");
    // Its asker lets go, so the record ends with the piece waiting.
    drop(heard);
    let line = kept_line(&file).await;
    assert_eq!(line["input"], 0, "no piece was taken yet: {line}");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the piece that waited is handed to nobody, the record having counted without it"
    );
}

/// What [`recorded`] makes of a fed run: what keeps it from ending,
/// the two ends of its input, and what its asker hears.
type Recorded = (
    mpsc::Sender<Ran>,
    mpsc::Sender<Option<Vec<u8>>>,
    Pieces,
    mpsc::Receiver<Ran>,
);

/// A fed run that says nothing, its record kept at `file`, whose
/// asker's letting go ends the record.
fn recorded(file: &Path) -> Recorded {
    let (feeder, pieces) = pieces();
    let (says, said) = mpsc::channel(1);
    let record = ("r1".to_owned(), Some(pieces.taken()));
    let heard = crate::run::journaled(file.to_owned(), record, said);
    (says, feeder, pieces, heard)
}

/// The one line of the record at `file`, once it is written whole.
async fn kept_line(file: &Path) -> serde_json::Value {
    let written = async {
        loop {
            match std::fs::read_to_string(file) {
                Ok(line) if line.ends_with('\n') => break line,
                _ => tokio::time::sleep(Duration::from_millis(5)).await,
            }
        }
    };
    let written = tokio::time::timeout(PATIENCE, written).await;
    let written = written.expect("the record ends once its asker let go");
    serde_json::from_str(&written).expect("a line of JSON")
}

// The record's count is of every byte taken before it. Past the
// mark it lays on that count a piece and the input's end are each
// handed to nobody, whatever was taken before it, and the count
// asked again says the same bytes, the mark none of them.
#[tokio::test]
async fn a_record_counts_what_was_taken_before_it_and_hands_on_no_piece_or_end_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("runs.jsonl");
    let (_says, feeder, mut pieces, heard) = recorded(&file);
    let first = feeder.send(Some(b"abcd".to_vec())).await;
    first.expect("a piece waits to be taken");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(Some(Some(b"abcd".to_vec()))),
        "a piece that comes before the record ends is taken"
    );
    // Its asker lets go, so the record ends with four bytes taken.
    drop(heard);
    let line = kept_line(&file).await;
    assert_eq!(
        line["input"], 4,
        "the four bytes taken before the record ended: {line}"
    );
    for (late, what) in [
        (Some(b"efgh".to_vec()), "a piece"),
        (None, "the input's end"),
    ] {
        // What is held is that nobody is handed it, whether or not the
        // feeder's end still takes it.
        let _ = feeder.send(late).await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, pieces.recv()).await,
            Ok(None),
            "{what} that comes once the record has the count is handed to nobody"
        );
    }
    assert_eq!(
        pieces.taken().ended(),
        4,
        "asked again, the count says the same four bytes and none of its mark"
    );
}

// Whoever feeds a run hands on a piece only where the feed can hold
// one, and a feed that took each piece to hand it to nobody would
// have it send its whole input into nothing. So the first piece
// refused the count shuts the feed: the send after it fails, which
// is how a feeder hears that its run takes no more.
#[tokio::test]
async fn a_piece_refused_the_count_shuts_the_feed_so_the_send_after_it_fails() {
    let (feeder, mut pieces) = pieces();
    let taken = pieces.taken();
    assert_eq!(taken.ended(), 0, "the record takes the count, at nothing");
    let waits = feeder.send(Some(b"abcd".to_vec())).await;
    waits.expect("the feed holds one piece until one is refused");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the piece that comes once the record has the count is handed to nobody"
    );
    let after = tokio::time::timeout(PATIENCE, feeder.send(Some(b"efgh".to_vec()))).await;
    assert!(
        matches!(after, Ok(Err(_))),
        "wanted the send after a refused piece to fail, the feed shut: {after:?}"
    );
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "and nothing more comes of a feed that is shut"
    );
}

// The count is of what the step took for the command, read by it or
// not: this command shuts its input and has ended before a piece
// comes, so every write to it fails, and each piece the step takes
// is counted all the same.
#[tokio::test]
async fn pieces_a_command_never_read_are_counted_as_its_step_takes_them() {
    let mut child = tokio::process::Command::new("/bin/sh")
        .args(["-c", "exec 0<&-; exit 3"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let input = child.stdin.take();
    let ended = tokio::time::timeout(PATIENCE, child.wait()).await;
    let ended = ended.expect("the command ends, reading nothing");
    assert_eq!(
        ended.ok().and_then(|ended| ended.code()),
        Some(3),
        "it ended as it would have, before any piece came"
    );
    let (feeder, pieces) = pieces();
    let taken = pieces.taken();
    let feeding = tokio::spawn(feed(input, pieces));
    let whole = input_of(3 * PIECE);
    for piece in whole.chunks(PIECE) {
        let went = tokio::time::timeout(PATIENCE, feeder.send(Some(piece.to_vec()))).await;
        assert!(
            matches!(went, Ok(Ok(()))),
            "wanted the step to take a piece the command never reads: {went:?}"
        );
    }
    let end = tokio::time::timeout(PATIENCE, feeder.send(None)).await;
    assert!(matches!(end, Ok(Ok(()))), "and the end of them: {end:?}");
    let fed = tokio::time::timeout(PATIENCE, feeding)
        .await
        .expect("the feeding ends once its input ended")
        .expect("the feeding ran to its end");
    assert!(fed.is_ok(), "it ends as fed whole: {fed:?}");
    assert_eq!(
        taken.ended(),
        whole.len() as u64,
        "wanted every byte the step took counted, the command having read none"
    );
}
