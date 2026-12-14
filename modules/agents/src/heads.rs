//! Cadence's two headlines, Spec's and Asked For's, which Health's
//! checks of them are judged from (signs.rs), watched on cadence-spec's
//! socket only while Health or Agents' top is on screen: a watch there
//! has cadence read each place again as its rows go stale, Spec each
//! five minutes and Asked For each minute, which nothing should cost
//! while nobody looks.
//!
//! A maker that shows Health says so ([`Wanted::want`]) and the watch
//! opens within a moment. Nothing tells a maker its place is watched no
//! more, so each [`holds::PACE`] the follower asks the loop to make its
//! places again; one still on screen says so again, and once none has
//! for [`holds::WANTED_FOR`] the watch is let go and both headlines are
//! unread, as cadence itself says of rows nobody watches.
//!
//! A headline bears no time, so one cadence-spec served and then said
//! nothing more of, its socket still open, is read as it stands for as
//! long as the watch is held. Why a watch isn't held is said in the
//! journal once as it goes and once as it answers again, since both
//! checks say the same "…" whatever the cause.

use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, spoken};
use serde_json::{Value, json};

use crate::drawer;
use crate::holds::{self, Wanted};

/// The places of cadence whose headlines are watched.
pub const PLACES: [&str; 2] = ["spec", "asked"];

/// The id the watch is asked under, which each of its answers bears.
const WATCH: u64 = 2;

/// The most a line of the watch may hold: far past an answer of two
/// headlines, so a peer that never ends its line has this keep no more.
const LINE: usize = 1 << 20;

/// How many paces a watch may go unanswered before the journal is told:
/// cadence-spec answers a watch at once with what it holds, so one that
/// took the watch and says nothing is stuck, as one systemd holds the
/// socket for and can't start.
const UNANSWERED: u32 = 2;

/// What the follower tells its hearer.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// A place's headline as cadence serves it, or none once the watch
    /// is let go or lost, or cadence serves that place none.
    Head(&'static str, Option<Value>),
    /// A pace has passed with the watch held or wanted: the places are
    /// to be made again, so one on screen says it still is.
    Still,
}

/// How a watch ended.
#[derive(Debug, PartialEq, Eq)]
enum Ended {
    /// No maker has shown Health for a while.
    Lapsed,
    /// Cadence hung up, refused the watch or couldn't be read, and why.
    Broke(String),
    /// The hearer has gone.
    Gone,
}

/// What the watch asks: the headlines of both places on the one watch,
/// so cadence counts each as watched.
fn asked() -> Value {
    json!({"id": WATCH, "ask": "watch", "kind": "head", "place": PLACES})
}

/// Opens the watch at `socket`, after the hello every client opens
/// with. A wait for a line ends each `pace`, so a watch nobody wants is
/// let go though cadence says nothing more.
fn open(socket: &Path, pace: Duration) -> io::Result<BufReader<UnixStream>> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(pace))?;
    let hello = json!({"id": 1, "ask": "hello"});
    writeln!(stream, "{hello}\n{}", asked())?;
    Ok(BufReader::new(stream))
}

/// What a wait for the watch's next line gave.
#[derive(Debug, PartialEq)]
enum Next {
    /// An answer to the watch.
    Answer(Value),
    /// Nothing of the watch's: a pace with no line, a line not yet
    /// whole, or another ask's answer, as the hello's.
    Nothing,
    /// The end of it, and why: hung up, refused, a line outside the
    /// interface or one past [`LINE`].
    End(String),
}

/// Takes what the watch has sent, waiting a pace at the most. What is
/// sent is kept in `partial` as bytes until its line ends, so a line
/// cut anywhere, inside a letter of several bytes too, is read whole
/// once the rest comes, and the wait ends each time something is sent
/// whether or not a line does.
fn next(lines: &mut BufReader<UnixStream>, partial: &mut Vec<u8>) -> Next {
    let sent = match lines.fill_buf() {
        Ok([]) => return Next::End("cadence hung up".to_owned()),
        Ok(sent) => sent,
        Err(why) => {
            let waited = [
                ErrorKind::WouldBlock,
                ErrorKind::TimedOut,
                ErrorKind::Interrupted,
            ];
            if waited.contains(&why.kind()) {
                return Next::Nothing;
            }
            return Next::End(format!("its answers can't be read: {why}"));
        }
    };
    let ends = sent.iter().position(|byte| *byte == b'\n');
    let taken = ends.map_or(sent.len(), |at| at + 1);
    partial.extend_from_slice(&sent[..taken]);
    lines.consume(taken);
    if ends.is_none() {
        return if partial.len() > LINE {
            Next::End("it sent a line too long to be an answer".to_owned())
        } else {
            Next::Nothing
        };
    }
    let line = std::mem::take(partial);
    match spoken(&String::from_utf8_lossy(&line)) {
        Ok(Some(answer)) if answer["id"] != WATCH => Next::Nothing,
        Ok(Some(answer)) => match answer.get("error") {
            Some(refused) => Next::End(format!("cadence refused the watch: {}", reason(refused))),
            None => Next::Answer(answer),
        },
        Ok(None) => Next::Nothing,
        Err(outside) => Next::End(outside.to_string()),
    }
}

