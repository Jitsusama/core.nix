//! A file of a quest's record that a worker given the quest to
//! write removes, where a session of the quest lives on it. The
//! machine that gave the quest takes the removal of a file that
//! only workers given the quest ever changed, removed as the giver
//! holds it, and keeps the copy in its node's own folder; so the
//! file is laid on no machine the session moves to after. A file
//! the giver or another of the person's machines changed, the
//! README, one the giver's copy of has moved on from, and one
//! removed where no session of the quest lives all stay, which the
//! log says once a link a quest.

use super::*;

const MADE: &str = "attachments/made.md";
const DRAFT: &str = "a draft the session wrote\n";

/// The quest, as what a link is told its other end's machine holds
/// a living session of.
fn living() -> BTreeSet<String> {
    BTreeSet::from([QUEST.to_owned()])
}

/// skiff and tern, lent the quest to write, a session of it living
/// on tern, each holding [`DRAFT`] as [`MADE`], which tern wrote,
/// with each one's end of their link.
fn both_holding_what_tern_made() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
    near.living_there(living());
    tern.write(MADE, DRAFT);
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some(DRAFT),
        "wanted skiff holding what tern made before anything is removed"
    );
    (skiff, tern, near, far)
}

/// Removes `path` of the quest's record on `machine`, as a session
/// there does.
fn remove(machine: &Machine, path: &str) {
    let at = machine.places.quests.join(QUEST).join(path);
    fs::remove_file(at).expect("the file removed");
}

/// The copies skiff's node keeps of `path` in its own folder of
/// what went at another machine's word, each with its text, the
/// first kept first.
fn kept_of(skiff: &Machine, path: &str) -> Vec<(PathBuf, String)> {
    let lots = skiff.places.state.join("before-share/deleted").join(QUEST);
    let Ok(lots) = fs::read_dir(lots) else {
        return Vec::new();
    };
    let mut kept: Vec<PathBuf> = lots
        .map(|lot| lot.expect("a lot").path().join("record").join(path))
        .filter(|at| at.is_file())
        .collect();
    kept.sort();
    let read = |at: PathBuf| {
        let text = fs::read_to_string(&at).expect("a kept copy read");
        (at, text)
    };
    kept.into_iter().map(read).collect()
}

/// The log's line that skiff let [`MADE`] go at tern's removal,
/// keeping it under the lot `at` lies in.
fn removed_line(at: &Path) -> String {
    let lot = at.ancestors().nth(3).expect("a kept copy lies in a lot");
    format!(
        "removed 1 file of {QUEST} here, under \"record/attachments\", as tern, a worker \
         given it to write, removed it where a session of the hypha lives and only workers \
         given the hypha ever changed it; it is kept under {}",
        lot.display()
    )
}

/// The log's line that `key` stays on skiff though tern removed it.
fn stays_line(key: &str) -> String {
    format!(
        "left {key} of {QUEST} here though tern, a worker given it to write, removed it \
         there: a worker's removal is taken only of a file of the record, its README \
         apart, that only workers given the hypha ever changed, removed as this machine \
         holds it, where a session of the hypha lives; said once on this link of this hypha"
    )
}

// A session on a worker wrote a file into its quest's record and
// later took it out. Were the machine that gave the quest to keep
// its copy, it would lay it on the machine the session next moves
// to, and the session would find back what it had removed.
#[test]
fn a_file_only_a_worker_wrote_goes_from_its_giver_as_that_worker_removes_it() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(MADE), tern.read(MADE)),
        (None, None),
        "wanted the file tern made and removed gone from skiff, and not laid on tern again"
    );
    let kept = kept_of(&skiff, MADE);
    let [(at, text)] = kept.as_slice() else {
        panic!("wanted one copy kept of the file that went, not {kept:?}");
    };
    assert_eq!(text, DRAFT, "wanted the kept copy holding the file's text");
    assert!(
        !at.starts_with(&skiff.places.quests),
        "wanted the copy kept outside the quest's record, not at {}",
        at.display()
    );
    assert_eq!(
        crate::lines::said_holding("removed it where"),
        [removed_line(at)],
        "wanted the log told once what went and where it is kept, in these words"
    );
}

