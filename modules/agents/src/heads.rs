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

use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, spoken};
use serde_json::{Value, json};

use crate::holds::{self, Wanted};

/// The places of cadence whose headlines are watched.
pub const PLACES: [&str; 2] = ["spec", "asked"];

/// The id the watch is asked under, which each of its answers bears.
const WATCH: u64 = 2;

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
    /// Cadence hung up, refused the watch or couldn't be read.
    Broke,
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
enum Next {
    /// An answer to the watch.
    Answer(Value),
    /// Nothing of the watch's: a pace with no line, or another ask's
    /// answer, as the hello's.
    Nothing,
    /// The end of it: hung up, refused, or a line outside the interface.
    End,
}

/// Waits a pace at the most for the watch's next line. A line cut short
/// by the pace's end stays in `partial` and is read on from there.
fn next(lines: &mut BufReader<UnixStream>, partial: &mut String) -> Next {
    match lines.read_line(partial) {
        Ok(0) => Next::End,
        Ok(_) => match spoken(&std::mem::take(partial)) {
            Ok(Some(answer)) if answer["id"] != WATCH => Next::Nothing,
            Ok(Some(answer)) if answer.get("error").is_none() => Next::Answer(answer),
            Ok(None) => Next::Nothing,
            Ok(Some(_)) | Err(_) => Next::End,
        },
        Err(timed) if matches!(timed.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Next::Nothing
        }
        Err(_) => Next::End,
    }
}

/// The place a record's key names the headline of, where it is one of
/// those watched.
fn place_of(key: &str) -> Option<&'static str> {
    let named = key.strip_prefix("head:")?;
    PLACES.into_iter().find(|place| *place == named)
}

/// Holds the watch `lines` is of while `shows` says a place shows
/// Health, telling each headline as it moves and, each `pace`, that the
/// watch still stands. `told` is set once a headline is told, so
/// whoever holds this knows there is one to take back.
fn watched(
    mut lines: BufReader<UnixStream>,
    shows: &Wanted,
    pace: Duration,
    told: &mut bool,
    tell: &impl Fn(Said) -> bool,
) -> Ended {
    let (mut held, mut partial) = (Held::default(), String::new());
    let mut paced = Instant::now();
    loop {
        match next(&mut lines, &mut partial) {
            Next::Answer(answer) => {
                let moved = held.took(&answer);
                let keys = moved.changed.iter().chain(&moved.gone);
                for (place, key) in keys.filter_map(|key| Some((place_of(key)?, key))) {
                    let served = held.get(key).map(|record| record["head"].clone());
                    *told = true;
                    if !tell(Said::Head(place, served)) {
                        return Ended::Gone;
                    }
                }
            }
            Next::Nothing => {}
            Next::End => return Ended::Broke,
        }
        let now = Instant::now();
        if now.saturating_duration_since(paced) >= pace {
            if !shows.wanted_at(now) {
                return Ended::Lapsed;
            }
            if !tell(Said::Still) {
                return Ended::Gone;
            }
            paced = now;
        }
    }
}

