//! Cases of asker.rs: which unit, program and process is the shell's, which
//! window, program and parent is a portal's, which unit, program and
//! process is the sites' server's, and what each refusal says.

use super::*;

const SESSION: &str = "0::/user.slice/user-1000.slice/user@1000.service/session.slice";

#[test]
fn only_the_shells_own_unit_is_the_shell() {
    assert!(
        of_the_shell(&format!("{SESSION}/quickshell.service\n"), 1000),
        "the shell's unit"
    );
    assert!(
        !of_the_shell(&format!("{SESSION}/quickshell.service\n"), 1001),
        "the shell's unit under another account"
    );
    for other in [
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/pi-host.service\n".to_owned(),
        format!("{SESSION}/quickshell.service/fenced.scope\n"),
        format!("{SESSION}/not-quickshell.service\n"),
        format!("{SESSION}/quickshell.service.d\n"),
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/quickshell.service\n"
            .to_owned(),
        "0::/user.slice/user-1000.slice/user@1001.service/session.slice/quickshell.service\n"
            .to_owned(),
        "0::/system.slice/session.slice/quickshell.service\n".to_owned(),
        "0::/x/user.slice/user-1000.slice/user@1000.service/session.slice/quickshell.service\n"
            .to_owned(),
        "0::/user.slice/user-someone.slice/user@someone.service/session.slice/quickshell.service\n"
            .to_owned(),
        "0::/user.slice/user-.slice/user@.service/session.slice/quickshell.service\n".to_owned(),
        "0::/\n".to_owned(),
        String::new(),
        "1:name=systemd:/quickshell.service\n".to_owned(),
    ] {
        assert!(!of_the_shell(&other, 1000), "{other:?} isn't the shell");
    }
}

#[test]
fn only_quickshells_own_program_is_the_shell() {
    for shell in [
        "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/.quickshell-wrapped",
        "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/quickshell",
    ] {
        assert!(the_shells_program(shell), "{shell} is the shell's");
    }
    // What runs beside it in its unit: pi-ask's pi and bash, its helpers.
    for other in [
        "/nix/store/giny1jia-nodejs-22.23.5/bin/node",
        "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
        "/run/current-system/sw/bin/litra",
        "/nix/store/x/bin/quickshell-helper",
        "",
    ] {
        assert!(!the_shells_program(other), "{other:?} isn't the shell's");
    }
}

fn in_the_shells_unit(pid: u32, exe: &str) -> Seen {
    Seen {
        pid,
        parent: 2_210,
        cgroup: format!("{SESSION}/quickshell.service\n"),
        exe: exe.to_owned(),
        terminal: None,
    }
}

const WRAPPED: &str = "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/.quickshell-wrapped";

#[test]
fn only_the_shells_main_process_is_the_shell() {
    let shell = in_the_shells_unit(4_106_561, WRAPPED);
    assert!(
        takes(&shell, 1000, || Ok(4_106_561)).expect("asked"),
        "the unit's main process"
    );
    // A helper in the unit, or its child or orphan, running a program
    // named quickshell: the store's own with its own QML, or a copy.
    assert!(
        !takes(&in_the_shells_unit(4_200_000, WRAPPED), 1000, || Ok(
            4_106_561
        ))
        .expect("asked"),
        "a process beside the main one isn't the shell"
    );
    assert!(
        !takes(&shell, 1000, || Ok(0)).expect("asked"),
        "no main process, as while the shell restarts, is no shell"
    );
    assert!(
        takes(&shell, 1000, || Err(io::Error::other("no bus"))).is_err(),
        "a manager that can't be asked refuses"
    );
}

#[test]
fn the_manager_is_asked_only_once_the_rest_holds() {
    let asked = || -> io::Result<u32> { panic!("the manager was asked") };
    let node = in_the_shells_unit(4_106_561, "/nix/store/giny1jia-nodejs-22.23.5/bin/node");
    assert!(
        !takes(&node, 1000, asked).expect("not asked"),
        "pi-ask's pi"
    );
    let elsewhere = Seen {
        cgroup: format!("{SESSION}/not-quickshell.service\n"),
        ..in_the_shells_unit(4_106_561, WRAPPED)
    };
    assert!(
        !takes(&elsewhere, 1000, asked).expect("not asked"),
        "another unit"
    );
}

