//! How typing reads niri and kitty, and says a type to the journal.

use super::*;
use serde_json::json;

#[test]
fn the_launcher_holding_the_keys_is_read_from_its_layer() {
    let holding = json!({"Ok": {"Layers": [
        {"namespace": "launcher", "keyboard_interactivity": "Exclusive"}]}});
    let shown = json!({"Ok": {"Layers": [
        {"namespace": "launcher", "keyboard_interactivity": "None"},
        {"namespace": "margin", "keyboard_interactivity": "Exclusive"}]}});
    assert_eq!(let_go(&holding.to_string()), Some(false));
    assert_eq!(let_go(&shown.to_string()), Some(true));
    assert_eq!(let_go("{\"Ok\": {\"Windows\": []}}"), None);
}

#[test]
fn the_focused_window_is_read_with_its_process_and_app() {
    let one = json!({"Ok": {"FocusedWindow": {"id": 7, "pid": 42, "app_id": "firefox"}}});
    assert_eq!(
        focused(&one.to_string()),
        Some(Some(Window {
            id: 7,
            pid: Some(42),
            app_id: "firefox".to_owned()
        }))
    );
    assert_eq!(focused("{\"Ok\": {\"FocusedWindow\": null}}"), Some(None));
    assert_eq!(focused("not niri"), None);
}

#[test]
fn kitty_is_asked_where_it_was_told_to_listen_else_by_its_pid() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(
        listens_on(
            &words("kitty --listen-on unix:/run/user/1000/k.sock --class x"),
            9
        ),
        "unix:/run/user/1000/k.sock"
    );
    assert_eq!(
        listens_on(&words("kitty --listen-on=unix:@agentic-1"), 9),
        "unix:@agentic-1"
    );
    assert_eq!(listens_on(&words("kitty"), 9), "unix:@kitty-9");
}

#[test]
fn only_a_kitty_listening_at_an_abstract_address_answers_alone() {
    assert!(kittys_alone("unix:@kitty-9"), "kitty.conf's own address");
    for address in [
        "unix:/run/user/1000/pi-sessions/kitty.sock",
        "tcp:localhost:5000",
        "unix:",
        "",
    ] {
        assert!(
            !kittys_alone(address),
            "{address:?} could be taken by another program"
        );
    }
}

/// A listener bound at the abstract name `name`.
fn bound(name: &[u8]) -> std::io::Result<std::os::unix::net::UnixListener> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};
    SocketAddr::from_abstract_name(name).and_then(|at| UnixListener::bind_addr(&at))
}

/// What the names tried for a forged row met, so a setup that can't
/// forge a row at all says so, where each kind of miss ended in the one
/// sentence and was taken for chance (a council, 2026-12-13).
#[derive(Default)]
struct Tried {
    unbound: u32,
    unread: u32,
    unforged: u32,
    unsquatted: u32,
    behind: u32,
}

/// A listener at a name whose tail writes `fake` as a row of its own in
/// /proc/net/unix, ahead of the row of the listener at `name`.
///
/// Where a name's row comes in the table is the kernel's to choose, by
/// the name: bucket by bucket, the newest first within one, a name's
/// bucket being the two bytes of its address's 16-bit checksum, one
/// exclusive-ored with the other (worked by hand and held against a 7.3
/// kernel's table, where 300 names came in just that order,
/// 2026-12-13). Names that differ in a decimal count reach only a band
/// of buckets, so with 256 of them none was ahead once (2026-12-13),
/// which failed the case by chance beside a change to another crate,
/// and 4096 only made that rarer. Two raw bytes side by side walk the
/// checksum through every value, so within some hundreds of names one
/// lands in the first bucket, ahead of whatever is there, whatever the
/// squatter's name. Were the table ordered another way, all 65536
/// would be tried before the case fails, saying what they met.
fn forged_ahead(name: &str, fake: &str) -> std::os::unix::net::UnixListener {
    let own = format!(" @{name}");
    let mut tried = Tried::default();
    let ahead = (0..=u16::MAX).find_map(|nth| {
        let forging = [
            b"f".as_slice(),
            nth.to_be_bytes().as_slice(),
            b"\n".as_slice(),
            fake.as_bytes(),
        ]
        .concat();
        let Ok(forging) = bound(&forging) else {
            tried.unbound += 1;
            return None;
        };
        let Ok(unix) = std::fs::read("/proc/net/unix") else {
            tried.unread += 1;
            return None;
        };
        let rows: Vec<&[u8]> = unix.split(|byte| *byte == b'\n').collect();
        let Some(at_forged) = rows.iter().position(|row| *row == fake.as_bytes()) else {
            tried.unforged += 1;
            return None;
        };
        let Some(at_squatter) = rows
            .iter()
            .position(|row| *row != fake.as_bytes() && row.ends_with(own.as_bytes()))
        else {
            tried.unsquatted += 1;
            return None;
        };
        if at_forged < at_squatter {
            return Some(forging);
        }
        tried.behind += 1;
        None
    });
    ahead.unwrap_or_else(|| {
        panic!(
            "no forged row came ahead of the squatter's among 65536 names: {} couldn't be \
             bound, the table couldn't be read for {}, {} wrote no row reading as the forged \
             one, {} found no row of the squatter's, and {} wrote theirs behind it",
            tried.unbound, tried.unread, tried.unforged, tried.unsquatted, tried.behind
        )
    })
}

