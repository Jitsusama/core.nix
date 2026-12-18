//! How an armed node starts stopped machines that bear a mark root
//! names, in cases: what the line of root's file must say, which
//! of the machines its provider says bear the mark are asked and
//! how many, that the provider is asked only where the named
//! machines give too few and no oftener than a minute after an
//! answer that began nothing, and that a machine so started is
//! dialled and filled for as long as root's file names a mark;
//! and that a way kept on no answer has the look ask for one, an
//! ask let go unended holds back no next, and a machine the
//! provider passes over is said and stops no start.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use tokio::time::Instant;

use super::acts::{asked, line, may, osprey, outside, skiff_beside_osprey};
use super::armed::{folder, lay, me};
use super::empties::{kept_lines, looks};
use super::read;
use super::starts::marked as tainted;
use crate::balance::{Act, Verdict};
use crate::declared::Effect;
use crate::node::Shared;
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::armed::{Armed, Arming, Lets, Mark, May, said_as};
use crate::node::stops_starts::empties::Hands;
use crate::node::stops_starts::marked::{MARK_ASKED_AGAIN_AFTER, Marking, spare, to_start_by_mark};
use crate::node::stops_starts::starts::{Starting, keep_stopped};
use crate::placement::CORDONED;
use crate::store::Store as _;
use crate::store::memory::Memory;
use crate::unlisted::Marked;

/// The mark `stock`, which lets `most` machines stand started, each
/// asked for the asker skiff's provider keeps.
fn stock(most: usize) -> Mark {
    Mark {
        word: "stock".to_owned(),
        most,
        asker: "TERN02".to_owned(),
    }
}

/// What a node keeps of its starts whose root's file names the
/// mark `stock` and lets two machines stand started by it.
fn armed_by_stock() -> Starting {
    let (mark, mut starting) = (stock(2), Starting::default());
    starting.mark = Some(mark);
    starting
}

/// A place a provider says bears the mark: `machine`, stopped since
/// the second `since` where it says one, and running where it says
/// none.
fn place(machine: &str, since: Option<i64>) -> Marked {
    Marked {
        machine: machine.to_owned(),
        place: format!("{machine}-vm"),
        stopped: since.is_some(),
        stopped_since: since.filter(|since| *since > 0),
    }
}

/// The machines of `places`, by name.
fn machines(places: &[&Marked]) -> Vec<String> {
    places.iter().map(|one| one.machine.clone()).collect()
}

/// How a provider under `dir` ends that says the lines of `listed`
/// when it is asked the places that bear a mark, keeps the mark it
/// was asked for in `mark`, and starts any place.
fn lists(dir: &Path, listed: &str) -> String {
    fs::write(dir.join("listed"), listed).expect("what its provider lists");
    format!(
        "if [ \"$1\" = list ]; then echo \"$3\" >> '{mark}'; cat '{listed}'; fi\nexit 0",
        mark = dir.join("mark").display(),
        listed = dir.join("listed").display()
    )
}

/// Skiff's node beside osprey, which runs, whose provider says the
/// lines of `listed` of the places that bear a mark ([`lists`]).
fn skiff_whose_provider_lists(dir: &Path, listed: &str) -> Shared<Memory> {
    skiff_beside_osprey(dir, &osprey(Some(0), 0, 0), &lists(dir, listed))
}

/// Two readings together that say one more, taken by `skiff`, armed
/// for osprey alone, with what it keeps of its starts.
async fn two_readings_say_one_more(skiff: &Shared<Memory>, starting: &mut Starting, folder: &Path) {
    let armed = may(&["osprey"]);
    let stopping = Acting::default();
    let short = read(Some(Verdict::OneMore), 0);
    for _ in 0..2 {
        let held = (&stopping, &mut *starting);
        skiff.starts_at_need(&short, &armed, held, folder).await;
    }
}

/// Two readings that say one more ([`two_readings_say_one_more`]),
/// taken by `skiff` armed by the mark `stock` with its looks kept
/// under `dir`, and then the rest its provider's answer leaves,
/// having begun no start: answering what the node keeps of its
/// starts and the folder of its looks.
async fn an_answer_begins_no_start(skiff: &Shared<Memory>, dir: &Path) -> (Starting, PathBuf) {
    let folder = looks(dir);
    let mut starting = armed_by_stock();
    two_readings_say_one_more(skiff, &mut starting, &folder).await;
    assert!(
        soon(|| starting.marking.rests()).await,
        "its provider's answer began no start"
    );
    (starting, folder)
}