const APPS: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice";

#[test]
fn only_a_scope_named_for_a_terminals_window_is_a_window() {
    for (window, terminal) in [("kitty-495074-0.scope", 495_074), ("kitty-7-12.scope", 7)] {
        assert_eq!(
            window_of(&format!("{APPS}/{window}\n"), 1000),
            Some(Window::Own(terminal)),
            "{window} in the app slice is a window of the terminal its scope names"
        );
    }
    let agents = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
    assert_eq!(
        window_of(&format!("{agents}/kitty-22063-0.scope\n"), 1000),
        Some(Window::Agents(22063)),
        "one in the agents' slice is a window of the terminal its scope names"
    );
    for other in [
        // What ran on the person's machine beside their portal: a
        // held pi, a hosted session's command and the pi hosts.
        format!("{agents}/mycelium-pi-5e55.scope\n"),
        format!(
            "{}/jobs-work.slice/pi-spawner-1.scope\n",
            agents.replace("agents", "jobs")
        ),
        format!("{}/kitty-1-0.scope\n", agents.replace("agents", "jobs")),
        format!("{agents}/pi-host-work-attended.service\n"),
        format!("{APPS}/kitty-495074-0.scope/inner.scope\n"),
        format!("{APPS}/app.slice/kitty-495074-0.scope\n"),
        format!("{APPS}/kitty-495074.scope\n"),
        format!("{APPS}/kitty--0.scope\n"),
        format!("{APPS}/kitty-495074-.scope\n"),
        format!("{APPS}/kitty-495074-0-1.scope\n"),
        format!("{APPS}/kitty-4a-0.scope\n"),
        format!("{APPS}/kitty-99999999999-0.scope\n"),
        format!("{APPS}/kitty-495074-0.service\n"),
        format!("{APPS}/akitty-495074-0.scope\n"),
        format!("{APPS}/foot-495074-0.scope\n"),
        format!("{SESSION}/kitty-495074-0.scope\n"),
        format!("{}/kitty-1-0.scope\n", APPS.replace("@1000", "@1001")),
        format!(
            "{}/kitty-1-0.scope\n",
            APPS.replace("user-1000", "user-1001")
        ),
        "0::/system.slice/app.slice/kitty-1-0.scope\n".to_owned(),
        "1:name=systemd:/app.slice/kitty-1-0.scope\n".to_owned(),
        "0::/\n".to_owned(),
        String::new(),
    ] {
        assert_eq!(window_of(&other, 1000), None, "{other:?} is no window");
    }
    assert_eq!(
        window_of(&format!("{APPS}/kitty-495074-0.scope\n"), 1001),
        None,
        "a window under another account"
    );
}

const PORTALS: &str = "/nix/store/spp4qpnn-portal-0.1.0/bin/portal";

/// What runs `exe` in `scope`, typed in a shell of terminal 495074.
fn in_scope(scope: &str, exe: &str) -> Seen {
    Seen {
        pid: 495_194,
        parent: 495_100,
        cgroup: format!("{scope}\n"),
        exe: exe.to_owned(),
        terminal: Some(495_074),
    }
}

mod terminal;

