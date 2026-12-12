//! The acts a machine declares: fixed commands, each by a name, that
//! its node runs for whoever asks the name. The person, 11 December
//! 2026: "we need to support running commands across machines
//! connected to the mycelium", having just run one by hand as root
//! on a machine of his to let a cell use it. A run already crosses machines, as an
//! account; what it could not do is what only root may, and no
//! asker's word may ever reach root. So an act is a
//! name and nothing else: the words it runs are the machine's own,
//! read from the declaration only root writes
//! ([`crate::declared::sealed`]), their first a program by its whole
//! path, and how they reach root is theirs to hold, as the machine's
//! configuration lays it. The node knows no such road: it runs the
//! words exactly, as its own account, through no shell.
//!
//! The words are believed as the rest of that file is: whoever may
//! write it may write anything the node does, so the node looks at no
//! program it names. One in a system's profile, which root alone
//! writes, stays the same word across builds, so a switch that
//! changes nothing of an act leaves the declaration as it was and
//! starts no node again; root's reach from there is bound by what the
//! configuration grants the account, never by the node.
//!
//! One act of a name runs on a machine at a time ([`Going`]): twenty
//! cells that meet one deaf watcher must not end it twenty times.
//! Nothing is queued and nothing is asked again, here or anywhere.
//! Where its machine declares how far apart an act's runs are held
//! (`apart_s`), the next of its name waits that long past the last's
//! end as well, as `acts/apart.rs` counts it.

mod apart;
#[cfg(test)]
mod left_out;

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;

/// The most letters an act's name holds.
pub const NAME_MOST: usize = 64;

/// The most names a refusal says of the acts a machine declares.
const SAID_MOST: usize = 16;

/// What a refusal no ask mends ends with. What is wrong there is the
/// machine's configuration or its node's age, which is no asker's to
/// mend and nothing the person is asked for by default: a session
/// says it where its work is ordered. Such a refusal says first what
/// would mend it and that this is for whoever keeps the machine to
/// bring about, then that no ask runs the act until then, so a
/// session tries no other road.
pub const TELLS: &str = "a session that meets this tells its orchestrator, as a finding";

/// What refuses a name that is none an act goes by ([`named`]),
/// ending with the ask that works.
pub const UNNAMED: &str = "an act's name is one to 64 small letters, digits and dashes: ask \
                           one its machine declares, as `mycelium act NAME --on MACHINE`";

/// What refuses a run that says it is an act and names a command too:
/// neither is run, since which was meant is not the node's to choose.
/// It ends with the ask that works.
pub const NAMES_A_COMMAND: &str = "an act runs the words its machine declares and no others: \
                                   this ask names a command too, so nothing is run; ask the \
                                   act by its name alone, as `mycelium act NAME --on MACHINE`";

/// How a refusal of the act `name` on `machine` that an ask later mends
/// ends: the ask that works, lettered with the act's own name and its
/// machine's, since exactly that was asked and the name passed for one
/// ([`named`]). Each such refusal reads it from here, so the call is
/// written once.
fn asked_as(name: &str, machine: &str) -> String {
    format!("as `mycelium act {name} --on {machine}`")
}

/// Whether `name` is one an act goes by: one to [`NAME_MOST`] small
/// letters, digits and dashes. It is said in refusals and kept in
/// records, so it holds nothing that breaks a line.
#[must_use]
pub fn named(name: &str) -> bool {
    let letter = |one: u8| one.is_ascii_lowercase() || one.is_ascii_digit() || one == b'-';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(letter)
}

/// Whether `said` could say who asks an act, as another machine's
/// node carries it: a cell's address or a session's id, one to
/// [`NAME_MOST`] letters, digits and dashes. It is kept in records
/// and said in refusals a model may read, so a carried asker in any
/// other shape is kept as none.
#[must_use]
pub fn asker_said(said: &str) -> bool {
    let letter = |one: u8| one.is_ascii_alphanumeric() || one == b'-';
    !said.is_empty() && said.len() <= NAME_MOST && said.bytes().all(letter)
}

/// An act as a machine declares it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Act {
    /// The words it runs, the first a program by its whole path.
    pub runs: Vec<String>,
    /// What it does, in a line, for whoever lists the acts.
    #[serde(default)]
    pub does: Option<String>,
    /// How many seconds its runs are held apart, where it names any:
    /// a whole number above none. A row that says the key in any
    /// other shape is no act ([`declared`]).
    #[serde(default, deserialize_with = "apart::declared")]
    pub apart_s: Option<NonZeroU32>,
}