/// Why cadence refused, in its own words held to one line: its message,
/// else its code, and never the whole of what it sent.
fn reason(refused: &Value) -> String {
    let said = refused.get("message").or_else(|| refused.get("code"));
    let said = said.and_then(Value::as_str).unwrap_or("it gave no reason");
    drawer::one_line(said)
}

/// The place a record's key names the headline of, where it is one of
/// those watched.
fn place_of(key: &str) -> Option<&'static str> {
    let named = key.strip_prefix("head:")?;
    PLACES.into_iter().find(|place| *place == named)
}

/// One follower of cadence's headlines: where they are watched, what
/// says a place shows Health, how long a wait for a line is, and whom
/// it tells, the loop and the journal.
struct Follower<'a, T, J> {
    socket: &'a Path,
    shows: &'a Wanted,
    pace: Duration,
    tell: T,
    journal: J,
    /// Whether a headline was told of the watch in hand, so there is
    /// one to take back as it ends.
    told: bool,
    /// Why the watch was last not held, where the journal was told.
    away: Option<String>,
}

impl<T: Fn(Said) -> bool, J: FnMut(&str)> Follower<'_, T, J> {
    /// Holds the watch `lines` is of while a place shows Health,
    /// telling each headline as it moves and, each pace, that the watch
    /// still stands.
    fn watched(&mut self, mut lines: BufReader<UnixStream>) -> Ended {
        let (mut held, mut partial) = (Held::default(), Vec::new());
        let opened = Instant::now();
        let (mut paced, mut answered) = (opened, false);
        loop {
            match next(&mut lines, &mut partial) {
                Next::Answer(answer) => {
                    self.answers();
                    answered = true;
                    let moved = held.took(&answer);
                    if held.records().count() > PLACES.len() {
                        let more = "it served more than the two headlines asked of it";
                        return Ended::Broke(more.to_owned());
                    }
                    let keys = moved.changed.iter().chain(&moved.gone);
                    for (place, key) in keys.filter_map(|key| Some((place_of(key)?, key))) {
                        let served = held.get(key).map(|record| record["head"].clone());
                        self.told = true;
                        if !(self.tell)(Said::Head(place, served)) {
                            return Ended::Gone;
                        }
                    }
                }
                Next::Nothing => {}
                Next::End(why) => return Ended::Broke(why),
            }
            let now = Instant::now();
            if now.saturating_duration_since(paced) >= self.pace {
                if !self.shows.wanted_at(now) {
                    return Ended::Lapsed;
                }
                if !(self.tell)(Said::Still) {
                    return Ended::Gone;
                }
                paced = now;
                if !answered && now.saturating_duration_since(opened) >= self.pace * UNANSWERED {
                    self.went("it took the watch and hasn't answered it".to_owned());
                }
            }
        }
    }

    /// The watch isn't held, for `why`: said in the journal once for
    /// each cause, however often it is tried again.
    fn went(&mut self, why: String) {
        if self.away.as_ref() != Some(&why) {
            let socket = self.socket.display();
            (self.journal)(&format!(
                "agents: cadence's headlines at {socket} aren't read, so Health's Spec and \
                 what cadence counts in Asked For are unread: {why}"
            ));
            self.away = Some(why);
        }
    }

    /// The watch answers: said in the journal where it was said away.
    fn answers(&mut self) {
        if self.away.take().is_some() {
            let socket = self.socket.display();
            (self.journal)(&format!(
                "agents: cadence's headlines at {socket} are read again"
            ));
        }
    }

    /// Follows the headlines while a place shows Health, until the
    /// hearer has gone.
    fn follows(&mut self) {
        loop {
            self.shows.wait_until_wanted();
            self.told = false;
            let ended = match open(self.socket, self.pace) {
                Ok(lines) => self.watched(lines),
                Err(why) => Ended::Broke(format!("it can't be asked: {why}")),
            };
            // What was told of a watch no longer held is no reading of now.
            let taken_back = !self.told
                || PLACES
                    .into_iter()
                    .all(|place| (self.tell)(Said::Head(place, None)));
            if ended == Ended::Gone || !taken_back {
                return;
            }
            if let Ended::Broke(why) = ended {
                self.went(why);
                // A pace, the one this follower keeps, before cadence is
                // tried again, and then only if a place still shows
                // Health: one on screen says so as the loop makes it
                // again.
                std::thread::sleep(self.pace);
                if !(self.tell)(Said::Still) {
                    return;
                }
            }
        }
    }
}

