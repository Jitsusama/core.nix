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
//! told as none, as cadence itself says of rows nobody watches; its
//! hearer keeps one that came with a span through that span
//! ([`Headline::spanned`]). How long cadence took to answer each watch
//! is said in the journal, since Health asked after a longer rest is
//! unread until it does.
//!
//! A headline bears no time, so the watch asks beside each for the
//! record of when it was read (`read:<place>`), whose `until` is the
//! last second cadence itself lets that reading stand: a headline is a
//! reading of now only through that second by this daemon's own clock
//! ([`Headline::of_now`]), so one a hung cadence-spec stopped renewing,
//! its socket still open, turns unread. A cadence-spec from before it
//! served those records refuses a watch that names them; its headlines
//! alone are then watched and read as they stand for as long as the
//! watch is held, which the journal is told once. Why the headlines
//! aren't read, a watch not held, one held and never answered, or one
//! answered whose reading stands no longer, is said in the journal
//! once for each cause and once as cadence answers or the place has a
//! reading again, since both checks say the same "…" whatever the
//! cause. A reading that stopped standing stays no reading until the
//! place has another that stands, one cadence read since or one it
//! served ahead of this clock that the clock has reached, each with a
//! journal word of its own; so a clock set back and come forward
//! brings no old count back.
//!
//! Long because its cases are two thirds of it: each way a watch ends
//! is replayed, some against a stand-in cadence on a socket of its own.

use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, spoken};
use serde_json::{Value, json};

use crate::holds::{self, Wanted};
use crate::{clock, drawer};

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
pub const UNANSWERED: u32 = 2;

/// For how long a headline told is a reading of now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stands {
    /// For as long as its watch is held: an older cadence-spec's, which
    /// serves no record of when a headline was read.
    Watched,
    /// From the second its reading was made through the second it
    /// stands until, each of the clock on the wall since the epoch, as
    /// cadence's record of the reading says them.
    Span { made: u64, until: u64 },
    /// At no time: cadence serves such records and this headline came
    /// with none, or with one that says no whole seconds.
    Never,
}

impl Stands {
    /// How long a headline stands that cadence served beside `read`,
    /// its record of the reading, where it served one.
    #[must_use]
    pub fn by(read: Option<&Value>) -> Self {
        let second = |fact: &str| read?[fact].as_u64();
        match (second("made"), second("until")) {
            (Some(made), Some(until)) => Self::Span { made, until },
            _ => Self::Never,
        }
    }
}

/// A place's headline as cadence serves it, and for how long that is a
/// reading of now.
#[derive(Debug, Clone, PartialEq)]
pub struct Headline {
    pub head: Value,
    pub stands: Stands,
}

impl Headline {
    /// Whether the headline came with cadence's own span, and so is
    /// kept through it once its watch is let go: cadence would answer
    /// the next watch with the same reading, and the first answer after
    /// a rest is made before it does (at home, 15 December 2026, Health
    /// said the unread mark at each new ask). One that stands only by a
    /// watch held is no reading without it.
    #[must_use]
    pub fn spanned(&self) -> bool {
        matches!(self.stands, Stands::Span { .. })
    }

    /// The headline where it is still a reading of now at `now_ms`, by
    /// this daemon's own clock: past the second cadence let it stand
    /// until, cadence hung or the machine slept and it hasn't looked;
    /// before the second it was made, the clock was set back since,
    /// and both seconds lie ahead for as long as that was.
    #[must_use]
    pub fn of_now(&self, now_ms: i64) -> Option<&Value> {
        let stands = match self.stands {
            Stands::Watched => true,
            Stands::Span { made, until } => {
                (made..=until).contains(&(u64::try_from(now_ms).ok()? / 1000))
            }
            Stands::Never => false,
        };
        stands.then_some(&self.head)
    }

    /// Whether the headline's reading has run out by `now_ms`: past
    /// the second it stood until, or none came with it. One before its
    /// making hasn't: the clock was set back, and it stands again as
    /// the clock reaches that second.
    fn ran_out(&self, now_ms: i64) -> bool {
        match self.stands {
            Stands::Watched => false,
            Stands::Span { until, .. } => u64::try_from(now_ms).is_ok_and(|now| now / 1000 > until),
            Stands::Never => true,
        }
    }

    /// Whether cadence says it has read the headline's place.
    fn read(&self) -> bool {
        self.head["unread"] == false
    }
}

/// How many readings found run out are kept for a place, so that one
/// of them served again is known for the old count it is.
const SPENT: usize = 8;

/// How the journal says a place held unread came to a reading again:
/// cadence served it another that stands.
const REREAD: &str = "is read again";

/// The same, where the reading was served ahead of this clock and no
/// answer of cadence's marks the moment it came to stand.
const REACHED: &str = "stands again, this clock having reached the second its reading was made";

/// How the journal ends its word of a reading found run out: the
/// place is held unread until it has one that stands.
const HELD: &str = "so Health holds it unread until it has a reading again";

/// The same of a reading a place held unread was served ahead of this
/// clock, which the clock then passed with no pace inside its span.
const PASSED: &str = "a reading this clock passed whole, so Health still holds it unread";

/// How a reading that `stands` no longer came to: its last second
/// and the second it is, or that none came with its headline.
fn ended(stands: Stands, now_ms: i64) -> String {
    if let Stands::Span { until, .. } = stands {
        let now = now_ms / 1000;
        format!("stood until second {until} and it is second {now}")
    } else {
        "came with no reading".to_owned()
    }
}

/// How the journal says how long cadence took to answer a watch.
const TOOK: &str = "answered its watch in";

/// What the follower tells its hearer.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// A place's headline as cadence serves it, or none once the watch
    /// is let go or lost, or cadence serves that place none.
    Head(&'static str, Option<Headline>),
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
    /// Cadence knows no record of when a headline was read, which the
    /// watch named: an older one, to be asked for its headlines alone.
    Older,
    /// The hearer has gone.
    Gone,
}

/// What the watch asks: the headlines of both places on the one watch,
/// so cadence counts each as watched, and where `reads` the record of
/// when each was read, which cadence tells only a watch that names it.
/// The headlines are always named too: a watch of the readings alone
/// counts as no watcher, and nothing would be read again.
fn asked(reads: bool) -> Value {
    let kind = if reads {
        json!(["head", "read"])
    } else {
        json!("head")
    };
    json!({"id": WATCH, "ask": "watch", "kind": kind, "place": PLACES})
}