#[test]
fn only_the_process_listening_at_kittys_address_holds_it() {
    // A squatter binds kitty's foretold name first, then a second name
    // whose tail, written byte for byte into /proc/net/unix, forges a row
    // naming kitty's address and a socket kitty does hold, put ahead of
    // the squatter's own row (findings 26, 28 and 31 on #6643). Here the
    // test is the squatter, and a shell holding one end of a socket pair
    // is the kitty.
    use std::os::fd::{AsRawFd, OwnedFd};
    let name = format!("squat-{}", std::process::id());
    let address = format!("unix:@{name}");
    let _squatter = bound(name.as_bytes()).expect("the test binds kitty's address first");
    let (held, kept) = UnixStream::pair().unwrap();
    let socket = std::fs::read_link(format!("/proc/self/fd/{}", held.as_raw_fd())).unwrap();
    let inode = socket
        .to_string_lossy()
        .trim_start_matches("socket:[")
        .trim_end_matches(']')
        .to_owned();
    // The shell reads its end until the test's goes, as the test ends.
    let mut kitty = Command::new("/bin/sh")
        .args(["-c", "read held"])
        .stdin(Stdio::from(OwnedFd::from(held)))
        .spawn()
        .expect("the kitty starts");
    let fake = format!("0: 2 0 10000 1 01 {inode} @{name}");
    let _forging = forged_ahead(&name, &fake);
    let kittys = kitty_holds(kitty.id(), &address);
    let squatters = kitty_holds(std::process::id(), &address);
    drop(kept);
    kitty.wait().expect("the kitty ends with its socket");
    assert!(
        !kittys,
        "a forged row of the socket table was taken for kitty's listener"
    );
    // A kernel before 6.5 names no listener's maker, so the address is
    // held there only by the tests' own build (kitty_holds says why).
    let named = peer_pidfds() || HOLDING_ALONE_WITHOUT_PIDFDS;
    assert_eq!(
        squatters, named,
        "the process listening at the address was judged to hold it {squatters}, \
         where its kernel names a listener's maker {named}"
    );
    assert!(
        !kitty_holds(std::process::id(), &format!("unix:@{name}-free")),
        "an address nothing listens at was taken to be held"
    );
    assert!(
        !kitty_holds(std::process::id(), "unix:/run/user/1000/kitty.sock"),
        "a socket's file was taken to be held"
    );
}

