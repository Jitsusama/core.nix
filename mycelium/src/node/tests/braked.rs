//! The tests of an agents' machine's brake: the mark beside its link that
//! keeps it on the build it runs, laid and lifted by its node at the word
//! of the machine that made it and of nobody else.
//!
//! KP0L6A a64e853f, 7 December 2026: a build said to go onward went
//! to every room in reach, seat rooms among them, and the one hold a
//! room had was a file its own account lays by hand. The machine that
//! made a room lays it over its link now, and lifts it the same way.

use super::carried::{asks_to_carry, carried, handed, heard, node, said};
use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::*;

/// What `machine` answers an ask that its mark be laid or lifted, said
/// as `said` says at its socket: what it answers as JSON, or why it
/// refused.
async fn asked_to_stay(machine: &Shared<Memory>, said: Value) -> Result<Value, String> {
    let asked = serde_json::from_value(json!({"Stays": said})).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Skiff, an agents' machine [`MAKER`] made that no person works on, asked
/// by the end of a link, keeping its marks in the folder that comes second.
fn skiff_a_machine(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    let links = dir.join("links");
    machine.builds.links.clone_from(&links);
    (machine, links)
}

/// What an agents' machine answers once its mark stands in `links`.
fn stands(links: &Path) -> Value {
    let mark = links.join("mycelium.stays");
    json!({"Stays": {"machine": "skiff", "stands": format!(
        "{} stands, and keeps skiff on the build it runs until its maker or its own socket \
         asks one of it",
        mark.display()
    )}})
}

/// The lines this test's thread said of a stay since line `before`.
fn said_of_stays(before: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.starts_with("stay ")).collect()
}

#[tokio::test]
async fn a_machines_mark_is_laid_and_lifted_at_the_word_its_makers_link_hands_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, links) = skiff_a_machine(dir.path());
    let mark = links.join("mycelium.stays");
    let before = crate::lines::said().len();
    let lay = json!({"machine": "skiff", "from": MAKER});
    assert_eq!(
        asked_to_stay(&machine, lay.clone()).await,
        Ok(stands(&links)),
        "laid, in a folder made for it, and read back as a build passed on would read it"
    );
    let laid = fs::read_to_string(&mark).expect("the mark is a file");
    let realm = &machine.realm;
    assert_eq!(
        laid,
        format!(
            "laid by this machine's node at the word of {MAKER}, which made it, as `mycelium \
             --realm {realm} stays skiff` asks there; `mycelium --realm {realm} stays skiff \
             --lift` from there, or removing this file, lifts it\n"
        ),
        "the mark says who had it laid, and each command as that machine types it"
    );
    assert_eq!(
        crate::take::passed::stays(&links, "skiff"),
        stands(&links)["Stays"]["stands"]
            .as_str()
            .map(str::to_owned),
        "what is answered is what holds a build passed on"
    );
    // One that stands is left as it stands, whoever laid it.
    fs::write(&mark, "laid by hand\n").expect("a hand lays its own");
    assert_eq!(asked_to_stay(&machine, lay).await, Ok(stands(&links)));
    assert_eq!(
        fs::read_to_string(&mark).ok().as_deref(),
        Some("laid by hand\n"),
        "a mark that stands isn't written over"
    );
    let lift = json!({"machine": "skiff", "lift": true, "from": MAKER});
    let lifted = Ok(json!({"Stays": {"machine": "skiff"}}));
    assert_eq!(asked_to_stay(&machine, lift.clone()).await, lifted);
    assert!(fs::symlink_metadata(&mark).is_err(), "the mark is gone");
    assert_eq!(
        asked_to_stay(&machine, lift).await,
        lifted,
        "one that doesn't stand is lifted as readily"
    );
    let by = format!(
        "by pid 31, of an account it doesn't name, in \
         /user.slice/user-1000.slice/session-4.scope, for {MAKER}"
    );
    let said = said_of_stays(before);
    assert_eq!(
        said.len(),
        8,
        "each ask is logged, and how it ended: {said:?}"
    );
    assert_eq!(
        (said[0].clone(), said[4].clone(), said[5].clone()),
        (
            format!("stay asked of skiff: to lay its mark, {by}"),
            format!("stay asked of skiff: to lift its mark, {by}"),
            format!("stay of skiff ended: no mark stands, asked {by}"),
        ),
        "with who asked, as the kernel says: {said:?}"
    );
    assert!(
        said[1].starts_with("stay of skiff ended: ") && said[1].contains(" stands, and keeps "),
        "and what stood after: {said:?}"
    );
}

/// Why an agents' machine refuses an asker that hands on no word of its
/// maker's.
const NO_MAKERS: &str = "skiff lays and lifts its mark only at the word of the machine that \
                         made it, handed on by the end of its link with that machine, and \
                         this asker isn't believed to hand on that machine's word";

