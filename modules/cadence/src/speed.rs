//! The launcher's speed over the day, from the lines the shell writes to
//! its journal as Joel uses it: how long an opening took to show and to
//! answer, and how long a key or a daemon's change took to reach the
//! screen, against the 50 ms bar docs/design.md sets.

use std::collections::BTreeMap;

use crate::card::one_line;
use crate::day::median;

/// The tag the launcher's own lines open with in the shell's journal.
const TAG: &str = "launcher: ";

/// The most keys or changes one summary line may say it holds and be
/// read: no stretch of his typing holds a hundred thousand, so a line
/// saying four thousand million, as text from outside could, is no
/// summary of his keys and weighs nothing in the day's.
const MOST_IN_A_BATCH: f64 = 100_000.0;

/// How much of a line that didn't read is said, in characters.
const SAID: usize = 160;

/// How long an opening may take to answer his keys, in ms, as
/// docs/design.md's Latency Budgets set it: the day's bar for it.
pub const USABLE_WITHIN: f64 = 30.0;

/// The day's launcher figures, and how many each stands on.
#[derive(Debug, Default, PartialEq)]
pub struct Read {
    /// Each figure, keyed as `MEASURES` names it.
    pub figures: BTreeMap<String, f64>,
    /// How many openings, keys, changes or drawers each figure is the
    /// middle or the share of, by the figure's key: 78 drawers on 17
    /// December read 37 ms where the week's 172 to 638 a day read 20 to
    /// 32, so a day's figure is weighed by what it stands on (`judge`).
    pub counted: BTreeMap<String, u32>,
}

impl Read {
    /// Keeps `value` at `key` with the `count` it stands on; a figure
    /// with no lines behind it is left out, and its count with it.
    fn put(&mut self, key: &str, value: Option<f64>, count: u32) {
        if let Some(value) = value {
            self.figures.insert(key.to_owned(), value);
            self.counted.insert(key.to_owned(), count);
        }
    }
}

/// How many `times` were read, stopping at the most a count holds.
fn many(times: &[f64]) -> u32 {
    u32::try_from(times.len()).unwrap_or(u32::MAX)
}

