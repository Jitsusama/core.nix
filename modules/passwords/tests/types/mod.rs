//! What the daemon types, as the shell asks for it: nothing while no
//! typist is named; the password into the window the launcher opened
//! over, on the typist's standard input alone, once the launcher has let
//! go of the keys; nothing, and no secret read, where another window has
//! them, where an agent is behind the window, among its forebears or
//! below it, a session reached by ssh or a multiplexer below it, where
//! it's X11's, where it's kitty and kitty says an agent or a multiplexer
//! runs in it, names what isn't its own or can't say what does, where
//! something named kitty isn't the kitty kitten asks, where kitty's
//! address is held by another program or by nothing, where another
//! window may lie over kitty's, where the keys move once the secret is
//! read, to another window or another of kitty's, and where the secret
//! comes more than 5 s after its ask;
//! and a journal line for each, naming the entry and the window's app id,
//! never the secret (ISXEG8's terms for R-type-password, 2026-11-24, and
//! its must-closes before the place turns on, 2026-11-25).
//! niri, the typist and kitty are stand-ins, and each window's process is
//! one of the test's own, its forebears made as each case needs. They run
//! in the build's sandbox: run beneath an agent, every window is refused.
//! Long because each of ISXEG8's refusals, and each its reviews found
//! missing, is a case here beside the stand-ins it arranges, and they
//! change together as its terms do: a split would put every case's desk
//! in one file and its proof in another.

use std::io::{BufRead, BufReader, Write};
use std::os::fd::IntoRawFd;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram, UnixListener};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::common::{KEEPING, Running, program, program_copied, until};
use crate::holds_no_secret;
use serde_json::{Value, json};

#[path = "../../../secret-asks/tests/pipes/mod.rs"]
mod pipes;

/// The window the stand-in niri says has the keys, by its id.
const WINDOW: u64 = 7;

/// A stand-in typist: what it's given goes to its file, then its
/// arguments, as wtype reads `-` from its standard input.
const TYPIST: &str = r#"#!/bin/sh
cat > "$TYPED"
printf '%s\n' "$*" > "$TYPED.args"
"#;

/// A stand-in typist that says it's begun, then waits to be let go, or
/// two seconds, before it types what it's given after anything typed
/// before, as a type held up while a second is asked. It goes on alone
/// after that, so a second type queued behind it ends rather than hangs.
const SLOW_TYPIST: &str = r#"#!/bin/sh
: > "$TYPED.begun"
i=0
while [ ! -e "$TYPED.go" ] && [ $i -lt 40 ]; do sleep 0.05; i=$((i + 1)); done
cat >> "$TYPED"
"#;

/// A stand-in kitty's remote control: what it was asked goes to its file,
/// and it says what its `ls` file holds, failing where there's none, as
/// kitty does when it can't be reached. Its nth ask is answered from the
/// file's nth copy where there's one, as when kitty's windows change
/// between the daemon's two looks.
const KITTEN: &str = r#"#!/bin/sh
printf '%s\n' "$*" > "$KITTY_ASKED"
n=$(($(cat "$KITTY_SAYS.asked" 2>/dev/null || echo 0) + 1))
echo "$n" > "$KITTY_SAYS.asked"
if [ -e "$KITTY_SAYS.$n" ]; then cat "$KITTY_SAYS.$n"; else cat "$KITTY_SAYS"; fi
"#;

/// A stand-in pi, which starts one process beneath it and says its id,
/// as a fenced agent's command is a Wayland client beneath pi.
const PI: &str = r#"#!/bin/sh
sleep 1000 &
echo $! > "$1"
wait
"#;

/// Where the stand-in kitten is, in a package's bin as Nix's is, and the
/// package, where only the stand-in kitty is believed.
const KITTEN_AT: &str = "kitty-package/bin/kitten";
const KITTY_PACKAGE: &str = "kitty-package/bin";

/// What a program the desk names after another runs: it says its own id,
/// then holds on, so Linux names it as the program it stands in for.
const HOLDS: &str = "echo $$ > \"$0\"; while :; do sleep 1; done";

/// Where what's started as a window's says on its standard error, kept so
/// a stand-in that never says its id is failed with why.
const STARTED_SAID: &str = "started-said";

/// The stand-ins for one test: niri, answering from what the test sets,
/// the typist and kitty, and each process started as a window's, ended
/// as the test ends.
struct Desk {
    folder: PathBuf,
    focused: Arc<Mutex<Value>>,
    holding: Arc<Mutex<bool>>,
    // Once niri has said which window has the keys this many times, it
    // says another has, as when the keys move while the secret is read.
    moves_after: Arc<Mutex<Option<usize>>>,
    started: Vec<u32>,
    // The stand-in kitties, the test's own children, so the socket each
    // listens on is bound in the kitty itself.
    kitties: Vec<Child>,
}

