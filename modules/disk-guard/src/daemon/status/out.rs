//! A disk a measure is out on: whose measure it is, what a beat
//! that finds it so says of it, what is said as it answers, and
//! what the step says as it goes out behind the heartbeat's.

use super::run::Run;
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

/// What a disk is asked: its room; which disk a folder lies on,
/// which a step looks up of each folder before it measures any
/// and of others as it goes; which disk a file a writer has open
/// lies on; or
/// to take a write into the guard's state, a keeper's of the
/// heartbeat's thread or a resting pass's probe. A line names
/// which, so that a folder that won't be looked up, or a state
/// that takes no write, isn't said to wait on a measure nobody
/// made. A writer's file is a kind of its own: its name is the
/// writer's to give, of a file that may be gone or another
/// namespace's, so a line says whose it is and reads no disk
/// from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::daemon) enum Asking {
    Room,
    Place,
    Open,
    Write,
}

impl Asking {
    /// What was asked, what the step does as it asks it, and what
    /// was asked with how it bears on its path.
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Asking::Room => ("measure", "measures", "measure of"),
            Asking::Place => ("lookup", "looks up", "lookup of"),
            Asking::Open => (
                "lookup",
                "looks up a writer's open file",
                "lookup of a writer's open file",
            ),
            Asking::Write => ("write", "writes into", "write into"),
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

