//! Proves a look that judges many machines reads each of this
//! machine's quests once for them all: its ledger, the quests named
//! above it and whether it keeps its documents home are the same
//! whichever machine is asked of, and the READMEs and ledgers read
//! over for each machine were most of what a node with many machines read.
//! Each mark is asked of the disk once for the look too, a machine's own
//! marks listed once among them. The judgement is made for each pair, each
//! pair is answered as it is asked alone, and nothing read, a read that
//! failed among it, outlives the look, but what a README that stands
//! as it stood said of keeping its documents home.

use super::*;

/// Whether each of one look's asks, a machine and a quest, reaches,
/// asked as the share asks them of the link for a look that judges
/// afresh: by nothing a judging before it read.
fn look(places: &Places, asked: &[(&str, &str)]) -> Vec<bool> {
    let pair = |(machine, quest): &(&str, &str)| ((*machine).to_owned(), (*quest).to_owned());
    let asked: Vec<(String, String)> = asked.iter().map(pair).collect();
    reaches_by_marks(places, &asked.iter().collect::<Vec<_>>(), "kestrel", true)
}

/// As [`look`], by the link with the machine `by`, which judges in
/// the round its node's links share.
fn round_look(places: &Places, by: &str, asked: &[(&str, &str)]) -> Vec<bool> {
    let pair = |(machine, quest): &(&str, &str)| ((*machine).to_owned(), (*quest).to_owned());
    let asked: Vec<(String, String)> = asked.iter().map(pair).collect();
    reaches_by_marks(places, &asked.iter().collect::<Vec<_>>(), by, false)
}

/// Says on the standard error itself, which a test's run holds
/// nothing back of, that the case given, named as its build names
/// it, judged nothing of a folder that can't be listed, where this
/// account lists `folder` past its mode, as root does.
fn says_where_it_lists<C: Fn() + Copy>(_case: C, folder: &Path) {
    use std::io::Write as _;
    if std::fs::read_dir(folder).is_ok() {
        let case = std::any::type_name::<C>();
        let why = "this account lists a folder whose mode lets none list it";
        let mut aloud = std::io::stderr().lock();
        writeln!(aloud, "{case} judged nothing: {why}").expect("said aloud");
    }
}

/// Has the round the links of `places`' node share be past its end.
fn round_spent(places: &Places) {
    spend_round(places);
}

/// How long a round lasts at the most.
fn round_lasts() -> Duration {
    judged::ROUND
}

/// As [`look`], by the link with the machine `by`, for a judging
/// that was asked at `wanted` and has waited its turn since.
fn waited_look(
    places: &Places,
    by: &str,
    wanted: std::time::Instant,
    asked: &[(&str, &str)],
) -> Vec<bool> {
    let pair = |(machine, quest): &(&str, &str)| ((*machine).to_owned(), (*quest).to_owned());
    let asked: Vec<(String, String)> = asked.iter().map(pair).collect();
    judged::judged_since(places, &asked.iter().collect::<Vec<_>>(), by, true, wanted)
}

// KP0L6A eb2e9250, 8 December 2026: a node with 73 links judged for
// each, at every tenth of its looks, with nothing read kept from
// the link before it: every machine's marks, and the ledger and
// README of nearly every quest given, were read 73 times in ten
// seconds, an eighth of what the node's cores did. What one link's
// judging reads is shared by each other link that judges in the
// same round, and by none past it: the round ends as a link that
// judged in it judges again, and with its time.
#[test]
fn links_that_judge_in_one_round_read_each_quest_and_mark_once_for_them_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let twice = |made: &[String]| {
        let mut once = made.to_vec();
        once.sort();
        once.dedup();
        made.len() - once.len()
    };
    counted::reads();
    counted::marks();
    let began = std::time::Instant::now();
    let first = round_look(&places, "tern", &[("osprey", DEEPER), ("tern", DEEPER)]);
    let second = round_look(
        &places,
        "wren",
        &[("tern", UNDER), ("wren", DEEPER), ("osprey", UNDER)],
    );
    assert_eq!(
        (first, second),
        (vec![false, true], vec![true, false, false]),
        "each link's are judged as they would be alone"
    );
    let (reads, marks) = (counted::reads(), counted::marks());
    assert!(
        !reads.is_empty() && !marks.is_empty(),
        "the walks note what they read: {reads:?} {marks:?}"
    );
    let asked = [("tern", DEEPER)];
    round_look(&places, "gull", &asked);
    let third = counted::reads();
    // A round ends with its time on this machine's clock: where
    // the three looks took longer than one lasts, as a machine
    // that stalls can make them, one ended among them and this
    // run can't tell what they shared.
    if began.elapsed() < round_lasts() {
        assert_eq!(
            (twice(&reads), twice(&marks)),
            (0, 0),
            "two links that judge in one round read nothing twice: {reads:?} {marks:?}"
        );
        assert!(
            third.is_empty(),
            "nor does a third, for a quest the round read: {third:?}"
        );
    }
    round_look(&places, "tern", &asked);
    assert!(
        !counted::reads().is_empty(),
        "a link that judged in the round begins the next, and reads anew"
    );
    round_spent(&places);
    round_look(&places, "gull", &asked);
    assert!(
        !counted::reads().is_empty(),
        "a link that judges past a round's time reads anew"
    );
    look(&places, &asked);
    assert!(
        !counted::reads().is_empty(),
        "and so does one that judges afresh, within a round or not"
    );
}

