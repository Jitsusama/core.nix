//! A copy of a ledger shares each part with the ledger it was made
//! of, and a change copies the part it changes alone: the files, the
//! deletions forgotten, and each machine's column of what machines
//! hold. So does the ledger a keep leaves as read, and one read on
//! from a line.

use super::*;

/// A second file of the quest's record.
const PLAN: &str = "record/plans/PLAN-20261216-PARTS1.md";

/// What a machine holds of a file that holds `text`.
fn state(text: &str) -> State {
    holding(text).state()
}

/// A folder of state whose quest's ledger holds two files, a deletion
/// forgotten and what tern and wren each hold of [`NOTES`], kept and
/// then looked at: the folder, its ledgers and the ledger kept as
/// read.
fn kept_in_parts() -> (tempfile::TempDir, Ledgers, Arc<Ledger>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), holding("one"));
        ledger.files.insert(PLAN.to_owned(), holding("a plan"));
        let gone = "record/attachments/gone.md".to_owned();
        ledger.forgotten.insert(gone, Version::default());
        for machine in ["tern", "wren"] {
            let held = BTreeMap::from([(NOTES.to_owned(), state("one"))]);
            ledger.theirs.insert(machine.to_owned(), held.clone());
            ledger.read.insert(machine.to_owned(), held);
        }
    });
    let read = ledgers.look(QUEST).expect("looked");
    (dir, ledgers, read)
}

#[test]
fn a_ledger_held_to_change_shares_every_part_with_the_one_kept_as_read() {
    let (_dir, ledgers, read) = kept_in_parts();
    let held = ledgers.hold(QUEST).expect("held");
    assert_eq!(
        held.ledger, *read,
        "the ledger held is the one kept as read"
    );
    assert!(
        held.ledger.files.same(&read.files),
        "its files are the kept copy's own, copied by nothing"
    );
    assert!(
        held.ledger.forgotten.same(&read.forgotten),
        "as are the deletions it forgot"
    );
    for machine in ["tern", "wren"] {
        assert!(
            held.ledger.theirs.same_column(&read.theirs, machine),
            "and what {machine} holds"
        );
        assert!(
            held.ledger.read.same_column(&read.read, machine),
            "and what {machine} said it holds"
        );
    }
}

#[test]
fn a_word_of_what_one_machine_holds_copies_that_machines_column_alone() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    let tern = held.ledger.theirs.entry("tern".to_owned()).or_default();
    tern.insert(NOTES.to_owned(), state("two"));
    assert_eq!(
        read.theirs.get("tern").and_then(|held| held.get(NOTES)),
        Some(&state("one")),
        "the ledger kept as read holds what it held of tern"
    );
    assert!(
        !held.ledger.theirs.same_column(&read.theirs, "tern"),
        "tern's column is the holder's own once it is changed"
    );
    assert!(
        held.ledger.theirs.same_column(&read.theirs, "wren"),
        "wren's column is the kept copy's still"
    );
    assert!(
        held.ledger.files.same(&read.files),
        "and so are the files, which the word changed none of"
    );
}

#[test]
fn a_change_of_a_file_copies_the_files_and_no_machines_column() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.insert(NOTES.to_owned(), holding("two"));
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("one")),
        "the ledger kept as read holds the file as it held it"
    );
    assert!(
        !held.ledger.files.same(&read.files),
        "the files are the holder's own once one is changed"
    );
    for machine in ["tern", "wren"] {
        assert!(
            held.ledger.theirs.same_column(&read.theirs, machine),
            "what {machine} holds is the kept copy's still"
        );
    }
}

#[test]
fn a_ledger_kept_shares_what_its_holder_left_alone_with_the_one_read_before() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    let tern = held.ledger.read.entry("tern".to_owned()).or_default();
    tern.insert(NOTES.to_owned(), state("two"));
    held.keep().expect("kept");
    drop(held);
    let after = ledgers.look(QUEST).expect("looked again");
    assert_eq!(
        after.read.get("tern").and_then(|held| held.get(NOTES)),
        Some(&state("two")),
        "what was kept is what a look then finds"
    );
    assert!(
        after.files.same(&read.files),
        "its files are those of the ledger read before the keep"
    );
    assert!(
        after.read.same_column(&read.read, "wren"),
        "as is what wren said it holds"
    );
}

