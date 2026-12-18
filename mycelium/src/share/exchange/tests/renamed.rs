//! A hypha renamed from its id under `QEST` to its id under `HYPH`,
//! as a link says it and hears it: who is said one and whose word of
//! one is taken, what an end that hears one moves and what it leaves,
//! how moves cut short are finished, and what the id a hypha had
//! still finds.

use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::share::renamed::marks::{Mark, Marks};

/// The id [`QUEST`] is given.
const GIVEN: &str = "HYPH-20261013-4UHC5Q";

/// The README of a hypha that goes by `id`, saying its id twice.
fn naming(id: &str) -> String {
    format!("---\nid: {id}\nstatus: active\n---\n# A Hypha\n\nSee {id}.\n")
}

/// The word that the hypha goes by the id it is given.
fn renamed() -> Say {
    Say::Renamed {
        quest: GIVEN.to_owned(),
        was: QUEST.to_owned(),
    }
}

/// kestrel and osprey, machines no machine made, each holding the
/// hypha under the id it had, with each one's end of their link,
/// each end reading a rename.
fn peers() -> (Machine, Machine, Exchange, Exchange) {
    let (kestrel, osprey) = (Machine::new("kestrel"), Machine::new("osprey"));
    shared(&kestrel, QUEST, &naming(QUEST));
    kestrel.write("attachments/note.md", "a note\n");
    let (mut near, mut far) = (kestrel.exchange(&osprey), osprey.exchange(&kestrel));
    near.reads_renames(true);
    far.reads_renames(true);
    talked_out(&mut near, &mut far);
    assert_eq!(
        readme(&osprey, QUEST),
        Some(naming(QUEST)),
        "wanted osprey holding the hypha before it is renamed"
    );
    (kestrel, osprey, near, far)
}

/// Renames the hypha on `machine`, as the command does there.
fn renames_on(machine: &Machine) {
    let rewritten = machine.places.renames(QUEST, GIVEN, true);
    let rewritten = rewritten
        .expect("the hypha renamed")
        .expect("for the first time");
    assert_eq!(
        (rewritten.mentions, rewritten.files),
        (2, 1),
        "wanted what the README says of the id rewritten where the rename is asked"
    );
}

/// The ids a look's words say this end shares.
fn shared_in(says: &[Say]) -> Vec<String> {
    let quests = says.iter().filter_map(|say| match say {
        Say::Shares { quests, .. } => Some(quests.clone()),
        _ => None,
    });
    quests.flatten().collect()
}

/// What a whole look of `exchange` says it shares.
fn looked(exchange: &mut Exchange) -> Vec<String> {
    exchange.watch.hear_anything();
    shared_in(&exchange.look().expect("a look"))
}

/// Whether `machine` keeps the hypha under the id it had and nothing
/// under the id it is given.
fn unmoved(machine: &Machine) -> bool {
    let places = &machine.places;
    places.record(QUEST).join("README.md").is_file()
        && places.ledgers().shares(QUEST)
        && !places.stands(GIVEN)
}

/// Whether `machine` keeps the hypha under the id it is given, its
/// moves marked as made, and nothing under the id it had.
fn moved_whole(machine: &Machine) -> bool {
    let places = &machine.places;
    places.record(GIVEN).join("README.md").is_file()
        && places.ledgers().shares(GIVEN)
        && !places.stands(QUEST)
        && places.renaming(GIVEN).expect("its mark read") == Mark::Done
}

