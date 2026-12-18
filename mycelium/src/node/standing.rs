//! How each session stands, as a launcher sorts them, and a digest of what
//! a shut launcher reads of it. A launcher had sorted every session itself
//! at each of the node's changes, about one a second, reading the park
//! markers and the boot beside them; the node says it once for every
//! reader instead, so a reader's idle cost is near nothing.

use std::collections::HashSet;
use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::Path;

use serde_json::Value;

use crate::link::stubs::RELAYED_FROM;
use crate::record::{Session, State};
use crate::store;

/// The boot this machine runs in: its id, where the system names one
/// (Linux), and when it began, in milliseconds since the epoch, where the
/// system says (Linux and macOS).
#[derive(Debug, Clone, Default)]
pub struct Boot {
    pub id: Option<String>,
    pub began: Option<i64>,
}

impl Boot {
    /// This machine's boot, read once, since a boot never changes while
    /// the node runs.
    pub fn this() -> Self {
        Self {
            id: store::folders::boot_id(),
            began: began(),
        }
    }
}

/// When this boot began, from the kernel's `btime` in `/proc/stat`, in
/// whole seconds, so a session heard in its first second counts as this
/// boot's.
#[cfg(target_os = "linux")]
pub(crate) fn began() -> Option<i64> {
    btime(&fs::read_to_string("/proc/stat").ok()?)?.checked_mul(1000)
}

/// When this boot began, from the kernel's `kern.boottime` as `sysctl`
/// says it, in whole seconds as on Linux. Without it a Mac counted no
/// ended session as this boot's, so none read as closed.
#[cfg(target_os = "macos")]
pub(crate) fn began() -> Option<i64> {
    let said = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.boottime"])
        .output()
        .ok()?;
    boottime(&String::from_utf8_lossy(&said.stdout))?.checked_mul(1000)
}

/// Elsewhere the system says nothing this crate reads of when it booted.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn began() -> Option<i64> {
    None
}

/// The seconds since the epoch `/proc/stat`'s `btime` line gives.
#[cfg_attr(
    not(any(target_os = "linux", test)),
    expect(dead_code, reason = "read on Linux only, tested everywhere")
)]
fn btime(stat: &str) -> Option<i64> {
    stat.lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()
}

/// The seconds since the epoch `sysctl -n kern.boottime` gives, as
/// `{ sec = 1794333600, usec = 52016 } Tue Nov 10 18:00:00 2026`.
#[cfg_attr(
    not(any(target_os = "macos", test)),
    expect(dead_code, reason = "read on macOS only, tested everywhere")
)]
fn boottime(said: &str) -> Option<i64> {
    let (_, after) = said.split_once("sec =")?;
    after.split(',').next()?.trim().parse().ok()
}

/// The ids of the sessions parked here, by the markers the harness leaves
/// in `dir` as it parks one, each named by its session's id.
pub fn parked(dir: &Path) -> HashSet<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return HashSet::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .filter(|id| !id.starts_with('.'))
        .collect()
}

/// How `session` stands: `running` while its process does, here or on a
/// machine heard of this boot; `parked`, its process ended for its
/// holder to start again, here or on a machine heard of this boot;
/// `closed` here, ended this boot unparked; and nothing for one passed
/// over, ended elsewhere unparked or before this boot.
/// `parked` names the sessions parked here: those the harness marked
/// ([`parked()`]) and, on a node whose sessions run as an account of their
/// own, those whose presence it keeps for a parked hold. One parked
/// elsewhere is parked by its presence's own word: a link's end tells
/// a park only while its machine's boot holds it, and takes the
/// presence back once it doesn't, so what is held of it is that
/// machine's word of this park; no marker of it is here to read, and
/// whether its holder is still there to wake it only that machine
/// knows, which a wake asked of it says. One whose machine has gone
/// out of reach is parked by the last it said, as one that ran there
/// is still said to run.
/// Where the boot's start isn't known, nothing ended is closed, and a
/// session elsewhere runs, or is parked, however long ago it was heard.
/// A stub's row (`session_made::stubs`) is heard of this boot whatever
/// time it says: its time is when its session began to ask, which may
/// be before this machine's boot, and its stub was told by a link.
pub fn standing(
    session: &Session,
    here: bool,
    parked: &HashSet<String>,
    boot: &Boot,
) -> Option<&'static str> {
    let relayed = !here && session.presence.get(RELAYED_FROM).is_some();
    let this_boot = || {
        relayed
            || boot
                .began
                .is_some_and(|began| changed(session).is_some_and(|at| at >= began))
    };
    match session.state {
        State::Ended if here && parks(session, parked, boot) => Some("parked"),
        State::Ended if here && this_boot() => Some("closed"),
        State::Ended if here => None,
        State::Ended | State::Unreachable
            if !here && says_parked(session) && (boot.began.is_none() || this_boot()) =>
        {
            Some("parked")
        }
        State::Ended => None,
        _ if here || boot.began.is_none() || this_boot() => Some("running"),
        _ => None,
    }
}