#[test]
fn a_ledger_read_on_from_a_line_shares_what_the_line_left_alone() {
    let (dir, ledgers, _first) = kept_in_parts();
    left_beside(dir.path(), "two");
    let read = ledgers.look(QUEST).expect("looked");
    line_added(dir.path(), "three");
    let after = ledgers.look(QUEST).expect("looked again");
    assert_eq!(
        after.files.get(NOTES),
        Some(&holding("three")),
        "the line another process added is read"
    );
    for machine in ["tern", "wren"] {
        assert!(
            after.theirs.same_column(&read.theirs, machine),
            "what {machine} holds is the column of the ledger the line was read on from"
        );
    }
    assert!(
        after.forgotten.same(&read.forgotten),
        "and the deletions forgotten are that ledger's too"
    );
}

#[test]
fn bounding_what_machines_hold_to_the_files_held_copies_no_column_it_keeps_whole() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    assert!(
        !held.ledger.bound_theirs(),
        "each machine holds only files this one holds, so nothing drops"
    );
    for machine in ["tern", "wren"] {
        assert!(
            held.ledger.theirs.same_column(&read.theirs, machine),
            "what {machine} holds is the kept copy's still, read and not changed"
        );
        assert!(
            held.ledger.read.same_column(&read.read, machine),
            "as is what {machine} said it holds"
        );
    }
    assert!(
        held.ledger.weighed.same(&read.weighed),
        "and the counts its files were weighed at"
    );
    held.ledger.files.remove(PLAN);
    let tern = held.ledger.theirs.entry("tern".to_owned()).or_default();
    tern.insert(PLAN.to_owned(), state("a plan"));
    assert!(
        held.ledger.bound_theirs(),
        "a file this machine holds no longer drops from what tern holds"
    );
    assert_eq!(
        held.ledger.theirs.get("tern").map(Stretches::len),
        Some(1),
        "tern is left holding the one file this machine holds"
    );
    assert!(
        held.ledger.theirs.same_column(&read.theirs, "wren"),
        "and wren's column, which held no such file, is the kept copy's still"
    );
}

#[test]
fn forgetting_a_file_deleted_everywhere_copies_only_the_columns_that_held_it() {
    let gone = "record/attachments/deleted.md";
    let (_dir, ledgers, _first) = kept_in_parts();
    kept(&ledgers, |ledger| {
        ledger.files.insert(gone.to_owned(), Entry::default());
        let tern = ledger.theirs.entry("tern".to_owned()).or_default();
        tern.insert(gone.to_owned(), State::default());
        ledger.readme_alone.insert("wren".to_owned());
    });
    let read = ledgers.look(QUEST).expect("looked");
    let mut held = ledgers.hold(QUEST).expect("held");
    assert!(
        held.ledger.forget_deleted(&[gone.to_owned()]),
        "tern holds it deleted and wren is given the README alone, so it is forgotten"
    );
    assert_eq!(
        held.ledger.theirs.get("tern").map(Stretches::len),
        Some(1),
        "tern is left holding the one file that stands"
    );
    assert!(
        read.theirs
            .get("tern")
            .is_some_and(|held| held.contains_key(gone)),
        "while the ledger kept as read holds what it held of tern"
    );
    assert!(
        held.ledger.theirs.same_column(&read.theirs, "wren"),
        "and wren's column, which never held the file, is the kept copy's still"
    );
}

#[test]
fn letting_one_machine_go_copies_no_column_of_a_machine_kept() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    assert!(
        held.ledger.let_go(&BTreeSet::from(["tern".to_owned()])),
        "tern is named in the ledger, and let go"
    );
    assert!(
        !held.ledger.theirs.contains_key("tern"),
        "nothing is kept of what tern held"
    );
    assert!(
        held.ledger.theirs.same_column(&read.theirs, "wren"),
        "what wren holds is the kept copy's still"
    );
    assert!(
        held.ledger.read.same_column(&read.read, "wren"),
        "as is what wren said it holds"
    );
}