/// Opens the watch at `socket`, after the hello every client opens
/// with. A wait for a line ends each `pace`, so a watch nobody wants is
/// let go though cadence says nothing more.
fn open(socket: &Path, pace: Duration, reads: bool) -> io::Result<BufReader<UnixStream>> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(pace))?;
    let hello = json!({"id": 1, "ask": "hello"});
    writeln!(stream, "{hello}\n{}", asked(reads))?;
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
    /// Refused for a kind cadence doesn't keep, in the words an end for
    /// it would say: what an older cadence answers a watch that names
    /// the readings.
    Older(String),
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
            Some(refused) => {
                let why = format!("cadence refused the watch: {}", reason(refused));
                if refused["code"] == "unknown-kind" {
                    Next::Older(why)
                } else {
                    Next::End(why)
                }
            }
            None => Next::Answer(answer),
        },
        Ok(None) => Next::Nothing,
        Err(outside) => Next::End(outside.to_string()),
    }
}

/// Why cadence refused, in its own words held to one line: its message
/// where that is words, else its code, else the error itself where that
/// is words alone, and never the whole of what it sent.
fn reason(refused: &Value) -> String {
    let said = [&refused["message"], &refused["code"], refused];
    let mut said = said.into_iter().filter_map(Value::as_str);
    let said = said.find(|said| !said.trim().is_empty());
    drawer::one_line(said.unwrap_or("it gave no reason"))
}