/// The one key of a machine's declaration this reads, beside all a
/// [`crate::declared::Declared`] holds, which it leaves unread.
#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    acts: BTreeMap<String, serde_json::Value>,
}

/// The acts the configuration at `file` declares, by name: its `acts`,
/// each `{"runs": [words], "does": "a line", "apart_s": seconds}`, the
/// last two left out where it names none. They are taken only
/// from a file no account but `declarers` can change, as a fence's
/// launcher is ([`crate::declared::launcher`]), and no program they
/// name is looked at. A row whose name is
/// none ([`named`]), that isn't in this shape, as one whose `apart_s`
/// is no whole number above none, or that runs no words is
/// left out, never the others; a file that says no `acts`, or isn't
/// JSON, declares none. A row left out for its `apart_s` is said on
/// the node's log with what the key held, at each read, so whoever
/// declared it reads the cause on that machine and not only an act
/// that is missing. A pipe in the file's place is never waited on.
///
/// # Errors
///
/// When the file isn't sealed so, can't be read or has given the node
/// no answer yet, saying why and no more: what refuses an act for it
/// names the machine whose it is to mend, as its asker knows ([`asked`]).
pub fn declared(file: &Path, declarers: &[u32]) -> Result<BTreeMap<String, Act>, String> {
    let text = crate::declared::text_sealed(file, declarers)?;
    let said =
        serde_json::from_slice::<Said>(&text).map_or_else(|_| BTreeMap::new(), |said| said.acts);
    Ok(said
        .into_iter()
        .filter(|(name, _)| named(name))
        .filter_map(|(name, row)| {
            if let Some(held) = apart::unread(&row) {
                said!(
                    "the act {name} isn't read, so it's left out: its `apart_s` holds {held}, \
                     and the seconds its runs are held apart are a whole number from 1 to \
                     4294967295, or the key is left out"
                );
            }
            Some((name, serde_json::from_value::<Act>(row).ok()?))
        })
        .filter(|(_, act)| !act.runs.is_empty())
        .collect())
}

/// The act `name` as the configuration at `file` declares it for
/// `machine` ([`declared`]): the words it runs, exactly those, with
/// nothing of an asker's among them, and how far apart its runs are
/// held where it names that.
///
/// # Errors
///
/// When the name is none an act goes by, the file isn't sealed, it
/// declares no act of that name, saying those it does, or the act's
/// first word is no whole path, which would be found by where the
/// node happens to stand. Each that no ask mends says what would,
/// that it is for whoever keeps `machine` to bring about, never "this
/// machine", since its asker may stand on another, and who is told
/// ([`TELLS`]).
pub fn asked(file: &Path, name: &str, declarers: &[u32], machine: &str) -> Result<Act, String> {
    if !named(name) {
        return Err(UNNAMED.to_owned());
    }
    let all = declared(file, declarers).map_err(|why| untaken(file, &why, machine))?;
    let Some(act) = all.get(name) else {
        return Err(undeclared(machine, name, &all));
    };
    let program = act.runs.first().map_or("", String::as_str);
    if !Path::new(program).is_absolute() {
        return Err(format!(
            "{machine}'s act {name} runs {program}, which is no whole path, so it isn't \
             run. What mends it is its declaration naming that program by its whole path, \
             in {machine}'s configuration, which is for whoever keeps {machine} to bring \
             about. No ask runs {name} there until then: {TELLS}"
        ));
    }
    Ok(act.clone())
}

/// What refuses an act on `machine` whose declaration at `file` isn't
/// taken, for `why`: what would mend it, whose that is and who is told
/// ([`TELLS`]). A file that has given the node no answer yet is mended by
/// its disk answering, and any other by the configuration that lays it.
fn untaken(file: &Path, why: &str, machine: &str) -> String {
    let mends = if why == crate::declared::UNANSWERED {
        format!(
            "the disk that file lies on answering {machine}'s node, which has read nothing \
             of it since it started"
        )
    } else {
        format!("{machine}'s configuration, which lays that file")
    };
    format!(
        "what {} declares can't name an act: {why}. What mends it is {mends}, and that is \
         for whoever keeps {machine} to bring about. No ask runs an act there until then: \
         {TELLS}",
        file.display()
    )
}

