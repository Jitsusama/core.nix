//! The lines Joel is told of a stop on everything: the one line of a
//! stop or its undo, naming the machines whose sessions park and each
//! step a machine couldn't take, and the line of agents' starts refused
//! again while a stop stands.

use std::collections::BTreeSet;

use super::words::{
    self, CUT, LINE_MOST, THIS_MACHINE, and, cut, listed, named, near, one_line, says,
};
use super::{Took, file_of, undoing};

/// What a stop whose id says nothing, once made plain, is called, so
/// no brackets stand empty beside a machine.
const NO_ID: &str = "a stop with no id";

/// The stops `ids` name, as [`named`] tells names, each id as the
/// record of what its stop paused here gives it, which pineapple
/// writes; one that says nothing ([`says`]), however long it is and
/// whatever never drawn it holds, is said as [`NO_ID`]. Two such are
/// two stops, and each is said.
fn stops_named(ids: &[String]) -> String {
    let said = |id: &String| {
        if says(id) {
            id.clone()
        } else {
            NO_ID.to_owned()
        }
    };
    named(&ids.iter().map(said).collect::<Vec<_>>())
}

/// A machine nothing here is a record to ask with
/// ([`undoing::NO_RECORD`]), in the realm it was reached in, and the
/// stops whose records it is owed, each once.
struct Owed<'a> {
    machine: &'a str,
    realm: Option<&'a str>,
    stops: Vec<String>,
}

impl Owed<'_> {
    /// The machine as the line names it: its realm and the stops whose
    /// records are owed back in brackets by its name, each stop's id
    /// as [`stops_named`] says them, so one can't write a line of its
    /// own. The machine and its realm are each said as a give's line
    /// that names no words to type says a name ([`words::machine`],
    /// [`near`]), so neither passes for the brackets beside it. One
    /// owed is a machine beyond this one, so the words that stand
    /// for this one are a name it chose, in quotes.
    fn said(&self) -> String {
        let machine = words::machine(self.machine);
        let stops = stops_named(&self.stops);
        match self.realm {
            Some(realm) => format!("{machine} (in {}, for {stops})", near(realm)),
            None => format!("{machine} (for {stops})"),
        }
    }
}

/// A machine as this line names it: by the rule for a name
/// ([`words::machine`]), but for this machine where it goes by the
/// words that stand for it (`ours`, as [`unnamed_here`] and the
/// caller tell it), which are pineapple's own and so not in quotes.
fn called(name: &str, ours: bool) -> String {
    if ours && name == THIS_MACHINE {
        name.to_owned()
    } else {
        words::machine(name)
    }
}

/// Whether this machine goes by the words that stand for it
/// ([`THIS_MACHINE`]) among `took`: its own is the first of them,
/// which a stop and each undo put ahead of the machines beyond it.
/// Only then are those words said bare, and ahead of a step only
/// of a machine in no realm, as this one is. On a machine that has
/// a name, and of one ahead of a step in a realm or owed a record,
/// they are a name some far machine chose, in quotes. The machines
/// whose sessions park are told by name alone ([`recorded`]), so
/// one among them going by the words where this one does is said
/// with it, once, whatever its realm; and ahead of a step a far
/// machine in no realm going by them there reads as this one.
/// One calling itself by this machine's name reads so too.
fn unnamed_here(took: &[Took]) -> bool {
    took.first().is_some_and(|one| one.machine == THIS_MACHINE)
}

/// The machines whose sessions park for a stop that `took`, each once.
#[must_use]
pub fn recorded(took: &[Took]) -> Vec<&str> {
    let mut machines: Vec<&str> = Vec::new();
    for one in took.iter().filter(|one| one.recorded) {
        if !machines.contains(&one.machine.as_str()) {
            machines.push(&one.machine);
        }
    }
    machines
}

