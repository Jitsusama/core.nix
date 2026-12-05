//! portal [--realm REALM] [--socket PATH] CELL...
//!
//! Opens one cell of the mycelium in this terminal: the cell's own
//! terminal the full width, and one line under it (lib.rs says what the
//! window is). CELL is a cell's address, or words only its name holds.
//! The node is asked which cell that is and what joins it, over its
//! socket, and watched for as long as the window is open, so the line's
//! counts are the node's own and nothing is polled.
//!
//! It ends when Joel closes it, with `:q` or `ZZ` once Shift+Escape has
//! stopped the typing into the cell, or when the join ends by itself, as
//! it does when the cell's session ends. Closing it leaves the cell
//! running: its holder keeps it.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc;

use portal::cells;
use portal::node::{self, Named};
use portal::theme::Theme;
use portal::window::{self, Ended, Opens, Told};
use terminal_kit::{Context, Exit, Failure, Help, flags, ink};

/// The options it takes, beside the ones every command does.
const OPTIONS: [&str; 2] = ["--realm", "--socket"];

/// What `portal --help` says.
fn help() -> Help {
    Help::new("portal", "opens one cell of the mycelium in this terminal")
        .example("portal U30BT9", "the cell of that address")
        .example(
            "portal gate room",
            "the one cell whose name holds both words",
        )
        .argument(
            "<cell>...",
            "a cell's address, or words only its name holds",
        )
        .option(
            "--realm REALM",
            "the realm whose node is asked, or MYCELIUM_REALM's",
        )
        .option(
            "--socket PATH",
            "the node's socket, if not where the realm's goes",
        )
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
        .exit(Exit::Config, "nothing says which realm's node to ask")
}

/// What the line asks for.
struct Asked {
    cell: String,
    named: Named,
}

/// The cell and the node the line names.
///
/// # Errors
///
/// Asked wrongly, 64, for an option it doesn't take, one with no value,
/// or no cell at all.
fn asked(args: &[String]) -> Result<Asked, Failure> {
    let mut words = Vec::new();
    let (mut realm, mut socket) = (None, None);
    let mut args = args.iter();
    let valued = |option: &str, value: Option<&String>| {
        value.cloned().ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{option} takes a value")).try_this("portal --help")
        })
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--realm" => realm = Some(valued(arg, args.next())?),
            "--socket" => socket = Some(valued(arg, args.next())?),
            "--" => words.extend(args.by_ref().cloned()),
            option if option.starts_with('-') && option.len() > 1 => {
                return Err(flags::no_option("portal", option, &OPTIONS));
            }
            _ => words.push(arg.clone()),
        }
    }
    if words.is_empty() {
        return Err(Failure::new(Exit::Usage, "portal takes a cell to open")
            .because("it opens one cell, named by its address or by words of its name")
            .try_this("mycelium cells"));
    }
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    Ok(Asked {
        cell: words.join(" "),
        named: Named {
            socket,
            realm: realm.or_else(|| std::env::var("MYCELIUM_REALM").ok()),
            runtime: folder("AGENTS_RUNTIME_DIR").or_else(|| folder("XDG_RUNTIME_DIR")),
            state: folder("XDG_STATE_HOME")
                .or_else(|| folder("HOME").map(|home| home.join(".local/state"))),
        },
    })
}

/// Opens the window on the cell asked for, and holds it until it ends.
fn open(context: &Context) -> Result<(), Failure> {
    let asked = asked(&context.args)?;
    if !(context.environment.stdin && context.environment.stdout) {
        return Err(Failure::new(Exit::Usage, "portal draws on a terminal")
            .because("its window is the terminal it's typed in, and this isn't one")
            .try_this("mycelium cells"));
    }
    let node = asked.named.node()?;
    let (tell, told) = mpsc::channel();
    let watch = tell.clone();
    let held = node::cells(&node, move |heard| {
        // A window that has closed hears nothing more.
        let _ = watch.send(Told::Node(heard));
    })?;
    let cell = cells::found(&held, &asked.cell)?;
    let session = node::session(&node, &cell.session)?;
    let words = cells::joining(&session, node.realm.as_deref(), &cell)?;
    let address = cell.address.clone();
    let opens = Opens {
        cell,
        words,
        held,
        theme: Theme::read(ink::theme(&context.environment).as_ref(), &context.out),
    };
    let ended = window::run(opens, &tell, &told).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("the window on {address} couldn't be held"),
        )
        .because(why.to_string())
    })?;
    match ended {
        // A pi host that lets its conversation go back to plain pi ends
        // the join with 3, which is no failure of anyone's.
        Ended::Left | Ended::Went(None | Some(0 | 3)) => Ok(()),
        Ended::Went(Some(69)) => Err(Failure::new(
            Exit::Unavailable,
            format!("{address}'s machine stopped answering"),
        )
        .because("what holds its session there has gone, or can't be reached")
        .try_this("mycelium health")),
        Ended::Went(Some(code)) => Err(Failure::new(
            Exit::Failed,
            format!("the join to {address} ended with {code}"),
        )
        .try_this(format!("mycelium cells {address}"))),
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), open)
}
