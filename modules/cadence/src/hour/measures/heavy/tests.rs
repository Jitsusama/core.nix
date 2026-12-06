use serde_json::json;

use super::*;

/// 08:26:40 UTC, the moment the tests' hour stops counting; it reads the
/// record [`SETTLE`] seconds on, and the hour before it stopped an hour
/// back.
const NOW: i64 = 1_796_459_200;

fn at(seconds: i64) -> String {
    Timestamp::from_second(seconds)
        .expect("a time the tests name")
        .to_string()
}

/// A line of the queue's record: a run of `kind` by `session` that was
/// given its turn `ran` seconds before it ended, `ago` seconds back.
fn outcome(kind: &str, session: &str, what: &str, ran: i64, ago: i64) -> Value {
    json!({
        "kind": kind, "session": session, "what": what,
        "asked": at(NOW - ago - ran - 5),
        "started": at(NOW - ago - ran),
        "ended": at(NOW - ago),
    })
}

/// `line` with what a newer harness says of where its run went.
fn handed(mut line: Value, sent: Option<&str>, believed: bool) -> Value {
    line["sent"] = json!(sent);
    line["believedSent"] = json!(believed);
    line
}

fn record(outcomes: &[Value]) -> String {
    outcomes
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The work realm listing each of `cells`, an id and its address.
fn listed(cells: &[(&str, &str)]) -> Vec<(String, String)> {
    let sessions: Vec<Value> = cells
        .iter()
        .map(|(id, address)| json!({"id": id, "address": address, "machine": "here"}))
        .collect();
    vec![(
        "work".to_owned(),
        json!({"Ok": {"Sessions": sessions}}).to_string(),
    )]
}

/// The hour that stops counting at [`NOW`], the one before it having
/// stopped an hour back.
const HOURLY: Window = Window {
    through: Some(NOW - HOUR),
    read: NOW + SETTLE,
};

fn counted(outcomes: &[Value], sessions: &[(String, String)], window: Window) -> Counted {
    heavy(
        Some(&record(outcomes)),
        sessions,
        window,
        &TimeZone::UTC,
        "ORCH",
    )
}

fn read(outcomes: &[Value], cells: &[(&str, &str)]) -> Measure {
    counted(outcomes, &listed(cells), HOURLY).measure
}

#[test]
fn a_run_of_a_minute_that_ended_in_the_count_is_laid_to_its_cell() {
    let waited = json!({
        "kind": "build", "session": "id-a", "what": "gave up waiting",
        "asked": at(NOW - 900), "ended": at(NOW - 600),
    });
    let read = read(
        &[
            outcome("build", "id-a", "nix build .#thing", 60, 10),
            // A two-hour gate counts once, in the hour it ends.
            outcome("vm-check", "id-b", "bash gate.sh check HEAD", 7203, 3599),
            // Every kind is a load but a World git run.
            outcome("vm-test", "id-b", "nix build .#checks.vm", 1200, 20),
            outcome("benchmark", "id-a", "cargo bench", 61, 30),
            outcome("a-kind-not-yet-named", "id-a", "new work", 300, 40),
            // Each near miss: a second short, a kind that is no load, a
            // turn never given, an end where the last hour stopped, and
            // one past where this one does.
            outcome("build", "id-a", "short", 59, 10),
            outcome("world-walk", "id-a", "git push", 600, 10),
            waited,
            outcome("build", "id-c", "an hour back", 600, 3600),
            outcome("build", "id-a", "yet to settle", 600, -1),
        ],
        &[("id-a", "AAAAAA"), ("id-b", "BBBBBB"), ("id-c", "CCCCCC")],
    );
    assert_eq!(
        (read.now.to_string(), read.target, read.owner.as_str()),
        ("5".to_owned(), Some(0.0), "ORCH"),
        "the heavy runs of the hour were miscounted, or not held to none: {:?}",
        read.behind
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran nix build .#thing for 1 min to 08:26 · AAAAAA",
            "BBBBBB ran bash gate.sh check HEAD for 120 min to 07:26 · BBBBBB",
            "BBBBBB ran nix build .#checks.vm for 20 min to 08:26 · BBBBBB",
            "AAAAAA ran cargo bench for 1 min to 08:26 · AAAAAA",
            "AAAAAA ran new work for 5 min to 08:26 · AAAAAA",
        ],
        "a run wasn't laid to the cell whose session started it, or a near miss was counted"
    );
    assert_eq!(
        (read.key.as_str(), read.class, read.says.as_str()),
        (KEY, Class::Cells, SAYS),
        "the card doesn't say what the record can't show"
    );
}