// A folder renamed by hand on one machine read at the other end of
// its link as every file of the record deleted, each set aside. The
// share makes the moves itself, at both ends, and what the files say
// of the id crosses as any change does.
#[test]
fn a_rename_is_said_ahead_of_the_id_given_and_the_other_end_moves_what_it_keeps() {
    let (kestrel, osprey, mut near, mut far) = peers();
    renames_on(&kestrel);
    talked_out(&mut near, &mut far);
    assert!(
        moved_whole(&kestrel) && moved_whole(&osprey),
        "wanted both ends keeping the hypha under the id given, and nothing under the other"
    );
    assert_eq!(
        readme(&osprey, GIVEN),
        Some(naming(GIVEN)),
        "wanted osprey to take the README rewritten on kestrel as the newer copy"
    );
    for machine in [&kestrel, &osprey] {
        assert!(
            !machine.places.state.join("before-share/deleted").exists(),
            "wanted no file set aside as deleted on {}",
            machine.name
        );
    }
    assert_eq!(
        said_holding("until kestrel renamed it"),
        [format!(
            "{GIVEN} was {QUEST} here until kestrel renamed it: its record, scratch, ledger \
             and marks are under {GIVEN} now"
        )],
        "wanted the log told once that osprey took the rename"
    );

    let note = osprey.places.record(GIVEN).join("attachments/note.md");
    fs::write(note, "a note, changed\n").expect("written on osprey");
    talked_out(&mut near, &mut far);
    let read = fs::read_to_string(kestrel.places.record(GIVEN).join("attachments/note.md"));
    assert_eq!(
        read.ok().as_deref(),
        Some("a note, changed\n"),
        "wanted the hypha shared on under the id given"
    );
    assert!(
        moved_whole(&kestrel) && moved_whole(&osprey),
        "wanted nothing taken up again under the id it had"
    );
}

// An end from before the word reads the share's words one by one,
// and fails its link at one it doesn't know. It is said no rename
// and neither id, so its copy stands as it was until its node is
// updated, and the log says so once.
#[test]
fn an_end_whose_hello_reads_no_rename_is_said_neither_id_of_a_hypha_renamed() {
    let (kestrel, osprey, mut near, mut far) = peers();
    near.reads_renames(false);
    renames_on(&kestrel);
    for _ in 0..3 {
        near.watch.hear_anything();
        let says = near.look().expect("kestrel looks");
        assert!(
            !says.iter().any(|say| matches!(say, Say::Renamed { .. })),
            "wanted no rename said to an end that reads none, which fails its link at one"
        );
        assert_eq!(
            shared_in(&says),
            Vec::<String>::new(),
            "wanted kestrel's look to say neither id to an end that reads no rename"
        );
        talk(&mut near, &mut far);
    }
    assert!(
        readme(&osprey, QUEST) == Some(naming(QUEST)) && !osprey.places.stands(GIVEN),
        "wanted osprey's copy standing as it was, under the id it had"
    );
    assert!(
        moved_whole(&kestrel),
        "wanted kestrel to take up nothing under the id osprey still says"
    );
    assert_eq!(
        said_holding("reads no rename"),
        [format!(
            "{GIVEN} was renamed from {QUEST} and osprey's end reads no rename, so neither \
             id is said to it: update osprey's node to share it there again"
        )],
        "wanted the log told once, with what shares it there again"
    );
}

// Any end that dials in can say a hypha was renamed. Its word moves
// this machine's folders only where this machine's own record makes
// it the end to take one from.
#[test]
fn a_rename_is_taken_from_the_end_that_made_this_machine_and_from_no_worker() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, &naming(QUEST));
    let mut near = skiff.exchange(&tern).for_worker();
    for _ in 0..2 {
        let back = near.hear(renamed()).expect("a worker's word heard");
        assert!(back.is_empty(), "wanted nothing said back to a worker");
    }
    assert!(unmoved(&skiff), "wanted a worker's word to rename nothing");
    let untaken = |by: &str| {
        format!(
            "{by} said a rename of {QUEST}, and a rename is taken only from the machine that \
             made this one or between two machines no machine made, so nothing is renamed"
        )
    };
    assert_eq!(
        said_holding("a rename is taken only from"),
        [untaken("tern")],
        "wanted the log told once that a worker's word isn't taken"
    );

    shared(&tern, QUEST, &naming(QUEST));
    put(&tern.places.state, "made-by", "skiff\n");
    let osprey = Machine::new("osprey");
    let mut beside = tern.exchange(&osprey);
    beside.hear(renamed()).expect("heard");
    assert!(
        unmoved(&tern),
        "wanted a machine another made to take no rename from an end that didn't make it"
    );
    assert_eq!(
        said_holding("a rename is taken only from"),
        [untaken("tern"), untaken("osprey")],
        "wanted the log told whose word wasn't taken"
    );
    let mut far = tern.exchange(&skiff);
    far.made = Made::ByTheOther;
    far.hear(renamed()).expect("heard");
    assert!(
        moved_whole(&tern),
        "wanted the word of the end that made this machine taken"
    );

    // Its own word is one no end takes but a machine it made.
    let says_one = |made: Made| {
        let mut end = tern.exchange(&skiff);
        end.made = made;
        end.reads_renames(true);
        end.watch.hear_anything();
        let says = end.look().expect("tern looks");
        says.iter().any(|say| matches!(say, Say::Renamed { .. }))
    };
    assert!(
        says_one(Made::ByThisEnd),
        "wanted a rename said to a machine this one made"
    );
    assert!(
        !says_one(Made::ByTheOther) && !says_one(Made::Neither),
        "wanted a machine another made to say no rename to an end it didn't make"
    );
}