/// Waits, for thirty seconds at the most, until `holds` is so: a
/// program the node starts brings it about, which a machine under
/// load runs late.
async fn soon(holds: impl Fn() -> bool) -> bool {
    for _ in 0..3_000 {
        if holds() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    holds()
}

// The first machine kept stopped to be started at need couldn't be
// until root's file named it, and the file is laid anew for each
// name. One line of it names a mark instead: the word the machines
// bear, how many may stand started by it and whom their provider is
// told asks. It names no machine, and the word alone, or with a
// place and an asker, is a machine as it ever was.
#[test]
fn a_line_mark_arms_starts_of_what_bears_it_and_names_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    let lets = |said: &str| {
        lay(&file, said);
        said_as(&file, me())
    };
    let (armed, said) = lets("armed\nkestrel\nmark stock 2 TERN02\n");
    assert_eq!(armed, Armed::On(may(&["kestrel"])), "it names no machine");
    assert_eq!(said.mark, Some(stock(2)), "the word, the count, the asker");
    assert_eq!(said.lists, None, "and says nothing of the lists");
    let (_, said) = lets("armed\nmark a 0 TERN01\nlists 4\nmark stock-2 512 TERN02");
    let last = Mark {
        word: "stock-2".to_owned(),
        most: 512,
        asker: "TERN02".to_owned(),
    };
    assert_eq!(said.mark, Some(last), "the last such line is the one taken");
    assert_eq!(said.lists, Some(4), "beside the line of the lists");
    for (said, names) in [
        ("armed\nmark\n", vec!["mark"]),
        ("armed\nmark mark-vm TERN02\n", vec!["mark"]),
        ("armed\nkestrel\n", vec!["kestrel"]),
    ] {
        let (armed, lets) = lets(said);
        let named: Vec<String> = match armed {
            Armed::On(may) => may.into_keys().collect(),
            other => panic!("the file {said:?} is taken: {other:?}"),
        };
        assert_eq!(named, names, "the file {said:?} names a machine");
        assert_eq!(lets, Lets::default(), "and arms no start by a mark");
    }
    let long = "a".repeat(33);
    for said in [
        "armed\nmark Stock 2 TERN02\n".to_owned(),
        "armed\nmark sto_ck 2 TERN02\n".to_owned(),
        format!("armed\nmark {long} 2 TERN02\n"),
        "armed\nmark stock 513 TERN02\n".to_owned(),
        "armed\nmark stock two TERN02\n".to_owned(),
        "armed\nmark stock 2 person\n".to_owned(),
        "armed\nmark stock 2 TERN-02\n".to_owned(),
        "armed\nmark stock 2 TERN02 more\n".to_owned(),
        // A line of four words this node knows no first word of, as
        // one a later build reads: the whole file is not taken.
        "armed\nmarks stock 2 TERN02\n".to_owned(),
    ] {
        assert!(
            matches!(lets(&said), (Armed::Untaken(_), Lets { mark: None, .. })),
            "the file {said:?} isn't taken, and arms nothing"
        );
    }
}

// What a node's log is told of its starts by a mark is told once,
// and again only as root's line changes.
#[test]
fn the_log_is_told_once_which_mark_root_arms_starts_by() {
    let mut arming = Arming::default();
    let said = arming.mark(None).unwrap_or_default();
    assert!(
        said.contains("starts no machine by a mark"),
        "a file with no such line: {said}"
    );
    assert_eq!(arming.mark(None), None, "and not at the next look");
    let said = arming.mark(Some(&stock(2))).unwrap_or_default();
    assert!(
        said.contains("the mark stock")
            && said.contains("2 at the most")
            && said.contains("TERN02"),
        "root's line: {said}"
    );
    assert_eq!(arming.mark(Some(&stock(2))), None, "told once");
    let said = arming.mark(Some(&stock(3))).unwrap_or_default();
    assert!(said.contains("3 at the most"), "a line changed: {said}");
}

