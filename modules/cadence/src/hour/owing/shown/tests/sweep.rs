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
    /// January 2027 at 08:00 UTC, and asks; the questions sent.
    fn hour(&self, ledger: &mut Vec<Entry>, hours: i64) -> Vec<Message> {
        let now = NOW + hours * 3600;
        let date = if hours < 16 {
            "2027-01-15"
        } else {
            "2027-01-16"
        };
        let kept = uncarried::Source::File(self.path());
        let read = uncarried::read(&kept, true, now, "KEEPER");
        file_and_ask(ledger, &read, date, now)
    }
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
/// day, so a day's stops are asked of three times. And an hour sent by
/// hand with no word of the file made no line, which read as a machine
/// that names none and closed the ask while the sweep was still stopped.
#[test]
fn a_days_stops_are_asked_of_three_times_and_an_hour_told_nothing_closes_no_ask() {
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
    // The one line reopened at the second and third stops alone.
    assert!(
        ledger.len() == 1 && ledger[0].reopened == 2 && !ledger[0].open,
        "the day's fourth stop was filed, or a read left the ask open: {ledger:?}"
    );
    // A day after the first ask, the sweep still stopped, it is asked of.
    let next = sweep.hour(&mut ledger, 24);
    assert!(
        next.len() == 1 && next[0].text.contains("14 h 01 min old"),
        "a sweep stopped into the next day wasn't asked of once the first ask's day was \
         out: {next:?}"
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
