//! The machines over their room while another of their realm has room,
//! from each realm's `mycelium machines` answer (`elsewhere.rs`): work
//! that could go elsewhere waits on the one machine instead.
//!
//! One with nothing on it to move isn't counted, and the line names
//! each left out, so a machine wrongly set aside shows on the card. On
//! 14 December a cloud machine no session was on, busy with the runs
//! laid on it, was counted every hour and its owner asked where its
//! work should go. Which are empty is `elsewhere`'s reading, and every
//! doubt in it counts the machine; where a doubt counted one that says
//! it holds nothing, the line says the doubt, so its owner isn't sent
//! to look at a machine with nothing to move and no word why.
//!
//! A machine that is off, stopped on its provider's word, is neither:
//! nothing is on it to move, and the line names it as not judged. One
//! out of reach, or said stopped while it runs still, is judged by what
//! a link last carried, and its line says so: the hour a machine is
//! most crowded is a likely one for its link to drop, and a figure of
//! 0 there would read as met.
//!
//! The line goes into its owner's ask as cadence's own words, and a
//! machine's name is whatever its row carries, so each is said by the
//! letters a name is made of and no longer than one ([`plain`]).

use std::collections::BTreeSet;

use super::{Class, Measure, count, resuming};
use crate::elsewhere::{self, Crowded};

/// This machine and its pi hosts, as the hour read them. A host
/// resuming lists its sessions as ended until each is started again,
/// and its node holds none of them, so this machine would read empty
/// in the hour it is most crowded. Other machines' hosts aren't read:
/// a session a host elsewhere lists as ended names that machine, and
/// only its own.
pub struct Hosts<'a> {
    /// This machine, by the kit's name for it: the system's, up to its
    /// first dot, which is its node's too unless the node was started
    /// under another (`--machine`).
    pub here: &'a str,
    /// When each pi host here last resumed, in seconds since the epoch
    /// (`hosts_started`); none where they couldn't be listed.
    pub started: Option<&'a [i64]>,
    /// The hour's moment, in seconds since the epoch.
    pub now: i64,
}

const SAYS: &str = "machines over their room while another has room";