/// The day's launcher figures, from `journalctl --user -u quickshell -o
/// cat`, each keyed as `MEASURES` names it. A figure with no lines behind
/// it is left out. Only the launcher's own lines are read (see `own`),
/// with the colours `-o cat` gives them taken off (see `plain`).
///
/// An opening shut, asked again or given up on before the launcher told
/// it usable writes `opening not usable`, which isn't read here: what
/// its wait holds differs with how its watch ended (a pick's closing is
/// his, not the opening's), and the hour's figure in call-under-load
/// reads that from the line. The day's is the median of those told.
///
/// Nor is an opening over a viewer read, on screen or usable: the
/// command line of a picture or video viewer isn't his chord for the
/// launcher, which is what both bars are for. Its frame's line says
/// `, over VIEWER` after the rows it made and before any `;`
/// (Launcher.qml, #9925), and comes before that opening's other lines,
/// so the lines after it are the viewer's through the one that tells
/// it usable or not. `-o cat` gives no times, so nothing here can tell
/// a line written minutes on from one written at once: the word is held
/// until that line, or until the next frame's line, which says its own
/// opening's and so ends it where the viewer's opening told nothing, as
/// where the shell started again. A launcher that writes no frame's
/// line would leave it held for one opening more.
/// modules/call-under-load/src/launcher.rs reads the hour's with its
/// lines' times, and lets the word lapse a minute on.
#[must_use]
pub fn launcher(journal: &str) -> Read {
    let mut presented = Vec::new();
    let mut usable = Vec::new();
    let mut over_a_viewer = false;
    let mut keys = Batches::default();
    let mut screens: BTreeMap<String, Batches> = BTreeMap::new();
    let mut changes = Batches::default();
    let mut changed_on: BTreeMap<String, Batches> = BTreeMap::new();
    let mut drawers = Batches::default();
    let mut drawn_on: BTreeMap<String, Batches> = BTreeMap::new();
    for line in journal.lines() {
        let line = plain(line);
        let Some(said) = own(&line) else {
            continue;
        };
        if let Some(rest) = said.strip_prefix("opening presented ") {
            if !over_a_viewer {
                presented.extend(first_number(rest));
            }
        } else if let Some(rest) = said.strip_prefix("opening took ") {
            over_a_viewer = rest
                .split_once(" rows made (")
                .and_then(|(_, made)| made.split_once(')'))
                .is_some_and(|(_, past)| past.split(';').next().unwrap_or("").contains(", over "));
        } else if let Some(rest) = said.strip_prefix("opening usable ") {
            if !std::mem::take(&mut over_a_viewer) {
                usable.extend(first_number(rest));
            }
        } else if said.starts_with("opening not usable ") {
            over_a_viewer = false;
        } else if said.contains(" keys presented a median ") {
            keys.add(said);
            if let Some(screen) = screens_of(said) {
                screens.entry(screen).or_default().add(said);
            }
        } else if said.contains(" presented a median ") {
            if said.contains(" change in ") || said.contains(" changes in ") {
                // "N changes in agents presented ...", or "1 change in ...".
                // One naming its screen as a key's line does, after the
                // rest, is its screen's too; none did on 13 December.
                changes.add(said);
                if let Some(screen) = screens_of(said) {
                    changed_on.entry(screen).or_default().add(said);
                }
            } else if said.contains(" drawer in ") || said.contains(" drawers in ") {
                // "N drawers in programs presented ...": a row's details
                // following the key that landed on it, its screen's too
                // by the tail every such line ends with.
                drawers.add(said);
                if let Some(screen) = screens_of(said) {
                    drawn_on.entry(screen).or_default().add(said);
                }
            }
        }
    }
    let mut read = Read::default();
    read.put(
        "launcher.opening.presented",
        median(&presented),
        many(&presented),
    );
    read.put("launcher.opening.usable", median(&usable), many(&usable));
    read.put("launcher.keys.presented", keys.middle(), keys.all);
    // A day across screens has no one share to judge, so only a day whose
    // keys name no screen, as before the shell named them, keeps one.
    if screens.is_empty() {
        read.put("launcher.keys.late", keys.late(), keys.all);
    }
    // A screen's median beside the day's: a frame at 60 Hz is twice one
    // at 120 Hz, so the day's moves with the screen he was at, and only a
    // screen's own days say whether the launcher slowed (`judge`).
    for (screen, keys) in &screens {
        let late = format!("launcher.keys.late.on.{screen}");
        read.put(&late, keys.late(), keys.all);
        let presented = format!("launcher.keys.presented.on.{screen}");
        read.put(&presented, keys.middle(), keys.all);
    }
    for (what, whole, on) in [
        ("changes", &changes, &changed_on),
        ("drawers", &drawers, &drawn_on),
    ] {
        let key = format!("launcher.{what}.presented");
        read.put(&key, whole.middle(), whole.all);
        for (screen, its) in on {
            read.put(&format!("{key}.on.{screen}"), its.middle(), its.all);
        }
    }
    read
}

/// What to say of a `journal` whose lines came back and of which none
/// read as the launcher's own: how many there were, and the first, so
/// the words that moved can be seen. The journal is asked for lines
/// holding the launcher's tag, so a day he used it gives some; on 6
/// December each wore a colour before its level, none read, and the
/// day's launcher figures went dark as a day he never opened it.
/// Another part of the shell that logs the tag within a line gives
/// some too, on a day he never opened it, so what is said holds to
/// what was seen: none opens with the tag, and none gave a figure.
#[must_use]
pub fn none_read(journal: &str) -> Option<String> {
    let mut given = journal.lines().filter(|line| !line.trim().is_empty());
    let first = plain(given.next()?);
    if journal.lines().any(|line| own(&plain(line)).is_some()) {
        return None;
    }
    let first: String = first.trim().chars().take(SAID).collect();
    Some(one_line(&format!(
        "none of the {} lines of the shell's journal that hold the launcher's tag opens \
         with it, so none gave the day a launcher figure; the first: {first}",
        1 + given.count()
    )))
}

