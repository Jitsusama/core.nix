//! Cases of the terminal a portal of the app slice runs under: which
//! program is a terminal's, which process above one is its terminal,
//! and that a scope only named as a window's holds no portal.

use super::*;

const TERMINAL: &str = "/nix/store/50lqvkgn-kitty-0.50.0/bin/.kitty-wrapped";
const BASH: &str = "/nix/store/hasnvc0j-bash-5.3p20/bin/bash";

#[test]
fn a_scope_only_named_as_a_windows_holds_no_portal_of_theirs() {
    let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
    let own = format!("{APPS}/kitty-495074-0.scope");
    // Any process of the account may ask its manager for a scope by
    // a window's name and run the store's portal in it.
    for (terminal, which) in [
        (None, "under no terminal"),
        (Some(31_000), "under a terminal its scope doesn't name"),
    ] {
        let named = Seen {
            terminal,
            ..in_scope(&own, PORTALS)
        };
        assert!(
            !portals(&named, 1000, unasked).expect("not asked"),
            "the portal {which} is in no window of theirs"
        );
        let told = portal_or_why(&named, 1000, unasked).expect("not asked");
        assert_eq!(told, Err(UNWINDOWED), "the portal {which} is told so");
    }
    let other = Seen {
        terminal: Some(7),
        ..in_scope(&format!("{APPS}/kitty-7-12.scope"), PORTALS)
    };
    assert!(
        portals(&other, 1000, unasked).expect("not asked"),
        "the portal under the terminal its window's scope names"
    );
}

#[test]
fn only_the_stores_own_terminal_is_a_terminals_program() {
    for terminal in [TERMINAL, "/nix/store/50lqvkgn-kitty-0.50.0/bin/kitty"] {
        assert!(
            the_terminals_program(terminal),
            "{terminal} is the terminal's"
        );
    }
    for other in [
        "/home/someone/bin/kitty",
        "/nix/store/50lqvkgn-kitty-0.50.0/bin/kitten",
        "/nix/store/50lqvkgn-kitty-0.50.0/lib/kitty",
        BASH,
        PORTALS,
        "",
    ] {
        assert!(
            !the_terminals_program(other),
            "{other:?} isn't the terminal's"
        );
    }
}

#[test]
fn the_terminal_above_is_the_nearest_running_the_stores_terminal() {
    let kin = |pid: u32| -> Option<(u32, String)> {
        let (above, exe) = match pid {
            600 => (500, BASH),
            500 => (400, TERMINAL),
            400 => (300, BASH),
            300 => (2_210, "/nix/store/50lqvkgn-kitty-0.50.0/bin/kitty"),
            250 => (2_210, "/home/someone/bin/kitty"),
            240 => (300, ""),
            2_210 => (1, "/nix/store/x-systemd-258/lib/systemd/systemd"),
            0 | 1 => panic!("process {pid} was read"),
            _ => return None,
        };
        Some((above, exe.to_owned()))
    };
    for (parent, terminal, which) in [
        (
            600,
            Some(500),
            "the nearest, past the shell it was typed in",
        ),
        (500, Some(500), "the one that started it"),
        (400, Some(300), "one by its unwrapped name"),
        (240, Some(300), "one past a program that can't be read"),
        (250, None, "a file by its name outside the store is none"),
        (2_210, None, "the first process is read by nothing"),
        (1, None, "what the first process started"),
        (0, None, "what the kernel started"),
        (77, None, "one whose parent ended"),
    ] {
        assert_eq!(terminal_above(parent, kin), terminal, "{which}");
    }
    // A terminal further above than is read is none.
    let deep = |pid: u32| {
        Some(if pid == 1_000 {
            (1, TERMINAL.to_owned())
        } else {
            (pid - 1, BASH.to_owned())
        })
    };
    let reach = u32::try_from(FOREBEARS).expect("a few");
    assert_eq!(
        terminal_above(1_000 + reach - 1, deep),
        Some(1_000),
        "the last one read"
    );
    assert_eq!(terminal_above(1_000 + reach, deep), None, "one further");
}