// The two ends of a link can read each other differently: one
// that reaches the other by a way of its own reads it as a worker,
// and is read back as a peer. The end that took a rename said it
// back, and the end that had made it told its log that a worker's
// word of a rename wasn't taken.
#[test]
fn a_rename_taken_is_not_said_back_to_the_end_that_said_it() {
    let (kestrel, osprey, mut near, mut far) = peers();
    renames_on(&kestrel);
    near.watch.hear_anything();
    let says = near.look().expect("kestrel looks");
    let renames = |says: &[Say]| says.iter().any(|say| matches!(say, Say::Renamed { .. }));
    assert!(renames(&says), "wanted kestrel to say the rename");
    for say in says {
        far.hear(say).expect("osprey hears");
    }
    assert!(moved_whole(&osprey), "wanted osprey to take the rename");
    far.watch.hear_anything();
    let back = far.look().expect("osprey looks");
    assert!(
        !renames(&back),
        "wanted osprey to say no rename back to the end it took it from"
    );
}

#[test]
fn a_word_of_a_hypha_renamed_here_already_is_passed_over_whoever_says_it() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, &naming(QUEST));
    renames_on(&skiff);
    let mut near = skiff.exchange(&tern).for_worker();
    let back = near.hear(renamed()).expect("a worker's word heard");
    assert!(
        back.is_empty() && moved_whole(&skiff),
        "wanted nothing said back and nothing moved"
    );
    assert_eq!(
        said_holding("a rename is taken only from"),
        Vec::<String>::new(),
        "wanted no line of a word that would rename nothing here"
    );
}

// The two ids name a path each, so they are held to their shapes
// before either does: a rename is one from an id under the older
// word to the id of its own day and tag under the newer.
#[test]
fn a_rename_shaped_as_none_is_never_made_and_is_said_once() {
    let (_kestrel, osprey, _near, mut far) = peers();
    let unshaped = [
        ("HYPH-20261013-OTHERS", QUEST),
        (GIVEN, "../../state/given"),
        (QUEST, GIVEN),
        (GIVEN, GIVEN),
    ];
    for (quest, was) in unshaped {
        let say = Say::Renamed {
            quest: quest.to_owned(),
            was: was.to_owned(),
        };
        far.hear(say).expect("heard");
        assert!(
            unmoved(&osprey) && !osprey.places.stands("HYPH-20261013-OTHERS"),
            "wanted nothing moved by a rename of {was} to {quest}"
        );
    }
    assert_eq!(
        said_holding("so nothing is renamed"),
        [format!(
            "kestrel said a rename of {QUEST} to HYPH-20261013-OTHERS, and one is taken only \
             from a QEST id to the HYPH id of its own day and tag, so nothing is renamed"
        )],
        "wanted the log told once a link, of the first"
    );
}