/// When the session last changed, in milliseconds since the epoch, where
/// its record says.
fn changed(session: &Session) -> Option<i64> {
    session
        .at
        .parse::<jiff::Timestamp>()
        .ok()
        .map(jiff::Timestamp::as_millisecond)
}

/// Whether a session's presence says it parked.
fn says_parked(session: &Session) -> bool {
    session.presence.get("state").and_then(Value::as_str) == Some("parked")
}

/// Whether a presence is parked: it says so, its marker is there, and it
/// was parked this boot. A park lasts only while its holder does, and no
/// holder outlives the boot it began in, so one parked before has nothing
/// left to wake it, whatever its marker says. A presence naming no boot
/// takes the park as this boot's, as a steer's wake and a carry judge it.
/// A machine that names none of its own, as a Mac names none to this
/// crate, judges it by when the session last changed, since its markers
/// outlive a reboot; where nothing says when the boot began either, the
/// park is taken as this boot's, so a parked session shows rather than
/// vanishes.
fn parks(session: &Session, parked: &HashSet<String>, boot: &Boot) -> bool {
    let presence = &session.presence;
    let this_boot = match boot.id.as_deref() {
        Some(now) => presence
            .pointer("/owner/bootId")
            .and_then(Value::as_str)
            .is_none_or(|began| now == began),
        None => boot
            .began
            .is_none_or(|began| changed(session).is_none_or(|at| at >= began)),
    };
    this_boot
        && says_parked(session)
        && presence
            .get("session")
            .and_then(Value::as_str)
            .is_some_and(|id| parked.contains(id))
}

/// A presence's fields a shut launcher reads, which are all of it the
/// digest holds: who it is and answers to, what it works on and where,
/// whether it works, and what it wants. Its `state` is held too where
/// it says `parked`; else a shut launcher reads whether it works from
/// `busy` alone. A presence says much else that moves as its session
/// works, and a harness adds to it faster than a list of what to leave
/// out is kept: a list of seven such fields let six newer ones
/// through, so that on 2026-12-08 a shut launcher on a home of five
/// hundred presences heard 46 lines a minute, 270 changed records in
/// them, and read nothing of what had moved. A field named here is one
/// a reader of `told` acts on shut.
const READ_SHUT: [&str; 20] = [
    "addresses",
    "busy",
    "cwd",
    "fence",
    "groups",
    "hosted",
    "orchestratedBy",
    "orchestrates",
    "owner",
    "owns",
    "parked",
    "quest",
    "questInfo",
    "repo",
    "session",
    "standsAtTop",
    "terminal",
    "title",
    "wants",
    "worksOn",
];

/// A session record's own fields that only an open launcher shows:
/// when it was written, its step and since when it stands so, which
/// move as its presence's do, and what it did, does next and landed,
/// which a shut launcher reads nowhere. Its mission is among them: a
/// launcher draws one only while it is open, its `at` and `changes`
/// move with every edit its session makes, and a digest that held
/// them would wake a shut launcher for nothing it reads. A reader
/// that draws a mission reads the record when it draws.
const SHOWN_OF_RECORD: [&str; 7] = [
    "at", "doing", "events", "landings", "mission", "since", "step",
];