/// The one line Joel is told of a stop or its undo, `act` as
/// "stopping", or for an undo "resuming", or another word where its
/// sessions stay stopped: how many sessions, on which machines, and
/// each step a machine couldn't take, with why, and for "resuming"
/// that it is tried again each minute, or, where a step says the
/// stop's own record can't be read or reads as standing, not until
/// what that step waits on ([`undoing::until`]), since no look undoes
/// before. A step beside such a one is said tried by no look meanwhile:
/// a look undoes nothing while any stop not yet undone stands or went
/// unread. Where neither holds a machine's steps back, those its plan
/// leaves for want of a mycelium are said to wait on a plan that
/// names one ([`undoing::waits`]), which no try each minute mends:
/// the first such machine's part says that plan whole and the rest
/// as `until such a plan is read`, unless the line is cut among its
/// steps, which could take the whole saying and leave those words:
/// each then says it whole, as far as the cut keeps its part.
/// One stop's undo has every machine wait so or none, so that
/// is said only of several stops' undos given as one, as a resume
/// Joel typed gives them, and of another stop's step than the one
/// whose record it is. The machines nothing
/// here is a record to ask with ([`undoing::NO_RECORD`]) are said last
/// and together, so its words are said once however many they are,
/// and without the minute's try: the stop's record is read for again
/// each minute, and those words say themselves what ends the wait.
/// Each is named once for each realm it was reached in, with each
/// stop that reached it there with no record, by id and once however
/// often that stop names it, since it is that stop's record that is
/// owed back; its realm is said in the same brackets by its name, so
/// one named with a realm isn't read as lending it to those named
/// before it. Where the line would run past [`LINE_MOST`] the steps
/// before those machines give way first and then the machines, never
/// the words that say what they are owed ([`owing`]). The bound is of
/// what this answers: a line with no such machine that is cut keeps
/// the cut's mark past it, and whoever says the line, a resume typed
/// or the daemon telling it again, says its own words around it, which
/// nothing cuts. The first of `took` is this machine's own, as a
/// stop and each undo give them: by it the line tells whether the
/// words that stand for this machine where its name can't be read
/// or is blank ([`THIS_MACHINE`]) are its own (`unnamed_here`).
#[must_use]
pub fn said(act: &str, took: &[Took], sessions: Option<usize>) -> String {
    said_held(act, took, sessions, false)
}

/// `line`, which [`said`] gives of an undo that `took` so, opened
/// with why a look took it though no resume of its stop `id` was
/// read: what is under the stop's name here is no record of it, so
/// it stands no longer, and what it paused is undone as a resume's
/// is. Without those words a journal reads the same whether Joel
/// resumed the stop or its record was lost. The line is left as it
/// is where a machine's step says the record is gone
/// ([`undoing::NO_RECORD`]), which no undo of a stop that reached
/// this machine alone has.
pub(super) fn recordless(id: &str, took: &[Took], line: String) -> String {
    if took.iter().any(|one| one.failed == [undoing::NO_RECORD]) {
        return line;
    }
    let stop = if says(id) {
        format!("the stop {}", one_line(id, " "))
    } else {
        NO_ID.to_owned()
    };
    let kept = one_line(&file_of(id), "-");
    format!(
        "no resume of {stop} was read: what is kept as stops/{kept}.json in pineapple's \
         state folder is gone or is no record of that stop, and a stop with no record \
         stands no longer, so what it paused is undone as after a resume; a stop still \
         wanted has to be said again: {line}"
    )
}

/// As [`said`], where `held` says a look undoes nothing for what no
/// step here says: a stop not yet undone went unread where its undo
/// read its record by name ([`super::typed::Beside`]).
pub(super) fn said_held(act: &str, took: &[Took], sessions: Option<usize>, held: bool) -> String {
    // A cut among the steps may take the one whole saying of the plan
    // a try must read and keep the few words that point back to it.
    match said_as(act, took, sessions, held, true) {
        (line, true) => line,
        (_, false) => said_as(act, took, sessions, held, false).0,
    }
}