// A node's links judge one at a time, so at its start, or as one
// quest is given to many rooms, each link's first judging, asked
// afresh, would wait for every one before it to read everything
// again: council 000122 reckoned ten seconds and more of links
// that hear nothing where it was one. A judging that was asked
// before a round began judges in it, afresh or not and however
// long it waited: all that round read, it read after that judging
// was asked, so none of it is older than its own read would be.
#[test]
fn a_judging_that_waited_since_before_a_round_began_judges_in_it_though_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let asked = [("osprey", DEEPER), ("tern", DEEPER)];
    counted::reads();
    let wanted = std::time::Instant::now();
    let first = look(&places, &asked);
    assert!(!counted::reads().is_empty(), "the first reads");
    let second = waited_look(&places, "wren", wanted, &asked);
    assert_eq!(first, second, "each is judged as the other");
    let again = counted::reads();
    assert!(
        again.is_empty(),
        "one asked afresh before the round began read again: {again:?}"
    );
    waited_look(&places, "gull", std::time::Instant::now(), &asked);
    assert!(
        !counted::reads().is_empty(),
        "one asked afresh after the round began judges by nothing it read"
    );
}

#[test]
fn a_look_over_many_machines_reads_each_quest_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    counted::reads();
    let reached = look(
        &places,
        &[
            ("osprey", DEEPER),
            ("tern", DEEPER),
            ("osprey", UNDER),
            ("tern", UNDER),
            ("wren", DEEPER),
        ],
    );
    assert_eq!(
        reached,
        [false, true, false, true, false],
        "tern, given the quest above them, reaches both, and no other machine does"
    );
    let made = counted::reads();
    let mut once = made.clone();
    once.sort();
    once.dedup();
    assert!(!made.is_empty(), "the walk notes what it reads");
    assert_eq!(
        made.len(),
        once.len(),
        "nothing of a quest is read twice a look, however many machines are judged by it: \
         {made:?}"
    );
}

// What a look judged stands with the share for the looks that
// follow, and the look may read a mark once for all it judges. An
// end's own ask never rides on either: a gift taken back after a
// look judged it given is refused by the very next ask, and so is
// what hangs under it.
#[test]
fn a_gift_taken_back_after_a_look_judged_it_is_refused_by_the_ask_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    assert_eq!(
        look(&places, &[("tern", GIVEN), ("tern", DEEPER)]),
        [true, true],
        "a look judges tern to reach the quest it was given and one under it"
    );
    places.take_back("tern", GIVEN).expect("taken back");
    assert!(
        !reaches(&places, "tern", GIVEN) && !reaches(&places, "tern", DEEPER),
        "and the ask made next, the gift taken back, is refused both"
    );
    assert_eq!(
        look(&places, &[("tern", GIVEN), ("tern", DEEPER)]),
        [false, false],
        "as the next look judges them"
    );
}