/// The place a record's key names the headline of, or the reading of
/// that headline, where it is one of those watched.
fn place_of(key: &str) -> Option<&'static str> {
    let named = key.strip_prefix("head:");
    let named = named.or_else(|| key.strip_prefix("read:"))?;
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
    /// Whether the watch in hand names the readings beside the
    /// headlines, so a headline it serves with none is no reading.
    reads: bool,
    /// Whether the journal was told cadence is an older one, since its
    /// watch last served the readings.
    older: bool,
    /// Whether a headline was told of the watch in hand, so there is
    /// one to take back as it ends.
    told: bool,
    /// Why the watch was last not held, where the journal was told.
    away: Option<String>,
    /// This daemon's clock, in milliseconds since the epoch.
    now: fn() -> i64,
    /// The places whose reading ran out, each with the span of every
    /// reading served it since, the newest [`SPENT`], and no reading
    /// until cadence serves it another that stands; the journal is
    /// told as each joins them and as each leaves.
    spent: Vec<(&'static str, Stands)>,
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
                    let moved = held.took(&answer);
                    // Judged before the journal is told cadence answers:
                    // one that answers this way each try would have it
                    // told so, and then why not, at every pace.
                    if held.records().count() > self.most() {
                        return Ended::Broke(self.more().to_owned());
                    }
                    self.answers();
                    if !answered {
                        self.answered_in(opened.elapsed());
                    }
                    answered = true;
                    // A headline and its reading move in the one answer,
                    // and the place is told once for the two.
                    let mut places = Vec::new();
                    let keys = moved.changed.iter().chain(&moved.gone);
                    for place in keys.filter_map(|key| place_of(key)) {
                        if !places.contains(&place) {
                            places.push(place);
                        }
                    }
                    for place in places {
                        self.told = true;
                        let served = self.served(&held, place);
                        let served = served.map(|served| self.reread(place, served));
                        if !(self.tell)(Said::Head(place, served)) {
                            return Ended::Gone;
                        }
                    }
                }
                Next::Nothing => {}
                // An older cadence refuses the watch itself, before any
                // answer: one that has answered this watch keeps the
                // kind, and its refusal is no leave to read undated.
                Next::Older(_) if self.reads && !answered => return Ended::Older,
                // Asked for its headlines alone, a kind it doesn't keep
                // is a refusal as any other.
                Next::Older(why) | Next::End(why) => return Ended::Broke(why),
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
                if answered && !self.lapses(&held) {
                    return Ended::Gone;
                }
            }
        }
    }

    /// How many records the watch in hand may hold: a headline for each
    /// place and, where it names them, a reading for each.
    fn most(&self) -> usize {
        PLACES.len() * (1 + usize::from(self.reads))
    }

    /// What the journal is told of a watch that holds more than that.
    fn more(&self) -> &'static str {
        if self.reads {
            "it served more than the two headlines and their readings asked of it"
        } else {
            "it served more than the two headlines asked of it"
        }
    }

    /// `place`'s headline as the watch in hand holds it, and for how
    /// long it stands: through its reading's `until` where the watch
    /// names the readings, and for the watch's length where it doesn't.
    fn served(&self, watch: &Held, place: &str) -> Option<Headline> {
        let head = watch.get(&format!("head:{place}"))?["head"].clone();
        let stands = if self.reads {
            let read = watch.get(&format!("read:{place}"));
            Stands::by(read.map(|read| &read["read"]))
        } else {
            Stands::Watched
        };
        Some(Headline { head, stands })
    }

    /// Judges each headline the watch holds by this daemon's own clock,
    /// each pace. One that says it is read and whose reading has run
    /// out is told as no reading, once, which the journal is told: a
    /// making judges the same each time, but none is told why, and a
    /// clock set back would bring the old count back into its span.
    /// A place found so is looked at again each pace too: another
    /// reading served it ahead of this clock, set back since cadence
    /// made it, comes to stand as the clock reaches that second, and
    /// no answer of cadence's marks the moment; and one the clock has
    /// passed whole, with no pace inside its span, ran out unseen and
    /// is kept as one that did. False where the hearer has gone.
    fn lapses(&mut self, held: &Held) -> bool {
        let now_ms = (self.now)();
        for place in PLACES {
            let Some(served) = self.served(held, place) else {
                continue;
            };
            if self.spent.iter().any(|(spent, _)| *spent == place) {
                if self.stands_again(place, &served, now_ms, REACHED) {
                    if !(self.tell)(Said::Head(place, Some(served))) {
                        return false;
                    }
                } else if !self.ran_out_on(place, &served) && served.ran_out(now_ms) {
                    self.keeps(place, &served);
                    // Cadence's own unread is its word, and needs none.
                    if served.read() {
                        let why = ended(served.stands, now_ms);
                        self.notes(place, &format!("{why}, {PASSED}"));
                    }
                }
                continue;
            }
            if !served.read() || !served.ran_out(now_ms) {
                continue;
            }
            self.spent.push((place, served.stands));
            let why = ended(served.stands, now_ms);
            self.notes(place, &format!("{why}, {HELD}"));
            // One served with no reading was told as none already.
            let told = served.stands != Stands::Never;
            let stands = Stands::Never;
            let none = Said::Head(place, Some(Headline { stands, ..served }));
            if told && !(self.tell)(none) {
                return false;
            }
        }
        true
    }

    /// Tells the journal `what` of `place`'s headline.
    fn notes(&mut self, place: &str, what: &str) {
        let socket = self.socket.display();
        (self.journal)(&format!(
            "agents: cadence's headline of {place} at {socket} {what}"
        ));
    }

    /// Whether `served` is one of the readings `place` was found run
    /// out on.
    fn ran_out_on(&self, place: &str, served: &Headline) -> bool {
        let mut kept = self.spent.iter().filter(|(spent, _)| *spent == place);
        kept.any(|(_, stands)| *stands == served.stands)
    }

    /// Keeps `served` among the readings `place` ran out on, the
    /// newest [`SPENT`] of them.
    fn keeps(&mut self, place: &'static str, served: &Headline) {
        let of_place = |(spent, _): &(&str, Stands)| *spent == place;
        self.spent.push((place, served.stands));
        let kept = self.spent.iter().filter(|one| of_place(one)).count();
        let oldest = self.spent.iter().position(of_place);
        if let Some(oldest) = oldest.filter(|_| kept > SPENT) {
            self.spent.remove(oldest);
        }
    }

    /// Whether `served` gives `place`, found run out, a reading again:
    /// cadence says it read, it is none of those the place ran out on
    /// and it stands now. The place is then held unread no longer,
    /// which the journal is told with `how` it came to: [`REREAD`] or
    /// [`REACHED`].
    fn stands_again(
        &mut self,
        place: &'static str,
        served: &Headline,
        now_ms: i64,
        how: &str,
    ) -> bool {
        let stands = served.read() && served.of_now(now_ms).is_some();
        if !stands || self.ran_out_on(place, served) {
            return false;
        }
        self.spent.retain(|(spent, _)| *spent != place);
        self.notes(place, how);
        true
    }

    /// `served` as it is told. A place whose reading ran out is no
    /// reading until cadence serves it, read, another that stands now,
    /// which the journal is then told: one served it since it ran out,
    /// back in its span by a clock set back, is still that old count,
    /// and another as old says nothing new.
    fn reread(&mut self, place: &'static str, served: Headline) -> Headline {
        if !self.spent.iter().any(|(spent, _)| *spent == place) {
            return served;
        }
        let now_ms = (self.now)();
        if self.stands_again(place, &served, now_ms, REREAD) {
            return served;
        }
        if !self.ran_out_on(place, &served) && served.ran_out(now_ms) {
            self.keeps(place, &served);
        }
        let stands = Stands::Never;
        Headline { stands, ..served }
    }

    /// Opens a watch, of the readings too where `reads`, and holds it
    /// until it ends.
    fn asks(&mut self, reads: bool) -> Ended {
        self.reads = reads;
        // An older cadence's headlines stand for as long as they are
        // held, whatever a reading before them did; the journal's word
        // that it is an older one is the word on those.
        if !reads {
            self.spent.clear();
        }
        match open(self.socket, self.pace, reads) {
            Ok(lines) => self.watched(lines),
            Err(why) => Ended::Broke(format!("it can't be asked: {why}")),
        }
    }

    /// Cadence is one from before it served when a headline was read:
    /// said in the journal once, until a watch serves the readings
    /// again, since nothing on screen tells its headlines apart.
    fn undated(&mut self) {
        if !std::mem::replace(&mut self.older, true) {
            let socket = self.socket.display();
            (self.journal)(&format!(
                "agents: cadence-spec at {socket} serves no record of when its headlines \
                 were read, so Health's Spec and what cadence counts in Asked For are taken \
                 as readings of now for as long as its watch is held; one brought up to \
                 date is read by those records from its next watch"
            ));
        }
    }

    /// The headlines aren't read, for `why`, the watch not held or held
    /// and unanswered: said in the journal once for each cause, however
    /// often it is tried again. What Asked For then says turns on
    /// whether cadence is on this machine at all (measured.rs), which
    /// this follower can't tell, so the line says both.
    fn went(&mut self, why: String) {
        if self.away.as_ref() != Some(&why) {
            let socket = self.socket.display();
            (self.journal)(&format!(
                "agents: cadence's headlines at {socket} aren't read, so Health's Spec is \
                 unread, and what open work counts is Asked For's floor where cadence is \
                 on this machine and its whole where it isn't: {why}"
            ));
            self.away = Some(why);
        }
    }

    /// The watch answers: said in the journal where it was said away.
    /// One that names the readings and is answered is no older cadence.
    fn answers(&mut self) {
        self.older &= !self.reads;
        if self.away.take().is_some() {
            let socket = self.socket.display();
            (self.journal)(&format!(
                "agents: cadence's headlines at {socket} are read again"
            ));
        }
    }

    /// Tells the journal how long cadence `took` to answer a watch,
    /// once a watch: until it does, a Health asked after a rest longer
    /// than its last reading stood says the unread mark.
    fn answered_in(&mut self, took: Duration) {
        let (socket, took) = (self.socket.display(), took.as_millis());
        (self.journal)(&format!("agents: cadence {TOOK} {took} ms, at {socket}"));
    }

    /// Follows the headlines while a place shows Health, until the
    /// hearer has gone.
    fn follows(&mut self) {
        loop {
            self.shows.wait_until_wanted();
            self.told = false;
            // Each watch names the readings first, so a cadence brought
            // up to date since the last is read by them; one that knows
            // none of them refuses at once, having told nothing.
            let mut ended = self.asks(true);
            if ended == Ended::Older {
                self.undated();
                ended = self.asks(false);
            }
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
    let now = || i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
    follow_paced(socket, shows, holds::PACE, now, tell, |line| {
        eprintln!("{line}");
    });
}

/// The same, a wait for a line and a wait to try again each `pace`
/// long, the clock read by `now`, and what the journal is told handed
/// to `journal`.
fn follow_paced(
    socket: &Path,
    shows: &Wanted,
    pace: Duration,
    now: fn() -> i64,
    tell: impl Fn(Said) -> bool,
    journal: impl FnMut(&str),
) {
    let mut follower = Follower {
        socket,
        shows,
        pace,
        tell,
        journal,
        reads: true,
        older: false,
        told: false,
        away: None,
        now,
        spent: Vec::new(),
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

    /// A clock stopped at a second every reading the cases serve stands
    /// at unless a case says otherwise, so none stops standing as a
    /// case's paces pass. A headline served with no reading stands at
    /// no second: a follower of the readings journals it at its first
    /// pace.
    fn at_rest() -> i64 {
        640_000
    }

    /// Says a place shows Health for as long as a case may wait, so the
    /// watch's own lapse never cuts short one that runs under load.
    fn shown(shows: &Wanted) {
        shows.want(Instant::now() + IN_TIME);
    }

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

    /// Cadence's record of when `place`'s headline was read, standing
    /// through the second `until` as Spec's does, six minutes and
    /// twenty seconds from its making.
    fn read(place: &str, until: u64) -> Value {
        let key = format!("read:{place}");
        json!({"key": key, "kind": "read", "read": {"key": key, "place": place,
            "made": until - 380, "until": until}})
    }

    /// How long a headline stands beside the record [`read`] makes.
    fn through(until: u64) -> Stands {
        let made = until - 380;
        Stands::Span { made, until }
    }

    /// What is told of `place` where the watch holds the headline
    /// `record` is, standing as `stands`.
    fn told(place: &'static str, record: &Value, stands: Stands) -> Said {
        let head = record["head"].clone();
        Said::Head(place, Some(Headline { head, stands }))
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
            follow_paced(&socket, &wanted, pace, at_rest, tell, |line| {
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
        shown(shows);
        let (mut answering, asks) = accepted(cadence);
        let mut asks = asks.lines();
        let _ = asks.next().expect("a hello");
        let watch = asks.next().expect("a watch").expect("its line");
        assert_eq!(
            serde_json::from_str::<Value>(&watch).expect("a watch in JSON"),
            json!({"id": 2, "ask": "watch", "kind": ["head", "read"],
                "place": ["spec", "asked"]}),
            "both headlines on the one watch with when each was read, and no place's rows"
        );
        writeln!(answering, r#"{{"id": 1, "version": 1}}"#).expect("the hello answered");
        let records = json!({"id": 2, "records": [head("spec", 2), read("spec", 900)]});
        writeln!(answering, "{records}").expect("the watch answered");
        assert_eq!(
            told_next(heard),
            Some(told("spec", &head("spec", 2), through(900))),
            "Spec's headline is told once as cadence serves it, standing through the second \
             its reading says, and Asked For's, not served, isn't"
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
        shown(shows);
        let (mut answering, mut asks) = accepted(cadence);
        let records = json!({"id": 2, "records": [head("asked", 0)]});
        writeln!(answering, "{records}").expect("the watch answered");
        assert_eq!(
            told_next(heard),
            Some(told("asked", &head("asked", 0), Stands::Never)),
            "the headline told while a place shows Health, no reading of now where a watch \
             that names the readings serves it with none"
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
        shown(&stood.shows);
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
        shown(&stood.shows);
        let (mut answering, _asks) = accepted(&stood.cadence);
        let noted = stood.journal.recv_timeout(IN_TIME).ok();
        let noted = noted.expect("a watch left unanswered is said in the journal");
        assert!(
            noted.ends_with("it took the watch and hasn't answered it"),
            "as a cadence-spec systemd holds the socket for and can't start: {noted}"
        );
        let records = json!({"id": 2, "records": [head("spec", 0)]});
        writeln!(answering, "{records}").expect("the watch answered at last");
        let again = stood.journal.recv_timeout(IN_TIME).ok();
        assert!(
            again
                .as_deref()
                .is_some_and(|line| line.ends_with("are read again")),
            "and so is its answering again, once: {again:?}"
        );
    }

    /// A follower at [`PACE`] that has held no watch yet.
    fn follower<T: Fn(Said) -> bool, J: FnMut(&str)>(
        shows: &Wanted,
        tell: T,
        journal: J,
    ) -> Follower<'_, T, J> {
        Follower {
            socket: Path::new(SOCKET),
            shows,
            pace: PACE,
            tell,
            journal,
            reads: false,
            older: false,
            told: false,
            away: None,
            now: at_rest,
            spent: Vec::new(),
        }
    }

    /// What the journal's lines say after the socket they name.
    fn ends(noted: &[String]) -> Vec<&str> {
        let ends = noted.iter();
        let ends = ends.filter_map(|line| line.split("cadence-spec.sock ").nth(1));
        ends.collect()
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
        let (ended, said, _) = watched_noting(lines, shows, ends);
        (ended, said)
    }

    /// The same, and what the journal was told of it.
    fn watched_noting(
        lines: BufReader<UnixStream>,
        shows: &Wanted,
        ends: impl Fn(&Said) -> bool,
    ) -> (Ended, Vec<Said>, Vec<String>) {
        let said = std::cell::RefCell::new(Vec::new());
        let noted = std::cell::RefCell::new(Vec::new());
        let tell = |one| {
            let gone = ends(&one);
            said.borrow_mut().push(one);
            !gone
        };
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        let ended = follower(shows, tell, note).watched(lines);
        (ended, said.into_inner(), noted.into_inner())
    }

    #[test]
    fn only_a_watch_never_answered_is_said_unanswered_however_quiet_one_goes_after() {
        // The hearer goes at the fourth pace, past the two a watch may
        // go unanswered.
        let paces = std::cell::Cell::new(0);
        let fourth = |one: &Said| {
            paces.set(paces.get() + usize::from(*one == Said::Still));
            paces.get() == 4
        };
        let wanted = Wanted::default();
        shown(&wanted);
        let (mut cadence, lines) = pair();
        let records = json!({"id": 2, "records": []});
        writeln!(cadence, "{records}\n{records}").expect("cadence answers with nothing held");
        let (ended, _, noted) = watched_noting(lines, &wanted, fourth);
        let [line] = noted.as_slice() else {
            panic!("a watch answered twice is one line of how long the first took: {noted:?}");
        };
        assert!(
            ended == Ended::Gone
                && line.contains(TOOK)
                && line.ends_with(" ms, at cadence-spec.sock"),
            "a cadence that answered and has no more to say is as it should be: {line}"
        );
        paces.set(0);
        let (mut cadence, lines) = pair();
        writeln!(cadence, r#"{{"id": 1, "version": 1}}"#).expect("only the hello answered");
        let (ended, _, noted) = watched_noting(lines, &wanted, fourth);
        let [line] = noted.as_slice() else {
            panic!("four paces unanswered are one line in the journal: {noted:?}");
        };
        assert!(
            ended == Ended::Gone && line.ends_with("it took the watch and hasn't answered it"),
            "the hello's answer is none of the watch's, and the watch is held on: {line}"
        );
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
                    told("asked", &head("asked", 0), Stands::Watched),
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
                r#"{"id": 2, "error": {"code": "refused", "message": 7}}"#,
                "cadence refused the watch: refused",
            ),
            (
                r#"{"id": 2, "error": {"code": "refused", "message": " "}}"#,
                "cadence refused the watch: refused",
            ),
            (
                r#"{"id": 2, "error": "no kind\n  of that name"}"#,
                "cadence refused the watch: no kind of that name",
            ),
            (
                r#"{"id": 2, "error": ["refused"]}"#,
                "cadence refused the watch: it gave no reason",
            ),
            (
                r#"{"id": 2, "error": {"code": "unknown-kind", "message": "no kind head here"}}"#,
                "cadence refused the watch: no kind head here",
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
            Next::End(why) | Next::Older(why) => Some(why),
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
        // On a thread of its own, so a watch such a peer holds for good
        // fails this case rather than holding the build.
        let (ending, ended) = mpsc::channel();
        thread::spawn(move || ending.send(watched(lines, &Wanted::default(), |_| false)));
        assert_eq!(
            ended.recv_timeout(IN_TIME).ok(),
            Some((Ended::Lapsed, Vec::new())),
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
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        let mut follower = follower(&shows, |_| true, note);
        follower.answers();
        for why in ["cadence hung up", "cadence hung up", "it can't be asked"] {
            follower.went(why.to_owned());
        }
        follower.answers();
        follower.answers();
        drop(follower);
        let noted = noted.into_inner();
        assert_eq!(
            ends(&noted),
            [
                "aren't read, so Health's Spec is unread, and what open work counts is \
                 Asked For's floor where cadence is on this machine and its whole where it \
                 isn't: cadence hung up",
                "aren't read, so Health's Spec is unread, and what open work counts is \
                 Asked For's floor where cadence is on this machine and its whole where it \
                 isn't: it can't be asked",
                "are read again"
            ],
            "a cause that repeats is said once, another is said, and answering again is said \
             only after a watch that went: {noted:?}"
        );
    }

    #[test]
    fn a_cadence_that_serves_more_than_was_asked_each_try_is_said_once_in_the_journal() {
        let both = [head("spec", 1), head("asked", 0)];
        let (said, noted) = Default::default();
        let (said, noted): (
            &std::cell::RefCell<Vec<Said>>,
            &std::cell::RefCell<Vec<String>>,
        ) = (&said, &noted);
        // No place shows Health, so a watch is let go at its first pace,
        // each line it was sent read by then.
        let shows = Wanted::default();
        let tell = |one| {
            said.borrow_mut().push(one);
            true
        };
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        let mut follower = follower(&shows, tell, note);
        for served in ["records", "changed"] {
            let (mut cadence, lines) = pair();
            let more = [&both[..], &[head("calendar", 0)]].concat();
            writeln!(cadence, "{}", json!({"id": 2, served: more})).expect("more served");
            let Ended::Broke(why) = follower.watched(lines) else {
                panic!("a watch that serves a third record is ended, {served}");
            };
            // As the follower does of a watch that broke.
            follower.went(why);
        }
        let (mut cadence, lines) = pair();
        writeln!(cadence, "{}", json!({"id": 2, "records": both})).expect("both served");
        assert_eq!(
            follower.watched(lines),
            Ended::Lapsed,
            "both headlines at once are what was asked, so that watch is held"
        );
        drop(follower);
        assert_eq!(
            *said.borrow(),
            [
                told("spec", &both[0], Stands::Watched),
                told("asked", &both[1], Stands::Watched)
            ],
            "and told, where nothing of a watch that served a third was"
        );
        assert_eq!(
            ends(&noted.borrow()),
            [
                "aren't read, so Health's Spec is unread, and what open work counts is \
                 Asked For's floor where cadence is on this machine and its whole where it \
                 isn't: it served more than the two headlines asked of it",
                "are read again"
            ],
            "two tries that served more are one line, and none says such a cadence answers"
        );
    }

    #[test]
    fn a_headline_is_a_reading_of_now_only_through_the_second_its_reading_stands_until() {
        let head = json!({"out": 0, "unread": false});
        let standing = |stands: Stands| Headline {
            head: head.clone(),
            stands,
        };
        let read = standing(through(900));
        assert_eq!(
            [519_999, 520_000, 900_999, 901_000].map(|now_ms| read.of_now(now_ms).is_some()),
            [false, true, true, false],
            "from the second it was made through the whole of the second cadence says, by \
             this daemon's clock: not before it, as a clock set back since reads, and not \
             a second past it"
        );
        let unmade = Stands::Span { made: 0, until: 0 };
        assert_eq!(
            [0, -1].map(|now_ms| standing(unmade).of_now(now_ms).is_some()),
            [true, false],
            "a clock behind the epoch is no second, the epoch's own least of all"
        );
        let by = |read: Value| Stands::by(Some(&read));
        assert_eq!(
            [
                by(json!({"made": 5, "until": 9})),
                by(json!({"made": 5})),
                by(json!({"made": 5, "until": 9.5})),
                by(json!({"made": -5, "until": 9})),
                Stands::by(None),
            ],
            [
                Stands::Span { made: 5, until: 9 },
                Stands::Never,
                Stands::Never,
                Stands::Never,
                Stands::Never
            ],
            "a reading stands by its two whole seconds, and one that says either as \
             anything else, or isn't there, stands at no time"
        );
        assert_eq!(
            standing(Stands::Never).of_now(0),
            None,
            "one a cadence that serves readings served with none is no reading at any time"
        );
        assert_eq!(
            standing(Stands::Watched).of_now(i64::MAX),
            Some(&head),
            "an older cadence's stands for as long as it is held, as it says no time"
        );
        assert_eq!(
            [519_999, 520_000, 900_999, 901_000, -1].map(|now_ms| read.ran_out(now_ms)),
            [false, false, false, true, false],
            "it has run out only past the whole of its last second: before its making \
             the clock was set back, and it stands again as the clock reaches it"
        );
        assert_eq!(
            [Stands::Never, Stands::Watched].map(|stands| standing(stands).ran_out(0)),
            [true, false],
            "one served with no reading has, and an older cadence's never does"
        );
    }

    /// What a follower whose watch names the readings tells of the
    /// watch `lines` is of, each word that the watch still stands left
    /// out, until `last` says a telling is the last a case waits for,
    /// and how the watch ended.
    fn watched_reading(
        lines: BufReader<UnixStream>,
        last: impl Fn(&Said) -> bool,
    ) -> (Ended, Vec<Said>) {
        let said = std::cell::RefCell::new(Vec::new());
        let wanted = Wanted::default();
        shown(&wanted);
        let tell = |one: Said| {
            let more = !last(&one);
            if one != Said::Still {
                said.borrow_mut().push(one);
            }
            more
        };
        let mut reading = follower(&wanted, tell, |_: &str| {});
        reading.reads = true;
        let ended = reading.watched(lines);
        drop(reading);
        (ended, said.into_inner())
    }

    /// Sends `answer` as one line in one write. A value printed straight
    /// to the socket is written a piece at a time, and the pieces of a
    /// few answers this long fill it before anything reads them.
    fn sent(cadence: &mut UnixStream, answer: &Value) {
        let line = format!("{answer}\n");
        cadence.write_all(line.as_bytes()).expect("cadence answers");
    }

    #[test]
    fn a_reading_that_stops_standing_is_no_reading_until_cadence_reads_its_place_again() {
        use std::cell::{Cell, RefCell};
        use std::sync::atomic::{AtomicI64, Ordering};
        static CLOCK: AtomicI64 = AtomicI64::new(640_000);
        fn clock() -> i64 {
            CLOCK.load(Ordering::SeqCst)
        }
        let (cadence, lines) = pair();
        let cadence = RefCell::new(cadence);
        let answers = |answer: Value| sent(&mut cadence.borrow_mut(), &answer);
        // Asked For's place is one cadence says it hasn't read, beside
        // a reading that runs out as Spec's does.
        let mut unread = head("asked", 0);
        unread["head"]["unread"] = json!(true);
        let first = [
            head("spec", 1),
            read("spec", 900),
            unread,
            read("asked", 700),
        ];
        answers(json!({"id": 2, "records": first}));
        let (said, noted) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let paces = Cell::new(0);
        // Each telling is answered by what happens next: the clock runs
        // past both readings; three paces on it is set back into their
        // spans and cadence, read no further, moves Spec's headline
        // alone; cadence serves a reading older still; then the one
        // that ran out; then it reads again.
        let tell = |one: Said| {
            if one == Said::Still {
                paces.set(paces.get() + u8::from(said.borrow().len() == 3));
                if paces.get() == 3 && said.borrow().len() == 3 {
                    CLOCK.store(640_000, Ordering::SeqCst);
                    answers(json!({"id": 2, "changed": [head("spec", 3)]}));
                }
                return true;
            }
            said.borrow_mut().push(one);
            match said.borrow().len() {
                2 => CLOCK.store(901_000, Ordering::SeqCst),
                4 => answers(json!({"id": 2, "changed": [read("spec", 600)]})),
                5 => answers(json!({"id": 2, "changed": [read("spec", 900)]})),
                6 => answers(json!({"id": 2, "changed": [read("spec", 1000)]})),
                7 => return false,
                _ => {}
            }
            true
        };
        let wanted = Wanted::default();
        shown(&wanted);
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        let mut reading = follower(&wanted, tell, note);
        (reading.reads, reading.now) = (true, clock);
        assert_eq!(
            reading.watched(lines),
            Ended::Gone,
            "held until its hearer goes"
        );
        drop(reading);
        assert_eq!(
            said.into_inner(),
            [
                told("spec", &first[0], through(900)),
                told("asked", &first[2], through(700)),
                told("spec", &first[0], Stands::Never),
                told("spec", &head("spec", 3), Stands::Never),
                told("spec", &head("spec", 3), Stands::Never),
                told("spec", &head("spec", 3), Stands::Never),
                told("spec", &head("spec", 3), through(1000)),
            ],
            "past its last second Spec's is told as no reading, once though paces pass, \
             and a place cadence hasn't read isn't; it stays none though the clock comes \
             back into its span and the headline moves, under a reading older still and \
             under the one that ran out; read again, it stands through the new second"
        );
        let noted = noted.into_inner();
        assert_eq!(
            ends(&noted),
            [
                "stood until second 900 and it is second 901, so Health holds it unread \
                 until it has a reading again",
                "is read again"
            ],
            "the journal is told once as a reading runs out and once as cadence reads \
             again: {noted:?}"
        );
        let mut of_a_place = noted.iter().filter(|line| !line.contains(TOOK));
        let of_spec = of_a_place.all(|line| line.contains("headline of spec "));
        assert!(
            of_spec,
            "each line of a place names Spec's alone: {noted:?}"
        );
    }

    #[test]
    fn a_reading_run_out_stays_so_at_the_next_watch_and_is_forgotten_under_an_older_cadence() {
        let stood = followed("spent", PACE, SOCKET);
        let (cadence, heard) = (&stood.cadence, &stood.heard);
        shown(&stood.shows);
        // Spec's reading ran out before the second the cases' clock is
        // stopped at, and Asked For's headline comes with none.
        let served = [head("spec", 2), read("spec", 600), head("asked", 0)];
        let records = json!({"id": 2, "records": served});
        let none = |place, record| Some(told(place, record, Stands::Never));
        let gone = ["spec", "asked"].map(|place| Some(Said::Head(place, None)));
        let (mut answering, asks) = accepted(cadence);
        sent(&mut answering, &records);
        assert_eq!(
            [told_next(heard), told_next(heard), told_next(heard)],
            [
                Some(told("spec", &served[0], through(600))),
                none("asked", &served[2]),
                none("spec", &served[0])
            ],
            "each is told as served, then Spec's as no reading a pace on"
        );
        drop((answering, asks));
        assert_eq!(
            [told_next(heard), told_next(heard)],
            gone,
            "Asked For's, told as no reading already, isn't told so again"
        );
        let (mut answering, asks) = accepted(cadence);
        sent(&mut answering, &records);
        assert_eq!(
            [told_next(heard), told_next(heard)],
            [none("spec", &served[0]), none("asked", &served[2])],
            "asked again, a cadence that hung serves the reading that ran out, which is \
             no reading from the first"
        );
        drop((answering, asks));
        assert_eq!([told_next(heard), told_next(heard)], gone, "taken back");
        let (mut refusing, _asked) = accepted(cadence);
        sent(
            &mut refusing,
            &json!({"id": 2, "error": {"code": "unknown-kind"}}),
        );
        let (mut answering, _asks) = accepted(cadence);
        sent(&mut answering, &json!({"id": 2, "records": served[..1]}));
        assert_eq!(
            told_next(heard),
            Some(told("spec", &served[0], Stands::Watched)),
            "an older cadence's headline stands for as long as it is held"
        );
        let noted = stood.journal.try_iter();
        let noted: Vec<String> = noted.filter(|line| line.contains("headline of")).collect();
        assert_eq!(
            ends(&noted),
            [
                "stood until second 600 and it is second 640, so Health holds it unread \
                 until it has a reading again",
                "came with no reading, so Health holds it unread until it has a reading \
                 again"
            ],
            "each place is said once, by its own cause, not again at the watch after, \
             and an older cadence's headlines aren't said to be read again: {noted:?}"
        );
    }

    thread_local! {
        /// A clock a case sets for a follower it calls itself, each
        /// case's thread its own.
        static SET: std::cell::Cell<i64> = const { std::cell::Cell::new(640_000) };
    }

    fn set() -> i64 {
        SET.get()
    }

    /// What a case keeps of a follower it calls itself: what was told
    /// and the journal's lines.
    type Kept = (
        std::cell::RefCell<Vec<Said>>,
        std::cell::RefCell<Vec<String>>,
    );

    /// A follower of the readings on the clock a case sets, never
    /// sent off to watch: a case calls its paces and its answers
    /// itself, in the order it means.
    fn called<'a>(
        shows: &'a Wanted,
        (said, noted): &'a Kept,
    ) -> Follower<'a, impl Fn(Said) -> bool + 'a, impl FnMut(&str) + 'a> {
        let tell = |one: Said| {
            said.borrow_mut().push(one);
            true
        };
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        // Each case begins at second 640, whatever a case before it on
        // this thread left the clock at.
        SET.set(640_000);
        let mut reading = follower(shows, tell, note);
        (reading.reads, reading.now) = (true, set);
        reading
    }

    /// The journal's lines from the place each names.
    fn of_places(noted: &[String]) -> Vec<&str> {
        let lines = noted.iter();
        lines
            .filter_map(|line| line.split("headline of ").nth(1))
            .collect()
    }

    #[test]
    fn a_place_read_again_can_run_out_again_and_leaves_the_other_place_held() {
        let (kept, wanted) = (Kept::default(), Wanted::default());
        let mut reading = called(&wanted, &kept);
        // Both places' readings ran out before second 640.
        let served = [
            head("spec", 1),
            read("spec", 600),
            head("asked", 2),
            read("asked", 500),
        ];
        let mut held = Held::default();
        held.took(&json!({"records": served}));
        assert!(reading.lapses(&held), "its hearer stays");
        let again = Headline {
            head: served[0]["head"].clone(),
            stands: through(1000),
        };
        let mut unread = again.clone();
        unread.head["unread"] = json!(true);
        let none = Headline {
            stands: Stands::Never,
            ..unread.clone()
        };
        assert_eq!(
            [
                reading.reread("spec", unread),
                reading.reread("spec", again.clone())
            ],
            [none, again],
            "a reading that stands frees its place only once cadence says it read"
        );
        held.took(&json!({"changed": [read("spec", 1000)]}));
        assert_eq!(
            reading.spent,
            [("asked", through(500))],
            "Spec is held unread no longer, and Asked For, not read again, still is"
        );
        assert!(reading.lapses(&held), "a pace with nothing run out");
        SET.set(1_001_000);
        assert!(reading.lapses(&held) && reading.lapses(&held), "two paces");
        drop(reading);
        let (said, noted) = kept;
        let lapsed = |place, record| told(place, record, Stands::Never);
        assert_eq!(
            said.into_inner(),
            [
                lapsed("spec", &served[0]),
                lapsed("asked", &served[2]),
                lapsed("spec", &served[0])
            ],
            "Spec's new reading runs out in its turn and is told so once, and Asked \
             For's, held all along, isn't told again"
        );
        let unread = "so Health holds it unread until it has a reading again";
        let noted = noted.into_inner();
        assert_eq!(
            of_places(&noted),
            [
                format!("spec at {SOCKET} stood until second 600 and it is second 640, {unread}"),
                format!("asked at {SOCKET} stood until second 500 and it is second 640, {unread}"),
                format!("spec at {SOCKET} is read again"),
                format!("spec at {SOCKET} stood until second 1000 and it is second 1001, {unread}"),
            ],
            "each lapse and the one re-reading are journalled once, by the place's name"
        );
    }

    #[test]
    fn a_reading_served_ahead_of_the_clock_stands_as_the_clock_reaches_its_making() {
        let (kept, wanted) = (Kept::default(), Wanted::default());
        let mut reading = called(&wanted, &kept);
        let served = [head("spec", 1), read("spec", 600)];
        let mut held = Held::default();
        held.took(&json!({"records": served}));
        assert!(reading.lapses(&held), "its hearer stays");
        // Cadence read again, and the clock was set back since: the
        // new reading was made at second 720, eighty ahead.
        let ahead = Headline {
            head: served[0]["head"].clone(),
            stands: through(1100),
        };
        let none = Headline {
            stands: Stands::Never,
            ..ahead.clone()
        };
        assert_eq!(
            reading.reread("spec", ahead),
            none,
            "before its making it is no reading yet"
        );
        held.took(&json!({"changed": [read("spec", 1100)]}));
        assert!(reading.lapses(&held), "a pace with the clock still behind");
        assert_eq!(
            reading.spent,
            [("spec", through(600))],
            "it hasn't run out, so it isn't kept as one that did, and the place stays held"
        );
        SET.set(720_000);
        assert!(reading.lapses(&held) && reading.lapses(&held), "two paces");
        drop(reading);
        let (said, noted) = kept;
        assert_eq!(
            said.into_inner(),
            [
                told("spec", &served[0], Stands::Never),
                told("spec", &served[0], through(1100))
            ],
            "as the clock reaches its making it is told as the reading it is, once, \
             with no answer of cadence's to mark the moment"
        );
        assert_eq!(
            ends(&noted.into_inner()),
            [
                "stood until second 600 and it is second 640, so Health holds it unread \
                 until it has a reading again",
                "stands again, this clock having reached the second its reading was made"
            ],
            "and the journal says the clock reached it, once"
        );
    }

    #[test]
    fn a_reading_served_ahead_that_the_clock_passes_whole_is_kept_as_run_out() {
        let (kept, wanted) = (Kept::default(), Wanted::default());
        let mut reading = called(&wanted, &kept);
        let served = [head("spec", 1), read("spec", 600)];
        let mut held = Held::default();
        held.took(&json!({"records": served}));
        assert!(reading.lapses(&held), "its hearer stays");
        // Served ahead, made at second 720; then the clock leaps past
        // its last second with no pace inside its span.
        let ahead = Headline {
            head: served[0]["head"].clone(),
            stands: through(1100),
        };
        reading.reread("spec", ahead);
        held.took(&json!({"changed": [read("spec", 1100)]}));
        SET.set(1_101_000);
        assert!(reading.lapses(&held) && reading.lapses(&held), "two paces");
        assert_eq!(
            reading.spent,
            [("spec", through(600)), ("spec", through(1100))],
            "it ran out unseen, and is kept as one that did, once"
        );
        // The clock comes back into its span.
        SET.set(800_000);
        assert!(reading.lapses(&held), "a pace");
        drop(reading);
        let (said, noted) = kept;
        assert_eq!(
            said.into_inner(),
            [told("spec", &served[0], Stands::Never)],
            "the place stays unread: that span's count is an old one by then"
        );
        assert_eq!(
            ends(&noted.into_inner()),
            [
                "stood until second 600 and it is second 640, so Health holds it unread \
                 until it has a reading again",
                "stood until second 1100 and it is second 1101, a reading this clock \
                 passed whole, so Health still holds it unread"
            ],
            "and the journal says which reading was passed, once, so its last word of \
             the place names the seconds that hold it"
        );
    }

    #[test]
    fn a_place_keeps_the_newest_eight_readings_it_ran_out_on_and_no_other_places() {
        let (kept, wanted) = (Kept::default(), Wanted::default());
        let mut reading = called(&wanted, &kept);
        let served = [
            head("spec", 1),
            read("spec", 400),
            head("asked", 2),
            read("asked", 390),
        ];
        let mut held = Held::default();
        held.took(&json!({"records": served}));
        assert!(reading.lapses(&held), "its hearer stays");
        let of = |until: u64| Headline {
            head: served[2]["head"].clone(),
            stands: through(until),
        };
        let none = |until: u64| Headline {
            stands: Stands::Never,
            ..of(until)
        };
        // Eight more of Asked For's, each run out as it is served. Its
        // oldest is the second kept, behind Spec's one: a ninth that
        // pushed the first kept out would take Spec's.
        for until in 391..=398 {
            assert_eq!(reading.reread("asked", of(until)), none(until), "{until}");
        }
        let newest = (391..=398).map(|until| ("asked", through(until)));
        let newest: Vec<_> = [("spec", through(400))].into_iter().chain(newest).collect();
        assert_eq!(
            reading.spent, newest,
            "the ninth pushes Asked For's oldest out, and never Spec's one"
        );
        // One of the eight served again while it stands run out.
        assert_eq!(reading.reread("asked", of(395)), none(395));
        assert_eq!(reading.spent, newest, "one kept already isn't kept twice");
        // And again, the clock set back into it.
        SET.set(395_000);
        assert_eq!(
            [
                reading.reread("asked", of(395)),
                reading.reread("asked", of(395))
            ],
            [none(395), none(395)],
            "a kept one is the old count it was, though it stands by the clock"
        );
        assert_eq!(reading.spent, newest, "and it stays the one kept");
        drop(reading);
        let (said, noted) = kept;
        assert_eq!(
            (said.into_inner().len(), noted.into_inner().len()),
            (2, 2),
            "the two lapses are all that is told or journalled"
        );
    }

    #[test]
    fn a_watch_of_the_readings_tells_a_place_once_as_its_headline_or_its_reading_moves() {
        let (mut cadence, lines) = pair();
        let first = [head("spec", 1), read("spec", 900), head("asked", 0)];
        let unread = json!({"key": "head:spec", "head": {"key": "head:spec", "unread": true}});
        for answer in [
            json!({"id": 2, "records": &first}),
            json!({"id": 2, "changed": [read("spec", 1000)]}),
            json!({"id": 2, "changed": [&unread], "gone": ["read:spec"]}),
        ] {
            sent(&mut cadence, &answer);
        }
        let gone_unread = |one: &Said| {
            let Said::Head("spec", Some(served)) = one else {
                return false;
            };
            served.head["unread"] == true
        };
        let (ended, said) = watched_reading(lines, gone_unread);
        assert_eq!(ended, Ended::Gone, "held until its hearer goes");
        assert_eq!(
            said,
            [
                told("spec", &first[0], through(900)),
                told("asked", &first[2], Stands::Never),
                told("spec", &first[0], through(1000)),
                told("spec", &unread, Stands::Never),
            ],
            "a headline and its reading in one answer are one telling; a headline served \
             with no reading stands at no time; a reading cadence renews is told with the \
             headline it is of; and one gone as its headline turns unread is told once"
        );
    }

    #[test]
    fn a_watch_of_the_readings_holds_four_records_and_ends_on_a_fifth_or_an_older_cadence() {
        let four = [
            head("spec", 1),
            read("spec", 900),
            head("asked", 0),
            read("asked", 660),
        ];
        let (mut cadence, lines) = pair();
        let more = [&four[..], &[head("calendar", 0)]].concat();
        sent(&mut cadence, &json!({"id": 2, "records": more}));
        let fifth = "it served more than the two headlines and their readings asked of it";
        assert_eq!(
            watched_reading(lines, |_| false),
            (Ended::Broke(fifth.to_owned()), Vec::new()),
            "a fifth record is more than was asked, and nothing of that watch is told"
        );
        let (mut cadence, lines) = pair();
        sent(&mut cadence, &json!({"id": 2, "records": &four}));
        let (ended, said) = watched_reading(lines, |one| matches!(one, Said::Head("asked", _)));
        assert_eq!(
            (ended, said),
            (
                Ended::Gone,
                vec![
                    told("spec", &four[0], through(900)),
                    told("asked", &four[2], through(660))
                ]
            ),
            "both headlines and both readings are what was asked, each place told once"
        );
        let (mut cadence, lines) = pair();
        let refused = json!({"id": 2, "error": {"code": "unknown-kind",
            "message": "no kind read here"}});
        sent(&mut cadence, &refused);
        assert_eq!(
            watched_reading(lines, |_| false),
            (Ended::Older, Vec::new()),
            "a cadence that keeps no such kind is an older one, and no broken watch"
        );
    }

    #[test]
    fn an_older_cadence_is_asked_for_its_headlines_alone_and_read_while_its_watch_is_held() {
        // At the follower's own pace: nothing here waits one out, and a
        // short one would have a loaded machine's stall said unanswered.
        let stood = followed("older", holds::PACE, SOCKET);
        shown(&stood.shows);
        let (mut answering, asks) = accepted(&stood.cadence);
        let mut asks = asks.lines();
        let _ = asks.next().expect("a hello");
        let _ = asks.next().expect("a watch that names the readings");
        let refused = json!({"id": 2, "error": {"code": "unknown-kind",
            "message": "no kind read here"}});
        writeln!(answering, "{refused}").expect("the watch refused");
        let (mut answering, again) = accepted(&stood.cadence);
        let mut again = again.lines();
        let _ = again.next().expect("a hello");
        let watch = again.next().expect("a watch").expect("its line");
        assert_eq!(
            serde_json::from_str::<Value>(&watch).expect("a watch in JSON"),
            json!({"id": 2, "ask": "watch", "kind": "head", "place": ["spec", "asked"]}),
            "asked again at once for the headlines alone, as before it served readings"
        );
        let records = json!({"id": 2, "records": [head("spec", 0)]});
        writeln!(answering, "{records}").expect("the watch answered");
        assert_eq!(
            told_next(&stood.heard),
            Some(told("spec", &head("spec", 0), Stands::Watched)),
            "and its headline stands for as long as that watch is held"
        );
        let noted = stood.journal.try_iter().filter(|line| !line.contains(TOOK));
        let noted: Vec<String> = noted.collect();
        let [line] = noted.as_slice() else {
            panic!("an older cadence is one line in the journal, and no watch gone: {noted:?}");
        };
        assert!(
            line.contains("serves no record of when its headlines were read"),
            "which says what it can't tell: {line}"
        );
    }

    #[test]
    fn an_older_cadence_is_said_once_and_asked_for_its_readings_again_at_each_watch() {
        let noted = std::cell::RefCell::new(Vec::new());
        let shows = Wanted::default();
        let note = |line: &str| noted.borrow_mut().push(line.to_owned());
        let mut follower = follower(&shows, |_| true, note);
        follower.undated();
        // Its headlines alone answered: still the older one.
        follower.answers();
        follower.undated();
        follower.reads = true;
        follower.answers();
        follower.undated();
        drop(follower);
        let noted = noted.into_inner();
        assert_eq!(
            noted.len(),
            2,
            "said once while its watches serve headlines alone, and again only after a \
             watch that served the readings: {noted:?}"
        );
        let stood = followed("older-again", PACE, SOCKET);
        shown(&stood.shows);
        let unknown = json!({"id": 2, "error": {"code": "unknown-kind"}});
        let mut kinds = Vec::new();
        for older in [true, false, false] {
            let (mut answering, asks) = accepted(&stood.cadence);
            let watch = asks.lines().nth(1).expect("a watch").expect("its line");
            let watch: Value = serde_json::from_str(&watch).expect("a watch in JSON");
            kinds.push(watch["kind"].clone());
            if older {
                writeln!(answering, "{unknown}").expect("the watch refused");
            }
            // Dropped here, the watch ends as cadence hanging up.
        }
        assert_eq!(
            kinds,
            [
                json!(["head", "read"]),
                json!("head"),
                json!(["head", "read"])
            ],
            "refused, its headlines alone are asked for at once; the watch after that \
             names the readings again, so a cadence brought up to date is read by them"
        );
    }
}