/// Whether a step of `stop`'s among `took` says a typed resume's
/// record couldn't be written beside a try it notes more than a
/// minute off. That holds for each step of that stop and for no
/// other stop's on the line, each stop's record noting its own try.
fn notes_a_try(took: &[Took], stop: &str) -> bool {
    let noted =
        |one: &Took| one.stop == stop && one.failed.iter().any(|step| undoing::waits_noted(step));
    took.iter().any(noted)
}

/// What is said after a machine's steps that wait on nothing of
/// their own, for `act`: of a resume, that they are tried again each
/// minute, or, where `noted` says their stop's record notes a try
/// ([`notes_a_try`]), that no look tries before that
/// ([`undoing::UNTIL_NOTED`]).
fn said_after(act: &str, noted: bool) -> &'static str {
    if act != "resuming" {
        ""
    } else if noted {
        undoing::UNTIL_NOTED
    } else {
        ", tried again each minute"
    }
}

/// As [`said_held`], and whether the line holds its steps whole,
/// which a cut among them says it doesn't. With `once`, the plan a
/// try must read is said whole of the first machine that waits on it
/// and by a few words of the rest, and without, whole of each. A
/// machine whose sessions park and one ahead of the steps it
/// couldn't take are said as one owed a record is ([`Owed::said`]),
/// but for this one where it has no name ([`called`]), and a realm
/// beside one so too, in brackets after it.
fn said_as(
    act: &str,
    took: &[Took],
    sessions: Option<usize>,
    held: bool,
    once: bool,
) -> (String, bool) {
    let reached = recorded(took);
    let ours = unnamed_here(took);
    let count = match sessions {
        Some(1) => "1 session".to_owned(),
        Some(count) => format!("{count} sessions"),
        None => "every session".to_owned(),
    };
    let mut line = if reached.is_empty() {
        format!("{act} nothing fully")
    } else {
        let on: Vec<String> = reached.iter().map(|one| called(one, ours)).collect();
        format!("{act} {count} on {}", listed(&on))
    };
    // A look undoes nothing while one stop's record is unread or
    // reads as standing, so no step of another stop is tried either.
    let held = held
        || took
            .iter()
            .any(|one| one.failed.iter().any(|step| undoing::may_stand(step)));
    let mut unasked: Vec<Owed> = Vec::new();
    // Whether the plan a try must read is said whole yet, and how a
    // machine out of reach is tried again.
    let (mut plan_said, mut far_said) = (false, false);
    for one in took.iter().filter(|one| !one.failed.is_empty()) {
        if one.failed == [undoing::NO_RECORD] {
            let (machine, realm) = (one.machine.as_str(), one.realm.as_deref());
            let at = unasked
                .iter()
                .position(|owed| (owed.machine, owed.realm) == (machine, realm))
                .unwrap_or_else(|| {
                    unasked.push(Owed {
                        machine,
                        realm,
                        stops: Vec::new(),
                    });
                    unasked.len() - 1
                });
            if !unasked[at].stops.contains(&one.stop) {
                unasked[at].stops.push(one.stop.clone());
            }
            continue;
        }
        let machine = called(&one.machine, ours && one.realm.is_none());
        let at = match &one.realm {
            Some(realm) => format!("{machine} (in {})", near(realm)),
            None => machine,
        };
        let noted = notes_a_try(took, &one.stop);
        let after = said_after(act, noted);
        let so = if act == "resuming" {
            // A try the stop's record notes holds every step of that
            // stop: no look takes one up before that try, so none is
            // said tried each minute.
            let wait = undoing::waits(&one.failed, held)
                .and_then(|wait| {
                    if noted {
                        undoing::beside_noted(wait)
                    } else {
                        Some(wait)
                    }
                })
                .unwrap_or(after);
            let again = undoing::said_again(wait);
            let said = if wait == undoing::UNTIL_REACHED {
                &mut far_said
            } else {
                &mut plan_said
            };
            if once && again != wait && std::mem::replace(said, true) {
                again
            } else {
                wait
            }
        } else if one.recorded || act != "stopping" {
            after
        } else if !one.reached {
            ", so its agents run on"
        } else {
            ", so its agents may run on"
        };
        let steps = one.failed.join(", ");
        // The step of starts left for want of a mycelium opens with
        // the words that stand for this machine, and is this
        // machine's own: said bare ahead of it as well, they would
        // be said twice. The step of a machine beyond it opens with
        // them too, of this machine still, so one going by them is
        // said ahead of it all the same.
        line = if at == THIS_MACHINE && steps.starts_with(undoing::NO_MYCELIUM) {
            format!("{line}; {steps}{so}")
        } else {
            format!("{line}; {at} {steps}{so}")
        };
    }
    let said = if unasked.is_empty() {
        cut(line.clone(), LINE_MOST)
    } else {
        cut(owing(line.clone(), &unasked), LINE_MOST)
    };
    // The steps open the line, and no cut keeps all of what it cuts.
    let whole = said.starts_with(&line);
    (said, whole)
}

