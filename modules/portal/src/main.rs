//! portal [--hold] [--wait] [--realm REALM] [--socket PATH] [CELL...]
//!
//! Opens one cell of the mycelium in this terminal: the cell's own
//! terminal the full width, and one line under it (lib.rs says what the
//! window is). CELL is a cell's address, or words only its name holds.
//! With no cell named it opens the first that needs Joel; where none
//! does, the cell he was in last (`last`), the keys its own; and
//! where that one is gone or none was kept, the first the finder
//! lists, with the finder over it. So the launcher's row for it
//! (home.nix) opens on something to do. That choice is Joel's: a line
//! that names no cell is refused where a pi session's command ran it
//! (`his_to_choose`), so no session's trial lands on the cell he was
//! in last.
//! The node is asked which cell that is and what joins it, over its
//! socket, and watched for as long as the window is open, so the line's
//! counts are the node's own and nothing is polled.
//!
//! It ends when Joel closes it, with `:q` or `ZZ` once Escape has
//! stopped the typing into the cell (the cell's own Escape is then
//! Shift+Escape), or when the join ends by itself, as
//! it does when the cell's session ends. Closing it leaves the cell
//! running: its holder keeps it. `:restart` closes it the same and
//! starts the portal installed now in its place, on the cell it
//! showed (`again`).
//!
//! Run by the launcher's row it is the only thing in its terminal's
//! window, which goes when it does, so there it's asked to `--hold`: an
//! end Joel didn't ask for, a failure or a join that ended by itself,
//! stays on the screen until Return, or Ctrl+C or Ctrl+D as end any
//! program there. An end he asked for isn't held: closing the window,
//! or a signal sent to the portal, which asks it to go. The row asks it
//! to `--wait` too, as whatever opens it after a boot does: where the
//! node isn't answering yet, or holds no cell to open, it says so and
//! opens once there is one (`coming`), and ends as one that found
//! nothing where the cell it names is one whose session ended for good.
//!
//! Tab completes it in zsh, asked of the portal by the terminal kit's
//! script: its options, and where a cell is named each cell the node
//! holds, by its address beside its name (`cells_offered`).

use std::cell::RefCell;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::terminal;
use portal::again;
use portal::called::called;
use portal::cells::{self, Order, Standing};
use portal::coming;
use portal::finder;
use portal::folders;
use portal::keys;
use portal::last::Last;
use portal::node::{self, Named};
use portal::reach::{self, Reach};
use portal::seen::Seen;
use portal::theme::Theme;
use portal::window::{self, Came, Ended, Opens, Told};
use terminal_kit::failure::shell_word;
use terminal_kit::{Context, Exit, Failure, Help, flags, ink};

/// The options it takes, beside the ones every command does.
const OPTIONS: [&str; 4] = ["--hold", "--realm", "--socket", "--wait"];

/// What a command a pi session ran carries in its environment, as
/// does everything that command starts: the harness sets the first
/// for each command of a session's own and the others for all a
/// subagent runs. Joel's own shell, a terminal his launcher opens
/// and the launcher's row carry none. It tells a session's command
/// from his own act, and is no proof against one that unsets it.
const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

/// How long a pause in what's typed ends what was typed before Joel
/// could have read an end said: the half second the window gives a
/// cell it has just opened (modes.rs says why that long).
const UNREAD: Duration = Duration::from_millis(500);

/// What `portal --help` says, of the program by the name it was
/// started by (called.rs).
fn help() -> Help {
    let name = called();
    Help::new(name, "opens one cell of the mycelium in this terminal")
        .example(
            name,
            "the first cell that needs you, else the one you were in last",
        )
        .example(&format!("{name} U30BT9"), "the cell of that address")
        .example(
            &format!("{name} gate keys"),
            "the one cell whose name holds both words",
        )
        .argument(
            "[<cell>...]",
            "a cell's address, or words only its name holds",
        )
        .option(
            "--hold",
            "keep an end you didn't ask for on the screen until Return",
        )
        .option(
            "--realm REALM",
            "the realm whose node is asked, or MYCELIUM_REALM's",
        )
        .option(
            "--socket PATH",
            "the node's socket, if not where the realm's goes",
        )
        .option("--wait", "wait for the node, or the cell, to be there")
        .exit(
            Exit::Failed,
            "the join ended badly, or the terminal couldn't be drawn on",
        )
        .exit(
            Exit::NotFound,
            "no cell answers to that, or it has nothing to join",
        )
        .exit(
            Exit::Unavailable,
            "the node, or the cell's machine, isn't answering",
        )
        .exit(Exit::Bug, &format!("{name} itself broke, and said where"))
        .exit(Exit::Refused, "the node wouldn't say the cell's session")
        .exit(Exit::Config, "nothing says which realm's node to ask")
        .exit(Exit::Interrupted, "a signal stopped it; the cell runs on")
        .completes_itself_with(cells_offered)
}

