//! A wait for a hypha to reach a worker given a session on it, where
//! the worker holds another copy than this machine's of the README
//! of a hypha above the one given.

use serde_json::{Value, json};

use super::*;
use crate::share::tree::content;

/// The hypha straight above [`QUEST`], whose session leads it.
const LEAD: &str = "QEST-20261102-7KQ2MD";

/// The hypha above [`LEAD`].
const ELDER: &str = "QEST-20261021-3VNH8T";

/// A README, by the key its own hypha's ledger holds it under.
const OWN: &str = "record/README.md";

/// The text of a README of the machine's realm that names `parent`
/// above it, a hypha's id or `null`, and says `words`.
fn readme(parent: &str, words: &str) -> String {
    format!("---\nparent: {parent}\nrealm: work\n---\n# {words}\n")
}

/// The README of `hypha` as a wait for [`QUEST`] keys it.
fn keyed(hypha: &str) -> String {
    format!("{hypha}/{OWN}")
}

/// Writes the README of `hypha` on kestrel anew, under `parent`.
fn written_anew(places: &Places, hypha: &str, parent: &str) {
    let text = readme(parent, "Written since the worker took its copy");
    put(places.record(hypha).join("README.md"), &text);
}

/// Enters in the ledger of `hypha` each file kestrel holds of it, as
/// its link's look would, then that skiff, a worker, said it holds
/// `files` of it, as a worker's word is kept.
fn skiff_said(places: &Places, hypha: &str, files: BTreeMap<String, State>) {
    let mut held = places.ledgers().hold(hypha).expect("held");
    let shared = places.quest(hypha, &held.ledger);
    held.ledger.scan(&shared, "kestrel").expect("looked");
    held.ledger.read_by("skiff", files);
    held.keep().expect("kept");
}

/// Has skiff say it holds every file of `hypha` as kestrel does now.
fn skiff_holds_as_kestrel(places: &Places, hypha: &str) {
    let here = holds_here(places, hypha, "kestrel").expect("read");
    skiff_said(places, hypha, here);
}

/// Kestrel sharing [`QUEST`] under [`LEAD`], itself under [`ELDER`],
/// with skiff, a worker, given a session on it and heard holding the
/// hypha's own files as kestrel does.
fn kestrel_with_a_session_on_skiff(dir: &std::path::Path) -> Places {
    let places = places(dir);
    put(
        places.record(ELDER).join("README.md"),
        &readme("null", "Elder"),
    );
    put(
        places.record(LEAD).join("README.md"),
        &readme(ELDER, "Lead"),
    );
    put(
        places.record(QUEST).join("README.md"),
        &readme(LEAD, "Given"),
    );
    places.offer(QUEST, &[]).expect("shared");
    places
        .give_a_session("skiff", QUEST)
        .expect("a session given");
    assert_eq!(
        places.above_given("skiff", QUEST),
        [LEAD, ELDER],
        "wanted both hyphae above kept for the worker"
    );
    skiff_holds_as_kestrel(&places, QUEST);
    places
}

/// What a wait of ten seconds for [`QUEST`] to reach skiff, a worker,
/// answers.
fn waited(places: &Places) -> Reached {
    let mut clock = clock(true);
    clock.worker = true;
    let within = Duration::from_secs(10);
    reach(places, QUEST, ("kestrel", "skiff"), within, &mut clock).expect("waited")
}

/// What [`waited`] answers, as the line a share prints of it.
fn line(places: &Places) -> Value {
    serde_json::to_value(waited(places)).expect("a wait's answer is written as JSON")
}

/// Whether `line` says held, how many files it counted and how many
/// of them held, what it lacks and which READMEs above it names as
/// behind.
fn said(line: &Value) -> (&Value, &Value, &Value, Option<&Value>, Option<&Value>) {
    (
        &line["held"],
        &line["files"],
        &line["holding"],
        line.get("lacking"),
        line.get("above_behind"),
    )
}

// A hypha above is another live hypha's: its own session writes its
// README, which crosses by that hypha's own share. A session given
// a hypha under it reads whatever copy its machine holds, so a wait
// for the session's gift holds the worker to none it holds a copy
// of, whichever word of the worker's names that copy: the one kept
// while it held kestrel's own, or the one kept once it said another.
#[test]
fn a_sessions_gift_is_held_past_a_readme_above_that_its_worker_holds_another_copy_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_a_session_on_skiff(dir.path());
    skiff_holds_as_kestrel(&places, LEAD);
    skiff_holds_as_kestrel(&places, ELDER);
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (&json!(true), &json!(3), &json!(3), None, None),
        "wanted each README above counted and none named, held as kestrel holds it: {answered}"
    );

    written_anew(&places, LEAD, ELDER);
    let behind = json!([keyed(LEAD)]);
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (&json!(true), &json!(2), &json!(2), None, Some(&behind)),
        "wanted the gift held, the lead's README named behind and not counted: {answered}"
    );

    let another = State {
        hash: Some(content(b"what skiff holds of it\n").hash),
        ..State::default()
    };
    skiff_said(&places, LEAD, BTreeMap::from([(OWN.to_owned(), another)]));
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (&json!(true), &json!(2), &json!(2), None, Some(&behind)),
        "wanted the same once skiff names a copy that is none of kestrel's: {answered}"
    );
}