impl Desk {
    fn new(test: &str) -> Desk {
        let folder = std::env::temp_dir().join(format!("typing-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join(KITTY_PACKAGE)).unwrap();
        for (name, script) in [
            ("typist", TYPIST),
            (KITTEN_AT, KITTEN),
            ("pi", PI),
            ("pi-spawner", PI),
        ] {
            program(&folder.join(name), script);
        }
        let focused = Arc::new(Mutex::new(Value::Null));
        let holding = Arc::new(Mutex::new(false));
        let moves_after = Arc::new(Mutex::new(None));
        let listener = UnixListener::bind(folder.join("niri.sock")).expect("niri's stand-in binds");
        let (window, held, moves) = (
            Arc::clone(&focused),
            Arc::clone(&holding),
            Arc::clone(&moves_after),
        );
        std::thread::spawn(move || {
            let mut said = 0;
            for stream in listener.incoming().flatten() {
                let mut asked = String::new();
                if BufReader::new(&stream).read_line(&mut asked).is_err() {
                    continue;
                }
                let layers = if *held.lock().unwrap() {
                    json!([{"namespace": "launcher", "keyboard_interactivity": "Exclusive"}])
                } else {
                    json!([])
                };
                let answer = match asked.trim() {
                    "\"Layers\"" => json!({"Ok": {"Layers": layers}}),
                    "\"FocusedWindow\"" => {
                        said += 1;
                        let mut now = window.lock().unwrap().clone();
                        if moves.lock().unwrap().is_some_and(|after| said > after) {
                            now["id"] = json!(WINDOW + 1);
                        }
                        json!({"Ok": {"FocusedWindow": now}})
                    }
                    _ => json!({"Err": "unknown"}),
                };
                let _ = (&stream).write_all(format!("{answer}\n").as_bytes());
            }
        });
        Desk {
            folder,
            focused,
            holding,
            moves_after,
            started: Vec::new(),
            kitties: Vec::new(),
        }
    }

    /// What the daemon's environment names: niri, the typist and kitty,
    /// and where the stand-ins write.
    fn env(&self) -> Vec<(String, String)> {
        let at = |name: &str| self.folder.join(name).to_string_lossy().into_owned();
        vec![
            ("NIRI_SOCKET".to_owned(), at("niri.sock")),
            ("PASSWORDS_TYPIST".to_owned(), at("typist")),
            ("PASSWORDS_KITTY".to_owned(), at(KITTEN_AT)),
            ("TYPED".to_owned(), at("typed")),
            ("KITTY_ASKED".to_owned(), at("kitty-asked")),
            ("KITTY_SAYS".to_owned(), at("kitty-says")),
        ]
    }

    /// Starts `program` with `args` away from the test, its parent gone
    /// so it's taken in above, as a window's program is, and answers its
    /// id.
    fn start(&mut self, program: &str, args: &str) -> u32 {
        let said = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!(
                "{program} {args} >/dev/null 2>>\"{}\" & echo $!",
                self.folder.join(STARTED_SAID).display()
            ))
            .output()
            .unwrap();
        let pid: u32 = String::from_utf8_lossy(&said.stdout)
            .trim()
            .parse()
            .unwrap();
        self.started.push(pid);
        pid
    }

    /// A plain window's process, with nothing of pi above it.
    fn plain(&mut self) -> u32 {
        self.start("sleep", "1000")
    }

    /// A process beneath a stand-in pi, answering its id once it's said.
    fn beneath_pi(&mut self) -> u32 {
        self.beneath("pi")
    }

    /// A process beneath a stand-in agent's program, `agent`, answering
    /// its id once it's said.
    fn beneath(&mut self, agent: &str) -> u32 {
        let said = self.folder.join("beneath");
        let pi = self.folder.join(agent).to_string_lossy().into_owned();
        self.start(&pi, &said.to_string_lossy());
        until("pi starts its child", || {
            std::fs::read_to_string(&said).is_ok_and(|id| id.ends_with('\n'))
        });
        let pid = std::fs::read_to_string(&said)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        self.started.push(pid);
        pid
    }

    /// A window's process with a stand-in pi below it, as a terminal
    /// other than kitty running a session has, answering the window's id.
    fn above_pi(&mut self) -> u32 {
        let said = self.folder.join("beneath");
        let pi = self.folder.join("pi");
        // The `:` keeps the shell from becoming pi, so pi stays below it.
        let window = self.start(
            "/bin/sh",
            &format!("-c '\"{}\" \"{}\"; :'", pi.display(), said.display()),
        );
        until("pi starts below the window", || {
            std::fs::read_to_string(&said).is_ok_and(|id| id.ends_with('\n'))
        });
        window
    }

    /// A program named `name` with `args` after its own, a copy of the
    /// shell so Linux names it so, holding on; answers its id once it's
    /// said.
    fn named(&mut self, name: &str, args: &str) -> u32 {
        let program = self.copied(name);
        let said = self.folder.join(format!("{name}.pid"));
        self.start(
            &program,
            &format!("-c '{HOLDS}' \"{}\" {args}", said.display()),
        );
        self.said(&said, name)
    }

    /// bash, copied into the desk's folder as `name`, answering its path.
    /// bash rather than /bin/sh, which in Nix's build sandbox is busybox,
    /// which takes the name it's run by for the program to be.
    fn copied(&self, name: &str) -> String {
        let program = self.folder.join(name);
        if !program.exists() {
            let bash = std::env::var_os("PATH")
                .iter()
                .flat_map(std::env::split_paths)
                .map(|folder| folder.join("bash"))
                .find(|bash| bash.is_file())
                .expect("bash is on the path");
            program_copied(&bash, &program);
        }
        program.to_string_lossy().into_owned()
    }

    /// The id a stand-in wrote to `said`, once it has, kept to end.
    fn said(&mut self, said: &std::path::Path, name: &str) -> u32 {
        let started = std::time::Instant::now();
        while !std::fs::read_to_string(said).is_ok_and(|id| id.ends_with('\n')) {
            assert!(
                started.elapsed() < std::time::Duration::from_secs(20),
                "{name} never said its id; what was started said: {:?}",
                std::fs::read_to_string(self.folder.join(STARTED_SAID)).unwrap_or_default()
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let pid = std::fs::read_to_string(said)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        self.started.push(pid);
        pid
    }

    /// A window's process with a program named `name` below it, given
    /// `args`, as a terminal other than kitty running it has, answering the
    /// window's id.
    fn above(&mut self, name: &str, args: &str) -> u32 {
        let program = self.copied(name);
        let said = self.folder.join(format!("{name}.pid"));
        // The `:` keeps the shell from becoming the program, so it stays
        // below it.
        let window = self.start(
            "/bin/sh",
            &format!(
                "-c '\"{program}\" -c \"{}\" \"{}\" {args}; :'",
                HOLDS.replace('"', "\\\"").replace('$', "\\$"),
                said.display()
            ),
        );
        self.said(&said, name);
        window
    }

    /// A stand-in kitty, a copy of the shell in the folder kitten is in,
    /// named as Linux names kitty, listening at the address kitty.conf
    /// names by its pid, running `child` as its window's process; answers
    /// kitty's id and the child's.
    fn kitty(&mut self, child: &str) -> (u32, u32) {
        self.kitty_with(child, "")
    }

    /// A stand-in kitty, as `kitty` starts one, started with `words` too,
    /// as kitty is told where to listen.
    fn kitty_with(&mut self, child: &str, words: &str) -> (u32, u32) {
        self.kitty_started(child, words, true)
    }

    /// A stand-in kitty, as `kitty` starts one, listening nowhere, so
    /// nothing of its own answers at its address.
    fn kitty_unheard(&mut self, child: &str) -> (u32, u32) {
        self.kitty_started(child, "", false)
    }

    /// A stand-in kitty, listening at `@kitty-<pid>` where `listens`, its
    /// own socket bound in it before it runs, as kitty binds its own.
    fn kitty_started(&mut self, child: &str, words: &str, listens: bool) -> (u32, u32) {
        let kitty = self.copied(&format!("{KITTY_PACKAGE}/kitty"));
        let said = self.folder.join("kitty-child");
        let mut command = Command::new(&kitty);
        command
            .arg("-c")
            .arg(format!("{child} & echo $! > \"{}\"; wait", said.display()))
            .args(words.split_whitespace())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.folder.join(STARTED_SAID))
                    .unwrap(),
            );
        if listens {
            // SAFETY: listening_as_kitty makes only system calls, and
            // allocates nothing, between the fork and the exec.
            unsafe { command.pre_exec(listening_as_kitty) };
        }
        let started = command.spawn().expect("the stand-in kitty starts");
        let pid = started.id();
        self.kitties.push(started);
        until("kitty is named kitty", || {
            std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|comm| comm == "kitty\n")
        });
        (pid, self.said(&said, "kitty's child"))
    }