#[test]
fn only_the_portals_program_in_a_window_of_the_persons_is_a_portal() {
    let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
    let own = format!("{APPS}/kitty-495074-0.scope");
    assert!(
        portals(&in_scope(&own, PORTALS), 1000, unasked).expect("not asked"),
        "the portal in a window of their own terminal"
    );
    // The commonest thing in such a window, and a pi they started there.
    for other in [
        "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
        "/nix/store/giny1jia-nodejs-22.23.5/bin/node",
    ] {
        assert!(
            !portals(&in_scope(&own, other), 1000, unasked).expect("not asked"),
            "{other} in a window is no portal"
        );
    }
    let unit = format!("{SESSION}/quickshell.service");
    assert!(
        !portals(&in_scope(&unit, PORTALS), 1000, unasked).expect("not asked"),
        "the portal outside any window is no portal of theirs"
    );
    let sessions = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
    let theirs = format!("{sessions}/kitty-22063-0.scope");
    let opened = || Seen {
        parent: 22063,
        ..in_scope(&theirs, PORTALS)
    };
    assert!(
        portals(&opened(), 1000, || Ok(22063)).expect("asked"),
        "the portal the sessions' terminal opened a window to run, as the shell asks it"
    );
    assert!(
        !portals(&opened(), 1000, || Ok(31000)).expect("asked"),
        "the portal in a terminal an agent started is none of theirs"
    );
    // What a session's window holds: the session, and what it starts.
    assert!(
        !portals(&in_scope(&theirs, PORTALS), 1000, unasked).expect("not asked"),
        "the portal a session started in its own window is none of theirs"
    );
    assert!(
        !portals(
            &in_scope(&theirs, "/nix/store/x-bash/bin/bash"),
            1000,
            unasked
        )
        .expect("not asked"),
        "the manager is asked only of the portal's program"
    );
    let none = Seen {
        parent: 0,
        ..in_scope(&format!("{sessions}/kitty-0-0.scope"), PORTALS)
    };
    assert!(
        !portals(&none, 1000, unasked).expect("not asked"),
        "no main process, as while the sessions' terminal starts, names no terminal"
    );
    assert!(
        portals(&opened(), 1000, || Err(io::Error::other("no bus"))).is_err(),
        "a manager that can't be asked refuses"
    );
}

#[test]
fn what_isnt_proved_is_told_which_it_is() {
    let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
    let own = format!("{APPS}/kitty-495074-0.scope");
    let unit = format!("{SESSION}/quickshell.service");
    let moved = "0::/user.slice/user-1000.slice/user@1000.service/jobs.slice/\
                 jobs-awaited.slice/work-2214-3404643.scope";
    let sessions = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
    assert_eq!(
        portal_or_why(&in_scope(&own, PORTALS), 1000, unasked).expect("not asked"),
        Ok(()),
        "the portal in a window of their own is refused nothing"
    );
    for (scope, exe, wanted, which) in [
        (
            &*unit,
            WRAPPED,
            REFUSED,
            "a shell not its unit's main process",
        ),
        (
            &*own,
            WRAPPED,
            UNPROVED,
            "a program by the shell's name outside its unit",
        ),
        (&*unit, PORTALS, UNWINDOWED, "the portal in a unit"),
        (
            moved,
            PORTALS,
            UNWINDOWED,
            "the portal the sorter of busy work moved",
        ),
        (
            &*format!("{sessions}/kitty-22063-0.scope"),
            PORTALS,
            UNWINDOWED,
            "the portal a session started in its own window",
        ),
        (
            &*own,
            "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
            UNPROVED,
            "any other program",
        ),
    ] {
        let told = portal_or_why(&in_scope(scope, exe), 1000, unasked).expect("not asked");
        assert_eq!(told, Err(wanted), "{which}");
        let words = told.expect_err("a refusal");
        assert!(
            words == REFUSED || words.ends_with("`mycelium sprout` starts it as whoever runs it"),
            "{which}: a refusal not the shell's own ends on the road that works from there"
        );
    }
    // Through the manager's answer, as the socket asks it.
    let opened = Seen {
        parent: 22063,
        ..in_scope(&format!("{sessions}/kitty-22063-0.scope"), PORTALS)
    };
    assert_eq!(
        portal_or_why(&opened, 1000, || Ok(22063)).expect("asked"),
        Ok(()),
        "the portal the sessions' terminal opened is refused nothing"
    );
    assert_eq!(
        portal_or_why(&opened, 1000, || Ok(31000)).expect("asked"),
        Err(UNWINDOWED),
        "the portal in a terminal an agent started is told it wasn't shown to be in a window"
    );
}