// Root's count is of the machines that stand started by the mark,
// whoever started them and whenever this node began, never of the
// starts one reading asks: each place its provider says isn't
// stopped counts, and each start under way, once.
#[test]
fn no_more_stand_started_by_a_mark_than_roots_line_lets() {
    let listed = [
        place("kestrel", None),
        place("osprey", Some(100)),
        place("tern", Some(200)),
    ];
    let none: [String; 0] = [];
    assert_eq!(spare(&listed, 2, &none), 1, "one runs, of two let");
    assert_eq!(spare(&listed, 1, &none), 0, "the one let runs");
    assert_eq!(spare(&listed, 0, &none), 0, "none let");
    let asking = ["tern".to_owned()];
    assert_eq!(spare(&listed, 3, &asking), 1, "one runs and one is asked");
    let both = ["kestrel".to_owned(), "tern".to_owned()];
    assert_eq!(
        spare(&listed, 3, &both),
        1,
        "one asked that its provider says runs by now counts once"
    );
    let gone = ["wren".to_owned()];
    assert_eq!(
        spare(&listed, 3, &gone),
        1,
        "one asked that bears the mark no longer counts until its asking ends"
    );
    assert_eq!(spare(&[], 2, &none), 2, "none bears the mark");
}

// The stopped machines that bear the mark are asked the last
// stopped first, one that says no stop after those that do and by
// name within a second: one that runs, one whose start is under way
// and one passed over are none to ask.
#[test]
fn the_stopped_machines_that_bear_a_mark_are_asked_the_last_stopped_first() {
    let listed = [
        place("heron", Some(0)),
        place("kestrel", None),
        place("osprey", Some(100)),
        place("tern", Some(300)),
        place("wren", Some(300)),
        place("gull", Some(200)),
    ];
    let none: [String; 0] = [];
    assert_eq!(
        machines(&to_start_by_mark(&listed, &none, |_| false)),
        ["tern", "wren", "gull", "osprey", "heron"],
        "the last stopped first, and the one that runs not at all"
    );
    let asking = ["tern".to_owned()];
    assert_eq!(
        machines(&to_start_by_mark(&listed, &asking, |one| one == "gull")),
        ["wren", "osprey", "heron"],
        "nor one whose start is under way, nor one passed over"
    );
}

// Need that no machine bearing the mark can meet would run the
// provider's program at every reading, five seconds apart: an
// answer that began no start is asked again a minute on, one ask
// is under way at a time, and an answer that began a start holds
// back no next one.
#[test]
fn the_provider_is_asked_again_a_minute_after_an_answer_that_began_nothing() {
    let (marking, began) = (Marking::default(), Instant::now());
    assert!(marking.begins(began), "the first ask");
    assert!(!marking.begins(began), "one ask at a time");
    marking.ends(began, 0);
    let short = began + MARK_ASKED_AGAIN_AFTER - Duration::from_secs(1);
    assert!(!marking.begins(short), "a second short of a minute");
    let on = began + MARK_ASKED_AGAIN_AFTER;
    assert!(marking.begins(on), "a minute on");
    marking.ends(on, 1);
    assert!(marking.begins(on), "an answer that began a start");
}

// An ask that panicked before its end left the provider marked as
// being asked, and unasked from there on until the node began
// again. So the ask under way is held by whoever makes it, and
// ends as it is let go, however that comes about: as one that
// began no start, unless it was told how many it began.
#[test]
fn an_ask_let_go_before_its_end_holds_back_no_next_ask() {
    let (marking, began) = (Marking::default(), Instant::now());
    assert!(marking.begins(began), "the first ask");
    let ask = marking.listing();
    assert!(!marking.begins(began), "one ask at a time while it is held");
    drop(ask);
    assert!(
        marking.rests(),
        "let go, it ended as one that began nothing"
    );
    let on = Instant::now() + MARK_ASKED_AGAIN_AFTER;
    assert!(
        marking.begins(on),
        "and its provider is asked again a minute on"
    );
    let mut ask = marking.listing();
    ask.began(1);
    drop(ask);
    assert!(
        marking.begins(on),
        "one that began a start holds back no next"
    );
}

// The wait after an ask that began no start keeps need no marked
// machine can meet from asking at every reading. An ask a look
// makes of a way it keeps starts nothing by design and says nothing
// of need: answered, it lays no such wait, so need that rises right
// after a node begins again is asked at once. One that failed lays
// it, which is all that bounds its being asked again.
#[test]
fn an_ask_of_the_kept_that_was_answered_holds_back_no_ask_at_need() {
    let (marking, began) = (Marking::default(), Instant::now());
    assert!(marking.begins(began), "the look's ask");
    let mut ask = marking.listing();
    ask.answered();
    drop(ask);
    assert!(marking.begins(began), "need is asked at once");
    drop(marking.listing());
    assert!(
        !marking.begins(began),
        "one that failed is asked a minute on"
    );
}