#[test]
fn a_walk_that_finds_each_file_as_it_was_held_leaves_the_files_shared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let quest = quest(dir.path());
    write(&quest, "attachments/notes.md", "notes\n");
    write(&quest, "attachments/gone.md", "gone soon\n");
    // Changed an hour back by its own clock, so its size and time
    // stand for what was read of it whenever the walk comes.
    let before = SystemTime::now() - Duration::from_secs(3600);
    let notes = fs::File::options()
        .write(true)
        .open(quest.record.join("attachments/notes.md"));
    let aged = notes.and_then(|file| file.set_modified(before));
    aged.expect("the file's time set");
    let walked = |ledger: &mut Ledger| {
        ledger.scan(&quest, "kestrel").expect("walked");
    };
    kept(&ledgers, walked);
    let gone = quest.record.join("attachments/gone.md");
    fs::remove_file(gone).expect("a file taken away");
    kept(&ledgers, walked);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files
            .values()
            .filter(|entry| entry.hash.is_none())
            .count(),
        1,
        "the file taken away is held deleted: {:?}",
        read.files
    );
    let mut held = ledgers.hold(QUEST).expect("held");
    let scan = held.ledger.scan(&quest, "kestrel").expect("walked again");
    assert!(!scan.is_new, "the walk finds nothing new: {scan:?}");
    assert!(
        held.ledger.files.same(&read.files),
        "and takes no file to change, so the files are the kept copy's still"
    );
}

/// Sets the time the file at `path` was last changed to `at`.
fn changed_at(path: &Path, at: SystemTime) {
    let file = fs::File::options().write(true).open(path);
    let set = file.and_then(|file| file.set_modified(at));
    set.expect("the file's time set");
}

/// A quest under `dir` whose record holds [`NOTES`], last changed
/// `at`, walked and kept: the quest and the ledger kept as read.
fn walked_with_notes(dir: &Path, ledgers: &Ledgers, at: SystemTime) -> (Quest, Arc<Ledger>) {
    let quest = quest(dir);
    write(&quest, "attachments/notes.md", "notes\n");
    changed_at(&quest.record.join("attachments/notes.md"), at);
    kept(ledgers, |ledger| {
        ledger.scan(&quest, "kestrel").expect("walked");
    });
    let read = ledgers.look(QUEST).expect("looked");
    (quest, read)
}

// A look walks only the folders a watch heard change. Each file held
// of a folder it left unwalked was taken to change before the walk
// knew it carried none of them, so each such look copied the files.
#[test]
fn a_walk_of_one_shared_folder_takes_no_file_of_another_and_leaves_the_files_shared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let scratch = dir.path().join("scratch");
    let hour_back = SystemTime::now() - Duration::from_secs(3600);
    for file in ["handover/work.bundle", "notes/found.md"] {
        let path = scratch.join(file);
        let folder = path.parent().expect("a file has a folder");
        fs::create_dir_all(folder).expect("its folder made");
        fs::write(&path, "held\n").expect("the file written");
        changed_at(&path, hour_back);
    }
    let both = BTreeSet::from(["handover".to_owned(), "notes".to_owned()]);
    let quest = quest(dir.path()).sharing(scratch, both);
    kept(&ledgers, |ledger| {
        ledger.scan(&quest, "kestrel").expect("walked");
    });
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.len(),
        2,
        "a file of each folder is held: {:?}",
        read.files
    );
    let one = quest.walking(&BTreeSet::from(["notes".to_owned()]));
    let mut held = ledgers.hold(QUEST).expect("held");
    let scan = held.ledger.scan_past(&one, "kestrel");
    let scan = scan.expect("walked again");
    assert!(!scan.is_new, "the walk finds nothing new: {scan:?}");
    assert_eq!(
        held.ledger.files, read.files,
        "the file of the folder left unwalked is held as it was"
    );
    assert!(
        held.ledger.files.same(&read.files),
        "and none is taken to change, so the files are the kept copy's still"
    );
}