// Two hyphae are never merged. An end that keeps something under
// both ids moves neither and says neither on that link, until one
// of them is gone.
#[test]
fn a_hypha_kept_under_both_ids_is_moved_by_no_rename_until_one_is_gone() {
    let (_kestrel, osprey, _near, mut far) = peers();
    written(&osprey, GIVEN, "# Another\n");
    for _ in 0..2 {
        far.hear(renamed()).expect("heard");
    }
    assert_eq!(
        (readme(&osprey, QUEST), readme(&osprey, GIVEN)),
        (Some(naming(QUEST)), Some("# Another\n".to_owned())),
        "wanted both left as they are"
    );
    assert_eq!(
        said_holding("this machine holds both"),
        [format!(
            "kestrel renamed {QUEST} to {GIVEN} and this machine holds both, so neither is \
             moved, or shared on this link, until one is gone: two hyphae are never merged"
        )],
        "wanted the log told once"
    );
    assert_eq!(
        looked(&mut far),
        Vec::<String>::new(),
        "wanted neither id said on this link while both stand"
    );

    fs::remove_dir_all(osprey.places.record(GIVEN)).expect("the other taken away");
    let said = looked(&mut far);
    assert!(
        moved_whole(&osprey),
        "wanted the rename taken at the first whole look that finds only the id it had"
    );
    assert_eq!(said, [GIVEN], "wanted that look to say the id given alone");
}

// A session's folders are its hypha's record and scratch under the
// id it started with. Renamed under it, each tool it runs next fails
// in a folder that is gone.
#[test]
fn a_rename_heard_waits_until_no_session_lives_on_the_hypha_here() {
    let (_kestrel, osprey, _near, mut far) = peers();
    let lived = Arc::new(AtomicBool::new(true));
    far.users = Box::new(Working(Arc::clone(&lived)));
    far.hear(renamed()).expect("heard");
    assert!(
        unmoved(&osprey),
        "wanted nothing moved under a session that lives on the hypha"
    );
    assert_eq!(
        osprey.places.renaming(GIVEN).expect("its mark read"),
        Mark::Moving { mentions: false },
        "wanted the moves marked as under way, owing no file's rewriting"
    );
    assert_eq!(
        said_holding("while a session lives on it here"),
        [format!(
            "kestrel renamed {QUEST} to {GIVEN} while a session lives on it here, so it is \
             shared on no link, and is moved once none does"
        )],
        "wanted the log told why it waits"
    );
    assert_eq!(
        looked(&mut far),
        Vec::<String>::new(),
        "wanted neither id said while the moves wait"
    );
    assert!(unmoved(&osprey), "wanted a look to move nothing meanwhile");

    lived.store(false, Ordering::SeqCst);
    assert_eq!(
        looked(&mut far),
        [GIVEN],
        "wanted the first whole look that finds no session to move it and say the id given"
    );
    assert!(moved_whole(&osprey), "wanted the moves made whole");
    assert_eq!(
        said_holding("that was cut short here is finished"),
        [format!(
            "the rename of {QUEST} to {GIVEN} that was cut short here is finished"
        )],
        "wanted the log told the moves were finished"
    );
}

/// What skiff's ledger of the hypha under `id` holds, as it is kept.
fn ledger_of(skiff: &Machine, id: &str) -> serde_json::Value {
    let ledger = skiff.places.ledgers().read(id).expect("its ledger read");
    serde_json::to_value(&*ledger).expect("a ledger written")
}

/// skiff sharing the hypha, given to tern to write, with a file in
/// its scratch and its ledger as a look left it.
fn given_to_tern() -> (Machine, Machine) {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, &naming(QUEST));
    put(
        &skiff.places.scratch,
        &format!("{QUEST}/notes/plan.md"),
        "plan\n",
    );
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("the hypha given to tern to write");
    let mut near = skiff.exchange(&tern).for_worker();
    looked(&mut near);
    (skiff, tern)
}

