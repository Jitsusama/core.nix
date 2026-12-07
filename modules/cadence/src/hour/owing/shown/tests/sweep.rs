use super::*;

/// The sweep's counts in a scratch folder, read as the timer's hour reads
/// them, so each line gone unread names its file as the hour's does: a
/// line built from the counts' text alone names none, and no test of it
/// held the ask to the file it tells its keeper of.
struct Sweep {
    folder: tempfile::TempDir,
}

impl Sweep {
    fn new() -> Self {
        Self {
            folder: tempfile::tempdir().expect("a scratch folder"),
        }
    }

    fn path(&self) -> String {
        let counts = self.folder.path().join("open-work-counts.json");
        counts.display().to_string()
    }

    /// Writes the counts, dated `at`.
    fn writes(&self, at: &str) {
        let counts = serde_json::json!({
            "at": at,
            "open_work_no_live_owner": {"count": 4},
            "asks_no_live_owner": {"count": 0, "as_of": "2027-01-14"},
        });
        std::fs::write(self.path(), counts.to_string()).expect("the counts written");
    }

    /// Files what the hour reads `hours` after [`NOW`], which is 15
    /// January 2027 at 08:00 UTC, and asks; the questions sent, each
    /// stamped forty seconds after its hour began, as a question is
    /// stamped when it is sent: stamped at the hour's start, the day's
    /// asks came back an hour sooner than they do on a machine.
    fn hour(&self, ledger: &mut Vec<Entry>, hours: i64) -> Vec<Message> {
        self.hour_of(ledger, hours, "KEEPER")
    }

    /// The same on a machine whose settings name `owner` as the keeper.
    fn hour_of(&self, ledger: &mut Vec<Entry>, hours: i64, owner: &str) -> Vec<Message> {
        let now = NOW + hours * 3600;
        let date = if hours < 16 {
            "2027-01-15"
        } else {
            "2027-01-16"
        };
        let kept = uncarried::Source::File(self.path());
        let read = uncarried::read(&kept, true, now, owner);
        asks(file(ledger, &read, date, now))
            .into_iter()
            .map(|(owner, text)| {
                let question = message(now + 40, "CADENCE", &owner, None, &text);
                crate::hour::put::mark_asked(ledger, &owner, now, &question.id);
                question
            })
            .collect()
    }
}

/// The sweep's one line in `ledger`.
fn line(ledger: &[Entry]) -> &Entry {
    assert_eq!(ledger.len(), 1, "the sweep's stops made a second line");
    &ledger[0]
}

/// Held to a fix shown, the ask of the open-work counts gone unread
/// stayed open, marked back, once its sweep wrote again, until its
/// keeper named a fix or a week passed, though the sweep running is the
/// fix. Closed on the read and then held by the day as other asks are,
/// the same stop again that day asked no one and left no line open.
#[test]
fn the_open_work_counts_ask_names_its_file_closes_on_a_read_and_asks_at_the_next_stop() {
    let (sweep, mut ledger) = (Sweep::new(), Vec::new());
    let asked = sweep.hour(&mut ledger, 0);
    let from = format!(" They are read from \"{}\".", sweep.path());
    assert!(
        asked.len() == 1
            && asked[0].to == ["@KEEPER"]
            && asked[0].text.contains("couldn't be read: no file is there")
            && asked[0].text.contains(&from)
            && asked[0]
                .text
                .contains("It closes by itself once the counts are read again.")
            && !asked[0].text.contains("cadence owe --done"),
        "the keeper wasn't asked of the counts gone unread by their file, or was told to \
         name a fix: {asked:?}"
    );
    assert!(
        ledger.len() == 1
            && ledger[0].open
            && ledger[0].key == "hour:open-work-unread"
            && ledger[0].names.is_empty(),
        "the ask isn't open under its key, or names what would hold the next: {ledger:?}"
    );
    // Still no file an hour on: the ask is open, so nothing more is asked.
    assert!(
        sweep.hour(&mut ledger, 1).is_empty() && ledger.len() == 1,
        "a stop already asked of was asked of again while its ask was open"
    );
    // The sweep writes at 09:59: the ask closes that hour, no fix named.
    sweep.writes("2027-01-15T09:59:00Z");
    assert!(
        sweep.hour(&mut ledger, 2).is_empty(),
        "counts read again asked someone"
    );
    assert!(
        ledger.iter().all(|e| !e.open),
        "the ask stayed open once the counts were read again: {ledger:?}"
    );
    assert_eq!(
        tally(&ledger, NOW + 2 * 3600),
        None,
        "the ask was counted among the lines held to a fix shown"
    );
    // The file goes again at 13:00, the first ask five hours old: the
    // same reason, with no date to tell it from the first, and asked of.
    std::fs::remove_file(sweep.path()).expect("the counts removed");
    let asked = sweep.hour(&mut ledger, 5);
    assert!(
        asked.len() == 1
            && asked[0].text.contains("no file is there")
            && ledger.iter().filter(|e| e.open).count() == 1,
        "a second stop inside the day of the first asked no one, or left no line open: \
         {asked:?} in {ledger:?}"
    );
}

