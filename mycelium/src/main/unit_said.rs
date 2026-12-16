//! What a node's unit said of its start in the node's environment,
//! and the node started again with each said as its flag instead.

use std::io;
use std::path::Path;

use mycelium::place::HARNESS_STATE;

use super::Node;

/// The variable a node's unit names the queue's record another account
/// keeps in, as `--queue-record` names it: a unit starts whichever build
/// its link names, and a build from before the flag refuses it and
/// reads past the variable.
const QUEUE_RECORD_SAID: &str = "MYCELIUM_QUEUE_RECORD";

/// The variable a node's unit names its stops folder in, as `--stops`
/// names it, for the same reason ([`QUEUE_RECORD_SAID`]).
const STOPS_SAID: &str = "MYCELIUM_STOPS";

/// The variable a node's unit names the folder of its holds' lines
/// in, as `--holds-kept` names it, for the same reason
/// ([`QUEUE_RECORD_SAID`]).
pub(super) const HOLDS_KEPT_SAID: &str = "MYCELIUM_HOLDS_KEPT";

/// The variable a node's unit says in that it begins no session
/// again after a boot, as `--boot-begins-none` says it, for the same
/// reason ([`QUEUE_RECORD_SAID`]).
const BOOT_BEGINS_NONE_SAID: &str = "MYCELIUM_BOOT_BEGINS_NONE";

/// The variable a node's unit names the link to the harness its
/// sessions start under in, as `--harness-link` names it, for the
/// same reason ([`QUEUE_RECORD_SAID`]).
pub(super) const HARNESS_LINK_SAID: &str = "MYCELIUM_HARNESS_LINK";