// A way to a machine root's file doesn't name is kept on the word
// of the provider's answer, and a node begun again holds none. It
// wants one for as long as it keeps such a way and has taken no
// answer, and never after: the answer is asked for once.
#[test]
fn a_way_kept_on_no_answer_wants_one_until_its_provider_answers() {
    let marking = Marking::default();
    assert!(!marking.unanswered(), "no way kept, no answer wanted");
    marking.dials(vec!["wren".to_owned()]);
    assert!(marking.unanswered(), "a way kept on no answer");
    marking.answered(&[place("kestrel", None)]);
    assert!(!marking.unanswered(), "its provider answered");
    assert_eq!(marking.absent(), ["wren"], "and left its machine out");
    marking.dials(vec!["wren".to_owned()]);
    assert!(!marking.unanswered(), "the answer stands at the next look");
}

// What the log is told of the machines the provider passed over is
// told once for as long as its words stand, and once that it passes
// over none.
#[test]
fn the_log_is_told_once_which_machines_its_provider_passes_over() {
    let marking = Marking::default();
    assert_eq!(marking.passed("stock", ""), None, "nothing to say");
    let over = "wren bears the mark stock and is no place made here, so it is passed over";
    let said = marking.passed("stock", over).unwrap_or_default();
    assert!(
        said.contains("the mark stock") && said.contains(over),
        "which, and why: {said}"
    );
    assert_eq!(marking.passed("stock", over), None, "told once");
    let said = marking.passed("stock", "").unwrap_or_default();
    assert!(said.contains("no machine"), "none passed over: {said}");
}

// What the log is told of why no machine that bears the mark is
// started is told once for as long as the reason stands, and once
// that its provider says them again.
#[test]
fn the_log_is_told_once_why_no_machine_that_bears_the_mark_is_started() {
    let marking = Marking::default();
    assert_eq!(marking.told("stock", None), None, "nothing to say");
    let why = || Some("its program ended 1".to_owned());
    let said = marking.told("stock", why()).unwrap_or_default();
    assert!(
        said.contains("starts no machine that bears the mark stock: its program ended 1"),
        "why: {said}"
    );
    assert_eq!(marking.told("stock", why()), None, "told once");
    let said = marking.told("stock", None).unwrap_or_default();
    assert!(said.contains("again"), "mended: {said}");
}

// A machine kept stopped to be started at need that root's file
// doesn't name, and that the node holds no record of, is started
// the second reading that says one more, where the named machines
// give none: its provider is asked the places that bear the mark,
// for the asker root's line says, and then to start the stopped
// one's place for that asker. The start is kept and counted as any
// at need, and the way to the machine is kept for the node's
// discovery and its filling.
#[tokio::test]
async fn a_stopped_machine_that_bears_the_mark_is_started_at_need() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = concat!(
        r#"{"place":"kestrel-vm","machine":"kestrel","state":"running"}"#,
        "\n",
        r#"{"place":"wren-vm","machine":"wren","state":"stopped"}"#,
        "\n"
    );
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let folder = looks(dir.path());
    let mut starting = Starting::default();
    two_readings_say_one_more(&skiff, &mut starting, &folder).await;
    assert_eq!(asked(dir.path()), None, "root's file names no mark");
    starting.mark = Some(stock(2));
    two_readings_say_one_more(&skiff, &mut starting, &folder).await;
    let whole = "list --mark TERN02\nstart wren-vm TERN02\n";
    assert!(
        soon(|| asked(dir.path()).as_deref() == Some(whole)).await,
        "its provider is asked what bears the mark and then to start the stopped one: {:?}",
        asked(dir.path())
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("mark")).ok().as_deref(),
        Some("stock\n"),
        "by the word root's line says"
    );
    assert!(
        soon(|| starting.marking.to_fill() == ["wren"]).await,
        "its start ended well, and it is one to fill"
    );
    let lines = kept_lines(&folder);
    let [line] = lines.as_slice() else {
        panic!("one line is kept of the one start: {lines:?}");
    };
    assert_eq!(line["start"], json!("wren"));
    assert_eq!(line["ended"], json!("started"));
    let ways = fs::read_to_string(folder.join("started")).unwrap_or_default();
    assert!(
        ways.starts_with("# wren ") && ways.ends_with(":wren-vm\n"),
        "the way to it is kept for the node's discovery: {ways:?}"
    );
    assert_eq!(
        starting.asks.out(Instant::now(), |_| false),
        1,
        "it is out until it is weighed, as any start at need"
    );
}