/// Two hours whose reads are an hour and 400 seconds apart, as a slow
/// hour's are: each run is counted in one of them and no other.
#[test]
fn each_run_is_counted_once_though_the_hours_are_unequal() {
    let later = NOW + HOUR + 400;
    let outcomes = [
        outcome("build", "id-a", "before the first read", 120, 100),
        // Ended at the very moment the first hour stops, so it is the
        // first's and not the second's.
        outcome("build", "id-a", "as the first hour stops", 120, 0),
        // Ended after the first hour stopped and before it read.
        outcome("build", "id-a", "as the first hour read", 120, -5),
        outcome("build", "id-a", "between the reads", 120, -200),
        outcome("build", "id-a", "past an hour before the second", 120, -390),
    ];
    let cells = listed(&[("id-a", "AAAAAA")]);
    let first = counted(&outcomes, &cells, HOURLY);
    assert_eq!(
        (first.measure.now.to_string(), first.through),
        ("2".to_owned(), NOW),
        "the first hour counted a run that hadn't ended, or kept no stop: {:?}",
        first.measure.behind
    );
    let second = counted(
        &outcomes,
        &cells,
        Window {
            through: Some(first.through),
            read: later,
        },
    );
    assert_eq!(
        second.measure.behind[..3],
        [
            "AAAAAA ran as the first hour read for 2 min to 08:26 · AAAAAA",
            "AAAAAA ran between the reads for 2 min to 08:30 · AAAAAA",
            "AAAAAA ran past an hour before the second for 2 min to 08:33 · AAAAAA",
        ],
        "a run that ended between two hours was counted in neither, or in both"
    );
    assert_eq!(
        (second.measure.now.to_string(), second.through),
        ("3".to_owned(), later - SETTLE),
        "the second hour's count or stop is wrong"
    );
}

#[test]
fn an_hour_with_no_stop_kept_or_one_long_ago_says_where_it_counts_from() {
    let outcomes = [
        outcome("build", "id-a", "this hour", 120, 10),
        outcome("build", "id-a", "two hours back", 120, 7200),
        outcome("build", "id-a", "seven hours back", 120, 7 * HOUR),
    ];
    let cells = listed(&[("id-a", "AAAAAA")]);
    let window = |through| Window {
        through,
        read: NOW + SETTLE,
    };
    let fresh = counted(&outcomes, &cells, window(None));
    assert!(
        fresh.measure.now.to_string() == "1"
            && fresh.measure.says.ends_with(
                "started outside it (counted from an hour back, as no hour kept where the \
                 last one stopped)"
            ),
        "an hour with no stop kept didn't count an hour back, or didn't say so: {} {}",
        fresh.measure.now,
        fresh.measure.says
    );
    let asleep = counted(&outcomes, &cells, window(Some(NOW - 9 * HOUR)));
    assert!(
        asleep.measure.now.to_string() == "2"
            && asleep.measure.says.ends_with(
                "(counted from 6 hours back, the most it reaches, so a run that ended \
                 before then went uncounted)"
            )
            && asleep.through == NOW,
        "an hour whose last stop is long ago reached past its bound, or didn't say so: {} {}",
        asleep.measure.now,
        asleep.measure.says
    );
    // A clock set back since the last hour stopped: counted from that
    // stop, nothing would be, with nothing said.
    let ahead = counted(&outcomes, &cells, window(Some(NOW + 500)));
    assert!(
        ahead.measure.now.to_string() == "1"
            && ahead.measure.says.ends_with(
                "(counted from an hour back, as the last hour stopped at a time after this \
                 one)"
            )
            && ahead.through == NOW,
        "an hour whose last stop is ahead of it counted nothing unsaid, or kept that stop: \
         {} {}",
        ahead.measure.now,
        ahead.measure.says
    );
    let within = counted(&outcomes, &cells, window(Some(NOW - 6 * HOUR)));
    assert_eq!(
        within.measure.says, SAYS,
        "an hour counting from the last one's stop said it didn't"
    );
}

