//! What a service started by a command may ask: nothing that only
//! the person's own login does. A session starts a long run as a
//! service of the person's manager, which the manager starts itself,
//! so nothing above such a service's processes is a pi and their
//! forebears alone would tell them as the person's. And what a laid
//! run asks from its holder's scope, which the node starts: as an
//! agent where an agent laid it, as the person where they did.

use super::*;

/// A stand-in for a machine's root. Its `/proc` tells the person's
/// manager, process 7, and process 41, which that manager started in
/// the control group `below` it; its `/run` keeps `started`, the
/// units that manager was asked by a command to start.
fn machine(below: &str, started: &[&str]) -> (tempfile::TempDir, Processes) {
    let root = tempfile::tempdir().expect("a stand-in for a machine's root");
    let procs = root.path().join("proc");
    for (pid, name, parent, group) in [(7, "systemd", 1, "init.scope"), (41, "mycelium", 7, below)]
    {
        let process = procs.join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(
            process.join("status"),
            format!("Name:\t{name}\nPPid:\t{parent}\n"),
        )
        .expect("its status is written");
        fs::write(process.join("cgroup"), under_manager(group)).expect("its group is written");
    }
    let kept = root.path().join("run/user/1000/systemd/transient");
    fs::create_dir_all(&kept).expect("the manager's folder is made");
    for unit in started {
        fs::write(kept.join(unit), "").expect("the unit is kept");
    }
    let processes = folder(&procs);
    (root, processes)
}

/// The control group, below the person's manager, of the scope a node
/// starts the holder of a run laid `by` in, and that scope's name,
/// both as the words the node starts a holder with say them.
fn laid_scope(by: By) -> (String, String) {
    let program = Path::new("/bin/mycelium");
    let scope = crate::hold::start::Scope::Apart;
    let words = crate::run::laid::scoped(scope, program, "abcdefghijklmnop", by);
    let given = |flag: &str| {
        words
            .iter()
            .find_map(|word| word.strip_prefix(flag))
            .expect("systemd-run is told it")
            .to_owned()
    };
    let unit = format!("{}.scope", given("--unit="));
    (format!("{}/{unit}", given("--slice=")), unit)
}

/// What speaks as the person.
fn as_the_person() -> Value {
    json!({"act": "pause", "from": "person"})
}

// A session starts a run that must outlive it as a service of the
// person's manager, and that service's processes have the manager
// for a parent: told by their forebears they were the person's own
// login, so a session could carry a quest in one act, or speak as
// the person, through one command. Such a service is refused both,
// in words that name the unit, keep how every such refusal ends,
// which a launcher reads, and end on what the asker can do.
#[test]
fn a_service_a_command_started_does_nothing_only_the_persons_own_login_does() {
    let (_root, processes) = machine("app.slice/lane-run.service", &["lane-run.service"]);
    assert_eq!(
        persons_own_or_agents(Some(41), &processes, "carry a quest"),
        Err((
            "this asks from lane-run.service, a unit a command started, so it can't carry \
             a quest: only the person's own login does. Ask it from the session itself, \
             which is judged as the agent it is"
                .to_owned(),
            true
        )),
        "a service a command started carries no quest as the person, and is told as an \
         agent's might be"
    );
    assert_eq!(
        may_say(Some(41), &processes, &as_the_person()),
        Err(
            "this asks from lane-run.service, a unit a command started, so it can't speak \
             as the person: only the person's own login says what they say. Say it from \
             the session itself, in its own name"
                .to_owned()
        ),
        "nor does it speak as the person"
    );
}

// A unit goes by a name of up to 255 letters, and a refusal that
// said it whole would run past what a caller shows on one line. So
// a refusal says the first forty letters of a longer name and marks
// the cut, and stays under 240 at the longest thing asked.
#[test]
fn a_refusal_of_a_service_a_command_started_stays_under_240_however_it_is_named() {
    let unit = format!("{}.service", "lane-run-".repeat(22));
    let (_root, processes) = machine(&format!("app.slice/{unit}"), &[&unit]);
    let named = "this asks from lane-run-lane-run-lane-run-lane-run-lane\u{2026}, a unit a \
                 command started";
    let does = "stop, resume or list agents' starts";
    let (refused, _) = persons_own_or_agents(Some(41), &processes, does)
        .expect_err("a refusal, of a service a command started");
    let unsaid = may_say(Some(41), &processes, &as_the_person())
        .expect_err("a refusal, of a service a command started");
    for refusal in [refused, unsaid] {
        assert!(
            refusal.starts_with(named),
            "the unit's name is cut at forty letters and the cut marked: {refusal}"
        );
        assert!(
            refusal.chars().count() < 240,
            "and the refusal stays under 240: {refusal}"
        );
    }
}

// What the person's own login runs in stays theirs: a service the
// machine declares, as a launcher's is; a scope a command started,
// as a terminal's is, which keeps the forebears of what runs in it;
// and a service that goes by a name no command started.
#[test]
fn a_service_the_machine_declares_and_a_scope_a_command_started_stay_the_persons_own() {
    for (below, started) in [
        ("session.slice/quickshell.service", "lane-run.service"),
        ("app.slice/kitty-41-0.scope", "kitty-41-0.scope"),
        ("app.slice/lane-run.service", "lane-ran.service"),
    ] {
        let (_root, processes) = machine(below, &[started]);
        assert_eq!(
            persons_own_or_agents(Some(41), &processes, "carry a quest"),
            Ok(()),
            "what runs in {below} carries a quest as the person"
        );
        assert_eq!(
            may_say(Some(41), &processes, &as_the_person()),
            Ok(true),
            "and speaks as the person, seen to be theirs"
        );
    }
}

// A laid run's holder is started by the node, in a scope of its own:
// nothing above its processes is a pi, and a scope is not refused as
// a service a command started is. Told by its forebears, what an
// agent's laid run asked was the person's own login's for the run's
// whole life, past the end of the session that laid it. So the scope
// an agent's is held in is read as an agent's unit, by its name. A
// run the person lays is held by the same node in the same slice,
// and stays theirs: its scope's name opens as an agent's does and is
// none of the agents' units.
#[test]
fn a_laid_run_asks_as_an_agent_or_the_person_by_who_laid_it() {
    let (below, unit) = laid_scope(By::Agent(Kind::Fence));
    let (_root, processes) = machine(&below, &[&unit]);
    assert_eq!(
        persons_own_or_agents(Some(41), &processes, "carry a quest"),
        Err((
            format!(
                "this asks from {unit}, an agent's, so it can't carry a quest: only the \
                 person's own login does"
            ),
            true
        )),
        "what runs in {below} carries no quest as the person"
    );
    assert_eq!(
        may_say(Some(41), &processes, &as_the_person()),
        Err(format!(
            "this asks from {unit}, an agent's, and an agent can't speak as the person: \
             only the person's own login says what they say"
        )),
        "nor does it speak as the person"
    );
    assert_eq!(
        judge(Some(41), &processes, &[]),
        By::Agent(Kind::Strict),
        "and a command it asks to run is an agent's, strictly fenced where no session \
         claims it"
    );

    let (below, unit) = laid_scope(By::Person);
    let (_root, processes) = machine(&below, &[&unit]);
    assert_eq!(
        persons_own_or_agents(Some(41), &processes, "carry a quest"),
        Ok(()),
        "what runs in {below} carries a quest as the person"
    );
    assert_eq!(
        may_say(Some(41), &processes, &as_the_person()),
        Ok(true),
        "and speaks as the person, seen to be theirs"
    );
}