// The named machines come first: where a reading is two machines
// short and one the file names is stopped, that one is started by
// its own line and the provider is asked the mark for the other;
// where it is one short, the provider is asked nothing of the mark.
#[tokio::test]
async fn the_mark_is_asked_only_for_what_the_named_machines_do_not_give() {
    for (more, whole) in [
        (
            2,
            vec![
                "list --mark TERN02",
                "start osprey-vm TERN02",
                "start wren-vm TERN02",
            ],
        ),
        (1, vec!["start osprey-vm TERN02"]),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let listed = r#"{"place":"wren-vm","machine":"wren","state":"stopped"}"#;
        let answers = lists(dir.path(), listed);
        let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), &answers);
        let folder = looks(dir.path());
        keep_stopped(&folder, "osprey").expect("osprey is kept as stopped");
        let mut starting = armed_by_stock();
        let armed: May = [("osprey".to_owned(), Some(outside()))].into();
        let stopping = Acting::default();
        let mut short = read(Some(Verdict::OneMore), 0);
        if let Some(pack) = short.pack.as_mut() {
            pack.more = Some(more);
        }
        for _ in 0..2 {
            let held = (&stopping, &mut starting);
            skiff.starts_at_need(&short, &armed, held, &folder).await;
        }
        let lines = || {
            let asked = asked(dir.path()).unwrap_or_default();
            let mut lines: Vec<String> = asked.lines().map(str::to_owned).collect();
            lines.sort_unstable();
            lines
        };
        assert!(
            soon(|| starting.asks.out(Instant::now(), |_| false) == more && lines() == whole).await,
            "a reading {more} short asks its provider {whole:?}: {:?}",
            lines()
        );
    }
}

// No more are started than root's line lets stand: with one that
// bears the mark running and two let, one of the two stopped is
// asked, the last stopped, though the reading wants more.
#[tokio::test]
async fn a_start_by_the_mark_counts_what_stands_started_by_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = concat!(
        r#"{"place":"kestrel-vm","machine":"kestrel","state":"running"}"#,
        "\n",
        r#"{"place":"tern-vm","machine":"tern","state":"stopped","#,
        r#""stopped_since":"2026-12-18T06:00:00.000-08:00"}"#,
        "\n",
        r#"{"place":"wren-vm","machine":"wren","state":"stopped","#,
        r#""stopped_since":"2026-12-18T07:00:00.000-08:00"}"#,
        "\n"
    );
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let folder = looks(dir.path());
    let mut starting = armed_by_stock();
    let armed = may(&["osprey"]);
    let stopping = Acting::default();
    let mut short = read(Some(Verdict::OneMore), 0);
    if let Some(pack) = short.pack.as_mut() {
        pack.more = Some(3);
    }
    for _ in 0..2 {
        let held = (&stopping, &mut starting);
        skiff.starts_at_need(&short, &armed, held, &folder).await;
    }
    assert!(
        soon(|| starting.marking.to_fill() == ["wren"]).await,
        "the last stopped is started"
    );
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("list --mark TERN02\nstart wren-vm TERN02\n"),
        "and no other, one of the two let running already"
    );
}

// The node's own machine, one root's file names and one cordoned
// outright are none to start by the mark, and none is while a
// record says the node's taints file was never read; an answer
// that began no start is asked again no sooner than a minute on.
#[tokio::test]
async fn a_machine_named_set_aside_or_its_own_is_not_started_by_the_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = concat!(
        r#"{"place":"osprey-vm","machine":"osprey","state":"stopped"}"#,
        "\n",
        r#"{"place":"skiff-vm","machine":"skiff","state":"stopped"}"#,
        "\n",
        r#"{"place":"tern-vm","machine":"tern","state":"stopped"}"#,
        "\n"
    );
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let aside = tainted(super::machine("tern", None), CORDONED, Effect::Never);
    skiff.store.put_machine(&aside).expect("tern is kept");
    skiff.store.mark_worker("tern", true);
    let (mut starting, folder) = an_answer_begins_no_start(&skiff, dir.path()).await;
    two_readings_say_one_more(&skiff, &mut starting, &folder).await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("list --mark TERN02\n"),
        "one list, no start of the three, and no list again inside a minute"
    );
    assert_eq!(
        starting.asks.out(Instant::now(), |_| false),
        0,
        "none is out"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = r#"{"place":"wren-vm","machine":"wren","state":"stopped"}"#;
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let unread = tainted(super::machine("tern", None), "taints-unread", Effect::Never);
    skiff.store.put_machine(&unread).expect("tern is kept");
    skiff.store.mark_worker("tern", true);
    an_answer_begins_no_start(&skiff, dir.path()).await;
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("list --mark TERN02\n"),
        "and no machine is started while the taints file is unread"
    );
}