// The removal follows the session, not the machine it wrote on: a
// file written on one worker is removed on the worker its session
// was carried to, and the worker left takes the removal from the
// machine that gave the quest to both.
#[test]
fn a_removal_is_taken_from_the_worker_a_session_moved_to() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    let kestrel = Machine::new("kestrel");
    let given = skiff.places.give_to_write("kestrel", QUEST);
    given.expect("the quest given to kestrel to write");
    let mut near_kestrel = skiff.exchange(&kestrel).for_worker();
    let mut far_kestrel = kestrel.exchange(&skiff);
    talked_out(&mut near_kestrel, &mut far_kestrel);
    assert_eq!(
        kestrel.read(MADE).as_deref(),
        Some(DRAFT),
        "wanted kestrel holding what tern made before it is removed there"
    );
    near.living_there(BTreeSet::new());
    near_kestrel.living_there(living());
    remove(&kestrel, MADE);
    talked_out(&mut near_kestrel, &mut far_kestrel);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(MADE), tern.read(MADE), kestrel.read(MADE)),
        (None, None, None),
        "wanted the file gone from skiff at kestrel's removal, and from tern at skiff's \
         word, laid on neither worker again"
    );
}

// A file a worker wrote again and again is still only workers'
// writing: the giver's own count of it moves at each taking, and
// its ledger keeps which count the last taking left.
#[test]
fn a_file_a_worker_wrote_twice_goes_as_that_worker_removes_it() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    for text in ["a second draft\n", "a third draft\n"] {
        tern.write(MADE, text);
        talked_out(&mut near, &mut far);
    }
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some("a third draft\n"),
        "wanted skiff holding what tern wrote last before it is removed"
    );
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    let texts: Vec<String> = (kept_of(&skiff, MADE).into_iter())
        .map(|(_, text)| text)
        .collect();
    assert_eq!(
        (skiff.read(MADE), texts),
        (None, vec!["a third draft\n".to_owned()]),
        "wanted the file gone from skiff and its last text kept"
    );
}

// What a worker writes at the name of a file it removed is a file
// written anew: taken as the file, with no copy beside, and what was
// kept of the one removed stays kept.
#[test]
fn a_file_written_again_where_one_was_removed_is_taken_as_the_file() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    tern.write(MADE, "written anew\n");
    talked_out(&mut near, &mut far);
    let texts: Vec<String> = (kept_of(&skiff, MADE).into_iter())
        .map(|(_, text)| text)
        .collect();
    assert_eq!(
        (skiff.read(MADE).as_deref(), texts),
        (Some("written anew\n"), vec![DRAFT.to_owned()]),
        "wanted what tern wrote anew on skiff as the file, and the text removed kept"
    );
    assert!(
        none_beside(&skiff, MADE, "tern"),
        "wanted no copy of tern's laid beside the file on skiff"
    );
}

// A removal the giver took goes on as any deletion does: another of
// the person's machines that shares the quest with the giver holds
// the file no longer either.
#[test]
fn a_removal_taken_reaches_another_machine_that_shares_the_quest() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    let osprey = Machine::new("osprey");
    talked_out(&mut skiff.exchange(&osprey), &mut osprey.exchange(&skiff));
    assert_eq!(
        osprey.read(MADE).as_deref(),
        Some(DRAFT),
        "wanted osprey holding what tern made before it is removed"
    );
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    talked_out(&mut skiff.exchange(&osprey), &mut osprey.exchange(&skiff));
    assert_eq!(
        (skiff.read(MADE), osprey.read(MADE)),
        (None, None),
        "wanted the file tern removed gone from skiff, and from osprey at skiff's word"
    );
}

// A removal taken is judged once. Where the giver wrote the file
// anew since, the worker's word of the one it removed, said again
// over a link made anew, is of a deletion the giver's copy has seen:
// nothing goes and nothing is said.
#[test]
fn a_removal_taken_is_judged_no_more_once_the_giver_wrote_the_file_anew() {
    const ANEW: &str = "skiff's own, written anew\n";
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(MADE),
        None,
        "wanted tern's removal taken on skiff before skiff writes the file anew"
    );
    skiff.write(MADE, ANEW);
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    near.living_there(living());
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(MADE).as_deref(), tern.read(MADE).as_deref()),
        (Some(ANEW), Some(ANEW)),
        "wanted what skiff wrote anew standing on skiff and laid on tern"
    );
    assert_eq!(
        crate::lines::said_holding("though tern"),
        Vec::<String>::new(),
        "wanted nothing said of a removal skiff took before it wrote the file anew"
    );
}

/// What stays on skiff of `key`, a file of the record that tern
/// removed, with what the log said of it: the quest as `made`
/// leaves it, tern's removal, and the two talked out.
fn left_after(
    key: &str,
    made: impl FnOnce() -> (Machine, Machine, Exchange, Exchange),
) -> (Option<String>, Vec<String>) {
    let (skiff, tern, mut near, mut far) = made();
    let path = key.strip_prefix("record/").expect("a file of the record");
    remove(&tern, path);
    talked_out(&mut near, &mut far);
    (skiff.read(path), crate::lines::said_holding("though tern"))
}