/// A digest of a session record's `fields` holding only what a shut
/// launcher reads, so a change whose records carry no new digest tells
/// it nothing it reads. Of its presence that is [`READ_SHUT`] alone;
/// of its own fields, all but [`SHOWN_OF_RECORD`]. The record's `key`,
/// `kind`, `heard` and this digest are laid on it after, so they lie
/// outside it. Its `state` tells only whether it runs, since its
/// presence's `busy` tells whether it works or listens, and `standing`
/// tells the rest. Said as hex, since a reader in JavaScript loses a
/// number's last digits past 2^53.
pub fn told(fields: &Value) -> String {
    let mut kept = fields.clone();
    if let Some(kept) = kept.as_object_mut() {
        for name in SHOWN_OF_RECORD {
            kept.remove(name);
        }
        if let Some(state) = kept.get_mut("state")
            && matches!(state.as_str(), Some("busy" | "idle"))
        {
            *state = Value::from("running");
        }
        if let Some(presence) = kept.get_mut("presence").and_then(Value::as_object_mut) {
            let parked = presence.get("state").and_then(Value::as_str) == Some("parked");
            presence.retain(|name, _| {
                READ_SHUT.contains(&name.as_str()) || (parked && name == "state")
            });
        }
    }
    // Its fields serialize in order of name, so the same record always
    // reads the same.
    let mut hasher = DefaultHasher::new();
    kept.to_string().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::{Value, json};

    use super::{Boot, boottime, btime, standing, told};
    use crate::record::{Session, State};

    /// The boot the cases run in, begun at 18:00 on 2026-11-10.
    fn boot() -> Boot {
        Boot {
            id: Some("boot-now".to_owned()),
            began: Some(1_794_333_600_000),
        }
    }

    /// A session standing as `state`, last heard `at`, with `presence`.
    fn session(state: State, at: &str, presence: Value) -> Session {
        Session {
            id: "s-one".to_owned(),
            address: "ONE001".to_owned(),
            machine: "skiff".to_owned(),
            title: None,
            working_on: None,
            groups: Vec::new(),
            state,
            step: None,
            since: None,
            orchestrated_by: None,
            quest: None,
            wants: None,
            landings: Vec::new(),
            doing: None,
            mission: None,
            events: Vec::new(),
            window: None,
            held: None,
            started_by: None,
            owner: None,
            starter_quest: None,
            made_by: None,
            asked_by: None,
            returning: None,
            rehearsal: false,
            held_before: Vec::new(),
            joined: None,
            unjoined_since: None,
            uses: None,
            attach: None,
            host: None,
            conversation: None,
            twice: Vec::new(),
            at: at.to_owned(),
            presence: presence.into(),
        }
    }

    #[test]
    fn a_boot_begins_when_linux_or_a_mac_says_it_did() {
        let stat = "cpu  10 0 5 100\nbtime 1794333600\nprocesses 42\n";
        assert_eq!(
            btime(stat),
            Some(1_794_333_600),
            "Linux says it in /proc/stat"
        );
        let said = "{ sec = 1794333600, usec = 52016 } Tue Nov 10 18:00:00 2026\n";
        assert_eq!(
            boottime(said),
            Some(1_794_333_600),
            "a Mac says it as sysctl's kern.boottime"
        );
        assert_eq!(
            (btime(""), boottime(""), boottime("{ sec = soon }")),
            (None, None, None),
            "a boot no system said the start of has none"
        );
    }

    const BEFORE: &str = "2026-11-10T17:00:00Z";
    const SINCE: &str = "2026-11-10T19:00:00Z";

    fn napping(boot: &str) -> Value {
        json!({"session": "s-one", "state": "parked", "owner": {"bootId": boot}})
    }

    #[test]
    fn a_running_session_runs_here_whenever_heard_and_elsewhere_only_this_boot() {
        let none = HashSet::new();
        for state in [State::Busy, State::Idle, State::Unreachable] {
            let old = session(state, BEFORE, json!({}));
            assert_eq!(
                standing(&old, true, &none, &boot()),
                Some("running"),
                "{state:?} here"
            );
            assert_eq!(
                standing(&old, false, &none, &boot()),
                None,
                "{state:?} long gone"
            );
            let new = session(state, SINCE, json!({}));
            assert_eq!(
                standing(&new, false, &none, &boot()),
                Some("running"),
                "{state:?} elsewhere this boot"
            );
        }
        let unknown = Boot {
            began: None,
            ..boot()
        };
        let old = session(State::Busy, BEFORE, json!({}));
        assert_eq!(
            standing(&old, false, &none, &unknown),
            Some("running"),
            "elsewhere, however long ago, where the boot's start isn't known"
        );
    }

    #[test]
    fn an_ended_session_is_parked_with_its_marker_this_boot_or_closed_this_boot() {
        let marked = HashSet::from(["s-one".to_owned()]);
        let none = HashSet::new();
        let parked = session(State::Ended, BEFORE, napping("boot-now"));
        assert_eq!(
            standing(&parked, true, &marked, &boot()),
            Some("parked"),
            "parked"
        );
        assert_eq!(
            standing(&parked, true, &none, &boot()),
            None,
            "a park with no marker, heard before this boot, is passed over"
        );
        let unmarked = session(State::Ended, SINCE, napping("boot-now"));
        assert_eq!(
            standing(&unmarked, true, &none, &boot()),
            Some("closed"),
            "with no marker it closed"
        );
        let earlier = session(State::Ended, SINCE, napping("boot-then"));
        assert_eq!(
            standing(&earlier, true, &marked, &boot()),
            Some("closed"),
            "a park of an earlier boot has nothing to wake it"
        );
        let unnamed = json!({"session": "s-one", "state": "parked"});
        let unnamed = session(State::Ended, BEFORE, unnamed);
        assert_eq!(
            standing(&unnamed, true, &marked, &boot()),
            Some("parked"),
            "a park naming no boot is this boot's"
        );
        let ended = session(State::Ended, SINCE, json!({}));
        assert_eq!(
            standing(&ended, false, &marked, &boot()),
            None,
            "one ended elsewhere is passed over"
        );
        let unknown = Boot {
            began: None,
            ..boot()
        };
        assert_eq!(
            standing(&ended, true, &none, &unknown),
            None,
            "none is closed where the boot's start isn't known"
        );
    }

    // The rooms' read of a wake on a proof room, 7 December 2026: a
    // seat parked on a room stood as nothing at home, which hears its
    // presence over a link for as long as the room's boot holds the
    // park, so home's launcher showed a sleeping seat as one gone.
    #[test]
    fn a_session_parked_on_another_machine_is_parked_where_heard_this_boot() {
        let none = HashSet::new();
        let asleep = session(State::Ended, SINCE, napping("boot-there"));
        assert_eq!(
            standing(&asleep, false, &none, &boot()),
            Some("parked"),
            "parked there, by its presence's word, whatever is marked here"
        );
        let long_ago = session(State::Ended, BEFORE, napping("boot-there"));
        assert_eq!(
            standing(&long_ago, false, &none, &boot()),
            None,
            "one last heard before this boot is passed over, as one running there is"
        );
        let unknown = Boot {
            began: None,
            ..boot()
        };
        assert_eq!(
            standing(&long_ago, false, &none, &unknown),
            Some("parked"),
            "however long ago, where the boot's start isn't known"
        );
        let quit = json!({"session": "s-one", "state": "idle"});
        let quit = session(State::Ended, SINCE, quit);
        assert_eq!(
            standing(&quit, false, &none, &boot()),
            None,
            "one that ended there saying no park is passed over still"
        );
    }

    // The gate's own run of the watch's test, 7 December 2026: a look
    // made once the room's link was found down said the sleeping seat
    // ran, as every session out of reach is said to.
    #[test]
    fn a_session_parked_on_a_machine_out_of_reach_is_parked_still() {
        let none = HashSet::new();
        let asleep = session(State::Unreachable, SINCE, napping("boot-there"));
        assert_eq!(
            standing(&asleep, false, &none, &boot()),
            Some("parked"),
            "parked there by the last it said, its machine out of reach or not"
        );
        let long_ago = session(State::Unreachable, BEFORE, napping("boot-there"));
        assert_eq!(
            standing(&long_ago, false, &none, &boot()),
            None,
            "one last heard before this boot is passed over, as one that ran is"
        );
        let awake = json!({"session": "s-one", "state": "idle"});
        let awake = session(State::Unreachable, SINCE, awake);
        assert_eq!(
            standing(&awake, false, &none, &boot()),
            Some("running"),
            "one out of reach that said no park runs, as before"
        );
    }

    #[test]
    fn a_park_is_judged_by_when_it_changed_where_the_machine_names_no_boot() {
        let marked = HashSet::from(["s-one".to_owned()]);
        let nameless = Boot { id: None, ..boot() };
        let parked = session(State::Ended, SINCE, napping("boot-then"));
        assert_eq!(
            standing(&parked, true, &marked, &nameless),
            Some("parked"),
            "a boot the machine can't name can't refuse the park's own"
        );
        let earlier = session(State::Ended, BEFORE, napping("boot-then"));
        assert_eq!(
            standing(&earlier, true, &marked, &nameless),
            None,
            "one parked before the boot began has nothing to wake it"
        );
        let unknown = Boot {
            id: None,
            began: None,
        };
        assert_eq!(
            standing(&earlier, true, &marked, &unknown),
            Some("parked"),
            "where nothing says when the boot began, the park shows"
        );
    }

    #[test]
    fn the_digest_moves_only_with_what_a_shut_launcher_reads() {
        let fields = |state: &str, step: &str, busy: bool, wants: Value| {
            json!({
                "id": "s-one", "state": state, "step": step, "at": step, "since": step,
                "standing": "running", "window": {"id": 4},
                "presence": {"busy": busy, "step": step, "at": step, "usage": {"turns": 2},
                    "wants": wants, "cwd": "~/src/harbour"},
            })
        };
        let first = told(&fields("busy", "read", true, json!([])));
        assert_eq!(
            told(&fields("idle", "edit", true, json!([]))),
            first,
            "each step is shown alone"
        );
        assert_ne!(
            told(&fields("busy", "read", false, json!([]))),
            first,
            "whether it works or listens is read shut, in the launcher's count of those \
             working"
        );
        assert_ne!(
            told(&fields("busy", "read", true, json!([{"what": "a look"}]))),
            first,
            "what it wants is read shut"
        );
        assert_ne!(
            told(&fields("ended", "read", true, json!([]))),
            first,
            "and whether it runs"
        );
        let mut parked = fields("busy", "read", true, json!([]));
        parked["standing"] = json!("parked");
        assert_ne!(told(&parked), first, "and how it stands");
        assert_eq!(told(&parked).len(), 16, "said as sixteen hex digits");
    }

    /// A record's digest, its presence saying `presence`.
    fn told_of(presence: &Value) -> String {
        told(
            &json!({"id": "s-one", "state": "busy", "standing": "running",
                     "presence": presence}),
        )
    }

    /// The digest of a record whose presence says `said` and `name` as
    /// `value`.
    fn told_with(said: &Value, name: &str, value: Value) -> String {
        let mut presence = said.clone();
        presence[name] = value;
        told_of(&presence)
    }

    // 8 December 2026: a shut launcher on a home of five hundred
    // presences heard 46 lines a minute, 270 changed records in them,
    // and read nothing of what had moved. The digest left out seven of
    // a presence's fields and held the rest, and a harness had since
    // come to say six more that move as a session works.
    #[test]
    fn the_digest_holds_of_a_presence_only_what_a_shut_launcher_reads() {
        let said = json!({"session": "s-one", "busy": true, "state": "working"});
        let first = told_of(&said);
        for name in ["changed", "signsSince", "waits", "trees", "events", "strip"] {
            let moved = told_with(&said, name, json!("2026-12-08T18:00:00Z"));
            assert_eq!(moved, first, "a shut launcher reads no {name}");
        }
        for name in ["at", "heard", "since", "step", "stepDetail", "usage"] {
            let moved = told_with(&said, name, json!("2026-12-08T18:00:00Z"));
            assert_eq!(moved, first, "{name} is shown only, as before");
        }
        for name in ["doing", "landings", "wanting", "leases", "yetToBeSaid"] {
            let moved = told_with(&said, name, json!(["another"]));
            assert_eq!(moved, first, "nor does it read {name}");
        }
        let listens = told_with(&said, "state", json!("listening"));
        assert_eq!(listens, first, "its state is read only where parked");
    }

    #[test]
    fn the_digest_moves_with_each_field_of_a_presence_a_shut_launcher_reads() {
        let said = json!({"session": "s-one", "busy": true, "state": "working"});
        let first = told_of(&said);
        for name in [
            "addresses",
            "cwd",
            "fence",
            "groups",
            "hosted",
            "orchestratedBy",
            "orchestrates",
            "owner",
            "owns",
            "parked",
            "quest",
            "questInfo",
            "repo",
            "standsAtTop",
            "terminal",
            "title",
            "wants",
            "worksOn",
        ] {
            let moved = told_with(&said, name, json!("another"));
            assert_ne!(moved, first, "a shut launcher reads {name}");
        }
        let another = told_with(&said, "session", json!("s-two"));
        assert_ne!(another, first, "and which session it is");
        let listens = told_with(&said, "busy", json!(false));
        assert_ne!(listens, first, "and whether it works");
        let parked = told_with(&said, "state", json!("parked"));
        assert_ne!(parked, first, "and its state where that says parked");
    }

    #[test]
    fn the_digest_holds_of_a_record_nothing_it_did_does_next_or_landed() {
        let fields = json!({"id": "s-one", "state": "busy", "standing": "running",
                            "presence": {"session": "s-one", "busy": true}});
        let first = told(&fields);
        for name in ["events", "doing", "landings"] {
            let mut moved = fields.clone();
            moved[name] = json!([{"what": "a push"}]);
            assert_eq!(told(&moved), first, "a shut launcher reads no {name}");
        }
        for name in ["held", "attach", "window", "machine", "here"] {
            let mut moved = fields.clone();
            moved[name] = json!("another");
            assert_ne!(told(&moved), first, "but it reads {name}");
        }
    }

    // The council that read the list, 8 December 2026: no test began
    // from a parked presence, the one whose `state` the digest holds.
    #[test]
    fn the_digest_of_a_parked_presence_moves_as_it_wakes_and_with_nothing_unread() {
        let said = json!({"session": "s-one", "busy": false, "state": "parked"});
        let first = told_of(&said);
        for name in ["changed", "signsSince", "waits", "step", "usage"] {
            let moved = told_with(&said, name, json!("2026-12-08T18:00:00Z"));
            assert_eq!(moved, first, "parked, it reads no {name} either");
        }
        let woken = told_with(&said, "state", json!("listening"));
        assert_ne!(woken, first, "one that wakes is told");
        let titled = told_with(&said, "title", json!("another"));
        assert_ne!(titled, first, "and parked it moves with what is read");
    }

    // The same council: the fence its node saw a session in is a
    // record's own, laid from no presence, and no test held that the
    // digest moves with it.
    #[test]
    fn the_digest_moves_with_the_fence_a_session_was_seen_in() {
        let fields = json!({"id": "s-one", "state": "busy", "standing": "running",
                            "presence": {"session": "s-one", "busy": true}});
        let mut fenced = fields.clone();
        fenced["fence_shown"] = json!("fence");
        assert_ne!(told(&fenced), told(&fields), "one seen fenced is told");
        let mut stricter = fields.clone();
        stricter["fence_shown"] = json!("strict");
        assert_ne!(told(&stricter), told(&fenced), "and which fence it is");
    }
}