// Marks that can be looked at one by one and not listed, as a folder
// that may be searched and not read leaves them, are judged as they
// stand: a look that lists a machine's marks asks each where it
// can't.
#[test]
fn a_look_judges_by_marks_it_cant_list_as_each_stands() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let marks = dir.path().join("state/given/tern");
    assert!(
        marks.join(GIVEN).exists(),
        "tern's marks are where the test reads them"
    );
    let moded = |bits: u32| std::fs::set_permissions(&marks, std::fs::Permissions::from_mode(bits));
    moded(0o300).expect("searched and not read");
    let case = a_look_judges_by_marks_it_cant_list_as_each_stands;
    says_where_it_lists(case, &marks);
    let judged = look(
        &places,
        &[("tern", GIVEN), ("tern", DEEPER), ("tern", SIBLING)],
    );
    moded(0o700).expect("as it was");
    assert_eq!(
        judged,
        [true, true, false],
        "tern reaches what its marks give it, listed or not"
    );
}

// 7 December 2026: one look of a node with 75 machines' marks asked
// the disk for the same marks afresh for each pair it judged:
// whether the machine was given the quest, twice,
// and of each quest up the chain whether its share was stopped and
// whether a worker began it.
#[test]
fn a_look_asks_the_disk_for_each_mark_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    counted::marks();
    let reached = look(
        &places,
        &[
            ("osprey", DEEPER),
            ("wren", DEEPER),
            ("gull", DEEPER),
            ("tern", DEEPER),
            ("osprey", UNDER),
            ("wren", UNDER),
            ("tern", UNDER),
        ],
    );
    assert_eq!(
        reached,
        [false, false, false, true, false, false, true],
        "tern, given the quest above them, reaches both, and no other machine does"
    );
    let made = counted::marks();
    let mut once = made.clone();
    once.sort();
    once.dedup();
    assert!(!made.is_empty(), "the walk notes each mark it asks for");
    assert_eq!(
        made.len(),
        once.len(),
        "no mark is asked of the disk twice a look, however many pairs are judged: {made:?}"
    );
    let ungiven = |mark: &&String| {
        ["osprey", "wren", "gull"]
            .iter()
            .any(|machine| mark.starts_with(&format!("given {machine} ")))
    };
    assert_eq!(
        made.iter().filter(ungiven).count(),
        0,
        "nor is a mark asked for that a machine's own marks don't name: {made:?}"
    );
}

// A round's judging and an end's own ask each look at the marks of
// the quests workers began, the round's for every link of its node.
// This holds the two to one answer where a mark stands, where none
// does and where one can't be looked at, through a change to how a
// round reads those marks.
#[test]
fn a_round_reads_a_quest_as_begun_or_not_as_an_ends_own_ask_does() {
    use crate::share::exchange::Begun;
    use std::os::unix::fs::{PermissionsExt, symlink};
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let begun = places.state.join("begun");
    let judged = |why: &str, wanted: [bool; 4]| {
        let asked = [GIVEN, UNDER, DEEPER, NAMES];
        let own = asked.map(|quest| reaches(&places, "tern", quest));
        let round = look(&places, &asked.map(|quest| ("tern", quest)));
        assert_eq!(round, own, "{why}: a round answers as an ask of its own");
        assert_eq!(own, wanted, "{why}");
    };

    assert!(
        matches!(places.begin_for("tern", BEGUN), Ok(Begun::Taken)),
        "tern begins the quest here: its mark, then its gift"
    );
    quest(&places, BEGUN, Some(GIVEN));
    quest(&places, NAMES, Some(BEGUN));
    let stands = [true, true, true, false];
    judged("a quest tern began anchors nothing that names it", stands);

    // Marks of other quests, and a file among the workers' folders.
    std::fs::create_dir_all(begun.join("osprey")).expect("a worker's marks");
    std::fs::write(begun.join("osprey").join(STRANGER), "").expect("a mark of another quest");
    std::fs::write(begun.join("stray"), "").expect("a file that is no worker's folder");
    judged("marks of other quests are none of these", stands);

    // A mark no account opens, a link to itself, reads as a mark.
    let unread = [true, false, false, false];
    let mark = begun.join("osprey").join(UNDER);
    symlink(UNDER, &mark).expect("a mark linked to itself");
    judged("a mark that can't be looked at anchors nothing", unread);
    std::fs::create_dir_all(begun.join("kestrel")).expect("another worker's marks");
    std::fs::write(begun.join("kestrel").join(UNDER), "").expect("a mark that reads");
    judged("a mark that reads beside one unread is a mark", unread);
    std::fs::remove_file(&mark).expect("the link taken away");
    std::fs::remove_file(begun.join("kestrel").join(UNDER)).expect("and the mark");
    judged("every mark reads again", stands);

    // A name that hangs from nothing is no mark, though it is there
    // to be listed.
    symlink("nowhere", &mark).expect("a mark linked to nothing");
    judged("a mark linked to nothing is none", stands);
    std::fs::remove_file(&mark).expect("that link taken away");

    // A worker's folder that may be searched and not read: its marks
    // are asked for one by one, and each is as it stands.
    let folder = begun.join("osprey");
    let bits = std::fs::Permissions::from_mode;
    std::fs::set_permissions(&folder, bits(0o300)).expect("searched and not read");
    let case = a_round_reads_a_quest_as_begun_or_not_as_an_ends_own_ask_does;
    says_where_it_lists(case, &folder);
    judged("a folder that can't be listed holds none of these", stands);
    std::fs::write(&mark, "").expect("a mark in the folder that can't be listed");
    judged("and a mark in it is a mark", unread);
    std::fs::set_permissions(&folder, bits(0o700)).expect("as it was");
    std::fs::remove_file(&mark).expect("the mark taken away");

    // A worker's folder that can't be looked into, then a file where
    // every worker's folder is kept.
    std::fs::remove_dir_all(begun.join("osprey")).expect("a worker's marks taken away");
    symlink("osprey", begun.join("osprey")).expect("a worker's folder linked to itself");
    judged("a folder of marks that can't be listed is a mark", unread);
    std::fs::remove_dir_all(&begun).expect("the marks taken away");
    std::fs::write(&begun, "").expect("a file in their place");
    judged("marks that can't be listed at all are a mark", unread);
}