#[test]
fn a_listener_whose_caller_has_ended_holds_no_address() {
    // A squatter can listen at kitty's foretold name from a child that
    // ends while another keeps the socket, and wait for pids to come round
    // until kitty is given the child's: the kernel still names the ended
    // child as the listener (findings 38, 40, 44 and 45 on #6643). Here
    // the test binds the name and keeps it, and a child listens and ends,
    // so the socket still listens, held by the test alone, which never made
    // it listen, as kitty makes its own.
    let name = format!("ended-{}", std::process::id());
    let (at, length) = abstract_address(name.as_bytes()).expect("the name fits an address");
    // SAFETY: socket only makes a descriptor, owned by `kept` below.
    let made = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    assert!(made >= 0, "the test couldn't make a socket");
    // SAFETY: `made` is the socket just made, which nothing else owns.
    let kept = unsafe { OwnedFd::from_raw_fd(made) };
    // SAFETY: bind reads `length` bytes of `at`, all within it.
    let bound = unsafe { libc::bind(kept.as_raw_fd(), (&raw const at).cast(), length) };
    assert_eq!(bound, 0, "the test couldn't bind {name}");
    // SAFETY: the child calls only listen and _exit, which are safe after
    // a fork from a process with other threads.
    let child = unsafe { libc::fork() };
    if child == 0 {
        // SAFETY: as for the fork.
        let listened = unsafe { libc::listen(kept.as_raw_fd(), 1) };
        // SAFETY: as for the fork.
        unsafe { libc::_exit(i32::from(listened != 0)) };
    }
    assert!(child > 0, "the test couldn't fork the child that listens");
    let mut status = 0;
    // SAFETY: waitpid writes only the child's status, into `status`.
    let waited = unsafe { libc::waitpid(child, &raw mut status, 0) };
    assert_eq!(waited, child, "the child that listens wasn't waited for");
    assert!(
        libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
        "the child couldn't listen at {name}"
    );
    let ended = u32::try_from(child).expect("a forked child's pid is positive");
    assert!(
        listening(name.as_bytes()).is_some(),
        "the socket the ended child listened on wasn't found listening at {name}"
    );
    assert!(
        !kitty_holds(ended, &format!("unix:@{name}")),
        "a kitty given an ended listener's pid was taken to hold its address"
    );
    let keepers = kitty_holds(std::process::id(), &format!("unix:@{name}"));
    drop(kept);
    if peer_pidfds() {
        assert!(
            !keepers,
            "a process keeping a socket another made listen was taken to hold its address"
        );
    } else {
        // A kernel before 6.5 can't say who made it listen, so holding
        // it is taken alone there only by the tests' own build.
        let alone = HOLDING_ALONE_WITHOUT_PIDFDS;
        assert_eq!(
            keepers, alone,
            "the process keeping the listening socket was judged to hold it {keepers}, \
             where holding is taken alone {alone}"
        );
    }
}

#[test]
fn a_socket_of_another_type_at_kittys_name_isnt_its_listener() {
    // A socket of another type can be bound at the very name kitty's
    // stream socket listens at, and sock_diag lists it too (findings 3, 18
    // and 22 on #6643's round of 29 Nov). Here the test makes a
    // sequenced-packet socket listen there, and no stream socket, so
    // nothing kitten could reach is listening.
    let name = format!("typed-{}", std::process::id());
    let (at, length) = abstract_address(name.as_bytes()).expect("the name fits an address");
    // SAFETY: socket only makes a descriptor, owned by `kept` below.
    let made = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0) };
    assert!(made >= 0, "the test couldn't make a socket");
    // SAFETY: `made` is the socket just made, which nothing else owns.
    let kept = unsafe { OwnedFd::from_raw_fd(made) };
    // SAFETY: bind reads `length` bytes of `at`, all within it.
    let bound = unsafe { libc::bind(kept.as_raw_fd(), (&raw const at).cast(), length) };
    assert_eq!(bound, 0, "the test couldn't bind {name}");
    // SAFETY: listen acts only on the socket `kept` owns.
    let listened = unsafe { libc::listen(kept.as_raw_fd(), 1) };
    assert_eq!(listened, 0, "the test couldn't listen at {name}");
    assert!(
        listening(name.as_bytes()).is_none(),
        "a sequenced-packet socket was taken for the stream socket listening at {name}"
    );
    drop(kept);
}

#[test]
fn kitty_holds_its_address_only_where_it_made_it_listen() {
    assert!(
        held_by(Maker::Made(9), 9, false, || true),
        "a kitty that made its socket listen and holds it was refused"
    );
    for alone in [false, true] {
        assert!(
            !held_by(Maker::Made(8), 9, alone, || true),
            "a socket another process made listen was taken for kitty's, alone {alone}"
        );
    }
}

