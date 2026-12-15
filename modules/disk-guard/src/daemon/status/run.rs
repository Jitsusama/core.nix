//! A run of the heartbeat's beats that find the step out, its
//! thread reaching neither its status nor a beat of a pass
//! between them: which beats it counts, when one may name it,
//! and when it is over.

use crate::words::span;

/// The heartbeat's beats from the first that found the step out,
/// the step's thread reaching neither its status nor a beat of a
/// pass since: how many found it out, how many there were, when
/// the first was, how many are to have found it out before a
/// line is next due of it and how many more before the one
/// after, which of its last eight found it out, whether its
/// last line was a warning, whether a beat has named one, and
/// how many times that thread has reached either, with how many
/// it had by the first beat.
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
/// how many of the run's last eight beats found the step out,
/// and not that they ran, and warns only where more than half
/// did: two beats minutes apart that each met an asking of a
/// guard at work, in a survey that reaches no status for as
/// long, are two of eight, and said so plainly. The last eight,
/// whatever lines were said: weighed over the whole run, the
/// crawl behind a quiet stretch was said plainly for as long as
/// the stretch had lasted; and weighed from its last line, two
/// beats decided it, so a run out at half its beats was warned
/// of at every line or at none by where its first beat fell. A
/// run fewer than eight beats old is weighed over the beats it
/// has had: a guard held is warned of at its second beat. Nor
/// is any of it counted by the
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
    recent: u8,
    warned: bool,
    named: bool,
    ended: u64,
    seen: u64,
}

