//! A run of the heartbeat's beats that find the step out, its
//! thread reaching neither its status nor a beat of a pass
//! between them: which beats it counts, when one may name it,
//! and when it is over.

use crate::words::span;

/// The heartbeat's beats from the first that found the step out,
/// the step's thread reaching neither its status nor a beat of a
/// pass since: how many found it out, how many there were, when
/// the first was, how many are to have found it out before a run
/// is named next and how many more before the naming after,
/// how many had found it out by the last line said of it and
/// how many beats there were before the first to find it out
/// since,
/// whether a beat has named one, and how many times that thread
/// has reached either, with how many it had by the first beat.
/// It reaches its status as
/// it comes to write it, whether it then writes or finds no news
/// to, part way through a step as at its end, and a beat of a
/// pass as its pacer begins one (`worked`). Either ends it all,
/// and a named run's end is said then. A beat that finds the
/// step in is one of the beats and says nothing, the step's
/// thread having reached nothing: in at a beat, the step is
/// between two askings, or at a write nothing holds as out, and
/// said in, a held guard read as over its outage. It ends no
/// count: a step that crawls, in at one beat of three, was
/// warned of at two beats every minute and a half where such a
/// beat began the run anew, and once in all where the beats that
/// found it out had to run on to be named again. So a line says
/// how many of the beats, from the first to find the step out
/// since the run's last line, found it out, and not that they
/// ran, and warns only where more than half did:
/// two beats minutes apart that each met an asking of a guard
/// at work, in a survey that reaches no status for as long, are
/// two of many, and said so plainly; weighed over the whole
/// run, or from the last line through the quiet beats after
/// it, the crawl behind such a stretch was said plainly for as
/// long as the stretch had lasted. Nor is any of it counted by the
/// status's stamp: a step with no news stamps none for half a
/// minute, so two beats that each met an asking of a working
/// guard had none between them; and the heartbeat's own measure
/// stamps it in memory, so a run ended with the file unstamped.
/// A step that fails before it reaches its status counts
/// nothing.
#[derive(Default)]
pub(super) struct Run {
    out: u32,
    beats: u32,
    first: f64,
    next: u32,
    gap: u32,
    said: (u32, u32),
    named: bool,
    ended: u64,
    seen: u64,
}

impl Run {
    /// Takes a beat of the heartbeat's made at `now`, which found
    /// the step `out` or in, and answers the run where this beat
    /// may name it (`Out::found_in_run`): how many beats found
    /// the step out, of how many, from the first to find it out
    /// since its last line, and when the first of all did; and
    /// what is said of a named run this beat finds over. A run
    /// may be named from the second beat to find the step out,
    /// and after a line is said of it, from two such beats on,
    /// then four after a warning, each gap twice the last
    /// (`named`): named once, a step that crawled for an hour
    /// left one line a minute in.
    /// Its end is said by the beat that
    /// finds the step's thread reached what ends it, and timed to
    /// that beat from the first of all that found the step out:
    /// when that thread reached it is kept nowhere.
    pub(super) fn beats(
        &mut self,
        out: bool,
        now: f64,
    ) -> (Option<(u32, u32, f64)>, Option<String>) {
        let mut ended = None;
        if self.seen != self.ended {
            let lasted = span(now - self.first);
            ended = self.named.then(|| {
                format!(
                    "disk-guard: the heartbeat's thread finds the step's thread reached \
                     its status or a beat of a pass again, {lasted} after it first found \
                     the step out"
                )
            });
            *self = Run {
                ended: self.ended,
                seen: self.ended,
                ..Run::default()
            };
        }
        if out && self.next == 0 {
            (self.first, self.next, self.gap) = (now, 2, 2);
        }
        if self.next == 0 {
            return (None, ended);
        }
        self.beats = self.beats.saturating_add(1);
        if !out {
            return (None, ended);
        }
        if self.out == self.said.0 {
            self.said.1 = self.beats.saturating_sub(1);
        }
        self.out = self.out.saturating_add(1);
        let names = self.out >= self.next;
        let (out, beats) = self.said;
        let since = (
            self.out.saturating_sub(out),
            self.beats.saturating_sub(beats),
            self.first,
        );
        (names.then_some(since), ended)
    }