#[test]
fn a_run_the_record_says_left_is_left_out_and_listed_by_its_cell() {
    let line = |what: &str, ran| outcome("build", "id-a", what, ran, 10);
    let read = read(
        &[
            // By its sender's word, whatever its step says.
            handed(line("nix build .#a", 100), Some("yonder"), false),
            // Believed by the queue, its sender silent.
            handed(line("elsewhere run check -- pnpm test", 700), None, true),
            // The queue believed it ran here, though its words send it.
            handed(line("elsewhere run check -- x", 70), None, false),
            handed(line("nix build .#b", 70), Some(""), false),
            // One of another session, and one of the hour before.
            handed(
                outcome("vm-check", "id-b", "nix-offload there . x", 130, 20),
                Some("yonder"),
                true,
            ),
            handed(
                outcome("build", "id-a", "old", 70, 3700),
                Some("yonder"),
                true,
            ),
        ],
        &[("id-a", "AAAAAA"), ("id-b", "BBBBBB")],
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran elsewhere run check -- x for 1 min to 08:26 · AAAAAA",
            "AAAAAA ran nix build .#b for 1 min to 08:26 · AAAAAA",
            "AAAAAA had 2 left out as sent elsewhere, 1 by its sender's word and 1 only \
             believed to go, which may have run here; the longest elsewhere run check -- pnpm \
             test for 11 min",
            "BBBBBB had 1 left out as sent elsewhere by its sender's word; the longest \
             nix-offload there . x for 2 min",
        ],
        "a run was left out or counted against the record's own word, or not listed"
    );
    assert!(
        read.now.to_string() == "2"
            && read
                .says
                .ends_with("started outside it (3 left out as sent elsewhere, listed by cell)"),
        "those left out weren't said, or one of the hour before was: {}",
        read.says
    );
}

/// A line an older harness wrote says nothing of where its run went, so
/// its step's words are read, and prove no more than they say. A step
/// told neither way is sent wherever a machine is placed for it, so it
/// is left out as only believed to go: at #8260's first head it was
/// counted, and each cell that sent its run so asked (its round, F21).
#[test]
fn a_line_with_no_word_of_the_queues_is_left_out_only_by_words_that_send_it_whole() {
    let line = |what: &str| outcome("build", "id-a", what, 70, 10);
    let sent = "(elsewhere run x --there -- pnpm test > $TMPDIR/t.log 2>&1)";
    // Left out of nothing: told to run here, going on to another command
    // each way a shell does, the words not first, and a word that opens
    // alike.
    let here = [
        "elsewhere run x --here -- pnpm test",
        "elsewhere run x --there -- true && nix build .#x",
        "(elsewhere run x --there -- true; bash gate.sh check HEAD)",
        "elsewhere run x --there -- true | tee log",
        "elsewhere run x --there -- a\nnix build",
        "elsewhere run x --there -- echo `nix build`",
        "elsewhere run x --there -- echo $(nix build)",
        "elsewhere run x --there -- sleep 9 & nix build",
        "elsewhere run x --there -- diff <(nix build) x",
        "elsewhere run x --there -- tee >(nix build)",
        "cd x && elsewhere run y --there",
        "elsewhere runs-here --there",
    ];
    let mut outcomes = vec![
        outcome("build", "id-a", sent, 130, 10),
        line("  elsewhere run x --there &> log"),
        // Told neither way, and told only by its own command's words.
        line("elsewhere run x -- pnpm test"),
        line("elsewhere run x -- echo --here"),
    ];
    outcomes.extend(here.iter().copied().map(line));
    let read = read(&outcomes, &[("id-a", "AAAAAA")]);
    let mut lines: Vec<String> = here
        .iter()
        .map(|what| {
            let what = what.replace('\n', " ");
            format!("AAAAAA ran {what} for 1 min to 08:26 · AAAAAA")
        })
        .collect();
    lines.push(format!(
        "AAAAAA had 4 left out as sent elsewhere, only believed to go, which may have run \
         here; the longest {sent} for 2 min"
    ));
    assert_eq!(
        read.behind, lines,
        "a step that runs part of its work here was left out, or one that sends it all wasn't"
    );
}