#[test]
fn holding_kittys_address_stands_alone_only_where_the_build_lets_it() {
    // A kernel before 6.5 can't name who made the socket listen, so only
    // the tests' own build takes holding it alone (kitty_holds says why).
    assert!(
        held_by(Maker::Unasked, 9, true, || true),
        "the build taking holding alone refused a kitty holding its socket"
    );
    assert!(
        !held_by(Maker::Unasked, 9, false, || true),
        "a machine's build took holding the socket alone, with no maker named"
    );
}

#[test]
fn a_maker_that_cant_be_told_refuses_kitty_in_every_build() {
    for alone in [false, true] {
        assert!(
            !held_by(Maker::Unknown, 9, alone, || true),
            "a socket whose maker can't be told was taken for kitty's, alone {alone}"
        );
    }
}

#[test]
fn a_kitty_that_doesnt_hold_its_socket_is_refused_whoever_made_it() {
    for made in [Maker::Made(9), Maker::Unasked, Maker::Unknown] {
        for alone in [false, true] {
            assert!(
                !held_by(made, 9, alone, || false),
                "a kitty holding no socket at its address was taken to hold it, made by \
                 {made:?}, alone {alone}"
            );
        }
    }
}

#[test]
fn a_refused_maker_never_reads_the_socket_table() {
    // Settling the maker first keeps a refused one from costing a walk of
    // the socket table, which held_by's doc promises.
    for (made, alone) in [
        (Maker::Made(8), true),
        (Maker::Unasked, false),
        (Maker::Unknown, true),
    ] {
        let mut looked = false;
        let held = held_by(made, 9, alone, || {
            looked = true;
            true
        });
        assert!(
            !held,
            "a refused maker was taken for kitty's, made by {made:?}, alone {alone}"
        );
        assert!(
            !looked,
            "a refused maker still read the socket table, made by {made:?}, alone {alone}"
        );
    }
}

/// Whether this kernel names a connection's peer as a pidfd, as 6.5 and
/// later do, which a socket pair's own ends show.
fn peer_pidfds() -> bool {
    let (one, _other) = UnixStream::pair().expect("the test makes a socket pair");
    let mut peer: libc::c_int = -1;
    let mut size = libc::socklen_t::try_from(std::mem::size_of::<libc::c_int>())
        .expect("an int's size fits a socklen_t");
    // SAFETY: getsockopt writes at most `size` bytes into `peer`.
    let asked = unsafe {
        libc::getsockopt(
            one.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERPIDFD,
            (&raw mut peer).cast(),
            &raw mut size,
        )
    };
    if asked == 0 && peer >= 0 {
        // SAFETY: `peer` is the pidfd the kernel just made, closed here.
        drop(unsafe { OwnedFd::from_raw_fd(peer) });
    }
    asked == 0
}

#[test]
fn only_the_focused_windows_foreground_is_read() {
    let listed = json!([
        {"is_focused": false, "tabs": [{"is_focused": true, "windows": [
            {"is_focused": true, "foreground_processes": [{"pid": 1, "cmdline": ["pi"]}]}]}]},
        {"is_focused": true, "tabs": [
            {"is_active": false, "windows": [
                {"is_active": true, "foreground_processes": [{"pid": 2, "cmdline": ["pi"]}]}]},
            {"is_active": true, "windows": [
                {"is_active": false, "foreground_processes": [{"pid": 3, "cmdline": ["pi"]}]},
                {"is_active": true, "foreground_processes": [{"pid": 4, "cmdline": ["-zsh"]}]}]}]}
    ]);
    assert_eq!(
        foreground(&listed.to_string()),
        Some(vec![(Some(4), vec!["-zsh".to_owned()])])
    );
    assert_eq!(foreground("[]"), None);
}