#[test]
fn a_file_found_as_it_is_held_while_its_time_is_too_new_to_stand_leaves_the_files_shared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    // Changed an hour on by its own clock, so no walk takes its size
    // and time to stand for what it read, and each reads it again.
    let hour_on = SystemTime::now() + Duration::from_secs(3600);
    let (quest, read) = walked_with_notes(dir.path(), &ledgers, hour_on);
    assert_eq!(
        read.files.get(NOTES).map(|entry| entry.seen),
        Some(None),
        "the file is held, with no size and time standing for it"
    );
    let mut held = ledgers.hold(QUEST).expect("held");
    let scan = held.ledger.scan(&quest, "kestrel").expect("walked again");
    assert!(!scan.is_new, "the walk finds nothing new: {scan:?}");
    assert!(
        held.ledger.files.same(&read.files),
        "the file read again and found as held is entered by nothing"
    );
}

#[test]
fn a_look_at_a_file_never_held_that_is_not_there_leaves_the_files_shared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let hour_back = SystemTime::now() - Duration::from_secs(3600);
    let (quest, read) = walked_with_notes(dir.path(), &ledgers, hour_back);
    // As a file written and renamed away between a watch's word of it
    // and the look that word brings.
    let absent = shared_of("record/attachments/notes.md.tmp").expect("a record's key");
    let mut held = ledgers.hold(QUEST).expect("held");
    let sight = held.ledger.scan_one(&quest, &absent, "kestrel");
    assert_eq!(
        sight.expect("looked at"),
        Sight::Same,
        "a file never held and not there is no news"
    );
    assert!(
        held.ledger.files.same(&read.files),
        "and takes no file to change, so the files are the kept copy's still"
    );
}

// A file crossing to a machine has that machine say what it holds
// once a file, so a word that copied a column it changes nothing of
// copied a quest's whole column for each of its files.
#[test]
fn a_word_said_again_of_what_a_machine_holds_copies_no_column() {
    let (_dir, ledgers, read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    let said = BTreeMap::from([(NOTES.to_owned(), state("one"))]);
    assert!(
        !held.ledger.heard("tern", said),
        "what tern says again changes nothing the ledger holds of it"
    );
    assert!(
        held.ledger.theirs.same_column(&read.theirs, "tern"),
        "wanted tern's column the kept copy's still, as the word changed none of it"
    );
}

#[test]
fn a_workers_word_that_it_holds_a_file_copies_no_column_the_word_leaves_as_it_was() {
    let (_dir, ledgers, _first) = kept_in_parts();
    kept(&ledgers, |ledger| {
        let copy = vec![holding("one").hash.expect("a file held has a hash")];
        let sent = BTreeMap::from([(NOTES.to_owned(), copy)]);
        ledger.sent.insert("tern".to_owned(), sent);
    });
    let read = ledgers.look(QUEST).expect("looked");
    let mut held = ledgers.hold(QUEST).expect("held");
    let said = BTreeMap::from([(PLAN.to_owned(), state("a plan"))]);
    assert!(
        held.ledger.read_by("tern", said),
        "the word changes what tern is kept as holding"
    );
    assert!(
        !held.ledger.read.same_column(&read.read, "tern"),
        "what tern said it holds is the holder's own once the word is entered"
    );
    assert!(
        held.ledger.sent.same_column(&read.sent, "tern"),
        "wanted what tern was sent the kept copy's still, as the word changed none of it"
    );
    assert!(
        held.ledger.read.same_column(&read.read, "wren"),
        "and what wren said it holds"
    );
}

// A keep says what moved by comparing the ledger with the one the
// disk holds, and a ledger of a large quest is some megabytes: a
// part both hold as one in memory moved nothing, so it is compared
// by nothing.
#[test]
fn a_keep_compares_no_part_its_holder_left_as_it_was() {
    let (_dir, ledgers, _read) = kept_in_parts();
    let mut held = ledgers.hold(QUEST).expect("held");
    let tern = held.ledger.theirs.entry("tern".to_owned()).or_default();
    tern.insert(NOTES.to_owned(), state("two"));
    let before = since::compared_here();
    held.keep().expect("kept");
    assert_eq!(
        since::compared_here() - before,
        2,
        "wanted the keep to compare tern's column alone, its one key before and after"
    );
}

/// The key of the file numbered `number` among a hypha's many.
fn numbered(number: u32) -> String {
    format!("record/attachments/note-{number:04}.md")
}

/// A ledger of a thousand files, kept: the folder and its ledgers.
fn kept_holding_many() -> (tempfile::TempDir, Ledgers) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        for number in 0..1_000 {
            ledger.files.insert(numbered(number), holding("one"));
        }
    });
    (dir, ledgers)
}