/// A file that flaps by the hour would ask its keeper twelve times a
/// day, so a day's stops are asked of three times. The stop after those
/// was filed nowhere: three closes in a morning left the sweep stopped
/// for the rest of the day with no line open and no word on the card. It
/// is owed, its line open, and asked of the hour the first ask's day is
/// out. And an hour sent by hand with no word of the file made no line,
/// which read as a machine that names none and closed the ask while the
/// sweep was still stopped.
#[test]
fn a_days_stops_are_asked_of_three_times_and_the_next_is_owed_until_an_ask_frees() {
    let (sweep, mut ledger) = (Sweep::new(), Vec::new());
    // No file at 08:00; written at 09:59, 13:59 and 17:59, and read the
    // minute after; three hours on from each write, its counts are stale.
    let day = [
        (0, None),
        (2, Some("2027-01-15T09:59:00Z")),
        (5, None),
        (6, Some("2027-01-15T13:59:00Z")),
        (9, None),
        (10, Some("2027-01-15T17:59:00Z")),
        (13, None),
    ];
    let mut asks = Vec::new();
    for (hours, written) in day {
        if let Some(at) = written {
            sweep.writes(at);
        }
        asks.push((hours, sweep.hour(&mut ledger, hours).len()));
    }
    assert_eq!(
        asks,
        [(0, 1), (2, 0), (5, 1), (6, 0), (9, 1), (10, 0), (13, 0)],
        "each stop after a read wasn't asked of once, or a fourth in the day was"
    );
    // The fourth stop is owed: the one line is open again, says it was
    // asked of no one, and holds the day's three questions and no more,
    // though a question went to its keeper that hour for another line.
    let another = message(NOW + 13 * 3600 + 40, "CADENCE", "KEEPER", None, "another");
    crate::hour::put::mark_asked(&mut ledger, "KEEPER", NOW + 13 * 3600, &another.id);
    let fourth = line(&ledger);
    assert!(
        fourth.open
            && fourth.unasked == Some(NOW + 13 * 3600)
            && fourth.reopened == 3
            && fourth.asked.len() == 3
            && fourth.words.ends_with("so owed and not asked again"),
        "the day's fourth stop left no line open, or was marked asked: {ledger:?}"
    );
    // Still stopped through the day: owed each hour, asked of no one, and
    // due a day on from each, so it goes late to nobody before its ask.
    for hours in [14, 23] {
        let asked = sweep.hour(&mut ledger, hours);
        let owed = line(&ledger);
        assert!(
            asked.is_empty() && owed.open && owed.due == NOW + (hours + 24) * 3600,
            "a stop past the day's asks was asked of at {hours} h, or left to go late: \
             {asked:?} in {ledger:?}"
        );
    }
    // A day after the first ask's hour, the sweep still stopped, it is
    // asked of, and the line says no more that it was asked of no one.
    let next = sweep.hour(&mut ledger, 24);
    let asked = line(&ledger);
    assert!(
        next.len() == 1
            && next[0].text.contains("14 h 01 min old")
            && asked.open
            && asked.unasked.is_none()
            && asked.asked.len() == 4
            && !asked.words.contains("not asked again"),
        "a sweep stopped into the next day wasn't asked of once the first ask's day was \
         out: {next:?} in {ledger:?}"
    );
    // An hour sent by hand, told nothing of the file, closes nothing.
    let (untold, later) = (uncarried::Source::Untold, NOW + 25 * 3600);
    let by_hand = uncarried::read(&untold, true, later, "KEEPER");
    let told = file(&mut ledger, &by_hand, "2027-01-16", later);
    assert!(
        by_hand.len() == 1 && told.is_empty() && ledger.iter().filter(|e| e.open).count() == 1,
        "an hour told nothing of the counts' file closed the ask of a sweep still stopped, \
         or asked of it again: {ledger:?}"
    );
    // The timer's hour on a machine whose settings name no file now makes
    // no such line, and that does close it.
    let unkept = uncarried::read(&uncarried::Source::Unkept, true, later + 3600, "KEEPER");
    file(&mut ledger, &[back("drift")], "2027-01-16", later + 3600);
    assert!(
        unkept.is_empty() && ledger.iter().all(|e| !e.open),
        "an ask of counts no file is named for stayed open: {ledger:?}"
    );
}