// A worker's mark of a quest it begins is written before its gift
// of the quest, and the walk leans on that order: a gift found with
// no mark anchors what names the quest. A link reads a worker's
// gifts as it first asks of that worker in a round, which may be
// after another link's judging asked whether workers began the
// quests it walked. The quest is judged by its mark all the same.
#[test]
fn a_quest_a_worker_begins_inside_a_round_anchors_nothing_to_a_link_that_judges_after() {
    use crate::share::exchange::Begun;
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let apart = places.begun_beside("gull", STRANGER);
    apart.expect("a mark of gull's, of a quest apart, before the round");
    let began = std::time::Instant::now();
    assert_eq!(
        round_look(&places, "kestrel", &[("tern", UNDER)]),
        [true],
        "a round's first judging asks whether a worker began the quests it walks"
    );
    assert!(
        matches!(places.begin_for("gull", BEGUN), Ok(Begun::Taken)),
        "gull begins the quest inside the round: its mark, then its gift"
    );
    quest(&places, BEGUN, None);
    quest(&places, NAMES, Some(BEGUN));
    assert_eq!(
        waited_look(&places, "osprey", began, &[("gull", NAMES)]),
        [false],
        "a quest gull began since anchors nothing that names it, in the same round"
    );
}

// K205V7's read of home's node at rest on 16 December 2026, with 35
// links: the workers' folders of the quests they began were listed
// 6,679 times a minute, once for each quest a round's judging asked
// of, and each worker's folder was asked for that quest's mark.
#[test]
fn a_round_lists_the_marks_of_quests_workers_began_once_whatever_it_judges() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let apart = places.begun_beside("osprey", STRANGER);
    apart.expect("a worker's mark of a quest apart");
    counted::marks();
    let reached = look(
        &places,
        &[
            ("osprey", DEEPER),
            ("tern", DEEPER),
            ("tern", UNDER),
            ("wren", UNDER),
        ],
    );
    assert_eq!(
        reached,
        [false, true, true, false],
        "each reaches as it would with the marks asked for quest by quest"
    );
    let begun = |mark: &String| mark.starts_with("begun ");
    let begun: Vec<String> = counted::marks().into_iter().filter(begun).collect();
    assert_eq!(
        begun,
        ["begun listed"],
        "the workers' marks are listed once for all four the round judged"
    );
}