/// Lays process `pid` in `procs`, a stand-in for `/proc`: started by
/// `parent` and running `exe`, which none can read where it is empty.
fn lays(procs: &Path, pid: u32, parent: u32, exe: &str) {
    let of = procs.join(pid.to_string());
    std::fs::create_dir_all(&of).expect("a process's folder is made");
    let status = format!("Name:\tportal\nPid:\t{pid}\nPPid:\t{parent}\nTracerPid:\t0\n");
    std::fs::write(of.join("status"), status).expect("its status is written");
    std::fs::write(
        of.join("cgroup"),
        format!("{APPS}/kitty-495074-{pid}.scope\n"),
    )
    .expect("its cgroup is written");
    if !exe.is_empty() {
        std::os::unix::fs::symlink(exe, of.join("exe")).expect("its program is linked");
    }
}

#[test]
fn the_portal_read_standing_on_a_desk_is_a_portal_in_a_window_of_theirs() {
    let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
    // As read on a desk on 18 December 2026: the portal, its unified
    // line and what is above it, the account's manager unread.
    let procs = std::env::temp_dir().join(format!("asker-desk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&procs);
    let portal = "/nix/store/9n2nmpm3vbp0h3ayz3w3n3hhdbpwy9ai-portal-0.1.0/bin/portal";
    let kitty = "/nix/store/50lqvkgn9j7akpdd7rcjxnhsg40qmp5x-kitty-0.50.0/bin/.kitty-wrapped";
    lays(&procs, 2_875_021, 2_874_914, portal);
    lays(&procs, 2_874_914, 2_450, kitty);
    lays(&procs, 2_450, 1, "");
    let line = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/\
                kitty-2874914-0.scope\n";
    std::fs::write(procs.join("2875021").join("cgroup"), line).expect("its line is written");
    let seen = seen_in(&procs, 2_875_021);
    std::fs::remove_dir_all(&procs).expect("the case's folder is removed");
    let seen = seen.expect("it is read");
    assert_eq!(
        seen.terminal,
        Some(2_874_914),
        "the terminal that started it"
    );
    assert!(
        portals(&seen, 1000, unasked).expect("not asked"),
        "the portal standing in their own terminal is a portal in a window of theirs"
    );
}

#[test]
fn what_is_read_of_a_process_names_the_terminal_it_runs_under() {
    let procs = std::env::temp_dir().join(format!("asker-procs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&procs);
    lays(&procs, 495_074, 2_210, TERMINAL);
    lays(&procs, 495_100, 495_074, BASH);
    lays(&procs, 495_194, 495_100, PORTALS);
    // One under a program of another account's, and one a unit started.
    lays(&procs, 600, 495_074, "");
    lays(&procs, 700, 600, PORTALS);
    lays(
        &procs,
        2_210,
        1,
        "/nix/store/x-systemd-258/lib/systemd/systemd",
    );
    lays(&procs, 800, 2_210, PORTALS);
    lays(&procs, 900, 0, "");
    let read = |pid| seen_in(&procs, pid);
    let (typed, under, started) = (read(495_194), read(700), read(800));
    let (unread, none) = (read(900), read(5));
    std::fs::remove_dir_all(&procs).expect("the case's folder is removed");
    let typed = typed.expect("it is read");
    assert_eq!(
        (typed.pid, typed.parent, &*typed.exe, typed.terminal),
        (495_194, 495_100, PORTALS, Some(495_074)),
        "a portal typed in a shell of its terminal"
    );
    assert_eq!(
        typed.cgroup,
        format!("{APPS}/kitty-495074-495194.scope\n"),
        "its own cgroup"
    );
    let terminal = |seen: io::Result<Seen>| seen.expect("it is read").terminal;
    assert_eq!(terminal(under), Some(495_074), "past a program unread");
    assert_eq!(terminal(started), None, "one no terminal started");
    assert!(unread.is_err(), "one whose own program can't be read");
    assert!(none.is_err(), "one that isn't there");
}