/// A day's three asks, at 08:00, 13:00 and 17:00, each closed by a
/// write but the last, which leaves the sweep stopped and its line
/// open: the ledger a fourth stop, or a new keeper, then meets.
fn asked_three_times(sweep: &Sweep) -> Vec<Entry> {
    let mut ledger = Vec::new();
    let day = [
        (0, None),
        (2, Some("2027-01-15T09:59:00Z")),
        (5, None),
        (6, Some("2027-01-15T13:59:00Z")),
        (9, None),
    ];
    for (hours, written) in day {
        if let Some(at) = written {
            sweep.writes(at);
        }
        sweep.hour(&mut ledger, hours);
    }
    let asked = line(&ledger);
    assert!(
        asked.open && asked.asked.len() == 3 && asked.unasked.is_none(),
        "a day's three stops didn't leave one line open, asked three times: {ledger:?}"
    );
    ledger
}

/// The day's asks were counted by the line's key, whoever each went to,
/// so a line moved to a new keeper after three asks of the old one was
/// filed to it unasked: it held an open stop it had heard nothing of,
/// saying it was asked as often as a day allows, for up to 23 hours.
/// Pointing the ask at a session that will act is what a keeper gone
/// silent calls for, and that was the case that went quiet.
#[test]
fn a_stop_moved_to_a_new_keeper_is_asked_of_it_at_once_whatever_the_old_one_heard() {
    let sweep = Sweep::new();
    let mut ledger = asked_three_times(&sweep);
    let moved = sweep.hour_of(&mut ledger, 10, "OTHER");
    let theirs = line(&ledger);
    assert!(
        moved.len() == 1
            && moved[0].to == ["@OTHER"]
            && theirs.open
            && theirs.owner.as_deref() == Some("OTHER")
            && theirs.unasked.is_none()
            && theirs.asked.len() == 4
            && !theirs.words.contains("not asked again"),
        "a stop moved to a new keeper inside the old one's three asks wasn't asked of \
         it, or says it was left unasked: {moved:?} in {ledger:?}"
    );
    // An hour on, still stopped, the new keeper holds it and hears no more.
    assert!(
        sweep.hour_of(&mut ledger, 11, "OTHER").is_empty() && line(&ledger).open,
        "the stop its new keeper was asked of was asked of again an hour on"
    );
}

/// A build from before the mark reads a line without it and keeps the
/// ledger whole, so one hour on that build took the mark away: the line
/// then read as an open ask, was filed no more, and its keeper was asked
/// by neither build while the sweep stayed stopped. Its words still say
/// it was left unasked, since that build rewrites no open line's.
#[test]
fn a_stop_left_unasked_is_still_owed_after_an_hour_on_a_build_that_drops_its_mark() {
    let sweep = Sweep::new();
    let mut ledger = asked_three_times(&sweep);
    sweep.writes("2027-01-15T17:59:00Z");
    sweep.hour(&mut ledger, 10);
    assert!(
        sweep.hour(&mut ledger, 13).is_empty() && line(&ledger).unasked.is_some(),
        "the day's fourth stop wasn't left owed and unasked: {ledger:?}"
    );
    // The mark is kept as a time and read back as it was kept; a line
    // kept before the mark reads as one asked.
    let kept = serde_json::to_value(line(&ledger)).expect("a line kept");
    assert_eq!(kept["unasked"], NOW + 13 * 3600, "the mark isn't kept");
    let mut before = kept.clone();
    before
        .as_object_mut()
        .expect("a line is an object")
        .remove("unasked");
    let read = |one: serde_json::Value| serde_json::from_value::<Entry>(one).expect("a line");
    assert!(
        read(kept).unasked == Some(NOW + 13 * 3600) && read(before.clone()).unasked.is_none(),
        "a kept mark didn't read back, or a line with none read as marked"
    );
    // As the build before leaves it: the mark gone, its words as they were.
    ledger = vec![read(before)];
    let asked = sweep.hour(&mut ledger, 14);
    let owed = line(&ledger);
    assert!(
        asked.is_empty()
            && owed.unasked == Some(NOW + 14 * 3600)
            && owed.due == NOW + (14 + 24) * 3600
            && owed.asked.len() == 3,
        "a line whose mark an older build dropped was owed no more, or asked inside \
         the day's three: {asked:?} in {ledger:?}"
    );
    let next = sweep.hour(&mut ledger, 24);
    assert!(
        next.len() == 1 && line(&ledger).unasked.is_none() && line(&ledger).asked.len() == 4,
        "once the first ask's day was out, a line an older build had kept wasn't asked \
         of: {next:?} in {ledger:?}"
    );
}

