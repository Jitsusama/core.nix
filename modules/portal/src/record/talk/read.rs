//! A session's talk read on a thread of its own, so a window never
//! waits on a log: it is told the talk's newest stretch, then what
//! the talk gains, and the talk before it only as it asks, each as
//! data in the order it happened. Whoever draws a session reads it
//! through this and never opens a log, nor asks a node.
//!
//! An ask is made once and answered by the stretch asked for.
//! Where the talk gives none of it, why is said and the read asks
//! again itself, after twice as long each time, until it comes:
//! whoever draws the talk keeps no clock for it, and two that
//! draw one wait alike. An ask made while one is still owed is
//! that same ask tried at once: it counts as a try, and the one
//! stretch answers both. A newest stretch said again takes the
//! place of all that was said before it, asks among them: he went
//! back in the talk, or its log was written anew. Dropped, the
//! read stops.
//!
//! A session on this machine is read from its log, and one on
//! another from the realm's node, by the same loop and in the
//! same words. They differ where they fail. A log that can't be
//! read on was written anew, so its talk is read from its newest
//! again. A node that gives no answer has only stopped answering:
//! the talk said so far stands, that it stopped is said once, and
//! it is asked on, less and less often, until it answers, which
//! is said too. A node
//! may also say what a talk gains as it is written, where a log
//! is looked at each beat: whether it does is said as it comes
//! to be so, since a talk asked for every other second stands
//! that far behind its session. A node that follows a talk may
//! say too the message its session writes now, before its log
//! holds it (`writing`), which is said after the entries that
//! came with it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::here::{Gained, Here};
use super::why::Why;
use super::writing::Writing;
use super::{Entry, Stretch};
use crate::record::far::Afar;
use crate::wrote;

/// How long the read waits on an ask before it looks at what the
/// talk gained: no longer than he'd notice a reply come late.
const BEAT: Duration = Duration::from_millis(250);

/// How long it waits before it looks again for a log it couldn't
/// read: a session's log is first written at its first message.
const AGAIN: Duration = Duration::from_secs(1);

/// How a log on this machine is read: looked for each second
/// while it isn't there, which costs a listing of its folder.
const HERE: Pace = Pace {
    beat: BEAT,
    again: AGAIN,
    most: AGAIN,
};

/// How the realm's node is asked: again after a second where it
/// gave no talk, then after twice as long each time, up to a
/// minute. A link coming up or a node restarting answers within
/// seconds, and an ask for another machine's session holds a
/// link while the node waits on it.
const AFAR: Pace = Pace {
    beat: BEAT,
    again: AGAIN,
    most: Duration::from_secs(60),
};

/// How often a talk is read.
#[derive(Clone, Copy)]
struct Pace {
    /// How long an ask is waited on before what the talk gained
    /// is looked at.
    beat: Duration,
    /// How long a talk that couldn't be read is left before it is
    /// tried again, at first and at the most: twice as long each
    /// time between them.
    again: Duration,
    most: Duration,
}

impl Pace {
    /// How long a talk that couldn't be read `tries` times running
    /// is left before the next.
    fn left(self, tries: u32) -> Duration {
        let twice = 1 << tries.saturating_sub(1).min(16);
        self.again.saturating_mul(twice).min(self.most)
    }
}

/// Why a talk isn't read, once that was said, and how many times
/// running it couldn't be.
#[derive(Default)]
struct Lacked {
    why: Option<Why>,
    tries: u32,
}

/// A stretch asked for that the talk gave none of: how many times
/// running, and when it is asked for again.
#[derive(Default)]
struct Owed {
    tries: u32,
    again: Option<Instant>,
}

impl Owed {
    /// Whether it is time to ask for the stretch again.
    fn due(&self) -> bool {
        self.again.is_some_and(|again| Instant::now() >= again)
    }
}

/// Where a talk is read from, once its newest stretch is.
trait Source {
    /// Whether a talk that can't say what it gained is read anew
    /// from its newest. One that isn't is kept, and asked on.
    const ANEW: bool;

    /// The stretch before the oldest given.
    fn earlier(&mut self) -> Result<Stretch, Why>;

    /// The entry `id`, with all a tool printed in it.
    fn whole(&mut self, id: &str) -> Result<Entry, Why>;