/// The cells Tab offers where the line names one (`finder::offered`),
/// as the node the line itself names holds them now. None once a word
/// is given: an address is the whole of a name, and the words of a
/// cell's name are Joel's to type, where one offered would narrow to
/// nothing he chose. None either where the node isn't answering or the
/// line can't be read, when the line entered says why.
fn cells_offered(stood: &terminal_kit::Asked) -> Vec<(String, String)> {
    if !stood.given.is_empty() {
        return Vec::new();
    }
    let line: Vec<String> = std::env::args().skip(1).collect();
    let Some(named) = node_tabbed_at(&line) else {
        return Vec::new();
    };
    let Ok(node) = named.node() else {
        return Vec::new();
    };
    // Why there are none is the entered line's to say, not Tab's.
    node::cells(&node, |_| {}).map_or_else(
        |_| Vec::new(),
        |held| {
            let order = Order::of(&held, reach::waits(&node, &held));
            finder::offered(&cells::sessions(&held), &order)
        },
    )
}

/// What names the node on a line half typed, where `line` is what the
/// kit's script ran the portal with: its asking word, `--`, and the
/// line's words, the last being the one typed, which names nothing
/// yet. The kit says where the line stands and not its options, and a
/// `--realm` or `--socket` before the name says whose cells are meant.
/// None where the words before the one typed can't be read.
fn node_tabbed_at(line: &[String]) -> Option<Named> {
    let (before, _typed) = terminal_kit::tab_line(line)?;
    // A line entered reaches the portal with the kit's shared flags
    // taken out, so one before the name comes out here too.
    let (_shared, before) = flags::take(before.to_vec(), &[]).ok()?;
    asked(&before).ok().map(|asked| asked.named)
}

/// What the line asks for.
struct Asked {
    /// The cell it names, or none where it leaves the choice to what
    /// needs Joel.
    cell: Option<String>,
    named: Named,
    /// Whether an end he didn't ask for is held on the screen.
    holds: bool,
    /// Whether what isn't there to open yet is waited for.
    waits: bool,
    /// The folder pi keeps its sessions' logs in on this machine.
    logs: Option<PathBuf>,
}

/// The cell and the node the line names.
///
/// # Errors
///
/// Asked wrongly, 64, for an option it doesn't take or one with no
/// value.
fn asked(args: &[String]) -> Result<Asked, Failure> {
    let mut words = Vec::new();
    let (mut realm, mut socket, mut holds, mut waits) = (None, None, false, false);
    let mut args = args.iter();
    let valued = |option: &str, value: Option<&String>| {
        value.cloned().ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{option} takes a value"))
                .try_this(format!("{} --help", called()))
        })
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--hold" => holds = true,
            "--wait" => waits = true,
            "--realm" => realm = Some(valued(arg, args.next())?),
            "--socket" => socket = Some(valued(arg, args.next())?),
            "--" => words.extend(args.by_ref().cloned()),
            option if option.starts_with('-') && option.len() > 1 => {
                return Err(flags::no_option(called(), option, &OPTIONS));
            }
            _ => words.push(arg.clone()),
        }
    }
    let folder = |name: &str| folders::named(std::env::var_os(name));
    Ok(Asked {
        holds,
        waits,
        logs: portal::wrote::folder(folder),
        cell: (!words.is_empty()).then(|| words.join(" ")),
        named: Named {
            socket,
            realm: realm.or_else(|| std::env::var("MYCELIUM_REALM").ok()),
            runtime: folders::runtime(folder, || folders::cache_folder(Command::new("getconf"))),
            state: folder("XDG_STATE_HOME")
                .or_else(|| folder("HOME").map(|home| home.join(".local/state"))),
        },
    })
}

