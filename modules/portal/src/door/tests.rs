//! The door's cases: what a caller is told, what the door refuses
//! with the window told nothing, how long a silent end is waited
//! on, and whose the folder and the socket are.

use std::sync::Mutex;
use std::sync::mpsc::Receiver;

use super::*;

/// A runtime folder of one case's own, gone again once the case
/// is. Its name is short: a socket's path holds a hundred letters
/// or so, and the folder tests are given may spend most of them.
struct Runtime(PathBuf);

impl Runtime {
    fn of(case: &str) -> Self {
        let named = format!("pd-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the case");
        Self(folder)
    }

    /// Where this process's door is, under it.
    fn socket(&self) -> PathBuf {
        self.0.join(FOLDER).join(std::process::id().to_string())
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What a window was asked: the address, and by which process.
type Told = (String, Option<u32>);

/// A window that shows the gate, opens the mirror and holds no
/// other cell: what it answers each ask, and where each ask it
/// was told is read.
fn window() -> (impl Fn(Asked) + Send + 'static, Receiver<Told>) {
    let (tells, told) = mpsc::channel();
    let window = move |asked: Asked| {
        let came = match asked.address.as_str() {
            "GATE01" => Ok(Came::Shown),
            "MIRROR" => Ok(Came::Opening),
            other => Err(Refusal {
                code: Code::NoCell,
                words: format!("no cell at {other} is held here"),
            }),
        };
        let _ = tells.send((asked.address, asked.by));
        let _ = asked.answer.send(came);
    };
    (window, told)
}

/// What a door answers a caller that says `line` and no more, each
/// end given `patience`, with what the window was told.
fn said_to(line: &[u8], patience: Duration) -> (String, Vec<Told>) {
    let (mut ours, theirs) = UnixStream::pair().expect("two ends");
    let (window, told) = window();
    ours.write_all(line).expect("the line is taken");
    answer(theirs, &window, patience);
    let mut said = String::new();
    ours.read_to_string(&mut said).expect("an answer");
    (said, told.try_iter().collect())
}

#[test]
fn a_caller_is_told_what_the_window_says_came_of_the_cell_it_asked_for() {
    let runtime = Runtime::of("a");
    let (window, told) = window();
    let door = Door::open(Some(&runtime.0), window);
    assert!(door.socket.is_some(), "no door was opened");
    let own = std::process::id();
    let shown = ask(&runtime.0, own, "GATE01", PATIENCE);
    assert_eq!(shown, Reply::Shown, "a cell the window holds");
    let (address, by) = told.try_recv().expect("the window was asked");
    assert_eq!(address, "GATE01", "which cell it was asked for");
    if cfg!(target_os = "linux") {
        assert_eq!(by, Some(own), "which process asked");
        let name = called(own);
        assert!(name.is_some_and(|name| !name.is_empty()), "its name");
    }
    let refused = ask(&runtime.0, own, "NOPE01", PATIENCE);
    let why = "no cell at NOPE01 is held here".to_owned();
    assert_eq!(refused, Reply::Refused(why), "one it holds none for");
    // A cell the window has begun to open is shown, to this door.
    let opening = ask(&runtime.0, own, "MIRROR", PATIENCE);
    assert_eq!(opening, Reply::Shown, "a cell the window is opening");
    // A line the door itself refuses reads as a refusal too.
    let unplain = ask(&runtime.0, own, "../GATE01", PATIENCE);
    let takes = "it takes one line, show and a cell's address of at most 64 letters".to_owned();
    assert_eq!(unplain, Reply::Refused(takes), "an address that is a path");
    assert_eq!(told.try_iter().count(), 2, "what the window heard after");
}

#[test]
fn a_line_that_asks_nothing_the_door_takes_is_refused_and_the_window_told_nothing() {
    let takes = "refused: it takes one line, show and a cell's address of at most 64 letters\n";
    let lines: [&[u8]; 7] = [
        b"open GATE01\n",
        b"GATE01\n",
        b"show \n",
        b"show GATE01 now\n",
        b"show ../GATE01\n",
        b"SHOW GATE01\n",
        b"show GATE01\r\n",
    ];
    for line in lines {
        let (said, told) = said_to(line, PATIENCE);
        let line = String::from_utf8_lossy(line);
        assert_eq!(said, takes, "what {line:?} is answered");
        assert_eq!(told, [], "the window was told of {line:?}");
    }
    let (said, told) = said_to(&[b'a'; MOST + 1], PATIENCE);
    assert_eq!(said, "refused: its line is too long\n", "a long line");
    assert_eq!(told, [], "the window was told of a long line");
    // An address is 64 letters at the most, and one of so many
    // is asked of the window.
    let long = format!("show {}\n", "a".repeat(65));
    let (said, told) = said_to(long.as_bytes(), PATIENCE);
    assert_eq!(said, takes, "what an address of 65 letters is answered");
    assert_eq!(told, [], "the window was told of an address of 65");
    let most = format!("show {}\n", "a".repeat(64));
    let (said, told) = said_to(most.as_bytes(), PATIENCE);
    assert_eq!(told.len(), 1, "an address of 64 letters: {said}");
    // The line a caller is held to is taken.
    let (said, told) = said_to(b"show GATE01\n", PATIENCE);
    assert_eq!(said, "shown\n", "the line it takes");
    assert_eq!(told.len(), 1, "the window was told once");
}

#[test]
fn each_refusal_of_a_window_has_the_code_an_interface_spells_it_by() {
    // By a match, which stops building where a refusal is added
    // and not spelt here.
    let spelt = |code: Code| match code {
        Code::NoCell => "no-cell",
        Code::NodeSilent => "node-silent",
        // Its caller was told the window was too slow before it heard.
        Code::TooLate => "too-slow",
    };
    for code in [Code::NoCell, Code::NodeSilent, Code::TooLate] {
        assert_eq!(code.word(), spelt(code), "how {code:?} is spelt");
    }
}

#[test]
fn an_end_that_says_nothing_is_given_up_on_in_the_time_it_is_given() {
    let brief = Duration::from_millis(60);
    // A caller that connects and says no whole line.
    for line in [&b""[..], b"show GATE01"] {
        let (ours, theirs) = UnixStream::pair().expect("two ends");
        let (window, told) = window();
        (&ours).write_all(line).expect("the line is taken");
        let began = Instant::now();
        answer(theirs, &window, brief);
        let took = began.elapsed();
        assert!(took >= brief, "given up on early, after {took:?}");
        assert!(took < PATIENCE, "held for {took:?}");
        let mut said = String::new();
        (&ours).read_to_string(&mut said).expect("an answer");
        assert_eq!(said, "refused: no whole line came in time\n");
        assert_eq!(told.try_iter().count(), 0, "the window was told");
    }
    // A window that is asked and says nothing.
    let (mut ours, theirs) = UnixStream::pair().expect("two ends");
    let kept = Mutex::new(Vec::new());
    let silent = |asked: Asked| kept.lock().expect("its asks").push(asked);
    ours.write_all(b"show GATE01\n").expect("the line is taken");
    let began = Instant::now();
    answer(theirs, &silent, brief);
    assert!(began.elapsed() < PATIENCE, "a silent window held the door");
    let mut said = String::new();
    ours.read_to_string(&mut said).expect("an answer");
    let slow = "unanswered: its window didn't answer in time\n";
    assert_eq!(said, slow, "what a window too slow is said as");
}

#[test]
fn a_window_that_lets_an_ask_go_is_said_so_at_once_and_not_as_slow() {
    let (mut ours, theirs) = UnixStream::pair().expect("two ends");
    // A window that is ending hears nothing more, and what it was
    // told goes with nothing said of it.
    let lets_go = |asked: Asked| drop(asked);
    ours.write_all(b"show GATE01\n").expect("the line is taken");
    let began = Instant::now();
    answer(theirs, &lets_go, PATIENCE);
    let took = began.elapsed();
    assert!(took < PATIENCE, "an ask let go held the door {took:?}");
    let mut said = String::new();
    ours.read_to_string(&mut said).expect("an answer");
    let gone = "unanswered: its window let the ask go unheard; ask it again, or ask another\n";
    assert_eq!(said, gone, "what an ask let go is said as");
}

#[test]
fn a_window_too_slow_to_answer_is_no_refusal_to_the_one_who_asked() {
    let runtime = Runtime::of("d");
    fs::create_dir_all(runtime.0.join(FOLDER)).expect("the folder");
    let door = UnixListener::bind(runtime.socket()).expect("a door stood in for");
    // What a door says to one caller and then the next: that its
    // window was too slow, and a word no caller knows yet.
    let says = [
        "unanswered: its window didn't answer in time\n",
        "later: a word to come\n",
    ];
    let stood_in = std::thread::spawn(move || {
        for said in says {
            let (mut caller, _) = door.accept().expect("a caller");
            let mut line = [0_u8; 64];
            let _ = caller.read(&mut line).expect("its line");
            caller.write_all(said.as_bytes()).expect("it is answered");
        }
    });
    let own = std::process::id();
    let slow = ask(&runtime.0, own, "GATE01", PATIENCE);
    let why = "its window didn't answer in time".to_owned();
    assert_eq!(slow, Reply::Unanswered(why), "a window too slow to answer");
    let unknown = ask(&runtime.0, own, "GATE01", PATIENCE);
    let unread = "it said nothing this understands".to_owned();
    assert_eq!(unknown, Reply::Unanswered(unread), "a word no caller knows");
    stood_in.join().expect("the door stood in to its end");
}

#[test]
fn the_door_is_the_account_s_alone_and_goes_as_the_portal_ends() {
    let runtime = Runtime::of("b");
    let socket = runtime.socket();
    let folder = runtime.0.join(FOLDER);
    // What a killed process of this number left is no door.
    fs::create_dir_all(&folder).expect("the folder");
    fs::write(&socket, "left").expect("a file left there");
    let (window, _told) = window();
    let door = Door::open(Some(&runtime.0), window);
    let mode = |path: &Path| {
        let found = fs::symlink_metadata(path).expect("it is there");
        found.permissions().mode() & 0o777
    };
    assert_eq!(mode(&folder), 0o700, "who may enter the folder");
    assert_eq!(mode(&socket), 0o600, "who may ask at the door");
    let shown = ask(&runtime.0, std::process::id(), "GATE01", PATIENCE);
    assert_eq!(shown, Reply::Shown, "the door over what was left");
    drop(door);
    assert!(!socket.exists(), "the door outlived its portal");
    let after = ask(&runtime.0, std::process::id(), "GATE01", PATIENCE);
    let none = matches!(after, Reply::NoDoor(_));
    assert!(none, "a door that has gone answered: {after:?}");
}

#[test]
fn no_door_is_opened_through_a_link_or_where_the_login_names_no_folder() {
    let runtime = Runtime::of("c");
    let elsewhere = runtime.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder to point at");
    fs::create_dir_all(runtime.0.join("portal")).expect("the portal's");
    let link = runtime.0.join(FOLDER);
    std::os::unix::fs::symlink(&elsewhere, &link).expect("a link laid");
    let (window, _told) = window();
    let door = Door::open(Some(&runtime.0), window);
    assert_eq!(door.socket, None, "a door was made through a link");
    let made = fs::read_dir(&elsewhere).expect("it lists").count();
    assert_eq!(made, 0, "something was made where the link points");
    let (window, _told) = self::window();
    assert_eq!(Door::open(None, window).socket, None, "with no folder");
}