// What one link's judging read of the workers' marks, each other
// link of its node judges by in the same round: a quest no worker's
// marks named as the round listed them is asked of the disk no more,
// and a mark written since is read by the round that follows.
#[test]
fn links_of_one_round_judge_by_the_marks_of_quests_begun_as_the_round_listed_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let apart = places.begun_beside("osprey", STRANGER);
    apart.expect("a worker's mark of a quest apart");
    let began = std::time::Instant::now();
    assert_eq!(
        round_look(&places, "kestrel", &[("tern", UNDER)]),
        [true],
        "tern reaches the quest under the one it was given"
    );
    let since = places.begun_beside("osprey", DEEPER);
    since.expect("a worker's mark of the quest under that, written since");
    // Asked since before the round began, the second judges in it
    // however long this machine took between the two.
    assert_eq!(
        waited_look(&places, "osprey", began, &[("tern", DEEPER)]),
        [true],
        "a link judging in the same round judges by the marks the round listed"
    );
    round_spent(&places);
    assert_eq!(
        round_look(&places, "kestrel", &[("tern", DEEPER)]),
        [false],
        "the round after reads the mark: a quest a worker began is no gift's to reach"
    );
}

// The same order held against what a round keeps of each quest it
// asked of: a quest asked of before a worker began it was read as
// begun by none, and the round kept that answer past the mark.
#[test]
fn a_quest_begun_after_a_round_asked_of_it_anchors_nothing_to_a_link_that_judges_after() {
    use crate::share::exchange::Begun;
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let began = std::time::Instant::now();
    assert_eq!(
        round_look(&places, "kestrel", &[("tern", BEGUN)]),
        [false],
        "a round's first judging asks of a quest nobody began yet"
    );
    assert!(
        matches!(places.begin_for("gull", BEGUN), Ok(Begun::Taken)),
        "gull begins the quest inside the round: its mark, then its gift"
    );
    quest(&places, BEGUN, None);
    quest(&places, NAMES, Some(BEGUN));
    assert_eq!(
        waited_look(&places, "osprey", began, &[("gull", NAMES)]),
        [false],
        "the quest gull began since anchors nothing that names it, in the same round"
    );
}

/// The reads noted since last asked, in order, so two lists of them
/// can be held against each other.
fn noted() -> Vec<String> {
    let mut made = counted::reads();
    made.sort();
    made
}

// Every read a look makes is one it notes: a walk that read past
// what the look keeps would read a quest over for each machine again
// and note none of it, so the notes are held to the reads these two
// asks need and no fewer. Tern's ask walks from the quest to the one
// it was given; osprey's, given none of them, walks on to the top.
#[test]
fn a_look_notes_every_read_it_makes_of_a_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    counted::reads();
    assert_eq!(
        look(&places, &[("tern", DEEPER), ("osprey", DEEPER)]),
        [true, false]
    );
    let of = |what: &str, quests: &[&str]| -> Vec<String> {
        (quests.iter().map(|id| format!("{what} {id}"))).collect()
    };
    let mut needed = of("ledger", &[DEEPER, UNDER, GIVEN, ABOVE, TOP]);
    needed.extend(of("readme", &[DEEPER, UNDER, GIVEN, ABOVE, TOP]));
    needed.extend(of("home", &[DEEPER, UNDER]));
    needed.sort();
    assert_eq!(
        noted(),
        needed,
        "each ledger weighed, each README up the chain and each quest between asked whether \
         it is kept home: once each, and each of them"
    );
}

// What is read is let go with the look: the next reads the quests as
// they then stand, a README rewritten among them, and a mark that
// differs by machine is never kept past it.
#[test]
fn a_look_reads_the_quests_as_they_stand_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let asked = [("tern", DEEPER), ("osprey", DEEPER)];
    // Whether a quest keeps its documents home is read of a README
    // that stood a while only once, so it is held to neither look.
    let read = || -> Vec<String> {
        let mark = |read: &String| read.starts_with("home ");
        noted().into_iter().filter(|read| !mark(read)).collect()
    };
    counted::reads();
    assert_eq!(look(&places, &asked), [true, false]);
    let first = read();
    assert_eq!(look(&places, &asked), [true, false]);
    assert_eq!(
        read(),
        first,
        "the next look reads each quest anew, nothing kept from the last"
    );
    quest(&places, UNDER, None);
    assert_eq!(
        look(&places, &asked),
        [false, false],
        "a README that names no hypha above any more is read so at the next look"
    );
    quest(&places, UNDER, Some(GIVEN));
    places.give("osprey", GIVEN).expect("given to osprey");
    assert_eq!(
        look(&places, &asked),
        [true, true],
        "and a machine given the quest since reaches what hangs under it"
    );
}