/// Refuses a line that names no cell where a pi session's command
/// ran it: left to choose, the portal opens the cell Joel was in
/// last with the keys its own, which is his to ask for and no
/// session's. `carries` says whether the environment holds a name.
///
/// # Errors
///
/// Asked wrongly, 64, saying which name it found and to name a cell.
fn his_to_choose(asked: &Asked, carries: impl Fn(&str) -> bool) -> Result<(), Failure> {
    let chooses = asked.cell.is_none();
    let Some(mark) = A_SESSION_S.iter().find(|mark| chooses && carries(mark)) else {
        return Ok(());
    };
    let why = format!("it names no cell, and its own choice is where Joel was last: {mark} is set");
    Err(Failure::new(
        Exit::Usage,
        format!("{} chooses no cell for a pi session's command", called()),
    )
    .because(why)
    .try_this("mycelium cells"))
}

/// What a window hears, and the way to say more to it.
type Heard = (Sender<Told>, Receiver<Told>);

/// Runs the line, and gives with how it ended what an end held on the
/// screen waits on: everything the window heard, where the line asked
/// for an end to be held and this one said something.
fn ran(context: &Context) -> (Result<(), Failure>, Option<Heard>) {
    let asked = match asked(&context.args) {
        Ok(asked) => asked,
        // A line asked wrongly is said where it was typed, and no row
        // of the launcher's types one.
        Err(wrongly) => return (Err(wrongly), None),
    };
    let holds = asked.holds;
    let (tell, told) = mpsc::channel();
    let carries = |mark: &str| std::env::var_os(mark).is_some_and(|set| !set.is_empty());
    let ended = his_to_choose(&asked, carries).and_then(|()| open(context, asked, &tell, &told));
    let held = (holds && stays(&ended)).then_some((tell, told));
    (ended.map(|_| ()), held)
}

/// Whether an end is one Joel didn't ask for, so what it said is worth
/// holding on the screen. Closing the window says nothing; a signal
/// asked the portal to go, and whoever sent it isn't waiting to press
/// Return. Every other end said something he hasn't read.
fn stays(ended: &Result<bool, Failure>) -> bool {
    match ended {
        Ok(said) => *said,
        Err(why) => why.exit != Exit::Interrupted,
    }
}

/// Opens the window on the cell asked for, and holds it until it ends.
/// It gives whether it said anything of an end that was no failure.
fn open(
    context: &Context,
    asked: Asked,
    tell: &Sender<Told>,
    told: &Receiver<Told>,
) -> Result<bool, Failure> {
    if !(context.environment.stdin && context.environment.stdout) {
        let what = format!("{} draws on a terminal", called());
        return Err(Failure::new(Exit::Usage, what)
            .because("its window is the terminal it's typed in, and this isn't one")
            .try_this("mycelium cells"));
    }
    let options = again::options(&context.shared, &asked.named, asked.holds, asked.waits);
    let socket = asked.named.socket.clone();
    let state = asked.named.state.clone();
    let node = asked.named.node()?;
    // A socket named outright isn't known to be the realm's node,
    // whatever realm the account is in, so nothing is kept of its
    // cells among the realm's, and nothing read.
    let realm = node.realm.as_deref().filter(|_| socket.is_none());
    let last = Last::of(state.as_deref(), realm);
    let seen = Seen::of(state.as_deref(), realm);
    // From here to its end the portal says it runs, a wait included.
    let shows = portal::shows::Shows::of(|name| std::env::var(name).ok());
    let hears = || {
        let watch = tell.clone();
        // A window that has closed hears nothing more.
        move |heard| drop(watch.send(Told::Node(heard)))
    };
    let watched = || node::cells(&node, hears());
    let gone = (|| node::ends(&node, hears()), || node::states(&node));
    // A line that waits says what on, where it was typed; one that
    // can't be written there is waited on all the same.
    let waiting = |words: &str| drop(context.tell("pending", "muted", words));
    let waits = (asked.waits, asked.cell.as_deref());
    let pause = || std::thread::sleep(coming::AGAIN);
    let held = coming::held(waits, watched, told, waiting, pause, gone)?;
    let says = tell.clone();
    node::talks(&node, move |heard| {
        let _ = says.send(Told::Node(heard));
    });
    let reach = Reach { node, socket };
    let (cell, words, came, shut, waits) = if let Some(named) = &asked.cell {
        let cell = cells::found(&held, named)?;
        let words = reach.words(&cell)?;
        // A cell he named is shown without the waits: the window reads them once open.
        (cell, words, Came::Named, Vec::new(), None)
    } else {
        // The cell that has waited on him longest is the one to open,
        // so the waits are read before any is; where none waits, the
        // one he was in last.
        let all = cells::sessions(&held);
        let waits = reach::waits(&reach.node, &held);
        let order = Order::of(&held, waits.clone());
        let was = last.read();
        let opening = finder::opening(&all, &order, was.as_deref(), |cell| reach.joins(cell))?;
        let came = if opening.chooses {
            Came::Listed
        } else if opening.cell.standing == Standing::NeedsYou {
            Came::Needing
        } else {
            Came::Back
        };
        (opening.cell, opening.joins, came, opening.shut, waits)
    };
    let opens = Opens {
        cell,
        words,
        held,
        theme: Theme::read(ink::theme(&context.environment).as_ref(), &context.out),
        reach,
        came,
        shut,
        tells: keys::tells_shift_escape(context.environment.var("TERM")),
        waits,
        last,
        shows,
        seen,
        logs: asked.logs,
    };
    // The cell the window showed last is the one its end is said of.
    let (address, ended) = window::run(opens, tell, told);
    let ended = ended.map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("the window on {address} couldn't be held"),
        )
        .because(why.to_string())
    })?;
    if let Some(began) = ended.starts_another() {
        // The window and all it held have gone: the portal comes
        // back from this only where the next couldn't be run.
        return Err(again::here(options, &address, began));
    }
    if let Some(note) = ended_as(ended, &address)? {
        // Said the kit's way, which lets no control in a cell's name
        // reach the terminal; a note that can't be written is left
        // unsaid, since the window has already gone as it should.
        let _ = context.tell("stopped", "muted", &note);
        return Ok(true);
    }
    Ok(false)
}