    /// Its path as a line that opens with it names it. A writer's
    /// file is said as one before its name: the name is the
    /// writer's to give, and first on the line, its words read as
    /// the guard's own.
    fn named(&self) -> String {
        let path = crate::said(&self.path);
        match self.asking {
            Asking::Open => format!("a writer's open file {path}"),
            Asking::Room | Asking::Place | Asking::Write => path,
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
        let asked = self.asking.words().0;
        let waits = match self.by {
            By::Step => "the guard's steps wait on it, and its status goes unstamped",
            By::Heartbeat => "no beat measures it",
        };
        // Its path is worked out for a line alone, here and where it
        // returns: nearly every asking is said nothing of.
        (self.found == 2).then(|| {
            let (path, lasted) = (self.named(), span(now - self.since));
            format!(
                "{WARNING_LEVEL}disk-guard: {path} hasn't answered a {asked} for \
                 {lasted}; until it does {waits}"
            )
        })
    }

    /// What a beat of the heartbeat's that names a run (`Run`),
    /// begun at `since`, `out` of whose last `beats` found the
    /// step out (`Run::beats`), says at `now`, where this asking
    /// is another than the beat before found: each asking is out
    /// by itself, and a step whose folders took seconds each to
    /// look up was found out at every beat on another, its
    /// status reached at none and no line of any. Said of the run
    /// and not of this asking, whose answer ends nothing: said to
    /// have answered, the run read as over with the step out
    /// still. The run began no later than `since`, so the line
    /// says at least that long. A warning where more than half
    /// those beats found the step out (`Run::warns`), and a
    /// plain line otherwise: a guard at
    /// work in a survey reaches no status for minutes, and two
    /// beats of many that each met an asking of its, warned of,
    /// read as a guard held.
    pub(super) fn found_in_run(&self, now: f64, run: (u32, u32, f64)) -> Option<String> {
        if self.found != 1 {
            return None;
        }
        let (out, beats, since) = run;
        let (path, lasted) = (crate::said(&self.path), span(now - self.since));
        let asked = self.asking.words().2;
        let level = ["", WARNING_LEVEL][usize::from(Run::warns(run))];
        Some(format!(
            "{level}disk-guard: the heartbeat's thread found the step out at \
             {out} of its last {beats} beats, the step's thread having reached \
             neither its status nor a beat of a pass for at least {}: it is out \
             now on a {asked} {path}, for {lasted}",
            span(now - since)
        ))
    }

    /// What is said as its measure returns at `now`, where it was
    /// said out: that it answered, or that it `failed` and why, as a
    /// warning. A disk that stops answering ends on a failure more
    /// often than on a read, and said to have answered, its outage
    /// read as over.
    pub(super) fn answered(self, now: f64, failed: Option<&io::Error>) -> Option<String> {
        let asked = self.asking.words().0;
        (self.found >= 2).then(|| {
            let (path, lasted) = (self.named(), span(now - self.since));
            match failed {
                None => format!("disk-guard: {path} answered its {asked} after {lasted}"),
                Some(why) => format!(
                    "{WARNING_LEVEL}disk-guard: {path} failed its {asked} after {lasted}: \
                     {why}"
                ),
            }
        })
    }

    /// What is said as the heartbeat's thread is done keeping at
    /// `now`, where its write was said out: that it is back from
    /// it, and not that the write answered, since a keeper says
    /// its own failure and hands none back.
    pub(super) fn back(self, now: f64) -> Option<String> {
        let asked = self.asking.words().2;
        (self.found >= 2).then(|| {
            let (path, lasted) = (crate::said(&self.path), span(now - self.since));
            format!(
                "disk-guard: the heartbeat's thread is back from its {asked} {path} after \
                 {lasted}"
            )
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
    /// measures, and once more of each as it comes to the silent
    /// disk: its measure, and the first folder it looks up at or
    /// under that disk's path, as likely on it and so the one the
    /// step is held at. After either, none beside it is named of
    /// that kind: four lines at the most of each kind of asking,
    /// however many folders and disks a step asks, and no plain
    /// line once any was a warning. A write into the state is
    /// under the silent disk as a folder is, by its path. Said
    /// of each, a disk
    /// slow at one measure was warned of once for every folder
    /// the guard watches, each line naming a folder that answered.
    /// So the last word names the silent disk, and what the step
    /// is held at only where that is the first it asked of its
    /// kind, beside the silent disk or of it. Said of a measure a
    /// pacer's second beat has named
    /// too: that line says no beat measures the disk, and nothing
    /// of a step held beside it. A writer's open file is under no
    /// disk by its name, so every writer's file asked while this
    /// is out shares a plain line and a warning, each naming the
    /// first asked then: the last word may name a file that
    /// answered, or another writer's.
    pub(super) fn followed(&mut self, (path, asking): (&Path, Asking), now: f64) -> Option<String> {
        let warns = now - self.since >= MET;
        let onto = match asking {
            Asking::Room => self.path == path,
            Asking::Place | Asking::Write => path.starts_with(&self.path),
            // Its name says nothing of where it lies.
            Asking::Open => false,
        };
        let told = |&(asked, of_it, warned): &(Asking, bool, bool)| {
            (warned && !warns) || (asked == asking && warned == warns && (of_it || !onto))
        };
        if self.followed.iter().any(told) {
            return None;
        }
        self.followed.push((asking, onto, warns));
        let (silent, asked) = (crate::said(&self.path), crate::said(path));
        let (asks, (its, _, its_of)) = (asking.words().1, self.asking.words());
        let idle = "the guard does nothing, and its status goes unstamped";
        // A folder or a state is named whichever it is: only what
        // the heartbeat's thread asks of its path, the disk's room
        // or a write into the state, is asked of it "too".
        let whom = match (onto, self.path == path) {
            (false, _) => asked,
            (true, true) if self.asking == asking => "it too".to_owned(),
            (true, true) => format!("{asked} itself"),
            (true, false) => format!("{asked} under it"),
        };
        if !warns {
            let should = ["should neither answer", "should it not answer"][usize::from(onto)];
            return Some(format!(
                "disk-guard: the heartbeat's {its_of} {silent} is out as the step \
                 {asks} {whom}: {should}, {idle}"
            ));
        }
        self.found = self.found.max(2);
        let until = ["while neither answers", "until it answers"][usize::from(onto)];
        Some(format!(
            "{WARNING_LEVEL}disk-guard: {silent} hasn't answered the heartbeat's {its} \
             for {}, and the step now {asks} {whom}: {until} {idle}",
            span(now - self.since)
        ))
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
    // very disk. A measure a pacer's second beat named is warned
    // of by the step all the same: that beat's line says nothing
    // of a step held beside the disk.
    #[test]
    fn a_step_that_only_met_a_measure_says_no_answer_and_one_named_is_still_said() {
        let (silent, beside) = (Path::new("/data"), Path::new("/home"));
        let mut met = Out::asked(silent, 100.0, By::Heartbeat);
        let only_met = [
            met.followed((beside, Asking::Room), 100.0),
            met.followed((silent, Asking::Room), 100.2),
            met.answered(100.5, None),
        ];
        let mut named = Out::asked(silent, 100.0, By::Heartbeat);
        let beats = [named.unanswered(110.0), named.unanswered(120.0)];
        let after = [
            named.followed((beside, Asking::Room), 125.0),
            named.followed((silent, Asking::Room), 130.0),
        ];
        let warns = crate::WARNING_LEVEL;
        let unanswered =
            format!("{warns}disk-guard: /data hasn't answered the heartbeat's measure");
        let idle = "the guard does nothing, and its status goes unstamped";
        assert_eq!(
            (
                only_met.map(|said| said.is_some()),
                beats.map(|said| said.is_some()),
                after
            ),
            (
                [true, true, false],
                [false, true],
                [
                    Some(format!(
                        "{unanswered} for 25 s, and the step now measures /home: while \
                         neither answers {idle}"
                    )),
                    Some(format!(
                        "{unanswered} for 30 s, and the step now measures it too: until it \
                         answers {idle}"
                    ))
                ]
            ),
            "a measure the step only met was said to have answered; or the step said \
             nothing of one a pacer's second beat had named, as it went out on a disk \
             beside it or as it came to ask that very disk"
        );
    }

    // What the step has said bounds what it says after. Once it
    // has asked the silent disk, it names none beside it of that
    // kind: named, the line of the silent disk was the last no
    // longer. And once it has warned of one beside, a clock set
    // back has it say nothing plainly, of one beside or of the
    // silent disk, measured or looked up: said, a plain line
    // followed a warning, and the measure's answer a plain line.
    #[test]
    fn a_step_names_none_beside_the_silent_disk_after_it_nor_plainly_after_a_warning() {
        let (silent, beside) = (Path::new("/data"), Path::new("/home"));
        let room = Asking::Room;
        let mut first = Out::asked(silent, 100.0, By::Heartbeat);
        let onto_first = [(silent, 100.2), (beside, 100.4)]
            .map(|(path, now)| first.followed((path, room), now).is_some());
        let mut warned = Out::asked(silent, 100.0, By::Heartbeat);
        let set_back = [(beside, 125.0), (beside, 100.5), (silent, 100.6)]
            .map(|(path, now)| warned.followed((path, room), now).is_some());
        let looked_up = warned.followed((beside, Asking::Place), 100.7).is_some();
        assert_eq!(
            (onto_first, set_back, looked_up),
            ([true, false], [true, false, false], false),
            "a step that asked the silent disk first named one beside it after; or one \
             that had warned of a disk beside said plainly, its clock set back, that \
             the two met, that it measured the silent disk too, or that it looked a \
             folder up"
        );
    }

    // A write into the guard's state is asked of no disk's room
    // and looked up nowhere. Said as a measure, a state that takes
    // no write read as a disk nobody could measure. A step's is
    // said under the silent disk where the state lies under its
    // path, and of the very state the heartbeat's thread writes
    // as of it too; and that thread is said back from its write,
    // not answered, since a keeper hands back no failure.
    #[test]
    fn a_write_into_the_state_is_said_as_a_write_and_not_as_a_measure() {
        let (state, silent) = (Path::new("/data/state"), Path::new("/data"));
        let write = Asking::Write;
        let mut probe = Out::asked(state, 100.0, By::Step).of(write);
        let unanswered = [probe.unanswered(110.0), probe.unanswered(140.0)];
        let answered = probe.answered(150.0, None);
        let mut measure = Out::asked(silent, 100.0, By::Heartbeat);
        let under = [100.5, 103.0].map(|now| measure.followed((state, write), now));
        let mut keeps = Out::asked(state, 100.0, By::Heartbeat).of(write);
        let onto = [(state, write, 100.5), (silent, Asking::Room, 103.0)]
            .map(|(path, asking, now)| keeps.followed((path, asking), now));
        let back = keeps.back(104.0);
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        let said = [
            format!(
                "{warns}disk-guard: /data/state hasn't answered a write for 40 s; until it \
                 does the guard's steps wait on it, and its status goes unstamped"
            ),
            "disk-guard: /data/state answered its write after 50 s".to_owned(),
            format!(
                "disk-guard: the heartbeat's measure of /data is out as the step writes \
                 into /data/state under it: should it not answer, {idle}"
            ),
            format!(
                "{warns}disk-guard: /data hasn't answered the heartbeat's measure for 3 s, \
                 and the step now writes into /data/state under it: until it answers {idle}"
            ),
            format!(
                "disk-guard: the heartbeat's write into /data/state is out as the step \
                 writes into it too: should it not answer, {idle}"
            ),
            format!(
                "{warns}disk-guard: /data/state hasn't answered the heartbeat's write for \
                 3 s, and the step now measures /data: while neither answers {idle}"
            ),
            "disk-guard: the heartbeat's thread is back from its write into /data/state \
             after 4 s"
                .to_owned(),
        ];
        let [first, second] = unanswered;
        let ([third, fourth], [fifth, sixth]) = (under, onto);
        assert_eq!(
            (first, [second, answered, third, fourth, fifth, sixth, back]),
            (None, said.map(Some)),
            "a write into the state the step is out on isn't named as a write at the \
             second beat to find it, or its answer isn't; or a step that writes there \
             behind the heartbeat's measure, or behind that thread's own write, or \
             measures behind that write, says another thing than which; or the \
             heartbeat's thread isn't said back from a write it was warned of"
        );
    }

    // Only what the heartbeat's thread asks of its path is asked
    // of it "too". A state that is a watched disk's own path is
    // written into behind a measure of it, and measured behind a
    // write into it: said as "it too", a line told of a second
    // write, or a second measure, that nobody made.
    #[test]
    fn another_asking_of_the_silent_path_is_not_said_as_asked_of_it_too() {
        let path = Path::new("/data");
        let asked = || Out::asked(path, 100.0, By::Heartbeat);
        let (mut measure, mut write) = (asked(), asked().of(Asking::Write));
        let written = measure.followed((path, Asking::Write), 100.5);
        let measured = write.followed((path, Asking::Room), 100.5);
        let said = [
            "the heartbeat's measure of /data is out as the step writes into /data itself",
            "the heartbeat's write into /data is out as the step measures /data itself",
        ]
        .map(|said| {
            Some(format!(
                "disk-guard: {said}: should it not answer, the guard does nothing, and \
                 its status goes unstamped"
            ))
        });
        assert_eq!(
            [written, measured],
            said,
            "a write into the very path the heartbeat's thread measures, or a measure \
             of the one it writes into, was said as asked of it too"
        );
    }

    // The heartbeat's thread is said back from a write only where
    // a step warned of it: said of every keeping, a guard at work
    // wrote the line at every beat.
    #[test]
    fn the_heartbeats_thread_is_said_back_from_no_write_a_step_only_met() {
        let path = Path::new("/data");
        let asked = || Out::asked(path, 100.0, By::Heartbeat).of(Asking::Write);
        let mut met = asked();
        let followed = met.followed((path, Asking::Room), 100.5).is_some();
        assert_eq!(
            (followed, [met.back(101.0), asked().back(101.0)]),
            (true, [None, None]),
            "a step that went out behind the heartbeat's write said nothing; or that \
             thread was said back from a write that a step only met, or that met nobody"
        );
    }

    // A run is warned of where more than half the beats its line
    // counts found the step out, and said plainly otherwise. A
    // guard at work
    // in a survey reaches no status for minutes: two of its beats
    // that each met an asking, warned of, read as a guard held.
    #[test]
    fn a_run_few_of_whose_beats_found_the_step_out_is_said_plainly() {
        let mut out = Out::asked(Path::new("/a"), 100.0, By::Step).of(Asking::Place);
        out.unanswered(109.0);
        let said = [(2, 3, 49.0), (2, 4, 19.0)].map(|run| out.found_in_run(109.0, run));
        let line = |level: &str, beats: u32, over: &str| {
            Some(format!(
                "{level}disk-guard: the heartbeat's thread found the step out at 2 of its \
                 last {beats} beats, the step's thread having reached neither its \
                 status nor a beat of a pass for at least {over}: it is out now on a \
                 lookup of /a, for 9 s"
            ))
        };
        assert_eq!(
            said,
            [
                line(crate::WARNING_LEVEL, 3, "1 m"),
                line("", 4, "1 m 30 s")
            ],
            "a run two of whose three beats found the step out wasn't warned of, or \
             one with two of four was"
        );
    }

    // A file a writer has open is named by the writer: gone, or
    // another namespace's, its name may lie under a watched disk
    // it isn't on. Said as a folder of the guard's own, a line
    // sent its reader to a disk that answers, and read one under
    // the heartbeat's silent disk as that disk's.
    #[test]
    fn a_writers_open_file_is_said_as_one_and_as_under_no_disk() {
        let file = Path::new("/data/log (deleted)");
        let mut out = Out::asked(file, 100.0, By::Step).of(Asking::Open);
        let first = out.unanswered(110.0);
        let run = out.found_in_run(110.0, (2, 3, 49.0));
        let unanswered = [first, out.unanswered(140.0)];
        let failed = out.answered(150.0, Some(&io::Error::other("stale")));
        let mut heartbeats = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let open = (file, Asking::Open);
        let other = (Path::new("/data/other"), Asking::Open);
        let asks = [(open, 100.5), (open, 100.6), (open, 103.0), (other, 104.0)];
        let follows = asks.map(|(asked, now)| heartbeats.followed(asked, now));
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        assert_eq!(
            (unanswered, failed, follows),
            (
                [
                    None,
                    Some(format!(
                        "{warns}disk-guard: a writer's open file /data/log (deleted) \
                         hasn't answered a lookup for 40 s; until it does the guard's \
                         steps wait on it, and its status goes unstamped"
                    ))
                ],
                Some(format!(
                    "{warns}disk-guard: a writer's open file /data/log (deleted) failed \
                     its lookup after 50 s: stale"
                )),
                [
                    Some(format!(
                        "disk-guard: the heartbeat's measure of /data is out as the step \
                         looks up a writer's open file /data/log (deleted): should \
                         neither answer, {idle}"
                    )),
                    None,
                    Some(format!(
                        "{warns}disk-guard: /data hasn't answered the heartbeat's measure \
                         for 3 s, and the step now looks up a writer's open file \
                         /data/log (deleted): while neither answers {idle}"
                    )),
                    None
                ]
            ),
            "a writer's open file the step is out looking up wasn't named as one \
             before its name; or one whose name lies under the heartbeat's silent \
             disk was said as under it, or said twice before the disk was warned \
             of; or a second file of the walk was said after the warning"
        );
        assert!(
            run.is_some_and(|run| run.ends_with(
                "it is out now on a lookup of a writer's open file /data/log (deleted), for 10 s"
            )),
            "a run's line didn't name a writer's open file as what the step is out on"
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
        let (silent, under) = (Path::new("/data"), Path::new("/data/builds"));
        let (place, room) = (Asking::Place, Asking::Room);
        let asks = [
            (folder, place, 100.5),
            (under, place, 100.6),
            (Path::new("/data/logs"), place, 100.65),
            (Path::new("/var/tmp"), place, 100.7),
            (silent, place, 100.72),
            (Path::new("/home"), room, 100.75),
            (silent, room, 100.8),
            (folder, place, 103.0),
            (under, place, 104.0),
        ];
        let follows = asks.map(|(path, asking, now)| heartbeats.followed((path, asking), now));
        let mut itself = Out::asked(silent, 100.0, By::Heartbeat);
        let itself = itself.followed((silent, place), 100.1);
        let warns = crate::WARNING_LEVEL;
        let idle = "the guard does nothing, and its status goes unstamped";
        let met = |asks: &str| {
            Some(format!(
                "disk-guard: the heartbeat's measure of /data is out as the step {asks}, {idle}"
            ))
        };
        let behind = |lasted: &str, asks: &str| {
            Some(format!(
                "{warns}disk-guard: /data hasn't answered the heartbeat's measure for \
                 {lasted}, and the step now {asks} {idle}"
            ))
        };
        assert_eq!(
            (unanswered, failed, follows, itself),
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
                    met("looks up /home/cache: should neither answer"),
                    met("looks up /data/builds under it: should it not answer"),
                    None,
                    None,
                    None,
                    met("measures /home: should neither answer"),
                    met("measures it too: should it not answer"),
                    behind("3 s", "looks up /home/cache: while neither answers"),
                    behind("4 s", "looks up /data/builds under it: until it answers"),
                ],
                met("looks up /data itself: should it not answer")
            ),
            "a folder the step is out looking up isn't named as a lookup at the second \
             beat to find it so, or as it fails; or a step that goes out looking one up \
             behind the heartbeat's thread says it measures the folder; or names no \
             folder of its own at or under the path that thread measures, the first \
             alone, or one beside after it; or says nothing of the first disk it \
             measures after, or as it then measures that path; or that it looks up \
             \"it too\" where the folder is that very path"
        );
    }

    // The guard asks the disk of folders another process named: one
    // an account asks cleared, a tree a session left, the folder a
    // collect is asked for. Named as it is in a line of the guard's
    // own, one holding a line break wrote a second line, which read
    // as the guard's.
    #[test]
    fn a_folder_a_line_cant_say_as_it_is_is_said_quoted_in_every_line_that_names_it() {
        let odd = Path::new("/data/one\ntwo");
        let asked = || Out::asked(odd, 100.0, By::Step).of(Asking::Place);
        let twice = |out: &mut Out| [out.unanswered(110.0), out.unanswered(140.0)];
        let (mut out, mut failed, mut run) = (asked(), asked(), asked());
        let mut open = asked().of(Asking::Open);
        let opened = twice(&mut open)[1].take();
        let unanswered = twice(&mut out)[1].take();
        let _ = twice(&mut failed);
        let _ = run.unanswered(110.0);
        let mut kept = Out::asked(odd, 100.0, By::Heartbeat).of(Asking::Write);
        let _ = twice(&mut kept);
        let mut silent = Out::asked(odd, 100.0, By::Heartbeat);
        let mut beside = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
        let lines = [
            unanswered,
            run.found_in_run(120.0, (3, 4, 60.0)),
            out.answered(150.0, None),
            failed.answered(150.0, Some(&io::Error::other("stale"))),
            kept.back(150.0),
            silent.followed((Path::new("/home"), Asking::Room), 103.0),
            beside.followed((odd, Asking::Place), 103.0),
            opened,
            open.answered(150.0, None),
        ];
        let whole = |line: &Option<String>| {
            let line = line.as_deref().unwrap_or_default();
            line.contains(r#""/data/one\ntwo""#) && !line.contains('\n')
        };
        assert_eq!(
            lines.each_ref().map(whole),
            [true; 9],
            "a folder whose name holds a line break was named as it is, or not at \
             all: by the second beat to find it out, by a beat that names a run, as \
             it answered, as it failed, as the heartbeat's thread came back from a \
             write there, or by a step that went out behind a measure of it or \
             looking it up; or a writer's open file so named was, by the second \
             beat or as it answered: {lines:?}"
        );
    }
}