// A file that crosses is entered in the ledger of a hypha that may
// hold thousands, once a file: a map of them copied whole for each
// made a file cost more the more files the hypha held.
#[test]
fn a_file_entered_among_many_copies_the_one_stretch_that_holds_it() {
    let (_dir, ledgers) = kept_holding_many();
    let mut held = ledgers.hold(QUEST).expect("held");
    let before = stretches::copied_keys_here();
    held.ledger.files.insert(numbered(500), holding("two"));
    let copied = stretches::copied_keys_here() - before;
    assert!(
        (1..=stretches::MOST).contains(&copied),
        "wanted the one stretch of the files that holds the key copied, {} keys at most, \
         and {copied} keys were",
        stretches::MOST
    );
}

#[test]
fn a_keep_after_one_file_of_many_changed_compares_the_stretch_that_holds_it() {
    let (_dir, ledgers) = kept_holding_many();
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.insert(numbered(500), holding("two"));
    let before = since::compared_here();
    held.keep().expect("kept");
    let compared = since::compared_here() - before;
    assert!(
        compared <= 2 * stretches::MOST,
        "wanted the keep to compare the one stretch that changed, before and after, and \
         it compared {compared} keys"
    );
}

/// Has tern and wren each hold, have read and have been sent every
/// file `ledger` holds, and each file weighed and written by workers
/// alone: every part a bound keeps, holding every file.
fn held_by_every_machine(ledger: &mut Ledger) {
    let held = ledger.files.iter();
    let states: BTreeMap<String, State> = held
        .map(|(key, entry)| (key.clone(), entry.state()))
        .collect();
    let each = |held: u64| states.keys().map(move |key| (key.clone(), held));
    let counts: BTreeMap<String, u64> = each(1).collect();
    let sent: BTreeMap<String, Vec<String>> = each(1)
        .map(|(key, _)| (key, vec!["sent".to_owned()]))
        .collect();
    for machine in ["tern", "wren"] {
        ledger.theirs.insert(machine.to_owned(), states.clone());
        ledger.read.insert(machine.to_owned(), states.clone());
        ledger.sent.insert(machine.to_owned(), sent.clone());
    }
    ledger.weighed = counts.clone().into();
    ledger.by_workers = counts.into();
}

/// `ledger` as a look at every key it holds binds it, made by hand of
/// what the ledger holds now alone.
fn bound_by_hand(ledger: &Ledger) -> Ledger {
    let files = &ledger.files;
    let live = |key: &String| files.get(key).is_some_and(|entry| entry.hash.is_some());
    let mut bound = ledger.clone();
    for machine in ledger.theirs.keys() {
        let column = bound.theirs.get_mut(machine).expect("a column");
        column.retain(|key, state| {
            let held = files.get(key);
            held.is_some_and(|entry| entry.hash.is_some() == state.hash.is_some())
        });
    }
    for machine in ledger.read.keys() {
        let column = bound.read.get_mut(machine).expect("a column");
        column.retain(|key, state| state.hash.is_some() && live(key));
    }
    for machine in ledger.sent.keys() {
        let column = bound.sent.get_mut(machine).expect("a column");
        column.retain(|key, _| live(key));
    }
    bound.sent.retain(|_, sent| !sent.is_empty());
    bound.weighed.retain(|key, _| files.contains_key(key));
    bound.by_workers.retain(|key, _| live(key));
    bound
}

