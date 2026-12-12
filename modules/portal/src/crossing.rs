//! A picture Joel copied, carried to the machine a cell's session
//! runs on. pi pastes a picture by writing it to a file beside
//! itself and typing the file's path, which over a cell on another
//! machine has no picture to write: the clipboard is here (Joel,
//! as passed on 2026-12-12: "I cannot paste in screenshots, ctrl-v
//! does nothing. we need this to work regardless of where the cell
//! is"). So the portal, which read the picture here (clipboard.rs),
//! puts the file where pi would have, and the window types its path
//! (pasting.rs).
//!
//! It crosses by the node's own `mycelium run`, a few short runs of
//! `sh` on that machine, each with a script this file holds and its
//! values as the script's arguments, never written into it (the
//! node hands a run's words to the login shell as arguments too,
//! and that shell runs them as they are). The
//! first makes the session's folder under [`TOP`], his account's
//! alone, and names the picture. Then it goes as base64 text in
//! pieces, each one argument of one run, [`AT_ONCE`] runs at a
//! time. The last joins them, writes the file, and says its
//! SHA-256; the path is given only where that is the sum of what
//! was sent, and the file is removed where it isn't. A piece is
//! [`PIECE`] bytes of text since the runs are asked at the socket
//! of the node this portal reads its cells from, his own machine's,
//! which holds a command to no length: what bounds it is the longest
//! one argument the far machine's kernel takes, 131,072 bytes.
//!
//! One carrier does all of it ([`carried`]), so the day the node
//! carries a run's input the pieces give way to one run and nothing
//! else moves. It is asked once and never again by itself, and is
//! given [`WHOLE`] for all of it. What the far end says is shown on
//! one line, with what the terminal keeps left out. Why a picture
//! didn't cross is said in few words and names no machine, since
//! the row it is said on leaves out a why it has no room for; what
//! he could do next follows a `; `, which that row sheds first.
//!
//! The file lies in the session's own folder there until the
//! session's end removes that (the harness's part); till then an
//! account that reads that machine's `/tmp` folder of his reads it.
//! That machine needs `find`, `base64`, `wc` and `sha256sum` on the
//! path his login shell gives a run.

use std::process::{Command, Output};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use terminal_kit::layout::one_line;

use crate::clipboard::{Held, Read};
use crate::reach::Reach;
use crate::shell::{self, Unanswered};

mod sum;

/// The node's own command, as Joel's machines have it on their path.
const MYCELIUM: &str = "mycelium";

/// The folder on a session's machine that holds a folder for each
/// session's pasted pictures, as the harness names it.
const TOP: &str = "/tmp/pi-pasted";

/// The folder each run is asked to run in there.
const FOLDER: &str = "/tmp";

/// How much base64 text one run carries as one argument: under the
/// longest argument Linux takes (131,072 bytes) with room for the
/// script it is handed beside, and a whole count of base64's fours.
const PIECE: usize = 96 * 1024;

/// How many pieces are on their way at once.
const AT_ONCE: usize = 8;

/// How long a picture has to cross, all its runs together.
const WHOLE: Duration = Duration::from_secs(15);

/// How long the run that removes what a failed crossing left has.
const CLEARS: Duration = Duration::from_secs(5);

/// The most read of what one run says: a name, or a sum.
const SAYS: usize = 64 * 1024;

/// Makes the session's folder under the top one, each his account's
/// alone, and a folder for the pieces, and says the name the picture
/// goes by. `$1` is the top folder and `$2` the session's. What it
/// makes it sets to his alone by name, since a folder made where
/// its parent hands down rights of its own is made with those.
const FIRST: &str = r#"set -eu
umask 077
for folder in "$1" "$1/$2"; do
  if [ ! -L "$folder" ] && [ ! -e "$folder" ]; then
    mkdir "$folder"
    chmod 700 "$folder"
  fi
  if [ -L "$folder" ] || [ ! -d "$folder" ] || [ ! -O "$folder" ]; then
    echo "$folder is a link, or isn't this account's" >&2
    exit 77
  fi
  if [ -n "$(find "$folder" -prune \( -perm -020 -o -perm -002 \))" ]; then
    echo "$folder can be written by others" >&2
    exit 77
  fi