#[test]
fn a_kitty_window_stands_alone_only_in_a_group_of_its_own() {
    let listed = |groups: Value, window: Value| {
        json!([{"is_focused": true, "tabs": [{"is_active": true, "groups": groups,
            "windows": [window]}]}])
        .to_string()
    };
    let focused = json!({"id": 3, "is_active": true});
    assert_eq!(
        kitty_window(&listed(
            json!([{"windows": [1]}, {"windows": [3]}]),
            focused.clone()
        )),
        Some((3, true))
    );
    // An overlay shares its window's group, in front of it or behind.
    assert_eq!(
        kitty_window(&listed(json!([{"windows": [3, 4]}]), focused.clone())),
        Some((3, false))
    );
    assert_eq!(
        kitty_window(&listed(json!([{"windows": [4, 3]}]), focused.clone())),
        Some((3, false))
    );
    // Groups kitty doesn't name can't say it stands alone.
    assert_eq!(
        kitty_window(&listed(json!(null), focused)),
        Some((3, false))
    );
    assert_eq!(
        kitty_window(&listed(
            json!([{"windows": [3]}]),
            json!({"is_active": true})
        )),
        None
    );
}

#[test]
fn a_session_is_pi_or_mycelium_by_name_or_by_any_word() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    assert!(a_sessions("pi", &[]), "a process named pi wasn't a session");
    assert!(
        a_sessions("", &words("/nix/store/x-mycelium/bin/mycelium attach 1")),
        "mycelium as its command's first word wasn't a session"
    );
    assert!(
        a_sessions("ssh", &words("ssh -t far-machine mycelium attach 1")),
        "mycelium as a later word of ssh's command wasn't a session"
    );
    assert!(
        !a_sessions("zsh", &words("-zsh")),
        "a login zsh was taken for a session"
    );
    assert!(
        !a_sessions("nvim", &words("nvim pipeline.md")),
        "nvim on a file was taken for a session"
    );
}

#[test]
fn an_agents_process_is_known_by_its_name_its_runtime_or_its_slice() {
    let user = "0::/user.slice/user-1000.slice/user@1000.service";
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let hosted = format!("{user}/agents.slice/pi-conversation-work-background@01a1.service");
    let command = format!("{user}/jobs.slice/jobs-work.slice/pi-spawner-3820109-dc5d.scope");
    let kittys = format!("{user}/agents.slice/kitty-1-1.scope");
    let app = format!("{user}/app.slice/app-gio-google-chrome-2349662.scope");
    assert!(
        agents("node", &words("/nix/store/x-nodejs/bin/node"), &hosted),
        "a hosted session's node in the agents' slice wasn't an agent"
    );
    assert!(
        agents(
            "node",
            &words("/nix/store/x-pi-host-runtime-1.5.0/libexec/pi-host/node"),
            ""
        ),
        "the hosted runtime, out of its slice, wasn't an agent"
    );
    assert!(
        agents("chromium", &words("chromium --headless"), &hosted),
        "a browser a hosted session opened wasn't an agent's"
    );
    assert!(
        agents("pi-spawner", &[], &app),
        "pi-spawner wasn't an agent by its name"
    );
    assert!(
        agents("bash", &words("bash -c make"), &command),
        "a command in the jobs' slice wasn't an agent's"
    );
    assert!(
        agents("zsh", &words("-zsh"), &kittys),
        "a shell in a scope named as kitty's window, in the agents' slice, wasn't an agent's"
    );
    assert!(
        !agents("chrome", &words("/nix/store/x-google-chrome/chrome"), &app),
        "Joel's own Chrome was taken for an agent"
    );
    assert!(
        agents_group(&format!("{user}/agents.slice/sessions-kitty.service")),
        "the sessions' kitty's own unit in the agents' slice wasn't an agent's"
    );
}