// What stays is said once on a link of a quest, of the first file
// that stays: a second the worker removes later stays unsaid.
#[test]
fn a_second_file_that_stays_on_a_link_is_said_no_more() {
    const NOTES: &str = "attachments/notes.md";
    const PLAN: &str = "attachments/plan.md";
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    skiff.write(NOTES, "skiff's notes\n");
    skiff.write(PLAN, "skiff's plan\n");
    talked_out(&mut near, &mut far);
    for path in [NOTES, PLAN] {
        remove(&tern, path);
        talked_out(&mut near, &mut far);
    }
    assert_eq!(
        (
            skiff.read(NOTES).as_deref(),
            skiff.read(PLAN).as_deref(),
            crate::lines::said_holding("though tern")
        ),
        (
            Some("skiff's notes\n"),
            Some("skiff's plan\n"),
            vec![stays_line(&format!("record/{NOTES}"))]
        ),
        "wanted both files skiff wrote standing on skiff, and the log told of the first alone"
    );
}

// A worker's removal takes nothing the giver wrote: a file made on
// the machine that gave the quest.
#[test]
fn a_file_the_giver_wrote_stays_though_a_worker_removes_it() {
    const NOTES: &str = "attachments/notes.md";
    let wrote = || {
        let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
        skiff.write(NOTES, "skiff's notes\n");
        talked_out(&mut near, &mut far);
        assert!(
            tern.read(NOTES).is_some(),
            "wanted tern holding skiff's notes"
        );
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{NOTES}"), wrote),
        (
            Some("skiff's notes\n".to_owned()),
            vec![stays_line(&format!("record/{NOTES}"))]
        ),
        "wanted the file skiff wrote standing on skiff, and the log told once"
    );
}

// Nor one a worker made that the giver changed since.
#[test]
fn a_file_the_giver_changed_stays_though_a_worker_removes_it() {
    let changed = || {
        let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
        skiff.write(MADE, "skiff's change\n");
        talked_out(&mut near, &mut far);
        assert_eq!(
            tern.read(MADE).as_deref(),
            Some("skiff's change\n"),
            "wanted tern holding skiff's change before it removes the file"
        );
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{MADE}"), changed),
        (
            Some("skiff's change\n".to_owned()),
            vec![stays_line(&format!("record/{MADE}"))]
        ),
        "wanted the file skiff changed standing on skiff, and the log told once"
    );
}

// Nor one the giver made that a worker changed since: the giver's
// taking of the worker's copy leaves the file one the giver wrote.
#[test]
fn a_file_the_giver_made_stays_though_the_worker_that_changed_it_removes_it() {
    const NOTES: &str = "attachments/notes.md";
    let changed = || {
        let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
        skiff.write(NOTES, "skiff's notes\n");
        talked_out(&mut near, &mut far);
        tern.write(NOTES, "tern's change\n");
        talked_out(&mut near, &mut far);
        assert_eq!(
            skiff.read(NOTES).as_deref(),
            Some("tern's change\n"),
            "wanted skiff holding tern's change to the notes skiff made"
        );
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{NOTES}"), changed),
        (
            Some("tern's change\n".to_owned()),
            vec![stays_line(&format!("record/{NOTES}"))]
        ),
        "wanted the file skiff made standing on skiff, and the log told once"
    );
}

// Nor anything another of the person's machines wrote: a file a
// worker made that osprey, sharing the quest with skiff, changed.
#[test]
fn a_file_another_machine_changed_stays_though_a_worker_removes_it() {
    let changed = || {
        let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
        let osprey = Machine::new("osprey");
        talked_out(&mut skiff.exchange(&osprey), &mut osprey.exchange(&skiff));
        osprey.write(MADE, "osprey's change\n");
        talked_out(&mut skiff.exchange(&osprey), &mut osprey.exchange(&skiff));
        talked_out(&mut near, &mut far);
        assert_eq!(
            (skiff.read(MADE).as_deref(), tern.read(MADE).as_deref()),
            (Some("osprey's change\n"), Some("osprey's change\n")),
            "wanted skiff and tern holding osprey's change before tern removes the file"
        );
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{MADE}"), changed),
        (
            Some("osprey's change\n".to_owned()),
            vec![stays_line(&format!("record/{MADE}"))]
        ),
        "wanted the file osprey changed standing on skiff, and the log told once"
    );
}