/// Whether skiff keeps everything of the hypha it gave tern under
/// the id the hypha is given: record, scratch, ledger and gift.
fn all_moved(skiff: &Machine) -> bool {
    let places = &skiff.places;
    moved_whole(skiff)
        && places.scratch.join(GIVEN).join("notes/plan.md").is_file()
        && !places.scratch.join(QUEST).exists()
        && places.given("tern", GIVEN)
        && !places.given("tern", QUEST)
        && !places
            .ledgers()
            .lies(GIVEN)
            .with_extension("moving")
            .exists()
}

// The ledger says which machine changed each file last. Laid anew
// under the id given, every file would read as changed on both ends
// apart; so it is set by whole while the folders move and laid as it
// was, and each mark that names the hypha moves with it.
#[test]
fn the_moves_keep_the_ledger_as_it_was_and_take_each_mark_that_names_the_hypha() {
    let (skiff, _tern) = given_to_tern();
    let state = &skiff.places.state;
    for folder in ["begun", "siblings", "asking", "told-changed"] {
        put(state, &format!("{folder}/tern/{QUEST}"), "");
    }
    let stopped = skiff.places.ledgers().lies(QUEST).with_extension("stopped");
    fs::write(stopped, "as it stopped\n").expect("a mark beside the ledger");
    let before = ledger_of(&skiff, QUEST);
    assert!(
        before.to_string().contains("record/README.md"),
        "wanted a ledger that names the README before the rename: {before}"
    );
    let made = skiff.places.renames(QUEST, GIVEN, false);
    assert_eq!(
        made.expect("renamed").map(|rewritten| rewritten.files),
        Some(0),
        "wanted the moves made, rewriting no file where none is owed"
    );
    assert!(all_moved(&skiff), "wanted everything under the id given");
    assert_eq!(
        ledger_of(&skiff, GIVEN),
        before,
        "wanted the ledger under the id given to hold what it held"
    );
    assert_eq!(
        readme(&skiff, GIVEN),
        Some(naming(QUEST)),
        "wanted no file rewritten by moves that owe none"
    );
    for folder in ["begun", "siblings", "asking", "told-changed"] {
        let mark = |id: &str| state.join(folder).join("tern").join(id).exists();
        assert!(
            mark(GIVEN) && !mark(QUEST),
            "wanted the mark under {folder} named for the id given"
        );
    }
    let stopped = |id: &str| skiff.places.ledgers().lies(id).with_extension("stopped");
    assert!(
        stopped(GIVEN).exists() && !stopped(QUEST).exists(),
        "wanted the mark beside the ledger named for the id given"
    );
    let again = skiff.places.renames(QUEST, GIVEN, false);
    assert_eq!(
        again.expect("asked again"),
        None,
        "wanted a rename made already to make nothing"
    );
}

/// The moves of a rename on skiff, one at a time, as far as `stage`
/// of them, as a machine that stops between two leaves them.
fn cut_short_after(skiff: &Machine, stage: usize) {
    let places = &skiff.places;
    let ledgers = places.ledgers();
    let given = |id: &str| places.state.join("given/tern").join(id);
    let moves: [&dyn Fn(); 6] = [
        &|| {
            let marks = Marks::of(&places.state);
            marks.begin(GIVEN, false).map(drop).expect("marked");
        },
        &|| {
            let held = ledgers.hold(QUEST).expect("its ledger held");
            ledgers.set_by(&held, GIVEN).expect("the ledger set by");
        },
        &|| fs::rename(places.record(QUEST), places.record(GIVEN)).expect("the record moved"),
        &|| {
            let scratch = |id: &str| places.scratch.join(id);
            fs::rename(scratch(QUEST), scratch(GIVEN)).expect("the scratch moved");
        },
        &|| fs::rename(given(QUEST), given(GIVEN)).expect("the gift moved"),
        &|| {
            let held = ledgers.hold(GIVEN).expect("its ledger held");
            held.lay_set_by().expect("the ledger laid");
        },
    ];
    for made in &moves[..=stage] {
        made();
    }
}