done
id=$(cat /proc/sys/kernel/random/uuid 2>/dev/null || uuidgen)
mkdir "$1/$2/.parts-$id"
chmod 700 "$1/$2/.parts-$id"
echo "$id"
"#;

/// Writes one piece, `$5`, as the file `$4` among the pieces of the
/// picture `$3`, and never over one that is there.
const PIECES: &str = r#"set -eu
umask 077
set -C
printf %s "$5" > "$1/$2/.parts-$3/$4"
"#;

/// Joins the `$4` pieces of the picture `$3` in their order, writes
/// what they spell as its file, never over one that is there, takes
/// the pieces away, and says the file's sum. `$5` is how a file of
/// its kind ends. The pieces are joined in a pipe and never in a
/// file among them: a program of his account there can plant a
/// link at any name in that folder, and an append follows one. A
/// piece that can't be read is told by the sum, not by the loop.
const LAST: &str = r#"set -eu
umask 077
set -C
parts=$1/$2/.parts-$3
file=$1/$2/pi-clipboard-$3.$5
at=0
while [ "$at" -lt "$4" ]; do
  cat "$parts/$at"
  at=$((at + 1))
done | base64 -d > "$file"
chmod 600 "$file"
rm -r "$parts"
sha256sum < "$file"
"#;

/// Removes the pieces of the picture `$3` and its file.
const REMOVES: &str = r#"rm -rf "$1/$2/.parts-$3" "$1/$2/pi-clipboard-$3.$4"
"#;

/// How a why ends, after a `; `, so that none leaves him to guess
/// what to press: the key that sends the picture once more, where
/// that may yet carry it, or that no key of his mends it. The line
/// says what follows the last `; ` as a part of its own.
pub const AGAIN: &str = "Ctrl+V sends it again";
pub const UNMENDED: &str = "nothing you do here mends it";

/// What is said of a picture whose sum there isn't that of what
/// was sent, once it is removed; and where it couldn't be.
const BROKEN: &str = "the picture arrived broken";
const LEFT: &str = "the picture arrived broken and couldn't be removed there";

/// A picture to carry to a cell's machine.
#[derive(Debug, PartialEq, Eq)]
pub struct Ask {
    /// The cell he pressed Ctrl+V over.
    pub address: String,
    /// Its session's id, which names the picture's folder there.
    pub session: String,
    /// The machine its session runs on, as the node names it.
    pub machine: String,
    /// How a file of the picture's kind ends.
    pub ends: &'static str,
    pub bytes: Vec<u8>,
}

/// Why a run gave nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Unrun {
    /// It hadn't ended in the time it had.
    Late,
    /// It gave no word of its own to pass on, and why in this
    /// program's, ended as a why is: the node's command couldn't be
    /// run here, or its run ended badly and said nothing.
    Here(String),
    /// It ended badly, and what it said of why, on one line:
    /// another's words, the node's or the far shell's.
    Said(String),
}

/// What runs the node's command with the words after its name,
/// given so long, and gives what it printed.
pub type Runs = Box<dyn Fn(&[String], Duration) -> Result<String, Unrun> + Send + Sync>;

/// Runs the node's own command.
///
/// # Errors
///
/// Why it printed nothing to read: it couldn't be run, hadn't ended
/// `within` its time, or ended badly.
pub fn ran(words: &[String], within: Duration) -> Result<String, Unrun> {
    let mut node = Command::new(MYCELIUM);
    node.args(words);
    said(shell::bounded(node, within, SAYS))
}