#[tokio::test]
async fn a_machines_mark_is_laid_and_lifted_for_no_asker_but_the_end_of_its_makers_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, links) = skiff_a_machine(dir.path());
    let mark = links.join("mycelium.stays");
    let lay = |from: &str| json!({"machine": "skiff", "from": from});
    // A client says no machine asked: a session here, or a hand.
    let unsaid = asked_to_stay(&machine, json!({"machine": "skiff"})).await;
    assert_eq!(
        unsaid,
        Err(format!(
            "skiff lays and lifts its mark only at the word of the machine that made it, \
             which the end of its link with that machine hands on: ask at that machine, \
             `mycelium --realm {} stays skiff`",
            machine.realm
        )),
        "asked at its own socket, it says where to ask, by the command as it is typed there"
    );
    // A machine beside it, which its record doesn't name.
    assert_eq!(
        asked_to_stay(&machine, lay(BESIDE)).await,
        Err(NO_MAKERS.to_owned())
    );
    // Where sessions run as the node's account any of them opens this
    // socket and says its maker's name.
    machine.starts_apart = false;
    assert_eq!(
        asked_to_stay(&machine, lay(MAKER)).await,
        Err(NO_MAKERS.to_owned())
    );
    machine.starts_apart = true;
    // A fenced process is no link's end, whatever it says.
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_to_stay(&machine, lay(MAKER)).await,
        Err(NO_MAKERS.to_owned())
    );
    (machine.client, machine.client_started) = (end, began);
    // A link's end asks of its own machine alone.
    let other = json!({"machine": "wren", "from": MAKER});
    assert_eq!(
        asked_to_stay(&machine, other).await,
        Err(
            "a link's end asks a mark laid or lifted of its own machine alone, and this \
             names another than skiff"
                .to_owned()
        )
    );
    assert!(
        fs::symlink_metadata(&links).is_err(),
        "none of them laid a mark, or made a folder for one"
    );
    // Nor does one of them lift a mark that stands.
    assert_eq!(
        asked_to_stay(&machine, lay(MAKER)).await,
        Ok(stands(&links))
    );
    let lift = |from: &str| json!({"machine": "skiff", "lift": true, "from": from});
    assert_eq!(
        asked_to_stay(&machine, lift(BESIDE)).await,
        Err(NO_MAKERS.to_owned())
    );
    let unsaid = asked_to_stay(&machine, json!({"machine": "skiff", "lift": true})).await;
    assert!(unsaid.is_err(), "a session here lifts none: {unsaid:?}");
    assert!(mark.is_file(), "the mark stands as it was laid");
}

#[tokio::test]
async fn a_machine_that_keeps_no_maker_or_whose_maker_an_end_said_first_lays_no_mark() {
    for (keeps, attended) in [
        (Keeps::None, false),
        (Keeps::None, true),
        (Keeps::AsNoWorker, true),
        (Keeps::AsNoWorker, false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut machine, _) = a_machine(dir.path(), keeps, attended);
        let links = dir.path().join("links");
        machine.builds.links.clone_from(&links);
        assert_eq!(
            asked_to_stay(&machine, json!({"machine": "skiff", "from": MAKER})).await,
            Err(NO_MAKERS.to_owned()),
            "a machine this node doesn't read for itself as the one that made it, with a \
             person working here ({attended}) or none"
        );
        assert!(fs::symlink_metadata(&links).is_err(), "and no mark is laid");
    }
}

#[tokio::test]
async fn a_mark_that_cant_be_lifted_or_laid_is_said_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, links) = skiff_a_machine(dir.path());
    let mark = links.join("mycelium.stays");
    fs::create_dir_all(&mark).expect("a folder where the mark goes");
    let lift = json!({"machine": "skiff", "lift": true, "from": MAKER});
    let unlifted = asked_to_stay(&machine, lift).await.expect_err("a folder");
    let as_no_file = format!(
        "{} stands, as no file: a hold that can't be read for what it is holds",
        mark.display()
    );
    assert!(
        unlifted.starts_with("its mark couldn't be lifted: ")
            && unlifted.ends_with(&format!("; {as_no_file}")),
        "the asker is told the mark still holds: {unlifted}"
    );
    // Laid over what holds already, it is said as it holds.
    let lay = json!({"machine": "skiff", "from": MAKER});
    assert_eq!(
        asked_to_stay(&machine, lay.clone()).await,
        Ok(json!({"Stays": {"machine": "skiff", "stands": as_no_file}})),
    );
    // Where its folder can't be made, nothing is laid, and it says so.
    fs::remove_dir(&mark).expect("the folder goes");
    fs::remove_dir(&links).expect("and the marks' folder");
    fs::write(&links, "no folder").expect("a file in the folder's place");
    let unlaid = asked_to_stay(&machine, lay).await.expect_err("no folder");
    assert!(
        unlaid.starts_with("its mark couldn't be laid: "),
        "the asker is told it wasn't laid: {unlaid}"
    );
}