// A provider that can't say the places that bear the mark whole,
// or says one that could be no place, starts nothing.
#[tokio::test]
async fn an_answer_that_is_no_list_of_places_starts_nothing() {
    for listed in [
        r#"{"place":"-wren","machine":"wren","state":"stopped"}"#,
        r#"{"place":"wren-vm","machine":"wren"}"#,
        "wren stopped",
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_whose_provider_lists(dir.path(), listed);
        an_answer_begins_no_start(&skiff, dir.path()).await;
        assert_eq!(
            asked(dir.path()).as_deref(),
            Some("list --mark TERN02\n"),
            "nothing is started on {listed:?}"
        );
    }
}

// One machine that bears the mark and is no place its provider
// would start failed the whole answer, so one stray label stopped
// every start by the mark. The program passes such a machine over,
// names it on its error output and ends well: the node starts the
// places that hold all the same, counts and takes nothing by the
// one left out, and its log says which was passed over and why.
#[tokio::test]
async fn a_machine_its_provider_passes_over_stops_no_start_and_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let over = "wren bears the mark stock and is no place made here, so it is passed over";
    let listed = r#"{"place":"kestrel-vm","machine":"kestrel","state":"stopped"}"#;
    let lark = "lark bears the mark stock and is a place released here, so it is passed over";
    let lists = lists(dir.path(), listed);
    let says = format!("printf '%s\\n' '{over}' '{lark}' >&2");
    let ends = format!("[ \"$1\" != list ] || {says}\n{lists}");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), &ends);
    let folder = looks(dir.path());
    let mut starting = armed_by_stock();
    two_readings_say_one_more(&skiff, &mut starting, &folder).await;
    let whole = "list --mark TERN02\nstart kestrel-vm TERN02\n";
    assert!(
        soon(|| asked(dir.path()).as_deref() == Some(whole)).await,
        "the place that holds is started, and no other: {:?}",
        asked(dir.path())
    );
    let said = crate::lines::said_holding("passes over");
    let [line] = said.as_slice() else {
        panic!("its log says those passed over on one line, once: {said:?}");
    };
    assert!(
        line.contains(over) && line.contains(lark),
        "each one passed over, and why: {line}"
    );
}

// A node begun again holds no answer of its provider, which it
// asked only at need: a way it kept to a machine root's file
// doesn't name stayed dialled and filled on no evidence until need
// rose. So the look that finds such a way while the node holds no
// answer asks its provider, with no reading that wants a machine,
// and the look after lets go the way to a machine the answer
// leaves out.
#[tokio::test]
async fn a_look_that_keeps_a_way_on_no_answer_asks_its_provider() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = r#"{"place":"kestrel-vm","machine":"kestrel","state":"running"}"#;
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let folder = looks(dir.path());
    let ways = "# wren 100\np:wren-vm\n# kestrel 100\np:kestrel-vm\n";
    fs::write(folder.join("started"), ways).expect("the file is laid");
    let look = line(false, Act::Stop, None);
    let mut hands = Hands::default();
    hands.starting.mark = Some(stock(1));
    let held = (&hands.stopping, &mut hands.starting);
    skiff.starts_by(&look, &may(&[]), held, &folder).await;
    assert!(
        soon(|| asked(dir.path()).is_some() && !hands.starting.marking.unanswered()).await,
        "the look asked its provider, with no reading that wants a machine"
    );
    assert_eq!(
        asked(dir.path()).as_deref(),
        Some("list --mark TERN02\n"),
        "the places that bear the mark, and no start"
    );
    let held = (&hands.stopping, &mut hands.starting);
    skiff.starts_by(&look, &may(&[]), held, &folder).await;
    assert_eq!(
        fs::read_to_string(folder.join("started")).unwrap_or_default(),
        "# kestrel 100\np:kestrel-vm\n",
        "wren, which the answer leaves out and which says nothing, goes"
    );
    assert!(
        !hands.starting.marking.unanswered(),
        "and with the answer in hand no look asks for another"
    );
    two_readings_say_one_more(&skiff, &mut hands.starting, &folder).await;
    let twice = "list --mark TERN02\nlist --mark TERN02\n";
    assert!(
        soon(|| asked(dir.path()).as_deref() == Some(twice)).await,
        "need that rises right after is asked at once, held back by no wait: {:?}",
        asked(dir.path())
    );
}