/// Whether a key closes a window held on its end: Return, and the two
/// that end a program in a terminal, which reach it as keys here.
fn closes(key: &KeyEvent) -> bool {
    let ends =
        key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char('c' | 'd'));
    key.kind != KeyEventKind::Release && (key.code == KeyCode::Enter || ends)
}

/// A window held on its end, and when something was last typed at it
/// that Joel typed before he could have read the end: from when the
/// end was said, until half a second passes with nothing typed.
struct Held(Option<Instant>);

impl Held {
    /// Whether something heard lets the window go. A key or a paste
    /// read in the half second after the words were written, or
    /// before, was typed before he could have read them, the Return
    /// that picked the launcher's row among them, and so was all he
    /// typed on from it without a pause of that long: none of it lets
    /// go. A terminal that can't be read, or a signal, leaves nobody
    /// to hold it for.
    fn lets_go(&mut self, heard: &Told) -> bool {
        let (key, at) = match heard {
            Told::Terminal(Event::Key(key), at) if key.kind != KeyEventKind::Release => {
                (Some(key), *at)
            }
            Told::Terminal(Event::Paste(_), at) => (None, *at),
            Told::Deaf | Told::Stop => return true,
            _ => return false,
        };
        if let Some(last) = self.0 {
            if at.saturating_duration_since(last) <= UNREAD {
                self.0 = Some(last.max(at));
                return false;
            }
            self.0 = None;
        }
        key.is_some_and(closes)
    }
}

/// Waits out a window held on its end, said at `shown`, hearing from
/// `told` until something lets it go or nobody is left to say anything.
fn held_for(told: impl IntoIterator<Item = Told>, shown: Instant) {
    let mut held = Held(Some(shown));
    let _ = told.into_iter().find(|heard| held.lets_go(heard));
}

/// Keeps what the end said on the screen until Return, where there's a
/// terminal to read one from.
///
/// The keys come by what the window heard. A thread that reads the
/// terminal is always started here: where a window ran, the thread
/// that read its keys is still waiting on the terminal's next, and the
/// two read through the one reader crossterm keeps under its lock, so
/// each key is heard once whichever takes it, which two readers of the
/// terminal itself couldn't promise. The signals are asked for here
/// too, since with no window run nothing has yet: one that came with
/// the terminal raw and nothing listening would end the portal with it
/// left so. Where a window did ask, each signal is said twice, and
/// the first lets go. They are asked for before the line is said, so
/// the line is a true sign that the hold is listening: a signal sent
/// on seeing it is never one nothing had asked for yet.
fn held_until_return((tell, told): Heard) {
    if !(io::stdin().is_terminal() && io::stderr().is_terminal()) {
        return;
    }
    if window::stops(tell.clone()).is_err() {
        return;
    }
    if writeln!(io::stderr().lock(), "\nReturn closes this window.").is_err() {
        return;
    }
    if terminal::enable_raw_mode().is_err() {
        return;
    }
    let shown = Instant::now();
    window::reads(tell, shown);
    held_for(told.iter(), shown);
    let _ = terminal::disable_raw_mode();
}