/// Follows cadence's headlines at `socket` while `shows` says a place
/// shows Health, handing what they say to `tell`, until `tell` says its
/// hearer has gone. Its own thread's.
pub fn follow(socket: &Path, shows: &Wanted, tell: impl Fn(Said) -> bool) {
    let pace = holds::PACE;
    loop {
        shows.wait_until_wanted();
        let mut told = false;
        let ended = match open(socket, pace) {
            Ok(lines) => watched(lines, shows, pace, &mut told, &tell),
            Err(_) => Ended::Broke,
        };
        // What was told of a watch no longer held is no reading of now.
        let taken_back = !told
            || PLACES
                .into_iter()
                .all(|place| tell(Said::Head(place, None)));
        if ended == Ended::Gone || !taken_back {
            return;
        }
        if ended == Ended::Broke {
            // A pace, the one this follower keeps, before cadence is
            // tried again, and then only if a place still shows Health:
            // one on screen says so as the loop makes it again.
            std::thread::sleep(pace);
            if !tell(Said::Still) {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;
    use std::sync::Arc;
    use std::sync::mpsc;
    use std::thread;

    use super::*;

    /// How long a case waits for what must come before it fails rather
    /// than holding the build: long past any wait of the follower's on
    /// a machine under load.
    const IN_TIME: Duration = Duration::from_secs(20);

    /// A folder of this case's own for a socket, emptied first.
    fn scratch(case: &str) -> std::path::PathBuf {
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

    #[test]
    fn the_watch_opens_once_a_maker_shows_health_and_its_end_takes_the_headline_back() {
        let folder = scratch("opens");
        let socket = folder.join("cadence-spec.sock");
        let cadence = UnixListener::bind(&socket).expect("the stand-in cadence listens");
        let shows = Arc::new(Wanted::default());
        let (told, heard) = mpsc::channel();
        let (following, wanted) = (socket.clone(), Arc::clone(&shows));
        thread::spawn(move || follow(&following, &wanted, |said| told.send(said).is_ok()));
        cadence
            .set_nonblocking(true)
            .expect("the stand-in looks without waiting");
        assert!(
            cadence.accept().is_err(),
            "nothing is asked of cadence before a place shows Health"
        );
        cadence
            .set_nonblocking(false)
            .expect("the stand-in waits again");
        let (accepted, watches) = mpsc::channel();
        thread::spawn(move || accepted.send(cadence.accept()));
        shows.want(Instant::now());
        let (stream, _) = watches
            .recv_timeout(IN_TIME)
            .expect("the watch is opened once a maker shows Health")
            .expect("the stand-in accepts it");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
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
            heard.recv_timeout(IN_TIME).ok(),
            Some(Said::Head("spec", Some(head("spec", 2)["head"].clone()))),
            "Spec's headline is told as cadence serves it, and Asked For's, not served, isn't"
        );
        drop((answering, asks));
        let after: Vec<Said> = (0..2)
            .filter_map(|_| heard.recv_timeout(IN_TIME).ok())
            .collect();
        assert_eq!(
            after,
            [Said::Head("spec", None), Said::Head("asked", None)],
            "cadence hanging up takes back what its watch told"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A watch's two ends: what cadence would write to, and its lines
    /// as the follower reads them, a wait for one ending each `pace`.
    fn pair(pace: Duration) -> (UnixStream, BufReader<UnixStream>) {
        let (cadence, ours) = UnixStream::pair().expect("a pair of streams");
        ours.set_read_timeout(Some(pace)).expect("a wait that ends");
        (cadence, BufReader::new(ours))
    }

    #[test]
    fn a_watch_no_maker_wants_is_let_go_and_one_wanted_says_it_still_stands() {
        let pace = Duration::from_millis(20);
        let (_cadence, lines) = pair(pace);
        let mut told = false;
        let unwanted = Wanted::default();
        let ended = watched(lines, &unwanted, pace, &mut told, &|_| true);
        assert_eq!(
            (ended, told),
            (Ended::Lapsed, false),
            "let go at its first pace, having told nothing"
        );
        let (mut cadence, lines) = pair(pace);
        let wanted = Wanted::default();
        wanted.want(Instant::now());
        let changed = json!({"id": 2, "changed": [head("asked", 0)]});
        writeln!(cadence, "{changed}").expect("cadence says a headline");
        let said = std::cell::RefCell::new(Vec::new());
        // The hearer goes once it is told the watch still stands.
        let ended = watched(lines, &wanted, pace, &mut told, &|one| {
            let stands = one == Said::Still;
            said.borrow_mut().push(one);
            !stands
        });
        assert_eq!(ended, Ended::Gone, "its hearer gone ends it");
        assert_eq!(
            said.into_inner(),
            [
                Said::Head("asked", Some(head("asked", 0)["head"].clone())),
                Said::Still
            ],
            "the headline as it moved, then, a pace on, that the watch still stands"
        );
        assert!(told, "a headline was told, so there is one to take back");
    }

    #[test]
    fn a_watch_refused_or_answered_outside_the_interface_ends() {
        let pace = Duration::from_millis(20);
        for line in [
            r#"{"id": 2, "error": {"code": "refused"}}"#,
            "not the interface",
        ] {
            let (mut cadence, lines) = pair(pace);
            writeln!(cadence, "{line}").expect("cadence says a line");
            let wanted = Wanted::default();
            wanted.want(Instant::now());
            let ended = watched(lines, &wanted, pace, &mut false, &|_| true);
            assert_eq!(ended, Ended::Broke, "{line}");
        }
    }
}