/// `line` without the colours the shell's log writes around a line's
/// level, which `-o cat` gives as they were written: each escape
/// sequence, from its ESC and `[` through the letter that ends it. On 6
/// December every line of the launcher's opened with one, so none read
/// as its own by its first words.
fn plain(line: &str) -> String {
    let mut read = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            read.push(c);
        } else if chars.next_if_eq(&'[').is_some() {
            // Its numbers, through the mark that ends it.
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        }
    }
    read
}

/// The launcher's own words in a line of the shell's journal: what
/// follows its tag where the tag opens the line, after the level Qt
/// writes before a QML line. Another part of the shell that logs text
/// from outside, a folder's name or a program's last line, can so hold
/// the launcher's tag and a figure's words without their being read as
/// the launcher's, within a line.
fn own(line: &str) -> Option<&str> {
    let line = line.trim_start();
    // Never empty: the line opens with no space, so its first ` qml: `
    // has something before it.
    let levelled = line
        .split_once(" qml: ")
        .filter(|(level, _)| level.bytes().all(|b| b.is_ascii_uppercase()));
    levelled.map_or(line, |(_, said)| said).strip_prefix(TAG)
}

/// The shell's summary lines of keys or changes: each batch's median
/// beside how many it holds, so the day's median weighs every key alike
/// and a day of lines costs a line each, and how many were within the
/// bar. The two counts stop at the most they can hold: a line holds at
/// most [`MOST_IN_A_BATCH`], so only a journal of forty thousand such
/// lines reaches it, and that one is told a share and never a wrap.
#[derive(Default)]
struct Batches {
    medians: Vec<(f64, u32)>,
    all: u32,
    within: u32,
}

impl Batches {
    /// From "N ... presented a median M ms from the ..., the slowest S ms,
    /// W within 50 ms", with or without a figure between the two. A line
    /// whose count is past [`MOST_IN_A_BATCH`] is no summary of his keys
    /// and adds nothing.
    fn add(&mut self, said: &str) {
        let Some(count) = first_number(said).filter(|count| *count <= MOST_IN_A_BATCH) else {
            return;
        };
        let Some(middle) = said
            .split_once(" a median ")
            .and_then(|(_, rest)| first_number(rest))
        else {
            return;
        };
        // The count just before " within ", so a figure the shell adds
        // after the slowest, such as its p99, is no count.
        let within = said
            .split_once(" within ")
            .and_then(|(before, _)| before.rsplit(' ').next())
            .and_then(|count| count.parse::<f64>().ok());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count the shell wrote as a whole number"
        )]
        let count = count as u32;
        self.medians.push((middle, count));
        self.all = self.all.saturating_add(count);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count the shell wrote as a whole number"
        )]
        let within = within.map_or(0, |w| w as u32);
        self.within = self.within.saturating_add(within.min(count));
    }

    /// The median over every key or change, each holding its batch's
    /// median: what [`median`] gives of them laid out one by one, found
    /// by walking the batches in order to the middle one, or the two an
    /// even count has.
    fn middle(&self) -> Option<f64> {
        let mut sorted = self.medians.clone();
        sorted.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let all: u64 = sorted.iter().map(|(_, count)| u64::from(*count)).sum();
        // The value held by the key at `place`, counted from nought.
        let held_at = |place: u64| {
            let mut passed = 0;
            sorted.iter().find_map(|(value, count)| {
                passed += u64::from(*count);
                (place < passed).then_some(*value)
            })
        };
        let low = held_at(all.checked_sub(1)? / 2)?;
        let high = held_at(all / 2)?;
        Some(f64::midpoint(low, high))
    }

    /// The share of them past the bar, in percent.
    fn late(&self) -> Option<f64> {
        (self.all > 0).then(|| 100.0 * f64::from(self.all - self.within) / f64::from(self.all))
    }
}