#[test]
fn a_cell_with_heavy_runs_two_hours_running_is_told_to_the_orchestrator_too() {
    let read = read(
        &[
            outcome("build", "id-a", "this hour", 120, 10),
            outcome("build", "id-a", "this hour again", 120, 20),
            outcome("vm-check", "id-a", "the hour before", 120, 3700),
            // One hour alone tells nobody else: the hour before only,
            // this hour only, one two hours back, and one sent away.
            outcome("build", "id-b", "before only", 120, 3700),
            outcome("build", "id-c", "now only", 120, 30),
            outcome("build", "id-c", "long ago", 120, 7200),
            outcome("build", "id-c", "elsewhere run x --there", 120, 3700),
        ],
        &[("id-a", "AAAAAA"), ("id-b", "BBBBBB"), ("id-c", "CCCCCC")],
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran this hour for 2 min to 08:26 · AAAAAA",
            "AAAAAA ran this hour again for 2 min to 08:26 · AAAAAA",
            "CCCCCC ran now only for 2 min to 08:26 · CCCCCC",
            "AAAAAA started heavy runs here two hours running: 2 in the count to 08:26, 1 in \
             the hour before it · ORCH",
        ],
        "a cell that repeated wasn't told to the orchestrator, or one that didn't was"
    );
    assert_eq!(
        read.now.to_string(),
        "3",
        "the line for a cell that repeated was counted as a run"
    );
}

#[test]
fn a_run_whose_session_is_known_by_no_address_is_laid_to_the_orchestrator() {
    let unnamed = json!({
        "kind": "build", "what": "nix build",
        "started": at(NOW - 400), "ended": at(NOW - 100),
    });
    let long = "x".repeat(40);
    let outcomes = [
        outcome("build", "id-gone", "nix flake check", 300, 10),
        outcome("build", "id-gone", "nix flake check", 300, 3700),
        unnamed,
        // Listed with no address, so known by none.
        outcome("build", "id-bare", "cargo test", 300, 20),
        // An id is its session's word, so it is cut as a step is.
        outcome("build", &format!("{long}\n- AAAAAA · B"), "make", 300, 30),
    ];
    let bare = json!({"Ok": {"Sessions": [{"id": "id-bare", "address": ""}]}});
    let sessions = [("work".to_owned(), bare.to_string())];
    let read = counted(&outcomes, &sessions, HOURLY);
    assert_eq!(
        read.measure.behind,
        [
            "a session known by no address, id-gone, ran nix flake check for 5 min to 08:26 \
             · ORCH"
                .to_owned(),
            "a session the record doesn't name ran nix build for 5 min to 08:25 · ORCH".to_owned(),
            "a session known by no address, id-bare, ran cargo test for 5 min to 08:26 · ORCH"
                .to_owned(),
            format!(
                "a session known by no address, {}…, ran make for 5 min to 08:26 · ORCH",
                "x".repeat(36)
            ),
        ],
        "a run of a session with no address wasn't laid to the orchestrator, was said to \
         repeat, or put its id on the card whole"
    );
    assert_eq!(
        (read.measure.target, read.through),
        (Some(0.0), NOW),
        "an hour whose realms all answered wasn't judged"
    );
}