    /// Whether a line that counts a run so (`beats`) is a
    /// warning: more than half its beats found the step out.
    pub(super) fn warns((out, beats, _): (u32, u32, f64)) -> bool {
        out.saturating_mul(2) > beats
    }

    /// Holds the run as named, so that its end is said, its next
    /// line counting from the first beat after this one to find
    /// the step out, and its next naming a gap of such beats on:
    /// twice the last gap after a line that `warned`, and two
    /// after a plain one. A plain line that doubled it left the
    /// crawl behind a survey, three plain lines in, unnamed for
    /// its first sixteen beats; and counted from the line, the
    /// quiet beats after one were weighed against the crawl
    /// behind them. Counted from a line said and not from a
    /// beat that could have said one: an asking out through
    /// eight beats is named as itself, and with each of them
    /// doubling it, the crawl after it was first named eight
    /// minutes in. And a gap, not twice the beats so far: those
    /// count the beats one asking was out through, and after a
    /// folder that held the step for two hours, the crawl behind
    /// it was named once and then not for two hours more.
    pub(super) fn named(&mut self, warned: bool) {
        self.named = true;
        self.said = (self.out, self.beats);
        let gap = if warned { self.gap } else { 2 };
        self.next = self.out.saturating_add(gap);
        self.gap = gap.saturating_mul(2);
    }

    /// Counts the step's thread reaching its status, or a beat of
    /// a pass.
    pub(super) fn worked(&mut self) {
        self.ended = self.ended.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::Run;

    // A run is named from the second beat to find the step out,
    // whether those beats ran on or not, and after a line said
    // of it, from two such beats on, then four. Begun anew, or
    // its beats made to run on, at a beat that found the step
    // in, a step in at one beat of three was warned of every
    // minute and a half, or once; its next naming put off by a
    // beat that could have named it and said no line, or to
    // twice the beats so far, the crawl behind a folder that
    // held the step went unnamed for as long as the folder had.
    // Each naming counts the beats from the first to find the
    // step out since the last line said, and a plain line puts
    // the gap back to two: counted from the line, or its gap
    // doubled, the crawl behind a quiet stretch was said plainly
    // at a gap that had grown, and warned of a gap twice that on.
    #[test]
    fn a_run_is_named_a_doubling_gap_of_beats_after_a_line_was_last_said() {
        let (out, said, none) = ((true, false), (true, true), (false, false));
        let found = [
            none, out, none, none, out, said, none, out, said, out, out, out, said, none, out,
            none, none, none, none, none, none, none, none, out, out, out, out, out, out, said,
            out, said,
        ];
        let (mut run, mut beat) = (Run::default(), 0.0);
        let named = found.map(|(out, said)| {
            beat += 30.0;
            let named = run.beats(out, beat).0;
            if let (true, Some(named)) = (said, named) {
                run.named(Run::warns(named));
            }
            named
        });
        let expected = [
            (4, (2, 4)),
            (5, (3, 5)),
            (8, (2, 2)),
            (12, (4, 4)),
            (29, (8, 16)),
            (31, (2, 2)),
        ];
        let mut unnamed = [None; 32];
        for (beat, (out, beats)) in expected {
            unnamed[beat] = Some((out, beats, 60.0));
        }
        assert_eq!(
            named, unnamed,
            "a beat that found the step in began a run, or ended one's count; or a \
             run wasn't held out to be named at each beat from the second to find \
             the step out until a line was said, at the third of five; or wasn't \
             next two such beats on, both counted from the first to find the step \
             out since that line, and then four, all four; or the crawl behind \
             eight quiet beats wasn't named at the gap of eight as eight of sixteen, \
             the beat before the stretch's first out left out; or that plain line \
             didn't put the gap back to two; or a run wasn't timed from the first \
             that found the step out"
        );
    }
}