    /// What the talk gained since it was last read: none where it
    /// wasn't looked at, which is no answer.
    fn gained(&mut self) -> Result<Option<Gained>, Why>;

    /// Whether what the talk gains is said as it is written, or
    /// asked for: none where that isn't known now, and of a log
    /// here, which is neither.
    fn followed(&self) -> Option<bool> {
        None
    }

    /// What its session writes now, where that was said since it
    /// was last asked: none of a log here, which says only what
    /// is written whole.
    fn writing(&mut self) -> Option<Writing> {
        None
    }
}

impl Source for Here {
    const ANEW: bool = true;

    fn earlier(&mut self) -> Result<Stretch, Why> {
        Here::earlier(self).map_err(Why::from)
    }

    fn whole(&mut self, id: &str) -> Result<Entry, Why> {
        Here::whole(self, id).map_err(Why::from)
    }

    fn gained(&mut self) -> Result<Option<Gained>, Why> {
        Here::gained(self).map(Some).map_err(Why::from)
    }
}

impl Source for Afar {
    const ANEW: bool = false;

    fn earlier(&mut self) -> Result<Stretch, Why> {
        Afar::earlier(self).map_err(|why| Why::said(&why))
    }

    fn whole(&mut self, id: &str) -> Result<Entry, Why> {
        Afar::whole(self, id).map_err(|why| Why::said(&why))
    }

    fn gained(&mut self) -> Result<Option<Gained>, Why> {
        Afar::gained(self).map_err(|why| Why::said(&why))
    }

    fn followed(&self) -> Option<bool> {
        Afar::followed(self)
    }

    fn writing(&mut self) -> Option<Writing> {
        Afar::writing(self)
    }
}

/// One thing a talk's read says.
#[derive(Debug, PartialEq)]
pub enum Said {
    /// The talk's newest stretch: said first, and again where all
    /// that was said is to be put down for it.
    Newest(Stretch),
    /// The stretch before the oldest said, as was asked for.
    Earlier(Stretch),
    /// Entries that carry on from the newest said.
    Gained(Vec<Entry>),
    /// The stretch asked for can't be read: said each time it is
    /// tried, and it is tried again, less and less often, until
    /// it comes or the talk is said anew. Of a talk that isn't
    /// read at all it is said the once, and nothing is tried.
    Lacked(Why),
    /// The talk can't be read from its newest, or one that was
    /// read no longer says what it gains. Said once, and the
    /// talk is tried again until it is read. A stretch owed of a
    /// talk that was read goes on being asked for meanwhile, at
    /// its own pace.
    Stopped(Why),
    /// A talk that stopped, and was kept as it was read, says
    /// what it gains again. One read anew says its newest
    /// stretch instead.
    Resumed,
    /// That the realm's node says what the talk gains as it is
    /// written, or that it no longer does and is asked for it.
    /// Said as it comes to be so, and never of a log here. A talk
    /// that stopped isn't thereby followed no longer: where its
    /// follow ended, that is said here in its own turn, and
    /// whoever shows it goes by what was last said.
    Followed(bool),
    /// An entry said before, whole now, as was asked for: what a
    /// tool printed in it is cut where it is past `PRINT`.
    Whole(Entry),
    /// The entry of this id, asked for whole, isn't given so: it
    /// stands as it was said, and isn't tried again unasked.
    Withheld { id: String, why: Why },
    /// The message its session writes now, as far as it is
    /// written, or that it writes that no more: said after the
    /// entries the talk gained with it, and only of a talk the
    /// node follows.
    Writing(Writing),
}

/// What a talk's read is asked for.
enum Ask {
    Earlier,
    Whole(String),
}

/// One session's talk as it is being read. Dropped, its read
/// stops.
pub struct Talk(Sender<Ask>);

impl Talk {
    /// Starts reading the talk of `session` from its log under
    /// `folder`, pi's sessions folder on this machine, and says
    /// each thing read to `heard`.
    pub fn here(folder: PathBuf, session: String, heard: impl Fn(Said) + Send + 'static) -> Self {
        let open = move || Here::of(&folder, &session).map_err(Why::from);
        Self::of(open, heard, HERE)
    }