/// Where this node's unit said something of its start in its
/// environment, starts the node again as it was asked for, with each
/// said as its flag instead, unless `node` was given that flag too, and
/// with none of it in its environment: the key it takes mycelium by
/// ([`mycelium::take::KEY_GIVEN`]), which said as nothing is no key
/// and said as blanks is none either, the node saying so of blanks,
/// and each word of the keys it takes it by as well
/// ([`mycelium::take::KEYS_ALSO`]), read only beside a first key
/// that holds more than blanks, the node saying so where it reads
/// none of what it was given there,
/// that its start was counted ([`mycelium::take::START_COUNTED`]), and
/// its unit's own build ([`mycelium::take::started::OWN_BUILD`]), which
/// said as nothing is none, and the queue's record another account
/// keeps ([`QUEUE_RECORD_SAID`]), which said as nothing, or as a name
/// not whole from the root, is none, the node saying so of the name,
/// and its stops folder ([`STOPS_SAID`]), read as that record is,
/// and the folder of its holds' lines ([`HOLDS_KEPT_SAID`]), which
/// said as nothing is none and is otherwise passed on as it is said,
/// and that it begins no session again after a boot
/// ([`BOOT_BEGINS_NONE_SAID`]), which said as nothing is unsaid,
/// and where its sessions' harness keeps its state
/// ([`HARNESS_STATE`]), passed on as the folder of its holds' lines is,
/// and the link to the harness its sessions start under
/// ([`HARNESS_LINK_SAID`]), passed on the same way.
/// Whatever the node starts inherits its environment, and a node a
/// session started with these there would take builds by the key,
/// count no start of its own, let its link go for a build its own unit
/// never said, take what another machine's queue would, and judge a
/// run by the work trees of a harness that isn't its sessions'. It
/// returns only where the unit said nothing there.
///
/// # Errors
///
/// When the node can't be started again.
pub(super) fn started_with_what_its_unit_said(node: &Node) -> io::Result<()> {
    use mycelium::take::started::OWN_BUILD;
    use mycelium::take::{KEY_GIVEN, KEYS_ALSO, START_COUNTED};
    use std::os::unix::process::CommandExt as _;
    let (key, counted) = (std::env::var_os(KEY_GIVEN), std::env::var_os(START_COUNTED));
    let also = std::env::var_os(KEYS_ALSO);
    let (own, record) = (
        std::env::var_os(OWN_BUILD),
        std::env::var_os(QUEUE_RECORD_SAID),
    );
    let stops = std::env::var_os(STOPS_SAID);
    let holds = std::env::var_os(HOLDS_KEPT_SAID);
    let begins = std::env::var_os(BOOT_BEGINS_NONE_SAID);
    let harness = std::env::var_os(HARNESS_STATE);
    let link = std::env::var_os(HARNESS_LINK_SAID);
    let unsaid = key.is_none() && also.is_none() && counted.is_none() && stops.is_none();
    let unsaid = unsaid && holds.is_none() && begins.is_none() && harness.is_none();
    if unsaid && own.is_none() && record.is_none() && link.is_none() {
        return Ok(());
    }
    let mut again = std::process::Command::new(std::env::current_exe()?);
    again
        .args(std::env::args_os().skip(1))
        .env_remove(KEY_GIVEN)
        .env_remove(KEYS_ALSO)
        .env_remove(START_COUNTED)
        .env_remove(OWN_BUILD)
        .env_remove(QUEUE_RECORD_SAID)
        .env_remove(STOPS_SAID)
        .env_remove(HOLDS_KEPT_SAID)
        .env_remove(BOOT_BEGINS_NONE_SAID)
        .env_remove(HARNESS_STATE)
        .env_remove(HARNESS_LINK_SAID);
    harness_told(&mut again, harness, link, node);
    if begins.is_some_and(|said| !said.is_empty()) && !node.after_boot.boot_begins_none {
        again.arg("--boot-begins-none");
    }
    // As the stops folder below: an empty name is none, and one not
    // whole from the root is said by the node it starts.
    if let Some(holds) = holds.filter(|holds| !holds.is_empty() && node.holds_kept.is_none()) {
        let mut said = std::ffi::OsString::from("--holds-kept=");
        said.push(holds);
        again.arg(said);
    }
    // As the queue's record below: a name not whole from the root is
    // said and left out, never what keeps the node down.
    match stops.filter(|stops| !stops.is_empty() && node.stops.is_none()) {
        Some(stops) if Path::new(&stops).is_absolute() => {
            let mut said = std::ffi::OsString::from("--stops=");
            said.push(stops);
            again.arg(said);
        }
        Some(stops) => tell!(
            "mycelium: this node is told of no stops folder: {} isn't named whole from the \
             root, as its unit's {STOPS_SAID} must name it",
            Path::new(&stops).display()
        ),
        None => {}
    }
    let record = record.filter(|record| !record.is_empty() && node.queue_record.is_none());
    // A name not whole from the root is refused as a flag, and here is
    // said and left out: a build from before the flag read past it, and
    // a node kept down for it before its start is counted could be
    // mended by no take.
    match record {
        Some(record) if Path::new(&record).is_absolute() => {
            let mut said = std::ffi::OsString::from("--queue-record=");
            said.push(record);
            again.arg(said);
        }
        Some(record) => tell!(
            "mycelium: this node is told of no queue's record: {} isn't named whole from the \
             root, as its unit's {QUEUE_RECORD_SAID} must name it",
            Path::new(&record).display()
        ),
        None => {}
    }
    if let Some(own) = own.filter(|own| !own.is_empty() && node.own_build.is_none()) {
        let mut said = std::ffi::OsString::from("--own-build=");
        said.push(own);
        again.arg(said);
    }
    // The flag given, the unit's words of a key are left unread.
    let keys = [key, also].map(Option::unwrap_or_default);
    let keys = keys.map(|said| said.to_string_lossy().into_owned());
    let (one, more) = (keys[0].as_str(), keys[1].as_str());
    // The keys beside the first are read only beside one. A unit
    // keeps its machine out of takes by naming the first as nothing,
    // and a build from before the second variable leaves it in the
    // environment of all it starts, where a node a session started
    // would take builds by keys nobody gave it (council 000168).
    // Nor beside a first key of blanks, which is no key and leaves
    // the node none: they aren't read to find that out.
    let beside = !one.trim().is_empty();
    // A first key of blanks is said: a unit that names one means a
    // key, and a node it leaves with none can be mended by no take.
    // One set to nothing, or unset, is how a unit keeps its machine
    // out of takes, and nothing is said of that.
    if !beside && !one.is_empty() && node.take_key.is_empty() {
        tell!(
            "mycelium: this node reads no key from {KEY_GIVEN}: it holds blanks alone, \
             which name no key, so this node takes no build of mycelium"
        );
    }
    if !beside && !more.trim().is_empty() && node.take_key.is_empty() {
        tell!(
            "mycelium: this node reads no key from {KEYS_ALSO}: {KEY_GIVEN} names no first \
             key, and the keys beside one are read only beside it"
        );
    }
    let more = more.split_whitespace().filter(|_| beside);
    let keys = std::iter::once(one).filter(|_| beside).chain(more);
    for key in keys.filter(|_| node.take_key.is_empty()) {
        again.arg(format!("--take-key={key}"));
    }
    if counted.is_some() && !node.start_counted {
        again.arg("--start-counted");
    }
    Err(again.exec())
}

/// Tells `again`, the node started again, what its unit said of its
/// sessions' harness: where it keeps its `state`, and the `link` that
/// names it, each by its flag unless `node` was given that flag too.
fn harness_told(
    again: &mut std::process::Command,
    state: Option<std::ffi::OsString>,
    link: Option<std::ffi::OsString>,
    node: &Node,
) {
    let told = &node.harness;
    let (stated, linked) = (told.harness_state.is_some(), told.harness_link.is_some());
    again.args(passed_on("--harness-state=", state, stated));
    again.args(passed_on("--harness-link=", link, linked));
}

/// The word that tells the node started again, by `flag`, what its
/// unit `said` of its sessions' harness: where it keeps its state, or
/// the link that names it. None where the unit said nothing, or the
/// node was `given` the flag too. A name not whole from the root is
/// passed on as it is said, and the node it starts says so of it, as
/// of one typed after the flag.
fn passed_on(
    flag: &str,
    said: Option<std::ffi::OsString>,
    given: bool,
) -> Option<std::ffi::OsString> {
    let said = said.filter(|said| !said.is_empty() && !given)?;
    let mut word = std::ffi::OsString::from(flag);
    word.push(said);
    Some(word)
}
