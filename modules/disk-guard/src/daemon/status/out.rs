//! A disk a measure is out on: whose measure it is, what a beat
//! that finds it so says of it, what is said as it answers, and
//! what the step says as it goes out behind the heartbeat's.

use crate::WARNING_LEVEL;
use crate::words::span;
use std::io;
use std::path::{Path, PathBuf};

/// Whose measure of a disk is out: the step's, which is each the
/// step's own thread makes or waits on, its own of a disk, its
/// pass's and its pacer's beats; or the heartbeat's thread's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum By {
    Step,
    Heartbeat,
}

/// What a disk is asked: its room, or which disk a folder lies
/// on, which a step looks up of each folder before it measures
/// any. A line names which, so that a folder that won't be looked
/// up isn't said to wait on a measure nobody made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum Asking {
    Room,
    Place,
}

impl Asking {
    /// What was asked, and what the step does as it asks it.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Asking::Room => ("measure", "measures"),
            Asking::Place => ("lookup", "looks up"),
        }
    }
}

/// How long the heartbeat's measure of a disk is out before a step
/// that goes out behind it warns of the disk. Sooner, the two have
/// only met, as they do on disks that answer: a resting pass
/// measures about once a second, and a heartbeat's measure is out
/// for as long as its disk takes.
const MET: f64 = 1.0;

/// The disk at `path` asked at `since` and not heard of, how many
/// beats made since have found it so, whose asking it is, what
/// it was asked, and what the step has said as it followed it
/// out: each kind of asking, with whether it was of this very
/// disk and whether it was said as a warning.
pub(super) struct Out {
    pub(super) path: PathBuf,
    since: f64,
    found: u32,
    pub(super) by: By,
    pub(super) asking: Asking,
    followed: Vec<(Asking, bool, bool)>,
}

impl Out {
    pub(super) fn asked(path: &Path, since: f64, by: By) -> Out {
        Out {
            path: path.to_owned(),
            since,
            found: 0,
            by,
            asking: Asking::Room,
            followed: Vec::new(),
        }
    }

    /// This asking as one of `asking`, where it isn't of its room.
    pub(super) fn of(self, asking: Asking) -> Out {
        Out { asking, ..self }
    }

    /// What a beat that finds it out at `now` says of it: the second
    /// to, and no other. Said by none, a guard whose beats don't
    /// measure a disk for as long as it doesn't answer had no line
    /// naming it; said by the first, two beats that met for an
    /// instant warned of a disk that answers. By how many found it
    /// and not by how long it is out, so a beat apart at the least;
    /// and once a measure, so a disk slow at each is said at each.
    /// With what waits on it: the step's own thread does nothing
    /// more until its measure answers.
    pub(super) fn unanswered(&mut self, now: f64) -> Option<String> {
        self.found = self.found.saturating_add(1);
        let (path, lasted) = (self.path.display(), span(now - self.since));
        let asked = self.asking.words().0;
        let waits = match self.by {
            By::Step => "the guard's steps wait on it, and its status goes unstamped",
            By::Heartbeat => "no beat measures it",
        };
        (self.found == 2).then(|| {
            format!(
                "{WARNING_LEVEL}disk-guard: {path} hasn't answered a {asked} for \
                 {lasted}; until it does {waits}"
            )
        })
    }

    /// What the heartbeat's second beat running to find the step
    /// out says of this asking at `now`, where it is another than
    /// the beat before found: each asking is out by itself, and a
    /// step whose folders took seconds each to look up was found
    /// out at every beat on another, its status unstamped for as
    /// long with no line of any. Its answer is said after.
    pub(super) fn found_running(&mut self, now: f64) -> Option<String> {
        if self.found != 1 {
            return None;
        }
        self.found = 2;
        let (path, lasted) = (self.path.display(), span(now - self.since));
        let asked = self.asking.words().0;
        Some(format!(
            "{WARNING_LEVEL}disk-guard: {path} hasn't answered a {asked} for {lasted}, at \
             the second beat running to find the step out; until it does the guard's \
             steps wait on it, and its status goes unstamped"
        ))
    }