/// The screens a summary of keys names in its "; on DP-4 at 60 Hz" tail,
/// or "; on eDP-1 at 120 Hz and DP-4 at 60 Hz" for a batch across two,
/// as `DP-4@60Hz+eDP-1@120Hz`, in order, so a key holds no space and a
/// batch names one series however its screens were said. A screen whose
/// keys niri timed none of is named without its rate, as `DP-4`. A frame
/// at 60 Hz is twice a frame at 120 Hz, so a day's share past the bar is
/// told by the screen it was at as much as by the launcher. A tail that
/// reads otherwise names none.
fn screens_of(said: &str) -> Option<String> {
    let (_, on) = said.rsplit_once("; on ")?;
    let mut screens = on
        .trim()
        .split(" and ")
        .map(screen_of)
        .collect::<Option<Vec<_>>>()?;
    screens.sort();
    screens.dedup();
    Some(screens.join("+"))
}

/// One screen as the shell says it, "DP-4 at 60 Hz" or "DP-4", as
/// `DP-4@60Hz` or `DP-4`, when its output is a name niri gives and its
/// rate a whole number.
fn screen_of(said: &str) -> Option<String> {
    let (output, hertz) = match said.split_once(" at ") {
        Some((output, rate)) => (output, Some(rate.strip_suffix(" Hz")?)),
        None => (said, None),
    };
    let named = !output.is_empty()
        && output
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let rated = hertz.is_none_or(|hz| !hz.is_empty() && hz.chars().all(|c| c.is_ascii_digit()));
    (named && rated)
        .then(|| hertz.map_or_else(|| output.to_owned(), |hz| format!("{output}@{hz}Hz")))
}