// A machine may stop between any two of the moves. Each is made only
// where it is still to make, so the next whole look of any link
// finishes them, and meanwhile no ledger says a record that isn't
// there holds files.
#[test]
fn moves_cut_short_between_any_two_are_finished_by_the_next_whole_look() {
    for stage in 0..6 {
        let (skiff, tern) = given_to_tern();
        let before = ledger_of(&skiff, QUEST);
        cut_short_after(&skiff, stage);
        let mut near = skiff.exchange(&tern).for_worker();
        near.reads_renames(true);
        let mut said = looked(&mut near);
        assert!(
            all_moved(&skiff),
            "stage {stage}: wanted the moves finished by the look"
        );
        // The look that finishes a rename whose ledger was set by
        // listed no ledger of it, so the next says the id given.
        said.extend(looked(&mut near));
        said.dedup();
        assert_eq!(
            said,
            [GIVEN],
            "stage {stage}: wanted the id given said, and never the id it had"
        );
        assert_eq!(
            ledger_of(&skiff, GIVEN),
            before,
            "stage {stage}: wanted the ledger as it was before the moves"
        );
        let finished = said_holding("that was cut short here is finished");
        assert_eq!(
            finished.len(),
            stage + 1,
            "stage {stage}: wanted the log told once of each rename finished: {finished:?}"
        );
    }
}

// A rename asked on this machine rewrites what the record's files
// say, which no link does: cut short while it owes that, it is
// finished by asking again, and no look shares either id meanwhile.
#[test]
fn a_rename_that_owes_its_files_rewriting_is_left_for_the_ask_that_finishes_it() {
    let (skiff, tern) = given_to_tern();
    let marks = Marks::of(&skiff.places.state);
    marks.begin(GIVEN, true).map(drop).expect("marked as owing");
    let mut near = skiff.exchange(&tern).for_worker();
    near.reads_renames(true);
    for _ in 0..2 {
        assert_eq!(
            looked(&mut near),
            Vec::<String>::new(),
            "wanted neither id said while the rename is under way"
        );
    }
    assert!(unmoved(&skiff), "wanted no look to make the moves");
    assert_eq!(
        skiff.places.goes_by(QUEST.to_owned()),
        QUEST,
        "wanted the hypha to go by the id it had until its moves are made"
    );
    renames_on(&skiff);
    assert_eq!(
        skiff.places.goes_by(QUEST.to_owned()),
        GIVEN,
        "wanted the id it had to name the hypha by the id given once they are"
    );
    assert_eq!(
        looked(&mut near),
        [GIVEN],
        "wanted the id given said once the ask finished the rename"
    );
    assert!(all_moved(&skiff), "wanted the moves made whole");
}

// A record renamed by hand, or an end told no rename, leaves one end
// naming a hypha by the id it had to an end that keeps it by the id
// it was given. Taken up, that is two records of one hypha.
#[test]
fn the_id_a_hypha_had_is_never_taken_up_beside_the_id_it_was_given() {
    let (kestrel, osprey) = (Machine::new("kestrel"), Machine::new("osprey"));
    shared(&kestrel, QUEST, &naming(QUEST));
    written(&osprey, GIVEN, &naming(GIVEN));
    let (mut near, mut far) = (kestrel.exchange(&osprey), osprey.exchange(&kestrel));
    talked_out(&mut near, &mut far);
    assert_eq!(
        (
            readme(&osprey, QUEST),
            osprey.places.ledgers().shares(QUEST)
        ),
        (None, false),
        "wanted osprey to take up nothing under the id the hypha had"
    );
    assert_eq!(
        readme(&osprey, GIVEN),
        Some(naming(GIVEN)),
        "wanted its record under the id given left as it is"
    );
}