    /// niri saying window `id`, of `pid` and `app`, has the keys.
    fn focus(&self, id: u64, pid: u32, app: &str) {
        *self.focused.lock().unwrap() = json!({"id": id, "pid": pid, "app_id": app});
    }

    /// kitty's `ls`, its focused window, its first, running these
    /// processes alone in its group.
    fn kitty_runs(&self, processes: &Value) {
        self.kitty_lists(None, 1, &json!([1]), processes);
    }

    /// kitty's `ls`, its focused window `window`, in a group of the tab's
    /// holding `group`, running these processes: said to every ask, or
    /// to its `nth` alone.
    fn kitty_lists(&self, nth: Option<usize>, window: u64, group: &Value, processes: &Value) {
        let listed = json!([{"is_focused": true, "tabs": [{"is_focused": true,
            "groups": [{"id": 1, "windows": group}],
            "windows": [{"id": window, "is_focused": true,
                "foreground_processes": processes}]}]}]);
        let file = nth.map_or_else(
            || "kitty-says".to_owned(),
            |nth| format!("kitty-says.{nth}"),
        );
        std::fs::write(self.folder.join(file), listed.to_string()).unwrap();
    }

    fn typed(&self) -> Option<String> {
        std::fs::read_to_string(self.folder.join("typed")).ok()
    }

    fn typed_args(&self) -> String {
        std::fs::read_to_string(self.folder.join("typed.args")).unwrap_or_default()
    }