/// Binds `ledger`, holding that it is left as a bound of the whole
/// made by hand leaves it and that the bound said whether anything
/// dropped: answers how many keys it looked at.
fn bound_as_by_hand(ledger: &mut Ledger, after: &str) -> usize {
    let whole = bound_by_hand(ledger);
    let drops = whole != *ledger;
    let before = bound::looked_here();
    let dropped = ledger.bound_theirs();
    assert!(
        *ledger == whole,
        "after {after}, a bound leaves what a look at every key leaves"
    );
    assert_eq!(
        dropped, drops,
        "after {after}, it says whether anything dropped"
    );
    bound::looked_here() - before
}

/// What happened to a ledger, in words, and the change that makes it.
type Move = (&'static str, fn(&mut Ledger));

/// Has `machine` hold file `number` in `ledger` at `state`.
fn told(ledger: &mut Ledger, machine: &str, number: u32, state: State) {
    let column = ledger.theirs.entry(machine.to_owned()).or_default();
    column.insert(numbered(number), state);
}

// A file that crosses is bound into its hypha's ledger once a file:
// a bound that looked at every key every machine holds made a file
// cost more the more files the hypha held and the more machines
// shared it.
#[test]
fn a_bound_after_one_file_of_many_came_looks_at_the_stretches_that_hold_it() {
    let (_dir, ledgers) = kept_holding_many();
    let mut held = ledgers.hold(QUEST).expect("held");
    let ledger = &mut held.ledger;
    held_by_every_machine(ledger);
    assert!(
        !ledger.bound_theirs(),
        "each machine holds the files this one does, so nothing drops"
    );
    ledger.files.insert(numbered(1_000), holding("one"));
    told(ledger, "tern", 1_000, state("one"));
    let before = bound::looked_here();
    assert!(
        !ledger.bound_theirs(),
        "tern holds the file that came as this machine does"
    );
    let looked = bound::looked_here() - before;
    assert!(
        looked <= 4 * stretches::MOST,
        "wanted the bound to look at the stretches that hold the file that came, of the \
         files and of tern's column, {} keys at most, and it looked at {looked}",
        4 * stretches::MOST
    );
}

#[test]
fn a_bound_of_what_moved_leaves_what_a_look_at_every_key_leaves() {
    let (_dir, ledgers) = kept_holding_many();
    let mut held = ledgers.hold(QUEST).expect("held");
    let ledger = &mut held.ledger;
    held_by_every_machine(ledger);
    let whole = bound_as_by_hand(ledger, "every part was filled");
    let few: [Move; 8] = [
        ("nothing moved", |_| {}),
        ("a file was deleted", |ledger| {
            ledger.files.insert(numbered(10), Entry::default());
        }),
        ("tern said it holds that file deleted", |ledger| {
            told(ledger, "tern", 10, State::default());
        }),
        ("the file was written again", |ledger| {
            ledger.files.insert(numbered(10), holding("two"));
        }),
        ("a file went from the ledger whole", |ledger| {
            ledger.files.remove(&numbered(700));
        }),
        ("wren was told of a file not held here", |ledger| {
            told(ledger, "wren", 2_000, state("one"));
        }),
        ("wren said it holds deleted a file held here", |ledger| {
            told(ledger, "wren", 300, State::default());
        }),
        ("tern read a file as deleted", |ledger| {
            let read = ledger.read.entry("tern".to_owned()).or_default();
            read.insert(numbered(40), State::default());
        }),
    ];
    for (after, change) in few {
        change(ledger);
        let looked = bound_as_by_hand(ledger, after);
        assert!(
            looked < whole / 4,
            "after {after}, wanted the bound to look at what moved, and it looked at \
             {looked} keys of the {whole} every part holds"
        );
    }
    let many: [Move; 3] = [
        ("skiff said it holds files, some not held here", |ledger| {
            let said = (900..1_100).map(|number| (numbered(number), state("one")));
            let said: BTreeMap<String, State> = said.collect();
            ledger.theirs.insert("skiff".to_owned(), said);
        }),
        ("every file went", |ledger| ledger.files.clear()),
        ("a file came back", |ledger| {
            ledger.files.insert(numbered(5), holding("one"));
            told(ledger, "tern", 5, state("one"));
            told(ledger, "wren", 6, state("one"));
        }),
    ];
    for (after, change) in many {
        change(ledger);
        bound_as_by_hand(ledger, after);
    }
}