/// How the window's end is the command's: closing it is no failure, nor
/// is a join that ends as a session's end or its release ends one, and
/// every other end says what happened, with the join's own last words
/// where it failed, since the screen it said them on has gone. An end
/// that is no failure but that Joel didn't ask for gives a line to say,
/// so a window that goes by itself never goes without a word.
fn ended_as(ended: Ended, address: &str) -> Result<Option<String>, Failure> {
    // The line that opens the cell again, by the name he typed.
    let name = called();
    let cell = shell_word(address);
    let again = format!("{name} {cell}");
    match ended {
        Ended::Left | Ended::Again | Ended::Renewed { .. } => Ok(None),
        Ended::Went { code: Some(0), .. } => Ok(Some(format!(
            "{address}'s join ended, as a session that ended ends one"
        ))),
        // What holds a session ends its joins with 3 as it lets the
        // session go, as a pi host does when its conversation goes back
        // to plain pi, which is no failure of anyone's.
        Ended::Went { code: Some(3), .. } => Ok(Some(format!(
            "{address}'s join ended with 3, as a session let go ends one"
        ))),
        Ended::Stopped => Err(Failure::new(
            Exit::Interrupted,
            format!("a signal stopped the window on {address}"),
        )
        .because("the cell runs on: its holder keeps it")
        .try_this(again)),
        Ended::Lost => Err(Failure::new(
            Exit::Failed,
            format!("the terminal {address} was open in can no longer be read"),
        )
        .because("the cell runs on: its holder keeps it")
        .try_this(again)),
        Ended::Broke => Err(
            Failure::new(Exit::Bug, format!("{name} broke with {address} open"))
                .because("one of its threads panicked, and said where as it did")
                .try_this(again),
        ),
        Ended::Went { code: Some(69), .. } => Err(Failure::new(
            Exit::Unavailable,
            format!("{address}'s machine stopped answering"),
        )
        .because("what holds its session there has gone, or can't be reached")
        .try_this("mycelium health")),
        Ended::Went { code, said } => {
            let what = match code {
                Some(code) => format!("the join to {address} ended with {code}"),
                None => format!("the join to {address} was killed by a signal"),
            };
            let failure = Failure::new(Exit::Failed, what);
            let failure = if said.is_empty() {
                failure
            } else {
                failure.because(format!("it last said: {said}"))
            };
            Err(failure.try_this(format!("mycelium cells {cell}")))
        }
    }
}