fn first_number(text: &str) -> Option<f64> {
    text.split(|c: char| !c.is_ascii_digit() && c != '.')
        .find(|part| !part.is_empty())?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_launchers_lines_become_the_days_figures() {
        let journal = "\
  INFO qml: launcher: opening presented 65 ms from the chord
  INFO qml: launcher: opening usable 312 ms from the chord, its longest stall 105 ms
  INFO qml: launcher: opening presented 233 ms from the chord
  INFO qml: launcher: opening presented 40 ms from the chord
  INFO qml: launcher: 3 keys presented a median 60 ms from the key, the slowest 71 ms, \
0 within 50 ms: a median 2 ms before the shell heard it, 10 in the shell
  INFO qml: launcher: 1 keys presented a median 20 ms from the key, the slowest 20 ms, \
the p99 20 ms, 1 within 50 ms
  INFO qml: launcher: 3 keys landed a median 79 ms from the key, the slowest 89 ms, 0 within 50 ms
  INFO qml: launcher: 1 change in on presented a median 76 ms from the line, the slowest \
76 ms, 0 within 50 ms
  INFO qml: launcher: 2 changes in wifi presented a median 30 ms from the line, the slowest \
31 ms, the p99 31 ms, 2 within 50 ms, from machine 2: a median 1 ms before the shell heard it
  INFO qml: launcher: 4 drawers in programs presented a median 24 ms from the key, the \
slowest 40 ms, the p99 40 ms, 4 within 50 ms: a median 1 ms before it followed, 3 until its \
frame began and 20 from its frame's start; on DP-4 at 60 Hz
  INFO qml: launcher: drawer for \"↓\" presented 24 ms from the key: a median 1 ms before it \
followed, in the key's frame; on DP-4 at 60 Hz
  INFO qml: launcher: \"↓\" took 4 ms to its frame, 2 ms searching
";
        let read = launcher(journal);
        let want = [
            ("launcher.opening.presented", 65.0, 3),
            ("launcher.opening.usable", 312.0, 1),
            ("launcher.keys.presented", 60.0, 4),
            ("launcher.keys.late", 75.0, 4),
            ("launcher.changes.presented", 30.0, 3),
            ("launcher.drawers.presented", 24.0, 4),
            ("launcher.drawers.presented.on.DP-4@60Hz", 24.0, 4),
        ];
        assert_eq!(
            read.figures,
            want.map(|(key, figure, _)| (key.to_owned(), figure)).into(),
            "an opening, a key or a change was misread, or a line that isn't one was read"
        );
        assert_eq!(
            read.counted,
            want.map(|(key, _, count)| (key.to_owned(), count)).into(),
            "a figure wasn't kept with how many it stands on, or a count was kept alone"
        );
    }

    #[test]
    fn a_screens_drawers_are_timed_by_their_own_median_and_count() {
        // On 17 December the day's drawers read 37 ms over 78, 68 of them
        // on the panel and 10 on the monitor, against days of 172 to 638.
        let journal = "\
  INFO qml: launcher: 68 drawers in home presented a median 37 ms from the key, the \
slowest 60 ms, the p99 60 ms, 60 within 50 ms; on eDP-1 at 120 Hz
  INFO qml: launcher: 9 drawers in home presented a median 46 ms from the key, the \
slowest 70 ms, the p99 70 ms, 6 within 50 ms; on DP-4 at 60 Hz
  INFO qml: launcher: 1 drawer in on presented a median 20 ms from the key, the slowest \
20 ms, the p99 20 ms, 1 within 50 ms; on DP-4 at 60 Hz
";
        let read = launcher(journal);
        let timed = |key: &str| {
            let key = format!("launcher.drawers.presented{key}");
            (
                read.figures.get(&key).copied(),
                read.counted.get(&key).copied(),
            )
        };
        assert_eq!(
            [timed(""), timed(".on.eDP-1@120Hz"), timed(".on.DP-4@60Hz")],
            [
                (Some(37.0), Some(78)),
                (Some(37.0), Some(68)),
                (Some(46.0), Some(10))
            ],
            "a screen's drawers weren't timed and counted on their own, or the day's \
             across its screens was lost: {read:?}"
        );
    }

    // On 11 December six openings past the bar were the command line
    // over swayimg, 107 ms among them; from #9925 its frame's line says
    // which an opening is.
    #[test]
    fn an_opening_over_a_viewer_is_no_part_of_the_days_usable_median() {
        let journal = "\
  INFO qml: launcher: opening took 52 ms to its frame, 9 ms working (searching 4), then 2 \
settling, 30 waiting for a frame and 11 drawing it, 32 rows made (Applications 12, Windows \
9), into programs, over swayimg; 60 ms from the chord, heard 3 ms after it
  INFO qml: launcher: opening presented 60 ms from the chord
  INFO qml: launcher: opening usable 107 ms from the chord, its longest stall 40 ms
  INFO qml: launcher: opening took 9 ms to its frame, 1 ms working (x), then 0 settling, 3 \
waiting for a frame and 2 drawing it, 3 rows made (a, over b 3); 20 ms from the chord, heard \
1 ms after it; its working ran x, over y
  INFO qml: launcher: opening presented 20 ms from the chord
  INFO qml: launcher: opening usable 21 ms from the chord
  INFO qml: launcher: opening took 40 ms to its frame, 0 rows made (), over mpv
  INFO qml: launcher: opening presented 66 ms from the chord
  INFO qml: launcher: opening not usable 900 ms from the chord, its longest stall 0 ms
  INFO qml: launcher: opening presented 24 ms from the chord
  INFO qml: launcher: opening usable 25 ms from the chord
";
        let figures = launcher(journal).figures;
        assert_eq!(
            figures.get("launcher.opening.usable"),
            Some(&23.0),
            "a viewer's command line was read as his chord's opening, or a frame's word of \
             a viewer was held past the line it tells of, or a source's or a span's name \
             was read as that word"
        );
        // On 12 December the hour's 66 ms on screen was a viewer's line.
        assert_eq!(
            figures.get("launcher.opening.presented"),
            Some(&22.0),
            "a viewer's line on screen was read as his chord's opening"
        );
    }

    #[test]
    fn a_chords_frame_ends_a_viewers_word_whose_opening_told_nothing() {
        // The shell started again under a viewer's line, so its opening
        // said neither usable nor not; the next frame's line is his
        // chord's, and so are the lines after it.
        let journal = "\
  INFO qml: launcher: opening took 40 ms to its frame, 0 rows made (), over mpv
  INFO qml: launcher: opening took 9 ms to its frame, 3 rows made (a 3); 20 ms from the chord
  INFO qml: launcher: opening presented 18 ms from the chord
  INFO qml: launcher: opening usable 21 ms from the chord
";
        let figures = launcher(journal).figures;
        assert_eq!(
            (
                figures.get("launcher.opening.presented"),
                figures.get("launcher.opening.usable")
            ),
            (Some(&18.0), Some(&21.0)),
            "a viewer's word was held past his chord's own frame's line"
        );
    }

    #[test]
    fn only_the_launcher_s_own_lines_are_read_whatever_colours_they_wear() {
        // The first two as `-o cat` gave them on 6 December; the third as
        // the sessions list logs a folder's name it was handed.
        let journal = "\
\u{1b}[32m  INFO\u{1b}[97m qml\u{1b}[0m: launcher: opening usable 67 ms from the chord, its \
longest stall 47 ms, 20 ms in
\u{1b}[32m  INFO\u{1b}[97m qml\u{1b}[0m: launcher: opening presented 41 ms from the chord
  INFO qml: sessions: x not reopened, since its folder, /a/launcher: opening usable 900 ms \
/b, is gone
  INFO qml: sessions: x, its folder, /a qml: launcher: opening usable 900 ms /b, is gone
sessions: x, its folder, /a qml: launcher: opening usable 900 ms /b, is gone
\u{1b}[0K  INFO qml: launcher: opening\u{1b} presented 43 ms from the chord
  INFO qml: launcher: opening not usable 2133 ms from the chord, its longest stall 9 ms
launcher: opening usable 21 ms from the chord
";
        let figures = launcher(journal).figures;
        let figure = |key: &str| figures.get(key).copied();
        assert_eq!(
            (
                figure("launcher.opening.usable"),
                figure("launcher.opening.presented")
            ),
            (Some(44.0), Some(42.0)),
            "a coloured line went unread, another's words were read as the launcher's, \
             with a level of its own before them or none, or a wait the launcher never \
             told usable was read as a usable time: {figures:?}"
        );
        assert_eq!(
            plain("a\u{1b}[1;32mb\u{1b}[Kc\u{1b}d\u{1b}[?25h@e\u{1b}["),
            "abcd@e",
            "a colour's numbers or the mark ending it were kept, a lone escape was, or \
             what follows one was taken with it"
        );
    }

    #[test]
    fn a_journal_of_which_no_line_reads_is_said_with_its_first_line() {
        // The first wears a colour and holds a tab, as a line said must
        // not: said bare, either would write to the journal as it stands.
        let moved = "\n\u{1b}[32m[info]\u{1b}[0m qml.js: launcher: opening\tusable 80 ms\n[info] \
                     qml.js: launcher: opening presented 9 ms\n";
        assert_eq!(
            none_read(moved).as_deref(),
            Some(
                "none of the 2 lines of the shell's journal that hold the launcher's tag \
                 opens with it, so none gave the day a launcher figure; the first: [info] \
                 qml.js: launcher: opening usable 80 ms"
            ),
            "a journal whose lines all moved read as a day he never opened it"
        );
        // As the sessions list logs a folder's name on a day he never
        // opened the launcher: what is said of it is no more than that.
        let another = "  INFO qml: sessions: x not reopened, since its folder, /a/launcher: \
                       opening usable 900 ms /b, is gone\n";
        assert!(
            none_read(another).is_some_and(|said| said.starts_with(
                "none of the 1 lines of the shell's journal that hold the launcher's tag \
                 opens with it, so none gave the day a launcher figure; the first: INFO \
                 qml: sessions: x"
            )),
            "a line of another part of the shell that holds the tag was said as the \
             launcher's words having moved, or went unsaid"
        );
        let long = format!("{}\n", "x".repeat(4 * SAID));
        assert!(
            none_read(&long)
                .is_some_and(|said| said.ends_with(&"x".repeat(SAID))
                    && !said.ends_with(&"x".repeat(SAID + 1))),
            "a line that didn't read was said whole, however long"
        );
        let read = format!("{moved}  INFO qml: launcher: \"↓\" took 4 ms to its frame\n");
        assert_eq!(
            (none_read(&read), none_read(""), none_read("\n \n")),
            (None, None, None),
            "a journal with a line of the launcher's own, or with no line, was said unread"
        );
    }

    #[test]
    fn a_line_saying_more_keys_than_any_batch_holds_adds_nothing() {
        // One past the most and the most itself: the most is held from
        // both sides, and a count weighed in error fails here on what
        // it reads, where four thousand million would ask for memory.
        let journal = "\
  INFO qml: launcher: 100001 keys presented a median 900 ms from the key, the slowest \
900 ms, 0 within 50 ms
  INFO qml: launcher: 100000 keys presented a median 20 ms from the key, the slowest 20 ms, \
100000 within 50 ms
";
        let figures = launcher(journal).figures;
        assert_eq!(
            (
                figures.get("launcher.keys.presented"),
                figures.get("launcher.keys.late")
            ),
            (Some(&20.0), Some(&0.0)),
            "a count past any batch's was weighed, or one at the most wasn't: {figures:?}"
        );
    }

    #[test]
    fn a_batch_is_weighed_by_its_count_and_kept_as_one() {
        // Six keys laid out are 10, 10, 30, 30, 30 and 90: the middle
        // two are 30 and 30. With the last line they are ten, whose
        // middle two are 30 and 90.
        let six = "\
  INFO qml: launcher: 3 keys presented a median 30 ms from the key, the slowest 31 ms, \
3 within 50 ms
  INFO qml: launcher: 1 keys presented a median 90 ms from the key, the slowest 90 ms, \
0 within 50 ms
  INFO qml: launcher: 2 keys presented a median 10 ms from the key, the slowest 11 ms, \
2 within 50 ms
";
        let ten = format!(
            "{six}  INFO qml: launcher: 4 keys presented a median 90 ms from the key, the \
             slowest 90 ms, 0 within 50 ms\n"
        );
        let middle = |journal: &str| {
            let figures = launcher(journal).figures;
            figures.get("launcher.keys.presented").copied()
        };
        assert_eq!(
            (middle(six), middle(&ten)),
            (Some(30.0), Some(60.0)),
            "a day's median wasn't that of its keys laid out one by one, each holding \
             its batch's"
        );
        let mut keys = Batches::default();
        for _ in 0..3 {
            keys.add("100000 keys presented a median 20 ms from the key, 0 within 50 ms");
        }
        assert_eq!(
            (keys.medians.len(), keys.all, keys.late(), keys.middle()),
            (3, 300_000, Some(100.0), Some(20.0)),
            "a line was kept once for each key it holds, or its keys weren't all counted"
        );
        assert_eq!(
            Batches::default().middle(),
            None,
            "a day with no keys was given a median"
        );
    }

    #[test]
    fn a_screens_keys_are_late_by_their_own_share() {
        // On 17 November Y2YBTS asked that a day at the monitor be judged
        // against days at the monitor, its 60 Hz frames half the panel's.
        let journal = "\
  INFO qml: launcher: 4 keys presented a median 49 ms from the key, the slowest 76 ms, \
the p99 76 ms, 1 within 50 ms: a median 1 ms before the shell heard it; on DP-4 at 60 Hz
  INFO qml: launcher: 4 keys presented a median 20 ms from the key, the slowest 30 ms, \
the p99 30 ms, 4 within 50 ms; on eDP-1 at 120 Hz
  INFO qml: launcher: 2 keys presented a median 20 ms from the key, the slowest 30 ms, \
2 within 50 ms
  INFO qml: launcher: 2 keys presented a median 60 ms from the key, the slowest 70 ms, \
0 within 50 ms; on eDP-1 at 120 Hz and DP-4 at 60 Hz
  INFO qml: launcher: 1 keys presented a median 60 ms from the key, the slowest 60 ms, \
0 within 50 ms; on DP-4
  INFO qml: launcher: 1 keys presented a median 60 ms from the key, the slowest 60 ms, \
0 within 50 ms; on DP 4 at sixty Hz
";
        let figures = launcher(journal).figures;
        let late = |key: &str| figures.get(key).copied();
        assert_eq!(
            (
                late("launcher.keys.late.on.DP-4@60Hz"),
                late("launcher.keys.late.on.eDP-1@120Hz"),
                late("launcher.keys.late.on.DP-4@60Hz+eDP-1@120Hz"),
                late("launcher.keys.late.on.DP-4"),
            ),
            (Some(75.0), Some(0.0), Some(100.0), Some(100.0)),
            "a screen's keys, or a pair's, weren't counted on their own: {figures:?}"
        );
        // A day across screens has no one figure to judge: pooled, a
        // monitor day still read as the launcher slowing.
        assert_eq!(
            late("launcher.keys.late"),
            None,
            "a day naming screens kept a share pooled across them: {figures:?}"
        );
        assert_eq!(
            figures
                .keys()
                .filter(|key| key.starts_with("launcher.keys.late.on."))
                .count(),
            4,
            "a line naming no screen, or a tail misread, was given one: {figures:?}"
        );
    }

    #[test]
    fn a_screens_keys_and_changes_are_timed_by_their_own_median() {
        // On 13 December the day's median key, 25 to 35 ms, was found a
        // regression for the second time in a week: he had been at the
        // monitor, whose frame at 60 Hz is twice the panel's (0AC8C136).
        let journal = "\
  INFO qml: launcher: 4 keys presented a median 40 ms from the key, the slowest 46 ms, \
4 within 50 ms; on DP-4 at 60 Hz
  INFO qml: launcher: 2 keys presented a median 20 ms from the key, the slowest 30 ms, \
2 within 50 ms; on eDP-1 at 120 Hz
  INFO qml: launcher: 1 keys presented a median 30 ms from the key, the slowest 30 ms, \
1 within 50 ms
  INFO qml: launcher: 3 changes in agents presented a median 36 ms from the line, the \
slowest 41 ms, 3 within 50 ms; on DP-4 at 60 Hz
  INFO qml: launcher: 1 change in agents presented a median 18 ms from the line, the \
slowest 18 ms, 1 within 50 ms
";
        let figures = launcher(journal).figures;
        let timed = |key: &str| figures.get(key).copied();
        assert_eq!(
            (
                timed("launcher.keys.presented.on.DP-4@60Hz"),
                timed("launcher.keys.presented.on.eDP-1@120Hz"),
                timed("launcher.changes.presented.on.DP-4@60Hz"),
            ),
            (Some(40.0), Some(20.0), Some(36.0)),
            "a screen's keys or changes weren't timed on their own: {figures:?}"
        );
        // The day's own stay, across every screen, for the bar and for
        // the pages that read them.
        assert_eq!(
            (
                timed("launcher.keys.presented"),
                timed("launcher.changes.presented"),
            ),
            (Some(40.0), Some(36.0)),
            "the day's median across its screens was lost or moved: {figures:?}"
        );
        assert_eq!(
            figures
                .keys()
                .filter(|key| key.contains(".presented.on."))
                .count(),
            3,
            "a line naming no screen was timed on one: {figures:?}"
        );
    }

    #[test]
    fn a_day_without_the_launcher_has_no_launcher_figures() {
        assert_eq!(
            launcher("  INFO qml: notices: shown\n"),
            Read::default(),
            "a day with no launcher lines gave it figures, or counts of none"
        );
    }
}
