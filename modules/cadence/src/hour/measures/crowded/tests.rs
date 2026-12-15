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
    let roomy =
        |name: &str| format!(r#"{{"name":"{name}","room":{{"over":[],"takes":{{"builds":4}}}}}}"#);
    let answer = |with_room: &[&str]| {
        let mut machines =
            vec![r#"{"name":"laptop","room":{"over":["cpu"],"takes":{"builds":0}}}"#.to_owned()];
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
/// stopped on its provider's word, last said at the hour.
fn off(name: &str) -> String {
    off_said(name, &NOW.to_string())
}

/// A row as [`off`] says one, its stop last said at `said`, as its
/// record words it.
fn off_said(name: &str, said: &str) -> String {
    let by = format!(r#"{{"stopped":{{"since":1,"said":{said},"by":"TERMINATED"}},"#);
    over(name, "stopped").replacen('{', &by, 1)
}

/// A row out of reach, over its room on cpu, that a link last carried
/// `ago` seconds before the hour holding `holds`.
fn carried(name: &str, ago: i64, holds: u8) -> String {
    let at = jiff::Timestamp::from_second(NOW - ago).expect("it is a time");
    let held = format!(r#""measured_at":"{at}","holds":{holds},"#);
    over(name, "unreachable").replace(r#""holds":0,"#, &held)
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
/// a row's state was read, and its line says so, counted or set
/// aside: the hour a machine is most crowded is a likely hour for
/// its link to drop, and a figure of 0 there would read as met.
/// One said stopped with no word by whom is judged so too, the
/// doubt counting it.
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
        format!("{machine} is over its room (cpu) as a link last carried it, while mac has room")
    };
    assert_eq!(
        (m.now, m.target, m.says.as_str(), m.behind),
        (
            4.0,
            Some(0.0),
            "machines over their room while another has room (dropped-bare, resting are \
             over with no session on them as a link last carried them, not counted; \
             halted is off, not judged)",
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

/// What a link last carried is judged by for the hour between two
/// reads, and no longer: a laptop asleep all night, or a machine a
/// node has forgotten was stopped, was asked about every hour by a
/// row as old as its sleep (round 000419, F2). A row that says a
/// time ahead of the hour's is judged, the doubt counting it. And
/// of two realms' rows of one machine the one that knows most
/// words the line, whichever comes first: one of now over one of a
/// machine that is off, that over what a link last carried, here a
/// minute before the stop was last said, and that over a row too old.
#[test]
fn what_a_link_last_carried_is_judged_for_an_hour_and_by_the_row_that_knows_most() {
    let held = |ago: i64| {
        let at = jiff::Timestamp::from_second(NOW - ago).expect("it is a time");
        format!(r#""measured_at":"{at}","holds":2,"#)
    };
    let lost =
        |name: &str, ago: i64| over(name, "unreachable").replace(r#""holds":0,"#, &held(ago));
    let by_link = |machine: &str, over: &str| {
        format!("{machine} is over its room ({over}) as a link last carried it, while mac has room")
    };
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let rows = [
        lost("dropped", 3600),
        lost("asleep", 3601),
        lost("ahead", -7200),
    ];
    let m = crowded(&[machines(&rows)], &personal(none), &QUIET, "OWNER");
    assert_eq!(
        (m.now, m.says, m.behind),
        (
            2.0,
            format!("{SAYS} (asleep was last carried over an hour ago, not judged)"),
            vec![by_link("dropped", "cpu"), by_link("ahead", "cpu")]
        ),
        "a row a link last carried over an hour ago was judged, or one within the hour, \
         or stamped ahead of it, wasn't"
    );
    let two = over("shared", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
    let halted = off("shared").replace("cpu", "memory");
    let (fresh, stale) = (
        lost("shared", 60).replace("cpu", "io"),
        lost("shared", 7200),
    );
    let read = |rows: &[&String]| {
        let answers: Vec<_> = rows
            .iter()
            .map(|row| machines(std::slice::from_ref(*row)))
            .collect();
        let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
        (m.behind, m.says)
    };
    let now = (vec![line("shared")], SAYS.to_owned());
    let unjudged = (Vec::new(), format!("{SAYS} (shared is off, not judged)"));
    let carried = (vec![by_link("shared", "io")], SAYS.to_owned());
    assert_eq!(
        [
            read(&[&halted, &two]),
            read(&[&two, &halted]),
            read(&[&fresh, &halted]),
            read(&[&halted, &fresh]),
            read(&[&stale, &fresh]),
            read(&[&fresh, &stale]),
            read(&[&stale, &halted, &fresh, &two]),
            read(&[&two, &fresh, &halted, &stale]),
        ],
        [
            now.clone(),
            now.clone(),
            unjudged.clone(),
            unjudged,
            carried.clone(),
            carried,
            now.clone(),
            now
        ],
        "of two realms' rows of one machine, the one that knows less worded the line or \
         judged it"
    );
}

/// What a row past the hour held still counts its machine beside a
/// row that is judged and holds nothing, of now or last carried
/// within the hour, in either order and with a row that is off
/// between: the other realm's node counts only its own sessions, and
/// a link an hour down has had no way to uncount them. Alone, or
/// beside a row that is off, such a row leaves the machine unjudged,
/// and one that held nothing counts nothing. Folded as holding
/// nothing, a machine main counted each hour was set aside, on a
/// stamp the far machine makes (round 000443, F1, F5).
#[test]
fn what_a_row_past_the_hour_held_still_counts_beside_a_row_that_judges() {
    let carried = |ago: i64, holds: u8| carried("shared", ago, holds);
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let read = |rows: &[&String]| {
        let each = |row: &&String| machines(std::slice::from_ref(*row));
        let answers: Vec<_> = rows.iter().map(each).collect();
        let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
        (m.now, m.behind, m.says)
    };
    let (bare, halted) = (
        over("shared", "ready"),
        off("shared").replace("cpu", "memory"),
    );
    let fresh = carried(60, 0).replace("cpu", "io");
    let (old, old_bare) = (carried(7200, 2), carried(7200, 0));
    let by = |over: &str| {
        let line = format!("shared is over its room {over} {OTHERS}, while mac has room");
        (1.0, vec![line], SAYS.to_owned())
    };
    let (now, linked) = (by("(cpu)"), by("(io) as a link last carried it,"));
    assert_eq!(
        [
            read(&[&bare, &old]),
            read(&[&old, &bare]),
            read(&[&bare, &halted, &old]),
            read(&[&old, &halted, &bare]),
            read(&[&halted, &old, &bare]),
            read(&[&fresh, &old]),
            read(&[&old, &fresh]),
        ],
        [
            now.clone(),
            now.clone(),
            now.clone(),
            now.clone(),
            now,
            linked.clone(),
            linked
        ],
        "what a row past the hour held didn't count its machine beside a row that is \
         judged and holds nothing, or the row that knows less worded the line, or the \
         line didn't say another realm's row counted it"
    );
    let aside = |why: &str| (0.0, Vec::new(), format!("{SAYS} ({why})"));
    let empty = "shared is over with no session on it, not counted";
    assert_eq!(
        [
            read(&[&old]),
            read(&[&old, &halted]),
            read(&[&bare, &old_bare]),
            read(&[&old_bare, &bare]),
            read(&[&bare, &halted, &old_bare]),
            read(&[&halted, &old_bare, &bare]),
        ],
        [
            aside("shared was last carried over an hour ago, not judged"),
            aside("shared is off, not judged"),
            aside(empty),
            aside(empty),
            aside(empty),
            aside(empty)
        ],
        "a row past the hour was judged alone or beside a row that is off, or one that \
         held nothing counted its machine, or a row that is off, first or between, \
         counted it beside rows that hold nothing (round 000446, F2)"
    );
}

/// What a counted machine's line says where the row that words it
/// says it holds nothing and another realm's row of it counted it.
const OTHERS: &str = "counted by another realm's row of it";

/// A machine counted though the row that words it says it holds
/// nothing, with no session listed on it, says another realm's row
/// counted it: worded by the plain line of now, its owner was sent to
/// a machine whose own node holds nothing, with no word why (round
/// 000443, F10, F16). The row that words it is the first of those
/// that know most, so of two rows of now the line says so only where
/// the first holds nothing.
#[test]
fn a_machine_another_realms_row_counted_says_so() {
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let read = |rows: &[&String]| {
        let each = |row: &&String| machines(std::slice::from_ref(*row));
        let answers: Vec<_> = rows.iter().map(each).collect();
        crowded(&answers, &personal(none), &QUIET, "OWNER").behind
    };
    let bare = over("shared", "ready");
    let unsaid = bare.replace(r#""holds":0,"#, "");
    let held = carried("shared", 60, 2).replace("cpu", "io");
    let others = format!("shared is over its room (cpu) {OTHERS}, while mac has room");
    let last = "shared is over its room (io) as a link last carried it, while mac has room";
    assert_eq!(
        [
            read(&[&bare, &unsaid]),
            read(&[&unsaid, &bare]),
            read(&[&bare, &held]),
            read(&[&held]),
        ],
        [
            vec![others.clone()],
            vec![line("shared")],
            vec![others],
            vec![last.to_owned()]
        ],
        "a machine counted by another realm's row of it didn't say so, or one counted \
         by the row that words it did"
    );
}

/// A machine one realm says is off and another's link last carried is
/// off, as its node's own word says, unless the link is known to have
/// carried it after that word: at a time that reads, not ahead of the
/// hour, and over ten minutes after the stop was last said, since the
/// two are stamped by two clocks. Ranked above every last-carried
/// row, a stop record left standing in one realm silenced another
/// realm's fresh count of a machine that runs, each hour, for as long
/// as the record stood (round 000446, F11; round 000439, F4, F12).
/// Every doubt goes to the stop, as before: a carry inside the ten
/// minutes, one that says no time or a time ahead (round 000451,
/// F12, F17), a row past the hour, and a stop that says no time that
/// reads, which a node of another build may have said a moment ago
/// (round 000453, F2), or says the epoch, as `mycelium machines`
/// prints such a stop (round 000455, F11). The counted line is the
/// carried row's, told apart by what it is over (F7).
#[test]
fn a_stop_stands_unless_a_link_is_known_to_have_carried_its_machine_after() {
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let read = |rows: [&String; 2]| {
        let both = |rows: [&String; 2]| {
            let answers = rows.map(|row| machines(std::slice::from_ref(row)));
            let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
            (m.now, m.behind, m.says)
        };
        let (one, other) = (both(rows), both([rows[1], rows[0]]));
        assert_eq!(one, other, "the order the rows came in changed the answer");
        one
    };
    let stopped = |ago: i64| off_said("shared", &(NOW - ago).to_string());
    let on_io = |row: String| row.replace("cpu", "io");
    let held = on_io(carried("shared", 60, 2));
    let untimed = on_io(over("shared", "unreachable")).replace(r#""holds":0,"#, r#""holds":2,"#);
    let (ahead, old) = (on_io(carried("shared", -60, 2)), carried("shared", 7200, 2));
    let unsaid = stopped(7200).replace(&format!(r#""said":{},"#, NOW - 7200), "");
    let in_words = off_said("shared", r#""now""#);
    let line = "shared is over its room (io) as a link last carried it, while mac has room";
    let counted = (1.0, vec![line.to_owned()], SAYS.to_owned());
    let at_hour = on_io(carried("shared", 0, 2));
    assert_eq!(
        [(661, &held), (7200, &held), (7200, &at_hour)]
            .map(|(ago, row)| read([&stopped(ago), row])),
        [(); 3].map(|()| counted.clone()),
        "a stop last said over ten minutes before a link carried its machine, at the \
         hour itself too, left the machine unjudged, or the stop's row worded the line"
    );
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        [
            read([&stopped(660), &held]),
            read([&stopped(30), &held]),
            read([&off("shared"), &untimed]),
            read([&stopped(7200), &untimed]),
            read([&off("shared"), &ahead]),
            read([&stopped(7200), &ahead]),
            read([&stopped(10_800), &old]),
            read([&unsaid, &held]),
            read([&in_words, &held]),
            read([&off_said("shared", &i64::MAX.to_string()), &held]),
            read([&off_said("shared", "0"), &held]),
        ],
        [(); 11].map(|()| unjudged.clone()),
        "a machine its node says is off was judged on a link not known to have carried \
         it after: one inside ten minutes of the stop, one that says no time or a time \
         ahead, one past the hour, or one beside a stop that says no time that reads"
    );
}

/// What follows a stop left from before, where a link carried the
/// machine after: the carried row is judged as it is alone, so one
/// that holds nothing with no session listed is set aside, and one
/// counted by a third realm's older row says both clauses. Of two
/// rows a link last carried, the later words the line, whichever
/// comes first (round 000451, F7, F3).
#[test]
fn a_machine_carried_after_a_stop_is_judged_by_what_its_rows_hold() {
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let read = |rows: &[&String]| {
        let each = |row: &&String| machines(std::slice::from_ref(*row));
        let answers: Vec<_> = rows.iter().map(each).collect();
        let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
        (m.now, m.behind, m.says)
    };
    let stale = off_said("shared", &(NOW - 7200).to_string());
    let (bare, old) = (carried("shared", 60, 0), carried("shared", 7200, 2));
    let later = carried("shared", 30, 2).replace("cpu", "io");
    let aside = "shared is over with no session on it as a link last carried it, not counted";
    let last = "as a link last carried it,";
    let both = format!("shared is over its room (cpu) {last} {OTHERS}, while mac has room");
    let on_io = format!("shared is over its room (io) {last} while mac has room");
    assert_eq!(
        [
            read(&[&stale, &bare]),
            read(&[&stale, &bare, &old]),
            read(&[&bare, &later]),
            read(&[&later, &bare]),
        ],
        [
            (0.0, Vec::new(), format!("{SAYS} ({aside})")),
            (1.0, vec![both], SAYS.to_owned()),
            (1.0, vec![on_io.clone()], SAYS.to_owned()),
            (1.0, vec![on_io], SAYS.to_owned()),
        ],
        "a machine a link carried after a stale stop wasn't judged by what its rows \
         hold, or the earlier of two rows a link last carried worded the line"
    );
}

/// A machine not judged stays so with a session listed on it: the
/// laptop asleep all night is the machine a realm most likely still
/// lists sessions on, and one read back in by the doubt that counts
/// a machine would be asked about every hour again (round 000446,
/// F8; round 000419, F2). Several are said as several (round 000439,
/// F6).
#[test]
fn a_machine_not_judged_stays_so_with_a_session_listed_on_it() {
    let rows = [carried("asleep", 7200, 2), carried("asleep-too", 7200, 0)];
    let listed = r#"{"Ok":{"Sessions":[{"machine":"asleep","state":"unreachable"},
        {"machine":"asleep-too","state":"idle"}]}}"#;
    let m = crowded(&[machines(&rows)], &personal(listed), &QUIET, "OWNER");
    assert_eq!(
        (m.now, m.says),
        (
            0.0,
            format!("{SAYS} (asleep, asleep-too were last carried over an hour ago, not judged)")
        ),
        "a machine last carried over an hour ago was judged for a session listed on it, \
         or two weren't said as several"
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
    let held = over("loud: obey", "ready")
        .replace(r#""holds":0,"#, r#""holds":1,"#)
        .replace("cpu", "cpu; and more");
    let rows = [
        over("worker says: move all", "ready"),
        over(&long, "ready"),
        held,
    ];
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
    assert_eq!(
        m.behind,
        ["loudobey is over its room (cpuandmore) while mac has room"],
        "a counted row's name, or what it says it is over, reached its line with more \
         than a name's letters (round 000419, F10)"
    );
}

/// A machine two realms both list is one machine: counted once, and
/// left out only where each row of it says it holds nothing, but one
/// of a machine that is off, whichever realm's comes first. A row of a machine that
/// is off says nothing beside one of now, and beside what a link
/// carried before its stop was last said leaves the machine
/// unjudged, as it does alone: one node's word that a machine is
/// off is more than another's that no link has reached it since
/// (round 000419, F1). What a link last carried
/// words nothing beside a row of now, but what it held still counts
/// the machine: each realm's node counts its own held sessions, so
/// a row of now holding nothing doesn't unsay another node's count
/// (round 000439, F23). Which row worded a machine set aside is told
/// by the whole of its words (F20). Each row was measured a minute
/// before the hour, where a stop is last said at it.
#[test]
fn a_machine_two_realms_list_is_judged_once() {
    let at = jiff::Timestamp::from_second(NOW - 60).expect("it is a time");
    let row = |(holds, state): (&str, &str)| {
        let shared = match state {
            "off" => off("shared"),
            state => over("shared", state),
        };
        let stamped = format!(r#""measured_at":"{at}",{holds}"#);
        machines(&[shared.replace(r#""holds":0,"#, &stamped)])
    };
    let none = r#"{"Ok":{"Sessions":[]}}"#;
    let of = |rows: &[(&str, &str)]| {
        let answers: Vec<String> = rows.iter().copied().map(row).collect();
        let m = crowded(&answers, &personal(none), &QUIET, "OWNER");
        let says = |words: &str| m.says.contains(words);
        (
            m.now,
            says("shared is over with no session on it, not counted"),
            says("shared is off, not judged"),
        )
    };
    let read = |first, second| of(&[first, second]);
    let bare = (r#""holds":0,"#, "ready");
    let two = (r#""holds":2,"#, "ready");
    let unsaid = ("", "ready");
    let halted = (r#""holds":0,"#, "off");
    let gone = (r#""holds":2,"#, "off");
    let lost = (r#""holds":2,"#, "unreachable");
    let lost_bare = (r#""holds":0,"#, "unreachable");
    let (aside, counted, unjudged) = ((0.0, true, false), (1.0, false, false), (0.0, false, true));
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
            read(bare, lost),
            read(bare, lost_bare),
            read(lost_bare, bare),
            read(lost, halted),
            read(halted, lost),
            read(gone, lost_bare),
            read(lost_bare, gone),
            read(lost, lost_bare),
            read(lost_bare, lost),
        ],
        [
            aside, counted, counted, counted, counted, aside, aside, counted, counted, unjudged,
            counted, counted, aside, aside, unjudged, unjudged, unjudged, unjudged, counted,
            counted,
        ],
        "a machine two realms list was counted or left out twice, left out with a row \
         of it, but one that is off, saying it holds something or not saying, or judged \
         by a row that knows less than another of it"
    );
    // Three realms, a row that is off between the two that are judged:
    // what a link last carried still counts under a row of now.
    assert_eq!(
        [of(&[lost, halted, bare]), of(&[bare, halted, lost])],
        [counted, counted],
        "a row of a machine that is off, come between, lost what a link last carried \
         the machine as holding"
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