#[test]
fn a_parent_is_read_from_the_status_files_own_line() {
    let status = "Name:\tportal\nUmask:\t0022\nState:\tS (sleeping)\nTgid:\t495194\n\
                  Ngid:\t0\nPid:\t495194\nPPid:\t495074\nTracerPid:\t0\nUid:\t1000\t1000\n";
    assert_eq!(
        parent_in(status),
        Some(495_074),
        "the PPid line, and no line beside it"
    );
    // A name its process chose, holding what reads as the line: the kernel
    // writes its line break escaped, so the line is the name's still.
    let named = "Name:\tx\\nPPid:\t22063\nPid:\t7\nPPid:\t1\n";
    assert_eq!(parent_in(named), Some(1), "a name can't say the parent");
    assert_eq!(
        parent_in("PPid:\t0\n"),
        Some(0),
        "one with no parent says 0, which no terminal's pid is"
    );
    for none in [
        "Name:\tportal\nPid:\t7\n",
        "PPid:\n",
        "PPid:\tmany\n",
        "PPid:\t-1\n",
        " PPid:\t7\n",
        "",
    ] {
        assert_eq!(parent_in(none), None, "{none:?} names no parent");
    }
}

#[test]
fn a_peer_is_read_with_the_parent_the_kernel_names() {
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    match peer_of(&ours) {
        Ok((_, seen)) => {
            assert_eq!(seen.pid, std::process::id(), "this test is its own peer");
            assert_eq!(
                seen.parent,
                std::os::unix::process::parent_id(),
                "its parent, as the kernel names it"
            );
        }
        // The lent builders' kernel names no peer by pidfd.
        Err(why) => assert!(
            why.to_string().contains("names no peer by pidfd"),
            "the peer couldn't be read: {why}"
        ),
    }
}

#[test]
fn only_the_stores_own_portal_is_a_portals_program() {
    for portal in [
        "/nix/store/spp4qpnn-portal-0.1.0/bin/portal",
        "/nix/store/ii8xkz17-ostiole-0.2.0/bin/ostiole",
    ] {
        assert!(the_portals_program(portal), "{portal} is the portal's");
    }
    for other in [
        "/home/someone/bin/portal",
        "/tmp/nix/store/x-portal/bin/portal",
        "/nix/store/portal",
        "/nix/store//bin/portal",
        "/nix/store/x-portal-0.1.0/bin/portal-record",
        "/nix/store/x-portal-0.1.0/libexec/portal",
        "/nix/store/x-portal-0.1.0/bin/sub/portal",
        "/nix/store/x-portal-0.1.0/bin/portal (deleted)",
        "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
        "nix/store/x-portal-0.1.0/bin/portal",
        "",
    ] {
        assert!(!the_portals_program(other), "{other:?} isn't the portal's");
    }
}

#[test]
fn what_the_shell_proved_is_the_launcher_and_what_is_neither_says_so() {
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    assert_eq!(
        surface(Ok(()), &ours),
        Ok(LAUNCHER),
        "the shell, proved, asks from the launcher"
    );
    let neither = surface(Err(REFUSED.to_owned()), &ours).expect_err("this test is neither");
    // As below: the lent builders' kernel names no peer by pidfd.
    assert!(
        neither == UNPROVED || neither.contains("names no peer by pidfd"),
        "a sprout's refusal says both surfaces and the way on: {neither}"
    );
    let no_bus = "who asked can't be told: no bus".to_owned();
    assert_eq!(
        surface(Err(no_bus.clone()), &ours),
        Err(no_bus),
        "a shell that couldn't be told for one is told why, and not that it is neither"
    );
}

#[test]
fn a_process_not_the_shells_is_refused() {
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    let refused = the_shell(&ours).expect_err("this test isn't the shell");
    // The lent builders run Linux 6.1, where who asked can't be told;
    // there that refusal is what's held to.
    assert!(
        refused == REFUSED || refused.contains("names no peer by pidfd"),
        "it says why: {refused}"
    );
}

const BACKGROUND: &str = "0::/user.slice/user-1000.slice/user@1000.service/background.slice";

const SITES: &str = "/nix/store/7q1cfb2k-local-sites-0.1.0/bin/local-sites";

fn in_the_sites_unit(pid: u32, exe: &str) -> Seen {
    Seen {
        pid,
        parent: 2_210,
        cgroup: format!("{BACKGROUND}/local-sites.service\n"),
        exe: exe.to_owned(),
        terminal: None,
    }
}