// A README above that no word of the worker's ever named is one it
// holds no copy of, so a session there would read none: it is lacked
// and must cross, beside one the worker holds another copy of.
#[test]
fn a_readme_above_that_its_worker_never_said_it_held_is_lacked_beside_one_behind() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_a_session_on_skiff(dir.path());
    skiff_holds_as_kestrel(&places, LEAD);
    written_anew(&places, LEAD, ELDER);
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (
            &json!(false),
            &json!(2),
            &json!(1),
            Some(&json!([keyed(ELDER)])),
            Some(&json!([keyed(LEAD)]))
        ),
        "wanted the README never held lacked alone, and the other named behind: {answered}"
    );
    assert_eq!(
        (&answered["reason"], &answered["why"]),
        (
            &json!("behind"),
            &json!(format!(
                "skiff holds 1 of {QUEST}'s 2 files at kestrel's versions after 10 s; it \
                 lacks {}",
                keyed(ELDER)
            ))
        ),
        "wanted the wait ended behind, in the words it ever says: {answered}"
    );
    assert_eq!(
        waited(&places).above_behind_said(),
        None,
        "wanted nothing said of a README above by a share that isn't held"
    );
}

// A wait keys a README above under its hypha's id, and a file of the
// hypha waited for under where it lies. Only the first is another
// hypha's file: one of the hypha's own named scratch that lies at
// `record/README.md` there is no README above, and reading a ledger
// by the folder it lies in would fail the wait.
#[test]
fn only_a_readme_keyed_under_a_hyphas_id_is_one_above() {
    let keys = [
        keyed(LEAD),
        OWN.to_owned(),
        format!("scratch/{OWN}"),
        format!("{LEAD}/record/attachments/README.md"),
    ];
    assert_eq!(
        keys.map(|key| above::above_of(&key).map(str::to_owned)),
        [Some(LEAD.to_owned()), None, None, None],
        "wanted a hypha above named by the first key alone"
    );
}

// Only a README above is another hypha's file. The given hypha's own
// README is the session's to write, so the worker is held to
// kestrel's version of it as of any file of the gift; and a worker
// given the hypha to write, whole, is held to each README above too.
#[test]
fn a_given_hyphas_own_readme_behind_is_lacked_and_a_gift_to_write_waits_for_each_above() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_a_session_on_skiff(dir.path());
    skiff_holds_as_kestrel(&places, LEAD);
    skiff_holds_as_kestrel(&places, ELDER);
    written_anew(&places, LEAD, ELDER);
    written_anew(&places, QUEST, LEAD);
    let behind = json!([keyed(LEAD)]);
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (
            &json!(false),
            &json!(2),
            &json!(1),
            Some(&json!([OWN])),
            Some(&behind)
        ),
        "wanted the hypha's own README lacked, and the lead's alone named behind: {answered}"
    );

    skiff_holds_as_kestrel(&places, QUEST);
    places
        .give_to_write("skiff", QUEST)
        .expect("given to write, whole");
    let answered = line(&places);
    assert_eq!(
        said(&answered),
        (&json!(false), &json!(3), &json!(2), Some(&behind), None),
        "wanted a worker given the hypha to write waited for the lead's README: {answered}"
    );
}

// A session that leaves for a worker so reads an older copy of its
// lead's README there, so the share that found it held says which,
// for whoever reads the log of the pass that asked it; and says
// nothing where the worker is held to every README above.
#[test]
fn a_share_held_past_a_readme_above_says_which_and_one_held_to_each_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel_with_a_session_on_skiff(dir.path());
    skiff_holds_as_kestrel(&places, LEAD);
    skiff_holds_as_kestrel(&places, ELDER);
    assert_eq!(
        waited(&places).above_behind_said(),
        None,
        "wanted nothing said of a worker held to each README above"
    );

    written_anew(&places, LEAD, ELDER);
    written_anew(&places, ELDER, "null");
    let says = format!(
        "skiff holds {QUEST} and, above it, another copy than this machine's of {}, {}: the \
         wait counts a README above as held where a worker given a session holds any copy \
         of it, and a session there reads the worker's copy until this machine's lands",
        keyed(ELDER),
        keyed(LEAD)
    );
    assert_eq!(
        waited(&places).above_behind_said(),
        Some(says),
        "wanted the share to say which READMEs above the worker holds another copy of"
    );
}
