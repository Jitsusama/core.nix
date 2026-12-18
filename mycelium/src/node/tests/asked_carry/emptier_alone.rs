//! A machine that names a node as the one that empties it takes a
//! program's carry from that node's machine alone: its record says
//! which node it takes, a carry any other machine's program asks is
//! refused before a session is told, and an order is taken back
//! whoever empties, since that moves nothing. It names its maker's
//! node or one a file of root's on it names, and a program on the
//! machine it names moves its sessions as one on its maker does.

use std::time::Duration;

use super::*;
use crate::facts::StopsAndStarts;

/// Lays the file of skiff's emptiers as root would, naming
/// `names`, in a folder of its own beside what skiff keeps, and has
/// skiff's node read it there as this test's own: a test lays
/// nothing as root.
fn names_as_emptiers(skiff: &Shared<Memory>, names: &[&str]) {
    let kept = skiff.carries.parent().expect("the folder skiff keeps");
    let folder = kept.join("roots");
    fs::create_dir_all(&folder).expect("the folder");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).expect("its mode");
    let file = folder.join("emptied-by");
    let mut said = String::from("emptied-by\n");
    for one in names {
        said.push_str(one);
        said.push('\n');
    }
    fs::write(&file, said).expect("the file");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("its mode");
    let me = rustix::process::getuid().as_raw();
    skiff.stops_starts.emptiers_laid_at(&file, me);
}

/// Has skiff hear heron's node ask to empty it, and answers the
/// node skiff takes then: heron, a machine kestrel made as it made
/// skiff, is heard at two of skiff's readings saying that root
/// armed it and that it empties skiff, its word changed between
/// them. The readings are ten seconds apart by a clock held still,
/// since skiff's node reads anew which node it takes no oftener
/// than that.
async fn heron_heard_asking(skiff: &Shared<Memory>) -> Option<String> {
    let heard_saying = |minute: i64| {
        let mut heron = (skiff.store.machines().into_iter())
            .find(|one| one.name == "heron")
            .expect("heron stands in skiff's realm");
        let looked = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(minute);
        let word = StopsAndStarts::cordoning(looked, Vec::new());
        heron.stops_and_starts = Some(StopsAndStarts {
            armed: Some(true),
            ..word.emptying(Some(vec!["skiff".to_owned()]))
        });
        heron.made_by = Some("kestrel".to_owned());
        skiff.store.put_machine(&heron).expect("its word is kept");
        let now = jiff::Timestamp::now().as_millisecond();
        skiff.store.mark_linked("heron", now).expect("its link");
    };
    tokio::time::pause();
    heard_saying(0);
    tokio::time::advance(Duration::from_secs(10)).await;
    assert_eq!(
        skiff.emptied_by(),
        None,
        "heron is met at this reading and not yet seen to change"
    );
    heard_saying(1);
    tokio::time::advance(Duration::from_secs(10)).await;
    let taken = skiff.emptied_by();
    tokio::time::resume();
    taken
}

/// Has skiff take heron's node as the one that empties it: root's
/// file on skiff names heron ([`names_as_emptiers`]), and heron is
/// heard asking ([`heron_heard_asking`]).
async fn takes_heron_as_its_emptier(skiff: &Shared<Memory>) {
    names_as_emptiers(skiff, &["heron"]);
    assert_eq!(
        heron_heard_asking(skiff).await.as_deref(),
        Some("heron"),
        "skiff takes heron, which asks, is heard and is a machine its maker made"
    );
}

// The name grants a program on the machine named the carry of this
// machine's sessions, so a machine takes it on more than the word
// of the node that asks: a sibling that says root armed it and
// that it empties this machine is taken by none whose own root
// named it no emptier, and the machine's record names none.
#[tokio::test]
async fn a_machine_takes_no_node_that_roots_file_on_it_does_not_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let taken = heron_heard_asking(&machine).await;
    let said = serde_json::to_value(machine.measure()).expect("a record")["emptied_by"].clone();
    stops(&machine);
    assert_eq!(
        (taken, said),
        (None, Value::Null),
        "wanted skiff, with no file of root's naming heron, to take no emptier of it"
    );
}

// Root's file is read with each reading of which node the machine
// takes, so laying it, changing it and taking it away each hold
// from the next reading, with no restart: a node it doesn't name
// is taken by none, one it comes to name is taken once it is heard
// to ask, and one it names no more is let go.
#[tokio::test]
async fn a_machine_reads_anew_which_emptiers_roots_file_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    names_as_emptiers(&machine, &["wren"]);
    let unnamed = heron_heard_asking(&machine).await;
    names_as_emptiers(&machine, &["wren", "heron"]);
    let named = heron_heard_asking(&machine).await;
    names_as_emptiers(&machine, &[]);
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(10)).await;
    let after = machine.emptied_by();
    tokio::time::resume();
    stops(&machine);
    assert_eq!(
        (unnamed.as_deref(), named.as_deref(), after.as_deref()),
        (None, Some("heron"), None),
        "wanted heron taken only while root's file names it"
    );
}