    /// Starts reading the talk of `session`, one on another
    /// machine of the realm, as the node at `socket` says it, and
    /// says each thing read to `heard`.
    pub fn afar(socket: PathBuf, session: String, heard: impl Fn(Said) + Send + 'static) -> Self {
        let open = move || Afar::of(&socket, &session).map_err(|why| Why::said(&why));
        Self::of(open, heard, AFAR)
    }

    /// Starts reading the talk `open` gives with its newest
    /// stretch, at `pace`, and says each thing read to `heard`.
    fn of<S: Source>(
        open: impl FnMut() -> Result<(S, Stretch), Why> + Send + 'static,
        heard: impl Fn(Said) + Send + 'static,
        pace: Pace,
    ) -> Self {
        let (asks, asked) = mpsc::channel();
        thread::spawn(move || read(open, &asked, &heard, pace));
        Self(asks)
    }

    /// Asks for the stretch before the oldest said.
    pub fn earlier(&self) {
        // A read still held has ended only where `heard` panicked,
        // and an ask of one that has is no ask.
        let _ = self.0.send(Ask::Earlier);
    }

    /// Asks once for the entry `id` with what a tool printed.
    pub fn whole(&self, id: &str) {
        let _ = self.0.send(Ask::Whole(id.to_owned()));
    }

    /// Whether `session` has a log under `folder`, found as a
    /// talk here finds one and with nothing of it read: what
    /// says, before a talk is asked for, that this machine holds
    /// it.
    pub fn held(folder: &Path, session: &str) -> bool {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        by.contains_key(session)
    }
}

/// Reads the talk `open` gives until `asked` is dropped, saying
/// each thing read to `heard`.
fn read<S: Source>(
    mut open: impl FnMut() -> Result<(S, Stretch), Why>,
    asked: &Receiver<Ask>,
    heard: &impl Fn(Said),
    pace: Pace,
) {
    // The talk as it is read, or why it isn't.
    let mut talk: Result<S, Lacked> = Err(Lacked::default());
    // Whether a talk that is kept has stopped saying what it
    // gains.
    let mut stopped = false;
    // Whether the talk was last said to be followed.
    let mut followed = false;
    // The stretch asked for, while the talk gives none of it.
    let mut owed = Owed::default();
    loop {
        if let Err(lacked) = &talk {
            match open() {
                Ok((source, newest)) => {
                    (talk, owed) = (Ok(source), Owed::default());
                    heard(Said::Newest(newest));
                }
                Err(why) => {
                    if lacked.why.as_ref() != Some(&why) {
                        heard(Said::Stopped(why.clone()));
                    }
                    let tries = lacked.tries + 1;
                    let why = Some(why);
                    talk = Err(Lacked { why, tries });
                }
            }
        }
        let wait = match &talk {
            Ok(_) => pace.beat,
            Err(lacked) => pace.left(lacked.tries),
        };
        let why = |lacked: &mut Lacked| lacked.why.clone().unwrap_or(Why::Absent);
        match (asked.recv_timeout(wait), &mut talk) {
            (Err(RecvTimeoutError::Disconnected), _) => return,
            (Ok(Ask::Earlier), Ok(source)) => owed = earlier(source, &owed, heard, pace),
            (Ok(Ask::Earlier), Err(lacked)) => heard(Said::Lacked(why(lacked))),
            (Ok(Ask::Whole(id)), talk) => {
                let whole = talk.as_mut().map_err(why);
                let whole = whole.and_then(|talk| talk.whole(&id)).map(Entry::bounded);
                heard(whole.map_or_else(|why| Said::Withheld { id, why }, Said::Whole));
            }
            (Err(RecvTimeoutError::Timeout), Ok(source)) => {
                if owed.due() {
                    owed = earlier(source, &owed, heard, pace);
                }
                let gained = source.gained();
                let turned = source.followed().filter(|now| *now != followed);
                let writing = source.writing();
                match gained {
                    Ok(None) => {}
                    Ok(Some(Gained::Entries(entries))) => {
                        if std::mem::take(&mut stopped) {
                            heard(Said::Resumed);
                        }
                        if !entries.is_empty() {
                            heard(Said::Gained(entries));
                        }
                    }
                    Ok(Some(Gained::Anew(newest))) => {
                        (stopped, owed) = (false, Owed::default());
                        heard(Said::Newest(newest));
                    }
                    // A log cut short was written anew, and is read so.
                    Err(_) if S::ANEW => talk = Err(Lacked::default()),
                    Err(why) => {
                        if !stopped {
                            heard(Said::Stopped(why));
                        }
                        stopped = true;
                    }
                }
                if let Some(now) = turned {
                    followed = now;
                    heard(Said::Followed(now));
                }
                if let Some(writing) = writing {
                    heard(Said::Writing(writing));
                }
            }
            (Err(RecvTimeoutError::Timeout), Err(_)) => {}
        }
    }
}