// A way kept while root's file names a mark would keep a machine
// released dialled for good. So a way goes at the look after its
// provider's answer names the machine among the places that bear
// the mark no longer, unless the machine says itself still: one
// whose mark was taken off while it runs keeps its link.
#[tokio::test]
async fn a_way_goes_once_its_machine_bears_the_mark_no_longer_and_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = r#"{"place":"kestrel-vm","machine":"kestrel","state":"running"}"#;
    let skiff = skiff_whose_provider_lists(dir.path(), listed);
    let folder = looks(dir.path());
    let ways = "# wren 100\np:wren-vm\n# osprey 100\np:osprey-vm\n# kestrel 100\np:kestrel-vm\n";
    fs::write(folder.join("started"), ways).expect("the file is laid");
    let look = line(false, Act::Stop, None);
    let mut hands = Hands::default();
    hands.starting.mark = Some(stock(1));
    let held = (&hands.stopping, &mut hands.starting);
    skiff.starts_by(&look, &may(&[]), held, &folder).await;
    let said = || fs::read_to_string(folder.join("started")).unwrap_or_default();
    assert_eq!(said(), ways, "each way stays while root names a mark");
    assert!(
        soon(|| !hands.starting.marking.unanswered()).await,
        "its provider answered the look that kept them"
    );
    let held = (&hands.stopping, &mut hands.starting);
    skiff.starts_by(&look, &may(&[]), held, &folder).await;
    assert_eq!(
        said(),
        "# osprey 100\np:osprey-vm\n# kestrel 100\np:kestrel-vm\n",
        "wren bears the mark no longer and says nothing; osprey says itself, and \
         kestrel bears it still"
    );
}

// The way to a machine the mark started is one root's file doesn't
// name: a look keeps it for as long as a line of that file names a
// mark, and the machine is one the node fills beside those it
// names. With no such line it goes, as any way to a machine the
// file names no longer.
#[tokio::test]
async fn a_way_to_a_machine_the_mark_started_stays_while_root_names_a_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let ways = "# wren 100\np:wren-vm\n# osprey 100\np:osprey-vm\n";
    fs::write(folder.join("started"), ways).expect("the file is laid");
    let look = line(false, Act::Stop, None);
    let mut hands = Hands::default();
    hands.starting.mark = Some(stock(2));
    let held = (&hands.stopping, &mut hands.starting);
    skiff
        .starts_by(&look, &may(&["osprey"]), held, &folder)
        .await;
    let said = || fs::read_to_string(folder.join("started")).unwrap_or_default();
    assert_eq!(said(), ways, "both ways stay while root names a mark");
    assert_eq!(
        hands.starting.marking.to_fill(),
        ["wren"],
        "the one root's file doesn't name is one to fill"
    );
    hands.filling.named(Some(vec!["osprey".to_owned()]));
    let let_in = jiff::Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("wren", let_in)).expect("a link let in");
    let due = |hands: &Hands| {
        let due = skiff.due_to_fill(&hands.filling, Instant::now());
        due.map(|(_turn, due)| due)
    };
    assert_eq!(due(&hands), None, "a look named it to no filling");
    skiff.fills_marked(&hands);
    assert_eq!(
        due(&hands),
        Some(vec!["wren".to_owned()]),
        "laid beside those named, its link's let-in is due a filling"
    );
    hands.starting.mark = None;
    let held = (&hands.stopping, &mut hands.starting);
    skiff
        .starts_by(&look, &may(&["osprey"]), held, &folder)
        .await;
    assert_eq!(
        said(),
        "# osprey 100\np:osprey-vm\n",
        "with no line of a mark the way goes"
    );
    skiff.fills_marked(&hands);
    (skiff.store.mark_admitted("wren", let_in + 1)).expect("a link let in");
    assert_eq!(due(&hands), None, "and the machine is none to fill");
}