// KP0L6A a64e853f, 7 December 2026: the machine that made a room lays
// the mark that keeps it on its build over the link it dialled, whose
// end here is the build of the day it connected.
#[tokio::test]
async fn a_brake_asked_of_another_machine_is_handed_only_to_a_link_that_says_it_carries_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "takes": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let before = crate::lines::said().len();
    let brake = json!({"Stays": {"machine": "tern"}});
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = asks_to_carry(&shared, &brake) => refused,
    };
    assert_eq!(
        refused,
        json!({"Err": "tern's link here is too old to carry a brake's word"}),
        "the node answers the ask itself, and writes the link nothing"
    );
    // Another machine's link says it carries one, and is handed it as
    // it was asked; what that machine answers is what the asker hears.
    let newer = json!({"Carry": {"machine": "wren", "reopens": true, "stays": true}});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    for (ask, lift) in [(0, false), (1, true)] {
        let (asked, crosses) = if lift {
            (
                json!({"machine": "wren", "lift": true}),
                json!({"lift": true}),
            )
        } else {
            (json!({"machine": "wren"}), json!({}))
        };
        let asked = json!({"Stays": asked});
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        assert_eq!(
            handed(&mut lines, &mut asking).await,
            json!({"ask": ask, "asked": {"Stays": crosses}}),
            "a link that says it carries a brake's word is handed it"
        );
        let stands = json!({"Ok": {"Stays": {"machine": "wren", "stands": "as wren read it"}}});
        said(&mut writing, &json!({"ask": ask, "reply": stands.clone()})).await;
        assert_eq!(
            tokio::time::timeout(PATIENCE, asking).await,
            Ok(stands),
            "and its asker hears what the room read back"
        );
    }
    // The node's log says each ask, who asked and how it ended.
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.starts_with("stay ")).collect();
    assert_eq!(said.len(), 6, "an ask and its end, three times: {said:?}");
    assert!(
        said[0].starts_with("stay asked of tern: to lay its mark, by ")
            && said[1].starts_with(
                "stay of tern ended with no mark read back: tern's link here is too old to \
                 carry a brake's word, asked by "
            )
            && said[4].starts_with("stay asked of wren: to lift its mark, by ")
            && said[5].starts_with("stay of wren ended: as wren read it, asked by "),
        "{said:?}"
    );
}

// Council 000156: a lift asked at the room's own socket was told to
// run the command that lays the mark.
#[tokio::test]
async fn a_lift_asked_at_the_machines_own_socket_is_told_the_command_that_lifts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _) = skiff_a_machine(dir.path());
    let unsaid = asked_to_stay(&machine, json!({"machine": "skiff", "lift": true})).await;
    let why = unsaid.expect_err("a client here lifts none");
    let lifts = format!(
        "ask at that machine, `mycelium --realm {} stays skiff --lift`",
        machine.realm
    );
    assert!(
        why.ends_with(&lifts),
        "it says the command that lifts: {why}"
    );
}

// The command an agents' machine names is typed at another machine, whose
// shell and whose `mycelium` read each word of it: a machine named as no
// one plain word, which a command could read as an option, stands in it as
// `MACHINE`, in what the machine refuses and in the mark it lays.
#[tokio::test]
async fn a_worker_machine_named_as_no_plain_word_stands_as_machine_in_the_command_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, links) = skiff_a_machine(dir.path());
    skiff.machine = "-skiff".to_owned();
    let realm = skiff.realm.clone();
    let unsaid = asked_to_stay(&skiff, json!({"machine": "-skiff"})).await;
    let why = unsaid.expect_err("a client here lays none");
    assert!(
        why.ends_with(&format!(
            "ask at that machine, `mycelium --realm {realm} stays MACHINE`"
        )),
        "its name is no word of the command: {why}"
    );
    let lay = json!({"machine": "-skiff", "from": MAKER});
    let laid = asked_to_stay(&skiff, lay).await;
    assert!(laid.is_ok(), "its maker's word lays it: {laid:?}");
    let said = fs::read_to_string(links.join("mycelium.stays")).expect("the mark is a file");
    assert!(
        said.contains(&format!(
            "as `mycelium --realm {realm} stays MACHINE` asks there; `mycelium --realm {realm} \
             stays MACHINE --lift` from there"
        )),
        "nor of either command its mark says: {said:?}"
    );
}

// Council 000156: the test named for a maker an end said first laid
// no such mark. Where a person works a maker's start is believed
// marked or not, and a brake isn't: the node reads for itself that
// its record of the maker is one its own make laid.
#[tokio::test]
async fn a_machine_whose_maker_an_end_said_first_lays_no_mark_until_that_is_unsaid() {
    for attended in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut machine, _) = a_machine(dir.path(), Keeps::AsAWorker, attended);
        let links = dir.path().join("links");
        machine.builds.links.clone_from(&links);
        let said_first = dir.path().join("state").join("said-made-by");
        fs::write(&said_first, MAKER).expect("the mark that an end said it first");
        let lay = json!({"machine": "skiff", "from": MAKER});
        assert_eq!(
            asked_to_stay(&machine, lay.clone()).await,
            Err(NO_MAKERS.to_owned()),
            "a maker an end said first lays none, with a person here ({attended}) or none"
        );
        assert!(fs::symlink_metadata(&links).is_err(), "and no mark is laid");
        fs::remove_file(&said_first).expect("the mark goes");
        assert_eq!(
            asked_to_stay(&machine, lay).await,
            Ok(stands(&links)),
            "the mark alone refused it, with a person here ({attended}) or none"
        );
    }
}
