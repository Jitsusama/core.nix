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

/// How long the heartbeat's measure of a disk is out before a step
/// that goes out behind it warns of the disk. Sooner, the two have
/// only met, as they do on disks that answer: a resting pass
/// measures about once a second, and a heartbeat's measure is out
/// for as long as its disk takes.
const MET: f64 = 1.0;

/// How far the step has said that it went out behind a measure of
/// the heartbeat's thread: nothing yet, that the two met, that they
/// met on that very disk, that the disk hasn't answered, or that
/// the step now asks the disk that hasn't.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Followed {
    Unsaid,
    Met,
    Joined,
    Behind,
    Onto,
}

/// The disk at `path` asked at `since` and not heard of, how many
/// beats made since have found it so, whose measure it is and how
/// far the step has said that it followed it out.
pub(super) struct Out {
    pub(super) path: PathBuf,
    since: f64,
    found: u32,
    pub(super) by: By,
    followed: Followed,
}

impl Out {
    pub(super) fn asked(path: &Path, since: f64, by: By) -> Out {
        Out {
            path: path.to_owned(),
            since,
            found: 0,
            by,
            followed: Followed::Unsaid,
        }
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
        let waits = match self.by {
            By::Step => "the guard's steps wait on it, and its status goes unstamped",
            By::Heartbeat => "no beat measures it",
        };
        (self.found == 2).then(|| {
            format!(
                "{WARNING_LEVEL}disk-guard: {path} hasn't answered a measure for \
                 {lasted}; until it does {waits}"
            )
        })
    }

    /// What is said as its measure returns at `now`, where it was
    /// said out: that it answered, or that it `failed` and why, as a
    /// warning. A disk that stops answering ends on a failure more
    /// often than on a read, and said to have answered, its outage
    /// read as over.
    pub(super) fn answered(self, now: f64, failed: Option<&io::Error>) -> Option<String> {
        let (path, lasted) = (self.path.display(), span(now - self.since));
        (self.found >= 2).then(|| match failed {
            None => format!("disk-guard: {path} answered its measure after {lasted}"),
            Some(why) => format!(
                "{WARNING_LEVEL}disk-guard: {path} failed its measure after {lasted}: {why}"
            ),
        })
    }

    /// What the step says as it goes out on the disk at `path` at
    /// `now` behind this measure, the heartbeat's: the step gives
    /// up no measure, so where neither answers no beat is left to
    /// count a disk out, and this is the guard's last word. Said
    /// as a warning once the measure is `MET` out, with its answer
    /// said after: of the disk that hasn't answered, and again
    /// where the step comes to ask that very disk, since it is
    /// held there from then, perhaps hours after it said the first
    /// of a disk beside it. Sooner it is said plainly that the two
    /// met, which they do on disks that answer, and once more as
    /// the step comes to ask that very disk: warned of there, a
    /// slow disk was said silent at every beat, and said of the
    /// disk beside it alone, a step held on the silent one a
    /// moment later left a last word that named the wrong disk.
    /// Said of a measure a pacer's second beat has named too: that
    /// line says no beat measures the disk, and nothing of a step
    /// held beside it.
    pub(super) fn followed(&mut self, path: &Path, now: f64) -> Option<String> {
        let onto = self.path == path;
        let reached = match (now - self.since >= MET, onto) {
            (false, false) => Followed::Met,
            (false, true) => Followed::Joined,
            (true, false) => Followed::Behind,
            (true, true) => Followed::Onto,
        };
        if reached <= self.followed {
            return None;
        }
        self.followed = reached;
        let (silent, asked) = (self.path.display(), path.display());
        let idle = "the guard does nothing, and its status goes unstamped";
        if reached < Followed::Behind {
            let asks = if onto {
                "it too: should it not answer".to_owned()
            } else {
                format!("{asked}: should neither answer")
            };
            return Some(format!(
                "disk-guard: the heartbeat's measure of {silent} is out as the step \
                 measures {asks}, {idle}"
            ));
        }
        self.found = self.found.max(2);
        let unanswered = format!(
            "{WARNING_LEVEL}disk-guard: {silent} hasn't answered the heartbeat's measure \
             for {}",
            span(now - self.since)
        );
        Some(if onto {
            format!("{unanswered}, and the step now measures it too: until it answers {idle}")
        } else {
            format!(
                "{unanswered}, and the step now measures {asked}: while neither answers \
                 {idle}"
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{By, Out};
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
    // every beat; said once as the step went out on a disk beside
    // it, the line stood hours old, or named that disk alone, as
    // the step was held on the silent disk itself.
    #[test]
    fn a_step_that_goes_out_behind_a_measure_says_how_far_it_followed_it() {
        let (silent, beside) = (Path::new("/data"), Path::new("/home"));
        let mut out = Out::asked(silent, 100.0, By::Heartbeat);
        let said = [
            out.followed(beside, 100.2),
            out.followed(silent, 100.4),
            out.followed(beside, 103.0),
            out.followed(beside, 104.0),
            out.followed(silent, 9000.0),
            out.followed(silent, 9005.0),
            out.answered(9010.0, None),
        ];
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        let met = format!(
            "disk-guard: the heartbeat's measure of /data is out as the step measures \
             /home: should neither answer, {idle}"
        );
        let joined = format!(
            "disk-guard: the heartbeat's measure of /data is out as the step measures \
             it too: should it not answer, {idle}"
        );
        let behind = format!(
            "{warns}disk-guard: /data hasn't answered the heartbeat's measure for 3 s, \
             and the step now measures /home: while neither answers {idle}"
        );
        let onto = format!(
            "{warns}disk-guard: /data hasn't answered the heartbeat's measure for 2 h \
             28 m, and the step now measures it too: until it answers {idle}"
        );
        let answered = "disk-guard: /data answered its measure after 2 h 28 m".to_owned();
        assert_eq!(
            said,
            [
                Some(met),
                Some(joined),
                Some(behind),
                None,
                Some(onto),
                None,
                Some(answered)
            ],
            "a step that went out behind the heartbeat's measure didn't say once and \
             plainly that the two met, and again as it came to ask that very disk; \
             then once as a warning that the disk hadn't answered, and once more as \
             it came to ask that very disk, with the measure's answer said after"
        );
        // Two that only met say no answer. A measure a pacer's second
        // beat named is warned of by the step all the same: that
        // beat's line says nothing of a step held beside the disk.
        let mut met = Out::asked(silent, 100.0, By::Heartbeat);
        let only_met = [met.followed(beside, 100.0), met.answered(100.5, None)];
        let mut named = Out::asked(silent, 100.0, By::Heartbeat);
        let beats = [named.unanswered(110.0), named.unanswered(120.0)];
        let after = [named.followed(beside, 125.0), named.followed(silent, 130.0)];
        assert_eq!(
            (
                only_met.map(|said| said.is_some()),
                beats.map(|said| said.is_some()),
                after.map(|said| said.is_some())
            ),
            ([true, false], [false, true], [true, true]),
            "a measure the step only met was said to have answered; or the step said \
             nothing of one a pacer's second beat had named, as it went out on a disk \
             beside it or as it came to ask that very disk"
        );
    }
}