/// What a run printed where it ended well, and why not otherwise:
/// the first line it said of why, as the line may show it.
fn said(ended: Result<Output, Unanswered>) -> Result<String, Unrun> {
    let ended = match ended {
        Ok(ended) => ended,
        Err(Unanswered::Late) => return Err(Unrun::Late),
        Err(Unanswered::Unrun(why)) => {
            let why = format!("{MYCELIUM} couldn't be run: {why}; {UNMENDED}");
            return Err(Unrun::Here(why));
        }
    };
    if ended.status.success() {
        return Ok(String::from_utf8_lossy(&ended.stdout).into_owned());
    }
    let erred = String::from_utf8_lossy(&ended.stderr);
    let lines = erred.lines().map(|line| one_line(line).trim().to_owned());
    let why = lines.into_iter().find(|line| !line.is_empty());
    // A run that said nothing may have ended for a reason that is
    // gone by the next, so the key is named rather than given up on.
    Err(why.map_or_else(
        || {
            let code = ended.status.code();
            Unrun::Here(code.map_or_else(
                || format!("its run was ended by a signal; {AGAIN}"),
                |code| format!("its run ended with {code} and said nothing of why; {AGAIN}"),
            ))
        },
        Unrun::Said,
    ))
}

/// Starts the thread that carries each picture sent it, in the
/// order sent, by runs asked of the node a window's cells are read
/// from, and says what each came to as a read of the clipboard for
/// its cell: the path the picture lies at there, as words to paste,
/// or why it isn't there.
pub fn sending(reach: Reach, runs: Runs, heard: impl Fn(Read) + Send + 'static) -> Sender<Ask> {
    let (said, all) = mpsc::channel::<Ask>();
    thread::spawn(move || {
        for ask in all {
            let road = Road {
                runs: &runs,
                reach: &reach,
                machine: &ask.machine,
                top: TOP,
                until: Instant::now() + WHOLE,
            };
            let held = carried(&road, &ask.session, ask.ends, &ask.bytes).map(Held::Words);
            let address = ask.address;
            heard(Read { address, held });
        }
    });
    said
}

/// The road one picture takes: who runs each step, on which machine
/// of which node, under which folder there, and by when.
struct Road<'a> {
    runs: &'a Runs,
    reach: &'a Reach,
    machine: &'a str,
    top: &'a str,
    until: Instant,
}

impl Road<'_> {
    /// Runs `script` on the machine with `values` as its arguments,
    /// in what is left of the road's time.
    fn run(&self, script: &str, values: &[&str]) -> Result<String, Unrun> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Unrun::Late);
        }
        let need = format!("machine={}", self.machine);
        let socket = self.reach.socket.as_deref();
        let socket = socket.map(|socket| ["--socket", socket]);
        let realm = self.reach.node.realm.as_deref();
        let realm = realm.map(|realm| ["--realm", realm]);
        let node = socket.into_iter().chain(realm).flatten();
        let run = ["run", "--need", &need, "--folder", FOLDER, "--"];
        let shell = ["sh", "-c", script, "sh"];
        let words = node.chain(run).chain(shell).chain(values.iter().copied());
        let words: Vec<String> = words.map(str::to_owned).collect();
        (self.runs)(&words, left)
    }

    /// Sends each piece as a run of its own, [`AT_ONCE`] at a time,
    /// and no more of them once one has failed.
    fn pieces(&self, session: &str, id: &str, pieces: &[String]) -> Result<(), Unrun> {
        let next = AtomicUsize::new(0);
        let failed = Mutex::new(None);
        let stopped = || failed.lock().map_or(true, |failed| failed.is_some());
        let sends = || {
            while !stopped() {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(piece) = pieces.get(at) else { break };
                let values = [self.top, session, id, &at.to_string(), piece];
                if let (Err(why), Ok(mut failed)) = (self.run(PIECES, &values), failed.lock()) {
                    failed.get_or_insert(why);
                }
            }
        };
        thread::scope(|scope| {
            for _ in 0..AT_ONCE.min(pieces.len()) {
                scope.spawn(sends);
            }
        });
        let failed = failed.into_inner().unwrap_or(Some(Unrun::Late));
        failed.map_or(Ok(()), Err)
    }

    /// Sends the picture named `id` there and has it joined, and
    /// says whether what lies there is what was sent: its sum
    /// there is that of `bytes`.
    fn sent(&self, session: &str, id: &str, ends: &str, bytes: &[u8]) -> Result<bool, Unrun> {
        let pieces = bytes.chunks(PIECE / 4 * 3);
        let pieces: Vec<String> = pieces.map(|piece| STANDARD.encode(piece)).collect();
        self.pieces(session, id, &pieces)?;
        let count = pieces.len().to_string();
        let said = self.run(LAST, &[self.top, session, id, &count, ends])?;
        // As `sha256sum` says one: the sum, then the file's name.
        let summed = said.split_whitespace().next();
        Ok(summed == Some(sum::sha256(bytes).as_str()))
    }

    /// Removes what a crossing that failed left there, in a time of
    /// its own, and says whether it did.
    fn cleared(&self, session: &str, id: &str, ends: &str) -> bool {
        let until = Instant::now() + CLEARS;
        let road = Road { until, ..*self };
        road.run(REMOVES, &[self.top, session, id, ends]).is_ok()
    }
}