/// Asks `source` for the stretch before the oldest given and says
/// it to `heard`, or why there is none: what is owed after, which
/// is nothing once it came, and else the same stretch after twice
/// as long as the last time, by `pace`.
fn earlier<S: Source>(source: &mut S, owed: &Owed, heard: &impl Fn(Said), pace: Pace) -> Owed {
    match source.earlier() {
        Ok(stretch) => {
            heard(Said::Earlier(stretch));
            Owed::default()
        }
        Err(why) => {
            heard(Said::Lacked(why));
            let tries = owed.tries + 1;
            let again = Some(Instant::now() + pace.left(tries));
            Owed { tries, again }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::fs;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Instant;

    use serde_json::json;

    use super::*;
    use crate::record::talk::Before;
    use crate::wrote::{Folder, add, typed};

    const LOG: &str = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";

    /// How long a case waits on a thing that is to be said.
    const SOON: Duration = Duration::from_secs(10);
    /// A beat of a case's read, and one that never comes in it.
    const QUICK: Duration = Duration::from_millis(5);
    const NEVER: Duration = Duration::from_secs(600);

    /// The entry `id`, said after the entry `follows`.
    fn after(follows: &str, id: &str) -> serde_json::Value {
        let mut entry = typed(id, &format!("Said {id}"));
        entry["parentId"] = json!(follows);
        entry
    }

    /// The talk of `s1` under `folder` being read at `beat`, and
    /// what it says.
    fn read(folder: &Folder, beat: Duration) -> (Talk, Receiver<Said>) {
        let folder = folder.0.clone();
        let open = move || Here::of(&folder, "s1").map_err(Why::from);
        let (again, most) = (QUICK, QUICK);
        paced(open, Pace { beat, again, most })
    }

    /// The talk `open` gives being read at `pace`, and what it
    /// says.
    fn paced<S: Source>(
        open: impl FnMut() -> Result<(S, Stretch), Why> + Send + 'static,
        pace: Pace,
    ) -> (Talk, Receiver<Said>) {
        let (says, said) = mpsc::channel();
        let heard = move |said| says.send(said).expect("the case hears its talk");
        (Talk::of(open, heard, pace), said)
    }

    /// A talk of another machine's, standing in: asked what it
    /// gained it answers with each of these in turn and then with
    /// nothing, and it gives none of the stretch before its newest
    /// this many times, and then one of nothing. It is followed
    /// from the first time it says the talk anew.
    struct Kept(VecDeque<Result<Option<Gained>, Why>>, Option<bool>, u32);

    impl Source for Kept {
        const ANEW: bool = false;

        fn earlier(&mut self) -> Result<Stretch, Why> {
            let Some(left) = self.2.checked_sub(1) else {
                return Ok(nothing());
            };
            self.2 = left;
            Err(Why::Unread("no link".to_owned()))
        }

        fn whole(&mut self, _: &str) -> Result<Entry, Why> {
            Err(Why::Absent)
        }

        fn gained(&mut self) -> Result<Option<Gained>, Why> {
            let gained = self.0.pop_front().unwrap_or(Ok(None));
            if matches!(gained, Ok(Some(Gained::Anew(_)))) {
                self.1 = Some(true);
            }
            gained
        }

        fn followed(&self) -> Option<bool> {
            self.1
        }
    }

    /// A stretch of no entries that begins its talk.
    fn nothing() -> Stretch {
        let (entries, before) = (Vec::new(), Before::Nothing);
        Stretch { entries, before }
    }

    /// The next thing said, as its kind and the ids it holds.
    fn next(said: &Receiver<Said>) -> (&'static str, String, Option<Before>) {
        let ids = |entries: &[Entry]| {
            let ids: Vec<&str> = entries.iter().map(|entry| &*entry.id).collect();
            ids.join(" ")
        };
        match said.recv_timeout(SOON).expect("the talk says a thing") {
            Said::Newest(held) => ("newest", ids(&held.entries), Some(held.before)),
            Said::Earlier(held) => ("earlier", ids(&held.entries), Some(held.before)),
            Said::Gained(entries) => ("gained", ids(&entries), None),
            Said::Lacked(why) => ("lacked", format!("{why:?}"), None),
            Said::Stopped(why) => ("stopped", format!("{why:?}"), None),
            Said::Resumed => ("resumed", String::new(), None),
            Said::Followed(now) => ("followed", now.to_string(), None),
            Said::Whole(_) | Said::Withheld { .. } => ("whole", String::new(), None),
            Said::Writing(now) => ("writing", format!("{now:?}"), None),
        }
    }

    /// Puts the log of `s1` in `folder` as `entries`, whole at once:
    /// written under a name that is no session's, then given its
    /// own. A log written in place is made, or cut, before its
    /// entries are written, and a read between the two finds a
    /// talk of nothing: one that looks at no beat reads no more of
    /// it, and a case that waited on its entries failed now and
    /// then.
    fn put(folder: &Folder, entries: &[serde_json::Value]) {
        let made = folder.log("--src--/being-written", None, entries);
        fs::rename(made, folder.0.join(LOG)).expect("the log is given its name");
    }

    #[test]
    fn a_talk_is_said_its_newest_then_what_it_gains_and_what_is_before_as_asked() {
        let folder = Folder::of("talk-read");
        let long = "a line of his ".repeat(400_000);
        let wrote = [typed("e1", &long), after("e1", "e2")];
        let path = folder.log(LOG, None, &wrote);
        let (talk, said) = read(&folder, QUICK);
        assert_eq!(next(&said), ("newest", "e2".to_owned(), Some(Before::More)));
        // Looked at each beat, a talk that gains nothing says none.
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "nothing gained");
        add(&path, &[after("e2", "e3")]);
        assert_eq!(
            next(&said),
            ("gained", "e3".to_owned(), None),
            "as it grows"
        );
        talk.earlier();
        let first = ("earlier", "e1".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), first, "what is before, once asked for");
        // He goes back to its first entry and carries on from there.
        add(&path, &[after("e1", "e4")]);
        let anew = ("newest", "e4".to_owned(), Some(Before::More));
        assert_eq!(next(&said), anew, "the talk he went back in, anew");
        // Its log written anew is read anew.
        put(&folder, &[typed("e9", "New")]);
        let anew = ("newest", "e9".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), anew, "a log written anew");
        drop(talk);
        let ended = said.recv_timeout(SOON);
        assert_eq!(
            ended,
            Err(RecvTimeoutError::Disconnected),
            "dropped, it stops"
        );
    }

    #[test]
    fn a_talk_that_cannot_be_read_says_why_once_and_is_read_when_it_can_be() {
        let folder = Folder::of("talk-read-absent");
        fs::create_dir_all(&folder.0).expect("the sessions folder");
        // A log that isn't there is looked for at a pace of its own.
        let (talk, said) = read(&folder, NEVER);
        let absent = |kind| (kind, "Absent".to_owned(), None);
        assert_eq!(next(&said), absent("stopped"), "no log");
        // Looked for again and again, it is said the once.
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "said again");
        talk.earlier();
        assert_eq!(next(&said), absent("lacked"), "an ask of no talk");
        // Nothing is tried again for a talk that isn't read.
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "asked again");
        let held = |session: &str| Talk::held(&folder.0, session);
        assert!(!held("s1"), "a session with no log is held here");
        put(&folder, &[typed("e1", "One")]);
        let newest = ("newest", "e1".to_owned(), Some(Before::Nothing));
        assert_eq!(next(&said), newest, "its first message");
        // It is here to read, and no other session is.
        let here = (held("s1"), held("s2"), held(""));
        assert_eq!(here, (true, false, false), "whose log is held here");
    }

    #[test]
    fn a_stretch_that_cannot_be_read_is_said_to_whoever_asked_for_it() {
        let folder = Folder::of("talk-read-unread");
        let long = "a line of his ".repeat(400_000);
        let path = folder.log(LOG, None, &[typed("e1", &long), after("e1", "e2")]);
        let (talk, said) = read(&folder, NEVER);
        assert_eq!(next(&said), ("newest", "e2".to_owned(), Some(Before::More)));
        fs::remove_file(path).expect("the log is swept");
        talk.earlier();
        assert_eq!(
            next(&said),
            ("lacked", "Absent".to_owned(), None),
            "its log gone"
        );
    }

    #[test]
    fn a_stretch_a_talk_gives_none_of_is_asked_for_again_after_twice_as_long_each_time() {
        // How long the stretch a talk gives at the try after
        // `lacks` took to come, asked for once, and what was said
        // of it in that time.
        let took = |lacks: u32, most: Duration| {
            let mut kept = Some(Kept(VecDeque::new(), None, lacks));
            let open = move || kept.take().map(|kept| (kept, nothing())).ok_or(Why::Absent);
            let again = Duration::from_millis(1);
            let beat = again;
            let (talk, said) = paced(open, Pace { beat, again, most });
            assert_eq!(next(&said).0, "newest", "its newest stretch");
            let began = Instant::now();
            talk.earlier();
            let lacked: Vec<_> = (0..lacks).map(|_| next(&said).0).collect();
            assert_eq!(next(&said).0, "earlier", "the stretch, once it comes");
            let took = began.elapsed();
            // Given, it is asked for no more.
            let quiet = said.recv_timeout(QUICK * 40);
            assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "asked again");
            (took, lacked)
        };
        // After 1 ms, then 2, 4 and so on to 128.
        let (doubled, lacked) = took(8, NEVER);
        assert_eq!(lacked, ["lacked"; 8], "why, at each try");
        let least = Duration::from_millis(255);
        assert!(doubled >= least, "twice as long each time: {doubled:?}");
        // Left twice as long thirty times it would never come.
        let (capped, _) = took(30, Duration::from_millis(2));
        assert!(capped < SOON, "no longer than the most: {capped:?}");
    }

    #[test]
    fn a_stretch_asked_for_while_it_is_owed_is_tried_at_once_and_comes_the_once() {
        let mut kept = Some(Kept(VecDeque::new(), None, 2));
        let open = move || kept.take().map(|kept| (kept, nothing())).ok_or(Why::Absent);
        // Left to the read alone, it is tried after a minute.
        let (beat, again) = (Duration::from_millis(1), Duration::from_secs(60));
        let most = NEVER;
        let (talk, said) = paced(open, Pace { beat, again, most });
        assert_eq!(next(&said).0, "newest", "its newest stretch");
        for _ in 0..3 {
            talk.earlier();
        }
        let heard: Vec<_> = (0..3).map(|_| next(&said).0).collect();
        assert_eq!(heard, ["lacked", "lacked", "earlier"], "each ask a try");
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "a stretch an ask");
    }

    /// A talk that gives none of the stretch before its newest,
    /// and at the look after that was first asked for is said
    /// anew: by itself where it is kept, and else by saying none
    /// of what it gained, so that it is opened again.
    #[derive(Default)]
    struct Turned<const OPENED: bool> {
        asked: bool,
        anew: bool,
    }

    impl<const OPENED: bool> Source for Turned<OPENED> {
        const ANEW: bool = OPENED;

        fn earlier(&mut self) -> Result<Stretch, Why> {
            self.asked = true;
            Err(Why::Unread("no link".to_owned()))
        }

        fn whole(&mut self, _: &str) -> Result<Entry, Why> {
            Err(Why::Absent)
        }

        fn gained(&mut self) -> Result<Option<Gained>, Why> {
            let anew = self.asked && !std::mem::replace(&mut self.anew, true);
            match (anew, OPENED) {
                (false, _) => Ok(None),
                (true, false) => Ok(Some(Gained::Anew(nothing()))),
                (true, true) => Err(Why::Unread("cut short".to_owned())),
            }
        }
    }

    #[test]
    fn a_talk_said_anew_is_asked_for_no_stretch_it_owed_before() {
        anew_owes_nothing::<false>();
        anew_owes_nothing::<true>();
    }

    /// Asks a talk for the stretch before it, which it gives none
    /// of and is then said anew, by itself or `OPENED` again, and
    /// wants that stretch asked for no more.
    fn anew_owes_nothing<const OPENED: bool>() {
        let open = || Ok((Turned::<OPENED>::default(), nothing()));
        let again = QUICK * 4;
        let pace = Pace {
            beat: QUICK,
            again,
            most: again,
        };
        let (talk, said) = paced(open, pace);
        assert_eq!(next(&said).0, "newest", "its newest stretch");
        talk.earlier();
        assert_eq!(next(&said).0, "lacked", "none of the stretch before");
        // A machine kept busy may be asked again before the look.
        let mut kind = next(&said).0;
        while kind == "lacked" {
            kind = next(&said).0;
        }
        assert_eq!(kind, "newest", "the talk anew");
        // What was asked of the talk before it is asked no more.
        let quiet = said.recv_timeout(again * 10);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "asked again");
    }

    #[test]
    fn a_talk_kept_through_a_failure_says_it_once_and_says_when_it_is_read_again() {
        let down = || Err(Why::Unread("no link".to_owned()));
        let entry = Entry::of(&typed("e2", "Two").to_string(), Some("e1"));
        let gained = |entries| Ok(Some(Gained::Entries(entries)));
        let gains = [
            down(),
            down(),
            Ok(None),
            gained(Vec::new()),
            gained(entry.into_iter().collect()),
            gained(Vec::new()),
            down(),
            Ok(Some(Gained::Anew(nothing()))),
            gained(Vec::new()),
        ];
        // Opened a second time, it would be read anew.
        let mut talks = vec![Kept(gains.into(), Some(false), u32::MAX)];
        let open = move || talks.pop().map(|kept| (kept, nothing())).ok_or(Why::Absent);
        let (again, most) = (QUICK, QUICK);
        let pace = Pace {
            beat: QUICK,
            again,
            most,
        };
        let (talk, said) = paced(open, pace);
        let newest = ("newest", String::new(), Some(Before::Nothing));
        assert_eq!(next(&said), newest, "its newest stretch");
        let no_link = |kind| (kind, "Unread(\"no link\")".to_owned(), None);
        let stopped = no_link("stopped");
        assert_eq!(next(&said), stopped, "that it stopped, once");
        let again = ("resumed", String::new(), None);
        assert_eq!(next(&said), again, "that it is read again, kept");
        assert_eq!(next(&said), ("gained", "e2".to_owned(), None), "and on");
        // Read again, it said none where it gained nothing.
        assert_eq!(next(&said), stopped, "that it stopped again");
        assert_eq!(next(&said), newest, "read again, and anew");
        let follows = ("followed", "true".to_owned(), None);
        assert_eq!(next(&said), follows, "that it is followed, once it is");
        let quiet = said.recv_timeout(QUICK * 40);
        assert_eq!(quiet, Err(RecvTimeoutError::Timeout), "nothing gained");
        talk.earlier();
        assert_eq!(next(&said), no_link("lacked"), "an ask's stretch");
        assert_eq!(next(&said), no_link("lacked"), "tried again");
    }

    #[test]
    fn a_talk_that_cannot_be_read_is_tried_after_twice_as_long_each_time_up_to_the_most() {
        // How long a talk that can be read at the try after `fails`
        // took to be, tried again after a millisecond at first.
        let took = |fails: u32, most: Duration| {
            let mut tries = 0;
            let open = move || {
                tries += 1;
                let read = (Kept(VecDeque::new(), None, 0), nothing());
                (tries > fails).then_some(read).ok_or(Why::Absent)
            };
            let again = Duration::from_millis(1);
            let began = Instant::now();
            let beat = NEVER;
            let (_talk, said) = paced(open, Pace { beat, again, most });
            assert_eq!(next(&said).0, "stopped", "no talk yet");
            assert_eq!(next(&said).0, "newest", "read once it can be");
            began.elapsed()
        };
        // After 1 ms, then 2, 4 and so on to 128.
        let doubled = took(8, NEVER);
        let least = Duration::from_millis(255);
        assert!(doubled >= least, "twice as long each time: {doubled:?}");
        // Left twice as long thirty times it would never be read.
        let capped = took(30, Duration::from_millis(2));
        assert!(capped < SOON, "no longer than the most: {capped:?}");
    }
}
