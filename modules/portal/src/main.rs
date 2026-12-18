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
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc::{self, Receiver, Sender};

use portal::again;
use portal::called::called;
use portal::cells::{self, Order, Standing};
use portal::coming;
use portal::door::{self, Door, Reply};
use portal::finder;
use portal::folders;
use portal::held::{self, Heard};
use portal::journal;
use portal::keys;
use portal::last::Last;
use portal::looks;
use portal::node::{self, Named};
use portal::reach::{self, Reach};
use portal::seen::Seen;
use portal::served::{self, Served};
use portal::theme::Theme;
use portal::window::{self, Came, Ended, Opens, Told};
use terminal_kit::failure::shell_word;
use terminal_kit::{Context, Exit, Failure, Help, flags, ink};
// What a pi session's command carries, as every show's asker is read
// by: it tells a session's command from his own act, and is no proof
// against one that unsets it.
use who_asked::A_SESSION_S;

/// The options it takes, beside the ones every command does.
const OPTIONS: [&str; 5] = ["--hold", "--realm", "--socket", "--to", "--wait"];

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
            &format!("{name} --to 4242 U30BT9"),
            "the window that process runs shows that cell",
        )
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
        .option(
            "--to PID",
            "have the window that process runs show the cell, and open none",
        )
        .option("--wait", "wait for the node, or the cell of that address")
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
            "the node, the cell's machine or the window asked isn't answering",
        )
        .exit(Exit::Bug, &format!("{name} itself broke, and said where"))
        .exit(
            Exit::Refused,
            "the node wouldn't say the cell's session, or the window asked wouldn't show it",
        )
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
            let (waits, read) = reach::waits(&node, &held).unzip();
            let all = looks::shows::listed(&held, &read.unwrap_or_default());
            finder::offered(&all, &Order::of(&held, waits))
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
    /// The process of a portal already open that is to show the
    /// cell, where the line opens none itself.
    to: Option<u32>,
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
    let mut to = None;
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
            "--to" => to = Some(process(&valued(arg, args.next())?)?),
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
        to,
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

/// The process `--to` names: figures alone, and more than nought.
///
/// # Errors
///
/// Asked wrongly, 64, for anything else.
fn process(said: &str) -> Result<u32, Failure> {
    let figures = !said.is_empty() && said.bytes().all(|byte| byte.is_ascii_digit());
    let named = said.parse().ok().filter(|pid| figures && *pid > 0);
    named.ok_or_else(|| {
        Failure::new(Exit::Usage, "--to takes a process id".to_owned())
            .try_this(format!("{} --to 4242 U30BT9", called()))
    })
}