// A node at rest read every quest's README whole at each round its
// links judged in, to say of its mark what it said the round
// before. What a README says of keeping its documents home stands
// by the file's stamp once the file has stood a moment, so the
// looks after open it no more; one written since is read at the
// next look, and it alone.
#[test]
fn a_readme_that_stands_as_it_stood_is_read_for_its_mark_by_no_later_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let asked = [("tern", DEEPER), ("osprey", DEEPER)];
    let marks_read = || -> Vec<String> {
        let mark = |read: &String| read.starts_with("home ");
        noted().into_iter().filter(mark).collect()
    };
    counted::reads();
    let ends = std::time::Instant::now() + Duration::from_secs(60);
    let mut read = vec!["no look made".to_owned()];
    while !read.is_empty() && std::time::Instant::now() < ends {
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(
            look(&places, &asked),
            [true, false],
            "each look judges as the first did"
        );
        read = marks_read();
    }
    assert!(
        read.is_empty(),
        "a README nothing wrote since it was made is still read for its mark: {read:?}"
    );
    std::fs::write(
        places.record(UNDER).join("README.md"),
        format!("---\nparent: {GIVEN}\ndocuments: home\n---\n"),
    )
    .expect("its README written");
    assert_eq!(
        look(&places, &asked),
        [false, false],
        "a README marked since is read at the next look, and keeps home what is under it"
    );
    assert_eq!(
        marks_read(),
        [format!("home {UNDER}")],
        "and it alone is read for its mark"
    );
}

// What a look keeps differs by quest, so one kept under the wrong
// quest, or answered for the wrong pair, shows: a quest kept home
// between, one shared only as a quest above, one given to another
// machine. Each pair is answered as it is asked alone, in the order
// asked.
#[test]
fn a_look_answers_each_pair_as_it_is_answered_alone() {
    const HOME: &str = "QEST-20261116-HOME01";
    const BELOW: &str = "QEST-20261116-BELOW1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    std::fs::create_dir_all(places.record(HOME)).expect("the quest made");
    std::fs::write(
        places.record(HOME).join("README.md"),
        format!("---\nparent: {GIVEN}\ndocuments: home\n---\n"),
    )
    .expect("its README written");
    quest(&places, BELOW, Some(HOME));
    let asked = [
        ("osprey", BELOW),
        ("tern", BELOW),
        ("tern", HOME),
        ("tern", DEEPER),
        ("osprey", DEEPER),
        ("osprey", OSPREYS),
        ("tern", OSPREYS),
        ("tern", GIVEN),
        ("tern", UNDER),
        ("tern", ABOVE),
        ("tern", SIBLING),
        ("wren", GIVEN),
        ("tern", STRANGER),
    ];
    let alone: Vec<bool> = (asked.iter())
        .map(|(machine, quest)| reaches(&places, machine, quest))
        .collect();
    assert_eq!(
        look(&places, &asked),
        alone,
        "one look answers each pair as that pair is answered asked alone"
    );
    assert_eq!(
        alone,
        [
            false, false, false, true, false, true, false, true, true, false, false, false, false
        ],
        "tern reaches the quest it was given and those under it that no quest kept home \
         stands between, osprey its own, and nobody a quest above or beside"
    );
}

// A README that can't be read is read once a look too, and what the
// look keeps of it answers each pair that meets it as the read did:
// none reaches past it. It is kept no longer than the look, so the
// quest is reached again at the look after its README is mended.
#[test]
fn a_read_that_fails_answers_each_pair_that_meets_it_alike() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let readme = places.record(UNDER).join("README.md");
    std::fs::remove_file(&readme).expect("its README taken away");
    std::fs::create_dir(&readme).expect("a folder where its README was");
    let asked = [("tern", DEEPER), ("osprey", DEEPER), ("tern", DEEPER)];
    counted::reads();
    assert_eq!(
        look(&places, &asked),
        [false, false, false],
        "nothing is reached past a README that can't be read, whichever pair meets it"
    );
    let unread = format!("readme {UNDER}");
    assert_eq!(
        (noted().iter().filter(|read| **read == unread)).count(),
        1,
        "and it is read once for them all"
    );
    std::fs::remove_dir(&readme).expect("the folder taken away");
    quest(&places, UNDER, Some(GIVEN));
    assert_eq!(
        look(&places, &asked),
        [true, false, true],
        "the look after its README is mended reads it anew"
    );
}