impl Run {
    /// Takes a beat of the heartbeat's made at `now`, which found
    /// the step `out` or in, and answers the run where this beat
    /// may name it (`Out::found_in_run`): how many of its last
    /// eight beats found the step out, of how many where it has
    /// had fewer, and when the first of all did; and what is
    /// said of a named run this beat finds over. A run may be
    /// named from the second beat to find the step out, and
    /// after a line is said of it, from two such beats on, then
    /// four, each gap twice the last (`named`): named once, a
    /// step that crawled for an hour left one line a minute in.
    /// It may be named at once besides where its last line was
    /// plain and this beat weighs it a warning: left to the gap,
    /// the crawl behind a survey's plain lines went unnamed for
    /// as many beats as the gap had grown to. Eight beats in a
    /// row that find the step in begin its lines anew, the next
    /// due from the second beat on to find it out: at the gap
    /// its warnings had doubled, a second crawl a quiet stretch
    /// on went unnamed for as long as the first had been warned
    /// of.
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
        self.recent = self.recent << 1 | u8::from(out);
        if !out {
            if self.recent == 0 {
                (self.next, self.gap) = (self.out.saturating_add(2), 2);
            }
            return (None, ended);
        }
        self.out = self.out.saturating_add(1);
        let last = (
            self.recent.count_ones(),
            self.beats.min(u8::BITS),
            self.first,
        );
        let turned = self.named && !self.warned && Self::warns(last);
        ((self.out >= self.next || turned).then_some(last), ended)
    }

    /// Whether a line that counts a run so (`beats`) is a
    /// warning: more than half its beats found the step out.
    pub(super) fn warns((out, beats, _): (u32, u32, f64)) -> bool {
        out.saturating_mul(2) > beats
    }

    /// Holds the run as named, so that its end is said, with
    /// whether its line `warned`, and its next line due a gap
    /// of beats that find the step out on, each gap twice the
    /// last whatever the line's level: a gap a plain line put
    /// back to two said a line at every second such beat for as
    /// long as a run stayed plain. Counted from a line said and
    /// not from a
    /// beat that could have said one: an asking out through
    /// eight beats is named as itself, and with each of them
    /// doubling it, the crawl after it was first named eight
    /// minutes in. And a gap, not twice the beats so far: those
    /// count the beats one asking was out through, and after a
    /// folder that held the step for two hours, the crawl behind
    /// it was named once and then not for two hours more.
    pub(super) fn named(&mut self, warned: bool) {
        (self.named, self.warned) = (true, warned);
        self.next = self.out.saturating_add(self.gap);
        self.gap = self.gap.saturating_mul(2);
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

    /// What each beat of `found`, thirty seconds apart, answers
    /// that may name the run, by the beat's number from one: at
    /// an `O` the step is found out and the line the beat may
    /// say is said, at an `o` it is found out and none is, as
    /// on an asking the beat before found too, and at any other
    /// it is found in.
    fn named(found: &str) -> Vec<(u32, (u32, u32, f64))> {
        let mut run = Run::default();
        let beats = (1_u32..).zip(found.chars());
        let named = beats.filter_map(|(beat, found)| {
            let named = run.beats(found != 'I', f64::from(beat) * 30.0).0?;
            if found == 'O' {
                run.named(Run::warns(named));
            }
            Some((beat, named))
        });
        named.collect()
    }

    /// `named`, of a run whose first beat found the step out.
    fn lines(found: &str) -> Vec<(u32, (u32, u32))> {
        let named = named(found).into_iter();
        named
            .map(|(beat, (out, beats, _))| (beat, (out, beats)))
            .collect()
    }

    // A run is named from the second beat to find the step out,
    // whether those beats ran on or not, and after a line said
    // of it, from two such beats on, then four, then eight.
    // Begun anew, or its beats made to run on, at a beat that
    // found the step in, a step in at one beat of three was
    // warned of every minute and a half, or once; its next
    // naming put off by a beat that could have named it and
    // said no line, or to twice the beats so far, the crawl
    // behind a folder that held the step went unnamed for as
    // long as the folder had.
    #[test]
    fn a_run_is_named_a_doubling_gap_of_beats_after_a_line_was_last_said() {
        let expected = [
            (5, (2, 4)),
            (6, (3, 5)),
            (9, (5, 8)),
            (13, (7, 8)),
            (21, (8, 8)),
        ];
        let expected = expected.map(|(beat, (out, beats))| (beat, (out, beats, 60.0)));
        assert_eq!(
            named("IoIIoOIoOoooOoooooooOo"),
            expected,
            "a beat that found the step in began a run, or ended one's count; or a \
             run wasn't held out to be named at each beat from the second to find \
             the step out until a line was said, at the third of five; or wasn't \
             named next two such beats on, then four, then eight, a beat that said \
             no line putting none of them off; or a line didn't count the run's \
             last eight beats, or all it had had where fewer; or a run wasn't timed \
             from the first that found the step out"
        );
    }

    // A run out at half its beats is said plainly once it has
    // had eight, wherever its first beat fell, and its plain
    // lines thin as any. Weighed from its last line, two beats
    // decided each line: the run whose pairs straddled a line
    // was plain for good, and the same run a beat on was warned
    // of every time. Its first lines weigh the few beats it has
    // had, so they differ.
    #[test]
    fn a_run_out_at_half_its_beats_is_said_plainly_wherever_its_first_beat_fell() {
        let (straddling, running) = (lines(&"OIIO".repeat(8)), lines(&"OOII".repeat(8)));
        assert_eq!(
            (straddling, running),
            (
                vec![(4, (2, 4)), (5, (3, 5)), (13, (4, 8)), (29, (4, 8))],
                vec![(2, (2, 2)), (6, (4, 6)), (14, (4, 8)), (30, (4, 8))]
            ),
            "a run found out at four of every eight beats wasn't said as four of \
             its last eight, at a gap of four such beats and then of eight, with \
             its pairs of beats apart or together; or the first lines of either \
             weren't weighed over the beats it had had"
        );
    }

    // A guard at work whose beats seldom meet an asking is told
    // of little: eight beats in a row that find the step in
    // begin the run's lines anew, so beats minutes apart name
    // nothing, and two that fall together after them are two of
    // eight, said plainly. And a run that stays plain says its
    // lines at a doubling gap: at a gap a plain line put back
    // to two, a step out at one beat of three said a line every
    // three minutes for as long as it crawled.
    #[test]
    fn a_run_few_of_whose_beats_find_the_step_out_says_few_lines_and_plain_ones() {
        let seldom = format!("O{}O{}OO", "I".repeat(10), "I".repeat(20));
        assert_eq!(
            (lines(&seldom), lines(&"OII".repeat(16))),
            (
                vec![(34, (2, 8))],
                vec![(4, (2, 4)), (10, (3, 8)), (22, (3, 8)), (46, (3, 8))]
            ),
            "a beat that found the step out alone, eight or more that found it in \
             before it, named a run; or two together after such beats weren't \
             said as two of the last eight; or a run out at one beat of three \
             didn't say its plain lines two, four and eight such beats apart"
        );
    }

    // The crawl behind a quiet stretch is warned of at its fifth
    // beat, whether the run's last line was plain or a warning,
    // and at a doubling gap from there. Left to the gap its
    // lines had doubled, it went unnamed for as long as the run
    // had said lines; and weighed with more beats than eight, it
    // was said plainly for as long as the stretch had lasted.
    #[test]
    fn the_crawl_behind_a_quiet_stretch_is_warned_of_at_its_fifth_beat() {
        let behind = |before: &str| format!("{before}{}{}", "I".repeat(12), "O".repeat(14));
        let (plain, warned) = (lines(&behind("OIIO")), lines(&behind(&"O".repeat(16))));
        let crawl = |at: u32| {
            [
                (at + 2, (2, 8)),
                (at + 4, (4, 8)),
                (at + 5, (5, 8)),
                (at + 13, (8, 8)),
            ]
        };
        assert_eq!(
            (plain, warned),
            (
                [&[(4, (2, 4))][..], &crawl(16)].concat(),
                [
                    &[(2, (2, 2)), (4, (4, 4)), (8, (8, 8)), (16, (8, 8))][..],
                    &crawl(28)
                ]
                .concat()
            ),
            "the crawl behind twelve beats that found the step in wasn't named at \
             its second and fourth beats, plainly, as two and four of the last \
             eight; or wasn't warned of at its fifth, the first to make it more \
             than half; or not again eight beats on; after one plain line, or \
             after four warnings whose gap had grown to sixteen"
        );
    }

    // Fewer than eight beats that find the step in begin nothing
    // anew: the run's next line stays due where it was, and
    // says what its last eight beats found, one of them here.
    // The crawl behind them is warned of at its fifth beat all
    // the same, its last line plain.
    #[test]
    fn a_quiet_stretch_under_eight_beats_begins_no_lines_anew() {
        let found = format!("OIIOIO{}{}", "I".repeat(7), "O".repeat(5));
        assert_eq!(
            lines(&found),
            [(4, (2, 4)), (14, (1, 8)), (18, (5, 8))],
            "seven beats that found the step in put off the line due at the run's \
             fourth beat to find it out, or it didn't say one of its last eight; \
             or the crawl it opened wasn't warned of at its fifth beat"
        );
    }
}