#[test]
fn only_the_sites_servers_own_unit_is_the_sites() {
    assert!(
        of_the_sites(&format!("{BACKGROUND}/local-sites.service\n"), 1000),
        "the sites' server's unit wasn't taken for it"
    );
    assert!(
        !of_the_sites(&format!("{BACKGROUND}/local-sites.service\n"), 1001),
        "the sites' server's unit under another account was taken for it"
    );
    for other in [
        // The unit that builds the sites' home, in the same slice.
        format!("{BACKGROUND}/local-sites-home.service\n"),
        format!("{BACKGROUND}/local-sites.service/fenced.scope\n"),
        format!("{BACKGROUND}/local-sites.service.d\n"),
        format!("{BACKGROUND}/agents.service\n"),
        format!("{SESSION}/local-sites.service\n"),
        format!("{APPS}/local-sites.service\n"),
        format!("{SESSION}/quickshell.service\n"),
        "0::/user.slice/user-1000.slice/user@1001.service/background.slice/local-sites.service\n"
            .to_owned(),
        "0::/system.slice/background.slice/local-sites.service\n".to_owned(),
        "0::/system.slice/local-sites.service\n".to_owned(),
        "0::/\n".to_owned(),
        String::new(),
        "1:name=systemd:/local-sites.service\n".to_owned(),
    ] {
        assert!(
            !of_the_sites(&other, 1000),
            "{other:?} was taken for the sites' server's unit"
        );
    }
    assert!(
        !of_the_shell(&format!("{BACKGROUND}/quickshell.service\n"), 1000),
        "a unit by the shell's name in the sites' server's slice was taken for the shell's"
    );
}

#[test]
fn only_the_stores_own_sites_server_is_the_sites_program() {
    assert!(
        the_sites_program(SITES),
        "{SITES} wasn't taken for the sites' server's"
    );
    for other in [
        "/home/someone/bin/local-sites",
        "/tmp/nix/store/x-local-sites/bin/local-sites",
        "/nix/store/local-sites",
        "/nix/store//bin/local-sites",
        "/nix/store/x-local-sites-0.1.0/bin/local-sites-prove",
        "/nix/store/x-local-sites-0.1.0/libexec/local-sites",
        "/nix/store/x-local-sites-0.1.0/bin/sub/local-sites",
        "/nix/store/x-local-sites-0.1.0/bin/local-sites (deleted)",
        "/nix/store/x-coreutils-9.8/bin/mkdir",
        PORTALS,
        WRAPPED,
        "",
    ] {
        assert!(
            !the_sites_program(other),
            "{other:?} was taken for the sites' server's"
        );
    }
    assert!(
        !the_portals_program(SITES) && !the_shells_program(SITES),
        "the sites' server's program was taken for a portal's or the shell's"
    );
}

#[test]
fn only_the_sites_servers_main_process_is_the_sites() {
    let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
    let sites = in_the_sites_unit(3_301, SITES);
    assert!(
        is_the_sites(&sites, 1000, || Ok(3_301)).expect("asked"),
        "the unit's main process, running the sites' server's program, wasn't taken for it"
    );
    assert!(
        !is_the_sites(&in_the_sites_unit(3_400, SITES), 1000, || Ok(3_301)).expect("asked"),
        "a process beside the unit's main one was taken for the sites' server"
    );
    assert!(
        !is_the_sites(&sites, 1000, || Ok(0)).expect("asked"),
        "with no main process, as while the unit restarts, one was taken for the sites' server"
    );
    assert!(
        is_the_sites(&sites, 1000, || Err(io::Error::other("no bus"))).is_err(),
        "a manager that couldn't be asked didn't refuse"
    );
    // What the unit runs before its server, and the server's own
    // program run from his browser's link to prove it, in a scope.
    let before = in_the_sites_unit(3_301, "/nix/store/x-coreutils-9.8/bin/mkdir");
    let prover = Seen {
        cgroup: format!("{APPS}/app-local\\x2dsites\\x2dprove-77.scope\n"),
        ..in_the_sites_unit(3_301, SITES)
    };
    let elsewhere = Seen {
        cgroup: format!("{SESSION}/quickshell.service\n"),
        ..in_the_sites_unit(3_301, SITES)
    };
    for (other, which) in [
        (before, "another program in the unit"),
        (prover, "the server's program outside its unit"),
        (elsewhere, "the server's program in the shell's unit"),
    ] {
        assert!(
            !is_the_sites(&other, 1000, unasked).expect("not asked"),
            "{which} was taken for the sites' server"
        );
    }
    assert!(
        !takes(&sites, 1000, unasked).expect("not asked"),
        "the sites' server was taken for the shell"
    );
    assert!(
        !is_the_sites(&in_the_shells_unit(4_106_561, WRAPPED), 1000, unasked).expect("not asked"),
        "the shell was taken for the sites' server"
    );
}