// A rename asked on a machine is judged by what each sharer's hello
// said on a link here, which the command reads from the disk: so
// each hello read lays the mark or takes it away. A node begins
// about a hundred links an hour, and nearly every hello says what
// the last did, so one that does writes nothing.
#[test]
fn each_hello_read_lays_the_mark_that_its_end_reads_a_rename_or_takes_it_away() {
    let (kestrel, osprey) = (Machine::new("kestrel"), Machine::new("osprey"));
    let mut near = kestrel.exchange(&osprey);
    let marked = |machine: &Machine, other: &str| machine.places.reads_renames(other);
    near.reads_renames(false);
    assert!(
        !marked(&kestrel, "osprey") && !kestrel.places.state.join("renames-read").exists(),
        "wanted no mark, and no folder made, by a hello that reads none where none stands"
    );
    near.reads_renames(true);
    assert!(
        marked(&kestrel, "osprey"),
        "wanted the mark laid by a hello that reads a rename"
    );
    let mark = kestrel.places.state.join("renames-read/osprey");
    fs::write(&mark, "as it was laid").expect("the mark written over by hand");
    near.reads_renames(true);
    assert_eq!(
        fs::read_to_string(&mark).ok().as_deref(),
        Some("as it was laid"),
        "wanted a second hello of the same word to write no mark"
    );
    assert!(
        !marked(&kestrel, "skiff") && !marked(&osprey, "kestrel"),
        "wanted the mark laid for osprey alone, on kestrel alone"
    );
    for _ in 0..2 {
        near.reads_renames(false);
        assert!(
            !marked(&kestrel, "osprey"),
            "wanted the mark taken away by a hello that reads none, and by the next"
        );
    }
    // A folder such a name leads to, out of the marks' own.
    fs::create_dir_all(kestrel.places.state.join("renamed")).expect("a folder beside the marks'");
    assert!(
        !marked(&kestrel, "../renamed") && kestrel.places.hello_read("../renamed", true).is_err(),
        "wanted a name that is no machine's to lay no mark and read as none, whatever it leads to"
    );
}

// Worker machines are made under new names all the time, so the
// mark of one the realm let go of for good goes with what the
// ledgers keep of it.
#[test]
fn a_machine_let_go_for_good_leaves_no_mark_of_its_hello_and_no_line_in_a_ledger() {
    let (skiff, tern) = given_to_tern();
    skiff.exchange(&tern).reads_renames(true);
    (skiff.places.hello_read("osprey", true)).expect("osprey's mark laid");
    let mut held = skiff.places.ledgers().hold(QUEST).expect("its ledger held");
    // A copy kept as sent to tern, where the look kept none so.
    held.ledger.sends("tern", "record/README.md");
    held.keep().expect("its ledger kept");
    drop(held);

    let gone = BTreeSet::from(["tern".to_owned()]);
    let let_go = skiff.places.let_go(&gone);
    assert_eq!(
        let_go.expect("the hyphae shared are listed").quests,
        [QUEST],
        "wanted the ledger that named tern to let it go"
    );
    assert!(
        !skiff.places.reads_renames("tern") && skiff.places.reads_renames("osprey"),
        "wanted tern's mark taken away with it, and osprey's kept"
    );
}

// A README written before the rename names the hypha above its own
// by the id that one had, for as long as nobody rewrites it.
#[test]
fn a_hypha_named_above_another_by_the_id_it_had_is_found_by_the_id_it_was_given() {
    let skiff = Machine::new("skiff");
    let child = format!("---\nparent: {QUEST}\n---\n# Child\n");
    let above = || skiff.places.above_of(&child);
    assert_eq!(
        above().as_deref(),
        Some(QUEST),
        "wanted the id as the README names it where neither has a record here"
    );
    written(&skiff, GIVEN, &naming(GIVEN));
    assert_eq!(
        above().as_deref(),
        Some(GIVEN),
        "wanted the id given where only it has a record here"
    );
    written(&skiff, QUEST, &naming(QUEST));
    assert_eq!(
        above().as_deref(),
        Some(QUEST),
        "wanted the id named where it has a record of its own"
    );
    assert_eq!(
        skiff.places.above_of("---\nparent: null\n---\n# Top\n"),
        None,
        "wanted a README that names none above it to name none"
    );
}