/// `line`, the steps said so far, and after them the machines `owed`
/// a record with the words that say so ([`undoing::NO_RECORD`]). Where
/// the whole fits [`LINE_MOST`] it is said whole. Where it wouldn't,
/// the steps give way first, cut down to what the rest leaves them
/// and never under half the line, and then the machines, named as far
/// as fit with the rest counted ([`fitted`]), so the line keeps its
/// bound, a cut falls among the steps alone, and the words that say a
/// record is owed and what ends the wait are said whole. What half a
/// line leaves beside those words has room for the first machine
/// owed, with its stops and a bare count of the rest, however long
/// its name, its realm and its stops' ids, while the name and the
/// realm hold few quotes and backslashes: each of those is said
/// in four characters ([`near`] spells it so), and a name and a
/// realm of hundreds, beside ids as long as are kept, pass that
/// room. It gives way there, and every machine is counted; and
/// where the stops the rest alone are owed, said beside their
/// count, leave it no room, as ids of forty characters or fewer
/// never do beside a name and a realm of forty that are each
/// whole, said bare or in quotes, however many the stops: by
/// under a hundred
/// characters while those words are as long as they are, which a
/// case holds. A mark on that name or that realm takes more than
/// is left, so that machine is counted with the rest, unless its
/// name is shown in thirty-four characters or fewer, as one whose
/// first six are never drawn is. There is always room
/// for every machine counted with their stops, since those are told
/// in a quarter of a line (`NAMES_MOST`) and a count of the rest at
/// most.
fn owing(line: String, owed: &[Owed]) -> String {
    let names: Vec<String> = owed.iter().map(Owed::said).collect();
    let count = |said: &str| said.chars().count();
    // What is said beside the steps and the machines' names.
    let fixed = count("; ") + count(" ") + count(undoing::NO_RECORD);
    let list = count(&listed(&names));
    let steps = count(&line);
    // What the rest leaves the steps, which only a line past its
    // bound has them pass, and never under half of it.
    let room = LINE_MOST.saturating_sub(fixed + list).max(LINE_MOST / 2);
    let line = if steps > room {
        // A cut adds its mark to what it keeps.
        cut(line, room - CUT.len())
    } else {
        line
    };
    let room = LINE_MOST.saturating_sub(count(&line) + fixed);
    let machines = fitted(owed, &names, room);
    debug_assert!(
        count(&machines) <= room,
        "what half a line leaves has room for every machine counted with their stops: {room}"
    );
    format!("{line}; {machines} {}", undoing::NO_RECORD)
}