/// Past the day's asks the sweep still flaps: a write closes the owed
/// line with no question, and the mark went on saying a closed line was
/// left unasked for as long as the sweep then ran. The next stop that
/// day reopens the one line, owed again, and it is asked of once the
/// first ask's day is out.
#[test]
fn a_stop_left_unasked_closes_on_a_read_unmarked_and_the_next_is_owed_again() {
    let sweep = Sweep::new();
    let mut ledger = asked_three_times(&sweep);
    sweep.writes("2027-01-15T17:59:00Z");
    sweep.hour(&mut ledger, 10);
    sweep.hour(&mut ledger, 13);
    assert!(
        line(&ledger).unasked.is_some(),
        "the fourth stop isn't owed"
    );
    // Written at 21:59 and read a minute on: closed, and marked no more.
    sweep.writes("2027-01-15T21:59:00Z");
    let read = sweep.hour(&mut ledger, 14);
    assert!(
        read.is_empty() && !line(&ledger).open && line(&ledger).unasked.is_none(),
        "an owed stop didn't close on a read, asked someone, or stayed marked unasked: \
         {read:?} in {ledger:?}"
    );
    // Stale again at 01:00, the fifth stop inside the first ask's day.
    let fifth = sweep.hour(&mut ledger, 17);
    let owed = line(&ledger);
    assert!(
        fifth.is_empty()
            && owed.open
            && owed.unasked == Some(NOW + 17 * 3600)
            && owed.reopened == 4
            && owed.asked.len() == 3,
        "a fifth stop in the day wasn't owed on the one line, or was asked of: {fifth:?} \
         in {ledger:?}"
    );
    let next = sweep.hour(&mut ledger, 24);
    assert!(
        next.len() == 1 && line(&ledger).unasked.is_none() && line(&ledger).asked.len() == 4,
        "the stop still standing a day after the first ask wasn't asked of: {next:?}"
    );
}

/// The day's asks were counted from every question stamped after the
/// day began, so two sent while the clock ran ahead counted for as long
/// as the clock, set back, stayed behind them, and a stop was left
/// unasked on one ask of this day.
#[test]
fn a_question_stamped_ahead_of_the_hour_is_no_ask_of_its_day() {
    let (sweep, mut ledger) = (Sweep::new(), Vec::new());
    assert_eq!(sweep.hour(&mut ledger, 0).len(), 1, "the first stop");
    for days in [3, 4] {
        let ahead = message(NOW + days * 86_400, "CADENCE", "KEEPER", None, "ahead");
        ledger[0].asked.push(ahead.id);
    }
    sweep.writes("2027-01-15T09:59:00Z");
    sweep.hour(&mut ledger, 2);
    let second = sweep.hour(&mut ledger, 5);
    assert!(
        second.len() == 1 && line(&ledger).open && line(&ledger).unasked.is_none(),
        "a stop with one ask in its day was left unasked for two stamped ahead of it: \
         {second:?} in {ledger:?}"
    );
}

/// The line of an hour sent by hand and told nothing of the file is
/// unjudged, so it asks no one: with an ask open, as above, nothing
/// could show it asking again. Here the ask closed on a read first.
#[test]
fn an_hour_told_nothing_of_the_file_asks_no_one_where_no_ask_is_open() {
    let (sweep, mut ledger) = (Sweep::new(), Vec::new());
    assert_eq!(
        sweep.hour(&mut ledger, 0).len(),
        1,
        "the stop wasn't asked of"
    );
    sweep.writes("2027-01-15T09:59:00Z");
    assert!(
        sweep.hour(&mut ledger, 2).is_empty() && !line(&ledger).open,
        "the ask stayed open on a read: {ledger:?}"
    );
    let later = NOW + 3 * 3600;
    let by_hand = uncarried::read(&uncarried::Source::Untold, true, later, "KEEPER");
    let told = file(&mut ledger, &by_hand, "2027-01-15", later);
    assert!(
        by_hand.len() == 1 && told.is_empty() && !line(&ledger).open,
        "an hour told nothing of the counts' file asked of them, or opened their line: \
         {told:?} in {ledger:?}"
    );
}