/// Why a picture isn't on its cell's machine, for the line.
fn unsent(why: Unrun) -> String {
    match why {
        Unrun::Late => format!("the picture wasn't taken in {} s; {AGAIN}", WHOLE.as_secs()),
        Unrun::Here(why) => why,
        // Another's words are quoted, so a call they name isn't
        // read as one of this program's; and a machine that said
        // no says it again to the same key.
        Unrun::Said(why) => format!("its machine refused it: \"{why}\"; {UNMENDED}"),
    }
}

/// Whether `id` can name a folder under the top one: letters,
/// figures and dashes, as the harness mints a session's id.
fn names_a_folder(id: &str) -> bool {
    let plain = |letter: u8| letter.is_ascii_alphanumeric() || letter == b'-';
    !id.is_empty() && id.len() <= 128 && id.bytes().all(plain)
}

/// Whether `id` is shaped as the kernel says a random uuid.
fn minted(id: &str) -> bool {
    let plain = |letter: u8| letter.is_ascii_hexdigit() || letter == b'-';
    id.len() == 36 && id.bytes().all(plain)
}

/// Carries a picture to the machine a road leads to, into the
/// folder of `session` there, and gives the path it lies at.
///
/// # Errors
///
/// Why it isn't there, in words for the line: the session's id
/// names no folder, a run couldn't be made, was late or was
/// refused there, or what arrived wasn't what was sent.
fn carried(road: &Road, session: &str, ends: &str, bytes: &[u8]) -> Result<String, String> {
    if !names_a_folder(session) {
        let why = "its session's id is none a folder can be named by";
        return Err(format!("{why}; {UNMENDED}"));
    }
    let named = road.run(FIRST, &[road.top, session]);
    let named = named.map_err(unsent)?;
    let id = named.trim();
    if !minted(id) {
        let why = "its machine named the picture by no uuid";
        return Err(format!("{why}; {UNMENDED}"));
    }
    match road.sent(session, id, ends, bytes) {
        Ok(true) => Ok(format!("{}/{session}/pi-clipboard-{id}.{ends}", road.top)),
        Ok(false) if road.cleared(session, id, ends) => Err(format!("{BROKEN}; {AGAIN}")),
        Ok(false) => Err(format!("{LEFT}; {AGAIN}")),
        Err(why) => {
            road.cleared(session, id, ends);
            Err(unsent(why))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;
    use std::sync::Arc;

    use test_pace::Timed;

    use super::*;
    use crate::node::Node;
    use crate::wrote::Folder;

    /// Each run's words, as the node's command would be handed them.
    type Asked = Arc<Mutex<Vec<Vec<String>>>>;

    /// A runner that keeps each run's words and runs here what
    /// follows their `--`, as the far machine's shell would, once
    /// `turned` has had its way with what is run.
    fn here(asked: &Asked, turned: fn(&mut Vec<String>)) -> Runs {
        let asked = Arc::clone(asked);
        Box::new(move |words, within| {
            asked.lock().expect("the words").push(words.to_vec());
            let after = words.iter().position(|word| word == "--");
            let mut run = words[after.expect("a run") + 1..].to_vec();
            turned(&mut run);
            let mut shell = Command::new(&run[0]);
            shell.args(&run[1..]);
            said(shell::bounded(shell, within, SAYS))
        })
    }

    const SOON: Duration = Duration::from_secs(60);

    /// A node the portal was given neither a realm nor a socket for.
    fn unnamed() -> Reach {
        let (socket, realm) = ("/run/nowhere".into(), None);
        Reach {
            node: Node { socket, realm },
            socket: None,
        }
    }

    /// A road to `kestrel` under a top folder of a test's own.
    fn road<'a>(runs: &'a Runs, reach: &'a Reach, top: &'a Path, within: Duration) -> Road<'a> {
        Road {
            runs,
            reach,
            machine: "kestrel",
            top: top.to_str().expect("a path in words"),
            until: Instant::now() + within,
        }
    }

    /// A picture `long` bytes long that opens as a png does, no two
    /// of its pieces alike.
    fn picture(long: usize) -> Vec<u8> {
        let rest = (0..long).map(|at| u8::try_from(at * 7 % 251).expect("a byte"));
        b"\x89PNG\r\n\x1a\n".iter().copied().chain(rest).collect()
    }

    /// Who may read, write and enter `of`.
    fn mode(of: &Path) -> u32 {
        fs::metadata(of).expect("it is there").permissions().mode() & 0o777
    }

    #[test]
    fn a_picture_is_carried_in_pieces_and_lies_whole_in_its_session_s_folder() {
        let folder = Folder::of("crossing-carried");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        let runs = here(&asked, |_| ());
        let mut node = unnamed();
        node.node.realm = Some("work".to_owned());
        node.socket = Some("/run/somewhere".to_owned());
        // Ten pieces and part of an eleventh, so that their order
        // isn't the order their names sort in.
        let bytes = picture(PIECE / 4 * 3 * 10 + 1_000);
        let road = road(&runs, &node, &top, SOON);
        let path = carried(&road, "s-1", "png", &bytes).expect("it crossed");
        let lies = Path::new(&path);
        assert_eq!(
            fs::read(lies).expect("the picture"),
            bytes,
            "what lies there"
        );
        // It lies where pi would have put it, named as pi names one.
        let session = top.join("s-1");
        assert_eq!(lies.parent(), Some(session.as_path()), "its folder");
        let name = lies
            .file_name()
            .and_then(|name| name.to_str())
            .expect("a name");
        let id = name
            .strip_prefix("pi-clipboard-")
            .and_then(|id| id.strip_suffix(".png"));
        assert!(id.is_some_and(minted), "it is named {name}");
        // His alone, each of them, and the pieces are gone.
        assert_eq!(
            (mode(&top), mode(&session), mode(lies)),
            (0o700, 0o700, 0o600),
            "who may read them"
        );
        let left: Vec<_> = fs::read_dir(&session).expect("the folder").collect();
        assert_eq!(left.len(), 1, "more than the picture is left: {left:?}");
        // Each step was one run on the cell's machine, asked of the
        // node the portal was given, its values after the script.
        let asked = asked.lock().expect("the words").clone();
        assert_eq!(asked.len(), 13, "a first, eleven pieces and a last");
        let before = [
            "--socket",
            "/run/somewhere",
            "--realm",
            "work",
            "run",
            "--need",
            "machine=kestrel",
            "--folder",
            "/tmp",
            "--",
            "sh",
            "-c",
        ];
        for run in &asked {
            assert_eq!(run[..12], before, "how a run is asked");
            assert_eq!(run[13], "sh", "what the script is named");
            let most = run.iter().map(String::len).max();
            assert!(most <= Some(PIECE), "an argument of {most:?} bytes");
        }
        let scripts: Vec<&str> = asked.iter().map(|run| run[12].as_str()).collect();
        assert_eq!(scripts[0], FIRST, "the first run");
        assert_eq!(scripts[1..12], [PIECES; 11], "the pieces");
        assert_eq!(scripts[12], LAST, "the last run");
        // A second picture of the session goes beside the first.
        let again = carried(&road, "s-1", "jpg", b"\xff\xd8\xffrest").expect("it crossed");
        assert_ne!(again, path, "two pictures under one name");
        assert_eq!(
            fs::read(&again).expect("it"),
            b"\xff\xd8\xffrest",
            "the second"
        );
        assert_eq!(fs::read(lies).expect("it"), bytes, "the first, since");
    }

    #[test]
    fn a_picture_that_arrives_as_another_is_removed_and_no_path_is_given() {
        let folder = Folder::of("crossing-turned");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        // The far end writes a piece other than the one it was sent.
        let runs = here(&asked, |run| {
            if run[2] == PIECES && run[7] == "1" {
                run[8] = "AAAA".to_owned();
            }
        });
        let node = unnamed();
        let road = road(&runs, &node, &top, SOON);
        let bytes = picture(PIECE * 2);
        let broken = "the picture arrived broken; Ctrl+V sends it again";
        assert_eq!(carried(&road, "s1", "png", &bytes), Err(broken.to_owned()));
        let left: Vec<_> = fs::read_dir(top.join("s1")).expect("the folder").collect();
        assert!(left.is_empty(), "what arrived is left there: {left:?}");
        // One that couldn't be removed there is said to lie there.
        let stays = here(&asked, |run| match run[2].as_str() {
            PIECES if run[7] == "1" => run[8] = "AAAA".to_owned(),
            REMOVES => run[2] = "exit 1".to_owned(),
            _ => (),
        });
        let road = self::road(&stays, &node, &top, SOON);
        let lies = "the picture arrived broken and couldn't be removed there";
        assert_eq!(
            carried(&road, "s1", "png", &bytes),
            Err(format!("{lies}; Ctrl+V sends it again"))
        );
        // With no realm or socket given, a run names neither.
        let asked = asked.lock().expect("the words");
        assert_eq!(asked[0][..2], ["run", "--need"], "how a run is asked");
        assert_eq!(asked.last().expect("a run")[8], REMOVES, "the last run");
    }

    #[test]
    fn a_link_planted_among_the_pieces_is_written_through_to_nowhere() {
        let folder = Folder::of("crossing-planted");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        // A program of his account there plants a link where the
        // pieces might be joined, to a file it can't write itself.
        let runs = here(&asked, |run| {
            if run[2] == LAST {
                let parts = format!("{}/{}/.parts-{}", run[4], run[5], run[6]);
                let elsewhere = format!("{}/../elsewhere", run[4]);
                symlink(elsewhere, format!("{parts}/whole")).expect("a link");
            }
        });
        let node = unnamed();
        let road = road(&runs, &node, &top, SOON);
        let bytes = picture(PIECE * 2);
        let lies = carried(&road, "s1", "png", &bytes).expect("it crossed");
        assert_eq!(fs::read(lies).expect("it"), bytes, "what lies there");
        let elsewhere = folder.0.join("elsewhere");
        assert!(!elsewhere.exists(), "the link was written through");
    }

    #[test]
    fn a_piece_the_far_end_refuses_ends_the_crossing_and_what_it_left_is_removed() {
        let folder = Folder::of("crossing-refused");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        // The far end has no room for the second piece.
        let runs = here(&asked, |run| {
            if run[2] == PIECES && run[7] == "1" {
                run[2] = "echo no room is left >&2; exit 1".to_owned();
            }
        });
        let node = unnamed();
        let road = road(&runs, &node, &top, SOON);
        let refused = carried(&road, "s1", "png", &picture(PIECE * 2));
        let said = "its machine refused it: \"no room is left\"; nothing you do here mends it";
        assert_eq!(refused, Err(said.to_owned()));
        let left: Vec<_> = fs::read_dir(top.join("s1")).expect("the folder").collect();
        assert!(left.is_empty(), "its pieces are left there: {left:?}");
        let asked = asked.lock().expect("the words");
        let joined = asked.iter().any(|run| run[8] == LAST);
        assert!(!joined, "a picture short of a piece was joined");
    }

    #[test]
    fn a_piece_or_a_picture_is_never_written_over_one_that_is_there() {
        let folder = Folder::of("crossing-over");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        let runs = here(&asked, |_| ());
        let node = unnamed();
        let road = road(&runs, &node, &top, SOON);
        let top = top.to_str().expect("a path in words");
        let id = road.run(FIRST, &[top, "s1"]).expect("it is named");
        let id = id.trim();
        let piece = |text: &str| road.run(PIECES, &[top, "s1", id, "0", text]);
        assert_eq!(piece("QUJD"), Ok(String::new()), "the piece");
        let twice = piece("REVG").expect_err("it was written twice");
        assert!(matches!(twice, Unrun::Said(_)), "{twice:?}");
        // A file of the picture's name, however it came there, is
        // left as it is, and the run says it wrote none.
        let lies = format!("{top}/s1/pi-clipboard-{id}.png");
        fs::write(&lies, "another's").expect("a file");
        let over = road.run(LAST, &[top, "s1", id, "1", "png"]);
        let over = over.expect_err("it was written over");
        assert!(matches!(over, Unrun::Said(_)), "{over:?}");
        assert_eq!(
            fs::read(&lies).expect("it"),
            b"another's",
            "what lies there"
        );
    }

    #[test]
    fn a_folder_that_is_a_link_or_another_s_to_write_is_refused_in_the_far_end_s_words() {
        let folder = Folder::of("crossing-linked");
        let (top, elsewhere) = (folder.0.join("pi-pasted"), folder.0.join("elsewhere"));
        fs::create_dir(&elsewhere).expect("a folder");
        let asked = Asked::default();
        let runs = here(&asked, |_| ());
        let node = unnamed();
        let refused = |top: &Path| {
            let road = road(&runs, &node, top, SOON);
            carried(&road, "s1", "png", &picture(100)).expect_err("it was taken")
        };
        // The top folder is a link to another.
        symlink(&elsewhere, &top).expect("a link");
        let linked = refused(&top);
        let said = format!(
            "its machine refused it: \"{} is a link, or isn't this account's\"; \
             nothing you do here mends it",
            top.display()
        );
        assert_eq!(linked, said, "a top folder that is a link");
        // The session's own is one.
        fs::remove_file(&top).expect("the link goes");
        fs::create_dir(&top).expect("a folder");
        fs::set_permissions(&top, fs::Permissions::from_mode(0o700)).expect("its mode");
        symlink(&elsewhere, top.join("s1")).expect("a link");
        assert!(
            refused(&top).contains("s1 is a link, or isn't this account's"),
            "the session's"
        );
        let through: Vec<_> = fs::read_dir(&elsewhere).expect("the folder").collect();
        assert!(through.is_empty(), "written through a link: {through:?}");
        // One his group may write in, or any account, is no place
        // for it.
        fs::remove_file(top.join("s1")).expect("the link goes");
        for mode in [0o720, 0o702] {
            fs::set_permissions(&top, fs::Permissions::from_mode(mode)).expect("its mode");
            let open = refused(&top);
            assert!(
                open.contains("pi-pasted can be written by others\"; "),
                "{mode:o}: {open}"
            );
        }
    }

    #[test]
    fn a_far_end_that_never_answers_is_given_up_on_in_the_road_s_time() {
        let folder = Folder::of("crossing-late");
        let top = folder.0.join("pi-pasted");
        let asked = Asked::default();
        // Every run sleeps in the script's place.
        let runs = here(&asked, |run| run[2] = "sleep 30".to_owned());
        let node = unnamed();
        let road = road(&runs, &node, &top, Duration::from_millis(300));
        // Each run has what is left of the road's time, which a
        // run given a whole crossing's would outlast.
        let started = Timed::start().short_of(WHOLE);
        assert_eq!(
            carried(&road, "s1", "png", &picture(100)),
            Err("the picture wasn't taken in 15 s; Ctrl+V sends it again".to_owned())
        );
        let soon = Duration::from_secs(5);
        assert!(
            started.within(soon),
            "a far end that never answers was waited on: it {}",
            started.said(soon)
        );
        assert_eq!(
            asked.lock().expect("the words").len(),
            1,
            "it was asked again"
        );
    }

    #[test]
    fn a_session_whose_id_could_name_another_folder_is_sent_nothing() {
        let folder = Folder::of("crossing-named");
        let asked = Asked::default();
        let runs = here(&asked, |_| ());
        let node = unnamed();
        let road = road(&runs, &node, &folder.0, SOON);
        let unnamed = "its session's id is none a folder can be named by";
        for session in ["", "..", "a/b", "a b", "s1\n", "é"] {
            assert_eq!(
                carried(&road, session, "png", &picture(100)),
                Err(format!("{unnamed}; nothing you do here mends it")),
                "the session {session:?}"
            );
        }
        assert!(
            asked.lock().expect("the words").is_empty(),
            "a run was made"
        );
        for id in ["", "not-a-uuid", "0c9d8b2e-1f3a-4b5c-8d7e-6f5a4b3c2d1/"] {
            assert!(!minted(id), "{id:?} was taken as a uuid");
        }
        assert!(minted("0c9d8b2e-1f3a-4b5c-8d7e-6f5a4b3c2d1e"), "a uuid");
        // A far end that names the picture by anything else is sent
        // no piece of it.
        let runs = here(&asked, |run| run[2] = "echo ../elsewhere".to_owned());
        let road = self::road(&runs, &node, &folder.0, SOON);
        let named = "its machine named the picture by no uuid; nothing you do here mends it";
        assert_eq!(
            carried(&road, "s1", "png", &picture(100)),
            Err(named.to_owned())
        );
        assert_eq!(asked.lock().expect("the words").len(), 1, "the runs made");
    }

    #[test]
    fn a_run_that_ends_badly_says_its_first_line_of_why_on_one_line() {
        let run = |script: &str, within: Duration| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script]);
            said(shell::bounded(shell, within, SAYS))
        };
        assert_eq!(run("echo one; echo two", SOON), Ok("one\ntwo\n".to_owned()));
        let why = run(
            "echo; printf 'no \\033[31mroom\\tleft\\nmore\\n' >&2; exit 3",
            SOON,
        );
        assert_eq!(why, Err(Unrun::Said("no [31mroom left".to_owned())));
        // One that said nothing is worded here, and names the key.
        let silent = "its run ended with 3 and said nothing of why; Ctrl+V sends it again";
        assert_eq!(run("exit 3", SOON), Err(Unrun::Here(silent.to_owned())));
        let signalled = "its run was ended by a signal; Ctrl+V sends it again";
        assert_eq!(
            run("kill -9 $$", SOON),
            Err(Unrun::Here(signalled.to_owned()))
        );
        let late = run("sleep 30", Duration::from_millis(100));
        assert_eq!(late, Err(Unrun::Late));
        let mut none = Command::new("/nowhere/mycelium");
        none.arg("run");
        let unrun = said(shell::bounded(none, SOON, SAYS)).expect_err("it ran");
        assert!(
            matches!(&unrun, Unrun::Here(why) if why.starts_with("mycelium couldn't be run: ")
                && why.ends_with("; nothing you do here mends it")),
            "{unrun:?}"
        );
    }
}