/// The machines `owed` a record, by their `names` as [`listed`] joins
/// them, whole where that fits `room` characters, and else as many of
/// the first as fit with the rest counted ([`counted`]), so a list too
/// long for its line says how many it left unnamed, and which stops
/// only those are owed, where a cut would lose them unsaid. Where no
/// name fits, all are counted, whatever the room.
fn fitted(owed: &[Owed], names: &[String], room: usize) -> String {
    let count = |said: &str| said.chars().count();
    let whole = listed(names);
    if count(&whole) <= room {
        return whole;
    }
    let told = |kept: usize| {
        let mut told = names[..kept].to_vec();
        told.push(counted(&owed[..kept], &owed[kept..]));
        listed(&told)
    };
    // No more are named than fit with nothing said after them, and
    // not all, which is the whole that didn't fit. Naming fewer can
    // say more, since the count then names the stops only it holds,
    // so each number is tried from the most down, not searched for.
    let mut spent = 0;
    let fit = |name: &&String| {
        spent += count(name) + ", ".len();
        spent <= room
    };
    let most = names.iter().take_while(fit).count().min(names.len() - 1);
    (1..=most)
        .rev()
        .map(&told)
        .find(|told| count(told) <= room)
        .unwrap_or_else(|| told(0))
}

/// How the machines `rest`, which the line has no room to name after
/// those `kept`, are said: how many they are, and in brackets the
/// stops whose records only they are owed, as [`stops_named`] says
/// them, so every stop a record is owed back for is on the line as
/// far as that tells stops. Where a machine named is owed a stop too,
/// it is left to that machine's own brackets, which name its first
/// stops and count the rest as any names are told: a stop they only
/// count is named by no count either, so no brackets on the line
/// pass what a line names.
fn counted(kept: &[Owed], rest: &[Owed]) -> String {
    let said: BTreeSet<&String> = kept.iter().flat_map(|one| &one.stops).collect();
    let mut unsaid: Vec<String> = Vec::new();
    for stop in rest.iter().flat_map(|one| &one.stops) {
        if !said.contains(stop) && !unsaid.contains(stop) {
            unsaid.push(stop.clone());
        }
    }
    let machines = match (kept.len(), rest.len()) {
        (0, 1) => "1 machine".to_owned(),
        (0, rest) => format!("{rest} machines"),
        (_, 1) => "1 more machine".to_owned(),
        (_, rest) => format!("{rest} more machines"),
    };
    match (unsaid.is_empty(), kept.is_empty()) {
        (true, _) => machines,
        (false, true) => format!("{machines} (for {})", stops_named(&unsaid)),
        (false, false) => format!("{machines} (also for {})", stops_named(&unsaid)),
    }
}

/// The line Joel is told when agents' starts in `realms`, found open
/// while a stop stands, were refused again.
#[must_use]
pub fn refused_again(realms: &[String]) -> String {
    refused_open(realms, " again")
}

/// As [`refused_again`], of realms no look has refused, at the
/// look that keeps a pause afresh (src/pause/afresh.rs) or after
/// it: no record says a press refused them under that pause, and a
/// press whose pause took no write refused none, so the line
/// doesn't say one did. Where the record was lost after its press,
/// that press did refuse them, and the line says less than is so.
/// Whoever tends minds it from look to look (`Tending`), for every
/// realm and for as long as each look finds a stop of the look
/// before standing: so a realm another stop's press did refuse is
/// first said without the word as well, beside the stop kept
/// afresh and after it. A daemon started anew since that look, or
/// a look between that reads nothing of the pause, minds none of
/// it, and says again. A look that finds the pause gone and keeps
/// none afresh, as where it can't be written, counts no stop
/// standing unless another stands, and forgets what looks refused:
/// the look that then keeps one leaves the word off those realms.
#[must_use]
pub fn refused_afresh(realms: &[String]) -> String {
    refused_open(realms, "")
}