    /// What is said as its measure returns at `now`, where it was
    /// said out: that it answered, or that it `failed` and why, as a
    /// warning. A disk that stops answering ends on a failure more
    /// often than on a read, and said to have answered, its outage
    /// read as over.
    pub(super) fn answered(self, now: f64, failed: Option<&io::Error>) -> Option<String> {
        let (path, lasted) = (self.path.display(), span(now - self.since));
        let asked = self.asking.words().0;
        (self.found >= 2).then(|| match failed {
            None => format!("disk-guard: {path} answered its {asked} after {lasted}"),
            Some(why) => format!(
                "{WARNING_LEVEL}disk-guard: {path} failed its {asked} after {lasted}: {why}"
            ),
        })
    }

    /// What the step says as it goes out `asking` the disk at `path`
    /// at `now` behind this measure, the heartbeat's: the step gives
    /// up no measure, so where neither answers no beat is left to
    /// count a disk out, and this is the guard's last word. Said
    /// as a warning once the measure is `MET` out, with its answer
    /// said after. Sooner it is said plainly that the two met,
    /// which they do on disks that answer: warned of there, a slow
    /// disk was said silent at every beat. Either is said of the
    /// first folder the step looks up and of the first disk it
    /// measures, and once more as it comes to measure the silent
    /// disk itself, after which no disk beside it is named: six
    /// lines at the most of one measure, however many folders and
    /// disks a step asks. Said of each, a disk slow at one measure
    /// was warned of once for every folder the guard watches, each
    /// line naming a folder that answered. So the last word names
    /// the silent disk, and what the step is held at only where
    /// that is the first it asked of its kind or the silent disk
    /// itself. Said of a measure a pacer's second beat has named
    /// too: that line says no beat measures the disk, and nothing
    /// of a step held beside it.
    pub(super) fn followed(&mut self, (path, asking): (&Path, Asking), now: f64) -> Option<String> {
        let warns = now - self.since >= MET;
        // A lookup of that very path names it: only its room is
        // asked of it "too".
        let onto = self.path == path && asking == Asking::Room;
        let said = |&(asked, of_it, warned): &(Asking, bool, bool)| {
            asked == asking && warned >= warns && (of_it || !onto)
        };
        if self.followed.iter().any(said) {
            return None;
        }
        self.followed.push((asking, onto, warns));
        let (silent, asked) = (self.path.display(), path.display());
        let asks = asking.words().1;
        let idle = "the guard does nothing, and its status goes unstamped";
        if !warns {
            let whom = if onto {
                "it too: should it not answer".to_owned()
            } else {
                format!("{asked}: should neither answer")
            };
            return Some(format!(
                "disk-guard: the heartbeat's measure of {silent} is out as the step \
                 {asks} {whom}, {idle}"
            ));
        }
        self.found = self.found.max(2);
        let unanswered = format!(
            "{WARNING_LEVEL}disk-guard: {silent} hasn't answered the heartbeat's measure \
             for {}",
            span(now - self.since)
        );
        Some(if onto {
            format!("{unanswered}, and the step now {asks} it too: until it answers {idle}")
        } else {
            format!("{unanswered}, and the step now {asks} {asked}: while neither answers {idle}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Asking, By, Out};
    use std::io;
    use std::path::Path;

    // A guard whose beats don't measure a disk while it doesn't
    // answer says which disk and for how long, at the second beat to
    // find it so and at no other; and that it answered, only where
    // it was said not to: one beat that met another's measure for an
    // instant says nothing, of the measure or of its answer.
    #[test]
    fn a_measure_found_out_twice_is_said_once_and_its_answer_after() {
        let mut out = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let said = [
            out.unanswered(100.0),
            out.unanswered(112.0),
            out.unanswered(124.0),
            out.answered(130.0, None),
        ];
        let mut met = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let unsaid = [met.unanswered(110.0), met.answered(130.0, None)];
        let warns = crate::WARNING_LEVEL;
        let unanswered = format!(
            "{warns}disk-guard: /data hasn't answered a measure for 12 s; until it does \
             no beat measures it"
        );
        let answered = "disk-guard: /data answered its measure after 30 s".to_owned();
        assert_eq!(
            (said, unsaid),
            ([None, Some(unanswered), None, Some(answered)], [None, None]),
            "a measure found out isn't said at the second beat to find it so and no \
             other, as a warning with its disk and for how long, with its answer said \
             after; or one beat that met it said it, or its answer"
        );
        // The step's own thread out on it, and a measure that came
        // back failed: each is said as what it is.
        let mut stepped = Out::asked(Path::new("/data"), 100.0, By::Step);
        stepped.unanswered(105.0);
        let short = io::Error::other("short");
        assert_eq!(
            (
                stepped.unanswered(140.0),
                stepped.answered(150.0, Some(&short))
            ),
            (
                Some(format!(
                    "{warns}disk-guard: /data hasn't answered a measure for 40 s; until it \
                     does the guard's steps wait on it, and its status goes unstamped"
                )),
                Some(format!(
                    "{warns}disk-guard: /data failed its measure after 50 s: short"
                ))
            ),
            "a measure the step's own thread is out on isn't said with what waits on \
             it, or one that came back failed is said to have answered"
        );
    }

    // The step gives up no measure, so it goes out behind the
    // heartbeat's thread, and what it says then is the guard's
    // last word where neither disk answers. A warning of a disk
    // that only met the step's measure was said of a slow disk at
    // every beat; said of every disk the step asked, one slow
    // measure was warned of once a disk; and said of the first
    // alone, the line stood hours old as the step was held on the
    // silent disk itself.
    #[test]
    fn a_step_that_goes_out_behind_a_measure_names_the_first_disk_and_the_silent_one() {
        let (silent, beside, other) = (Path::new("/data"), Path::new("/home"), Path::new("/var"));
        let mut out = Out::asked(silent, 100.0, By::Heartbeat);
        let room = Asking::Room;
        let said = [
            out.followed((beside, room), 100.2),
            out.followed((silent, room), 100.4),
            out.followed((other, room), 100.6),
            out.followed((beside, room), 100.8),
            out.followed((beside, room), 103.0),
            out.followed((silent, room), 9000.0),
            out.followed((other, room), 9001.0),
            out.followed((silent, room), 9005.0),
            out.answered(9010.0, None),
        ];
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        let met = |asked: &str| {
            format!(
                "disk-guard: the heartbeat's measure of /data is out as the step measures \
                 {asked}, {idle}"
            )
        };
        let behind = |lasted: &str, asked: &str| {
            format!(
                "{warns}disk-guard: /data hasn't answered the heartbeat's measure for \
                 {lasted}, and the step now measures {asked} {idle}"
            )
        };
        assert_eq!(
            said,
            [
                Some(met("/home: should neither answer")),
                Some(met("it too: should it not answer")),
                None,
                None,
                Some(behind("3 s", "/home: while neither answers")),
                Some(behind("2 h 28 m", "it too: until it answers")),
                None,
                None,
                Some("disk-guard: /data answered its measure after 2 h 28 m".to_owned())
            ],
            "a step that went out behind the heartbeat's measure didn't say plainly \
             that the two met, of the first disk it asked and again of the silent \
             disk and of no other; then of each of those two as a warning that the \
             disk hadn't answered, with the measure's answer said after"
        );
    }

    // Two that only met say no answer, on a disk beside or on that
    // very disk, and a step that asked the silent disk first names
    // none beside it after. A measure a pacer's second beat named
    // is warned of by the step all the same: that beat's line says
    // nothing of a step held beside the disk. Once it has warned,
    // a clock set back has it say nothing plainly.
    #[test]
    fn a_step_that_only_met_a_measure_says_no_answer_and_one_named_is_still_said() {
        let (silent, beside) = (Path::new("/data"), Path::new("/home"));
        let mut met = Out::asked(silent, 100.0, By::Heartbeat);
        let only_met = [
            met.followed((beside, Asking::Room), 100.0),
            met.followed((silent, Asking::Room), 100.2),
            met.answered(100.5, None),
        ];
        let mut first = Out::asked(silent, 100.0, By::Heartbeat);
        let onto_first = [
            first.followed((silent, Asking::Room), 100.2),
            first.followed((beside, Asking::Room), 100.4),
        ];
        let mut named = Out::asked(silent, 100.0, By::Heartbeat);
        let beats = [named.unanswered(110.0), named.unanswered(120.0)];
        let after = [
            named.followed((beside, Asking::Room), 125.0),
            named.followed((silent, Asking::Room), 130.0),
            named.followed((beside, Asking::Room), 100.5),
        ];
        let warns = crate::WARNING_LEVEL;
        let unanswered =
            format!("{warns}disk-guard: /data hasn't answered the heartbeat's measure");
        let idle = "the guard does nothing, and its status goes unstamped";
        assert_eq!(
            (
                only_met.map(|said| said.is_some()),
                onto_first.map(|said| said.is_some()),
                beats.map(|said| said.is_some()),
                after
            ),
            (
                [true, true, false],
                [true, false],
                [false, true],
                [
                    Some(format!(
                        "{unanswered} for 25 s, and the step now measures /home: while \
                         neither answers {idle}"
                    )),
                    Some(format!(
                        "{unanswered} for 30 s, and the step now measures it too: until it \
                         answers {idle}"
                    )),
                    None
                ]
            ),
            "a measure the step only met was said to have answered; or a step that \
             asked the silent disk first named one beside it after; or the step said \
             nothing of one a pacer's second beat had named, as it went out on a disk \
             beside it or as it came to ask that very disk; or said plainly, its \
             clock set back, that the two met after it had warned"
        );
    }

    // A step looks up which disk each folder lies on before it
    // measures any, and waits there as at a measure. Said as a
    // measure, a folder that won't be looked up read as a disk whose
    // room nobody could read, which the disk above it then gave.
    #[test]
    fn a_folder_looked_up_is_said_as_a_lookup_and_not_as_a_measure() {
        let folder = Path::new("/home/cache");
        let mut out = Out::asked(folder, 100.0, By::Step).of(Asking::Place);
        let unanswered = [out.unanswered(110.0), out.unanswered(140.0)];
        let failed = out.answered(150.0, Some(&io::Error::other("stale")));
        let mut heartbeats = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let silent = Path::new("/data");
        let (place, room) = (Asking::Place, Asking::Room);
        let asks = [
            (silent, place, 100.5),
            (folder, place, 100.7),
            (Path::new("/home"), room, 100.75),
            (silent, room, 100.8),
            (folder, place, 103.0),
        ];
        let follows = asks.map(|(path, asking, now)| heartbeats.followed((path, asking), now));
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        assert_eq!(
            (unanswered, failed, follows),
            (
                [
                    None,
                    Some(format!(
                        "{warns}disk-guard: /home/cache hasn't answered a lookup for 40 s; \
                         until it does the guard's steps wait on it, and its status goes \
                         unstamped"
                    ))
                ],
                Some(format!(
                    "{warns}disk-guard: /home/cache failed its lookup after 50 s: stale"
                )),
                [
                    Some(format!(
                        "disk-guard: the heartbeat's measure of /data is out as the step \
                         looks up /data: should neither answer, {idle}"
                    )),
                    None,
                    Some(format!(
                        "disk-guard: the heartbeat's measure of /data is out as the step \
                         measures /home: should neither answer, {idle}"
                    )),
                    Some(format!(
                        "disk-guard: the heartbeat's measure of /data is out as the step \
                         measures it too: should it not answer, {idle}"
                    )),
                    Some(format!(
                        "{warns}disk-guard: /data hasn't answered the heartbeat's measure \
                         for 3 s, and the step now looks up /home/cache: while neither \
                         answers {idle}"
                    ))
                ]
            ),
            "a folder the step is out looking up isn't named as a lookup at the second \
             beat to find it so, or as it fails; or a step that goes out looking one up \
             behind the heartbeat's thread says it measures the folder, or that it looks \
             up \"it too\" where the folder is the very path that thread measures, or \
             names a second folder it looks up, or nothing of the first disk it \
             measures after, or as it then measures that path"
        );
    }
}