/// A realm whose node didn't answer could have named a session no other
/// lists, so the hour says it couldn't look and lays the run to the
/// orchestrator. Until 5 December it judged nothing and kept no stop,
/// so one such run left every cell's unasked for as long as the node
/// was down (#8245's round, F1, F25).
#[test]
fn a_run_only_an_unread_realm_could_name_is_laid_to_the_orchestrator_and_the_hour_judged() {
    let outcomes = [
        outcome("build", "id-a", "nix build", 300, 10),
        outcome("build", "id-b", "cargo test", 300, 20),
    ];
    let mut sessions = listed(&[("id-a", "AAAAAA")]);
    sessions.insert(0, ("home".to_owned(), "not json".to_owned()));
    sessions.push(("lab".to_owned(), String::new()));
    let unsure = counted(&outcomes, &sessions, HOURLY);
    assert_eq!(
        unsure.measure.behind,
        [
            "AAAAAA ran nix build for 5 min to 08:26 · AAAAAA",
            "a session the hour couldn't look up, id-b, ran cargo test for 5 min to 08:26 · ORCH",
        ],
        "a run whose realm may be unread was said to be known by no address"
    );
    assert!(
        unsure.measure.target == Some(0.0)
            && unsure.measure.now.to_string() == "2"
            && unsure.through == NOW
            && unsure.measure.says.ends_with(
                "(the home and lab realms' nodes didn't answer, so 1 couldn't be laid to a \
                 cell)"
            ),
        "an hour that couldn't look a session up wasn't judged, kept no stop, or didn't \
         say: {}",
        unsure.measure.says
    );
    // With every run's session named by the realms that answered, the
    // silent one changes nothing.
    let sure = counted(&outcomes[..1], &sessions[..2], HOURLY);
    assert_eq!(
        (
            sure.measure.target,
            sure.through,
            sure.measure.says.as_str()
        ),
        (Some(0.0), NOW, SAYS),
        "an unread realm that no run needed was said"
    );
    let one = counted(&outcomes, &sessions[..2], HOURLY);
    assert!(
        one.measure
            .says
            .ends_with("(the home realm's node didn't answer, so 1 couldn't be laid to a cell)"),
        "one unread realm wasn't named alone: {}",
        one.measure.says
    );
}

/// A realm's node down for seven hours, past the six a count reaches:
/// each hour judges its own runs once, a cell's still laid to it.
#[test]
fn a_realm_silent_for_hours_leaves_no_cells_runs_unjudged_and_loses_none() {
    let mut sessions = listed(&[("id-a", "AAAAAA")]);
    sessions.push(("home".to_owned(), String::new()));
    let outcomes: Vec<Value> = (0..7)
        .flat_map(|hour| {
            [
                outcome("build", "id-a", "nix build", 300, 10 - hour * HOUR),
                outcome("build", "id-b", "cargo test", 300, 20 - hour * HOUR),
            ]
        })
        .collect();
    let mut through = Some(NOW - HOUR);
    for hour in 0..7 {
        let window = Window {
            through,
            read: NOW + SETTLE + hour * HOUR,
        };
        let read = counted(&outcomes, &sessions, window);
        let its = |owner: &str| {
            let ran = read
                .measure
                .behind
                .iter()
                .filter(|line| line.contains(" ran "));
            ran.filter(|line| line.ends_with(owner)).count()
        };
        assert_eq!(
            (read.measure.target, its("· AAAAAA"), its("· ORCH")),
            (Some(0.0), 1, 1),
            "hour {hour} of a realm's silence left a run unjudged, counted one twice or \
             lost one: {:?}",
            read.measure.behind
        );
        through = Some(read.through);
    }
}

#[test]
fn a_step_is_said_on_one_line_cut_short_and_names_no_owner() {
    let long = format!("nix\tbuild\n- BBBBBB ran  {}", "x".repeat(80));
    let sixty = "é".repeat(60);
    let read = read(
        &[
            outcome("build", "id-a", &long, 60, 10),
            outcome("build", "id-a", " \n ", 60, 20),
            // A mark of its own would hand its line to another owner.
            outcome("build", "id-a", "echo a · BBBBBB", 60, 30),
            // Cut by characters, past sixty and no sooner.
            outcome("build", "id-a", &sixty, 60, 40),
            outcome("build", "id-a", &format!("{sixty}é"), 60, 50),
        ],
        &[("id-a", "AAAAAA")],
    );
    let ran = |what: &str| format!("AAAAAA ran {what} for 1 min to 08:26 · AAAAAA");
    assert_eq!(
        read.behind,
        [
            ran(&format!("nix build - BBBBBB ran {}…", "x".repeat(37))),
            ran("a step the record doesn't name"),
            ran("echo a - BBBBBB"),
            ran(&sixty),
            format!("AAAAAA ran {sixty}… for 1 min to 08:25 · AAAAAA"),
        ],
        "a step's words started a line of their own, named another owner, or ran long"
    );
}