/// The line of agents' starts in `realms` found open and refused,
/// `again` saying whether they were refused before.
fn refused_open(realms: &[String], again: &str) -> String {
    let named: Vec<&str> = realms
        .iter()
        .map(String::as_str)
        .filter(|realm| !realm.is_empty())
        .collect();
    if named.is_empty() {
        format!("refused agents' starts{again}, open while a stop stands")
    } else {
        format!(
            "refused agents' starts{again} in {}, open while a stop stands",
            and(&named)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{LINE_MOST, Owed, THIS_MACHINE, Took, fitted, said, undoing};

    /// What [`fitted`] says of `owed` in each of `rooms`.
    fn fitted_in(owed: &[Owed], rooms: &[usize]) -> Vec<String> {
        let names: Vec<String> = owed.iter().map(Owed::said).collect();
        rooms
            .iter()
            .map(|room| fitted(owed, &names, *room))
            .collect()
    }

    #[test]
    fn a_list_too_long_for_its_room_names_the_first_and_counts_the_rest() {
        let owed = ["mac", "studio", "a-machine-with-a-long-name"].map(|machine| Owed {
            machine,
            realm: None,
            stops: vec!["s1".to_owned()],
        });
        let whole = "mac (for s1), studio (for s1) and a-machine-with-a-long-name (for s1)";
        let two = "mac (for s1), studio (for s1) and 1 more machine";
        let one = "mac (for s1) and 2 more machines";
        let none = "3 machines (for s1)";
        let rooms = [
            whole.len(),
            whole.len() - 1,
            two.len(),
            two.len() - 1,
            one.len(),
            one.len() - 1,
            0,
        ];
        assert_eq!(
            fitted_in(&owed, &rooms),
            [whole, two, two, one, one, none, none],
            "a list that fits its room is said whole; one character short of that, and \
             down to what it then says, the last machine is counted; then each fewer \
             named as the room shrinks, to the character, until none is and all are \
             counted with the stop they are owed, which is said whatever the room"
        );
        assert_eq!(
            fitted_in(&owed[..1], &[0]),
            ["1 machine (for s1)"],
            "one machine that doesn't fit is counted as one, with the stop it is owed"
        );
    }

    #[test]
    fn a_stop_only_machines_counted_are_owed_is_named_beside_their_count() {
        let stops = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect();
        let owed = [
            ("mac", stops(&["s1"])),
            ("studio", stops(&["s1", "s2"])),
            ("air", stops(&["s3", "", "s2"])),
            ("mini", stops(&["s1", "s3"])),
        ]
        .map(|(machine, stops)| Owed {
            machine,
            realm: None,
            stops,
        });
        let two = "mac (for s1), studio (for s1, s2) and 2 more machines \
                   (also for s3, a stop with no id)";
        let one = "mac (for s1) and 3 more machines (also for s2, s3, a stop with no id)";
        let none = "4 machines (for s1, s2, s3, a stop with no id)";
        assert_eq!(
            fitted_in(&owed, &[two.len(), two.len() - 1, one.len() - 1, 0]),
            [two, one, none, none],
            "machines counted have the stops only they are owed named by their count, \
             each once and in the order met, so no stop a record is owed back for goes \
             unsaid where its machines go unnamed; one a machine named is owed too is \
             said by that machine alone, and an id that says nothing is said as such"
        );
    }

    #[test]
    fn a_line_says_how_machines_out_of_reach_wait_once_and_points_back_after() {
        let far = |machine: &str| Took {
            machine: machine.to_owned(),
            failed: vec!["couldn't reach it to resume there: no link".to_owned()],
            recorded: false,
            reached: false,
            realm: None,
            stop: "s1".to_owned(),
        };
        let answered = Took {
            failed: vec!["couldn't resume there: refused".to_owned()],
            ..far("mac")
        };
        let unnamed = |machine: &str| Took {
            failed: vec![undoing::NO_MYCELIUM_THERE.to_owned()],
            ..far(machine)
        };
        let plan = undoing::waits(&unnamed("lab").failed, false).expect("a plan to wait on");
        let took = [
            unnamed("lab"),
            far("room"),
            answered,
            far("den"),
            unnamed("shed"),
        ];
        let line = said("resuming", &took, None);
        assert_eq!(
            line,
            format!(
                "resuming nothing fully; lab {there}{plan}; room couldn't reach it to \
                 resume there: no link, tried again each minute, or, once only machines \
                 out of reach are left, after twice as long each time, an hour at most; \
                 mac couldn't resume there: refused, tried again each minute; den \
                 couldn't reach it to resume there: no link, tried again as a machine out \
                 of reach is; \
                 shed {there}{}",
                undoing::said_again(plan),
                there = undoing::NO_MYCELIUM_THERE
            ),
            "the first machine out of reach says how such a machine waits, whatever \
             was said whole before it, each after it says it waits as such a machine \
             does, as a second machine left by the plan points back to that, and a \
             machine that answered waits its minute"
        );
    }

    #[test]
    fn a_line_with_machines_owed_says_the_plan_once_unless_its_steps_are_cut() {
        let left = |machine: &str, failed: &[&str]| Took {
            machine: machine.to_owned(),
            failed: failed.iter().map(|step| (*step).to_owned()).collect(),
            recorded: false,
            reached: true,
            realm: None,
            stop: "s1".to_owned(),
        };
        let took = |thaw: &str| {
            [
                left("here", &[thaw, undoing::NO_MYCELIUM]),
                left("mac", &[undoing::NO_MYCELIUM_THERE]),
                left("studio", &[undoing::NO_RECORD]),
            ]
        };
        let wait = |steps: &[&str]| {
            let steps: Vec<String> = steps.iter().map(|step| (*step).to_owned()).collect();
            undoing::waits(&steps, false).expect("the wait of steps left for want of a mycelium")
        };
        let thaw = "couldn't thaw a.scope: why";
        let beside = wait(&[thaw, undoing::NO_MYCELIUM]);
        let such = undoing::said_again(wait(&[undoing::NO_MYCELIUM_THERE]));
        assert!(
            beside.ends_with("the daemon only as it starts")
                && such.ends_with("until such a plan is read"),
            "the first machine's wait says the plan and the second's points back: \
             {beside}; {such}"
        );
        let short = said("resuming", &took(thaw), None);
        assert_eq!(
            short,
            format!(
                "resuming nothing fully; here {thaw}, {}{beside}; mac {}{such}; \
                 studio (for s1) {}",
                undoing::NO_MYCELIUM,
                undoing::NO_MYCELIUM_THERE,
                undoing::NO_RECORD
            ),
            "a line no cut touches says the plan itself of the first machine that \
             waits on it and by a few words of the second, with a machine owed a \
             record after them as with none"
        );
        // Steps that fit a line alone, and don't beside the words of a
        // record owed, so the cut among them is the one made for those.
        let long = format!("couldn't thaw {}.scope: why", "a".repeat(7_400));
        let took = took(&long);
        let alone = said("resuming", &took[..2], None);
        let line = said("resuming", &took, None);
        assert!(
            alone.chars().count() <= LINE_MOST
                && alone.ends_with(such)
                && !line.starts_with(&alone),
            "the long step is sized to fit a line alone, which then points back \
             to the plan, and not beside the words of a record owed, which the \
             line starting as the one alone would say it did: a change to those \
             words' length may want another size, {} of {LINE_MOST}",
            alone.chars().count()
        );
        assert!(
            !line.contains("such a plan")
                && line.contains("the daemon only as it starts; studio (for s1) ")
                && line.ends_with(undoing::NO_RECORD)
                && line.chars().count() <= LINE_MOST,
            "where the steps give way to the machines owed a record, the cut among \
             them may take the first saying of the plan, so the last machine that \
             waits on it says the plan itself, as far as the cut keeps its part, and \
             not by the words that point back: {line}"
        );
    }

    #[test]
    fn a_machine_and_its_realm_are_said_by_the_rule_for_a_name_wherever_the_line_names_them() {
        let took = |machine: &str, realm: Option<&str>, failed: &[&str]| Took {
            machine: machine.to_owned(),
            failed: failed.iter().map(|step| (*step).to_owned()).collect(),
            recorded: failed.is_empty(),
            reached: true,
            realm: realm.map(str::to_owned),
            stop: "s1".to_owned(),
        };
        let no = "couldn't resume there: no";
        // This machine's own, the first as each undo has it: its
        // sessions park though a step of its own failed.
        let here = |machine: &str| Took {
            recorded: true,
            ..took(machine, None, &[no])
        };
        let line = said(
            "resuming",
            &[
                here(THIS_MACHINE),
                took("my room", None, &[]),
                took("\u{200b}", None, &[]),
                took(THIS_MACHINE, Some("work"), &[]),
                took(THIS_MACHINE, Some("work"), &[no]),
                took("it's", Some("wo'rk"), &[no]),
                took(" ", Some("a realm"), &[no]),
                took(
                    "room (for s2) and mac",
                    Some("work\t"),
                    &[undoing::NO_RECORD],
                ),
                took("", None, &[undoing::NO_RECORD]),
                took(THIS_MACHINE, None, &[undoing::NO_RECORD]),
            ],
            Some(2),
        );
        let named = said(
            "resuming",
            &[
                here("laptop"),
                took(THIS_MACHINE, None, &[]),
                took(THIS_MACHINE, None, &[no]),
            ],
            Some(2),
        );
        assert_eq!(
            (line, named),
            (
                format!(
                    "resuming 2 sessions on this machine, 'my room' and a machine with no \
                 usable name; this machine {no}, tried again each minute; \
                 'this machine' (in work) {no}, tried again each minute; \
                 (perhaps not to the letter) 'it'\\''s' (in (perhaps not to the letter) \
                 'wo'\\''rk') {no}, tried again each minute; a machine with no usable \
                 name (in 'a realm') {no}, tried again each minute; 'room (for s2) and \
                 mac' (in (not to the letter) 'work', for s1), a machine with no \
                 usable name (for s1) and 'this machine' (for s1) {}",
                    undoing::NO_RECORD
                ),
                format!(
                    "resuming 2 sessions on laptop and 'this machine'; laptop {no}, tried again \
                     each minute; \
                 'this machine' {no}, tried again each minute"
                )
            ),
            "a machine whose sessions park, one ahead of the steps it couldn't take \
             and one owed a record are each said as a give's line that names no words \
             to type says a machine, and a realm beside one as it says a realm: in \
             quotes where it is more than a bare word or reads as no name, so a \
             name holding the line's \
             own brackets or its `and` reads as one name, marked where it isn't shown \
             to the letter or an eye may misread it, and in words where nothing of it \
             is drawn; a realm stands in brackets after its machine, so a machine of \
             no name reads as one thing ahead of it; and this machine, the first \
             of those that took it, is said by pineapple's own words for it where \
             it goes by them, bare, as no name a machine chose, and with it, \
             once, a machine in a realm whose sessions park, while a machine \
             ahead of a step in a realm, or owed a record, that calls itself by \
             them, and any where this machine has a name, one whose sessions park \
             among them, is said in quotes as a name it chose"
        );
    }

    #[test]
    fn the_most_machines_that_fit_are_named_though_naming_fewer_would_say_more() {
        let owed = [
            ("a", "x"),
            ("b", "a-long-stop-id"),
            ("a-machine-with-a-long-name", "x"),
        ]
        .map(|(machine, stop)| Owed {
            machine,
            realm: None,
            stops: vec![stop.to_owned()],
        });
        let two = "a (for x), b (for a-long-stop-id) and 1 more machine";
        let one = "a (for x) and 2 more machines (also for a-long-stop-id)";
        let none = "3 machines (for x, a-long-stop-id)";
        assert!(
            one.len() > two.len(),
            "naming one machine says more than naming two, since the count then names \
             the second's stop: {one}"
        );
        assert_eq!(
            fitted_in(&owed, &[two.len(), two.len() - 1, one.len()]),
            [two, none, two],
            "two machines are named where they fit though one named with the count's \
             stop wouldn't, and where two don't fit and one with that stop doesn't \
             either all are counted; where both fit the most are named"
        );
    }
}
