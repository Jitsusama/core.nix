//! The start a carried session arrives by, on the machine it was
//! carried to, and the name that start is asked under.

mod parked;

pub(crate) use self::parked::{arrives_ordered, parked_arrival, parked_arriving};
use super::{Done, Hands, Ordered, PI_CARRY, carry_on};
use crate::link::starts::Asks;
use crate::placement::{Need, Work};
use crate::wire::{Start, Started};

/// Starts `one` on `to`, carried there from `from`, and answers as
/// the machine did: by the start that lands it parked and starts no
/// pi ([`parked_arriving`]) where its carry was `ordered`, its
/// `hands` say it lands so ([`Hands::lands_parked`]) and that start
/// can say the order; by the one that wakes it ([`arriving`]) in
/// every other case. The hands are asked of no carry nobody ordered,
/// the person's, whose sessions land awake, and never of the hypha's
/// own done file, which names no session to park.
///
/// A parked start refused as by an end too old to land a session
/// parked ([`Asks::too_old_to_land_parked`]) crossed nothing: a link
/// to `to` took another end's asks since `to` said it lands one. The
/// waking start, which every machine takes, is then asked once for
/// the same done file, the carry's log says so, and its answer is
/// the answer. Any other refusal of the parked start is the answer.
pub(super) fn started(
    hands: &mut impl Hands,
    (quest, from, to): (&str, &str, &str),
    one: &Done,
    ordered: Option<&Ordered>,
) -> Result<Started, String> {
    let waking = arriving(quest, from, to, one, ordered);
    let parked = ordered
        .filter(|_| one.session != quest && hands.lands_parked(one, to))
        .and_then(|order| parked_arriving(quest, from, to, one, order));
    let Some(parked) = parked else {
        return hands.start(waking);
    };
    match hands.start(parked) {
        Err(refused) if Asks::too_old_to_land_parked(&refused) => {
            hands.note(&format!(
                "{to} refused the start that lands {} parked as an end too old to land one, \
                 so it is asked by the start that wakes it: {refused}",
                one.session
            ));
            hands.start(waking)
        }
        answered => answered,
    }
}

/// The start of `one` again on `to`: in its home there, where `pi-carry
/// arrive` waits for its handover, fetches its trees and puts its file
/// in place, and only then pi takes it up in the folder `pi-carry where`
/// says it arrived in. The quest's own done file names no session, so
/// its arrival ends with its trees in place. Its words go to the shell
/// apart from the script, so none is read as the shell's. Pi is told
/// first to carry on, as a reopened session is, since one taken up again
/// with no first prompt sits idle until a message wakes it. One an
/// orchestrator ordered arrives as carried by it, for its reason, so it
/// never reads as the person's own.
pub(crate) fn arriving(
    quest: &str,
    from: &str,
    to: &str,
    one: &Done,
    ordered: Option<&Ordered>,
) -> Start {
    let script = arrival_script(one.session == quest, ordered.is_some());
    let told = carry_on(from);
    let mut command = [
        "sh",
        "-c",
        &script,
        PI_CARRY,
        quest,
        from,
        &one.session,
        &told,
    ]
    .map(str::to_owned)
    .to_vec();
    if let Some(ordered) = ordered {
        command.extend([ordered.by.clone(), ordered.why.clone()]);
    }
    let work = Work {
        needs: vec![Need::Machine(to.to_owned())],
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    };
    // Who attends it is said by the node that asks the arrival, off
    // the line it kept of the carry: nothing here knows.
    Start {
        once: Some(arrival_name(quest, to, one, false)),
        ..Start::bare(work, command)
    }
}

/// The name `one`'s start on `to` is asked under: the same for a carry
/// taken again before it started, so the node answers that start where
/// it landed unanswered, and another once it has started, so a later
/// carry starts it again. Its hash is blake3's, the same from every
/// build, so a carry taken again after an update names the same start.
/// One that lands `parked` is named apart from one that wakes, so a
/// carry taken again in the other shape joins no start of the first.
fn arrival_name(quest: &str, to: &str, one: &Done, parked: bool) -> String {
    let mut hasher = blake3::Hasher::new();
    if parked {
        hasher.update(b"parked");
    }
    for part in [quest, to, &one.session] {
        hasher.update(&part.len().to_le_bytes());
        hasher.update(part.as_bytes());
    }
    if let Some(before) = &one.started_before {
        hasher.update(b"started");
        hasher.update(before.as_bytes());
    }
    format!("carry-{}", &hasher.finalize().to_hex()[..16])
}

/// Whether `script` opens as a carried session's arrival does, waking
/// or parked ([`parked::opens`]): what a start is weighed as an
/// arrival by, before it is read word for word.
pub(super) fn opens(script: &str) -> bool {
    script.starts_with("pi-carry arrive ") || parked::opens(script)
}

/// Whether `script` is a waking arrival's in what it opens with and
/// where it ends: `pi-carry arrive` of the three words a start says,
/// and pi taking that session up.
pub(super) fn wakes(script: &str) -> bool {
    script.starts_with(r#"pi-carry arrive "$1" --from "$2" --session "$3""#)
        && script.contains("exec pi --session \"$3\"")
}

/// The script a session's start on its new machine runs, as [`arriving`]
/// says: the quest's `own` trees' arriving alone, or a session's taken up
/// after; one an orchestrator `ordered` saying who and why.
pub(super) fn arrival_script(own: bool, ordered: bool) -> String {
    let arrive = if ordered {
        // Each joined to its value, so a reason opening with a dash
        // isn't read as an option of pi-carry's.
        r#"pi-carry arrive "$1" --from "$2" --session "$3" --by="$5" --why="$6""#
    } else {
        r#"pi-carry arrive "$1" --from "$2" --session "$3""#
    };
    // The harness alone knows which trees came and where a quest's
    // scratch is, so it says the folder: the session's own where a tree
    // it brought holds it, else its quest's scratch, never a folder of
    // the person's that no tree brought. That folder is entered as it
    // stands, never made here. A session taken up again loads its quest
    // only when told, as the shell's starts tell it, so pi is told which.
    // It starts in the fence it ran in, as its done file says it, since
    // the node's own environment names none: a move never loosens a
    // session. Where the node started it in a fence of its own, the
    // tighter of the two holds, so a done file never loosens the fence
    // the node placed it in. One whose fence can't be told, as from a
    // harness that can't say it, doesn't start, rather than start
    // looser; one whose done file names none, from an older harness,
    // starts as the node started it.
    if own {
        arrive.to_owned()
    } else {
        [
            arrive,
            r#" || exit; folder=$(pi-carry where "$1" --from "$2" --session "$3") || exit; "#,
            r#"fence=$(pi-carry fence "$1" --from "$2" --session "$3") || exit; "#,
            r#"case "${PI_SANDBOX-}" in strict) ;; "#,
            r#"fence) if [ "$fence" = strict ]; then export PI_SANDBOX=strict; fi ;; "#,
            r#"*) if [ -n "$fence" ]; then export PI_SANDBOX="$fence"; fi ;; esac; "#,
            r#"cd "$folder" && QUEST_WORKFLOW_AUTOLOAD_ID="$1" exec pi --session "$3" -- "$4""#,
        ]
        .concat()
    }
}
