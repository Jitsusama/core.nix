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
    /// This machine, by the name its node says.
    pub here: &'a str,
    /// When each pi host here last resumed, in seconds since the epoch
    /// (`hosts_started`); none where they couldn't be listed.
    pub started: Option<&'a [i64]>,
    /// The hour's moment, in seconds since the epoch.
    pub now: i64,
}

const SAYS: &str = "machines over their room while another has room";

/// The machines sessions sit on, as `sessions`, each realm's answer
/// naming its sessions, lists them, else why they can't be said; and
/// this machine among them while a pi host here resumes, or its hosts
/// couldn't be listed, which may be the same hour.
fn sat_on(sessions: &[(String, String)], hosts: &Hosts<'_>) -> Result<BTreeSet<String>, String> {
    let mut on = elsewhere::with_sessions(sessions)?;
    if hosts
        .started
        .is_none_or(|started| resuming(Some(started), hosts.now))
    {
        on.insert(hosts.here.to_owned());
    }
    Ok(on)
}

/// The measure of `answers`, each realm's `mycelium machines` answer. A
/// machine two realms both list is one machine, said once, and holds
/// nothing only where every row of it says so.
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
    let mut over: Vec<(Crowded, bool)> = Vec::new();
    for machine in read.into_iter().flatten() {
        let bare = machine.bare();
        match over
            .iter_mut()
            .find(|(known, _)| known.machine == machine.machine)
        {
            Some((_, every)) => *every &= bare,
            None => over.push((machine, bare)),
        }
    }
    let on = sat_on(sessions, hosts);
    let aside = |machine: &Crowded| on.as_ref().is_ok_and(|on| !on.contains(&machine.machine));
    let (empty, counted): (Vec<_>, Vec<_>) = over
        .into_iter()
        .partition(|(machine, bare)| *bare && aside(machine));
    let empty: Vec<String> = empty.into_iter().map(|(m, _)| m.machine).collect();
    // A machine that says it holds nothing, counted on a doubt.
    let doubted = counted.iter().any(|(_, bare)| *bare);
    let says = match (&on, empty.is_empty()) {
        (_, false) => {
            let left = some_of(
                &empty,
                "is over with no session on it",
                "are over with no session on them",
            );
            format!("{SAYS} ({left}, not counted)")
        }
        (Err(why), true) if doubted => format!("{SAYS} ({why}, so none is set aside)"),
        _ => SAYS.to_owned(),
    };
    let crowded: Vec<String> = counted
        .into_iter()
        .map(|(m, _)| {
            format!(
                "{} is over its room ({}) while {}",
                m.machine,
                m.over.join(", "),
                some_of(&m.roomy, "has room", "have room")
            )
        })
        .collect();
    Measure {
        key: "crowded".to_owned(),
        class: Class::Ship,
        says,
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
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    match machines.len() {
        1 => format!("{named} {one}"),
        some if some > MOST => format!("{named} and {} more {many}", some - MOST),
        _ => format!("{named} {many}"),
    }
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
    /// realm lists tell the two apart. One left out is named, and a row
    /// not of now, its link at rest or dropped, is counted whatever it
    /// last said: the sessions told of it since aren't in the list.
    #[test]
    fn a_machine_over_its_room_with_no_session_on_it_is_left_out_and_named() {
        let rows = ["laid-on", "hosted", "idle-too", "more", "and-more"].map(|m| over(m, "ready"));
        let stale = [over("rested", "stopped"), over("lost", "unreachable")];
        let all = machines(&[rows.as_slice(), stale.as_slice()].concat());
        let listed = r#"{"Ok":{"Sessions":[{"machine":"hosted","state":"idle"}]}}"#;
        let m = crowded(&[all], &personal(listed), &QUIET, "OWNER");
        assert_eq!(
            (m.now, m.target, m.says.as_str(), m.behind),
            (
                3.0,
                Some(0.0),
                "machines over their room while another has room (laid-on, idle-too, more \
                 and 1 more are over with no session on them, not counted)",
                vec![line("hosted"), line("rested"), line("lost")]
            ),
            "a machine over its room with no session on it was counted, one with a \
             session or with a row not of now wasn't, or those left out went unnamed"
        );
        let one = machines(&[over("laid-on", "ready")]);
        assert_eq!(
            crowded(&[one], &personal(listed), &QUIET, "OWNER").says,
            "machines over their room while another has room (laid-on is over with no \
             session on it, not counted)",
            "the one machine left out wasn't named"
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
    /// resume, nor where its hosts couldn't be listed; every other
    /// machine is judged as in any hour, since no host here says
    /// anything of the sessions on it.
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
            (m.behind, m.says.contains("laid-on is over with no session"))
        };
        let home = (vec![line("home")], true);
        let neither = (Vec::new(), false);
        assert_eq!(
            [
                counted(Some(&[NOW - 14 * 60])),
                counted(Some(&[NOW + 30])),
                counted(None),
                counted(Some(&[NOW - 16 * 60])),
                counted(Some(&[])),
            ],
            [home.clone(), home.clone(), home, neither.clone(), neither],
            "this machine was set aside within a pi host's resume here or with its hosts \
             unlisted, wasn't once the resume was over, or another machine was counted \
             for it"
        );
    }

    /// A machine two realms both list is one machine: counted once, and
    /// left out only where every row of it says it holds nothing now.
    #[test]
    fn a_machine_two_realms_list_is_judged_once() {
        let row = |holds: &str| {
            let row = over("shared", "ready").replace(r#""holds":0,"#, holds);
            machines(&[row])
        };
        let none = r#"{"Ok":{"Sessions":[]}}"#;
        let read = |second: &str| {
            let answers = [row(r#""holds":0,"#), row(second)];
            let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
            (
                m.now,
                m.says.contains("shared is over with no session on it"),
            )
        };
        assert_eq!(
            [read(r#""holds":0,"#), read(r#""holds":2,"#), read("")],
            [(0.0, true), (1.0, false), (1.0, false)],
            "a machine two realms list was counted or left out twice, or left out with \
             one realm's row saying it holds something or not saying"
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