#[test]
fn a_record_unread_or_ending_on_a_line_not_the_queues_is_unjudged_and_moves_no_stop() {
    let unread = heavy(None, &listed(&[]), HOURLY, &TimeZone::UTC, "ORCH");
    assert_eq!(
        (
            unread.measure.now.to_string(),
            unread.measure.target,
            unread.through
        ),
        ("0".to_owned(), None, NOW - HOUR),
        "a record unread was judged as holding no run, or moved the stop"
    );
    // With no stop kept, the next counts from where this one did,
    // rather than from an hour before its own read (#8245's round, F27).
    let first = Window {
        through: None,
        ..HOURLY
    };
    assert_eq!(
        heavy(None, &listed(&[]), first, &TimeZone::UTC, "ORCH").through,
        NOW - HOUR,
        "an unjudged hour with no stop kept left the next to lose its runs"
    );
    assert!(
        unread
            .measure
            .says
            .ends_with("started outside it (its record unread)"),
        "a record unread wasn't said: {}",
        unread.measure.says
    );
    // Lines, and the last that reads no outcome of the queue's: one
    // whose end is a number, as a record whose shape moved, alone or
    // after a run that reads, with a line still being written after it.
    let moved = json!({"kind": "build", "started": NOW - 300, "ended": NOW - 10});
    let ran = outcome("build", "id-a", "nix build", 300, 10);
    for text in [
        format!("not json\n{moved}\n"),
        format!("{ran}\n{moved}\n{{\"kind\": "),
    ] {
        let strange = heavy(Some(&text), &listed(&[]), HOURLY, &TimeZone::UTC, "ORCH");
        assert!(
            strange.measure.target.is_none()
                && strange.through == NOW - HOUR
                && strange.measure.says.ends_with(
                    "(its record ends on a line that doesn't read as the queue's, so none \
                     is judged)"
                ),
            "a record whose newest line nobody could read passed as judged: {}",
            strange.measure.says
        );
    }
    // One such line with the queue's own after it is only passed over.
    let passed = heavy(
        Some(&format!("{moved}\n{ran}\n")),
        &listed(&[]),
        HOURLY,
        &TimeZone::UTC,
        "ORCH",
    );
    assert_eq!(
        (passed.measure.target, passed.measure.now.to_string()),
        (Some(0.0), "1".to_owned()),
        "a line that isn't the queue's, with the queue's own after it, left the hour \
         unjudged"
    );
}

/// A run given a turn whose start won't read is counted by how long the
/// queue says it ran, as is one that names no start at all; with
/// neither it is said and left uncounted, and the hour is judged. Until
/// 5 December one such line left every hour that counted it unjudged
/// (#8245's round, F1).
#[test]
fn a_run_whose_start_wont_read_is_counted_by_its_length_or_said_uncounted() {
    let mut torn = outcome("build", "id-a", "nix build", 300, 10);
    torn["started"] = json!(NOW - 310);
    let mut timed = torn.clone();
    timed["ranS"] = json!(300);
    let unstarted = json!({
        "kind": "build", "session": "id-a", "what": "cargo test",
        "ended": at(NOW - 20), "ranS": 70,
    });
    let mut old = outcome("build", "id-a", "nix build", 300, 3700);
    old["started"] = json!("soon");
    let quiet = outcome("world-walk", "id-a", "git push", 300, 10);
    let outcomes = [torn, timed, unstarted, old.clone(), quiet.clone()];
    let read = counted(&outcomes, &listed(&[("id-a", "AAAAAA")]), HOURLY);
    assert_eq!(
        read.measure.behind,
        [
            "AAAAAA ran nix build for 5 min to 08:26 · AAAAAA",
            "AAAAAA ran cargo test for 1 min to 08:26 · AAAAAA",
        ],
        "a run whose start wouldn't read wasn't counted by how long the queue says it ran"
    );
    assert!(
        read.measure.target == Some(0.0)
            && read.through == NOW
            && read
                .measure
                .says
                .ends_with("(1 whose length wouldn't read left uncounted)"),
        "a run whose length wouldn't read wasn't said, or left the hour unjudged: {}",
        read.measure.says
    );
    // Alone, the run whose length won't read leaves the hour unjudged,
    // and the next counting from where this one did: none counted would
    // read as none started (#8260's round, F2, F17, F23).
    let since = Window {
        through: Some(NOW - 2 * HOUR - 400),
        ..HOURLY
    };
    let alone = counted(&[outcomes[0].clone(), quiet.clone()], &listed(&[]), since);
    assert!(
        alone.measure.target.is_none()
            && alone.through == NOW - 2 * HOUR - 400
            && alone.measure.says.ends_with(
                "(1 whose length wouldn't read left uncounted and none else counted, so \
                 none is judged)"
            ),
        "an hour that counted none beside a run whose length wouldn't read was judged \
         at none, or moved its stop: {} {}",
        alone.through,
        alone.measure.says
    );
    // An hour with no heavy run is judged in: a record with nothing in
    // it, and one whose only lines are no load or before the count.
    for (outcomes, what) in [
        (vec![], "an empty record"),
        (vec![old, quiet], "a quiet hour"),
    ] {
        let none = counted(&outcomes, &listed(&[]), HOURLY);
        assert_eq!(
            (
                none.measure.now.to_string(),
                none.measure.target,
                none.measure.behind.len(),
                none.through
            ),
            ("0".to_owned(), Some(0.0), 0, NOW),
            "{what} wasn't judged in at none"
        );
    }
}