#[test]
fn a_process_not_the_sites_servers_is_told_so() {
    let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
    let refused = the_sites(&ours).expect_err("this test isn't the sites' server");
    // As of the shell: the lent builders' kernel names no peer by pidfd.
    assert!(
        refused == NOT_THE_SITES || refused.contains("names no peer by pidfd"),
        "it says why: {refused}"
    );
    assert_eq!(PAGE, "page", "the surface a page's words are said on");
}

#[test]
fn a_command_that_never_answers_in_time_is_given_up_on() {
    let mut never = Command::new("sleep");
    never.arg("600");
    let said = said_within(never, Duration::from_millis(50));
    assert_eq!(
        said.map(|heard| heard.status.success())
            .map_err(|why| why.kind()),
        Err(io::ErrorKind::TimedOut),
        "a command still running once its patience is spent is given up on"
    );
}

#[test]
fn a_command_given_up_on_is_ended_and_waited_out() {
    use std::os::unix::process::ExitStatusExt;
    let never = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("sleep runs");
    let ended = given_up(never).expect("it is ended");
    assert_eq!(
        ended.signal(),
        Some(libc::SIGKILL),
        "it was killed and its end read, so none of it is left: {ended:?}"
    );
}

#[test]
fn a_command_that_fails_is_heard_with_why_and_how_it_ended() {
    let mut failing = Command::new("sh");
    failing.args(["-c", "echo why >&2; exit 3"]);
    let said = said_within(failing, Duration::from_secs(600)).expect("sh runs");
    assert_eq!(said.status.code(), Some(3), "how it ended: {said:?}");
    assert_eq!(said.stderr, b"why\n", "what it wrote of why is heard");
}

#[test]
fn a_command_that_answers_is_heard_whole() {
    let mut quick = Command::new("echo");
    quick.arg("4242");
    let said = said_within(quick, Duration::from_secs(600)).expect("echo runs");
    assert!(said.status.success(), "echo ended well: {said:?}");
    assert_eq!(said.stdout, b"4242\n", "all it wrote is heard");
}

#[test]
fn a_manager_that_never_answers_is_said_so_by_its_unit() {
    let silent = io::Error::new(io::ErrorKind::TimedOut, "it didn't answer in time");
    let why = main_pid_said(SHELL_UNIT, Err(silent), Duration::from_secs(7))
        .expect_err("nothing was said");
    assert_eq!(
        why.to_string(),
        "systemd didn't say the main process of quickshell.service within 7 s; asking again \
         works once it answers",
        "the refusal names the unit, how long was waited and what mends it"
    );
}

#[test]
fn what_the_manager_names_is_read_as_the_units_main_process() {
    use std::os::unix::process::ExitStatusExt;
    let said = |code: i32, stdout: &str, stderr: &str| {
        Ok(Output {
            status: std::process::ExitStatus::from_raw(code << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        })
    };
    assert_eq!(
        main_pid_said(SHELL_UNIT, said(0, "4242\n", ""), MANAGER_PATIENCE).ok(),
        Some(4242),
        "the pid it wrote"
    );
    let failed = main_pid_said(SHELL_UNIT, said(1, "", "no bus\n"), MANAGER_PATIENCE)
        .expect_err("it failed");
    assert_eq!(
        failed.to_string(),
        "systemd couldn't say the main process of quickshell.service: no bus",
        "a failure says what systemd wrote"
    );
    let unnamed =
        main_pid_said(SHELL_UNIT, said(0, "soon\n", ""), MANAGER_PATIENCE).expect_err("no pid");
    assert_eq!(
        unnamed.to_string(),
        "systemd named no main process for quickshell.service",
        "words that are no pid name none"
    );
}