// A node on a paid machine that is to empty a machine beside it has
// a program there ask each session's carry, as one on the maker
// does. Until this a machine took a program's carry on its maker's
// word alone, so such a node moved nothing. The machine takes it
// from the node its own record names as its emptier, tells its
// session who asked and keeps the carry naming that machine.
#[tokio::test]
async fn a_machines_node_carries_its_session_as_a_program_on_the_emptier_it_names_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    let herons = asked((QUEST, "tern"), "heron", (UNIT, WHY));
    let told = answered(&end, Ok(herons)).await;
    stops(&machine);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("wanted skiff's node to carry its session on at heron's asking: {told:?}");
    };
    assert_eq!(
        (&carried["step"], &carried["machine"], &carried["handed"]),
        (&json!("handed"), &json!("tern"), &json!(["7WRKR1"])),
        "wanted it answered as a carry handed to skiff's node: {carried}"
    );
    let why = format!("asked by {UNIT} on heron: {WHY}");
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("wanted its session told once: {steers:?}");
    };
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["why"], &steer["by"]),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!(why),
            &json!("node@skiff")
        ),
        "wanted its session told who asked, under its own node's name: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        line["askedBy"],
        json!({"machine": "heron", "unit": UNIT}),
        "wanted the kept line to name heron and the unit that asked: {line}"
    );
}

// The maker asks a carry only to a machine it gave the hypha, so
// its ask is kept as its word of that gift. An emptier that is not
// the maker gives no machine a hypha: its ask is no such word, and
// a session lands at its asking only where the maker has said the
// landing was given the hypha. Nothing is kept on the emptier's
// word, and no session is told.
#[tokio::test]
async fn an_emptier_that_is_not_its_maker_lands_a_session_only_where_its_maker_gave_the_hypha() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    nothing_said_given(dir.path());
    let herons = asked((QUEST, "tern"), "heron", (UNIT, WHY));
    let told = answered(&end, Ok(herons)).await;
    stops(&machine);
    assert_eq!(
        refused(&told),
        format!(
            "skiff carries 7WRKR1 at its emptier's asking only to a machine its maker said \
             was given {QUEST}, and \"tern\" isn't one: carry it to one that is, or ask on \
             its maker"
        ),
        "wanted heron's carry refused where kestrel never said tern was given the hypha"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
    assert!(
        !said_given(dir.path()).exists(),
        "and nothing is kept as given on heron's word"
    );
}

// A program on a machine the record names no emptier is refused as
// any asker that hands on no word the machine takes, in words that
// say whose word it takes and name nothing the asker chose.
#[tokio::test]
async fn a_program_on_a_machine_it_names_no_emptier_is_told_whose_word_it_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let herons = asked((QUEST, "tern"), "heron", (UNIT, WHY));
    let told = answered(&end, Ok(herons)).await;
    stops(&machine);
    assert_eq!(
        refused(&told),
        "skiff carries a session for a program only on the word of its maker or of an \
         emptier its record names, and this asker isn't believed to hand on either's \
         word: ask on one of those machines",
        "wanted heron, which skiff names no emptier, refused: {told:?}"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
}

// Every node that would empty a machine, or stop it, reads which
// node the machine takes in the machine's own record, so its node
// says it there: nothing while no node asks, and the asking node's
// machine once it takes one.
#[tokio::test]
async fn a_machines_record_says_the_node_it_takes_as_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let said = || serde_json::to_value(machine.measure()).expect("a record")["emptied_by"].clone();
    let before = said();
    takes_heron_as_its_emptier(&machine).await;
    let after = said();
    stops(&machine);
    assert_eq!(
        before,
        Value::Null,
        "wanted nothing said of an emptier while no node asks"
    );
    assert_eq!(
        after,
        json!("heron"),
        "wanted skiff's record to name heron once its node takes heron's"
    );
}

// Two nodes that judged themselves the one to empty a machine each
// ran a program over its sessions. While the machine names one of
// them, a carry a program on any other machine asks is refused
// before a session is told, in words that name the machine, the
// node it takes and what to wait for.
#[tokio::test]
async fn a_programs_carry_is_refused_while_the_machine_names_another_node_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    let told = answered(&end, Ok(asks("tern"))).await;
    stops(&machine);
    assert_eq!(
        refused(&told),
        "skiff is being emptied by heron's node, which alone moves its sessions until that \
         ends: ask again once skiff's own record names no emptier",
        "wanted kestrel's program refused while skiff names heron's node: {told:?}"
    );
    assert!(untold(dir.path()), "and its session is told nothing");
}

// A taking back moves no session, and a program that stood down
// must be able to take back what it ordered: so it is taken while
// the machine names another node, as it is while it names none.
#[tokio::test]
async fn an_order_is_taken_back_while_the_machine_names_another_node_its_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    takes_heron_as_its_emptier(&machine).await;
    let back = answered(&end, Ok(asks_with("", &json!({"withdrawn": true})))).await;
    stops(&machine);
    let Answer::Ok(Response::Carried(taken)) = &back else {
        panic!("wanted the taking back answered as one while skiff names heron: {back:?}");
    };
    assert_eq!(
        (&taken["step"], &taken["machine"]),
        (&json!("withdrawn"), &json!("tern")),
        "wanted it answered as taken back: {taken}"
    );
}
