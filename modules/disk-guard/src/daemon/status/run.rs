//! A run of the heartbeat's beats that find the step out, its
//! thread reaching neither its status nor a beat of a pass
//! between them: which beats it counts, when one may name it,
//! and when it is over.

use crate::words::span;

/// The heartbeat's beats from the first that found the step out,
/// the step's thread reaching neither its status nor a beat of a
/// pass since: how many found it out, how many there were, when
/// the first was, how many are to have found it out before a
/// plain line is next due of it, and a warning, and how many
/// more before the one after of each, which of its last eight
/// found it out, whether a beat has named one, and how many
/// times that thread has reached either, with how many it had
/// by the first beat.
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
    next: [u32; 2],
    gaps: [u32; 2],
    recent: u8,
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
    /// Its plain lines and its warnings each keep a gap of
    /// their own, and a beat names it where a line of the level
    /// the beat weighs it at is due: at one gap for both, the
    /// crawl behind a survey's plain lines went unnamed for as
    /// many beats as those lines had grown the gap to, or named
    /// at once, not again for as long. Eight beats in a row
    /// that find the step in begin its warnings anew, so the
    /// crawl behind them is warned of at its fifth beat, the
    /// first to make it more than half of eight, and put its
    /// next plain line off two beats that find it out: at the
    /// gap its warnings had
    /// doubled, a second crawl a quiet stretch on went unnamed
    /// for as long as the first had been warned of, and a beat
    /// alone, minutes after the last, named a run. They leave
    /// the plain lines' gap as it is: begun anew, a guard at
    /// work two of whose askings met beats together every few
    /// minutes was told so each time.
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
        if out && self.next == [0; 2] {
            (self.first, self.next, self.gaps) = (now, [2; 2], [2; 2]);
        }
        if self.next == [0; 2] {
            return (None, ended);
        }
        self.beats = self.beats.saturating_add(1);
        self.recent = self.recent << 1 | u8::from(out);
        if !out {
            if self.recent == 0 {
                let anew = self.out.saturating_add(2);
                (self.next, self.gaps[1]) = ([self.next[0].max(anew), anew], 2);
            }
            return (None, ended);
        }
        self.out = self.out.saturating_add(1);
        let last = (
            self.recent.count_ones(),
            self.beats.min(u8::BITS),
            self.first,
        );
        let due = self.next[usize::from(Self::warns(last))];
        ((self.out >= due).then_some(last), ended)
    }

    /// Whether a line that counts a run so (`beats`) is a
    /// warning: more than half its beats found the step out.
    pub(super) fn warns((out, beats, _): (u32, u32, f64)) -> bool {
        out.saturating_mul(2) > beats
    }

    /// Holds the run as named, so that its end is said, and
    /// the next line of its level, a warning where `warned`,
    /// due a gap of beats that find the step out on, each gap
    /// twice the last at either level: a gap a plain line put
    /// back to two said a line at every second such beat for as
    /// long as a run stayed plain. A plain line of a run under
    /// eight beats old puts its next warning off two such beats
    /// besides, later than any warning of so young a run was
    /// due: weighed over so few, the very next beat made three
    /// of five, and a guard at work read a plain line and a
    /// warning half a minute on. Counted from a line said and
    /// not from a
    /// beat that could have said one: an asking out through
    /// eight beats is named as itself, and with each of them
    /// doubling it, the crawl after it was first named eight
    /// minutes in. And a gap, not twice the beats so far: those
    /// count the beats one asking was out through, and after a
    /// folder that held the step for two hours, the crawl behind
    /// it was named once and then not for two hours more.
    pub(super) fn named(&mut self, warned: bool) {
        let level = usize::from(warned);
        self.named = true;
        self.next[level] = self.out.saturating_add(self.gaps[level]);
        self.gaps[level] = self.gaps[level].saturating_mul(2);
        if !warned && self.beats < u8::BITS {
            self.next[1] = self.out.saturating_add(2);
        }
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
    // had, so they differ; and a plain line among them puts off
    // the warning the next beat alone would make it.
    #[test]
    fn a_run_out_at_half_its_beats_is_said_plainly_wherever_its_first_beat_fell() {
        let (straddling, running) = (lines(&"OIIO".repeat(8)), lines(&"OOII".repeat(8)));
        assert_eq!(
            (straddling, running),
            (
                vec![(4, (2, 4)), (8, (4, 8)), (16, (4, 8)), (32, (4, 8))],
                vec![
                    (2, (2, 2)),
                    (6, (4, 6)),
                    (9, (4, 8)),
                    (13, (4, 8)),
                    (21, (4, 8))
                ]
            ),
            "a run found out at four of every eight beats wasn't said as four of \
             its last eight, two such beats on from its first plain line, then \
             four, then eight, with its pairs of beats apart or together; or the \
             first lines of either weren't weighed over the beats it had had; or \
             three of a run's first five beats were warned of the beat after a \
             plain line"
        );
    }

    // A guard at work whose beats seldom meet an asking is told
    // of little: eight beats in a row that find the step in put
    // the run's next line off, so beats minutes apart name
    // nothing, and two that fall together after them are two of
    // eight, said plainly. And a run that stays plain says its
    // lines at a doubling gap, quiet stretches between them or
    // none: at a gap a plain line, or such a stretch, put back
    // to two, a step out at one beat of three said a line every
    // three minutes, and one whose askings met two beats
    // together every five minutes a line each time.
    #[test]
    fn a_run_few_of_whose_beats_find_the_step_out_says_few_lines_and_plain_ones() {
        let seldom = format!("O{}O{}OO", "I".repeat(8), "I".repeat(20));
        let pairs = format!("OO{}", "I".repeat(8)).repeat(9);
        assert_eq!(
            (lines(&seldom), lines(&"OII".repeat(16)), lines(&pairs)),
            (
                vec![(32, (2, 8))],
                vec![(4, (2, 4)), (10, (3, 8)), (22, (3, 8)), (46, (3, 8))],
                vec![
                    (2, (2, 2)),
                    (12, (2, 8)),
                    (22, (2, 8)),
                    (42, (2, 8)),
                    (82, (2, 8))
                ]
            ),
            "a beat that found the step out alone, eight or more that found it in \
             before it, named a run; or two together after such beats weren't \
             said as two of the last eight; or a run out at one beat of three, or \
             at two together of every ten, didn't say its plain lines two, four \
             and eight such beats apart"
        );
    }

    // A plain line of a run under eight beats old puts its next
    // warning off two beats that find the step out, and no
    // further: put off longer, a step that then stayed out was
    // first warned of minutes on. One at a run's sixth beat
    // does as one at its fourth: left to the warning before it,
    // the beat after was warned of, half a minute behind a plain
    // line. A plain line of a run nine beats old puts none off,
    // the beat after it that makes five of eight warned of at
    // once; one at its seventh or eighth can't show either way:
    // the beat out after it makes four of eight at the most, and
    // the ninth beat drops the run's first, which found the step
    // out.
    #[test]
    fn a_young_runs_plain_line_puts_its_next_warning_off_two_beats_and_no_more() {
        assert_eq!(
            lines("OOIIIOOO"),
            vec![(2, (2, 2)), (6, (3, 6)), (8, (5, 8))],
            "a step out again behind a plain line at its run's sixth beat was \
             warned of at the seventh, or not at the eighth as five of eight"
        );
        assert_eq!(
            (lines("OIIOOO"), lines("OIIoIIooOO")),
            (
                vec![(4, (2, 4)), (6, (4, 6))],
                vec![
                    (4, (2, 4)),
                    (7, (3, 7)),
                    (8, (4, 8)),
                    (9, (4, 8)),
                    (10, (5, 8))
                ]
            ),
            "a step that stayed out after a plain line at its run's fourth beat \
             wasn't warned of two beats on, as four of six; or a plain line at a \
             run's ninth beat put off the warning the tenth made it, five of the \
             last eight"
        );
    }

    // The plain lines' gap outlasts a quiet stretch: a step out
    // at every other beat behind a long plain run and eight
    // quiet beats is said plainly where that run's next plain
    // line was due, and no sooner. Begun anew by the stretch,
    // the gap told a guard of each pair of its askings.
    #[test]
    fn a_runs_plain_gap_outlasts_a_quiet_stretch() {
        let pairs = format!("OO{}", "I".repeat(8)).repeat(9);
        let found = format!("{pairs}{}", "OI".repeat(40));
        let stretch = u32::try_from(pairs.len()).unwrap();
        let behind: Vec<_> = lines(&found)
            .into_iter()
            .filter(|(beat, _)| *beat > stretch)
            .collect();
        assert_eq!(
            behind,
            vec![(121, (4, 8))],
            "a step out at every other beat, behind pairs of beats whose plain \
             lines had grown their gap to sixteen, wasn't said plainly at the \
             sixteenth such beat alone, as four of the last eight"
        );
    }

    // The crawl behind a quiet stretch is warned of at its fifth
    // beat, whether the run's last line was plain or a warning,
    // and two such beats on, then four. Left to the gap its
    // warnings had doubled, it went unnamed for as long as the
    // run had been warned of; and weighed with more beats than
    // eight, it was said plainly for as long as the stretch had
    // lasted. Eight quiet beats are such a stretch.
    #[test]
    fn the_crawl_behind_a_quiet_stretch_is_warned_of_at_its_fifth_beat() {
        let behind = |before: &str, quiet| {
            lines(&format!("{before}{}{}", "I".repeat(quiet), "O".repeat(14)))
        };
        let (plain, warned) = (behind("OIIO", 12), behind(&"O".repeat(16), 8));
        assert_eq!(
            (plain, warned),
            (
                vec![
                    (4, (2, 4)),
                    (18, (2, 8)),
                    (21, (5, 8)),
                    (23, (7, 8)),
                    (27, (8, 8))
                ],
                vec![
                    (2, (2, 2)),
                    (4, (4, 4)),
                    (8, (8, 8)),
                    (16, (8, 8)),
                    (26, (2, 8)),
                    (28, (4, 8)),
                    (29, (5, 8)),
                    (31, (7, 8)),
                    (35, (8, 8))
                ]
            ),
            "the crawl behind twelve beats that found the step in, or eight, wasn't \
             warned of at its fifth, the first to make it more than half of the \
             last eight; or not again two beats on and four beats on from that; \
             or its plain lines before weren't due as the run's plain lines were; \
             after one plain line, or after four warnings whose gap had grown to \
             sixteen"
        );
    }

    // Fewer than eight beats that find the step in begin nothing
    // anew: the crawl behind them, after warnings, is warned of
    // where the run's next warning was due, at its eighth beat
    // here, and said plainly before as what its last eight beats
    // found.
    #[test]
    fn a_quiet_stretch_under_eight_beats_begins_no_warnings_anew() {
        let found = format!("{}{}{}", "O".repeat(8), "I".repeat(7), "O".repeat(8));
        assert_eq!(
            lines(&found),
            [
                (2, (2, 2)),
                (4, (4, 4)),
                (8, (8, 8)),
                (16, (1, 8)),
                (18, (3, 8)),
                (23, (8, 8))
            ],
            "seven beats that found the step in began the run's warnings anew, the \
             crawl behind them warned of before the sixteenth beat to find the \
             step out; or it wasn't said plainly at its first and third beats, as \
             one and three of the last eight"
        );
    }

    // The crawl behind a long plain stretch, no quiet beats
    // between, is warned of by the first beat that weighs it a
    // warning and says a line, then two such beats on, then
    // four: its warnings keep a gap of their own. At the one gap
    // its plain lines had doubled, it was warned of once and not
    // again for as long as the stretch had run. A beat that
    // weighs it so and says no line, on an asking the beat
    // before found, puts nothing off.
    #[test]
    fn the_crawl_behind_a_long_plain_stretch_is_warned_of_at_a_gap_of_its_own() {
        let found = format!("{}OOOoO{}", "OIII".repeat(8), "O".repeat(6));
        assert_eq!(
            lines(&found),
            [
                (5, (2, 5)),
                (13, (2, 8)),
                (29, (2, 8)),
                (36, (5, 8)),
                (37, (5, 8)),
                (39, (7, 8)),
                (43, (8, 8))
            ],
            "a run out at one beat of four didn't say its plain lines at a doubling \
             gap; or the crawl behind it wasn't held out to be warned of at each \
             beat from the first to make it five of the last eight, until a line \
             was said; or wasn't warned of two beats on from that line and four \
             beats on from that"
        );
    }
}