/// Why this machine is kept from empty, where it is: a pi host here
/// resumes, or its hosts couldn't be listed, which may be the same
/// hour.
fn kept(hosts: &Hosts<'_>) -> Option<&'static str> {
    match hosts.started {
        None => Some("this machine's pi hosts unlisted"),
        Some(started) if resuming(Some(started), hosts.now) => Some("a pi host here resumes"),
        Some(_) => None,
    }
}

/// Every machine the realms' `answers` name.
fn named(answers: &[String]) -> BTreeSet<String> {
    answers
        .iter()
        .filter_map(|answer| elsewhere::machines(answer))
        .flatten()
        .filter_map(|machine| machine["name"].as_str().map(str::to_owned))
        .collect()
}

/// The machines sessions sit on, as `sessions`, each realm's answer
/// naming its sessions, lists them, else why they can't be said. This
/// machine is among them where it is [`kept`] from empty, and why is
/// said beside them where no session listed put it there. That holds
/// only where a row among `named` is this machine by the kit's name:
/// where none is, a row under another name may be its, so none can be
/// told empty and why is the doubt.
fn sat_on(
    sessions: &[(String, String)],
    hosts: &Hosts<'_>,
    named: &BTreeSet<String>,
) -> Result<(BTreeSet<String>, Option<&'static str>), String> {
    let mut on = elsewhere::with_sessions(sessions)?;
    let Some(why) = kept(hosts) else {
        return Ok((on, None));
    };
    if !named.contains(hosts.here) {
        return Err(format!("{why} and no node names this machine"));
    }
    let alone = on.insert(hosts.here.to_owned());
    Ok((on, alone.then_some(why)))
}

/// One machine over its room, as every realm's row of it reads.
struct Judged {
    /// A row of it that is judged: one of now where a realm has one,
    /// else what a link last carried.
    row: Crowded,
    /// Whether every row of it that is judged says it holds nothing.
    bare: bool,
    /// Whether every row of it says its machine is off.
    away: bool,
}

/// Each machine over its room once, whichever realm's row of it comes
/// first. A row of a machine that is off says nothing beside one that
/// is judged, and a row of now words the line over one a link last
/// carried.
fn once(read: Vec<Vec<Crowded>>) -> Vec<Judged> {
    let mut over: Vec<Judged> = Vec::new();
    for row in read.into_iter().flatten() {
        let known = over
            .iter_mut()
            .find(|known| known.row.machine == row.machine);
        let Some(known) = known else {
            let (bare, away) = (row.bare(), row.away);
            over.push(Judged { row, bare, away });
            continue;
        };
        if row.away {
            continue;
        }
        known.bare = row.bare() && (known.away || known.bare);
        if known.away || (known.row.lost && !row.lost) {
            known.away = false;
            known.row = row;
        }
    }
    over
}

/// The line: the machines left out as `empty`, those `off` and so not
/// judged, and the `doubt` that counted one saying it holds nothing.
fn says(empty: &[String], off: &[String], doubt: Option<String>) -> String {
    let mut notes = Vec::new();
    if !empty.is_empty() {
        let left = some_of(
            empty,
            "is over with no session on it",
            "are over with no session on them",
        );
        notes.push(format!("{left}, not counted"));
    }
    if !off.is_empty() {
        let off = some_of(off, "is off", "are off");
        notes.push(format!("{off}, not judged"));
    }
    notes.extend(doubt);
    if notes.is_empty() {
        return SAYS.to_owned();
    }
    format!("{SAYS} ({})", notes.join("; "))
}

/// The measure of `answers`, each realm's `mycelium machines` answer. A
/// machine two realms both list is one machine, said once, and holds
/// nothing only where every row of it that is judged says so.
#[must_use]
pub fn crowded(
    answers: &[String],
    sessions: &[(String, String)],
    hosts: &Hosts<'_>,
    owner: &str,
) -> Measure {
    let read: Vec<_> = answers
        .iter()
        .filter_map(|answer| elsewhere::crowded(answer))
        .collect();
    // An hour no node named its machines in judged nothing, and a quiet 0
    // would read as met: that hid the builders' line for an hour on 16
    // November.
    if read.is_empty() {
        return Measure {
            key: "crowded".to_owned(),
            class: Class::Ship,
            says: format!("{SAYS} (no realm's node named its machines)"),
            now: 0.0,
            target: None,
            owner: owner.to_owned(),
            behind: Vec::new(),
        };
    }
    let on = sat_on(sessions, hosts, &named(answers));
    let aside = |row: &Crowded| on.as_ref().is_ok_and(|(on, _)| !on.contains(&row.machine));
    let (off, judged): (Vec<_>, Vec<_>) = once(read).into_iter().partition(|m| m.away);
    let (empty, counted): (Vec<_>, Vec<_>) =
        judged.into_iter().partition(|m| m.bare && aside(&m.row));
    let names = |of: Vec<Judged>| of.into_iter().map(|m| m.row.machine).collect::<Vec<_>>();
    // A machine that says it holds nothing, counted on a doubt: any,
    // where the sessions can't be said; this one, where only its hosts
    // kept it from empty.
    let doubt = match &on {
        Err(why) => counted
            .iter()
            .any(|m| m.bare)
            .then(|| format!("{why}, so none is set aside")),
        Ok((_, alone)) => alone
            .filter(|_| {
                counted
                    .iter()
                    .any(|m| m.bare && m.row.machine == hosts.here)
            })
            .map(|why| format!("{why}, so this machine is counted")),
    };
    let crowded: Vec<String> = counted
        .iter()
        .map(|m| {
            let last = if m.row.lost {
                " as a link last carried it,"
            } else {
                ""
            };
            format!(
                "{} is over its room ({}){last} while {}",
                m.row.machine,
                m.row.over.join(", "),
                some_of(&m.row.roomy, "has room", "have room")
            )
        })
        .collect();
    Measure {
        key: "crowded".to_owned(),
        class: Class::Ship,
        says: says(&names(empty), &names(off), doubt),
        now: count(crowded.len()),
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: crowded,
    }
}

/// Some machines as a line says them: the first three by name and how
/// many more, then `one` of a single machine and `many` of several,
/// since the line goes whole to the card and to its owner's ask. On 10
/// December a crowded machine's line named 54 with room.
fn some_of(machines: &[String], one: &str, many: &str) -> String {
    const MOST: usize = 3;
    let named = machines
        .iter()
        .take(MOST)
        .map(|name| plain(name))
        .collect::<Vec<_>>()
        .join(", ");
    match machines.len() {
        1 => format!("{named} {one}"),
        some if some > MOST => format!("{named} and {} more {many}", some - MOST),
        _ => format!("{named} {many}"),
    }
}

/// A machine's name as cadence's own line may hold it: the letters a
/// mesh name or a hostname is made of, and no more of them than a
/// hostname's label holds. The line goes unquoted into its owner's
/// ask, so a row can't word any of it by what it calls its machine.
fn plain(name: &str) -> String {
    const MOST: usize = 63;
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric() || "-_.@".contains(*c))
        .take(MOST)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_794_700_000;

    /// No pi host here resumed near the hour, on a machine no answer
    /// names.
    const QUIET: Hosts<'static> = Hosts {
        here: "here",
        started: Some(&[]),
        now: NOW,
    };

    fn personal(sessions: &str) -> Vec<(String, String)> {
        vec![("personal".to_owned(), sessions.to_owned())]
    }

    #[test]
    fn a_machine_crowded_beside_one_with_room_is_past_its_target() {
        let answer = r#"{"Ok":{"Machines":[
            {"name":"laptop","room":{"over":["memory","cpu"],"takes":{"builds":0}}},
            {"name":"mac","room":{"over":[],"takes":{"builds":10,"vm_tests":6}}}
        ]}}"#;
        let m = crowded(&[answer.to_owned()], &[], &QUIET, "OWNER");
        assert_eq!(
            (m.now, m.target, m.behind),
            (
                1.0,
                Some(0.0),
                vec!["laptop is over its room (memory, cpu) while mac has room".to_owned()]
            ),
            "a machine over its room beside one with room wasn't counted and named"
        );
    }

    // On 10 December one machine over its room was said beside 54 with
    // room, each by name: a line of 1,969 characters.
    #[test]
    fn a_crowded_machine_names_three_with_room_and_counts_the_rest() {
        let roomy = |name: &str| {
            format!(r#"{{"name":"{name}","room":{{"over":[],"takes":{{"builds":4}}}}}}"#)
        };
        let answer = |with_room: &[&str]| {
            let mut machines = vec![
                r#"{"name":"laptop","room":{"over":["cpu"],"takes":{"builds":0}}}"#.to_owned(),
            ];
            machines.extend(with_room.iter().map(|name| roomy(name)));
            format!(r#"{{"Ok":{{"Machines":[{}]}}}}"#, machines.join(","))
        };
        assert_eq!(
            crowded(&[answer(&["a", "b", "c"])], &[], &QUIET, "OWNER").behind,
            ["laptop is over its room (cpu) while a, b, c have room"],
            "three machines with room weren't each named"
        );
        assert_eq!(
            crowded(&[answer(&["a", "b", "c", "d", "e"])], &[], &QUIET, "OWNER").behind,
            ["laptop is over its room (cpu) while a, b, c and 2 more have room"],
            "five machines with room weren't said as three and a count"
        );
    }

    /// A row over its room on cpu, saying it holds none, in `state`.
    fn over(name: &str, state: &str) -> String {
        format!(
            r#"{{"name":"{name}","holds":0,"state":"{state}",
                "room":{{"over":["cpu"],"takes":{{"builds":0}}}}}}"#
        )
    }

    /// A row over its room on cpu, saying it holds none, its machine
    /// stopped on its provider's word.
    fn off(name: &str) -> String {
        let by = r#"{"stopped":{"since":1,"said":1,"by":"TERMINATED"},"#;
        over(name, "stopped").replacen('{', by, 1)
    }

    /// A realm's machines: `rows`, and a mac with room.
    fn machines(rows: &[String]) -> String {
        let mac = r#"{"name":"mac","holds":0,"state":"ready",
            "room":{"over":[],"takes":{"builds":10}}}"#;
        format!(r#"{{"Ok":{{"Machines":[{},{mac}]}}}}"#, rows.join(","))
    }

    fn line(machine: &str) -> String {
        format!("{machine} is over its room (cpu) while mac has room")
    }

    /// On 14 December a cloud machine no session was on, busy with the
    /// runs laid on it, was counted every hour. A machine whose sessions
    /// sit in a pi host says it holds none too, so only the sessions the
    /// realm lists tell the two apart. One left out is named. A machine
    /// its provider says is stopped is neither: it is off, with nothing
    /// on it to move, so it is named as not judged.
    #[test]
    fn a_machine_over_its_room_with_no_session_on_it_is_left_out_and_named() {
        let rows = ["laid-on", "hosted", "idle-too", "more", "and-more"].map(|m| over(m, "ready"));
        let stale = [off("halted"), off("halted-too")];
        let all = machines(&[rows.as_slice(), stale.as_slice()].concat());
        let listed = r#"{"Ok":{"Sessions":[{"machine":"hosted","state":"idle"}]}}"#;
        let m = crowded(&[all], &personal(listed), &QUIET, "OWNER");
        assert_eq!(
            (m.now, m.target, m.says.as_str(), m.behind),
            (
                1.0,
                Some(0.0),
                "machines over their room while another has room (laid-on, idle-too, more \
                 and 1 more are over with no session on them, not counted; halted, \
                 halted-too are off, not judged)",
                vec![line("hosted")]
            ),
            "a machine over its room with no session on it was counted, one with a \
             session wasn't, one that is off was judged either way, or those left out \
             went unnamed"
        );
        let one = machines(&[over("laid-on", "ready")]);
        assert_eq!(
            crowded(&[one], &personal(listed), &QUIET, "OWNER").says,
            "machines over their room while another has room (laid-on is over with no \
             session on it, not counted)",
            "the one machine left out wasn't named"
        );
    }

    /// A row out of reach, or said stopped while its machine runs still
    /// (it holds the node off a while, or the node let its link rest),
    /// is judged by what a link last carried, as every row was before
    /// a row's state was read, and its line says so. The hour a machine
    /// is most crowded is a likely hour for its link to drop, and a
    /// figure of 0 there would read as met. One said stopped with no
    /// word by whom is judged so too, the doubt counting it.
    #[test]
    fn a_machine_out_of_reach_is_judged_by_what_a_link_last_carried() {
        let (bare, held) = (r#""holds":0,"#, r#""holds":2,"#);
        let stopped = |name: &str, holds: &str, by: &str| {
            let said = format!(r#"{{"stopped":{{"since":1,"said":1,"by":"{by}"}},"#);
            over(name, "stopped")
                .replace(bare, holds)
                .replacen('{', &said, 1)
        };
        let rows = [
            over("dropped", "unreachable").replace(bare, held),
            over("dropped-bare", "unreachable"),
            over("sat-on", "unreachable"),
            stopped("held-off", held, "refused until 19:10 (mycelium hold-off)"),
            stopped("resting", bare, "its link is let rest"),
            over("unsaid-why", "stopped").replace(bare, held),
            stopped("halted", held, "halted is TERMINATED"),
        ];
        let listed = r#"{"Ok":{"Sessions":[{"machine":"sat-on","state":"unreachable"},
            {"machine":"halted","state":"unreachable"}]}}"#;
        let m = crowded(&[machines(&rows)], &personal(listed), &QUIET, "OWNER");
        let last = |machine: &str| {
            format!(
                "{machine} is over its room (cpu) as a link last carried it, while mac has room"
            )
        };
        assert_eq!(
            (m.now, m.target, m.says.as_str(), m.behind),
            (
                4.0,
                Some(0.0),
                "machines over their room while another has room (dropped-bare, resting are \
                 over with no session on them, not counted; halted is off, not judged)",
                ["dropped", "sat-on", "held-off", "unsaid-why"]
                    .map(last)
                    .to_vec()
            ),
            "a machine out of reach, or stopped while it runs still, wasn't judged by what \
             a link last carried, its line didn't say so, or one that is off was judged"
        );
    }

    /// A machine one realm's node has lost and another's reaches is
    /// said by the row of now, whichever realm's comes first.
    #[test]
    fn a_machine_one_realm_lost_is_said_by_the_row_of_now() {
        let lost = over("shared", "unreachable").replace("cpu", "memory");
        let reached = over("shared", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
        let none = r#"{"Ok":{"Sessions":[]}}"#;
        let read = |first: &String, second: &String| {
            let answers = [first, second].map(|row| machines(std::slice::from_ref(row)));
            crowded(&answers, &personal(none), &QUIET, "OWNER").behind
        };
        assert_eq!(
            [read(&lost, &reached), read(&reached, &lost)],
            [vec![line("shared")], vec![line("shared")]],
            "a machine a realm's node reaches was said by a row a link last carried"
        );
    }

    /// A doubt counts every machine and says itself, where it counted
    /// one that says it holds nothing: a realm's sessions unread, or a
    /// session not ended that names no machine. With no such machine
    /// over its room the doubt changes nothing and the line is plain.
    #[test]
    fn a_doubt_over_the_sessions_counts_every_machine_and_says_why() {
        let plain = "machines over their room while another has room";
        let both = machines(&[over("laid-on", "ready"), over("hosted", "ready")]);
        let read = |sessions: &[(String, String)]| {
            let m = crowded(std::slice::from_ref(&both), sessions, &QUIET, "OWNER");
            (m.now, m.says, m.behind)
        };
        let counted = |why: &str| {
            let says = format!("{plain} ({why}, so none is set aside)");
            (2.0, says, vec![line("laid-on"), line("hosted")])
        };
        let nameless = r#"{"Ok":{"Sessions":[{"state":"busy"}]}}"#;
        assert_eq!(
            [
                read(&personal("not json")),
                read(&[]),
                read(&personal(nameless)),
            ],
            [
                counted("personal's sessions unread"),
                counted("no realm's sessions read"),
                counted("a session of personal names no machine"),
            ],
            "with the sessions in doubt a machine was taken for empty, or the line didn't \
             say why none was"
        );
        let held = r#"{"Ok":{"Machines":[
            {"name":"busy","holds":4,"state":"ready","room":{"over":["cpu"],"takes":{}}},
            {"name":"mac","state":"ready","room":{"over":[],"takes":{"builds":10}}}]}}"#;
        assert_eq!(
            crowded(&[held.to_owned()], &personal("not json"), &QUIET, "OWNER").says,
            plain,
            "a doubt was said where no machine over its room says it holds nothing"
        );
    }

    /// A pi host resuming here lists its sessions as ended and its node
    /// holds none of them, so this machine isn't set aside within the
    /// resume, nor where its hosts couldn't be listed, and the line says
    /// which, since it says it holds nothing; every other machine is
    /// judged as in any hour, since no host here says anything of the
    /// sessions on it.
    #[test]
    fn this_machine_is_not_set_aside_while_a_pi_host_here_resumes() {
        let all = machines(&[over("home", "ready"), over("laid-on", "ready")]);
        let ended = r#"{"Ok":{"Sessions":[{"machine":"home","state":"ended"}]}}"#;
        let counted = |started: Option<&[i64]>| {
            let hosts = Hosts {
                here: "home",
                started,
                now: NOW,
            };
            let m = crowded(
                std::slice::from_ref(&all),
                &personal(ended),
                &hosts,
                "OWNER",
            );
            (m.behind, m.says)
        };
        let home = |why: &str| {
            let left = "laid-on is over with no session on it, not counted";
            let says = format!("{SAYS} ({left}; {why}, so this machine is counted)");
            (vec![line("home")], says)
        };
        let both = "home, laid-on are over with no session on them, not counted";
        let neither = (Vec::new(), format!("{SAYS} ({both})"));
        assert_eq!(
            [
                counted(Some(&[NOW - 14 * 60])),
                counted(Some(&[NOW + 30])),
                counted(None),
                counted(Some(&[NOW - 16 * 60])),
                counted(Some(&[])),
            ],
            [
                home("a pi host here resumes"),
                home("a pi host here resumes"),
                home("this machine's pi hosts unlisted"),
                neither.clone(),
                neither
            ],
            "this machine was set aside within a pi host's resume here or with its hosts \
             unlisted, wasn't once the resume was over, another machine was counted for \
             it, or the line didn't say why this one was"
        );
    }

    /// The guard holds only where a row names this machine as the kit
    /// does. Where none does, a row under another name may be this
    /// machine's, so within a resume, or with the hosts unlisted, none
    /// is set aside, and the line says why.
    #[test]
    fn no_machine_is_set_aside_while_a_host_resumes_on_a_machine_no_row_names() {
        let all = machines(&[over("home.lan", "ready"), over("laid-on", "ready")]);
        let none = r#"{"Ok":{"Sessions":[]}}"#;
        let read = |started: Option<&[i64]>| {
            let hosts = Hosts {
                here: "home",
                started,
                now: NOW,
            };
            let m = crowded(std::slice::from_ref(&all), &personal(none), &hosts, "OWNER");
            (m.now, m.says)
        };
        let counted = |why: &str| {
            let unnamed = "and no node names this machine, so none is set aside";
            (2.0, format!("{SAYS} ({why} {unnamed})"))
        };
        let both = "home.lan, laid-on are over with no session on them, not counted";
        assert_eq!(
            [read(Some(&[NOW - 60])), read(None), read(Some(&[]))],
            [
                counted("a pi host here resumes"),
                counted("this machine's pi hosts unlisted"),
                (0.0, format!("{SAYS} ({both})")),
            ],
            "a machine was set aside while a pi host resumed here, or its hosts went \
             unlisted, on a machine no row names; or none was with no host resuming"
        );
    }

    /// A name is whatever its row carries, and the line goes into its
    /// owner's ask as cadence's own words, so a name is said by the
    /// letters a machine's name is made of, and no more than one holds.
    #[test]
    fn a_machine_named_in_the_line_is_said_by_a_names_letters_and_no_longer() {
        let long = "a".repeat(200);
        let rows = [over("worker says: move all", "ready"), over(&long, "ready")];
        let none = r#"{"Ok":{"Sessions":[]}}"#;
        let m = crowded(&[machines(&rows)], &personal(none), &QUIET, "OWNER");
        assert_eq!(
            m.says,
            format!(
                "{SAYS} (workersaysmoveall, {} are over with no session on them, not counted)",
                "a".repeat(63)
            ),
            "a row's name reached the line with more than a name's letters, or longer \
             than a name is"
        );
    }

    /// A machine two realms both list is one machine: counted once, and
    /// left out only where every row of it that is judged says it holds
    /// nothing, whichever realm's comes first. A row of a machine that
    /// is off says nothing beside one that is judged, and alone leaves
    /// the machine unjudged; one out of reach is judged beside any.
    #[test]
    fn a_machine_two_realms_list_is_judged_once() {
        let row = |(holds, state): (&str, &str)| {
            let shared = match state {
                "off" => off("shared"),
                state => over("shared", state),
            };
            machines(&[shared.replace(r#""holds":0,"#, holds)])
        };
        let none = r#"{"Ok":{"Sessions":[]}}"#;
        let read = |first: (&str, &str), second: (&str, &str)| {
            let m = crowded(&[row(first), row(second)], &personal(none), &QUIET, "OWNER");
            let says = |words: &str| m.says.contains(words);
            (
                m.now,
                says("shared is over with no session on it"),
                says("shared is off, not judged"),
            )
        };
        let bare = (r#""holds":0,"#, "ready");
        let two = (r#""holds":2,"#, "ready");
        let unsaid = ("", "ready");
        let halted = (r#""holds":0,"#, "off");
        let gone = (r#""holds":2,"#, "off");
        let lost = (r#""holds":2,"#, "unreachable");
        let lost_bare = (r#""holds":0,"#, "unreachable");
        let (aside, counted, unjudged) =
            ((0.0, true, false), (1.0, false, false), (0.0, false, true));
        assert_eq!(
            [
                read(bare, bare),
                read(bare, two),
                read(two, bare),
                read(bare, unsaid),
                read(unsaid, bare),
                read(bare, halted),
                read(gone, bare),
                read(two, halted),
                read(gone, two),
                read(halted, gone),
                read(lost, bare),
                read(bare, lost_bare),
                read(lost, halted),
                read(gone, lost_bare),
            ],
            [
                aside, counted, counted, counted, counted, aside, aside, counted, counted,
                unjudged, counted, aside, counted, aside,
            ],
            "a machine two realms list was counted or left out twice, left out with a \
             row judged saying it holds something or not saying, judged by the row of a \
             machine that is off, or not by one out of reach"
        );
    }

    #[test]
    fn an_hour_no_node_named_its_machines_in_is_unjudged_and_says_so() {
        let builders_only = r#"{"Ok":{"Builders":[{"name":"lent"}]}}"#;
        let m = crowded(
            &[builders_only.to_owned(), "not json".to_owned()],
            &[],
            &QUIET,
            "OWNER",
        );
        assert_eq!(
            (
                m.target,
                m.says.contains("no realm's node named its machines")
            ),
            (None, true),
            "an hour with no machines read passed as none crowded: {} at {:?}",
            m.says,
            m.target
        );
    }
}