/// What refuses the act `name` on `machine`, which declares `all` and
/// none of that name: the names it does declare, the first
/// [`SAID_MOST`] as they sort, then the ask that works for one of
/// them, its name left for the asker to choose, so no session runs an
/// act nobody chose; where it declares none no ask works, so it says
/// what would mend that, whose it is and who is told ([`TELLS`]).
fn undeclared(machine: &str, name: &str, all: &BTreeMap<String, Act>) -> String {
    if all.is_empty() {
        return format!(
            "{machine} declares no acts, so none named {name}. What mends it is \
             {machine}'s configuration declaring one, which is for whoever keeps \
             {machine} to bring about. No ask runs an act there until then: {TELLS}"
        );
    }
    let names: Vec<&str> = all.keys().take(SAID_MOST).map(String::as_str).collect();
    let more = match all.len() - names.len() {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    format!(
        "{machine} declares no act named {name}; it declares: {}{more}; ask one of those \
         by its name, as `mycelium act NAME --on MACHINE`",
        names.join(", ")
    )
}

/// The acts running on this machine now, each by its name with who
/// asked it: what holds a machine to one act of a name at a time.
/// With them, when each last ended here, which holds apart the runs
/// of an act whose machine declares that (`apart_s`).
#[derive(Debug, Default)]
pub struct Going(Mutex<Kept>);

/// What [`Going`] keeps under its one lock, so an act is taken as
/// running and judged by when its last ended in one step.
#[derive(Debug, Default)]
struct Kept {
    /// Who asked each act running now, by its name.
    asked_by: BTreeMap<String, String>,
    /// When this node started and when each act last ended.
    ends: apart::Ends,
}

impl Going {
    /// Takes the act `name` as running here on `machine`, asked by
    /// `asker`, as a refusal says who asked: a cell's address, or the
    /// person. It runs until what this answers is dropped, and its
    /// end is kept then. `apart` is the seconds its machine declares
    /// its runs are held apart, where it names any.
    ///
    /// # Errors
    ///
    /// When an act of that name runs here now, saying who asked that
    /// one, or when fewer seconds than `apart` have passed since its
    /// last ended here, or since this node started where it has run
    /// none, saying which it counts from, when that was and the
    /// second to ask it again at. Each ends with the ask that works
    /// ([`asked_as`]): it is never queued and never begun twice.
    pub fn begin(
        self: &Arc<Self>,
        name: &str,
        asker: &str,
        machine: &str,
        apart: Option<NonZeroU32>,
    ) -> Result<Held, String> {
        let mut going = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(first) = going.asked_by.get(name) {
            // «Once that one ends» alone would send an act held apart
            // straight into the refusal below, and no second can be
            // said of an end that hasn't come. The run going may mend
            // what this ask met, so it is told to look again first:
            // told only when to ask, each cell refused would ask.
            let then = apart.map_or_else(
                || "so ask it again once that one ends".to_owned(),
                |apart| {
                    format!(
                        "and that run may mend what this ask is for, so look again once \
                         it ends; where it still stands it runs no sooner than {apart} s \
                         after that end, and an ask before then is told the second"
                    )
                },
            );
            return Err(format!(
                "{machine} runs {name} now, asked by {first}: nothing is queued, {then}, {}",
                asked_as(name, machine)
            ));
        }
        let now = jiff::Timestamp::now();
        if let Some(why) = apart.and_then(|apart| going.ends.refuses(machine, name, apart, now)) {
            return Err(why);
        }
        going.asked_by.insert(name.to_owned(), asker.to_owned());
        Ok(Held {
            going: Arc::clone(self),
            name: name.to_owned(),
        })
    }
}

/// An act taken as running ([`Going::begin`]), until this is dropped,
/// which is kept as when the act ended.
#[derive(Debug)]
pub struct Held {
    going: Arc<Going>,
    name: String,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut going = self.going.0.lock().unwrap_or_else(PoisonError::into_inner);
        going.asked_by.remove(&self.name);
        going.ends.ended(&self.name, jiff::Timestamp::now());
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    /// What a refusal no asker can mend ends with.
    const TELLS: &str = "a session that meets this tells its orchestrator, as a finding";

    /// The accounts a test's declaration is sealed by: root, the account a
    /// build's sandbox shows root as, and the test's own, which wrote it.
    pub(super) fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    /// A machine's declaration in `folder` whose `acts` are `acts`,
    /// beside what a declaration says of its machine already.
    pub(super) fn declaring(folder: &Path, acts: &serde_json::Value) -> PathBuf {
        let file = folder.join("declared.json");
        let said = json!({
            "reach": [], "outlives": [], "costs_money": false, "taints": [],
            "acts": acts,
        });
        fs::write(&file, said.to_string()).expect("the declaration is written");
        file
    }

    /// The words alone of the act `name` as `file` declares it
    /// ([`asked`]), for the cases that read nothing else of it.
    fn words(
        file: &Path,
        name: &str,
        declarers: &[u32],
        machine: &str,
    ) -> Result<Vec<String>, String> {
        asked(file, name, declarers, machine).map(|act| act.runs)
    }

    // An act that is only missing says nothing of why, and whoever
    // declared it reads the node's log on its machine, not this source:
    // so the line names the row and what its key held, cut so that no
    // row fills the log.
    #[test]
    fn a_row_left_out_for_its_seconds_apart_is_said_on_the_log_with_what_it_held() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let long = "9".repeat(80);
        let file = declaring(
            folder.path(),
            &json!({
                "wake-watcher": {"runs": ["/bin/true"], "apart_s": 0},
                "mend-clock": {"runs": ["/bin/true"], "apart_s": long},
                "says-so": {"runs": "no list", "apart_s": 600},
                "frees": {"runs": ["/bin/true"]},
            }),
        );
        let before = crate::lines::said().len();
        let all = declared(&file, &declarers()).expect("a sealed file is read");
        assert_eq!(
            all.keys().collect::<Vec<_>>(),
            ["frees"],
            "a row whose seconds apart are in no shape is no act, and the one beside it \
             stands"
        );
        let opening = "9".repeat(63);
        assert_eq!(
            crate::lines::said()[before..],
            [
                format!(
                    "the act mend-clock isn't read, so it's left out: its \"apart_s\" holds \
                     \"{opening}..., and the seconds its runs are held apart are a whole \
                     number from 1 to 4294967295, or the key is left out"
                ),
                "the act wake-watcher isn't read, so it's left out: its \"apart_s\" holds 0, \
                 and the seconds its runs are held apart are a whole number from 1 to \
                 4294967295, or the key is left out"
                    .to_owned(),
            ],
            "each row left out for its `apart_s` leaves one line saying what the key \
             held, cut at 64 letters, and a row left out for another cause leaves none"
        );
    }

    // The seconds are the row's to name, and both ends of what a row
    // may name are read. A row that names none is held apart by
    // nothing, as every act from before the key is.
    #[test]
    fn an_act_says_how_far_apart_its_runs_are_held_only_where_its_row_names_seconds() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = declaring(
            folder.path(),
            &json!({
                "wake-watcher": {"runs": ["/bin/true"], "apart_s": 600},
                "mend-clock": {"runs": ["/bin/true"], "does": "sets the clock"},
                "held-longest": {"runs": ["/bin/true"], "apart_s": 4_294_967_295_u32},
                "held-shortest": {"runs": ["/bin/true"], "apart_s": 1},
            }),
        );
        for (name, seconds) in [("held-longest", u32::MAX), ("held-shortest", 1)] {
            assert_eq!(
                asked(&file, name, &declarers(), "kestrel").map(|act| act.apart_s),
                Ok(NonZeroU32::new(seconds)),
                "a row that names {seconds} seconds, an end of what a row may name, is read"
            );
        }
        assert_eq!(
            asked(&file, "wake-watcher", &declarers(), "kestrel").map(|act| act.apart_s),
            Ok(NonZeroU32::new(600)),
            "a row that names whole seconds above none holds its runs that far apart"
        );
        assert_eq!(
            asked(&file, "mend-clock", &declarers(), "kestrel").map(|act| act.apart_s),
            Ok(None),
            "and a row that leaves the key out holds them apart by nothing"
        );
    }

    #[test]
    fn a_declared_act_gives_the_words_its_machine_declares_and_no_others() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        // The words a system's module and a Mac's write for an act.
        let unit = [
            "/run/current-system/sw/bin/systemctl",
            "start",
            "--wait",
            "--no-ask-password",
            "mycelium-act-wake-watcher.service",
        ];
        let file = declaring(
            folder.path(),
            &json!({
                "wake-watcher": {"runs": unit, "does": "wakes the watcher"},
                "mend-clock": {"runs": ["/run/current-system/sw/bin/mycelium-acts-mend-clock"]},
            }),
        );
        assert_eq!(
            words(&file, "wake-watcher", &declarers(), "kestrel"),
            Ok(unit.map(str::to_owned).to_vec()),
            "an act runs exactly the words declared for its name, a program in the \
             system's profile among them, which the node looks for nowhere"
        );
        assert_eq!(
            words(&file, "mend-clock", &declarers(), "kestrel"),
            Ok(vec![
                "/run/current-system/sw/bin/mycelium-acts-mend-clock".to_owned()
            ]),
            "an act that says no `does` is one all the same, of one word"
        );
    }

    #[test]
    fn an_act_no_declaration_names_is_refused_saying_those_it_does() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = declaring(
            folder.path(),
            &json!({
                "wake-watcher": {"runs": ["/bin/true"]},
                "mend-clock": {"runs": ["/bin/true"], "does": "sets the clock"},
            }),
        );
        assert_eq!(
            words(&file, "wake", &declarers(), "kestrel"),
            Err(
                "kestrel declares no act named wake; it declares: mend-clock, wake-watcher; \
                 ask one of those by its name, as `mycelium act NAME --on MACHINE`"
                    .to_owned()
            ),
            "a name no act goes by here is refused with the names that are, as they sort, \
             ending with the ask that works"
        );
        let none = format!(
            "kestrel declares no acts, so none named wake. What mends it is kestrel's \
             configuration declaring one, which is for whoever keeps kestrel to bring \
             about. No ask runs an act there until then: {TELLS}"
        );
        let empty = declaring(folder.path(), &json!({}));
        assert_eq!(
            words(&empty, "wake", &declarers(), "kestrel"),
            Err(none.clone()),
            "a machine declaring no act says so, what mends it, whose that is and who is \
             told"
        );
        for unread in [
            json!({"reach": [], "costs_money": false}).to_string(),
            json!({"acts": ["wake"]}).to_string(),
            "not JSON at all".to_owned(),
        ] {
            fs::write(&empty, &unread).expect("the declaration is written");
            assert_eq!(
                words(&empty, "wake", &declarers(), "kestrel"),
                Err(none.clone()),
                "a declaration that says no acts by name declares none: {unread}"
            );
        }
    }

    #[test]
    fn a_refusal_says_the_first_sixteen_names_and_how_many_more() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let rows = |count: usize| {
            let acts: serde_json::Map<String, serde_json::Value> = (0..count)
                .map(|at| (format!("act-{at:02}"), json!({"runs": ["/bin/true"]})))
                .collect();
            let file = declaring(folder.path(), &serde_json::Value::Object(acts));
            words(&file, "wake", &declarers(), "kestrel").expect_err("it declares no wake")
        };
        let sixteen = rows(16);
        assert!(
            sixteen.ends_with(
                "act-14, act-15; ask one of those by its name, as `mycelium act NAME --on \
                 MACHINE`"
            ),
            "sixteen names are all said, and no more counted: {sixteen}"
        );
        let seventeen = rows(17);
        assert!(
            seventeen.ends_with(
                "act-14, act-15, and 1 more; ask one of those by its name, as `mycelium \
                 act NAME --on MACHINE`"
            ),
            "of seventeen, sixteen are said and the one left is counted: {seventeen}"
        );
    }

    #[test]
    fn a_row_out_of_shape_is_left_out_and_never_the_others() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let long = "a".repeat(NAME_MOST + 1);
        let file = declaring(
            folder.path(),
            &json!({
                "Wake": {"runs": ["/bin/true"]},
                "wake watcher": {"runs": ["/bin/true"]},
                "wake_watcher": {"runs": ["/bin/true"]},
                long: {"runs": ["/bin/true"]},
                "runs-nothing": {"runs": []},
                "runs-a-line": {"runs": "/bin/true now"},
                "says-no-runs": {"does": "nothing"},
                "is-a-number": 7,
                "mend-clock": {"runs": ["/bin/true"]},
            }),
        );
        let all = declared(&file, &declarers()).expect("the file is sealed");
        assert_eq!(
            all.keys().collect::<Vec<_>>(),
            ["mend-clock"],
            "only the row in shape is an act: a name that is none, no words, words that \
             are no list, a row with none and one that is no row are each left out"
        );
    }

    #[test]
    fn a_name_that_is_none_is_refused_before_any_file_is_read() {
        let nowhere = Path::new("/no-such-folder/of-mycelium/declared.json");
        for name in ["", "Wake", "wake watcher", "wake;true", "wake\n", "../wake"] {
            assert_eq!(
                words(nowhere, name, &declarers(), "kestrel"),
                Err(UNNAMED.to_owned()),
                "{name:?} is no name an act goes by, and is refused as that"
            );
        }
        assert!(
            UNNAMED.ends_with("as `mycelium act NAME --on MACHINE`"),
            "the refusal ends with the ask that works: {UNNAMED}"
        );
        assert!(named(&"a".repeat(NAME_MOST)), "a name of 64 letters is one");
        assert!(!named(&"a".repeat(NAME_MOST + 1)), "one of 65 is none");
        assert!(
            named("wake-watcher-2"),
            "small letters, digits and dashes are a name"
        );
    }

    #[test]
    fn an_asker_carried_is_one_only_in_the_shape_of_an_address_or_an_id() {
        for said in ["K3STR1", "k3str1", "01a1-b2c3", &"A".repeat(NAME_MOST)] {
            assert!(
                asker_said(said),
                "{said:?} could be a cell's address or a session's id"
            );
        }
        let long = "A".repeat(NAME_MOST + 1);
        for said in [
            "",
            "the person",
            "K3STR1\n",
            "K3STR1.",
            "K\u{e9}STR1",
            &long,
        ] {
            assert!(
                !asker_said(said),
                "{said:?} is no address and no id, so it is kept as no asker"
            );
        }
    }

    #[test]
    fn an_act_whose_first_word_is_no_whole_path_is_refused_and_any_whole_one_is_taken() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = declaring(
            folder.path(),
            &json!({
                "mend-clock": {"runs": ["mend", "now"]},
                "wake-watcher": {"runs": ["/no-such-folder/of-mycelium/wake"]},
            }),
        );
        assert_eq!(
            words(&file, "mend-clock", &declarers(), "kestrel"),
            Err(format!(
                "kestrel's act mend-clock runs mend, which is no whole path, so it isn't \
                 run. What mends it is its declaration naming that program by its whole \
                 path, in kestrel's configuration, which is for whoever keeps kestrel to \
                 bring about. No ask runs mend-clock there until then: {TELLS}"
            )),
            "a program found by where the node stands is never run as an act"
        );
        assert_eq!(
            words(&file, "wake-watcher", &declarers(), "kestrel"),
            Ok(vec!["/no-such-folder/of-mycelium/wake".to_owned()]),
            "a whole path is taken as declared, there or not: the node looks at no \
             program, and one that is gone fails as it starts"
        );
    }

    #[test]
    fn a_declaration_another_account_may_change_names_no_act() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = declaring(
            folder.path(),
            &json!({"wake-watcher": {"runs": ["/bin/true"]}}),
        );
        let refused = |declarers: &[u32], how: &str| {
            let why = crate::declared::sealed(&file, declarers)
                .expect_err("the declaration is one another account may change");
            assert_eq!(
                words(&file, "wake-watcher", declarers, "kestrel"),
                Err(format!(
                    "what {} declares can't name an act: {why}. What mends it is \
                     kestrel's configuration, which lays that file, and that is for \
                     whoever keeps kestrel to bring about. No ask runs an act there until \
                     then: {TELLS}",
                    file.display()
                )),
                "{how}: the refusal names the file, why it is unfit, what mends it, whose \
                 that is and who is told"
            );
        };
        // Sealed by root alone, the file this test's account wrote is one
        // an account that is no declarer can change.
        refused(&[0], "owned by an account that is no declarer");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("it is opened");
        refused(&declarers(), "written by any account");
    }

    // A file that has given the node no answer is no fault of the
    // configuration that lays it, so its refusal names the disk instead.
    #[test]
    fn an_act_whose_declaration_gave_no_answer_is_mended_by_its_disk_answering() {
        let why = "its file has given no answer, and no reading of it is kept";
        assert_eq!(
            untaken(Path::new("/etc/skiff/declared.json"), why, "kestrel"),
            format!(
                "what /etc/skiff/declared.json declares can't name an act: its file has \
                 given no answer, and no reading of it is kept. What mends it is the disk \
                 that file lies on answering kestrel's node, which has read nothing of it \
                 since it started, and that is for whoever keeps kestrel to bring about. \
                 No ask runs an act there until then: {TELLS}"
            )
        );
    }

    // Our council 000073: a node reads the acts its machine declares
    // on the thread that serves it, as an act is asked, and the read
    // opened whatever stood at the path and waited on it. A pipe its
    // declarer owns is sealed as a file is, so one laid there held
    // the whole node at the next act asked.
    #[test]
    fn a_pipe_where_acts_are_declared_names_no_act_and_is_never_waited_on() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        crate::stand_in::piped::lay(&file);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it is its own");
        let came = crate::stand_in::piped::read_apart(&file, |file| {
            declared(file, &declarers()).map(|acts| acts.len())
        });
        assert_eq!(
            came,
            Some(Err("it can't be read: it isn't a plain file".to_owned())),
            "a pipe is never waited on and names no act, the refusal saying what stands there"
        );
    }

    #[test]
    fn one_act_of_a_name_runs_at_a_time_and_another_name_beside_it() {
        let going = Arc::new(Going::default());
        let first = going
            .begin("wake-watcher", "K3STR1", "kestrel", None)
            .expect("nothing of that name runs yet");
        assert_eq!(
            going.begin("wake-watcher", "T3RN22", "kestrel", None).err(),
            Some(
                "kestrel runs wake-watcher now, asked by K3STR1: nothing is queued, so \
                 ask it again once that one ends, as `mycelium act wake-watcher --on \
                 kestrel`"
                    .to_owned()
            ),
            "a second of the name is refused, saying who asked the one that runs and \
             the ask that works, lettered with the act's own name and its machine's"
        );
        let other = going.begin("mend-clock", "T3RN22", "kestrel", None);
        assert!(
            other.is_ok(),
            "an act of another name runs beside it: {other:?}"
        );
        drop(first);
        let again = going.begin("wake-watcher", "T3RN22", "kestrel", None);
        assert!(
            again.is_ok(),
            "once the first ended the name runs again: {again:?}"
        );
    }

    // The seconds are read at each ask and the end of every run is
    // kept whatever it was asked with, so an act that ran before its
    // machine named any is held from that run once it names them. An
    // ask refused holds nothing: it is neither queued nor running.
    #[test]
    fn an_act_held_apart_waits_past_its_last_end_and_one_naming_no_seconds_never_does() {
        let going = Arc::new(Going::default());
        let hour = NonZeroU32::new(3600);
        let fresh = going.begin("wake-watcher", "K3STR1", "kestrel", hour);
        assert!(
            fresh.as_ref().is_err_and(|why| why.starts_with(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, and its node, which has run none since it started at "
            )),
            "an act held an hour apart is refused by what has run none of it and \
             started this instant: {fresh:?}"
        );
        let free = going
            .begin("wake-watcher", "K3STR1", "kestrel", None)
            .expect("asked with no seconds named, the same name is held by nothing");
        assert_eq!(
            going.begin("wake-watcher", "T3RN22", "kestrel", hour).err(),
            Some(
                "kestrel runs wake-watcher now, asked by K3STR1: nothing is queued, and \
                 that run may mend what this ask is for, so look again once it ends; \
                 where it still stands it runs no sooner than 3600 s after that end, and \
                 an ask before then is told the second, as `mycelium act wake-watcher \
                 --on kestrel`"
                    .to_owned()
            ),
            "asked while one of its name runs, an act held apart is told that run may \
             mend what it met, that it waits past that one's end, and that an ask \
             sooner is told the second"
        );
        drop(free);
        let after = going.begin("wake-watcher", "T3RN22", "kestrel", hour);
        assert!(
            after.as_ref().is_err_and(|why| why.starts_with(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at "
            )),
            "a run's end is kept as it is let go, whatever it was asked with, and an ask \
             made after it inside the seconds is told the second, as the refusal \
             before said it would be: {after:?}"
        );
        assert!(
            after
                .as_ref()
                .is_err_and(|why| why.contains("where it still stands, ask it again at ")),
            "with the second to ask it again at, where what it met still stands: {after:?}"
        );
        let unheld = going.begin("wake-watcher", "T3RN22", "kestrel", None);
        assert!(
            unheld.is_ok(),
            "an ask refused holds no name as running: {unheld:?}"
        );
    }
}