    fn kitty_asked(&self) -> String {
        std::fs::read_to_string(self.folder.join("kitty-asked")).unwrap_or_default()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        for kitty in &mut self.kitties {
            let _ = kitty.kill();
            let _ = kitty.wait();
        }
        for pid in &self.started {
            let _ = Command::new("/bin/sh")
                .arg("-c")
                .arg(format!("kill {pid}"))
                .status();
        }
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Binds a socket listening at `@kitty-<pid>`, its own pid, in the child
/// about to become a stand-in kitty, kept open through the exec, as
/// kitty.conf's `listen_on unix:@kitty-{kitty_pid}` has kitty bind one.
/// It runs between the fork and the exec, so its name is written on the
/// stack rather than allocated.
fn listening_as_kitty() -> std::io::Result<()> {
    let mut name = *b"kitty-0000000000";
    let mut pid = std::process::id();
    let mut digits = 0;
    let mut left = pid;
    while left > 0 || digits == 0 {
        digits += 1;
        left /= 10;
    }
    for at in (6..6 + digits).rev() {
        name[at] = b'0' + u8::try_from(pid % 10).unwrap_or(0);
        pid /= 10;
    }
    let listener = UnixListener::bind_addr(&SocketAddr::from_abstract_name(&name[..6 + digits])?)?;
    let socket = listener.into_raw_fd();
    // SAFETY: `socket` is the listener's own, given up above, and F_SETFD
    // only clears its close-on-exec flag, so kitty's program holds it.
    if unsafe { libc::fcntl(socket, libc::F_SETFD, 0) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// The daemon with the keeping manager and the desk's stand-ins, and
/// no stand-in for its journal bound.
fn started(test: &str, desk: &Desk, also: &[(&str, &str)]) -> Running {
    let env = desk.env();
    let mut set: Vec<(&str, &str)> = env.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
    set.extend_from_slice(also);
    Running::with_env(test, &[("keeping", KEEPING)], &set)
}

/// That daemon with GitHub listed, and its journal's stand-in bound.
fn running(test: &str, desk: &Desk, also: &[(&str, &str)]) -> (Running, UnixDatagram) {
    let running = started(test, desk, also);
    let journal = running.journal();
    running
        .client()
        .ask(&json!({"id": 1, "ask": "list", "asked": true}));
    (running, journal)
}

fn type_github(running: &Running) -> Value {
    running
        .client()
        .ask(&json!({"id": 2, "ask": "type", "key": "entry:keeping:gh",
        "window": WINDOW}))
}

/// The journal's one line for the type, as its fields.
fn told(journal: &UnixDatagram) -> String {
    let mut line = vec![0; 4096];
    let length = journal
        .recv(&mut line)
        .expect("the type reached the journal");
    String::from_utf8_lossy(&line[..length]).into_owned()
}

fn refused_reading_nothing(running: &Running, refused: &Value, why: &str) {
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .is_some_and(|said| said.contains(why)),
        "a refused type didn't say {why:?}: {refused}"
    );
    holds_no_secret(refused);
    let asked = running.asked_of("keeping");
    assert!(
        !asked.contains("reveal"),
        "a secret was read to type: {asked}"
    );
}

#[test]
fn nothing_is_typed_while_no_typist_is_named() {
    let mut desk = Desk::new("untyped");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let (running, journal) = running("untyped", &desk, &[("PASSWORDS_TYPIST", "")]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "typing is off");
    assert!(desk.typed().is_none(), "something was typed");
    let line = told(&journal);
    assert!(line.contains("PASSWORDS_TYPED=didn't type"), "{line}");
}

#[test]
fn the_password_is_typed_into_the_window_on_the_typists_input_alone() {
    let mut desk = Desk::new("typed");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let (running, journal) = running("typed", &desk, &[]);
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    holds_no_secret(&typed);
    assert_eq!(desk.typed().as_deref(), Some("hunter2"));
    assert_eq!(
        desk.typed_args(),
        "-\n",
        "the secret went somewhere but stdin"
    );
    let line = told(&journal);
    for field in [
        "PASSWORDS_TYPED=typed",
        "PASSWORDS_TYPED_TITLE=GitHub",
        "PASSWORDS_TYPED_APP_ID=firefox",
    ] {
        assert!(
            line.contains(field),
            "the journal's line lacks {field}: {line}"
        );
    }
    assert!(
        !line.contains("hunter2"),
        "the journal was told the secret: {line}"
    );
    assert!(
        !running.logged().contains("hunter2"),
        "the secret was logged"
    );
}

#[test]
fn a_type_the_journal_didnt_take_is_said_aside_with_its_title_by_its_length_alone() {
    // No stand-in for the journal is bound, so the type's line is
    // refused and said on the daemon's standard error: in this
    // daemon's name, the journal's reason first and the line's own
    // words after it in quotes, with the entry's title by its length
    // alone. The shell reads that pipe and says each line again as a
    // warning of its own, where a title had no place; and said in
    // the engine's name with the two reasons run together it read as
    // another program's line (a council, 2026-12-13).
    let mut desk = Desk::new("typed-unheard");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let running = started("typed-unheard", &desk, &[]);
    running
        .client()
        .ask(&json!({"id": 1, "ask": "list", "asked": true}));
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    let logged = running.logged();
    let lost: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("the journal didn't take"))
        .collect();
    assert!(
        lost.len() == 1
            && lost[0].starts_with("<4>passwords: the journal didn't take a line: ")
            && lost[0].ends_with(
                "; the line said \"typed an entry with a title of 6 bytes into firefox\""
            ),
        "what is said of the one type the journal didn't take: {lost:?}"
    );
    assert!(
        !logged.contains("hunter2"),
        "the secret was logged: {logged}"
    );
}

/// That daemon with GitHub listed, both of its doors shut: a pipe
/// for its standard error, filled until it takes no more, and no
/// stand-in for its journal bound. Answers the pipe's reading end
/// and how many bytes filled it.
fn stuffed(test: &str, desk: &Desk) -> (Running, std::io::PipeReader, usize) {
    let (reads, writes) = std::io::pipe().expect("a pipe is made");
    let spare = writes.try_clone().expect("a pipe's end is held twice");
    Running::logs_to(Stdio::from(writes));
    let running = started(test, desk, &[]);
    running
        .client()
        .ask(&json!({"id": 1, "ask": "list", "asked": true}));
    let filled = pipes::fill(&spare);
    (running, reads, filled)
}

/// What is said of `lines` that went unsaid, in this daemon's name.
fn unsaid(lines: usize) -> String {
    format!("passwords: {lines} lines the journal didn't take went unsaid on standard error")
}

#[test]
fn a_type_with_both_of_the_daemons_doors_shut_is_typed_and_counted_in_the_daemons_name() {
    // That a line aside waits on nothing was shown of the engine's
    // door alone. This daemon's own standard error is the shell's
    // pipe, and a type's line said there with the pipe full held
    // the type, and every one after it, until the shell read. The
    // count of what went unsaid was said in the engine's name,
    // which this daemon's lines aren't (a council, 2026-12-13).
    let mut desk = Desk::new("typed-doors-shut");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let (running, reads, filled) = stuffed("typed-doors-shut", &desk);
    for _ in 0..2 {
        let typed = type_github(&running);
        assert_eq!(typed["typed"], true, "{typed}");
    }
    assert_eq!(
        pipes::drained(&reads),
        ".".repeat(filled),
        "what the daemon's full standard error holds after two types the journal didn't take"
    );
    // The pipe takes again, and the next line said there brings
    // the count before it: a type tells its line before it answers.
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    let heard = pipes::drained(&reads);
    let said: Vec<&str> = heard.lines().collect();
    assert!(
        said.len() == 2
            && said[0] == format!("<4>{}", unsaid(2))
            && said[1].starts_with("<4>passwords: the journal didn't take a line: ")
            && said[1].ends_with(
                "; the line said \"typed an entry with a title of 6 bytes into firefox\""
            ),
        "what a daemon says on a pipe that takes again, two types' lines gone unsaid: {said:?}"
    );
}

#[test]
fn a_daemon_that_ends_tells_the_journal_how_many_lines_went_unsaid() {
    // Said only before a later line, the count was never said by a
    // daemon that had no later line: one the shell ended (a
    // council, 2026-12-13). Told on its way out, where the journal
    // takes it by then.
    let mut desk = Desk::new("typed-way-out");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let (running, reads, filled) = stuffed("typed-way-out", &desk);
    for _ in 0..2 {
        let typed = type_github(&running);
        assert_eq!(typed["typed"], true, "{typed}");
    }
    let journal = running.journal();
    running.close();
    assert_eq!(
        told(&journal),
        format!(
            "PRIORITY=4\nSYSLOG_IDENTIFIER=passwords\nMESSAGE={}\n",
            unsaid(2).trim_start_matches("passwords: ")
        ),
        "what the journal is told as a daemon ends with two lines gone unsaid"
    );
    assert_eq!(
        pipes::drained(&reads),
        ".".repeat(filled),
        "what the daemon's full standard error holds once the journal was told the count"
    );
}

#[test]
fn a_type_the_journal_takes_again_brings_it_the_count_of_lines_unsaid() {
    // Told only as a daemon ends, the count waited on that end,
    // and a daemon whose journal came back may run for days more.
    // A type the journal takes is the moment it takes a line again.
    let mut desk = Desk::new("typed-journal-back");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let (running, reads, filled) = stuffed("typed-journal-back", &desk);
    for _ in 0..2 {
        let typed = type_github(&running);
        assert_eq!(typed["typed"], true, "{typed}");
    }
    let journal = running.journal();
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    let line = told(&journal);
    assert!(
        line.contains("PASSWORDS_TYPED=typed"),
        "the journal's first line once it took one again isn't the type's: {line}"
    );
    assert_eq!(
        told(&journal),
        format!(
            "PRIORITY=4\nSYSLOG_IDENTIFIER=passwords\nMESSAGE={}\n",
            unsaid(2).trim_start_matches("passwords: ")
        ),
        "what the journal is told after the first type it takes, two lines gone unsaid before"
    );
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    let line = told(&journal);
    assert!(
        line.contains("PASSWORDS_TYPED=typed"),
        "the count was told the journal again, where the next type's line would be: {line}"
    );
    assert_eq!(
        pipes::drained(&reads),
        ".".repeat(filled),
        "what the daemon's full standard error holds once the journal was told the count"
    );
}

#[test]
fn nothing_is_typed_while_the_launcher_keeps_the_keys() {
    let mut desk = Desk::new("launcher-kept");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    *desk.holding.lock().unwrap() = true;
    let (running, _journal) = running("launcher-kept", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "the launcher kept the keys");
    assert!(desk.typed().is_none(), "it was typed into the launcher");
}

#[test]
fn nothing_is_typed_where_another_window_has_the_keys() {
    let mut desk = Desk::new("moved");
    let window = desk.plain();
    desk.focus(WINDOW + 1, window, "firefox");
    let (running, journal) = running("moved", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "another window");
    assert!(desk.typed().is_none(), "it was typed into another window");
    let line = told(&journal);
    assert!(line.contains("PASSWORDS_TYPED_APP_ID=firefox"), "{line}");
}

#[test]
fn nothing_is_typed_into_a_window_beneath_pi() {
    let mut desk = Desk::new("beneath-pi");
    let window = desk.beneath_pi();
    desk.focus(WINDOW, window, "chromium");
    let (running, journal) = running("beneath-pi", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "an agent reads that window");
    assert!(desk.typed().is_none(), "it was typed into pi's window");
    let line = told(&journal);
    assert!(line.contains("PASSWORDS_TYPED=didn't type"), "{line}");
    assert!(line.contains("PASSWORDS_TYPED_APP_ID=chromium"), "{line}");
}

#[test]
fn nothing_is_typed_into_a_window_beneath_an_agents_command() {
    // pi-spawner runs a session's commands, so a window one of them opens
    // has it above, and no pi.
    let mut desk = Desk::new("beneath-spawner");
    let window = desk.beneath("pi-spawner");
    desk.focus(WINDOW, window, "foot");
    let (running, _journal) = running("beneath-spawner", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "an agent reads that window");
    assert!(
        desk.typed().is_none(),
        "it was typed into a window an agent's command opened"
    );
}

#[test]
fn nothing_is_typed_into_a_window_whose_program_is_gone() {
    // niri names the process that opened a window's connection, which
    // may hand it to a child and end, leaving nothing in /proc to read.
    let desk = Desk::new("gone");
    let mut ended = Command::new("/bin/sh").arg("-c").arg(":").spawn().unwrap();
    ended.wait().unwrap();
    desk.focus(WINDOW, ended.id(), "foot");
    let (running, _journal) = running("gone", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "is gone");
    assert!(
        desk.typed().is_none(),
        "it was typed into a window nothing in /proc stands behind"
    );
}

#[test]
fn nothing_is_typed_into_a_kitty_listening_where_another_could_answer() {
    // A socket's file can be removed and bound again by any program of
    // Joel's, which then answers kitten's ls for kitty.
    let mut desk = Desk::new("kitty-listens-openly");
    let (kitty, shell) =
        desk.kitty_with("sleep 1000", "--listen-on unix:/run/user/1000/kitty.sock");
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_runs(&json!([{"pid": shell, "cmdline": ["-zsh"]}]));
    let (running, _journal) = running("kitty-listens-openly", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "could answer for it");
    assert!(
        desk.kitty_asked().is_empty(),
        "kitty was asked at an address another could answer: {}",
        desk.kitty_asked()
    );
    assert!(desk.typed().is_none(), "it was typed past an open address");
}

#[test]
fn nothing_is_typed_into_a_kitty_whose_address_another_holds() {
    // kitty's abstract address is named by its pid, which another program
    // of Joel's can foretell and bind first, then answer kitten's ls.
    let mut desk = Desk::new("kitty-address-taken");
    let (kitty, shell) = desk.kitty_unheard("sleep 1000");
    let name = format!("kitty-{kitty}");
    let _taken = UnixListener::bind_addr(&SocketAddr::from_abstract_name(&name).unwrap())
        .expect("the test binds kitty's address first");
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_runs(&json!([{"pid": shell, "cmdline": ["-zsh"]}]));
    let (running, _journal) = running("kitty-address-taken", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(
        &running,
        &refused,
        "that kitty's address isn't held by kitty",
    );
    assert!(
        desk.kitty_asked().is_empty(),
        "kitty was asked at an address another program holds: {}",
        desk.kitty_asked()
    );
    assert!(
        desk.typed().is_none(),
        "it was typed where another program answered for kitty"
    );
}

#[test]
fn nothing_is_typed_into_a_kitty_nothing_listens_for() {
    // A kitty listening nowhere leaves its address free for whoever binds
    // it while the daemon asks.
    let mut desk = Desk::new("kitty-unheard");
    let (kitty, shell) = desk.kitty_unheard("sleep 1000");
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_runs(&json!([{"pid": shell, "cmdline": ["-zsh"]}]));
    let (running, _journal) = running("kitty-unheard", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(
        &running,
        &refused,
        "that kitty's address isn't held by kitty",
    );
    assert!(
        desk.kitty_asked().is_empty(),
        "kitty was asked at an address nothing of its listens on: {}",
        desk.kitty_asked()
    );
    assert!(
        desk.typed().is_none(),
        "it was typed into a kitty that listens nowhere"
    );
}

#[test]
fn nothing_is_typed_into_a_window_with_a_session_below_it() {
    // A terminal other than kitty can't be asked what it runs, so what
    // runs below its process is read instead.
    let mut desk = Desk::new("above-pi");
    let window = desk.above_pi();
    desk.focus(WINDOW, window, "foot");
    let (running, _journal) = running("above-pi", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "an agent runs in that window");
    assert!(
        desk.typed().is_none(),
        "it was typed into a terminal running pi"
    );
}

#[test]
fn a_terminal_running_a_shell_is_typed_into_once_kitty_says_so() {
    let mut desk = Desk::new("kitty-shell");
    let (kitty, shell) = desk.kitty("sleep 1000");
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_runs(&json!([{"pid": shell, "cmdline": ["-zsh"]}]));
    let (running, _journal) = running("kitty-shell", &desk, &[]);
    let typed = type_github(&running);
    assert_eq!(typed["typed"], true, "{typed}");
    assert_eq!(desk.typed().as_deref(), Some("hunter2"));
    assert!(
        desk.kitty_asked()
            .contains(&format!("@ --to unix:@kitty-{kitty} ls")),
        "kitty wasn't asked where it listens: {}",
        desk.kitty_asked()
    );
}

#[test]
fn nothing_is_typed_into_a_terminal_running_a_session() {
    for (test, runs) in [
        ("kitty-pi", json!(["pi"])),
        (
            "kitty-attached",
            json!(["mycelium", "--realm", "work", "attach", "2289f47b"]),
        ),
        (
            "kitty-ssh",
            json!(["ssh", "-t", "far-machine", "mycelium", "attach", "d8604594"]),
        ),
    ] {
        let mut desk = Desk::new(test);
        let (kitty, process) = desk.kitty("sleep 1000");
        desk.focus(WINDOW, kitty, "kitty");
        desk.kitty_runs(&json!([{"pid": process, "cmdline": runs}]));
        let (running, _journal) = running(test, &desk, &[]);
        let refused = type_github(&running);
        refused_reading_nothing(&running, &refused, "an agent runs in that terminal");
        assert!(
            desk.typed().is_none(),
            "{test}: it was typed into a session"
        );
    }
}

#[test]
fn nothing_is_typed_into_a_terminal_whose_multiplexer_kitty_cant_see_past() {
    for (test, runs) in [
        ("kitty-tmux", json!(["tmux", "attach"])),
        (
            "kitty-zellij",
            json!(["/nix/store/x-zellij/bin/zellij", "attach"]),
        ),
        ("kitty-screen", json!(["screen", "-r"])),
    ] {
        let mut desk = Desk::new(test);
        let (kitty, process) = desk.kitty("sleep 1000");
        desk.focus(WINDOW, kitty, "kitty");
        desk.kitty_runs(&json!([{"pid": process, "cmdline": runs}]));
        let (running, _journal) = running(test, &desk, &[]);
        let refused = type_github(&running);
        refused_reading_nothing(&running, &refused, "kitty can't see past the multiplexer");
        assert!(
            desk.typed().is_none(),
            "{test}: it was typed past a multiplexer"
        );
    }
}

#[test]
fn nothing_is_typed_into_a_terminal_that_cant_say_what_it_runs() {
    let mut desk = Desk::new("kitty-silent");
    let (kitty, _) = desk.kitty("sleep 1000");
    desk.focus(WINDOW, kitty, "kitty");
    let (running, _journal) = running("kitty-silent", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "kitty didn't say");
    assert!(
        desk.typed().is_none(),
        "it was typed into a terminal unasked"
    );
}

#[test]
fn nothing_is_typed_where_kitty_names_what_isnt_its_own() {
    // Whatever answers as kitty could name a harmless process elsewhere,
    // so what it names must be its own, and something.
    for (test, others) in [("kitty-others", true), ("kitty-nothing", false)] {
        let mut desk = Desk::new(test);
        let (kitty, _) = desk.kitty("sleep 1000");
        let elsewhere = desk.plain();
        desk.focus(WINDOW, kitty, "kitty");
        let runs = if others {
            json!([{"pid": elsewhere, "cmdline": ["-zsh"]}])
        } else {
            json!([])
        };
        desk.kitty_runs(&runs);
        let (running, _journal) = running(test, &desk, &[]);
        let refused = type_github(&running);
        refused_reading_nothing(&running, &refused, "kitty named nothing of its own");
        assert!(desk.typed().is_none(), "{test}: it was typed in");
    }
}

#[test]
fn nothing_is_typed_into_a_kitty_kitten_doesnt_come_with() {
    // A program renamed kitty, outside the package kitten comes from, is
    // neither asked nor read past as another terminal is.
    let mut desk = Desk::new("kitty-renamed");
    let window = desk.named("kitty", "");
    desk.focus(WINDOW, window, "kitty");
    let (running, _journal) = running("kitty-renamed", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "that kitty isn't the one kitten asks");
    assert_eq!(desk.kitty_asked(), "", "a renamed kitty was asked");
    assert!(desk.typed().is_none(), "it was typed into a renamed kitty");
}

#[test]
fn nothing_is_typed_into_an_x11_window() {
    let mut desk = Desk::new("x11");
    let window = desk.named("xwayland-satellite", "");
    desk.focus(WINDOW, window, "steam");
    let (running, _journal) = running("x11", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "X11's");
    assert!(desk.typed().is_none(), "it was typed into an X11 window");
}

#[test]
fn nothing_is_typed_into_a_window_with_a_multiplexer_or_a_far_session_below() {
    // A terminal other than kitty can't be asked what it runs, so what
    // runs below it is read past a session reached by ssh or a multiplexer.
    for (test, name, args, why) in [
        (
            "above-tmux",
            "tmux",
            "",
            "a multiplexer runs in that window",
        ),
        (
            "above-ssh",
            "ssh",
            "-t far-machine mycelium attach d8604594",
            "an agent runs in that window",
        ),
    ] {
        let mut desk = Desk::new(test);
        let window = desk.above(name, args);
        desk.focus(WINDOW, window, "foot");
        let (running, _journal) = running(test, &desk, &[]);
        let refused = type_github(&running);
        refused_reading_nothing(&running, &refused, why);
        assert!(desk.typed().is_none(), "{test}: it was typed in");
    }
}

#[test]
fn nothing_is_typed_into_a_terminal_with_a_session_below_what_kitty_names() {
    // kitty names only what runs in front, so pi run from a shell in
    // front, as from nvim's terminal, is read below it.
    let mut desk = Desk::new("kitty-below");
    let shell = desk.folder.join("zsh");
    let at = desk.folder.display().to_string();
    program(
        &shell,
        &format!("#!/bin/sh\n\"{at}/pi\" \"{at}/beneath\"\n:\n"),
    );
    let (kitty, front) = desk.kitty(&shell.display().to_string());
    until("pi starts below the shell", || {
        std::fs::read_to_string(desk.folder.join("beneath")).is_ok_and(|id| id.ends_with('\n'))
    });
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_runs(&json!([{"pid": front, "cmdline": ["-zsh"]}]));
    let (running, _journal) = running("kitty-below", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "an agent runs in that terminal");
    assert!(desk.typed().is_none(), "it was typed above pi");
}

#[test]
fn a_type_asked_while_one_is_under_way_is_refused_and_typed_once() {
    let mut desk = Desk::new("twice");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let slow = desk.folder.join("slow-typist");
    program(&slow, SLOW_TYPIST);
    let typist = slow.to_string_lossy().into_owned();
    let (running, journal) = running("twice", &desk, &[("PASSWORDS_TYPIST", &typist)]);
    let mut client = running.client();
    client.say(&json!({"id": 2, "ask": "type", "key": "entry:keeping:gh", "window": WINDOW}));
    let begun = desk.folder.join("typed.begun");
    until("the first type is under way", || begun.exists());
    // Joel's Return again, while nothing seems to have happened.
    let again =
        client.ask(&json!({"id": 3, "ask": "type", "key": "entry:keeping:gh", "window": WINDOW}));
    assert_eq!(again["error"]["code"], "refused", "{again}");
    assert!(
        again["error"]["message"]
            .as_str()
            .is_some_and(|said| said.contains("already under way")),
        "the second type wasn't refused as one under way: {again}"
    );
    holds_no_secret(&again);
    // The journal says the refusal before the first type's own line.
    let refusal = told(&journal);
    assert!(
        refusal.contains("PASSWORDS_TYPED=didn't type") && refusal.contains("already under way"),
        "the refused type wasn't said in the journal: {refusal}"
    );
    std::fs::write(desk.folder.join("typed.go"), "").unwrap();
    let first = loop {
        let heard = client.hear();
        if heard["id"] == 2 {
            break heard;
        }
    };
    assert_eq!(first["typed"], true, "{first}");
    assert_eq!(
        desk.typed().as_deref(),
        Some("hunter2"),
        "it wasn't typed once"
    );
    let reveals = running.asked_of("keeping").matches("\"reveal\"").count();
    assert_eq!(reveals, 1, "the secret was read for the refused type too");
}

#[test]
fn nothing_is_typed_into_a_kitty_window_another_lies_over() {
    // An overlay shares its window's group, and one put behind it still
    // takes the keys, so a second window there refuses the type.
    let mut desk = Desk::new("kitty-overlaid");
    let (kitty, shell) = desk.kitty("sleep 1000");
    desk.focus(WINDOW, kitty, "kitty");
    desk.kitty_lists(
        None,
        1,
        &json!([1, 2]),
        &json!([{"pid": shell, "cmdline": ["-zsh"]}]),
    );
    let (running, _journal) = running("kitty-overlaid", &desk, &[]);
    let refused = type_github(&running);
    refused_reading_nothing(&running, &refused, "may lie over that one");
    assert!(desk.typed().is_none(), "it was typed under an overlay");
}

#[test]
fn nothing_is_typed_where_kitty_changes_its_window_once_the_secret_is_read() {
    // kitty's first look finds its first window alone, and its second
    // another window of its, or the first with an overlay over it, as
    // when its remote control moves the keys while the manager answers.
    for (test, window, group, why) in [
        (
            "kitty-moves-after",
            2,
            json!([2]),
            "another window in that kitty",
        ),
        (
            "kitty-overlaid-after",
            1,
            json!([1, 2]),
            "may lie over that one",
        ),
    ] {
        let mut desk = Desk::new(test);
        let (kitty, shell) = desk.kitty("sleep 1000");
        desk.focus(WINDOW, kitty, "kitty");
        let shell_runs = json!([{"pid": shell, "cmdline": ["-zsh"]}]);
        desk.kitty_runs(&shell_runs);
        desk.kitty_lists(Some(2), window, &group, &shell_runs);
        let (running, _journal) = running(test, &desk, &[]);
        let refused = type_github(&running);
        assert_eq!(refused["error"]["code"], "refused", "{test}: {refused}");
        assert!(
            refused["error"]["message"]
                .as_str()
                .is_some_and(|said| said.contains(why)),
            "{test}: the change wasn't said as {why:?}: {refused}"
        );
        holds_no_secret(&refused);
        let asked = running.asked_of("keeping");
        assert!(
            asked.contains("\"reveal\""),
            "{test}: the secret wasn't read, so the second look went untried: {asked}"
        );
        assert!(
            desk.typed().is_none(),
            "{test}: it was typed once kitty changed"
        );
    }
}

#[test]
fn nothing_is_typed_more_than_five_seconds_after_its_return() {
    // A manager six seconds to give the secret, as 1Password is while it
    // asks Joel's leave: by then he may have moved on from where he
    // pressed Return, so it's refused, and he presses it again.
    let mut desk = Desk::new("late");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    let slow = KEEPING.replace("reveal) printf", "reveal) sleep 6; printf");
    assert_ne!(slow, KEEPING, "the manager's reveal wasn't slowed");
    let env = desk.env();
    let set: Vec<(&str, &str)> = env.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
    let running = Running::with_env("late", &[("keeping", &slow)], &set);
    running
        .client()
        .ask(&json!({"id": 1, "ask": "list", "asked": true}));
    let refused = type_github(&running);
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .is_some_and(|said| said.contains("more than 5 s passed since Return")),
        "the late type wasn't said so: {refused}"
    );
    holds_no_secret(&refused);
    assert!(
        desk.typed().is_none(),
        "it was typed six seconds after Return"
    );
}

#[test]
fn nothing_is_typed_where_the_keys_move_once_the_secret_is_read() {
    // niri says the window has the keys once, then that another has, as
    // when Joel's focus moves while the manager answers.
    let mut desk = Desk::new("moves-after");
    let window = desk.plain();
    desk.focus(WINDOW, window, "firefox");
    *desk.moves_after.lock().unwrap() = Some(1);
    let (running, _journal) = running("moves-after", &desk, &[]);
    let refused = type_github(&running);
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .is_some_and(|said| said.contains("another window")),
        "the move wasn't said: {refused}"
    );
    holds_no_secret(&refused);
    let asked = running.asked_of("keeping");
    assert!(
        asked.contains("\"reveal\""),
        "the secret wasn't read, so the second look went untried: {asked}"
    );
    assert!(desk.typed().is_none(), "it was typed once the keys moved");
}