// The README is never a worker's to remove, whoever wrote it.
#[test]
fn a_readme_stays_though_a_worker_removes_it() {
    assert_eq!(
        left_after("record/README.md", both_holding_what_tern_made),
        (
            Some("# A Quest\n".to_owned()),
            vec![stays_line("record/README.md")]
        ),
        "wanted the README standing on skiff, and the log told once"
    );
}

// Not even the README of a quest the worker began, which only that
// worker ever wrote.
#[test]
fn a_readme_stays_though_the_worker_that_made_it_removes_it() {
    const BEGAN: &str = "QEST-20261015-TERNQS";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&tern, BEGAN, "# Begun there\n");
    let mut near = skiff.exchange(&tern).for_worker();
    let mut far = tern.exchange(&skiff);
    near.living_there(BTreeSet::from([BEGAN.to_owned()]));
    talked_out(&mut near, &mut far);
    assert_eq!(
        readme(&skiff, BEGAN).as_deref(),
        Some("# Begun there\n"),
        "wanted skiff holding the README of the quest tern began"
    );
    let at = tern.places.quests.join(BEGAN).join("README.md");
    fs::remove_file(at).expect("the README removed");
    talked_out(&mut near, &mut far);
    let stays = stays_line("record/README.md").replace(QUEST, BEGAN);
    assert_eq!(
        (
            readme(&skiff, BEGAN),
            crate::lines::said_holding("though tern")
        ),
        (Some("# Begun there\n".to_owned()), vec![stays]),
        "wanted the README tern made standing on skiff, and the log told once"
    );
}

// Nothing goes at the word of a machine no session of the quest
// lives on: what takes a file away there is no work on the quest.
#[test]
fn a_file_removed_where_no_session_lives_stays() {
    let unlived = || {
        let (skiff, tern, mut near, far) = both_holding_what_tern_made();
        near.living_there(BTreeSet::new());
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{MADE}"), unlived),
        (
            Some(DRAFT.to_owned()),
            vec![stays_line(&format!("record/{MADE}"))]
        ),
        "wanted the file standing on skiff where no session of the quest lives on tern, \
         and the log told once"
    );
}

// A removal is of the copy the worker held. Where the giver's has
// moved on since, as another worker given the quest wrote it again,
// the one removed is not the one the giver holds, and that stands.
#[test]
fn a_file_the_giver_holds_otherwise_than_the_worker_removed_it_stays() {
    let moved_on = || {
        let (skiff, tern, near, far) = both_holding_what_tern_made();
        let kestrel = Machine::new("kestrel");
        let given = skiff.places.give_to_write("kestrel", QUEST);
        given.expect("the quest given to kestrel to write");
        let mut near_kestrel = skiff.exchange(&kestrel).for_worker();
        let mut far_kestrel = kestrel.exchange(&skiff);
        talked_out(&mut near_kestrel, &mut far_kestrel);
        kestrel.write(MADE, "kestrel's draft\n");
        talked_out(&mut near_kestrel, &mut far_kestrel);
        assert_eq!(
            (skiff.read(MADE).as_deref(), tern.read(MADE).as_deref()),
            (Some("kestrel's draft\n"), Some(DRAFT)),
            "wanted skiff holding kestrel's draft and tern the one it made still"
        );
        (skiff, tern, near, far)
    };
    assert_eq!(
        left_after(&format!("record/{MADE}"), moved_on),
        (
            Some("kestrel's draft\n".to_owned()),
            vec![stays_line(&format!("record/{MADE}"))]
        ),
        "wanted what kestrel wrote standing on skiff, and the log told once"
    );
}

// Nothing goes that can't be kept first: the file stays, and the
// log names it and why.
#[test]
fn a_file_that_cant_be_kept_first_stays_and_is_said() {
    let (skiff, tern, mut near, mut far) = both_holding_what_tern_made();
    // A plain file where the folder of what is kept would be.
    let kept_in = skiff.places.state.join("before-share");
    fs::create_dir_all(&kept_in).expect("the folder above it made");
    fs::write(kept_in.join("deleted"), "in the way\n").expect("a file laid in the way");
    remove(&tern, MADE);
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some(DRAFT),
        "wanted skiff's copy standing where it couldn't be kept first"
    );
    let said = crate::lines::said_holding("couldn't be kept first");
    let opens = format!(
        "left record/{MADE} of {QUEST} here though tern, a worker given it to write, \
         removed it there, as it couldn't be kept first: "
    );
    assert!(
        said.len() == 1 && said.iter().all(|line| line.starts_with(&opens)),
        "wanted the log told once which file stays and why, opening {opens:?}: {said:?}"
    );
}