/// Has the portal of the process `to`, already open, show the cell
/// the line names, and opens no window here: his launcher's line,
/// run on his own Return there. `carries` says whether the
/// environment holds a name, and `folder` is the login's runtime
/// folder, where that portal's door is (`door`).
///
/// # Errors
///
/// Asked wrongly, 64, where a pi session's command ran it, since
/// which cell a window of his shows is his to choose, or where the
/// line names no one address, of 64 letters at the most. Refused,
/// 77, where that portal wouldn't show it, and unavailable, 69,
/// where none answered or its window didn't say, which refuses
/// nothing and is said apart from no portal there.
fn shown_there(
    asked: &Asked,
    to: u32,
    carries: impl Fn(&str) -> bool,
    folder: Option<PathBuf>,
) -> Result<(), Failure> {
    if let Some(mark) = A_SESSION_S.iter().find(|mark| carries(mark)) {
        let whose = format!("{} moves no window for a pi session's command", called());
        let why = format!("which cell a window of Joel's shows is his to choose: {mark} is set");
        return Err(Failure::new(Exit::Usage, whose).because(why));
    }
    let named = |cell: &&str| door::names_a_cell(cell);
    let Some(address) = asked.cell.as_deref().filter(named) else {
        let takes = "--to takes one cell's address of at most 64 letters".to_owned();
        return Err(
            Failure::new(Exit::Usage, takes).try_this(format!("{} --to {to} U30BT9", called()))
        );
    };
    let unanswered = format!("no {} of process {to} answered", called());
    let Some(folder) = folder.filter(|folder| folder.is_absolute()) else {
        return Err(Failure::new(Exit::Unavailable, unanswered)
            .because("the login names no runtime folder its door would be in"));
    };
    match door::ask(&folder, to, address, door::PATIENCE * 3) {
        Reply::Shown => Ok(()),
        Reply::Refused(why) => {
            let refused = format!("the {} of process {to} didn't show {address}", called());
            Err(Failure::new(Exit::Refused, refused).because(why))
        }
        Reply::Unanswered(why) => {
            let whose = format!("the {} of process {to}", called());
            let unsaid = format!("{whose} didn't say whether it shows {address}");
            Err(Failure::new(Exit::Unavailable, unsaid).because(why))
        }
        Reply::NoDoor(why) => Err(Failure::new(Exit::Unavailable, unanswered).because(why)),
    }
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
    if let Some(to) = asked.to {
        let folder = folders::named(std::env::var_os("XDG_RUNTIME_DIR"));
        return (shown_there(&asked, to, carries, folder), None);
    }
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
    let mut shows = portal::shows::Shows::of(|name| std::env::var(name).ok());
    // And from here to its end it can be asked to show a cell.
    let knocks = tell.clone();
    let runtime = folders::named(std::env::var_os("XDG_RUNTIME_DIR"));
    let runtime = runtime.filter(|folder| folder.is_absolute());
    // A show asked in the wait is answered by the thread that
    // hears it, and none kept; the wait lasts until the window
    // runs, since the node is asked how the cell is joined first
    // and a show kept through that had its caller give up. From
    // there each is the window's, and a window that has closed
    // shows nothing more.
    let journalled = journal::waited::told(asked.cell.clone());
    let wait = coming::Wait::telling(asked.waits, asked.cell.as_deref(), journalled);
    let waiting_on = wait.clone();
    let knock = move |asked| {
        if let Some(asked) = waiting_on.takes(asked) {
            drop(knocks.send(Told::Outside(asked)));
        }
    };
    // And how its window stands is said to each program that asks,
    // at a socket that takes a show as its door does.
    let terminal = served::terminal(std::env::var("KITTY_PID").ok());
    // One begun on a cell's address says which before its window
    // runs, so a show of that cell is asked of this window first.
    let served = Served::open(runtime.as_deref(), terminal);
    let served = served.begun_on(asked.cell.as_deref());
    shows.serves(served.taking(knock.clone()));
    let knock = move |show| knock(door::Outside::Show(show));
    let _door = Door::open(runtime.as_deref(), knock);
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
    let journalled = journal::waited::told(asked.cell.clone());
    let held = coming::held(waits, watched, told, waiting, pause, gone, journalled)?;
    let says = tell.clone();
    node::talks(&node, move |heard| {
        let _ = says.send(Told::Node(heard));
    });
    // Which asks he answered is the agents daemon's to say.
    let kept = tell.clone();
    let answered = move |said| kept.send(Told::Reach(reach::Answered::Kept(said))).is_ok();
    reach::kept::follow(runtime.as_deref(), answered);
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
        let waits = reach::waits(&reach.node, &held);
        let (was, joins) = (last.read(), |cell: &_| reach.joins(cell));
        let opening = looks::shows::opening(&held, waits.as_ref(), was.as_deref(), joins)?;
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
    wait.over();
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
        held::until_return(heard);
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
    fn the_line_names_a_portal_to_ask_by_its_process_s_number_alone() {
        let words =
            |line: &[&str]| -> Vec<String> { line.iter().map(|&word| word.to_owned()).collect() };
        let to = asked(&words(&["--to", "4242", "GATE01"])).expect("an option it takes");
        assert_eq!((to.to, to.cell.as_deref()), (Some(4242), Some("GATE01")));
        let opens = asked(&words(&["GATE01"])).expect("a cell named");
        assert_eq!(opens.to, None, "a line that names no portal asks one");
        for wrongly in [
            &["--to"][..],
            &["--to", "", "GATE01"],
            &["--to", "0", "GATE01"],
            &["--to", "+7", "GATE01"],
            &["--to", "gate", "GATE01"],
            &["--to", "99999999999", "GATE01"],
        ] {
            let refused = asked(&words(wrongly)).err();
            let code = refused.map(|refused| refused.code());
            assert_eq!(code, Some(Exit::Usage.code()), "{wrongly:?}");
        }
    }

    #[test]
    fn a_portal_is_asked_for_one_cell_by_its_address_and_by_no_session_s_command() {
        let asks = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            asked(&words).expect("a line the portal takes")
        };
        // A folder no portal's door is in.
        let nowhere = || Some(PathBuf::from("/nonesuch/run"));
        let code = |asked: &Asked, carries: &dyn Fn(&str) -> bool, folder| {
            let refused = shown_there(asked, 4242, carries, folder);
            refused
                .expect_err("a portal that isn't there showed it")
                .code()
        };
        let named = asks(&["--to", "4242", "GATE01"]);
        for mark in A_SESSION_S {
            let ran_by = |name: &str| name == mark;
            assert_eq!(
                code(&named, &ran_by, nowhere()),
                Exit::Usage.code(),
                "{mark}"
            );
        }
        // No cell, a cell by its name's words, and what is no address.
        for words in [
            &["--to", "4242"][..],
            &["--to", "4242", "gate", "room"],
            &["--to", "4242", "../4242"],
        ] {
            let wrongly = code(&asks(words), &|_| false, nowhere());
            assert_eq!(wrongly, Exit::Usage.code(), "{words:?}");
        }
        // His own line, where no portal of that process has a door.
        let relative = Some(PathBuf::from("run"));
        for folder in [nowhere(), None, relative] {
            let gone = code(&named, &|_| false, folder.clone());
            assert_eq!(gone, Exit::Unavailable.code(), "{folder:?}");
        }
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