/// Follows cadence's headlines at `socket` while `shows` says a place
/// shows Health, handing what they say to `tell`, until `tell` says its
/// hearer has gone. Its own thread's.
pub fn follow(socket: &Path, shows: &Wanted, tell: impl Fn(Said) -> bool) {
    follow_paced(socket, shows, holds::PACE, tell, |line| eprintln!("{line}"));
}

/// The same, a wait for a line and a wait to try again each `pace`
/// long, and what the journal is told handed to `journal`.
fn follow_paced(
    socket: &Path,
    shows: &Wanted,
    pace: Duration,
    tell: impl Fn(Said) -> bool,
    journal: impl FnMut(&str),
) {
    let mut follower = Follower {
        socket,
        shows,
        pace,
        tell,
        journal,
        told: false,
        away: None,
    };
    follower.follows();
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use super::*;

    /// How long a case waits for what must come before it fails rather
    /// than holding the build: long past any wait of the follower's on
    /// a machine under load.
    const IN_TIME: Duration = Duration::from_secs(20);

    /// A wait for a line short enough that a case runs many of them.
    const PACE: Duration = Duration::from_millis(20);

    /// A folder of this case's own for a socket, emptied first.
    fn scratch(case: &str) -> PathBuf {
        let name = format!("agents-heads-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        folder
    }

    fn head(place: &str, out: u64) -> Value {
        let key = format!("head:{place}");
        json!({"key": key, "kind": "head", "head": {"key": key, "place": place, "out": out,
            "unread": false}})
    }

    /// The next headline told, past each word that the watch still
    /// stands, which comes whenever a pace happens to pass.
    fn told_next(heard: &Receiver<Said>) -> Option<Said> {
        loop {
            match heard.recv_timeout(IN_TIME).ok()? {
                Said::Still => {}
                served @ Said::Head(..) => return Some(served),
            }
        }
    }

    /// The socket a stand-in cadence listens at.
    const SOCKET: &str = "cadence-spec.sock";

    /// A stand-in cadence listening in a folder of a case's own, and a
    /// follower: what says a place shows Health, what the follower
    /// tells the loop, and what it tells the journal. The folder goes
    /// with it.
    struct Followed {
        cadence: UnixListener,
        shows: Arc<Wanted>,
        heard: Receiver<Said>,
        journal: Receiver<String>,
        folder: PathBuf,
    }

    impl Drop for Followed {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    /// A stand-in cadence for `case` and a follower, at `pace`, of the
    /// socket `at` in its folder.
    fn followed(case: &str, pace: Duration, at: &str) -> Followed {
        let folder = scratch(case);
        let cadence = UnixListener::bind(folder.join(SOCKET)).expect("the stand-in listens");
        let shows = Arc::new(Wanted::default());
        let (told, heard) = mpsc::channel();
        let (noted, journal) = mpsc::channel();
        let (socket, wanted) = (folder.join(at), Arc::clone(&shows));
        thread::spawn(move || {
            let tell = |said| told.send(said).is_ok();
            follow_paced(&socket, &wanted, pace, tell, |line| {
                // A case that has ended hears no more of its journal.
                let _ = noted.send(line.to_owned());
            });
        });
        Followed {
            cadence,
            shows,
            heard,
            journal,
            folder,
        }
    }

    /// The watch the follower opens at `cadence`, as the stand-in holds
    /// it: its end to answer on, and the lines asked on it.
    fn accepted(cadence: &UnixListener) -> (UnixStream, BufReader<UnixStream>) {
        let cadence = cadence.try_clone().expect("the listener, to wait on");
        let (accepting, watches) = mpsc::channel();
        thread::spawn(move || accepting.send(cadence.accept()));
        let (stream, _) = watches
            .recv_timeout(IN_TIME)
            .expect("the watch is opened once a maker shows Health")
            .expect("the stand-in accepts it");
        stream
            .set_read_timeout(Some(IN_TIME))
            .expect("a wait that ends");
        let answering = stream.try_clone().expect("a stream to answer on");
        (answering, BufReader::new(stream))
    }

    #[test]
    fn the_watch_opens_once_a_maker_shows_health_and_its_end_takes_the_headline_back() {
        let stood = followed("opens", holds::PACE, SOCKET);
        let (cadence, shows, heard) = (&stood.cadence, &stood.shows, &stood.heard);
        cadence
            .set_nonblocking(true)
            .expect("the stand-in looks without waiting");
        // Long enough for a follower that didn't wait for a place to
        // show Health to have asked: its thread only has to start.
        thread::sleep(Duration::from_secs(1));
        assert!(
            cadence.accept().is_err(),
            "nothing is asked of cadence before a place shows Health"
        );
        cadence
            .set_nonblocking(false)
            .expect("the stand-in waits again");
        shows.want(Instant::now());
        let (mut answering, asks) = accepted(cadence);
        let mut asks = asks.lines();
        let _ = asks.next().expect("a hello");
        let watch = asks.next().expect("a watch").expect("its line");
        assert_eq!(
            serde_json::from_str::<Value>(&watch).expect("a watch in JSON"),
            json!({"id": 2, "ask": "watch", "kind": "head", "place": ["spec", "asked"]}),
            "both headlines on the one watch, and no place's rows"
        );
        writeln!(answering, r#"{{"id": 1, "version": 1}}"#).expect("the hello answered");
        let records = json!({"id": 2, "records": [head("spec", 2)]});
        writeln!(answering, "{records}").expect("the watch answered");
        assert_eq!(
            told_next(heard),
            Some(Said::Head("spec", Some(head("spec", 2)["head"].clone()))),
            "Spec's headline is told as cadence serves it, and Asked For's, not served, isn't"
        );
        drop((answering, asks));
        assert_eq!(
            [told_next(heard), told_next(heard)],
            [
                Some(Said::Head("spec", None)),
                Some(Said::Head("asked", None))
            ],
            "cadence hanging up takes back what its watch told"
        );
    }

    #[test]
    fn a_watch_is_let_go_once_no_place_shows_health_and_cadence_sees_it_go() {
        let stood = followed("lapses", PACE, SOCKET);
        let (cadence, shows, heard) = (&stood.cadence, &stood.shows, &stood.heard);
        shows.want(Instant::now());
        let (mut answering, mut asks) = accepted(cadence);
        let records = json!({"id": 2, "records": [head("asked", 0)]});
        writeln!(answering, "{records}").expect("the watch answered");
        assert_eq!(
            told_next(heard),
            Some(Said::Head("asked", Some(head("asked", 0)["head"].clone()))),
            "the headline told while a place shows Health"
        );
        // The last a maker said so is put long enough ago that none
        // shows Health now, as when the launcher shut a while back.
        let long_ago = Instant::now().checked_sub(holds::WANTED_FOR);
        shows.want(long_ago.expect("a clock that has run a while"));
        let mut rest = String::new();
        let read = asks.read_to_string(&mut rest);
        assert!(
            read.is_ok(),
            "cadence's end reads the watch's end once no place shows Health, and so counts \
             neither place as watched: {read:?}"
        );
        assert_eq!(
            [told_next(heard), told_next(heard)],
            [
                Some(Said::Head("spec", None)),
                Some(Said::Head("asked", None))
            ],
            "and what the watch told is taken back"
        );
    }

    #[test]
    fn a_cadence_that_isnt_there_is_tried_again_with_the_places_made_again() {
        let stood = followed("absent", PACE, "no-such.sock");
        let began = Instant::now();
        stood.shows.want(began);
        let still = || stood.heard.recv_timeout(IN_TIME).ok();
        assert_eq!(
            [still(), still(), still()],
            [Some(Said::Still), Some(Said::Still), Some(Said::Still)],
            "each try that fails has the places made again a pace on, so one on screen keeps \
             cadence tried, and no headline is told or taken back"
        );
        assert!(
            began.elapsed() >= PACE * 3,
            "a pace lies before each try, so an absent cadence spins nothing: {:?}",
            began.elapsed()
        );
        let noted: Vec<String> = stood.journal.try_iter().collect();
        let [line] = noted.as_slice() else {
            panic!("three tries that failed alike are one line in the journal: {noted:?}");
        };
        assert!(
            line.contains("no-such.sock aren't read") && line.contains("it can't be asked: "),
            "which says the socket and why: {line}"
        );
    }

    #[test]
    fn a_cadence_that_takes_the_watch_and_says_nothing_is_said_in_the_journal() {
        let stood = followed("unanswered", PACE, SOCKET);
        stood.shows.want(Instant::now());
        let (mut answering, _asks) = accepted(&stood.cadence);
        let noted = stood.journal.recv_timeout(IN_TIME).ok();
        let noted = noted.expect("a watch left unanswered is said in the journal");
        assert!(
            noted.ends_with("it took the watch and hasn't answered it"),
            "as a cadence-spec systemd holds the socket for and can't start: {noted}"
        );
        stood.shows.want(Instant::now());
        let records = json!({"id": 2, "records": [head("spec", 0)]});
        writeln!(answering, "{records}").expect("the watch answered at last");
        let again = stood.journal.recv_timeout(IN_TIME).ok();
        assert!(
            again
                .as_deref()
                .is_some_and(|line| line.ends_with("are read again")),
            "and so is its answering again, once: {again:?}"
        );
        let more = [head("spec", 1), head("asked", 0), head("calendar", 0)];
        let more = json!({"id": 2, "changed": more});
        writeln!(answering, "{more}").expect("more served than was asked");
        let ended = stood.journal.recv_timeout(IN_TIME).ok();
        assert!(
            ended
                .as_deref()
                .is_some_and(|line| line.contains("more than the two headlines")),
            "a peer that serves what wasn't asked has no more kept of it: {ended:?}"
        );
    }

    /// A watch's two ends: what cadence would write to, and its lines
    /// as the follower reads them, a wait for one ending each [`PACE`].
    fn pair() -> (UnixStream, BufReader<UnixStream>) {
        let (cadence, ours) = UnixStream::pair().expect("a pair of streams");
        ours.set_read_timeout(Some(PACE)).expect("a wait that ends");
        (cadence, BufReader::new(ours))
    }

    /// What a follower at [`PACE`] tells of the watch `lines` is of
    /// until `ends` says of a telling that the hearer has gone, and how
    /// the watch ended.
    fn watched(
        lines: BufReader<UnixStream>,
        shows: &Wanted,
        ends: impl Fn(&Said) -> bool,
    ) -> (Ended, Vec<Said>) {
        let said = std::cell::RefCell::new(Vec::new());
        let mut follower = Follower {
            socket: Path::new(SOCKET),
            shows,
            pace: PACE,
            tell: |one| {
                let gone = ends(&one);
                said.borrow_mut().push(one);
                !gone
            },
            journal: |_: &str| {},
            told: false,
            away: None,
        };
        let ended = follower.watched(lines);
        (ended, said.into_inner())
    }

    #[test]
    fn a_watch_no_maker_wants_is_let_go_and_one_wanted_says_it_still_stands() {
        let (_cadence, lines) = pair();
        assert_eq!(
            watched(lines, &Wanted::default(), |_| false),
            (Ended::Lapsed, Vec::new()),
            "let go at its first pace, having told nothing"
        );
        let (mut cadence, lines) = pair();
        let wanted = Wanted::default();
        wanted.want(Instant::now());
        let changed = json!({"id": 2, "changed": [head("asked", 0)]});
        writeln!(cadence, "{changed}").expect("cadence says a headline");
        // The hearer goes once it is told the watch still stands.
        assert_eq!(
            watched(lines, &wanted, |one| *one == Said::Still),
            (
                Ended::Gone,
                vec![
                    Said::Head("asked", Some(head("asked", 0)["head"].clone())),
                    Said::Still
                ]
            ),
            "the headline as it moved, then, a pace on, that the watch still stands"
        );
    }

    #[test]
    fn a_watch_refused_or_answered_outside_the_interface_ends_saying_why() {
        for (line, why) in [
            (
                r#"{"id": 2, "error": {"code": "refused", "at": [1, 2, 3]}}"#,
                "cadence refused the watch: refused",
            ),
            (
                r#"{"id": 2, "error": {"code": "refused", "message": "no kind of that name"}}"#,
                "cadence refused the watch: no kind of that name",
            ),
            (
                r#"{"id": 2, "error": ["refused"]}"#,
                "cadence refused the watch: it gave no reason",
            ),
            (
                "not the interface",
                "the daemon doesn't speak the daemon interface",
            ),
        ] {
            let (mut cadence, lines) = pair();
            writeln!(cadence, "{line}").expect("cadence says a line");
            let wanted = Wanted::default();
            wanted.want(Instant::now());
            let (ended, _) = watched(lines, &wanted, |_| false);
            assert_eq!(ended, Ended::Broke(why.to_owned()), "{line}");
        }
        let (cadence, lines) = pair();
        drop(cadence);
        let (ended, _) = watched(lines, &Wanted::default(), |_| false);
        assert_eq!(
            ended,
            Ended::Broke("cadence hung up".to_owned()),
            "a watch whose other end is gone"
        );
    }

    #[test]
    fn a_line_sent_in_pieces_is_read_whole_and_one_never_ended_ends_the_watch() {
        let (mut cadence, mut lines) = pair();
        let mut partial = Vec::new();
        let answer = json!({"id": 2, "changed": [{"key": "head:spec", "said": "caf\u{e9}"}]});
        let line = format!("{answer}\n");
        // Cut inside the last letter, which is two bytes long.
        let cut = line.find('\u{e9}').expect("the letter") + 1;
        cadence
            .write_all(&line.as_bytes()[..cut])
            .expect("the first piece sent");
        assert_eq!(
            next(&mut lines, &mut partial),
            Next::Nothing,
            "a line not yet whole is no answer"
        );
        cadence
            .write_all(&line.as_bytes()[cut..])
            .expect("the rest sent");
        assert_eq!(
            next(&mut lines, &mut partial),
            Next::Answer(answer),
            "and is read whole once its end comes, a letter cut in two with it"
        );
        let endless = thread::spawn(move || {
            // Sent until this end stops reading, which fails the write.
            let _ = cadence.write_all(&vec![b'x'; LINE + 2]);
        });
        let ended = (0..=LINE).find_map(|_| match next(&mut lines, &mut partial) {
            Next::End(why) => Some(why),
            Next::Nothing | Next::Answer(_) => None,
        });
        assert_eq!(
            ended.as_deref(),
            Some("it sent a line too long to be an answer"),
            "a peer that never ends its line has no more kept of it"
        );
        drop(lines);
        endless.join().expect("the writer ends once nothing reads");
    }

    #[test]
    fn a_peer_that_keeps_sending_with_no_lines_end_holds_no_watch_nobody_wants() {
        let (mut cadence, lines) = pair();
        let trickling = thread::spawn(move || {
            while cadence.write_all(b"x").is_ok() {
                // Well inside a pace, so no wait for a line ends with
                // nothing sent, as one that only a line's end would end.
                thread::sleep(PACE / 10);
            }
        });
        assert_eq!(
            watched(lines, &Wanted::default(), |_| false),
            (Ended::Lapsed, Vec::new()),
            "the watch is let go at its pace though the peer never stops and never ends a line"
        );
        trickling
            .join()
            .expect("the peer's writes fail once the watch is let go");
    }

    #[test]
    fn the_journal_is_told_once_for_each_cause_and_once_as_the_watch_answers_again() {
        let noted = std::cell::RefCell::new(Vec::new());
        let shows = Wanted::default();
        let mut follower = Follower {
            socket: Path::new(SOCKET),
            shows: &shows,
            pace: PACE,
            tell: |_| true,
            journal: |line: &str| noted.borrow_mut().push(line.to_owned()),
            told: false,
            away: None,
        };
        follower.answers();
        for why in ["cadence hung up", "cadence hung up", "it can't be asked"] {
            follower.went(why.to_owned());
        }
        follower.answers();
        follower.answers();
        let noted = noted.into_inner();
        let ends: Vec<&str> = noted
            .iter()
            .filter_map(|line| line.split("cadence-spec.sock ").nth(1))
            .collect();
        assert_eq!(
            ends,
            [
                "aren't read, so Health's Spec and what cadence counts in Asked For are \
                 unread: cadence hung up",
                "aren't read, so Health's Spec and what cadence counts in Asked For are \
                 unread: it can't be asked",
                "are read again"
            ],
            "a cause that repeats is said once, another is said, and answering again is said \
             only after a watch that went: {noted:?}"
        );
    }
}