/// A line of the queue's record and the node's listing of the session
/// that wrote it, as both stood on the machine Joel works at (the line
/// of 26 November, the listing read 4 December), with only the
/// machine's name changed: the record's `session` is the id the realm
/// lists, and the fields are the ones read here. The World git run
/// beside it is another real line, its hour and its branch changed.
#[test]
fn a_real_line_of_the_record_is_laid_to_the_cell_its_realm_lists() {
    let line = concat!(
        r#"{"v":1,"id":"mwxs2eje-4fb64b56","kind":"build","class":"bulk","#,
        r#""what":"env $U nix develop $S -c cargo test --bin nix-offload running:: "#,
        r#"> $L/run1.log 2>&1","session":"01a2062a-df8d-719c-b11e-bdc667feb45d","#,
        r#""asked":"2026-11-26T16:39:30.074Z","started":"2026-11-26T16:41:45.492Z","#,
        r#""ended":"2026-11-26T16:42:59.849Z","waitedS":135,"ranS":74,"exit":0,"#,
        r#""capped":true,"beside":{"vms":0,"builds":0,"cappedBuilds":0,"#,
        r#""cpuPressure":72.35},"bookedGib":4,"waitedOn":{"busy":63,"memory":72}}"#,
    );
    let walk = concat!(
        r#"{"v":1,"id":"mwxnrzdu-64c296f8","kind":"world-walk","class":"bulk","#,
        r#""what":"git -C /src push origin a-branch","#,
        r#""session":"01a20024-14ac-72d1-bff8-db6d5b60969b","#,
        r#""asked":"2026-11-26T16:39:25.410Z","started":"2026-11-26T16:39:26.262Z","#,
        r#""ended":"2026-11-26T16:40:45.896Z","waitedS":1,"ranS":80,"exit":0,"#,
        r#""capped":false,"beside":{"vms":0,"builds":0,"cappedBuilds":0,"#,
        r#""cpuPressure":6.4},"bookedGib":0.25,"quick":true,"walk":"push"}"#,
    );
    let listing = r#"{"Ok":{"Sessions":[{
        "id":"01a2062a-df8d-719c-b11e-bdc667feb45d","address":"67FEB45D",
        "machine":"here","title":"π - Run A Command On Any Machine Of The Realm",
        "groups":["orchestration.wcjqsg","quest.04tnwt"],"state":"ended",
        "orchestrated_by":"WCJQSG","quest":"QEST-20261115-04TNWT","held":"59b3ca77",
        "at":"2026-12-04T05:12:56.611Z"}]}}"#;
    let ended: Timestamp = "2026-11-26T16:42:59.849Z".parse().expect("the line's end");
    let window = Window {
        through: Some(ended.as_second() - 600),
        read: ended.as_second() + 600,
    };
    let read = heavy(
        Some(&format!("{walk}\n{line}\n")),
        &[("work".to_owned(), listing.to_owned())],
        window,
        &TimeZone::UTC,
        "ORCH",
    );
    assert_eq!(
        read.measure.behind,
        [
            "67FEB45D ran env $U nix develop $S -c cargo test --bin nix-offload runnin… for 1 \
             min to 16:42 · 67FEB45D"
        ],
        "a real line of the record wasn't laid to the cell its realm lists"
    );
    assert_eq!(
        (read.measure.now.to_string(), read.measure.target),
        ("1".to_owned(), Some(0.0)),
        "a real line of the record wasn't counted and judged"
    );
}