#[test]
fn a_kitty_from_kittens_own_package_in_the_agents_slice_is_an_agents() {
    // An agent can run kitty's own program from its package, or start it
    // in the agents' slice, so a kitty there is an agent's like anything
    // else, and nothing is typed into its windows.
    let user = "0::/user.slice/user-1000.slice/user@1000.service";
    let sessions_kitty = format!("{user}/agents.slice/sessions-kitty.service");
    let hosted = format!("{user}/agents.slice/pi-conversation-work-background@01a1.service");
    let package = Path::new("/nix/store/k-kitty-0.50.0");
    let kitty = "/nix/store/k-kitty-0.50.0/bin/.kitty-wrapped";
    let node = "/nix/store/x-nodejs/bin/node";
    let words = |exe: &str| vec![exe.to_owned()];
    for group in [&sessions_kitty, &hosted] {
        assert!(
            kitty_believed(".kitty-wrapped", kitty, group, Some(package)),
            "a kitty from kitten's package in {group} wasn't the one kitten would ask"
        );
        assert!(
            agents(".kitty-wrapped", &words(kitty), group),
            "a kitty from kitten's package in {group} wasn't an agent's"
        );
    }
    assert!(
        agents("kitty", &words(node), &hosted),
        "an agent renamed kitty in the agents' slice was let through"
    );
}

#[test]
fn a_multiplexer_is_known_by_its_name_or_its_first_word() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    assert!(
        multiplexes("tmux: client", &[]),
        "tmux's client wasn't a multiplexer"
    );
    assert!(
        multiplexes("", &words("/nix/store/x-zellij/bin/zellij attach")),
        "zellij by its path wasn't a multiplexer"
    );
    assert!(
        multiplexes("screen", &words("screen -r")),
        "screen wasn't a multiplexer"
    );
    assert!(
        !multiplexes("nvim", &words("nvim tmux.conf")),
        "nvim editing tmux's config was taken for a multiplexer"
    );
}

#[test]
fn a_journal_line_names_the_entry_and_window_on_one_line_each() {
    let line = journal_line("Git\nHub", "fire\nfox", "didn't type", "no\nwhy");
    assert_eq!(
        line.lines().count(),
        6,
        "a newline in a value started a field: {line}"
    );
    assert!(line.contains("PASSWORDS_TYPED_TITLE=Git Hub\n"), "{line}");
    assert!(line.contains("PASSWORDS_TYPED_APP_ID=fire fox\n"), "{line}");
    assert!(
        line.contains("MESSAGE=didn't type \"Git Hub\" into fire fox: no why\n"),
        "{line}"
    );
}

#[test]
fn a_type_refused_before_a_window_was_read_names_none() {
    let line = journal_line("GitHub", "", "didn't type", "a type is already under way");
    assert!(
        line.contains("MESSAGE=didn't type \"GitHub\": a type is already under way\n"),
        "{line}"
    );
}

#[test]
fn an_x11_window_is_known_by_what_speaks_for_every_x_program() {
    for name in ["xwayland-satell", "xwayland-satellite", "Xwayland"] {
        assert!(x11s(name), "{name} wasn't taken for X11's");
    }
    for name in ["foot", "kitty", "xwayland"] {
        assert!(!x11s(name), "{name} was taken for X11's");
    }
}

#[test]
fn a_kitty_is_believed_only_from_kittens_package_and_outside_the_jobs_slice() {
    let kitten = "/nix/store/abc-kitty-0.50.0/bin/kitten";
    let from = kittys_package(kitten);
    assert_eq!(from, Some(Path::new("/nix/store/abc-kitty-0.50.0")));
    let exe = "/nix/store/abc-kitty-0.50.0/bin/.kitty-wrapped";
    let joels = "0::/agents.slice/sessions-kitty.service";
    assert!(
        kitty_believed(".kitty-wrapped", exe, joels, from),
        "Joel's kitty"
    );
    assert!(
        kitty_believed("kitty", exe, joels, from),
        "kitty by its own name"
    );
    let renamed = [
        (
            ".kitty-wrapped",
            exe,
            "0::/jobs.slice/jobs-work.slice/work-1.scope",
            "in jobs",
        ),
        ("kitty", "/tmp/kitty", joels, "from elsewhere"),
        (
            "kitty",
            "/nix/store/abc-kitty-0.50.0-evil/bin/kitty",
            joels,
            "a lookalike",
        ),
        ("foot", exe, joels, "another name"),
    ];
    for (name, exe, group, which) in renamed {
        assert!(
            !kitty_believed(name, exe, group, from),
            "{which} was believed"
        );
    }
    assert!(
        !kitty_believed("kitty", exe, joels, None),
        "a kitty was believed with no kitten named"
    );
    assert_eq!(kittys_package("kitten"), None, "a bare name has no package");
}