fn main() -> ExitCode {
    // Only the body reads the line, so it says what a held end waits
    // on; the wait comes once the kit has said the end.
    let held = RefCell::new(None);
    let code = terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let (ended, waits) = ran(context);
        *held.borrow_mut() = waits;
        ended
    });
    if let Some(heard) = held.take() {
        held_until_return(heard);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn went(code: Option<i32>, said: &str) -> Ended {
        Ended::Went {
            code,
            said: said.to_owned(),
        }
    }

    fn code(ended: Ended) -> u8 {
        ended_as(ended, "GATE01").map_or_else(|failure| failure.code(), |_| Exit::Done.code())
    }

    #[test]
    fn a_line_half_typed_names_its_node_by_the_words_before_the_one_typed() {
        let named = |line: &str| {
            let line: Vec<String> = line.split(' ').map(str::to_owned).collect();
            node_tabbed_at(&line).map(|named| (named.socket, named.realm))
        };
        let socket = Some("/run/node.sock".to_owned());
        assert_eq!(
            named("__complete -- --hold --socket /run/node.sock --realm work "),
            Some((socket.clone(), Some("work".to_owned())))
        );
        // The word being typed names nothing, whatever it looks like.
        assert_eq!(
            named("__complete -- --socket /run/node.sock --re").map(|(socket, _)| socket),
            Some(socket.clone())
        );
        // A flag every command shares is no word of the portal's.
        assert_eq!(
            named("__complete -- -v --color never --socket /run/node.sock ")
                .map(|(socket, _)| socket),
            Some(socket)
        );
        // A line the portal would refuse names no node to ask.
        assert_eq!(named("__complete -- --sideways "), None);
        assert_eq!(named("__complete"), None);
    }

    #[test]
    fn a_line_naming_no_cell_is_refused_where_a_session_s_command_ran_it() {
        let asks = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            asked(&words).expect("a line the portal takes")
        };
        for mark in A_SESSION_S {
            let ran_by = |name: &str| name == mark;
            let refused = his_to_choose(&asks(&["--hold", "--wait"]), ran_by);
            let refused = refused.expect_err("a session's line that names no cell was opened");
            assert_eq!(refused.code(), Exit::Usage.code(), "{mark}");
            // A cell named is opened whoever ran the line.
            let named = his_to_choose(&asks(&["--hold", "gate"]), ran_by);
            assert!(named.is_ok(), "{mark} refused a line that names its cell");
        }
        // His own shell and his launcher's row carry none of them.
        let his = his_to_choose(&asks(&["--hold", "--wait"]), |_| false);
        assert!(his.is_ok(), "his own line was refused");
    }

    #[test]
    fn closing_it_and_a_session_s_own_end_are_no_failure() {
        for ended in [Ended::Left, went(Some(0), ""), went(Some(3), "released")] {
            assert_eq!(code(ended.clone()), Exit::Done.code(), "{ended:?}");
        }
    }

    #[test]
    fn a_join_its_host_released_says_so_and_a_window_joel_closed_says_nothing() {
        let note = ended_as(went(Some(3), ""), "GATE01").expect("a release is no failure");
        assert!(
            note.as_deref()
                .is_some_and(|note| note.contains("GATE01") && note.contains("ended with 3")),
            "a window that went by itself went without a word: {note:?}"
        );
        let note = ended_as(went(Some(0), ""), "GATE01").expect("a session's end is no failure");
        assert!(
            note.as_deref()
                .is_some_and(|note| note.contains("GATE01's join ended, as a session")),
            "a window whose session ended went without a word: {note:?}"
        );
        assert_eq!(ended_as(Ended::Left, "GATE01").expect("no failure"), None);
    }

    #[test]
    fn an_end_is_held_that_said_something_and_that_no_signal_asked_for() {
        let failed = |exit| Err(Failure::new(exit, "it ended"));
        for (ended, held, what) in [
            (Ok(false), false, "a window he closed"),
            (Ok(true), true, "a join that ended by itself"),
            (failed(Exit::Failed), true, "a join that failed"),
            (failed(Exit::NotFound), true, "no cell to open"),
            (failed(Exit::Unavailable), true, "a node not answering"),
            (failed(Exit::Bug), true, "the portal's own breaking"),
            (failed(Exit::Interrupted), false, "a signal's end"),
        ] {
            assert_eq!(stays(&ended), held, "{what} was held, or wasn't");
        }
    }

    #[test]
    fn a_held_end_is_closed_by_return_and_by_the_keys_that_end_a_program() {
        let pressed = |code, modifiers| KeyEvent::new(code, modifiers);
        let (none, control) = (KeyModifiers::NONE, KeyModifiers::CONTROL);
        for key in [
            pressed(KeyCode::Enter, none),
            pressed(KeyCode::Char('c'), control),
            pressed(KeyCode::Char('d'), control),
        ] {
            assert!(closes(&key), "{key:?} left the window held");
        }
        let let_go = KeyEvent::new_with_kind(KeyCode::Enter, none, KeyEventKind::Release);
        for key in [
            pressed(KeyCode::Char('c'), none),
            pressed(KeyCode::Char(' '), none),
            pressed(KeyCode::Esc, none),
            let_go,
        ] {
            assert!(!closes(&key), "{key:?} closed a window held for Return");
        }
    }

    /// Return, as a terminal that read it `after` the end was said
    /// says it.
    fn returned(shown: Instant, after: Duration) -> Told {
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        Told::Terminal(Event::Key(key), shown + after)
    }

    #[test]
    fn a_held_end_is_let_go_by_no_key_read_before_it_could_have_been_read() {
        let shown = Instant::now();
        let before = shown.checked_sub(Duration::from_secs(1)).unwrap_or(shown);
        let early = Told::Terminal(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            before,
        );
        for early in [
            early,
            returned(shown, Duration::ZERO),
            returned(shown, UNREAD),
        ] {
            assert!(
                !Held(Some(shown)).lets_go(&early),
                "a Return read before the end could be let it go"
            );
        }
        let read = UNREAD + Duration::from_millis(1);
        assert!(
            Held(Some(shown)).lets_go(&returned(shown, read)),
            "a Return read once the end could be read kept it held"
        );
        // A signal and a terminal gone each let it go whenever they come.
        for (gone, what) in [(Told::Stop, "a signal"), (Told::Deaf, "a terminal gone")] {
            assert!(Held(Some(shown)).lets_go(&gone), "{what} kept the end held");
        }
        assert!(
            !Held(Some(shown)).lets_go(&Told::Woke(shown + UNREAD * 2)),
            "a clock's waking let the end go"
        );
    }

    #[test]
    fn a_held_end_is_let_go_by_nothing_typed_on_from_before_it_could_be_read() {
        let shown = Instant::now();
        let step = UNREAD * 4 / 5;
        let letter = |after| {
            let key = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
            Told::Terminal(Event::Key(key), shown + after)
        };
        // Return held down, or typed again and again, from before the
        // end was said: each comes sooner than half a second after the
        // last, a paste and a letter among them, and long after the
        // end was said. Then a pause, a letter that closes nothing,
        // and the Return that does, with one more that nobody hears.
        let pasted = Told::Terminal(Event::Paste("y\n".to_owned()), shown + step * 3);
        let heard = [
            returned(shown, step),
            returned(shown, step * 2),
            pasted,
            letter(step * 4),
            returned(shown, step * 5),
            letter(step * 7),
            returned(shown, step * 7),
            returned(shown, step * 8),
        ];
        let mut heard = heard.into_iter();
        held_for(&mut heard, shown);
        assert_eq!(
            heard.count(),
            1,
            "the window wasn't let go by the first Return after a pause, and by that alone"
        );
        // With nobody left to say anything it waits on nothing.
        held_for([returned(shown, Duration::ZERO)], shown);
    }

    #[test]
    fn the_line_asks_for_an_end_to_be_held_only_by_its_option() {
        let words = |line: &[&str]| {
            line.iter()
                .map(|word| (*word).to_owned())
                .collect::<Vec<_>>()
        };
        let held = asked(&words(&["--hold"])).expect("an option it takes");
        assert_eq!((held.holds, held.waits, held.cell), (true, false, None));
        let named = asked(&words(&["gate", "room"])).expect("a cell named");
        assert_eq!(
            (named.holds, named.waits, named.cell.as_deref()),
            (false, false, Some("gate room"))
        );
        // And to wait for what isn't there yet only by its own.
        let waits = asked(&words(&["--wait", "gate"])).expect("an option it takes");
        assert_eq!(
            (waits.holds, waits.waits, waits.cell.as_deref()),
            (false, true, Some("gate"))
        );
    }

    #[test]
    fn every_other_end_has_its_own_code_from_the_table() {
        for (ended, exit) in [
            (went(Some(69), ""), Exit::Unavailable),
            (went(Some(7), ""), Exit::Failed),
            (went(None, ""), Exit::Failed),
            (Ended::Stopped, Exit::Interrupted),
            (Ended::Lost, Exit::Failed),
            (Ended::Broke, Exit::Bug),
        ] {
            assert_eq!(code(ended.clone()), exit.code(), "{ended:?}");
        }
    }

    #[test]
    fn a_join_that_failed_is_said_with_its_own_last_words() {
        let failure = ended_as(went(Some(1), "no session answers to c1"), "GATE01")
            .expect_err("a join that ended with 1 is a failure");
        let said = failure.json(false).to_string();
        assert!(
            said.contains("ended with 1")
                && said.contains("it last said: no session answers to c1"),
            "the failure doesn't say why the join ended: {said}"
        );
        let killed = ended_as(went(None, ""), "GATE01").expect_err("a killed join is a failure");
        assert!(
            killed
                .json(false)
                .to_string()
                .contains("killed by a signal"),
            "a join a signal killed isn't said so"
        );
    }
}
