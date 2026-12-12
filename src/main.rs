//! The `mycelium` command: the node, the far end of a link, and a few
//! requests of a running node's socket for looking into it by hand. Pi and
//! Quickshell read the socket themselves; nothing here is how a person uses
//! the network.

// Everything said here goes through `tell!` or a written line, so a reader
// that left ends a command quietly or as a failure, never a panic.
#![deny(clippy::print_stderr, clippy::print_stdout)]

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use clap::{CommandFactory as _, Parser, Subcommand};
use mycelium::awake::Awake;
use mycelium::builders::{self, Builder};
use mycelium::carry::easing::Eases;
use mycelium::carry::settle::Settles;
use mycelium::carry::through::Through;
use mycelium::client::Client;
use mycelium::flow::Flows;
use mycelium::group::{Group, Pattern};
use mycelium::guarded::Guarded;
use mycelium::hold::environment::ServiceManager;
use mycelium::hold::journal::{Broke, SystemJournal};
use mycelium::hold::start::{Scope, Starter, login_shell};
use mycelium::lend::lender::{LENDS_DRAIN_WITHIN, Lender};
use mycelium::link::dial::{Connection, Dial as _, Held, KEYS_MOST, Program, Ssh, Way};
use mycelium::link::discovery::{Filed, READ_EVERY, SshFile};
use mycelium::link::membership::{
    FromAWay, HeldOff, Holding, KeepsCopies, Membership, PassedOnBy, Proven, Realm, names_a_passer,
};
use mycelium::link::refused::Refusals;
use mycelium::link::share_pace;
use mycelium::node::entries_bounds::{self, QUIET_EVERY};
use mycelium::placement::{Need, Work};
use mycelium::record::Intent;
use mycelium::share::exchange::Places;
use mycelium::share::reached::{self, Reached};
use mycelium::ssh::Asked as KeyAsked;
use mycelium::ssh::shaped_as_a_holds_id;
use mycelium::store::Store as _;
use mycelium::store::folders::Folders;
use mycelium::web::Said;
use mycelium::wire::{
    Answer, Draft, Entered, Entries, NO_SUCH_ASK, Ran, Reply, Request, Response, RoomsAct, Run,
    Sprout, Start, StartsAct, title_refused,
};
use mycelium::{carry, hold, hosted_attach, install, link, node, place, rejoin, served};
use terminal_kit::{Colour, Environment, Exit, Failure, Ink, Pen, Room};

/// What `mycelium starts` is asked to do.
#[derive(Clone, Copy, clap::ValueEnum)]
enum StartsAsked {
    /// Refuse every agent's start till resumed.
    Stop,
    /// Let agents start again, within their limits.
    Resume,
    /// Only say how they stand.
    List,
}

/// What `mycelium rooms` is asked to do.
#[derive(Clone, Copy, clap::ValueEnum)]
enum RoomsAsked {
    /// Name a machine a room.
    Add,
    /// Take a machine out of the rooms.
    Remove,
    /// Only say which machines are rooms.
    List,
}

impl From<RoomsAsked> for RoomsAct {
    fn from(asked: RoomsAsked) -> Self {
        match asked {
            RoomsAsked::Add => Self::Add,
            RoomsAsked::Remove => Self::Remove,
            RoomsAsked::List => Self::List,
        }
    }
}

impl From<StartsAsked> for StartsAct {
    fn from(asked: StartsAsked) -> Self {
        match asked {
            StartsAsked::Stop => Self::Stop,
            StartsAsked::Resume => Self::Resume,
            StartsAsked::List => Self::List,
        }
    }
}

/// Says a line on stderr as `eprintln!` does, but never panics where
/// nobody reads it any more, as a caller's `2>&1 | head` leaves it, so the
/// exit code the command means still reaches its caller. The line goes
/// out in one write, since stderr is unbuffered and `writeln!` writes
/// each piece of its format apart: in a held window, the holder drawing
/// its own line between those pieces split the line in two. Each control
/// and format character in it is escaped, as the words it quotes are
/// often a far machine's or a worker's.
macro_rules! tell {
    ($($said:tt)*) => {
        mycelium::lines::tell(&format!($($said)*))
    };
}

/// The widest a line of any command's help is drawn, so it reads in a
/// narrow pane.
const HELP_WIDTH: usize = 60;

#[derive(Parser)]
#[command(
    version,
    about = "A nimble core for agent networks",
    max_term_width = HELP_WIDTH,
    after_help = "Example:\n  mycelium networks"
)]
struct Command {
    /// The realm: a set of machines that link, with nothing crossing
    /// between realms.
    #[arg(long, env = "MYCELIUM_REALM", hide_env_values = true, global = true)]
    realm: Option<String>,
    /// The node's socket, if not where the realm's goes.
    #[arg(long, global = true)]
    socket: Option<PathBuf>,
    /// The command, which bare `mycelium` leaves out to say what it is
    /// and where its help is.
    /// It is optional rather than clap's `arg_required_else_help`, which
    /// counts a realm set in the environment as an argument given, and a
    /// person's shell most often sets one.
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Runs this machine's node.
    ///
    /// The node links this machine with the others of its realm and
    /// answers every other command here.
    #[command(after_help = "Example:\n  mycelium node --ssh joel@skiff.local")]
    Node(Box<Node>),
    /// Runs this machine's end of a link to another machine.
    ///
    /// Another machine's node starts it over SSH and speaks through
    /// its standard input and output.
    #[command(after_help = "Example:\n  mycelium link")]
    Link {
        #[command(flatten)]
        here: Here,
    },
    /// Runs what another machine's link key asks of this one.
    ///
    /// Its pinned `authorized_keys` line runs this: a link, whose far
    /// end must be that machine, or an attach; anything else is refused
    /// and kept in `refused-keys.jsonl` in mycelium's folder.
    ///
    /// A line written from a way another machine passed on, rather
    /// than by a hand, says so by setting `MYCELIUM_FROM_A_WAY` in
    /// what it runs, to any word or to none: its link is asked
    /// nothing of how that machine's take went, and that machine is
    /// never taken as the one that made this, since the key is
    /// pinned by the word of whichever machine passed the way on.
    ///
    /// A line for a machine that keeps copies of the quests shared
    /// with it says so with `--keeps-copies`, which is read of no
    /// line that says a way.
    #[command(after_help = "Example:\n  mycelium ssh --acts")]
    Ssh {
        #[command(flatten)]
        here: Here,
        /// The machine whose key this is.
        #[arg(
            long,
            required_unless_present_any = ["acts", "runs"],
            conflicts_with_all = ["acts", "runs"]
        )]
        from: Option<String>,
        /// Says the machine whose key this is keeps copies of the
        /// quests shared with it.
        #[arg(long, requires = "from")]
        keeps_copies: bool,
        /// Lists each kind of act a key so pinned reaches here, a line
        /// each: the asks it may make, the kinds of frame its link may
        /// carry and the kinds of word of a quest shared over it, but not
        /// what each carries.
        #[arg(long)]
        acts: bool,
        /// Prints the build this program runs as, its path whole, and
        /// does nothing else: what a link's far end asks of the
        /// `mycelium` its search path names, before it ends for
        /// another build installed in its place.
        #[arg(long, conflicts_with = "acts")]
        runs: bool,
    },
    /// Shares a quest with every machine this one links with.
    ///
    /// Its record is kept the same on each and written on any, with the
    /// folders of its scratch named, and its handover whenever it is
    /// there. A machine that held its own copy of either moves it aside
    /// first. A worker given the quest only to read, as `--to` gives
    /// it unless it was given to write, is sent none of its scratch
    /// unasked and no attachment over 256 KiB, unless `--attachments`
    /// gave it those. With `--to` and `--wait`, it returns once that
    /// machine holds it, printing a JSON line, `{"quest", "machine", "held", ...}`.
    #[command(
        after_help = "Example:\n  mycelium share QEST-20261112-HARBOR --scratch notes \
                            --to skiff --wait"
    )]
    Share(Sharing),
    /// Stops sharing a quest at once, with no node restart.
    ///
    /// With `--from`, that machine is given it no more; alone, it is
    /// shared with no machine. Each file a machine asks is judged as it
    /// asks, so a crossing already begun stops at its next piece, and
    /// nothing is deleted anywhere. Sharing it again starts it again.
    /// Prints a JSON line, `{"quest", "stopped", "from"}`.
    #[command(after_help = "Example:\n  mycelium unshare QEST-20261112-HARBOR --from skiff")]
    Unshare(Unsharing),
    /// Carries a quest and its sessions to another machine.
    ///
    /// Each of its sessions here carries its work into the quest's
    /// handover and ends, `pi-carry` takes the rest, the quest is shared
    /// with its handover, and each session starts again there, held, once
    /// `pi-carry arrive` has its trees. Prints a JSON line for each step,
    /// `{"step", "state", "said"}`, and last where each session went.
    /// Typed on the machine `--to` names, with no `--why`, it runs no
    /// step here: it asks this machine's node to have the quest carried
    /// back from the one machine its sessions run on, as a launcher's
    /// carry does, which only the person's own login may ask.
    /// With `--why`, the quest's orchestrator orders it, and each session
    /// arrives as carried by it for that reason; one that refuses stops
    /// the carry with its own. With `--itself` too, the session asking
    /// carries only itself, arriving as carried by itself, and the
    /// quest's other sessions stay.
    #[command(
        after_help = "Example:\n  mycelium carry QEST-20261112-HARBOR --to tern --itself --why memory"
    )]
    Carry {
        #[command(flatten)]
        here: Here,
        /// The quest's id, such as `QEST-20261112-HARBOR`.
        quest: String,
        /// The machine it goes to, by name.
        #[arg(long)]
        to: String,
        /// Why its orchestrator orders it, which only the orchestrator's
        /// own session may; with `--itself`, why the session carries
        /// itself.
        #[arg(long, value_parser = reason)]
        why: Option<String>,
        /// Carries only the session asking, as its own pi names it in
        /// `PI_SESSION_ID`, which the node proves by its process; the
        /// quest's other sessions stay, and it arrives as carried by
        /// itself for `--why`.
        #[arg(long, requires = "why")]
        itself: bool,
    },
    /// Prints every session the node knows of.
    ///
    /// Each is a JSON line, as the node holds it.
    #[command(after_help = "Example:\n  mycelium sessions")]
    Sessions(Lines),
    /// Prints the sessions rooms told of on rooms beside them.
    ///
    /// One JSON line, as the node answers it: each session a room this
    /// node links told it of, living on a room that room links itself
    /// and this node doesn't, with the room that told of it as
    /// `toldBy`. None is among `mycelium sessions`, and nothing is
    /// sent, started or carried by one: they are for a list alone.
    #[command(after_help = "Example:\n  mycelium shown")]
    Shown(Lines),
    /// Prints what this node has on each machine it links.
    ///
    /// One JSON line, as the node answers it: `says` is the whole in
    /// a sentence, `weighs` names what the node weighed, and `linked`
    /// names each machine this node links itself with what it has
    /// there: how many `sessions` it holds on it, how many `parked`
    /// ones that stand though they ended, and `lasting` where it is
    /// no worker of this node's. A machine with none of these is not
    /// yet one with nothing: a shared quest, a lend, a start or a
    /// carry on its way, a waiting line and what it tells of rooms
    /// beside it are not weighed. Read it once the node has been up
    /// some minutes: a link says its machine before its sessions.
    /// Nothing is ended or dialled by asking. A node started before
    /// it took this word refuses it, an answer that names nothing it
    /// weighed is not printed, and one that weighs more than this
    /// build reads is not printed short: each fails, saying why.
    #[command(after_help = "Example:\n  mycelium business")]
    Business(Lines),
    /// Prints which links this node would let rest, and why not.
    ///
    /// One JSON line, as the node answers it: `says` is the whole in
    /// a sentence, `weighs` names what the node weighed, and
    /// `machines` names each machine this node links itself with
    /// what `keeps` its link: a session there, a program its node
    /// holds, a heavy run in hand or no word of its runs, a leaving
    /// it declares, a session it tells of, a start on its way, a run
    /// handed on, a carry in hand, its own word gone old, no room
    /// beside it naming it as one its own link stands with
    /// (`named_by` counts those), or its place among the few kept as
    /// ground. A machine said with `rests` is one whose link would
    /// rest by what was weighed; more is to be weighed before any
    /// does, which `says` names. Nothing is rested or dialled by
    /// asking. A node started before it took this word refuses it,
    /// an answer that names nothing it weighed is not printed, one
    /// that weighs more than this build reads is not printed short,
    /// and neither is one that weighs less than this build does:
    /// each fails, saying why.
    #[command(after_help = "Example:\n  mycelium rests")]
    Rests(Lines),
    /// Prints the questions and holds the mesh waits on.
    ///
    /// Each question of the last two hours still waiting on a peer it
    /// was put to, and each hold still standing, oldest first: who asks
    /// whom and how long it has waited, or who holds whom and until
    /// when, its id, and how it opens. `-o json` prints each whole, a
    /// JSON line as the node holds it.
    #[command(after_help = "Example:\n  mycelium unanswered")]
    Unanswered(Output),
    /// Prints what you said to sessions through this machine.
    ///
    /// Oldest first, with when each was taken up and answered, a JSON
    /// line each, as the node holds it.
    #[command(after_help = "Example:\n  mycelium said")]
    Said(Lines),
    /// Shows the teams and how their sessions stand, or steers them.
    ///
    /// Bare, it shows every team, nested as they are, with how many of
    /// its sessions need you, are stuck, move or wait, those needing you
    /// first, each by its short name; named by that or any part of its
    /// title, one team's sessions and where it meets the others.
    ///
    /// Its acts steer the swarm as its person: `say` words to a team,
    /// which its lead hears, or to one session, read once its turn ends,
    /// or into that turn when the words begin `now`; `pause` every
    /// session of a team and the teams within it, or one session, so each
    /// finishes its turn and waits; and `resume` them.
    #[command(after_help = "Example:\n  mycelium swarm say grow ship it")]
    Swarm {
        /// The team, by its short name or any words of its title, such as
        /// `tide pool`, a leading `team` left out; or an act and its team,
        /// as `say harbour ship it`, `say harbour now stop that`,
        /// `pause harbour`, or the team's words first, as
        /// `tide pool say ship it`.
        words: Vec<String>,
        #[command(flatten)]
        output: Output,
        /// Prints each team as it's typed, a line each, for a shell to
        /// complete.
        #[arg(long, hide = true)]
        names: bool,
    },
    /// Draws the networks as a tree, or one network.
    ///
    /// Draws every network as a tree under its shape: orchestrations,
    /// projects, repositories, groups and machines, each with how its
    /// sessions stand. Named by its short name, its name or words of its
    /// title, one network is drawn with its cells. `network` is the same.
    #[command(alias = "network", after_help = "Example:\n  mycelium networks grow")]
    Networks(NetworksAsked),
    /// Lists the cells, or says what one is.
    ///
    /// Lists every cell: the sessions, worst first, then the machines.
    /// Named by its name or words of its title, a session is said with
    /// the networks it joined, and a machine as `machines NAME` says it.
    /// `cell` is the same.
    #[command(alias = "cell", after_help = "Example:\n  mycelium cells HARBOR")]
    Cells(CellsAsked),
    /// Says what each cell is for: its forage.
    ///
    /// Each cell working on a quest, by its address, with its purpose, the
    /// first sentence of its quest's Summary, and each of its documents:
    /// kind, stage, how many steps are ticked, and title. Those that wait
    /// on you come first. In a terminal each purpose takes two lines at
    /// most, closed documents are counted, and each row is cut to fit.
    /// Named by its address or its quest's id, one cell's forage, with
    /// its purpose as far as its node read it and every document. Into a
    /// pipe, as `watch` and `less` read it, nothing more is cut.
    #[command(after_help = "Example:\n  mycelium forage HARBOR")]
    Forage(ForageAsked),
    /// Reads the quests this machine's node holds: its hyphae.
    ///
    /// `list` says each quest the node holds, a row each: its id,
    /// status, priority and title, on a room a page at a time, with
    /// how many more there are and how to ask on. `show` says one quest's
    /// record and each document it names with its size, and, named a
    /// document as the record names it, prints that document whole. A
    /// document its node keeps isn't read, and why is said: its quest
    /// is marked to keep its documents home, it holds something shaped
    /// like a token, or it is longer than an answer may be. Each reads
    /// what the node answers, never a store, and on a room asks the
    /// worker socket its node named. `-o json` prints the node's
    /// answer in one line, each field as it gave it, a kept document
    /// among them and no failure.
    #[command(
        alias = "hypha",
        after_help = "Example:\n  mycelium hyphae show QEST-20261116-KESTRL README.md"
    )]
    Hyphae(HyphaeAsked),
    /// Says how a receptor stands, as the receptor.
    ///
    /// A receptor senses one outside source, intake only, and says how it
    /// stands in a file the node serves: counts and times alone, never what
    /// it read. GitHub and Slack may also name the changes asking the
    /// person's review, as `owner/name#N`, and calls the events whose summary is
    /// written, by id alone, in a second file the node reads and never
    /// serves. When the node started with a stimuli table naming that
    /// source, it tells each name, while the receptor isn't off, to the
    /// live sessions on this machine whose quest, of the node's realm,
    /// claims it and lists them. A name refused refuses the whole say.
    /// `mycelium cells` lists each receptor beside the sessions.
    #[command(
        alias = "receptor",
        after_help = "Example:\n  mycelium receptors say slack --state quiet \\\n    --every 300 --pid 4242"
    )]
    Receptors(ReceptorsAsked),
    /// Prints what a cell is told of what it senses.
    ///
    /// A JSON line for each sense of the cell: the sense as it was
    /// said, whether it is taken, refused or ended, the count it last
    /// moved at as `seq`, and for each unit it was told of, what moved
    /// and what the unit holds now. `--after` leaves out those that
    /// haven't moved since a count read before, and `--wait` waits for
    /// one to move, so a cell that waits needn't ask again and again.
    /// Answered to the session that is that cell, and to the person's
    /// own login, which reads any cell's of its machine: any other
    /// asker ends 77, as one asking where no node answers, or a node
    /// too old to, ends 69. A session on a room asks the worker
    /// socket it is told, which answers the lane the node holds as
    /// that cell; a node not started to answer there ends 69.
    #[command(after_help = "Example:\n  mycelium sensed --cell 5GV2AH --after 12")]
    Sensed(SensedAsked),
    /// Prints how the realm's network stands, for a daily read.
    ///
    /// One JSON line says each link, `up` or `unreachable`, with how many
    /// times it dropped in the last day and, while down, for how many
    /// seconds since it last stood (`downFor`, null if it never did);
    /// each machine's sessions by how they stand; how many presences
    /// still say they run with their process gone; and the node's
    /// slowest answer to this read, in whole seconds. Exits 0 whenever
    /// the node could be read, and within 10 seconds. A session on a
    /// room asks the worker socket it is told, and its line says only
    /// what that node answers: `kept` is false, each link is `up`,
    /// `stopped` or `down`, and no drops or time down are said.
    #[command(after_help = "Example:\n  mycelium health")]
    Health {
        #[command(flatten)]
        here: Here,
        #[command(flatten)]
        lines: Lines,
    },
    /// Holds another machine's link off this one for a while.
    ///
    /// For up to 30 minutes this machine refuses the named machine's
    /// hello, in words saying until when, and ends a link with it
    /// that stands, whichever end dialled, within two seconds. The
    /// hold ends by itself at its time,
    /// through any restart. Said again, it says the time that stood
    /// and sets the new one from now. With `--end` or `--minutes 0`
    /// it is lifted. This machine's own sessions and its links with
    /// every other machine are untouched. Only an account that may
    /// write the node's own folder can say it.
    #[command(
        name = "hold-off",
        after_help = "Example:\n  mycelium hold-off osprey --minutes 10"
    )]
    HoldOff {
        #[command(flatten)]
        here: Here,
        /// The machine to hold off, as it names itself.
        #[arg(value_name = "MACHINE")]
        far: String,
        /// For how many minutes from now, 30 at most; 0 lifts it.
        #[arg(long, required_unless_present = "end", conflicts_with = "end")]
        minutes: Option<u32>,
        /// Holds it off no longer.
        #[arg(long)]
        end: bool,
    },
    /// Prints how evenly the realm's machines carry its work.
    ///
    /// Says each machine's load, the largest of the memory it uses, the
    /// share of its processors it spends and how long its work stalls,
    /// whether it is over or has room, its busy and idle sessions, how far
    /// the loads spread, and what is wrong, each in a sentence saying what
    /// follows: a machine over while another has room, one resource spent
    /// while the other idles, loads spread too far, or facts too old to
    /// place by; and, where any costs money, what those carry between
    /// them: how many take work, their cores and how many are busy, and
    /// their sessions. With `-o json`, the same as one JSON line. With
    /// `--follow`, again each minute, each saying the flags seen in most
    /// of the last ten, each kept as a JSON line in the state folder's
    /// `balance`, one file a day, and the latest kept whole in its
    /// `now.json`; a line kept says too, in its `pack`, whether those
    /// that cost money could do with one fewer or want one more, and
    /// what its watch holds of that over the last ten readings. With
    /// `--hours`,
    /// what the machines that cost money
    /// carried over that many hours, from the lines kept: the mean of
    /// what each said, the share of their cores busy, and the reading
    /// with the most busy; it asks no node, and fails where no line of
    /// those hours says it. The lines are this machine's: only one that
    /// runs `--follow` keeps any.
    #[command(after_help = "Example:\n  mycelium balance --follow")]
    Balance(BalanceAsked),
    /// Keeps new work off the machine the pack would do without.
    ///
    /// Reads the latest reading `balance --follow` kept on this
    /// machine. Where its watch holds one fewer of a machine, in a
    /// reading no more than two minutes old, and a cordon there would
    /// bite, it names that machine in the file given, for a node to
    /// read, and writes it again each pass; else it lifts what the file
    /// names. It moves no session and stops no machine. A cordon bites
    /// for cloud work where the machine carries the newest kit the node
    /// heard and another with room carries it too, and for runs where
    /// another with room has a core free. At most one machine is
    /// cordoned in ten minutes. Each pass prints what it decided and
    /// why as a JSON line. With `--follow`, again each minute.
    #[command(after_help = "Example:\n  mycelium pack --cordon cordon.json --follow")]
    Pack(PackAsked),
    /// Says how well this node placed work, judged in hindsight.
    ///
    /// Reads the placements this node kept and the balance kept each
    /// minute, and says which placements its machine regretted a minute
    /// on, carrying more than another with room, and which herded onto
    /// one machine while another had more headroom, as a JSON line.
    ///
    /// With `--replay`, places each kept start again under the weights in
    /// a JSON file, any left out taking the starting ones, and says which
    /// it would have placed elsewhere and hindsight on both, and which other
    /// kept answers, asks of where and runs, it would have given elsewhere.
    #[command(after_help = "Example:\n  mycelium placements --hours 72 --replay weights.json")]
    Placements(PlacementsAsked),
    /// Says how long carries, resumes and forks took, step by step.
    ///
    /// Reads the timings this machine kept, a line for each act finished
    /// here, and says for each act how many there were, how many failed,
    /// how long they took at the middle, the ninetieth and the worst, the
    /// same for each of their steps, and the slowest, as a JSON line.
    #[command(after_help = "Example:\n  mycelium timings --hours 24")]
    Timings(TimingsAsked),
    /// Speaks in a quest's web of murmurs and ties.
    ///
    /// A web is what a quest's sessions on every machine share: this says
    /// into it, or folds it into what it says now.
    #[command(after_help = "Example:\n  mycelium web QEST-20261112-HARBOR say look at the tide")]
    Web(WebAsked),
    /// Says what each machine of the realm is, or what one is.
    ///
    /// Bare, it prints every machine, this one first, then the builders
    /// this machine sends Nix builds to; given its name, one machine or
    /// builder. To a terminal it is drawn for a person, a row each with
    /// what is worth a look beneath; anywhere else it prints the node's
    /// JSON lines, as programs read them. `-o` says which either way.
    /// `machine` is the same, and bare prints what this machine is.
    #[command(after_help = "Example:\n  mycelium machines tern")]
    Machines {
        /// The machine or builder, such as `tern`.
        name: Option<String>,
        /// How to print it: text, or JSON lines; drawn as text only to a
        /// terminal, unless this says.
        #[arg(short = 'o', long = "output", value_enum)]
        format: Option<Format>,
    },
    /// `machines`, as it was spelt before, when bare it printed this
    /// machine.
    #[command(hide = true)]
    Machine {
        /// The machine, if not this one.
        name: Option<String>,
    },
    /// Prints the machines the node's providers could make.
    ///
    /// Each shape of machine a provider offers, and why any provider
    /// couldn't say.
    #[command(after_help = "Example:\n  mycelium offers")]
    Offers(Lines),
    /// Says which machine of the realm work should go to.
    ///
    /// Or, where none fits, why not. An agent asking is told where its run
    /// would go, so a machine whose fence runs no command is refused,
    /// though a session it starts may still land there.
    #[command(after_help = "Example:\n  mycelium place --need system=linux")]
    Place {
        #[command(flatten)]
        work: Asked,
        #[command(flatten)]
        lines: Lines,
    },
    /// Asks a machine to update itself.
    ///
    /// It updates to its configuration's main, this machine or one it
    /// links with directly, and this prints how that ended, as its
    /// updater said it.
    #[command(after_help = "Example:\n  mycelium update tern")]
    Update {
        /// The machine, such as `tern`.
        machine: String,
    },
    /// Prints how the take of the build a machine runs went.
    ///
    /// One line of JSON, as the machine's own node kept it: the build
    /// and its commit, when it was taken and when its health passed,
    /// how often its node started on it since, how many sessions it
    /// held before and holds now, and the build it went back from, if
    /// it did. What the machine can't vouch for is null. It changes
    /// nothing. Where the machine or a link refuses, or isn't
    /// reached, this prints nothing and says why as it fails. A
    /// session on a room asks its node's worker socket, which answers
    /// one whose hold reads the realm, as `mycelium machines` is.
    #[command(after_help = "Example:\n  mycelium stood tern")]
    Stood {
        /// The machine, such as `tern`.
        machine: String,
        #[command(flatten)]
        lines: Lines,
    },
    /// Says how sessions stand on this machine, each by its id.
    ///
    /// A line each, as this machine's node can say it: the session
    /// runs here; it is parked here, to be woken; it was carried to
    /// a machine that started it; it ended here for good, and since
    /// when the node has seen that; or it isn't known to have ended,
    /// which is what the node answers of everything it can't know,
    /// another machine's session among them. `-o json` prints the
    /// node's answer, each id with how it `is`. It changes nothing.
    /// A session on a room asks its node's worker socket, and what
    /// runs there in no session names that socket with `--socket`.
    #[command(after_help = "Example:\n  mycelium stands 0199b7e4-5d6f-7a3c-9e21-4f0c8d2a6b1e")]
    Stands {
        /// Each session's id, 256 at most
        #[arg(required = true)]
        sessions: Vec<String>,
        #[command(flatten)]
        output: Output,
    },
    /// Says which trees cut for sessions are still claimed.
    ///
    /// It reads each claim in FOLDER, a file of JSON a harness
    /// keeps of a tree it cut, naming the tree's `path` and the
    /// `sessions` it was cut for, and asks the node at `--socket`
    /// how each of those stands here. A line each: the tree is
    /// kept, may go, or is neither, and why; then the count of
    /// each. A tree
    /// may go only where every session that claims it ended here
    /// for good longer ago than the grace, by rules this takes;
    /// one that runs, is parked, was carried away or isn't known
    /// to have ended keeps it, as does a claim that can't be read,
    /// and a tree one claim keeps is kept for every claim of it
    /// by that path, of a tree within it and of one around it.
    /// It removes nothing. The rules it takes are `own`, `seen`
    /// and `leaving`, as a node says of a session it saw running,
    /// each look since taking what it saw of its leaving. An end
    /// by `own` alone, or by `own` then `seen`, frees no tree: an
    /// older node, or one that didn't watch the session, could
    /// note a session carried away as ended here, and every such
    /// end reads so while the node keeps it. Its tree
    /// is said `lesser`, neither kept nor free, once the grace
    /// is past and nothing else keeps it: the node tells an end
    /// only while no other machine says anything of its session,
    /// and what removes the tree first reads, in its quest's
    /// handover on this machine, that no carry started that
    /// session elsewhere, keeping the tree where that handover
    /// is gone or can't be read, and where git shows work that
    /// clone alone holds; one cleared and made again before the
    /// end was noted shows no such carry, so that reading is no
    /// proof. Such a line names the claims whose sessions are
    /// to be weighed so, by their files in FOLDER: its own or
    /// another's of that tree, of one around it or of one
    /// within it, sixteen at most. They follow `see`, with `and
    /// more` where there are more, and under `-o json` are its
    /// `from`, with `more` true. Where there are more, or a
    /// line of an older build names none, what removes the tree
    /// finds every such claim itself or keeps the tree.
    /// What removes a tree said `free` holds each session's
    /// `by` to those three itself. One
    /// end by the three is still wrong: a session whose leaving
    /// came and went between two looks of its node, unheard of
    /// here since; only `--grace` stands between that and a tree
    /// said free.
    /// `--socket` is always named: the node's own, or on a room
    /// its worker socket, never one this process is only told
    /// of. `-o json` prints each as a JSON line, the sessions as
    /// the node said they stand.
    #[command(after_help = "Example:\n  mycelium claims cut --socket work-worker.sock")]
    Claims {
        /// The folder of claims
        folder: PathBuf,
        /// How long ago an end must be, in hours
        #[arg(
            long,
            value_name = "HOURS",
            default_value_t = mycelium::claims::GRACE_HOURS,
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        grace: u32,
        #[command(flatten)]
        output: Output,
    },
    /// Has a room this machine made stay on the build it runs.
    ///
    /// It lays the mark beside the room's link that has it take no
    /// build a room beside it passes on, or lifts it with `--lift`,
    /// and prints what stands there after; refused or unanswered it
    /// prints nothing and fails, saying why. A room hears this only
    /// from the machine that made it, over a link its key proved; a
    /// build that machine or the room's own socket asks of it is
    /// taken all the same.
    #[command(after_help = "Example:\n  mycelium stays tern --lift")]
    Stays {
        /// The room, such as `tern`.
        machine: String,
        /// Lifts the mark, where this lays it otherwise.
        #[arg(long)]
        lift: bool,
    },
    /// Keeps a stop's record on a room made here, or drops one.
    ///
    /// A stop the person said is read by each session from a folder
    /// on its own machine, and this has a room's node keep a record
    /// there or drop one. It prints one word of how that ended and
    /// ends with a status of its own for each: `kept` or `dropped`
    /// (0), `unreached` (69), `unknown` (75), `refused` (65),
    /// `unasked` (64), `not-its-maker` (77), `no-folder` (78) or
    /// `too-old` (76), with why on one line of stderr. `refused` is
    /// the room's own answer, so the room is in reach; `unasked` is
    /// said on this machine before any link is tried, of a record no
    /// room keeps or an asker that isn't the person. Where this
    /// machine's own node can't be asked it prints no word and fails
    /// as any command does (1). It dials no room and asks none
    /// again: what asks holds the stop and asks again. Only the
    /// person asks it, and a room hears it only from the machine
    /// that made it, over a link its key proved.
    #[command(after_help = "Example:\n  mycelium stops drop tern stop-1")]
    Stops {
        #[command(subcommand)]
        act: StopsAct,
    },
    /// Asks a machine to take a signed build.
    ///
    /// The build is mycelium itself, the harness or pi, named by its store
    /// path, on this machine or one this machine's node dialled. The
    /// machine fetches it from its own cache, and takes it only where a
    /// key its nix trusts signed it and all it needs, and a build of
    /// mycelium only where the one key its node was started with signed
    /// it. This prints how that ended, as the machine's `taken` fact
    /// says it.
    #[command(after_help = "Example:\n  mycelium take tern mycelium \
                      /nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium")]
    Take {
        /// The machine, such as `tern`.
        machine: String,
        /// Which build it is: `mycelium`, `harness` or `pi`. A machine
        /// whose mycelium knows no `pi` is asked none, and says so.
        kind: mycelium::take::Kind,
        /// The build's store path.
        path: PathBuf,
        /// Has the build go onward to these rooms and no others, as
        /// `--onward wren,osprey`: once the machine proves it, its
        /// node asks those of them beside it to take it too, and each
        /// that does asks those beside itself. Said with no rooms it
        /// is refused. Without this the take is of the one machine.
        /// A room asks a room beside it only so, naming it: `take
        /// wren mycelium PATH --onward wren,osprey`.
        #[arg(long, value_name = "ROOMS", num_args = 0..=1, value_delimiter = ',')]
        onward: Option<Vec<String>>,
        /// Has the build go onward to every room in reach of each
        /// room that takes it, whichever they are.
        #[arg(long, conflicts_with = "onward")]
        onward_to_all: bool,
    },
    /// Follows the builds signed for this machine.
    ///
    /// Reads each kind's record of the build every machine should run,
    /// `mycelium.json` and `harness.json` in the folder named, and asks
    /// this machine's own node to take what one names and the machine
    /// lacks, mycelium before the harness. It keeps how each went, asks
    /// a path that ended never again and one that didn't at a gap that
    /// doubles from a minute to a day, and prints what it did as a JSON
    /// line a kind. It ends badly where a record can't be read, or its
    /// node refused a build or didn't answer, which says how this run
    /// went and not where the machine stands. A run that stops part-way
    /// prints the lines it got to first. A timer runs it, started as
    /// its node is.
    #[command(after_help = "Example:\n  mycelium follow --records /run/takes")]
    Follow {
        /// The folder the records are in.
        #[arg(long, value_name = "DIR")]
        records: PathBuf,
        /// Where it keeps how each went, if not in mycelium's own folder.
        #[arg(long, value_name = "DIR")]
        kept: Option<PathBuf>,
    },
    /// Lays the records this machine follows, from a branch.
    ///
    /// Fetches the tip of the branch named from the remote into a
    /// store of its own, and lays each record it holds, `mycelium.json`
    /// and `harness.json`, whole in the folder named, which is the
    /// folder `follow` reads. A record is laid only where `follow`
    /// would read it and it differs from the one laid; with a line
    /// named, one of mycelium only where the commit it names is on
    /// that branch of the same remote as this run fetched it; with
    /// signers named, none from a tip none of them signed. What the
    /// branch lacks, or holds as no record, leaves what is laid. It
    /// prints what it did as a JSON line a kind, and ends badly where
    /// the branch isn't fetched, holds what isn't a record to lay, or
    /// this machine can't lay one. One run at a time: a second waits
    /// two seconds, then ends saying so. A timer runs it, beside the
    /// one that runs `follow`.
    #[command(
        override_usage = "mycelium records [OPTIONS] --from <REMOTE>\n       --branch <NAME> --into <DIR>",
        after_help = "Example:\n  mycelium records --from https://example.org/mycelium.git --branch green-records --line main --into /run/takes"
    )]
    Records {
        /// The remote the branch is fetched from, as git names one.
        #[arg(long, value_name = "REMOTE")]
        from: String,
        /// The branch whose tip holds the records.
        #[arg(long, value_name = "NAME")]
        branch: String,
        /// The branch the builds are made from: a record of mycelium
        /// naming a commit not on it is refused.
        #[arg(long, value_name = "NAME")]
        line: Option<String>,
        /// A file of the signers allowed, as ssh names them: a tip
        /// none of them signed ends the run with nothing laid.
        #[arg(long, value_name = "FILE")]
        signers: Option<PathBuf>,
        /// The folder the records are laid in.
        #[arg(long, value_name = "DIR")]
        into: PathBuf,
    },
    /// Lists recent starts here, or stops or resumes agents' starts.
    ///
    /// Stopping holds till resumed, through a restart. It stops this
    /// machine's node and goes on to each room a link here reaches,
    /// waiting on none: the answer names each as `rooms`, with
    /// each this machine made that no link reaches, and agents may
    /// start sessions still on one that reads `untold` or `asking`
    /// there, or `by-name` where the word said of it by name was a
    /// resume. Where `rooms_short` is beside them, this machine may
    /// have made more rooms than those named: its book of makes was
    /// `book-unread`, `book-slow` or `book-torn`. Only the person
    /// may list, stop or resume, and their own starts are never
    /// stopped.
    ///
    /// With a room made here named after it, the room's node is
    /// asked instead, over the link that reaches it now. It prints
    /// one word of how that ended, alone on a line, and ends with a
    /// status of its own for each: `stopped` or `allowed` (0), how
    /// agents' starts stand on the room after it, with the sessions
    /// its node started lately on the lines after, one each;
    /// `unreached` (69), `unknown` (75), `refused` (65), `unasked`
    /// (64), `not-its-maker` (77) or `too-old` (76), with why on one
    /// line of stderr. `unknown` went unanswered, so the room's
    /// starts may be stopped or not, and is safe asked again;
    /// `unasked` is said on this machine before any link is tried,
    /// of an asker that isn't the person. Where this machine's own
    /// node can't be asked it prints no word and fails as any
    /// command does (1). It dials no room and asks none again. A
    /// room hears it only from the machine that made it, over a
    /// link its key proved.
    #[command(after_help = "Example:\n  mycelium starts stop")]
    Starts {
        /// What to do.
        #[arg(value_enum, default_value = "list")]
        act: StartsAsked,
        /// The room whose starts are asked, such as `tern`; this
        /// machine's own where none is named.
        machine: Option<String>,
        #[command(flatten)]
        lines: Lines,
    },
    /// Lists the rooms agents share, or names or takes out one.
    ///
    /// The node names only a machine its own book holds as made for an
    /// agent: never the person's own, nor one another node made.
    /// Placement trusts a line put in the rooms' list by hand too.
    #[command(after_help = "Example:\n  mycelium rooms add tern")]
    Rooms {
        /// What to do.
        #[arg(value_enum, default_value = "list")]
        act: RoomsAsked,
        /// The machine, such as `tern`, for `add` and `remove`.
        machine: Option<String>,
        #[command(flatten)]
        lines: Lines,
    },
    /// Prints the latest messages on the mesh.
    ///
    /// Each is a JSON line, the newest last.
    #[command(after_help = "Example:\n  mycelium messages quest.* --limit 5")]
    Messages {
        /// Which groups, such as `quest.*`, or as the mesh writes them:
        /// `@4UHC5Q`, `#quest/*`.
        #[arg(default_value = ">", value_parser = Pattern::said)]
        groups: Pattern,
        /// At most this many.
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[command(flatten)]
        lines: Lines,
    },
    /// Sends a message on the mesh, as a session would.
    ///
    /// It goes to every group named, from who `--from` says.
    #[command(
        override_usage = "mycelium send [OPTIONS] --from <FROM> --text <TEXT>\n       <GROUPS>...",
        after_help = "Example:\n  echo merged | mycelium send --from HARBOR --text - peer.kelp01"
    )]
    Send(Sending),
    /// Prints the realms this realm's text may cross into.
    ///
    /// Each is a flow the node was started with.
    #[command(after_help = "Example:\n  mycelium flows")]
    Flows(Lines),
    /// Starts a program, held, on the machine that suits it.
    ///
    /// The node starts it on the machine of the realm placement chooses,
    /// through that person's login shell, and this prints the machine,
    /// its id and the words that attach to it.
    #[command(after_help = "Example:\n  mycelium start --need system=linux -- pi")]
    Start(Starting),
    /// Starts a pi session on a piece of work: a link or words.
    ///
    /// It begins in the work's repository: the folder or place named,
    /// as `places` lists them; else the link's repository checked out
    /// here, in the zone the link points into; else this folder where
    /// it is in one; else with no repository, in a folder of its own,
    /// as `--in none` asks; never a home folder. The session is told to make the
    /// work a quest at the top of the tree and to own all of it. It runs
    /// held, in no window, and this says what opens it in the portal;
    /// the words that join its hold are said only where nothing opens
    /// it, and by `-o json` always, as `attach`. With --join this
    /// terminal becomes its window, and closing that leaves it running.
    /// A link alone is its seed, and words after -- may start with a
    /// dash. A session running as a worker's account, which can't reach
    /// the node's own socket, sprouts through the worker socket instead:
    /// a lane on its own machine below its own hold, in its tree or a
    /// folder within it, or with --on a lane on a room beside its own,
    /// in a tree that room cuts for the zone --in names; strict, or at
    /// the fence level where it begins on a room. A model, a need, a
    /// cell it comes from and a name for its start go with it, counted
    /// toward its own cell whatever cell it names; --join starts it
    /// and joins nothing from there yet.
    #[command(after_help = "Example:\n  mycelium sprout --in ~/src/repo make the launcher faster")]
    Sprout(Sprouting),
    /// Forks a session of this machine into a new one.
    ///
    /// The new session begins with the session's log up to its last
    /// finished turn, in the folder it ran in and loading its quest, in a
    /// fence no looser than its own, and runs held, in no window. Only
    /// the person, or an agent that could reopen the session, forks it.
    /// Words after -- are the new session's first prompt. It answers once
    /// the new session is present, and says how to join it.
    #[command(after_help = "Example:\n  mycelium fork HARBOR -- try the other way")]
    Fork(Forking),
    /// Lists the places work can begin in here.
    ///
    /// Each checkout under ~/src, the trunk's tree of each bare
    /// repository in home, and each zone a checkout's manifest
    /// names, as `sprout --in` takes them by name. A zone not checked
    /// out says the command that checks it out.
    #[command(after_help = "Example:\n  mycelium places -o json")]
    Places {
        #[command(flatten)]
        output: Output,
    },
    /// Runs a command on the machine that suits it, and waits on it.
    ///
    /// The node runs it on the machine of the realm placement chooses,
    /// through that person's login shell, with nothing on its input. What
    /// it writes comes back as it writes it, and this ends with its exit
    /// code, or 255 when it couldn't run. Stopping this stops it.
    ///
    /// A run that needs cores or memory and no machine by name may start
    /// more than once: where it ends 75, as a machine's queue turns away
    /// a run past its cores or its memory, it is asked of the next
    /// machine that says them free, and this ends 75 once none is left.
    /// Name a machine to be asked once. Any run ends 75 too where the
    /// node sends it nowhere only because the cores it needs are taken
    /// now, or the memory it needs is held now. Asked on a machine
    /// lent or paid for, a run stays there unless it needs another
    /// such machine by name, a network only such machines reach, or
    /// `cloud`, which holds it to the paid ones.
    #[command(after_help = "Example:\n  mycelium run --need machine=kestrel -- nix flake check")]
    Run(Running),
    /// Runs an act a machine declares, by its name, and waits on it.
    ///
    /// An act is a fixed command a machine's configuration declares
    /// under a name, for what no account's run may do there, as what
    /// only root may. That machine's node runs the words declared and
    /// no others: nothing said here goes with them, no argument, no
    /// folder, no variable and no input. What it writes comes back as
    /// it writes it, and this ends with its exit code, or 255 when it
    /// couldn't run or its end was never heard, saying which: after
    /// the second it may have run. A name the machine doesn't declare
    /// is refused, saying the names it does.
    ///
    /// One act of a name runs on a machine at a time: a second is
    /// refused, saying who asked the one that runs, and is never
    /// queued. An act is asked once and never again.
    ///
    /// Stopping this stops the words the node ran. What those started
    /// as another account, as root where they reach it, is not the
    /// node's to stop, and runs on to its own end while the name may
    /// be asked again.
    #[command(after_help = "Example:\n  mycelium act wake-watcher --on kestrel")]
    Act(Acted),
    /// Prints the entries of a session's log, as JSON lines.
    ///
    /// The lines of the log the session SESSION writes, as the reader
    /// of the machine that runs it prints them, unchanged: the one
    /// this machine's node was started with, or the one of another
    /// machine, asked over the link that reaches it.
    /// Where an answer ends short, what follows its last line break
    /// is not printed. Only the person's own login is answered. It
    /// ends 75 where the node ended its answer at a bound of its
    /// own, saying the entry it ended after: ask again with --after
    /// and that entry for what follows.
    ///
    /// With --last it prints only that many of the last entries,
    /// and with --before only those written before an entry: a long
    /// log read from its end back, a page at a time. The reader of
    /// the machine that answers is what counts them, and one from
    /// before the words prints the whole. A page out of shape is
    /// refused before any node is asked, in the words a node
    /// refuses it in, and ends 64.
    ///
    /// With --follow it prints each entry as it is written and
    /// doesn't end of itself: where the node ends its answer at a
    /// bound of its own it asks again after the entry the node
    /// named, following still, and what each answer's reader says
    /// first is printed again. It ends well only where the node or
    /// the reader that answered can't follow, having printed what
    /// the log held, or where what it prints to has closed, which
    /// it learns as it prints or as the node says the session
    /// quiet. It ends 75 where the node ended an answer that read
    /// no new entry whole, unless the node said that answer quiet,
    /// no sooner than a node does, and cut no line short: ask again
    /// after the last entry read whole, at a pace of your own and
    /// never at once, and give up where 75 comes again with no
    /// entry between.
    /// Refused or hung up on it fails and asks nothing again. Stop
    /// it by a signal, or by closing what reads it.
    #[command(after_help = "Example:\n  mycelium entries 01a2b3c4 --after 9f8e7d6c --follow")]
    Entries {
        /// The session's id.
        session: String,
        /// The id of the entry to read on from; the whole where none
        /// is named.
        #[arg(long, value_name = "ID")]
        after: Option<String>,
        /// Print each entry as it is written, until stopped.
        #[arg(long)]
        follow: bool,
        /// Print only this many of the last entries, 1 to 2000.
        #[arg(long, value_name = "COUNT")]
        last: Option<u32>,
        /// The id of the entry to print only what was written
        /// before; with --last, and never with --follow or --after.
        #[arg(long, value_name = "ID")]
        before: Option<String>,
        /// Print each entry in the reader's lighter form.
        #[arg(long)]
        lean: bool,
    },
    /// Steers a session by its address, from standard input.
    ///
    /// What is said goes into the steer inbox of the session going by
    /// ADDRESS, on whichever machine it runs. The steer is read from
    /// input, as the harness writes one: `{"text": "..."}`, words for the
    /// session, with `"now": true` to say them in the turn under way, or
    /// an `id` to open a talk whose replies come back. Or it does something,
    /// as its `act`: pause, resume, stop or close; fill, putting its `text`
    /// in the prompt; park, saying when it was asked as `at` and nothing
    /// but who it is `from`; wake, saying nothing; answer, naming its
    /// `want` or `look` and a choice's `value`, or a want's words as
    /// `other`; move, `to` attended, background or pi; or carry, `to` a
    /// machine. An ordered-carry, an orchestrator's, says `why` and may
    /// name sessions going `with` it; the node names who it is `by` from
    /// its own record, and takes it only from the orchestrating session,
    /// on the machine both run on. A self-carry is a session's own, `to`
    /// a machine and saying `why`, taken only from that session.
    #[command(after_help = "Example:\n  echo '{\"text\": \"ship it\"}' | mycelium steer HARBOR")]
    Steer {
        /// The session's address.
        address: String,
    },
    /// Records which quests a session orchestrates.
    ///
    /// Run by an orchestrator's session, from its own process, as it loads
    /// the orchestrating quest HEADS and whenever the quests below it
    /// change; the node proves which session runs it and records the
    /// claim, refusing a quest another session holds. Bare, it prints
    /// what the session claims, changing nothing; `--forget` forgets it,
    /// as the session unloads or concludes.
    ///
    /// `--free QUEST`, from the person's own login, frees a quest from
    /// the session holding it, such as one another session took while its
    /// orchestrator was away.
    #[command(
        after_help = "Example:\n  mycelium orchestrates --heads QEST-20261007-WCJQSG \
                      QEST-20261108-OSPHT4 QEST-20261115-HARBOR"
    )]
    Orchestrates {
        /// The orchestrating quest the session has loaded.
        #[arg(long, conflicts_with_all = ["free", "forget"])]
        heads: Option<String>,
        /// The quests it orchestrates.
        #[arg(conflicts_with_all = ["free", "forget"])]
        quests: Vec<String>,
        /// Forgets what the session claimed.
        #[arg(long, conflicts_with = "free")]
        forget: bool,
        /// A quest to free from whichever session holds it, as the person.
        #[arg(long)]
        free: Option<String>,
    },
    /// Lists the sessions held on this machine, or holds one.
    ///
    /// Bare, it prints every session held here, a JSON line each, or the
    /// one named. `holds add -- PROGRAM` starts a program on a terminal a
    /// holder of its own keeps, so its window can close and `holds ID
    /// attach` take it up again from any terminal, and joins it unless
    /// `--detached`.
    ///
    /// `holds ID again -- PROGRAM` names the command it starts with when
    /// it next starts again, over any its program names as it parks, and
    /// wakes it if it is parked, printing `{"id", "woke"}`; a pi held on
    /// an old conversation is moved onto a newer one this way. `hold` is
    /// the same.
    #[command(alias = "hold", after_help = "Example:\n  mycelium holds add -- pi")]
    Holds(Holds),
    /// Joins a conversation a pi host holds.
    ///
    /// Name it with `--host` and `--session`; closing it only leaves. It
    /// exits 3 when the host lets the conversation go back to plain pi,
    /// as a release does, and 0 on any other leaving. A held session is
    /// joined with `holds ID attach`, which `attach ID` still spells.
    ///
    /// With `--on MACHINE`, either is joined on that machine by the words
    /// after `--`, or SSH to it by its name, run again each time SSH ends
    /// 255 as a dropped link does, after waiting a second, then twice as
    /// long each time up to 30, and saying as each try begins when the
    /// link was lost and which try it is, each such try by the words
    /// this machine's node says join it now, where it says any. It ends
    /// as the join there does, with its code; with 0 once this machine's
    /// node says the session has ended; and with 130 on Ctrl+C. A join
    /// that fails on a session the node still lists running keeps its
    /// window where somebody is at it: Return joins again, Ctrl+C or
    /// Ctrl+D closes it, with 130, and it closes by itself, with the
    /// code its join ended with, once the node says the session ended.
    #[command(
        after_help = "Example:\n  mycelium attach --host work-attended \\\n    --session 01a1d045-d580-7000-8000-000000000000"
    )]
    Attach(Attaching),
    /// `holds`, as it was spelt before.
    #[command(hide = true)]
    Held,
    /// `holds ID again`, as it was spelt before.
    #[command(hide = true)]
    Again {
        /// Its id, as `holds` lists it.
        id: String,
        /// The program and its arguments, after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Holds a program, as `holds add` starts it, in a process of its own.
    #[command(hide = true)]
    Holder {
        #[arg(long)]
        id: String,
        #[arg(long)]
        folder: PathBuf,
        /// Begins it in the folder exactly as the node judged it, whole and
        /// with no link in it, refusing one that leads elsewhere by now.
        #[arg(long)]
        exactly: bool,
        /// Runs each start of it through the person's login shell.
        #[arg(long)]
        login: bool,
        /// The kit whose tools come first on the path the login shell
        /// gives it.
        #[arg(long, requires = "login", value_parser = kit)]
        kit: Option<PathBuf>,
        /// The launcher of the fence each start of it runs within, the
        /// first and every one after a park, as a JSON list of its words.
        #[arg(long, value_parser = within)]
        within: Option<Within>,
        /// Says the session its program resumes has had no terminal
        /// joined since it began, as the node starting it read of the
        /// session's last hold, so its record says no time a last one
        /// left.
        #[arg(long)]
        never_joined: bool,
        /// Says its program draws each key itself, as whoever asks
        /// its start says and the holder reads of no command, so
        /// its first start finds the echo off, as each after does.
        #[arg(long)]
        no_echo: bool,
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Prints which folders of a plain run's path it keeps, then which it
    /// drops, as the run's shell asks before its command runs.
    #[command(hide = true)]
    KeptPath {
        /// The home the run is in.
        #[arg(allow_hyphen_values = true)]
        home: std::ffi::OsString,
        /// The `HOME` the run is given.
        #[arg(allow_hyphen_values = true)]
        given_home: std::ffi::OsString,
        /// The path to judge.
        #[arg(allow_hyphen_values = true)]
        path: std::ffi::OsString,
    },
    /// Borrows model calls from another machine, or lends them.
    ///
    /// A machine borrowing serves pi's model requests and hands each
    /// to its node, which sends it over the link it holds to the
    /// machine lending; PROTOCOL.md says how.
    #[command(
        after_help = "Example:\n  mycelium lend serve --listen \"$PI_PROXY_RELAY/agents.sock\""
    )]
    Lend {
        #[command(subcommand)]
        act: LendAct,
    },
    /// Pushes git work for the machines this one made, signed.
    ///
    /// The machine lending serves it, holding the only key and token;
    /// a machine borrowing pushes unsigned commits through it, over its
    /// lend, and takes back the commits the forge signed.
    #[command(
        after_help = "Example:\n  mycelium forge push --repo mycelium --branch agents/kestrel-fix"
    )]
    Forge {
        #[command(subcommand)]
        act: ForgeAct,
    },
    /// Prints the node's events as they come.
    ///
    /// Each is a JSON line, the latest messages first.
    #[command(after_help = "Example:\n  mycelium watch quest.*")]
    Watch {
        /// Which groups' messages, such as `quest.*`, or as the mesh
        /// writes them: `@4UHC5Q`, `#quest/*`.
        #[arg(default_value = ">", value_parser = Pattern::said)]
        groups: Pattern,
        /// How many of the latest messages come first.
        #[arg(long, default_value_t = 20)]
        recent: usize,
        #[command(flatten)]
        lines: Lines,
    },
}

/// What `mycelium lend` is asked to do.
#[derive(Subcommand)]
enum LendAct {
    /// Serves pi's model requests through this machine's node.
    ///
    /// It listens on `--listen` as a machine's model relay does, so a pi
    /// whose `PI_PROXY_RELAY` names its folder sends there. Each request
    /// goes to the node as a lend, with none of pi's credentials and only
    /// the headers a model's answer turns on, and its answer streams
    /// back as it comes. It holds no key and asks for none.
    #[command(
        after_help = "Example:\n  mycelium lend serve --listen \"$PI_PROXY_RELAY/agents.sock\""
    )]
    Serve {
        /// The socket pi's requests come to, in a folder only this
        /// account may write, made so where it isn't there.
        #[arg(long)]
        listen: PathBuf,
        /// The budget the lender counts these calls against, where it
        /// keeps more than one.
        #[arg(long)]
        budget: Option<String>,
    },
    /// Cuts a machine off from this machine's lend, at once.
    ///
    /// Each lend it asks from now is refused, and each it is being
    /// answered ends within a second; `--all` cuts every machine. It
    /// holds until `lend uncut`.
    #[command(after_help = "Example:\n  mycelium lend cut agents-1")]
    Cut(Cutting),
    /// Lets a machine cut off borrow again; `--all` lets every one.
    #[command(after_help = "Example:\n  mycelium lend uncut agents-1")]
    Uncut(Cutting),
}

/// What `mycelium forge` is asked to do.
#[derive(Subcommand)]
enum ForgeAct {
    /// Serves the forge to the lender, for budgets of kind `forge`.
    ///
    /// The lender carries it each request of such a budget from a
    /// machine it made. Each `--repo` is a clone the forge keeps for
    /// itself. A push is fetched into it, each commit its `origin`
    /// doesn't hold is signed with the key `--key` names, whose private
    /// half only the agent at `--agent` holds, and the signed commits go
    /// to its `origin`, only to a branch starting with a `--branch`,
    /// never forced. It signs nothing else. Each push is a `mycelium-forge:` line on stderr.
    #[command(
        override_usage = "mycelium forge serve [OPTIONS] --listen <LISTEN>\n       --key <KEY> \
                          --agent <AGENT> --repo <NAME=PATH>\n       --branch <PREFIX> \
                          --folder <FOLDER>",
        after_help = "Example:\n  mycelium forge serve --listen forge.sock --key signing.pub \
                          --agent agent.sock --repo mycelium=/srv/forge/mycelium \
                          --branch agents/ --folder /srv/forge/waiting"
    )]
    Serve {
        /// The socket the lender asks, in a folder only this account may
        /// write, made so where it isn't there.
        #[arg(long)]
        listen: PathBuf,
        /// The public half of the key it signs with.
        #[arg(long)]
        key: PathBuf,
        /// The agent holding the key's private half.
        #[arg(long)]
        agent: PathBuf,
        /// A repository it pushes, as `NAME=PATH`, once for each: an
        /// absolute path to a clone of the forge's own.
        #[arg(long = "repo", value_name = "NAME=PATH", required = true)]
        repos: Vec<String>,
        /// The start of a branch a push may name, ending in `/`, once
        /// for each.
        #[arg(long = "branch", value_name = "PREFIX", required = true)]
        branches: Vec<String>,
        /// Where each bundle waits while it is fetched, by an absolute
        /// path.
        #[arg(long)]
        folder: PathBuf,
    },
    /// Pushes `--head` past `--base` to a branch through the forge.
    ///
    /// The forge signs each commit it pushes. It prints each line the
    /// forge answers as it comes, a JSON line, and ends 0 only once the
    /// branch was pushed. The signed commits come back, and `--head`'s
    /// branch moves to them unless it moved while the push went; the files checked out stay as they are.
    #[command(
        override_usage = "mycelium forge push [OPTIONS] --repo <REPO>\n       --branch <BRANCH>",
        after_help = "Example:\n  mycelium forge push --repo mycelium --branch agents/kestrel-fix"
    )]
    Push {
        /// The repository, by the name the forge knows it by.
        #[arg(long)]
        repo: String,
        /// The branch, without `refs/heads/`.
        #[arg(long)]
        branch: String,
        /// What the remote already holds, left out of the bundle.
        #[arg(long, default_value = "origin/HEAD")]
        base: String,
        /// The commit pushed.
        #[arg(long, default_value = "HEAD")]
        head: String,
        /// The budget the lender counts it against.
        #[arg(long, default_value = mycelium::lend::forge::borrow::BUDGET)]
        budget: String,
        /// The cell asking, as this machine says it.
        #[arg(long, env = "PI_MESH_SESSION", hide_env_values = true)]
        cell: Option<String>,
    },
}

/// What `mycelium send` sends, as its flags say it.
#[derive(clap::Args)]
struct Sending {
    /// Who sends it.
    #[arg(long)]
    from: String,
    /// What it asks of those who hear it: hold, question, finding, fyi
    /// or pivot.
    #[arg(long, value_parser = intent)]
    intent: Option<Intent>,
    /// The groups it goes to, such as `peer.4uhc5q`, or as the mesh
    /// writes them: `@4UHC5Q`, `#quest/4uhc5q`.
    #[arg(required = true, value_parser = Group::said)]
    groups: Vec<Group>,
    /// What is said, or `-` to read it from standard input, so it
    /// never sits in a command line every process here can read.
    #[arg(long)]
    text: String,
    /// The realm it is for, by a flow, if not this one.
    #[arg(long = "to-realm")]
    to_realm: Option<String>,
    /// The id of the message it answers.
    #[arg(long)]
    re: Option<String>,
    /// That it only proposes an answer to what --re names, for the
    /// person behind those asked to confirm, so the ask stays open.
    /// It stays in its realm, since a crossing strips it.
    #[arg(long, requires = "re", conflicts_with = "to_realm")]
    proposes: bool,
}

impl Sending {
    /// The draft the node is asked to send, and the text it says, still
    /// to be read where it is `-`.
    fn drafted(self) -> (Draft, String) {
        let draft = Draft {
            from: self.from,
            groups: self.groups,
            intent: self.intent,
            text: String::new(),
            re: self.re,
            realm: self.to_realm,
            proposes: self.proposes,
        };
        (draft, self.text)
    }
}

/// Which machines a cut names.
#[derive(clap::Args)]
struct Cutting {
    /// The machine, by its name on the realm.
    #[arg(required_unless_present = "all", conflicts_with = "all")]
    machine: Option<String>,
    /// Every machine this one lends to.
    #[arg(long)]
    all: bool,
}

impl From<Cutting> for mycelium::lend::lender::Cut {
    fn from(cutting: Cutting) -> Self {
        match cutting.machine {
            Some(machine) => Self::Machine(machine),
            None => Self::All,
        }
    }
}

/// What a node or a link's end needs of this machine.
/// A program to start, as its flags say it.
/// How this machine's node runs: what it links with, and what it serves.
#[derive(clap::Args)]
struct Node {
    #[command(flatten)]
    here: Here,
    /// A machine to keep linked with over SSH, such as
    /// `joel@skiff.local`; given again for each.
    #[arg(long = "ssh")]
    destinations: Vec<String>,
    /// An SSH option for every link, as `-o` takes it.
    #[arg(long = "ssh-option")]
    options: Vec<String>,
    /// The machine that keeps copies of the quests this node shares:
    /// the name it says in its hello, the one `--ssh` destination it
    /// is reached at, and the one file the key it answers SSH with
    /// is read from, as `NAME=DEST=KNOWN_HOSTS`. A far end of that
    /// dial that says hello under another name is refused.
    /// That dial reads no configuration file and says, before all
    /// else, that it proves the key itself and takes none but one in
    /// that file ([`Held`]).
    /// The file is named whole from the root; a node whose word names
    /// none of its `--ssh` destinations, or a file it doesn't take as
    /// its own to read or that names no key, doesn't start.
    /// PROTOCOL.md says what a node does with it.
    #[arg(long = "ssh-keeps-copies", value_name = "NAME=DEST=KNOWN_HOSTS", value_parser = keeper_said)]
    keeps_copies: Option<Keeper>,
    /// The machine that keeps copies of the quests shared with this
    /// machine, where that machine dials this node: the name it says
    /// in its hello, and no more. It is let in under that name by a
    /// line of this node's file of keys that says it keeps copies
    /// and by no other way, and no record of it is kept here. A
    /// node given `--ssh-keeps-copies` too goes by that word alone.
    /// PROTOCOL.md says what a node does with it.
    #[arg(long = "copies-link-in", value_name = "NAME")]
    copies_link_in: Option<String>,
    /// The `mycelium` command on the other machines.
    #[arg(long, default_value = "mycelium")]
    remote_command: String,
    /// A file of more machines to keep linked with over SSH, a
    /// destination a line as `--ssh` takes it, each dialled with the
    /// `--ssh-option`s and `--remote-command` given, read again every 30
    /// seconds as `--vias-file` is, so machines beside each other link
    /// without the node starting again. Given more than once, each file
    /// is read so, in the order given, and may have a writer of its
    /// own: a machine two of them name is dialled for the one given
    /// first, and one not there yet holds up no other.
    #[arg(long)]
    ssh_file: Vec<PathBuf>,
    /// This machine's own way, as a file of one line only root or the
    /// node's account writes: `NAME ADDRESS KIND KEY KIND KEY`, its
    /// name, the address it is dialled at in numbers, the key its
    /// links are let in by and the key its host answers with, each as
    /// SSH writes a key's kind and the key. Read again every 30
    /// seconds. PROTOCOL.md says what a node does with it.
    #[arg(long, value_name = "FILE")]
    way: Option<PathBuf>,
    /// Where the node writes every way it holds, this machine's own
    /// and each it keeps of another, a line each under a line saying
    /// which machine it heard it from and when: what keeps this
    /// machine's links and its let-in keys reads it, and judges each
    /// way itself. Written whole, and again only where the ways
    /// changed.
    #[arg(long, value_name = "FILE")]
    ways: Option<PathBuf>,
    /// How many seconds a link whose way in turned this machine away
    /// waits before it is dialled once more, and again after each such
    /// try is refused. Unnamed, as on a person's machine, a refusal
    /// stands until its record is removed, since each try is a failed
    /// login someone may see. A machine linking only to machines like
    /// it, whose keys are let in as each is made, as rooms do each other,
    /// names it, so a key not let in yet when it first dials isn't kept
    /// out for good.
    #[arg(long, value_name = "SECS")]
    refused_again_after: Option<u64>,
    /// A machine to keep linked with through a provider's program, as
    /// `PROGRAM:PLACE`, such as `moorage-link:sandbox-1`; given again
    /// for each. PROTOCOL.md says what the program is asked.
    #[arg(long = "via", value_parser = Program::parse)]
    programs: Vec<Program>,
    /// What a `--via` machine reaches and refuses, as `PLACE=MARKS`, MARKS
    /// being JSON as a make's line keeps them, such as
    /// `sandbox-1={"reach":["world"]}`; given again for each. It is the
    /// maker's word, which only the person's configuration writes, so a
    /// `--via` machine with none reaches no network only a maker may say.
    /// MARKS may hold `costs` as an offer says them, such as
    /// `"costs":{"hourly":"0.12","currency":"USD"}`, so the
    /// `--makes-within` budget counts the machine from its first link, as
    /// it counts those made; one without counts nothing. A machine listed
    /// only in `--vias-file` takes none.
    #[arg(long = "via-marks", value_parser = mycelium::made::Via::of)]
    via_marks: Vec<(String, mycelium::made::Via)>,
    /// A JSON file holding each realm's budget for the machines it makes,
    /// read again at each make; PROTOCOL.md says its shape. Unnamed, as
    /// where it isn't there, makes are unbounded.
    #[arg(long = "makes-within")]
    makes_within: Option<PathBuf>,
    /// A file of more machines to keep linked with, a `PROGRAM:PLACE`
    /// line each as `--via` takes it, read again every 30 seconds, so a
    /// machine added to it is linked without the node starting again,
    /// and one taken out of it has its link ended once two reads running
    /// don't name it, since one may catch it half written.
    #[arg(long)]
    vias_file: Option<PathBuf>,
    /// A file of taints to give the machines this node links with, a
    /// `MACHINE KEY WHY` line each, WHY optional, read at each placement,
    /// so work that doesn't `--tolerate` KEY never goes to MACHINE. It
    /// only narrows where work goes. It is refused as `--vias-file` is
    /// where it isn't a plain file, another user owns it, or its group
    /// or anyone may write it, and then, as when it can't be read, the
    /// taints held stand, or before any read was taken no work goes to
    /// another machine, and none is made. A taint lifts once two reads
    /// running don't give it, as taking the file away lifts every one
    /// where its folder is held as the file is, unless sticky, so write
    /// it whole by renaming. A machine it names that said
    /// nothing of itself takes no work.
    #[arg(long)]
    vias_taints: Option<PathBuf>,
    /// A file naming the one machine a packer would empty, as
    /// `{"v":1,"at":"<when written, RFC 3339>","cordoned":["MACHINE"]}`,
    /// read each time this node weighs the other machines, so new work
    /// goes to MACHINE only where no other machine takes it, unless the
    /// work `--tolerate`s `cordoned`. It never refuses work a start
    /// places, never has a machine made and never cordons this node's
    /// own machine; a node easing its own machine (`--eases`) carries
    /// no session to MACHINE. An
    /// empty list lifts it. The journal says once why a file cordons
    /// none, and where the machine it names isn't cordoned; PROTOCOL.md
    /// lists each bound. It is no `--vias-taints` file, which it never
    /// changes.
    #[arg(long)]
    cordon: Option<PathBuf>,
    /// A provider's program to ask what machines it could make, by its
    /// path or as found on `PATH`; given again for each. PROTOCOL.md says
    /// what it is asked.
    #[arg(long = "provider")]
    providers: Vec<String>,
    /// A JSON file naming files to serve in the daemon interface, each
    /// as a kind of records; PROTOCOL.md says its shape.
    #[arg(long)]
    serves: Option<PathBuf>,
    /// What this machine's configuration declares of it, as a file only
    /// root writes, such as its path in the Nix store. The node reads it
    /// alone, never the account's own, so an account's link can't widen
    /// how its agents' commands run. Unnamed, the account's is read.
    /// Whatever writes the node's own unit can name another file, or
    /// another program for the node, so this guards nothing against it;
    /// it takes a restart that shows, and the node says at start what it
    /// reads and how its agents run, so the journal shows it too.
    #[arg(long)]
    declared: Option<PathBuf>,
    /// No person works on this machine: the person reaches it only
    /// over a link. The node takes whoever asks it for an agent, a
    /// link's end too, since there it runs as fenced as the agents
    /// beside it and nothing else would tell them from the person.
    /// Given on the node's own command line, as a file could be
    /// rewritten or fail to be read.
    #[arg(long)]
    unattended: bool,
    /// The person's table of which receptors' climbs the node says on
    /// their networks, as a file only root or the Nix store holds; one
    /// any other account could write is refused. Unnamed, or refused,
    /// every source is silent. PROTOCOL.md says its shape.
    #[arg(long)]
    stimuli: Option<PathBuf>,
    /// The person's table of which units of outside sources its cells
    /// may sense, by the fence a cell runs in, as a file only root or
    /// the Nix store holds; one any other account could write is
    /// refused. Unnamed, or refused, no unit is open and no cell senses
    /// anything. PROTOCOL.md says its shape.
    #[arg(long)]
    senses: Option<PathBuf>,
    /// The realm's kit: a folder whose `bin` holds the tools every
    /// machine in it is to have, such as a Nix profile built for the
    /// realm. Each session and run this node starts finds them first on
    /// its path, put there after the person's login profile, and the
    /// machine record names them as `kit`. Unnamed, nothing is put
    /// first and the record says no kit. It goes first for agents too,
    /// so it belongs where none can write, such as the Nix store: one an
    /// account but root could change, or whose tools can't be listed, is
    /// checked as the node starts and put on the path of nothing it
    /// starts, and the node and its record say why.
    #[arg(long, value_parser = kit)]
    kit: Option<PathBuf>,
    /// A realm this realm's text may cross into, one way, where a session
    /// names it; given again for each. PROTOCOL.md says what crosses.
    #[arg(long = "flow-to")]
    flows_to: Vec<String>,
    /// A realm whose text this realm takes, one way; given again for each.
    #[arg(long = "flow-from")]
    flows_from: Vec<String>,
    /// A Nix machines file naming builders this machine sends builds to,
    /// as `NAME=PATH`; each builder is dialled at most every five
    /// minutes to hear it answer. Given again for each.
    #[arg(long = "builders", value_parser = dialled_builders)]
    builders: Vec<builders::File>,
    /// A Nix machines file naming lent builders, as `NAME=PATH`, which
    /// are never dialled, since dialling one may wake what costs to
    /// run. Given again for each.
    #[arg(long = "lent-builders", value_parser = lent_builders)]
    lent_builders: Vec<builders::File>,
    /// Where a lent builder's lender says how it stands, as a path with
    /// `{host}` for the builder's host, such as `/run/{host}/health.json`.
    #[arg(long)]
    lent_health: Option<String>,
    /// The queue's record another account than the node's keeps, as a
    /// room's worker does, read for what this machine's queue would
    /// start now, named whole from the root. A unit says it as
    /// `MYCELIUM_QUEUE_RECORD` in the node's environment, which a build
    /// from before this flag reads past. Told of none, the node looks
    /// for `mycelium/queue.json` in its data home, the folder
    /// `XDG_DATA_HOME` names or `.local/share` under its home, and
    /// reads its own account's only where nothing of that name is
    /// there; a data home not named whole from the root is looked in
    /// for none, which the node says once as it starts.
    #[arg(
        long,
        value_name = "FILE",
        // A path's own reading refuses an empty name, and a unit that
        // names no file starts its node all the same.
        value_parser = clap::builder::TypedValueParser::map(
            clap::builder::OsStringValueParser::new(),
            PathBuf::from
        )
    )]
    queue_record: Option<PathBuf>,
    /// The folder this node keeps the records of the person's stops
    /// in at the word of the machine that made it (`mycelium stops`),
    /// which each session here reads, named whole from the root. A
    /// unit says it as `MYCELIUM_STOPS` in the node's environment,
    /// which a build from before this flag reads past. Told of none,
    /// the node keeps them in `pineapple/stops` in its state home,
    /// the folder `XDG_STATE_HOME` names or `.local/state` under its
    /// home, only where that stands as a folder already, as on a
    /// room made before its unit named one, and makes none; where
    /// none stands it keeps no stop's record and says so when asked.
    #[arg(
        long,
        value_name = "DIR",
        // As the queue's record: a unit that names no folder starts
        // its node all the same.
        value_parser = clap::builder::TypedValueParser::map(
            clap::builder::OsStringValueParser::new(),
            PathBuf::from
        )
    )]
    stops: Option<PathBuf>,
    /// The folder this node keeps the lines of its holds in, a line
    /// for each held session, so they come back after a boot, named
    /// whole from the root. A unit says it as `MYCELIUM_HOLDS_KEPT`
    /// in the node's environment, which a build from before this
    /// flag reads past. It is for a machine whose state a boot may
    /// replace, as a room's is when its image is swapped: name a
    /// folder on a disk that is kept. The node makes that folder,
    /// and none above it, for its account alone, and keeps no line
    /// where it can't, or where the folder there is another
    /// account's or open to others. Told of none, it keeps them in
    /// `comes-back` in its own state.
    #[arg(
        long,
        value_name = "DIR",
        // As the stops folder: a unit that names none starts its
        // node all the same.
        value_parser = clap::builder::TypedValueParser::map(
            clap::builder::OsStringValueParser::new(),
            PathBuf::from
        )
    )]
    holds_kept: Option<PathBuf>,
    #[command(flatten)]
    after_boot: AfterBootAsked,
    /// The socket this machine's own health daemon answers on in the
    /// daemon interface, whose words its machine record carries as
    /// `health`; PROTOCOL.md says what is asked.
    #[arg(long)]
    health_socket: Option<PathBuf>,
    /// A key a build of mycelium this machine takes must be signed by
    /// (`mycelium take`), as nix writes a key it trusts: its name, a
    /// colon and the key. Given again for each key, a build signed by
    /// any one of them is taken, as while one key takes over from
    /// another. A unit that may start a build from before takes gives
    /// one as `MYCELIUM_TAKE_KEY` in the node's environment instead,
    /// which such a build ignores, and any more as the words of
    /// `MYCELIUM_TAKE_KEY_ALSO`, which a build that knows one key
    /// alone ignores; the node then starts itself again without them
    /// there, so nothing it starts is given them. Unnamed every way,
    /// or the first named as nothing there, whatever the rest say,
    /// the node takes no build of mycelium;
    /// nor does one given what is no key among them, which starts all
    /// the same and says so, since a node kept down could be mended
    /// by no take.
    #[arg(long, value_name = "NAME:KEY")]
    take_key: Vec<String>,
    /// That what started this node counted its start on a build of
    /// mycelium on trial, so the node counts none itself. A unit says
    /// so as `MYCELIUM_START_COUNTED` in the node's environment, which
    /// the node takes out of it as it does its key.
    #[arg(long)]
    start_counted: bool,
    /// The build of mycelium this node's unit starts where its link
    /// names none, its own. A node started as an older build its link
    /// names takes the link away and ends, to be started as this one.
    /// A unit says it as `MYCELIUM_OWN_BUILD` in the node's
    /// environment, which the node takes out of it as it does its key.
    /// Unnamed, a build taken is started for as long as its link names
    /// it.
    #[arg(long, value_name = "PATH")]
    own_build: Option<PathBuf>,
    #[command(flatten)]
    easing: EasesAsked,
    #[command(flatten)]
    resting: RestsAsked,
    /// The machine this one borrows model calls from, through the link
    /// it was accepted by, as a worker's image names its maker. Unnamed,
    /// the node refuses every lend asked of it, so a lender's own node
    /// hands on none.
    #[arg(long)]
    lends_from: Option<String>,
    /// The folder a worker writes each token the machine it borrows from
    /// feeds it into, as a file of the token's name readable by the
    /// folder's group, which its set-group bit gives each file, as 2750
    /// sets it; `NAME=DIR` gives the feed NAME a folder of its own, and
    /// may be given for each. Unnamed, what it is fed is written nowhere.
    #[arg(long, value_name = "[NAME=]DIR")]
    feeds_dir: Vec<String>,
    /// The sealed file saying what this machine lends the machines it
    /// made: each by the start of its name, with its budget and how many
    /// requests it may make a day, and each budget's relay, host, paths
    /// and key. Read again at every lend; unnamed, every lend asked of
    /// this machine is refused.
    #[arg(long)]
    lend: Option<PathBuf>,
    /// The sealed file naming the tokens this machine feeds the workers
    /// it lends to beside their lend, each by the name a worker writes it
    /// as, with the command that mints it here, from its program named
    /// whole: `{"forge": {"command": ["/abs/mint", "token"]}}`. A token
    /// is fed only while its own `exp` says it stands, and minted again
    /// two hours before. Fed only beside a lend, so `--lend` too.
    #[arg(long, value_name = "FILE")]
    feeds: Option<PathBuf>,
    /// How many seconds the node's stop waits for the lends in flight
    /// before it cuts them, below its service manager's stop timeout.
    #[arg(long, value_name = "SECS", default_value_t = LENDS_DRAIN_WITHIN.as_secs())]
    lends_drain_within: u64,
    /// Where this machine's sessions, running as the account
    /// `--worker-uid` names, are present and speak on the mesh through
    /// the node, which judges what each says, as a worker machine's do.
    /// Its folder must be the node's account's or the system's alone.
    #[arg(long, requires = "worker_uid")]
    worker_socket: Option<PathBuf>,
    /// The account whose sessions `--worker-socket` answers; a process
    /// of any other is refused.
    #[arg(long, requires = "worker_socket")]
    worker_uid: Option<u32>,
    /// Opens `--worker-socket` to what this machine's cells sense of
    /// outside sources, as a room needs, where nothing but the node
    /// opens the node's own socket. It says the units they want, and
    /// nothing of which cell wants one, to any process of the
    /// worker's account, as a room's reader asks them with
    /// `receptors wants`; takes what that reader found, marked as
    /// that account's word; and says a lane what its own cell was
    /// told. Given only where every session of that account may know
    /// and say them, as on a room; without it the worker socket
    /// refuses each, whatever is said to it.
    #[arg(long, requires = "worker_socket")]
    worker_senses: bool,
    /// The program, by its absolute path, that answers the gates the
    /// workers `--answers-for` names ask of this machine, and the lends
    /// those `--lends-for` names ask: the one start a worker may ask, run
    /// as `PROGRAM answer QUEST COMMIT` or `PROGRAM lend QUEST ID WORKER`.
    #[arg(long, requires = "answers_for")]
    answers_with: Option<PathBuf>,
    /// The file naming, one to a line, the workers whose gates this
    /// machine answers; read again at every ask, so emptying it stops
    /// them all.
    #[arg(long, requires = "answers_with")]
    answers_for: Option<PathBuf>,
    /// The file naming, one to a line, the workers this machine lends a
    /// builder through `--answers-with`; apart from `--answers-for`, so
    /// gating and borrowing are each a right of their own, and read again
    /// at every ask.
    #[arg(long, requires = "answers_for")]
    lends_for: Option<PathBuf>,
    /// The command run once for each secret a session on another machine
    /// asks for, as a JSON list of its words, the program first: the ask
    /// goes on its input, `--from ROOM --session ADDRESS` and the quest
    /// follow its words, and the first line it prints answers the ask.
    #[arg(long, value_name = "JSON", value_parser = words_of)]
    secret_asks_with: Option<Words>,
    /// The command run for each search of what sessions on this machine
    /// wrote, as a JSON list of its words, the program first: the search
    /// goes on its input as one JSON object, and the one line it prints,
    /// ended well, answers it. Unnamed, each session asked of this
    /// machine is answered as unread.
    #[arg(long, value_name = "JSON", value_parser = words_of)]
    recalls_with: Option<Words>,
    /// The command run to say the entries of a session's log on this
    /// machine, as a JSON list of its words, the program first: the
    /// ask goes on its input as one JSON object on one line, and each
    /// line it prints is sent on to the asker. Unnamed, each ask for
    /// the entries of a session this machine runs is refused.
    #[arg(long, value_name = "JSON", value_parser = words_of)]
    entries_with: Option<Words>,
    /// The file this machine's desktop keeps one word in, `here` or
    /// `away`, as the person is at the machine or not. The node says
    /// the word, and when the file was last written, with its machine
    /// to each link, so a seat on a room this machine made can tell
    /// here from away. Read each time the node says its machine, 16
    /// bytes at most; a file that isn't there, isn't a plain file,
    /// can't be read or holds any other word is said as nothing.
    /// Unnamed, nothing is said.
    #[arg(long, value_name = "FILE")]
    here_mark: Option<PathBuf>,
    /// A JSON file saying how fast the links this node keeps together send
    /// quests' files, while the person is at the machine and away, such as
    /// `{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000,
    /// "afterSeconds": 600, "mark": PATH, "seen": PATH, "call": [WORDS]}`,
    /// as `mycelium::link::share_pace` says; read as the node starts,
    /// which ends where there is none, it isn't a plain file of at
    /// most 64 KiB, another user owns it, others may write it, it
    /// isn't such settings or the node couldn't read it, and again
    /// every two seconds as it runs, where such a file leaves the
    /// pace last read. Links
    /// other machines dial in run apart, and go unpaced. Unnamed, shares
    /// go as fast as each link takes them.
    #[arg(long, value_name = "FILE")]
    pace_shares: Option<PathBuf>,
}

/// A command's words, as a flag gives them in JSON.
type Words = Vec<String>;

/// The words of a command, from a JSON list of them, the program first.
fn words_of(said: &str) -> Result<Words, String> {
    let words: Words = serde_json::from_str(said)
        .map_err(|error| format!("a command is a JSON list of its words: {error}"))?;
    if words
        .first()
        .is_none_or(|program| program.trim().is_empty())
    {
        return Err("a command names its program first".to_owned());
    }
    Ok(words)
}

/// What `--ssh-keeps-copies` names: the machine that keeps copies of
/// the quests this node shares.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Keeper {
    /// The name that machine says in its hello.
    name: String,
    /// The `--ssh` destination it is reached at.
    destination: String,
    /// The one file the key it answers SSH with is read from.
    known: PathBuf,
}

/// What a node's start line says of the machine that keeps copies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Copies {
    /// The name it says where this node dials it
    /// (`--ssh-keeps-copies`).
    named: Option<String>,
    /// The name it says where it dials this node
    /// (`--copies-link-in`).
    dials_in: Option<String>,
}

/// What `--ssh-keeps-copies` says, as `NAME=DEST=KNOWN_HOSTS`: the
/// machine's name, the destination and the file its key is read from.
///
/// # Errors
///
/// When it names no machine, or one whose name holds a space, no
/// destination or no file, a file not whole from the root, since SSH
/// would read it from wherever it runs, or one whose name SSH would
/// read as more than a name: an SSH from before 8.7 cuts an option at
/// every `=`.
fn keeper_said(said: &str) -> Result<Keeper, String> {
    let shape = "NAME=DEST=KNOWN_HOSTS, the name the machine says in its hello, one of the \
                 node's --ssh destinations and the one file its key is read from";
    let mut parts = said.splitn(3, '=');
    let (Some(name), Some(keeper), known) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("{shape}: it says no `=`"));
    };
    let Some(known) = known else {
        return Err(format!(
            "{shape}: it says one `=`, so it names no machine ahead of its destination"
        ));
    };
    if name.is_empty() {
        return Err(format!("{shape}: it names no machine"));
    }
    if name.contains(char::is_whitespace) {
        return Err(format!(
            "{shape}: {name:?} holds a space, which no machine's name does"
        ));
    }
    if keeper.is_empty() || known.is_empty() {
        return Err(format!("{shape}: it names no destination, or no file"));
    }
    if !Path::new(known).is_absolute() {
        return Err(format!(
            "{shape}: {known} is not whole from the root, so SSH would read it from \
             wherever it runs"
        ));
    }
    let odd = |letter: char| letter.is_whitespace() || "%$=\"'\\".contains(letter);
    if known.contains(odd) {
        return Err(format!(
            "{shape}: {known} holds a space, `%`, `$`, `=`, a quote or a backslash, which \
             SSH reads as more than a file's name"
        ));
    }
    Ok(Keeper {
        name: name.to_owned(),
        destination: keeper.to_owned(),
        known: PathBuf::from(known),
    })
}

/// Readies this process to run `node`: it may hold as many open files as
/// its limit lets it, and its links send files at the pace it names.
fn process_readied(node: &Node) -> io::Result<()> {
    raise_open_files();
    pace_shares(node.pace_shares.as_deref())
}

/// Has every link of this node send quests' files at the pace `file`
/// says, as it says now and as it comes to say while the node runs, and
/// says so; with no file, as fast as each link takes them.
fn pace_shares(file: Option<&Path>) -> io::Result<()> {
    let Some(file) = file else {
        return Ok(());
    };
    let settings = share_pace::Settings::read(file)?;
    let rates = settings.rates();
    let pace = share_pace::Pace::new(rates, Box::new(settings.presence()));
    if share_pace::give(pace) {
        tell!(
            "mycelium: shares over this node's links go {rates}, as {} says",
            file.display()
        );
        share_pace::read_again(file, settings)?;
    }
    Ok(())
}

/// A machines file of builders to dial, as `--builders` gives it.
fn dialled_builders(said: &str) -> Result<builders::File, String> {
    builders::File::parse(said, false)
}

/// A machines file of lent builders, as `--lent-builders` gives it.
fn lent_builders(said: &str) -> Result<builders::File, String> {
    builders::File::parse(said, true)
}

impl Node {
    /// The queue's record it is told of, if any: a unit that names no
    /// file tells it of none.
    ///
    /// # Errors
    ///
    /// When the file isn't named whole from the root: the node would
    /// read it from whatever folder it was started in, find none there,
    /// and say its room takes none.
    fn queue_record(&self) -> io::Result<Option<PathBuf>> {
        let told = self
            .queue_record
            .as_deref()
            .filter(|file| !file.as_os_str().is_empty());
        match told {
            Some(file) if !file.is_absolute() => Err(asked_wrongly_by(format!(
                "a node is told of its queue's record by a file named whole from the root, \
                 and {} isn't",
                file.display()
            ))),
            told => Ok(told.map(Path::to_path_buf)),
        }
    }

    /// The stops folder it was told of, if any: a unit that names
    /// none tells it of none, and it then keeps the one standing in
    /// its state home ([`mycelium::stop_kept::standing`]).
    ///
    /// # Errors
    ///
    /// When the folder isn't named whole from the root: the node
    /// would keep a stop's record in whatever folder it was started
    /// in, where no session reads it.
    fn stops(&self) -> io::Result<Option<PathBuf>> {
        let told = self
            .stops
            .as_deref()
            .filter(|folder| !folder.as_os_str().is_empty());
        match told {
            Some(folder) if !folder.is_absolute() => Err(asked_wrongly_by(format!(
                "a node is told of its stops folder by one named whole from the root, and \
                 {} isn't",
                folder.display()
            ))),
            told => Ok(told.map(Path::to_path_buf)),
        }
    }

    /// The stops folder it keeps a stop's record in: the one it was
    /// told of ([`Self::stops`]), else the one that stands already
    /// in its state home, and it makes none.
    ///
    /// # Errors
    ///
    /// As [`Self::stops`].
    fn stops_kept(&self) -> io::Result<Option<PathBuf>> {
        Ok(self.stops()?.or_else(mycelium::stop_kept::standing))
    }

    /// The builders it is told of: those its files name and those lent
    /// it, with where the lender's health is said.
    fn builders(&self) -> builders::Given {
        builders::Given {
            files: self
                .builders
                .iter()
                .chain(&self.lent_builders)
                .cloned()
                .collect(),
            lent_health: self.lent_health.clone(),
            ssh: "ssh".to_owned(),
        }
    }

    /// The machines to keep linked with: those it dials, and those its
    /// `--vias-file` and `--ssh-file` name as they are read again.
    fn discovery(&self) -> Filed {
        Filed {
            listed: self.dials(),
            file: self.vias_file.clone(),
            ssh_file: (!self.ssh_file.is_empty()).then(|| SshFile {
                files: self.ssh_file.clone(),
                options: self.options.clone(),
                command: self.remote_command.clone(),
            }),
            every: READ_EVERY,
        }
    }

    /// What it is given to make machines and keep work from them
    /// ([`demand_given`]), and the cordon file `--cordon` names.
    ///
    /// # Errors
    ///
    /// When a `--via-marks` names a place no `--via` dials.
    fn demand(&self) -> io::Result<node::demand::Given> {
        let given = demand_given(
            &self.programs,
            self.via_marks.clone(),
            self.makes_within.clone(),
            self.vias_taints.clone(),
        )?;
        Ok(node::demand::Given {
            cordon: self.cordon.clone(),
            ..given
        })
    }

    /// Holds `--ssh-keeps-copies` to what it says: the destination it
    /// names is one this node dials over SSH itself, and the file it
    /// names is one the node takes as its own to read now, as a links
    /// file is taken, and names a key. The word lets nothing in by
    /// itself, so a node that can't keep it says so and stops, rather
    /// than run on as if none were given and leave whoever wrote it to
    /// find out. `--copies-link-in` is held to a name a record is
    /// kept under, the same way; given beside the other word it is
    /// not taken, which is said, and the node starts: a node that
    /// dials that machine is not also dialled by it.
    ///
    /// # Errors
    ///
    /// When it names none of the `--ssh` destinations or a machine
    /// by a name no record is kept under, which is the start line
    /// asked wrongly, or a file that isn't taken or that holds no
    /// line that could name a key.
    fn keeper_held(&self) -> io::Result<()> {
        if let Some(name) = &self.copies_link_in {
            if let Err(error) = mycelium::store::folders::copies_name(name) {
                return Err(asked_wrongly_by(format!(
                    "--copies-link-in names {name:?} as the machine that keeps copies, which \
                     is no name a machine's record is kept under ({error}), so a link that \
                     says it couldn't be told from another machine's"
                )));
            }
            if let Some(keeper) = &self.keeps_copies {
                // A start line that drops a word says what follows:
                // a name its own dial's word does not hold is linked
                // as any machine's.
                let linked = if keeper.name.eq_ignore_ascii_case(name) {
                    String::new()
                } else {
                    format!(
                        ", so {name}, where it is another machine than this one, is linked \
                         as any machine that links and a record of it is kept as ready; a \
                         link of {name} let in under that word before this start goes on \
                         leaving its record out until it ends, so it is to be ended once"
                    )
                };
                tell!(
                    "mycelium: --copies-link-in {name} is not taken: this node is given \
                     --ssh-keeps-copies too and goes by that word alone, its own dial held \
                     to a file of keys{linked}"
                );
            }
        }
        let Some(Keeper {
            name,
            destination: keeper,
            known,
        }) = &self.keeps_copies
        else {
            return Ok(());
        };
        if let Err(error) = mycelium::store::folders::copies_name(name) {
            return Err(asked_wrongly_by(format!(
                "--ssh-keeps-copies names {name:?} as the machine that keeps copies, which \
                 is no name a machine's record is kept under ({error}), so a link by another \
                 way that says it couldn't be told from that machine's own"
            )));
        }
        if !self.destinations.contains(keeper) {
            let dialled = if self.destinations.is_empty() {
                "it has none".to_owned()
            } else {
                self.destinations.join(", ")
            };
            return Err(asked_wrongly_by(format!(
                "--ssh-keeps-copies names {keeper}, which is none of this node's --ssh \
                 destinations ({dialled}): the word holds one of this node's own dials over \
                 SSH to the keys in a file, and there is no such dial to hold"
            )));
        }
        let untrusted = |why: &str| {
            io::Error::other(format!(
                "--ssh-keeps-copies names {} as the one file {keeper}'s key is read from, \
                 and {why}, so that dial could trust no key",
                known.display()
            ))
        };
        let said = link::discovery::taken_within(known, KEYS_MOST)
            .map_err(|why| untrusted(&format!("it isn't taken: {why}")))?;
        let names_a_key = |line: &str| !line.trim().is_empty() && !line.trim().starts_with('#');
        if !said.lines().any(names_a_key) {
            return Err(untrusted("it holds no line that could name a key"));
        }
        Ok(())
    }

    /// The names this node is told the machine that keeps copies
    /// says: by `--ssh-keeps-copies` where this node dials it, by
    /// `--copies-link-in` where it dials this node, and none where
    /// it is given no word of one. Given both it goes by its own
    /// dial's and takes no other ([`Self::keeper_held`] says so).
    fn copies(&self) -> Copies {
        let named = (self.keeps_copies.as_ref()).map(|keeper| keeper.name.clone());
        let dials_in = (self.copies_link_in.clone()).filter(|_| named.is_none());
        Copies { named, dials_in }
    }

    /// What holds the dial of `destination` to a file of keys, where
    /// it is the machine that keeps copies: the mark that dial
    /// carries, and no other.
    fn held(&self, destination: &str) -> Option<Held> {
        (self.keeps_copies.iter())
            .find(|keeper| keeper.destination == destination)
            .map(|keeper| Held {
                keys: keeper.known.clone(),
                name: keeper.name.clone(),
            })
    }

    /// The ways its links are dialled: over SSH, then through programs.
    fn dials(&self) -> Vec<Way> {
        let over_ssh = self.destinations.iter().map(|destination| Ssh {
            destination: destination.clone(),
            options: self.options.clone(),
            command: self.remote_command.clone(),
            named: None,
            held: self.held(destination),
            lined: None,
        });
        over_ssh
            .map(Way::Ssh)
            .chain(self.programs.iter().cloned().map(Way::Program))
            .collect()
    }

    /// The kinds it serves from files, as its `--serves` file names them,
    /// on the machine named `machine`.
    fn serves(&self, machine: &str) -> io::Result<BTreeMap<String, served::Source>> {
        match &self.serves {
            Some(file) => served::configured(
                file,
                &node::HOLDS,
                &served::Here {
                    machine: machine.to_owned(),
                    runtime: place::login_runtime(),
                },
            )
            .map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why)),
            None => Ok(BTreeMap::new()),
        }
    }
}

/// How what is asked is printed.
#[derive(clap::Args)]
struct Output {
    /// How to print it: text, or JSON lines
    #[arg(short = 'o', long = "output", value_enum, default_value_t = Format::Text)]
    format: Format,
    /// `-o json`, as it was spelt before.
    #[arg(long, hide = true)]
    json: bool,
}

impl Output {
    /// Whether it is printed as JSON lines.
    fn json(&self) -> bool {
        self.json || self.format == Format::Json
    }
}

/// The words that ask for JSON lines, taken by a read that prints nothing
/// else: `-o json`, `--output json` and `--json`, as it was spelt before,
/// change nothing of what it prints, so a line written for a read that
/// draws text unasked, as `cells` does, runs on this one too. It keeps
/// nothing, there being nothing to choose. `-o text` is refused naming
/// the one value there is, since such a read has no text to draw and
/// JSON in its place would be what nobody asked for.
struct Lines;

impl clap::FromArgMatches for Lines {
    fn from_arg_matches(_: &clap::ArgMatches) -> Result<Self, clap::Error> {
        Ok(Self)
    }

    fn update_from_arg_matches(&mut self, _: &clap::ArgMatches) -> Result<(), clap::Error> {
        Ok(())
    }
}

impl clap::Args for Lines {
    fn augment_args(command: clap::Command) -> clap::Command {
        command
            .arg(
                clap::Arg::new("output")
                    .short('o')
                    .long("output")
                    .value_name("FORMAT")
                    .value_parser(["json"])
                    .help("How to print it: JSON lines, as it does unasked"),
            )
            .arg(
                clap::Arg::new("json")
                    .long("json")
                    .action(clap::ArgAction::SetTrue)
                    .hide(true),
            )
    }

    fn augment_args_for_update(command: clap::Command) -> clap::Command {
        Self::augment_args(command)
    }
}

/// A way of printing what is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Format {
    /// For a person, drawn to the terminal's width.
    Text,
    /// For a program, a JSON line each.
    Json,
}

/// What is asked of the realm's balance.
#[derive(clap::Args)]
struct BalanceAsked {
    /// Reads each minute until stopped, keeping each line.
    #[arg(long, conflicts_with = "hours")]
    follow: bool,
    /// Says what the machines that cost money carried over this many
    /// hours, from the lines kept, rather than reading now.
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
    hours: Option<u16>,
    #[command(flatten)]
    output: Output,
    #[command(flatten)]
    here: Here,
}

/// What is asked of the packer's loop.
#[derive(clap::Args)]
struct PackAsked {
    /// The file to keep the cordon in, for a node to read.
    #[arg(long, value_name = "FILE")]
    cordon: PathBuf,
    /// Decides again each minute until stopped.
    #[arg(long)]
    follow: bool,
    #[command(flatten)]
    here: Here,
}

/// What is asked of the networks, by the words after `networks`.
#[derive(clap::Args)]
struct NetworksAsked {
    /// The network, such as `grow` or `world`
    words: Vec<String>,
    /// Puts each network's cells under it.
    #[arg(long)]
    cells: bool,
    /// Shows every network and cell, folding no long list.
    #[arg(long)]
    all: bool,
    /// With `-o json`, each network and its counts, without its cells.
    #[arg(long)]
    counts: bool,
    #[command(flatten)]
    watching: Watching,
    #[command(flatten)]
    output: Output,
}

/// Whether what is asked is drawn once, or again as it changes.
#[derive(clap::Args)]
struct Watching {
    /// Redraws it in place every two seconds, until stopped.
    #[arg(short = 'w', long, conflicts_with_all = ["format", "json"])]
    watch: bool,
}

/// What is asked of the cells, by the words after `cells`.
#[derive(clap::Args)]
struct CellsAsked {
    /// The cell, such as `HARBOR` or `skiff`
    words: Vec<String>,
    /// Shows every cell, folding no long list.
    #[arg(long)]
    all: bool,
    /// Only the sessions standing so, such as `needs-you,stuck`.
    #[arg(
        long,
        value_delimiter = ',',
        value_parser = clap::builder::PossibleValuesParser::new(mycelium::networks::STANDINGS)
    )]
    standing: Vec<String>,
    #[command(flatten)]
    watching: Watching,
    #[command(flatten)]
    output: Output,
}

/// What is asked of the quests, by the words after `hyphae`.
#[derive(clap::Args)]
struct HyphaeAsked {
    #[command(subcommand)]
    act: HyphaeAct,
}

/// What is read of the quests a node holds.
#[derive(Subcommand)]
enum HyphaeAct {
    /// Lists the quests the node holds, a page at a time.
    #[command(after_help = "Example:\n  mycelium hyphae list --after QEST-20261116-KESTRL")]
    List {
        /// The quest's id the page begins after
        #[arg(long)]
        after: Option<String>,
        #[command(flatten)]
        output: Output,
    },
    /// Shows a quest, one document of it, or what it leaves open.
    #[command(after_help = "Example:\n  mycelium hyphae show QEST-20261116-KESTRL --open")]
    Show {
        /// The quest's id, as `list` says it
        id: String,
        /// The document, by the name the quest's record lists
        document: Option<String>,
        /// Say what the quest leaves open: each document's stage and
        /// unticked items, its Summary and who works on it
        #[arg(long, conflicts_with = "document")]
        open: bool,
        #[command(flatten)]
        output: Output,
    },
}

/// What is asked of the forages, by the words after `forage`.
#[derive(clap::Args)]
struct ForageAsked {
    /// The cell, by its address such as `HARBOR`, or its quest's id
    cell: Option<String>,
    #[command(flatten)]
    output: Output,
}

/// Which session `attach` joins, and where.
#[derive(clap::Args)]
struct Attaching {
    /// A held session's id, as `holds` lists it; or a cell's name, its
    /// address or words of its title, as `cells` finds it. None joins
    /// the cell that has needed you longest.
    #[arg(conflicts_with = "host")]
    id: Vec<String>,
    /// The pi host holding the conversation, by its key, such as
    /// `work-attended`.
    #[arg(long, requires = "session")]
    host: Option<String>,
    /// The conversation's pi session id within that host.
    #[arg(long, requires = "host")]
    session: Option<String>,
    /// The machine it runs on, when it isn't this one.
    #[arg(long)]
    on: Option<String>,
    /// With `--on`, the words that join it from here, after `--`.
    #[arg(last = true, requires = "on")]
    words: Vec<String>,
    /// With `--on`, the first wait to join again, in milliseconds.
    #[arg(long, hide = true, requires = "on")]
    first_wait: Option<u64>,
    /// A room this node's link reaches, to open the cell named through
    /// while no link of this node's reaches the machine that holds it.
    #[arg(long, conflicts_with_all = ["on", "host"])]
    through: Option<String>,
    /// With `--on` and a hold's id, joins it by the words this
    /// machine's node says join it over its own link, as a machine
    /// that reaches this one by its provider's program asks it to
    /// for `attach --through`. It is that machine's word and no
    /// person's, so the help lists it nowhere.
    #[arg(
        long,
        hide = true,
        requires = "on",
        conflicts_with_all = ["words", "host", "first_wait"]
    )]
    through_here: bool,
}

/// What is asked of the sessions held on this machine, by the words after
/// `holds`.
#[derive(clap::Args)]
struct Holds {
    /// A held session's id, as bare `holds` lists them; or `add`, to
    /// hold the program after `--`.
    id: Option<String>,
    /// What is done to it: `attach` joins it from this terminal, `again`
    /// names the program after `--` as its next start, and `end` ends it
    /// for good, on whichever machine holds it. `self end` ends the hold
    /// this command runs in: through the worker socket where one is
    /// named to it, as a fenced session that isn't told its hold's id
    /// may, and else as `ID end` ends the hold its holder named it.
    /// `self again` names that hold's next program, and `self park`
    /// marks it parked just before its program quits to park, each by
    /// its node at that worker socket or in the file its holder named.
    /// `self stood` marks it as begun with no tree, as the words that
    /// cut a start's tree ask where a cut failed.
    #[arg(requires = "id")]
    act: Option<HoldAct>,
    /// For `self again`: starts it at once when the program running
    /// now next exits as parked.
    #[arg(long)]
    at_once: bool,
    /// For `add`: the folder it starts in, if not this one.
    #[arg(long)]
    folder: Option<PathBuf>,
    /// For `add`: prints its id and leaves it running, unjoined.
    #[arg(long)]
    detached: bool,
    /// For `end`: how the tree it worked in stands, which its starter's
    /// orchestrator must say to end it once its starter has ended.
    #[arg(long, value_name = "HOW")]
    tree: Option<Worked>,
    #[command(flatten)]
    lines: Lines,
    /// For `add` and `again`: the program and its arguments, after `--`.
    #[arg(last = true)]
    command: Vec<String>,
}

/// What is done to one held session.
#[derive(Clone, Copy, clap::ValueEnum)]
enum HoldAct {
    /// Joins it from this terminal; closing it only leaves.
    Attach,
    /// Names the program its next start runs.
    Again,
    /// Ends it for good, here or on the machine holding it: its program
    /// is told to end, given ten seconds, then killed. Only the person
    /// may, or the session's orchestrator on the machine where both run,
    /// or, once the cell that started it has ended, that cell's
    /// orchestrator, saying how its tree stands with `--tree`.
    End,
    /// Marks the hold this command runs in as parked, so its holder
    /// keeps it however its program's run ends: `self park` alone.
    Park,
    /// Marks the hold this command runs in as begun with no tree, so
    /// its holder tells each later start of it to cut none and run
    /// where it stands: `self stood` alone.
    Stood,
}

/// How the tree a held session worked in stands, as its ender says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Worked {
    /// Its work went back as a patch in the store, named on the mesh.
    HandedBack,
    /// Its work is pushed.
    Pushed,
    /// It holds no work.
    Clean,
    /// Its work is let go with it.
    Drop,
}

impl From<Worked> for hold::end::Tree {
    fn from(worked: Worked) -> Self {
        match worked {
            Worked::HandedBack => Self::HandedBack,
            Worked::Pushed => Self::Pushed,
            Worked::Clean => Self::Clean,
            Worked::Drop => Self::Drop,
        }
    }
}

/// What a line asks of the machines or of what is held here, read the same
/// whichever spelling it was typed in.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Tree {
    /// Every machine of the realm, this one first, printed as asked.
    Machines(Option<Format>),
    /// This machine, as bare `machine` asks.
    ThisMachine,
    /// The machine of this name, printed as asked.
    Machine(String, Option<Format>),
    /// Every session held here.
    Holds,
    /// The session held here by this id.
    Held(String),
    /// Each session the node here keeps a line of, to come back after
    /// a boot, as `holds kept` asks.
    HoldsKept,
    /// A program held, started in `folder` and joined unless `detached`.
    Hold {
        folder: Option<PathBuf>,
        detached: bool,
        command: Vec<String>,
    },
    /// The session held by this id, joined from this terminal.
    Attach(String),
    /// The cell that has needed its person longest, joined so.
    AttachNext,
    /// The program the session held as `id` runs at its next start.
    Again { id: String, command: Vec<String> },
    /// The session held by this id, here or elsewhere, ended for good,
    /// with what its ender says of its tree.
    End(String, Option<hold::end::Tree>),
    /// The hold this command runs in, ended for good by the node whose
    /// worker socket it reaches, which finds it by the kernel's word.
    EndOwn,
    /// The program the hold this command runs in starts with next, named
    /// through that worker socket, and whether it starts at once when
    /// the one running now next parks.
    AgainOwn { command: Vec<String>, at_once: bool },
    /// The hold this command runs in, marked parked through that
    /// worker socket by the node, which alone may write there.
    ParkOwn,
    /// The hold this command runs in, marked as begun with no tree
    /// through that worker socket, or beside its parked mark.
    StoodOwn,
}

/// What `action` asks of the machines or the holds, its old spellings
/// read as their new ones, or why its words don't fit; none for any other
/// action, and for an attach to a pi host's conversation.
fn tree(action: &Action) -> Option<Result<Tree, String>> {
    Some(Ok(match action {
        Action::Machines { name: None, format } => Tree::Machines(*format),
        Action::Machine { name: None } => Tree::ThisMachine,
        Action::Machines {
            name: Some(name),
            format,
        } => Tree::Machine(name.clone(), *format),
        Action::Machine { name: Some(name) } => Tree::Machine(name.clone(), Some(Format::Json)),
        Action::Holds(holds) => return Some(holds_asked(holds)),
        Action::Held => Tree::Holds,
        Action::Attach(Attaching {
            id,
            on: None,
            host: None,
            through: None,
            ..
        }) if id.is_empty() => Tree::AttachNext,
        // Every word is one name, as `cells` takes a title's.
        Action::Attach(Attaching {
            id,
            on: None,
            through: None,
            ..
        }) if !id.is_empty() => Tree::Attach(id.join(" ")),
        Action::Again { id, command } => Tree::Again {
            id: id.clone(),
            command: command.clone(),
        },
        _ => return None,
    }))
}

/// What the words after `holds` ask, or why they don't fit.
fn holds_asked(holds: &Holds) -> Result<Tree, String> {
    let Holds {
        id,
        act,
        folder,
        detached,
        tree,
        command,
        at_once,
        lines: Lines,
    } = holds;
    if tree.is_some() && !matches!(act, Some(HoldAct::End)) {
        return Err("--tree is for holds ID end".to_owned());
    }
    let own = id.as_deref() == Some("self");
    if *at_once && !(own && matches!(act, Some(HoldAct::Again))) {
        return Err("--at-once is for holds self again".to_owned());
    }
    let adding = match (id.as_deref(), act) {
        (Some("add"), None) => true,
        // `hold -- PROGRAM`, the old spelling, names no `add`.
        (None, None) => !command.is_empty(),
        _ => false,
    };
    if adding {
        if command.is_empty() {
            return Err("add what? name the program after --".to_owned());
        }
        return Ok(Tree::Hold {
            folder: folder.clone(),
            detached: *detached,
            command: command.clone(),
        });
    }
    if folder.is_some() || *detached {
        return Err("--folder and --detached are for holds add".to_owned());
    }
    match (id, act) {
        (Some(id), Some(HoldAct::Again)) if command.is_empty() => {
            Err(format!("{id} again as what? name the program after --"))
        }
        (Some(_), Some(HoldAct::Again)) if own => Ok(Tree::AgainOwn {
            command: command.clone(),
            at_once: *at_once,
        }),
        (Some(id), Some(HoldAct::Again)) => Ok(Tree::Again {
            id: id.clone(),
            command: command.clone(),
        }),
        _ if !command.is_empty() => {
            Err("a program after -- is for holds add and holds ID again".to_owned())
        }
        (Some(id), Some(HoldAct::Attach)) => Ok(Tree::Attach(id.clone())),
        (Some(id), Some(HoldAct::End)) if id == "self" => Ok(Tree::EndOwn),
        (Some(id), Some(HoldAct::End)) => Ok(Tree::End(id.clone(), tree.map(Into::into))),
        (Some(_), Some(HoldAct::Park)) if own => Ok(Tree::ParkOwn),
        (Some(id), Some(HoldAct::Park)) => Err(format!(
            "a hold is marked parked from within it, by holds self park: {id}'s program \
             says it itself, in the file MYCELIUM_PARKED names"
        )),
        (Some(_), Some(HoldAct::Stood)) if own => Ok(Tree::StoodOwn),
        (Some(id), Some(HoldAct::Stood)) => Err(format!(
            "a hold is marked as begun with no tree from within it, by holds self stood, \
             and {id} isn't the hold this runs in"
        )),
        // No hold's id: an id is eight letters of sixteen.
        (Some(id), None) if id == "kept" => Ok(Tree::HoldsKept),
        (Some(id), None) => Ok(Tree::Held(id.clone())),
        (None, _) => Ok(Tree::Holds),
    }
}

/// A quest to stop sending, and the one machine to stop sending it to,
/// if only one.
#[derive(clap::Args)]
struct Unsharing {
    #[command(flatten)]
    here: Here,
    /// The quest's id, such as `QEST-20261112-HARBOR`.
    quest: String,
    /// The machine to take it back from, by name; none stops its share.
    #[arg(long)]
    from: Option<String>,
}

/// A quest to share, and the machine to wait for, if any.
#[derive(clap::Args)]
struct Sharing {
    #[command(flatten)]
    here: Here,
    /// The quest's id, such as `QEST-20261112-HARBOR`.
    quest: String,
    /// A folder of the quest's scratch to share too, such as `notes`;
    /// none is shared unless named, but its handover, and one holding
    /// more than 10,000 files or 4 GiB is refused. A worker given the
    /// quest only to read is sent none of it unasked, which a share
    /// with `--to` says as it answers.
    #[arg(long)]
    scratch: Vec<String>,
    /// The machine to wait for, by name.
    #[arg(long, requires = "wait")]
    to: Option<String>,
    /// Waits until `--to` holds what it is sent of the quest's record
    /// and named scratch, and each README above it that it is served,
    /// at this machine's versions, failing past `--within`.
    #[arg(long, requires = "to")]
    wait: bool,
    /// How many seconds to wait at most. Past 120, a linked
    /// node slow to say it holds the quest is given them all;
    /// at 120 or under it is given 30.
    #[arg(long, requires = "wait", default_value_t = reached::WITHIN.as_secs())]
    within: u64,
    /// Gives `--to`, a worker, a seat on the quest: what a session
    /// there writes of its record comes home, as with `--write`, and
    /// it is sent what a worker left the quest only to read is, so
    /// nothing of its scratch unasked, its handover among it, and no
    /// attachment over 256 KiB. A machine given the quest with
    /// `--write` stays given it whole, which the share says; `--write`
    /// gives a seat the rest, and `--read` takes its writing back.
    #[arg(long, requires = "to", conflicts_with_all = ["write", "read", "attachments"])]
    seat: bool,
    #[command(flatten)]
    given: Given,
}

/// What a share gives the machine it names of its quest.
#[derive(clap::Args, Clone, Copy)]
struct Given {
    /// Gives the quest to `--to`, a worker, to write as well as read, so
    /// what a session there writes of its record comes home: each file
    /// only where built on this machine's copy, and otherwise put beside
    /// it, never its harness log and never a deletion. Sharing it again to
    /// that machine without `--write` leaves it given so, and `--read`
    /// takes the writing back.
    #[arg(long, requires = "to")]
    write: bool,
    /// Takes back the writing `--to` was given with `--write` and leaves
    /// it the quest to read, so what a session there wrote of it that
    /// this machine hasn't taken, and what it writes from then on, comes
    /// home no longer. With no `--attachments` it takes back the
    /// attachments `--to` was given whole as well. Either is taken back
    /// though the share is then refused. A share that says neither
    /// `--read` nor `--write` leaves both as they stand.
    #[arg(long, requires = "to", conflicts_with = "write")]
    read: bool,
    /// Gives `--to`, a worker left the quest only to read, its
    /// attachments whole: those over 256 KiB, which such a worker is
    /// otherwise not sent. Its scratch stays on this machine all the
    /// same. Sharing it again to that machine with neither `--read`
    /// nor `--write` leaves them given, `--read` with no
    /// `--attachments` takes them back, and `--write` gives the
    /// writing in their place.
    #[arg(long, requires = "read", conflicts_with = "write")]
    attachments: bool,
}

impl Given {
    /// How the share gives its quest, by what it was asked.
    fn gift(self) -> Gift {
        match (self.write, self.read, self.attachments) {
            (true, ..) => Gift::Write,
            (_, true, true) => Gift::Attached,
            (_, true, false) => Gift::Read,
            _ => Gift::Stands,
        }
    }
}

/// How a share gives its quest to the machine it names.
#[derive(Clone, Copy)]
enum Gift {
    /// As it stands: to read, or to write where it was given so before.
    Stands,
    /// To write as well as read, whole.
    Write,
    /// A seat: to write its record, sent what a reader is, where it
    /// wasn't given it whole before.
    Seat,
    /// Only to read, taking back the writing it was given, and the
    /// attachments it was given whole.
    Read,
    /// Only to read, as [`Self::Read`], with its attachments whole.
    Attached,
}

/// A share's answer: what its wait found, and as `writing` what stands
/// of the machine's writing as the share answers, where there is any to
/// speak of ([`writing_left`]), `seat` of one given a seat and `given`
/// of one given the quest whole, and as `attachments`, `given` where its
/// mark says then that it is given the quest's attachments whole. As
/// `lifted_taking_back` it says when the quest was last taken back
/// from the machine, where this share is the gift by hand that lifts
/// that taking back for the machine's own seats ([`kept_as_given`]):
/// whoever runs a share for another reads the answer and may drop
/// stderr, as a harness's spawn does, and the person is owed the word.
#[derive(serde::Serialize)]
struct Shared<'a> {
    #[serde(flatten)]
    reached: &'a Reached,
    #[serde(skip_serializing_if = "Option::is_none")]
    writing: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    attachments: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifted_taking_back: Option<String>,
}

#[derive(clap::Args)]
struct Starting {
    /// What the machine must be, as for `place`.
    #[command(flatten)]
    work: Asked,
    /// The folder it starts in, found at the same place under the home of
    /// the machine it starts on when it is under this one's; if none,
    /// that machine's home. One that machine hasn't is refused where the
    /// start is asked in a fence, as a cell's is, of a machine that
    /// begins sessions under another account's home, as a room does;
    /// any other begins in that machine's home.
    #[arg(long)]
    folder: Option<PathBuf>,
    /// Makes a machine for it from a provider's offer that costs money,
    /// where no machine of the realm takes it. One that costs nothing is
    /// made without it, as is one for the person's own start that names
    /// a machine or needs the cloud.
    #[arg(long)]
    may_cost: bool,
    /// A name for this one start, given again when asking again after no
    /// answer came, so the start already landing is joined, not started
    /// twice.
    #[arg(long)]
    once: Option<String>,
    /// What its cell is called on the map in place of its window's
    /// name: one line of at most 120 characters, with no control
    /// characters. It is kept with the start, and goes with it to the
    /// machine it starts on.
    #[arg(long, value_parser = title)]
    title: Option<String>,
    /// The cell that owns the work, by its address, kept with the start
    /// and shown with its session as the owner you name. Only the
    /// starter, the session asking, is proven.
    #[arg(long, value_parser = address)]
    owner: Option<String>,
    /// The cell that asked for this one, by its address, where the
    /// session asking starts it for another: kept with the start beside
    /// the starter, as your word alone, which nothing proves, for a map
    /// to draw. The person is `--made-by-person`: `person` here names a
    /// cell. A start joined to an earlier one by `--once` keeps what
    /// that one said; one asked again of a machine that never answered
    /// is kept here as said this time.
    #[arg(
        long,
        value_name = "ADDRESS",
        value_parser = address,
        conflicts_with = "made_by_person"
    )]
    made_by: Option<String>,
    /// Says the person asked for this one, where the session asking
    /// starts it for them: kept with the start as `--made-by` is, as
    /// your word alone.
    #[arg(long)]
    made_by_person: bool,
    /// The program and its arguments, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

#[derive(clap::Args)]
struct Sprouting {
    /// The machine it starts on, by name; if none, where placement
    /// chooses, where its folder is a repository's own checkout under
    /// `~/src` fetching from a remote or a bare repository's trunk (this
    /// one where the machine chosen hasn't it), else this one. Name this
    /// one for work on what a checkout holds uncommitted. From a
    /// worker's session, a room beside its own, with `--in` its zone.
    #[arg(long)]
    on: Option<String>,
    /// What the machine it starts on must be, as for `place`, such as
    /// `cloud`; given again for each. Where no `--on` names one, it
    /// starts on whichever meets them, made for the person if none does.
    /// From a worker's session they choose no machine: it starts below
    /// its own hold, or on the room `--on` names, only where that
    /// machine is what they say, and none is made for it.
    #[arg(long = "need", value_parser = need)]
    needs: Vec<Need>,
    /// The model its session runs on, as pi names one, such as
    /// `anthropic/claude-fable-5-2`; if none, the one the machine it
    /// starts on chooses.
    #[arg(long, value_parser = model)]
    model: Option<mycelium::wire::Model>,
    /// The folder it works in, or a place by name, such as
    /// `//system/reef` or `reef`; or `none`, for work with no
    /// repository, which begins in a folder of its own on whichever
    /// machine placement chooses, where no folder or place is so named.
    /// Or a repository by its host, such as `example.com:owner/skiff`
    /// or `github:owner/skiff`, which begins in its checkout here, and
    /// where no checkout here is of it begins with none, its session
    /// told to clone it.
    /// A folder said from `~` is the one in this account's home. From
    /// a worker's session `none` begins it on its own machine, below
    /// no tree.
    #[arg(long = "in")]
    folder: Option<PathBuf>,
    /// The cell it comes from, by its address or its quest's id, which
    /// its quest is tied to on the map: one to forty letters, digits
    /// and dashes, opening with no dash. A session that makes its
    /// quest from a seed is tied by an address alone: a quest's id is
    /// left out of the seed, and the log of the node asked says so.
    #[arg(long)]
    from: Option<String>,
    /// From a worker's session: a name for this one start, given
    /// again when asking again after no answer came, so the lane
    /// already beginning is joined, not begun twice. With `--on` and
    /// none, it is asked under a fresh name, said where the ask fails.
    #[arg(long)]
    once: Option<String>,
    /// From a cell's session: what the person typed that this
    /// start is asked for, as that session says it, in JSON:
    /// `{"line": the SHA-256 of the typed line, "at": when it was
    /// typed, in milliseconds, "changes": [what it asks a look at,
    /// one to eight]}`. The lane is told it as that session's
    /// word, beside how its hold stood then as the node read it;
    /// one that could not be so is left out, as is one said by a
    /// command the session fenced or started through a shell, and
    /// the lane starts all the same.
    #[arg(long)]
    typed: Option<String>,
    /// The quest its session works, by that quest's id, where one is
    /// already made for the work: its session is told to load that
    /// quest and make none, and where the load is refused there, to
    /// say so to the session that asked and do nothing more. Without
    /// it, its session makes a quest of its own. This shares no
    /// quest: one made on another machine than the session starts
    /// on is shared with that machine first, by `mycelium share
    /// QUEST --to MACHINE`. A node older than the option starts
    /// nothing for it, and this command says so.
    #[arg(long, value_name = "ID")]
    quest: Option<String>,
    /// Joins it from this terminal once it starts, rather than leaving it
    /// running in no window for Go To to open when it is wanted.
    #[arg(long)]
    join: bool,
    #[command(flatten)]
    output: Output,
    /// The work: a link alone, or words. Options go before them or among
    /// them; words that open with a dash go after `--`.
    #[arg(required = true)]
    words: Vec<String>,
}

#[derive(clap::Args)]
struct Forking {
    /// The session, by its id or address.
    session: String,
    /// Joins it from this terminal once it is present, rather than
    /// leaving it running in no window.
    #[arg(long)]
    join: bool,
    #[command(flatten)]
    output: Output,
    /// The new session's first prompt, after `--`.
    #[arg(last = true)]
    words: Vec<String>,
}

#[derive(clap::Args)]
struct Running {
    /// What the machine must be, as for `place`.
    #[command(flatten)]
    work: Asked,
    /// The folder it runs in, found as for `start`. An agent's run a
    /// launcher there runs as another account is refused one that
    /// machine hasn't.
    #[arg(long)]
    folder: Option<PathBuf>,
    /// The command and its arguments, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

#[derive(clap::Args)]
struct Acted {
    /// The act's name, as its machine declares it: small letters,
    /// digits and dashes.
    name: String,
    /// The machine that runs it, by name.
    #[arg(long)]
    on: String,
}

/// Work to be placed, as its flags say it.
#[derive(clap::Args)]
struct Asked {
    /// What a machine must be, as `kind=value`: `machine`, `system`,
    /// `arch`, `reach`, `accelerator`, `tool` (one the realm's kit
    /// holds), `cores` (that many free of the heavy runs its room says
    /// it has in hand), `memory` (that many GiB free of what those runs
    /// said and its room uses; each a run's need alone, which a start is
    /// refused for naming) or `other` (any machine but the one named),
    /// such as `system=linux`, `tool=gcloud`, `cores=12` or `memory=64`,
    /// or `cloud` alone for a machine that costs money; given again for
    /// each.
    #[arg(long = "need", value_parser = need)]
    needs: Vec<Need>,
    /// What a machine had rather be, in the same words, most wanted first.
    #[arg(long = "prefer", value_parser = need)]
    prefers: Vec<Need>,
    /// A taint the work doesn't mind, by its key, such as `on-battery`.
    #[arg(long = "tolerate")]
    tolerates: Vec<String>,
    /// Waits for a machine out of reach rather than being refused.
    #[arg(long)]
    may_wait: bool,
    /// How long the work runs, such as `90m` or `2h`, so it goes nowhere
    /// that leaves before then.
    #[arg(long)]
    lasts: Option<jiff::SignedDuration>,
}

impl From<Asked> for Work {
    fn from(asked: Asked) -> Self {
        Work {
            needs: asked.needs,
            prefers: asked.prefers,
            tolerates: asked.tolerates,
            may_wait: asked.may_wait,
            lasts: asked.lasts,
            fence: None,
        }
    }
}

/// What `mycelium stops` is asked to do.
#[derive(Subcommand)]
enum StopsAct {
    /// Keeps a record in the room's stops folder.
    ///
    /// In the place of one of its id where one is there. The room's
    /// node writes the file from the record's fields and adds
    /// `carried_from`, the machine that had it kept.
    #[command(
        after_help = "Example:\n  mycelium stops keep tern \\\n    '{\"id\":\"stop-1\",\"shadow\":false}'"
    )]
    Keep {
        /// The room, such as `tern`.
        machine: String,
        /// The record, a JSON object, or `-` to read it from the
        /// input: `id`, and any of `shadow`, `said_by`, `where`,
        /// `words`, `reaches`, `resumed` and `sent`. Any other field
        /// is refused by its name. A record whose `sent` is earlier
        /// than that of the one kept there under its id is refused.
        record: String,
    },
    /// Drops the record of an id from the room's stops folder.
    ///
    /// One that isn't there is dropped already, and one is dropped
    /// whoever laid it there and whenever it was sent: a keep sent
    /// before it and landing after is then kept.
    #[command(after_help = "Example:\n  mycelium stops drop tern stop-1")]
    Drop {
        /// The room, such as `tern`.
        machine: String,
        /// The record's id, as it was kept.
        id: String,
    },
}

/// What is asked of the receptors, by the words after `receptors`.
#[derive(clap::Args)]
struct ReceptorsAsked {
    #[command(subcommand)]
    act: ReceptorAct,
}

/// What a receptor does.
#[derive(Subcommand)]
enum ReceptorAct {
    /// Says how this receptor stands now.
    ///
    /// Written whole over what it said before, its counts and times
    /// alone. GitHub's, Slack's and reviews' changes, on a say given
    /// `--owner`, and calls'
    /// events, on every reading or quiet say, are written whole to a
    /// second file beside it, so such a say naming none empties that
    /// list. Any other word is refused.
    #[command(
        override_usage = "mycelium receptors say [OPTIONS] --state <STATE>\n       --every <EVERY> --pid <PID> <SOURCE>",
        after_help = "Example:\n  mycelium receptors say slack --state reading \\\n    --today 4 --addressed 2 --every 300 --pid 4242"
    )]
    Say(ReceptorSaid),
    /// Prints what this machine's cells want read of a source.
    ///
    /// The cover of every sense the node has taken of SOURCE, a unit a
    /// line in the order units sort by: each wanted unit once, a change
    /// wanted by its number beside its repository wanted whole, and
    /// nothing of which cell wants it. A receptor reads these and no
    /// more, and only of a run that ended well: one
    /// that didn't says nothing of what is wanted. No line and a run
    /// that ended well mean no sense of that source is taken here, as
    /// of a word no unit opens with, since no list of sources is kept.
    /// A room's reader, with no node's socket, asks the worker socket
    /// it is told, where it is told the realm asked of too.
    #[command(after_help = "Example:\n  mycelium receptors wants changes")]
    Wants(ReceptorWants),
    /// Hands the node what a reader found a source's units hold now.
    ///
    /// Reads its input, a line a unit as the source says one, such as
    /// `{"unit": "changes/git.example/jsama/tern/12", "fields":
    /// {"checks": "passing"}, "ends": false}` for `changes`. The node
    /// keeps what each wanted unit holds and tells each cell that
    /// senses it what moved. A line of a unit no cell senses is
    /// dropped. One that is none of its source's is refused whole, the
    /// rest are still taken, and the run then ends 1. Prints how many
    /// units moved, held what they held, weren't wanted or were
    /// refused. Taken only from the person's own login, never a cell;
    /// or on a room, through the worker socket the reader is told,
    /// from the account its lanes run as, and marked as its word.
    #[command(
        after_help = "Example:\n  mycelium receptors wants changes | a-reader | mycelium receptors found changes"
    )]
    Found(ReceptorFound),
}

/// Which cell's senses to read.
#[derive(clap::Args)]
struct SensedAsked {
    /// The cell's address: the asking session's own, or from the
    /// person's own login any cell's of this machine.
    #[arg(long)]
    cell: String,
    /// Only what moved after this count, a `seq` read before.
    #[arg(long, default_value_t = 0)]
    after: u64,
    /// Waits up to this many seconds, an hour at most, for one to move
    /// after that count, and prints nothing where none did.
    #[arg(long, value_name = "SECONDS")]
    wait: Option<u32>,
}

/// This machine's own node at a socket, as a follower asks it.
struct OwnNode<'a>(&'a Path);

impl mycelium::follow::Node for OwnNode<'_> {
    fn machine(&mut self) -> io::Result<(String, Option<mycelium::take::Taken>)> {
        let within = mycelium::follow::ANSWERS_WITHIN;
        match Client::connect_within(self.0, within)?.ask(&Request::Machine)? {
            Ok(Response::Machine(machine)) => {
                // A fact that isn't how a take ended says nothing of one.
                let taken = machine
                    .taken
                    .and_then(|said| serde_json::from_value(said).ok());
                Ok((machine.name, taken))
            }
            Ok(_) => Err(io::Error::other("the node answered another ask")),
            Err(why) => Err(io::Error::other(why)),
        }
    }

    fn take(
        &mut self,
        machine: &str,
        take: &mycelium::take::Take,
    ) -> io::Result<mycelium::follow::Answered> {
        use mycelium::follow::Answered;
        let request = Request::Take {
            machine: machine.to_owned(),
            kind: take.kind,
            path: take.path.clone(),
            from: None,
            passed: false,
            vouched: None,
            onward: take.onward.clone(),
        };
        let within = mycelium::follow::TAKES_WITHIN;
        match Client::connect_within(self.0, within)?.ask(&request)? {
            Ok(Response::Taken(said)) => {
                let taken = serde_json::from_value(said).map_err(io::Error::other)?;
                Ok(Answered::Taken(taken))
            }
            Ok(_) => Err(io::Error::other("the node answered another ask")),
            Err(why) => Ok(Answered::Refused(why)),
        }
    }
}

/// Follows the records in `records` with the node at `socket`
/// ([`mycelium::follow`]), printing what it did with each kind as a
/// line and ending badly where any failed, or where the run stopped
/// before the rest, the lines before it printed first.
fn follow(socket: &Path, records: PathBuf, kept: Option<PathBuf>) -> io::Result<ExitCode> {
    let state = place::state();
    // What the node's link names is what starts it; with no link, this
    // program is taken to be started as its node is.
    let started_from = mycelium::take::pointed::named(&mycelium::take::links_in(&state));
    let program = || {
        let program = std::env::current_exe().and_then(std::fs::canonicalize);
        program.ok().as_deref().and_then(mycelium::follow::build)
    };
    let given = mycelium::follow::Given {
        records,
        kept: kept.unwrap_or_else(|| state.join("followed")),
        own: started_from.or_else(program),
        now: jiff::Timestamp::now(),
    };
    let ran = mycelium::follow::follow(&given, &mut OwnNode(socket));
    followed(ran, print_line)
}

/// Lays in `into` the records the branch `branch` of `remote` holds,
/// fetched into stores under mycelium's own folder, and prints what
/// it did with each kind; it ends badly where the branch isn't
/// fetched, its tip is signed by none of the signers the run is held
/// to, or it holds what isn't a record to lay, and where this
/// machine couldn't tell or lay one, which it says after the lines,
/// whoever reads them.
fn records(
    remote: &str,
    branch: &str,
    line: Option<&str>,
    signers: Option<&Path>,
    into: PathBuf,
) -> io::Result<ExitCode> {
    use mycelium::follow::laid;
    let own = place::state().join("records");
    let mut published =
        laid::Branch::fetched(&own, remote, branch, line, signers).map_err(io::Error::other)?;
    let given = laid::Given {
        into,
        staged: own.join("staged"),
    };
    let did = laid::lay(&given, &mut published);
    let lines = did.iter().filter_map(|did| did.as_ref().ok());
    let failed = lines.clone().any(laid::Line::failed);
    let printed = lines.cloned().try_for_each(|line| print_line(&line));
    let faults = did.iter().filter_map(|did| did.as_ref().err());
    let faults = faults.map(String::as_str).collect::<Vec<_>>();
    if !faults.is_empty() {
        return Err(io::Error::other(faults.join("; ")));
    }
    match printed {
        // A run that failed ends badly though nobody reads its lines.
        Err(error) if !failed || error.kind() != io::ErrorKind::BrokenPipe => Err(error),
        _ if failed => Ok(ExitCode::FAILURE),
        _ => Ok(ExitCode::SUCCESS),
    }
}

/// Prints by `print` what a run did, a line a kind, and says how it
/// ended, whoever reads the lines: a reader that left ends a run well
/// only where the run itself went well.
fn followed(
    ran: mycelium::follow::Ran,
    print: impl FnMut(&mycelium::follow::Line) -> io::Result<()>,
) -> io::Result<ExitCode> {
    let printed = ran.lines.iter().try_for_each(print);
    // Said after what it did before, which a run that stops still did.
    // A stop that is itself a broken pipe is its node hanging up, and
    // is never read as the lines' reader having left.
    if let Some(stopped) = ran.stopped {
        return Err(match stopped.kind() {
            io::ErrorKind::BrokenPipe => io::Error::other(stopped),
            _ => stopped,
        });
    }
    let failed = ran.lines.iter().any(mycelium::follow::Line::failed);
    match printed {
        // A run that failed ends badly though nobody reads its lines.
        Err(error) if !failed || error.kind() != io::ErrorKind::BrokenPipe => Err(error),
        _ if failed => Ok(ExitCode::FAILURE),
        _ => Ok(ExitCode::SUCCESS),
    }
}

/// Prints what the node at `socket`, its own or the worker socket a
/// session on a room is told, holds for the cell asked of, a record
/// a line. A node that won't tell the asker to be that
/// cell, and one that isn't there to ask, doesn't know the ask or
/// wasn't started to answer it there, each end by a code of their own
/// with why on stderr, so a caller tells them from a run that failed.
/// A node that goes on the ask, or hasn't answered whole within a few
/// seconds of when it should, isn't there to ask either. Where no
/// node answers at all, `unasked` says first why a worker socket this
/// process was told wasn't asked.
fn sensed(socket: &Path, asked: SensedAsked, unasked: Option<&str>) -> io::Result<ExitCode> {
    let ended = |exit: Exit, why: &str| {
        tell!("mycelium: {why}");
        Ok(ExitCode::from(exit.code()))
    };
    // A wait is answered when it ends, so it is waited out and then
    // as long as any answer is.
    let within = SWARM_WITHIN + std::time::Duration::from_secs(asked.wait.map_or(0, u64::from));
    let mut client = match Client::connect_whole_within(socket, within, SENSED_AT_MOST) {
        Ok(client) => client,
        Err(error) => {
            say_unasked(&error, unasked);
            return ended(Exit::Unavailable, &error.to_string());
        }
    };
    let (cell, after) = (asked.cell, asked.after);
    // A wait is an ask of its own, so a node that can't wait refuses
    // it: one that answered at once would read as nothing having
    // moved, and a caller that waits again would ask on and on.
    let request = match asked.wait {
        Some(within) => Request::SensedWithin {
            cell,
            after,
            within,
        },
        None => Request::Sensed { cell, after },
    };
    let reply = match answered(&mut client, &request) {
        Ok(reply) => reply,
        Err(cut) => {
            let gone = node_went(&cut.error);
            let why = went(cut, socket, "the ask", within).error;
            if gone {
                return ended(Exit::Unavailable, &why.to_string());
            }
            return Err(why);
        }
    };
    match reply {
        Ok(Response::Sensed(records)) => {
            let mut lines = Vec::new();
            for record in &records {
                writeln!(lines, "{record}")?;
            }
            io::stdout().lock().write_all(&lines)?;
            Ok(ExitCode::SUCCESS)
        }
        Ok(Response::Unheld(why)) => ended(Exit::Refused, &why),
        Err(why) if why.starts_with(NO_SUCH_ASK) => ended(
            Exit::Unavailable,
            &format!(
                "the node here was started before it said what a cell senses through its \
                 worker socket: restart it on this build ({why})"
            ),
        ),
        Err(why) if why.starts_with(mycelium::sense::WORKER_SOCKET_SHUT) => {
            ended(Exit::Unavailable, &why)
        }
        Err(why) if why.starts_with("not a request") => ended(
            Exit::Unavailable,
            if asked.wait.is_some() {
                "this machine's node is of a build that can't wait on what a cell senses"
            } else {
                "this machine's node is of a build that keeps nothing for a cell's senses"
            },
        ),
        Err(why) => Err(io::Error::other(why)),
        Ok(other) => Err(io::Error::other(format!(
            "the node answered what a cell senses with {other:?}"
        ))),
    }
}

/// Which source's units a reader hands over.
#[derive(clap::Args)]
struct ReceptorFound {
    /// The source, as a sense's unit opens with it, such as `changes`.
    source: String,
}

/// The most of a reader's input that is read, in bytes.
const FOUND_AT_MOST: u64 = 64 << 20;

/// How long a node has to read one saying of what was found, and then
/// to answer it: it takes a saying's lines in well under a second, so
/// one this long silent isn't taking them.
const FOUND_WITHIN: std::time::Duration = std::time::Duration::from_secs(10);

/// The most bytes a node's answer to a saying is read to: a count and
/// a few reasons, so one longer is no answer.
const FOUND_ANSWER_AT_MOST: u64 = 1 << 20;

/// The most bytes a node's answer of what a cell senses is read to: as
/// much as a node keeps of what every cell on its machine does.
const SENSED_AT_MOST: u64 = 16 << 20;

/// The deepest a line of what was found may nest its lists and
/// objects. No source's line nests past a list in its fields, and a
/// node reads a saying only so deep: a line far deeper, said with the
/// rest, makes the whole saying one it can't read.
const DEEPEST_LINE: usize = 16;

/// Whether `value` nests lists and objects deeper than `most`.
fn nests_past(value: &serde_json::Value, most: usize) -> bool {
    let past = |inner: &serde_json::Value| most == 0 || nests_past(inner, most - 1);
    match value {
        serde_json::Value::Array(items) => most == 0 || items.iter().any(past),
        serde_json::Value::Object(fields) => most == 0 || fields.values().any(past),
        _ => false,
    }
}

/// Whether `error`, of an ask, is the node having gone or said
/// nothing in time, and no answer that couldn't be read.
fn node_went(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::UnexpectedEof
            | io::ErrorKind::BrokenPipe
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::WouldBlock
            | io::ErrorKind::TimedOut
    )
}

/// Whether `error` is a wait that ran out, which the system names
/// without the node or the wait.
fn timed_out(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

/// The node's answer to `request`, or why none came and whether the
/// request went whole. One is read even behind a request that broke
/// off, where the node refused it unread before it hung up and its
/// refusal is there to read; behind one the node held and never read
/// whole in time, nothing is.
fn answered(client: &mut Client, request: &Request) -> Result<Reply, Cut> {
    let Err(broke) = client.say(request) else {
        return client.hear().map_err(|error| Cut { error, sent: true });
    };
    let unread = |error| Cut { error, sent: false };
    if timed_out(&broke) {
        return Err(unread(broke));
    }
    client.hear().map_err(|_| unread(broke))
}

/// `cut`, no answer of the node at `socket`, in words that name it:
/// that it didn't read `what` or answer within `within`, hung up
/// before it read `what` whole, or hung up unanswered. What the
/// client itself says of an answer keeps its words, the socket after.
fn went(cut: Cut, socket: &Path, what: &str, within: std::time::Duration) -> Cut {
    let Cut { error, sent } = cut;
    let at = socket.display();
    let said = match (timed_out(&error), sent) {
        (true, true) => format!("the node at {at} didn't answer within {within:?}"),
        (true, false) => format!("the node at {at} didn't read {what} within {within:?}"),
        (false, false) => format!("the node at {at} hung up before it read {what} whole: {error}"),
        (false, true) if error.get_ref().is_some() => format!("{error}: it was asked at {at}"),
        (false, true) => format!("the node at {at} hung up unanswered: {error}"),
    };
    Cut {
        error: io::Error::new(error.kind(), said),
        sent,
    }
}

/// Says `unasked`, why a worker socket this process was told wasn't
/// asked, where `error`, a run's failure, is no node answering: said
/// before the failure, which names a node's socket and nothing of the
/// one told.
fn say_unasked(error: &io::Error, unasked: Option<&str>) {
    let none = error.to_string().starts_with("no node answers at");
    if let Some(unasked) = unasked.filter(|_| none) {
        tell!("mycelium: {unasked}");
    }
}

/// The lines of a reader's input that are never said to a node.
#[derive(Default)]
struct Unsaid {
    /// Those that were no JSON.
    unread: usize,
    /// Those nested deeper than [`DEEPEST_LINE`].
    deep: usize,
}

/// Hands the node at `socket`, its own or the worker socket a room's
/// reader is told, what the lines of `input` say the
/// units of `source` hold, as many at once as a node takes and as many
/// sayings a connection as a worker socket answers, and prints what
/// became of them. A line that is no JSON, or nests deeper than a
/// node reads, is counted refused here and the rest still go; any
/// refused, here or by the node, fails the run once all were handed
/// over, each reason said once. A reading cut short part way fails
/// saying how far it got ([`cut_short`]), and prints no sum. The
/// node is given [`FOUND_WITHIN`] to read each saying and again to
/// answer it, so no reading waits on it without end.
fn receptor_found(socket: &Path, source: &str, input: impl io::Read) -> io::Result<()> {
    use std::io::BufRead as _;
    let source = mycelium::sense::source(source).map_err(asked_wrongly_by)?;
    let mut lines = Vec::new();
    let mut unsaid = Unsaid::default();
    for line in io::BufReader::new(input.take(FOUND_AT_MOST)).lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(line) if nests_past(&line, DEEPEST_LINE) => unsaid.deep += 1,
            Ok(line) => lines.push(line),
            Err(_) => unsaid.unread += 1,
        }
    }
    let mut client = Client::connect_whole_within(socket, FOUND_WITHIN, FOUND_ANSWER_AT_MOST)?;
    let mut took = Took::default();
    let sayings = lines.chunks(mycelium::sense::changes::MOST_AT_ONCE);
    for (said, saying) in sayings.enumerate() {
        say_found(&mut client, socket, said, source, saying, &mut took)
            .map_err(|cut| cut_short(cut, &took, saying.len(), lines.len(), &unsaid))?;
    }
    let refused = took.refused + unsaid.unread + unsaid.deep;
    writeln!(io::stdout().lock(), "{}", took.sum(refused))?;
    if refused == 0 {
        return Ok(());
    }
    let mut reasons = took.why;
    if unsaid.unread > 0 {
        reasons.insert("a line is one JSON object".to_owned());
    }
    if unsaid.deep > 0 {
        reasons.insert(format!("a line nests no deeper than {DEEPEST_LINE}"));
    }
    let reasons: Vec<String> = reasons.into_iter().collect();
    Err(io::Error::other(format!(
        "{refused} of what was found was refused: {}",
        reasons.join("; ")
    )))
}

/// What a node answered of the lines a reader said to it so far.
#[derive(Default)]
struct Took {
    /// The lines it answered for.
    lines: usize,
    /// Those whose units moved, or were first read.
    moved: usize,
    /// Those whose units hold what they held.
    same: usize,
    /// Those of a unit no cell there senses.
    unwanted: usize,
    /// Those it refused, which counts none this command never said.
    refused: usize,
    /// Why it refused them, each reason once.
    why: BTreeSet<String>,
}

impl Took {
    /// What became of the lines, `refused` of them refused.
    fn sum(&self, refused: usize) -> String {
        let Self {
            moved,
            same,
            unwanted,
            ..
        } = self;
        format!("moved {moved}, same {same}, unwanted {unwanted}, refused {refused}")
    }
}

/// A saying that got no answer to count: why, and whether it was sent
/// with no refusal coming back, when the node may have taken its lines
/// all the same.
struct Cut {
    /// Why no count came of it.
    error: io::Error,
    /// Whether it was sent and not refused.
    sent: bool,
}

/// The failure of a reading that `cut` ended part way, the saying it
/// ended on holding `last` of the `all` lines there were to say and
/// `unsaid` more being no JSON or nested too deep. What a node took is told to cells
/// already, and said again it is found as it was: so where any was
/// taken, or may have been, the failure says how far the reading got,
/// for a caller not to read it as none. What the node refused is kept
/// apart from what this command never said to it. It is a failure of
/// the node's socket and never of this command's output, so it keeps
/// no kind that reads as the output's reader having gone.
fn cut_short(cut: Cut, took: &Took, last: usize, all: usize, unsaid: &Unsaid) -> io::Error {
    let maybe = if cut.sent { last } else { 0 };
    // A wait that ran out is said with how far it got even where that
    // is nowhere: a caller that waited it out isn't left to guess.
    if took.lines == 0 && maybe == 0 && !timed_out(&cut.error) {
        return cut.error;
    }
    let mut far = Vec::new();
    if took.lines > 0 {
        let why: Vec<&str> = took.why.iter().map(String::as_str).collect();
        let why = if why.is_empty() {
            String::new()
        } else {
            format!(": {}", why.join("; "))
        };
        far.push(format!(
            "before that the node took {} lines ({}{why})",
            took.lines,
            took.sum(took.refused)
        ));
    }
    if maybe > 0 {
        far.push(format!("the last saying, of {maybe}, may be taken too"));
    }
    far.push(format!("not taken: {}", all - took.lines - maybe));
    if unsaid.unread > 0 {
        far.push(format!("no JSON: {}", unsaid.unread));
    }
    if unsaid.deep > 0 {
        far.push(format!("nested too deep: {}", unsaid.deep));
    }
    io::Error::other(format!("{}; {}", cut.error, far.join("; ")))
}

/// Says the `lines` a reader found of `source` to the node `client`
/// reaches at `socket`, the saying numbered `said` of its reading, and
/// adds its answer to `took`. A worker socket answers so many sayings
/// a connection and no more, so each next lot is said on a fresh one;
/// and one of a node from before it took a saying is told as that,
/// the node's own words after. A saying the node refused, or never
/// read whole, or that no connection was made for, is one it took
/// nothing of; one that went whole and was answered by no count, the
/// node going, saying nothing in time or saying something else, it
/// may have taken, as it may one whose taking it says failed part
/// way. A refusal the node left behind a saying that broke off is
/// read, and is the answer.
fn say_found(
    client: &mut Client,
    socket: &Path,
    said: usize,
    source: &str,
    lines: &[serde_json::Value],
    took: &mut Took,
) -> Result<(), Cut> {
    let cut = |sent: bool| move |error: io::Error| Cut { error, sent };
    if said > 0 && said.is_multiple_of(mycelium::sense::MOST_SAYINGS) {
        *client = Client::connect_whole_within(socket, FOUND_WITHIN, FOUND_ANSWER_AT_MOST)
            .map_err(cut(false))?;
    }
    let found = Request::Found {
        source: source.to_owned(),
        lines: lines.to_vec(),
    };
    let reply =
        answered(client, &found).map_err(|cut| went(cut, socket, "a saying", FOUND_WITHIN))?;
    match reply {
        Ok(Response::Found {
            moved,
            same,
            unwanted,
            refused,
            why,
        }) => {
            took.lines += lines.len();
            took.moved += moved;
            took.same += same;
            took.unwanted += unwanted;
            took.refused += refused;
            took.why.extend(why);
            Ok(())
        }
        Ok(other) => Err(cut(true)(io::Error::other(format!(
            "the node answered what was found with {other:?}"
        )))),
        Err(why) if why.starts_with(NO_SUCH_ASK) => Err(cut(false)(io::Error::other(format!(
            "the node here was started before it took what was found through its worker \
             socket: restart it on this build ({why})"
        )))),
        Err(why) if why.starts_with(mycelium::sense::TAKING_FAILED) => {
            Err(cut(true)(io::Error::other(why)))
        }
        Err(why) => Err(cut(false)(io::Error::other(why))),
    }
}

/// Which source's cover a receptor asks.
#[derive(clap::Args)]
struct ReceptorWants {
    /// The source, as a sense's unit opens with it: an interface such
    /// as `changes`, 1 to 16 lowercase letters.
    source: String,
}

/// Prints the cover of `source` that the node at `socket` holds, a unit
/// a line, asked of the worker socket `roomed` where this process is
/// told one and has no node's socket, as a room's reader hasn't. Only
/// a word that can't be a source is asked wrongly; the node failing,
/// whatever way, is the run's failure. Every unit is read before any
/// is printed and they go in one write, so only a write that itself
/// fails part way leaves lines behind a run that failed.
fn receptor_wants(socket: &Path, roomed: Option<&Path>, source: &str) -> io::Result<()> {
    let source = mycelium::sense::source(source).map_err(asked_wrongly_by)?;
    let units = match roomed {
        Some(worker) => mycelium::sense::wanted_roomed(worker, source, SWARM_WITHIN)?,
        None => mycelium::sense::wanted(socket, source, SWARM_WITHIN)?,
    };
    let mut lines = Vec::new();
    for unit in &units {
        writeln!(lines, "{unit}")?;
    }
    io::stdout().lock().write_all(&lines)
}

/// How a receptor says it stands: counts and times, and for GitHub and
/// calls the changes or events it names.
#[derive(clap::Args)]
struct ReceptorSaid {
    /// What it senses: slack, mail, calendar, calls, reviews, github or
    /// messages; or changes, or a source its node's table of senses
    /// says, 1 to 16 lowercase letters, which its node serves only
    /// where the table says it.
    #[arg(value_parser = receptor_source)]
    source: String,
    /// How it stands.
    #[arg(long, value_parser = ["reading", "quiet", "failing", "off"])]
    state: String,
    /// Signals it brought in in the last hour.
    #[arg(long, default_value_t = 0)]
    hour: u32,
    /// Signals it brought in today.
    #[arg(long, default_value_t = 0)]
    today: u32,
    /// Of today's, those addressed to its person.
    #[arg(long, default_value_t = 0)]
    addressed: u32,
    /// How often it reads, in seconds.
    #[arg(long)]
    every: u32,
    /// The process that keeps it, which the node marks it off without.
    #[arg(long)]
    pid: u32,
    /// Mycelium's own folder, if not where it goes by default.
    #[arg(long = "state-folder")]
    state_folder: Option<PathBuf>,
    /// An owner whose changes it may name with `--item`, repeated for
    /// each. Named at all, its items are written whole, so none clears
    /// them. Only GitHub's, Slack's and the reviews receptor name
    /// changes; calls' names events.
    #[arg(long = "owner", value_name = "OWNER")]
    owners: Vec<String>,
    /// A change asking the person's review, as `owner/name#N`, repeated
    /// for each; its owner must be named with `--owner`. GitHub's
    /// receptor may say who wrote it, as `owner/name#N@LOGIN`, and
    /// the reviews receptor as `owner/name#N@ADDRESS`.
    #[arg(long = "item", value_name = "CHANGE", requires = "owners")]
    items: Vec<String>,
    /// A calendar event a call's summary is written for, by its id,
    /// repeated for each. Calls' receptor alone names events, and its
    /// items are written whole each time it says it reads or is quiet,
    /// so one not named again is gone.
    #[arg(long = "event", value_name = "EVENT")]
    events: Vec<String>,
}

/// `said` where a receptor may be of the source it names, as
/// [`mycelium::receptor::Source::of`] judges it.
fn receptor_source(said: &str) -> Result<String, String> {
    mycelium::receptor::Source::of(said)
        .map(|_| said.to_owned())
        .ok_or_else(|| {
            "a receptor is of slack, mail, calendar, calls, reviews, github, messages or \
             changes, or of a source its node's table of senses says, 1 to 16 lowercase \
             letters, and never of sensed, mycelium or node, which no source goes by"
                .to_owned()
        })
}

/// Writes how the receptor `said` stands for `realm`, saying where, and
/// what it keeps: the changes of a receptor that names them, GitHub's,
/// Slack's or the reviews one, when it names its owners, and calls'
/// events whenever it says it reads or is quiet. A calls
/// receptor failing or off leaves its events as they stood, since what
/// it couldn't read says nothing of which calls stand, and wiping them
/// would feed each claiming cell again once it reads.
///
/// Each item, and the record, is judged before anything is written, so
/// one refused leaves both files as they were.
fn receptor_said(said: ReceptorSaid, realm: String) -> io::Result<()> {
    use mycelium::receptor::{self, Counts, Record, Source, State};
    let word = |what: &str, value: &str| {
        serde_json::from_value(serde_json::Value::from(value))
            .map_err(|_| asked_wrongly_by(format!("{value:?} is no receptor's {what}")))
    };
    let source = Source::of(&said.source)
        .ok_or_else(|| asked_wrongly_by(format!("{:?} is no receptor's source", said.source)))?;
    let state: State = word("state", &said.state)?;
    let keeps_none = |what: &str| {
        asked_wrongly_by(match source {
            // `changes` is one of these, and "keeps no changes" of it
            // would read as its reading none.
            Source::Said(_) => format!(
                "a receptor of {} names no {what}: it feeds no cell an item",
                source.name()
            ),
            _ => format!("the {} receptor keeps no {what}", source.name()),
        })
    };
    let names_changes = matches!(source, Source::Github | Source::Slack | Source::Reviews);
    if !names_changes && !said.owners.is_empty() {
        return Err(keeps_none("changes"));
    }
    if source != Source::Calls && !said.events.is_empty() {
        return Err(keeps_none("events"));
    }
    // Every event is judged, whatever the state, so a title passed as one
    // is refused on any say; only a reading or quiet one writes them,
    // since a failing or off receptor can't say which calls stand.
    let events = said
        .events
        .iter()
        .map(|event| {
            mycelium::feed::event_of(event)
                .map(|named| (named, mycelium::feed::Reason::SummaryWritten, None))
                .map_err(|error| asked_wrongly_by(error.to_string()))
        })
        .collect::<io::Result<Vec<_>>>()?;
    let items = match source {
        _ if names_changes && !said.owners.is_empty() => Some(
            said.items
                .iter()
                .map(|item| {
                    mycelium::feed::change_by(item, &said.owners)
                        .map(|(named, login)| (named, mycelium::feed::Reason::ReviewAsked, login))
                        .map_err(|error| asked_wrongly_by(error.to_string()))
                })
                .collect::<io::Result<Vec<_>>>()?,
        ),
        Source::Calls if matches!(state, State::Reading | State::Quiet) => Some(events),
        _ => None,
    };
    let now = jiff::Timestamp::now();
    let record = Record {
        source,
        realm,
        state,
        since: now,
        read_at: now,
        every: said.every,
        pid: said.pid,
        started: receptor::started_at(said.pid),
        counts: Counts {
            hour: said.hour,
            today: said.today,
            addressed: said.addressed,
        },
    };
    let folder = receptor::folder(&said.state_folder.unwrap_or_else(place::state));
    let realm = record.realm.clone();
    // The round and counts are the words' own, so bounds they break are
    // asked wrongly; whether the process lives is judged after, by admits.
    receptor::sound(&record).map_err(|error| asked_wrongly_by(error.to_string()))?;
    receptor::admits(&record, &realm, &receptor::Here)?;
    // The items go first, so the node, woken by the record, reads the
    // items it was written beside rather than those before them. Who
    // wrote a change is the writer's alone to judge, and what it
    // refuses of that was asked wrongly.
    let kept = items
        .map(|items| mycelium::feed::write_by(&folder, source, &realm, &items, now))
        .transpose()
        .map_err(|error| {
            if mycelium::feed::is_missaid(&error) {
                asked_wrongly_by(error.to_string())
            } else {
                error
            }
        })?;
    let written = receptor::write(&folder, &realm, record, &receptor::Here)?;
    writeln!(io::stdout().lock(), "{}", written.display())?;
    if let Some(kept) = kept {
        writeln!(io::stdout().lock(), "{}", kept.display())?;
    }
    Ok(())
}

#[derive(clap::Args)]
struct TimingsAsked {
    /// How many hours back to read.
    #[arg(long, default_value_t = 24)]
    hours: u16,
    #[command(flatten)]
    here: Here,
}

#[derive(clap::Args)]
struct PlacementsAsked {
    /// How many hours back to judge; the log holds about 72.
    #[arg(long, default_value_t = 1)]
    hours: u16,
    /// A JSON file of weights to place the kept starts again under.
    #[arg(long, value_name = "WEIGHTS")]
    replay: Option<PathBuf>,
    #[command(flatten)]
    here: Here,
}

#[derive(clap::Args)]
struct WebAsked {
    /// The quest whose web it is, such as `QEST-20261112-HARBOR`.
    quest: String,
    /// The quests' scratch folders, if not where the harness keeps them.
    #[arg(long)]
    scratch: Option<PathBuf>,
    /// This machine's name, which writes its own file, if not the system's.
    #[arg(long)]
    machine: Option<String>,
    #[command(subcommand)]
    act: WebAct,
}

/// What a person asks of the swarm, in the words they typed after it.
#[derive(Debug, PartialEq, Eq)]
enum SwarmAsked {
    /// Every team, or the one named.
    Show(Option<String>),
    /// Words said to a team or a session, as the person: after the turn
    /// under way, or `now`, into it.
    Say {
        name: String,
        words: String,
        now: bool,
    },
    /// A team's sessions, or one session, paused.
    Pause(String),
    /// A team's paused sessions, or one session, resumed.
    Resume(String),
}

/// The swarm's acts, in the words that ask for them.
const SWARM_ACTS: [&str; 3] = ["say", "pause", "resume"];

/// What `words` ask of the swarm. Every word that isn't an act names the
/// team, so a name of several words needs no quotes, and a leading `team`
/// is the person saying what follows, not a name. An act first names its
/// team in the one word after it; the team's words first name it whole.
fn swarm_asked(words: &[String]) -> Result<SwarmAsked, String> {
    let words = match words.split_first() {
        Some((first, rest)) if first.eq_ignore_ascii_case("team") => rest,
        _ => words,
    };
    let act = |word: &String| SWARM_ACTS.contains(&word.to_lowercase().as_str());
    let Some(at) = words.iter().position(act) else {
        return Ok(SwarmAsked::Show(
            (!words.is_empty()).then(|| words.join(" ")),
        ));
    };
    let (name, rest) = if at == 0 {
        let Some((name, rest)) = words[1..].split_first() else {
            return Err(format!("{} which team?", words[0]));
        };
        (name.clone(), rest)
    } else {
        (words[..at].join(" "), &words[at + 1..])
    };
    match (words[at].to_lowercase().as_str(), rest) {
        ("say", []) => Err(format!("say what to {name}?")),
        // A first word `now` sends the rest into the turn under way.
        ("say", [first, said @ ..]) if first.eq_ignore_ascii_case("now") => {
            if said.is_empty() {
                Err(format!("say what to {name} now?"))
            } else {
                Ok(SwarmAsked::Say {
                    name,
                    words: said.join(" "),
                    now: true,
                })
            }
        }
        ("say", said) => Ok(SwarmAsked::Say {
            name,
            words: said.join(" "),
            now: false,
        }),
        ("pause", []) => Ok(SwarmAsked::Pause(name)),
        ("resume", []) => Ok(SwarmAsked::Resume(name)),
        (act, more) => Err(format!("{act} takes only a team, not {}", more.join(" "))),
    }
}

#[derive(Subcommand)]
enum WebAct {
    /// Says a murmur into the web.
    ///
    /// A murmur is a line of intent for whoever heeds it. This prints the
    /// event, whose id ties and settles it.
    #[command(after_help = "Example:\n  mycelium web QEST-20261112-HARBOR say look at the tide")]
    Say {
        /// Its words.
        #[arg(required = true)]
        words: Vec<String>,
        /// Who says it, such as a session's address.
        #[arg(long)]
        by: Option<String>,
    },
    /// Ties one thing to another.
    ///
    /// Either may be a murmur's id, a quest's or a change's. This prints
    /// the event.
    #[command(after_help = "Example:\n  mycelium web QEST-20261112-HARBOR tie skiff-12 skiff-9")]
    Tie {
        /// What it ties.
        from: String,
        /// What it's tied to.
        to: String,
        /// How, such as `about`.
        #[arg(long)]
        how: Option<String>,
        /// Who ties it.
        #[arg(long)]
        by: Option<String>,
    },
    /// Settles a murmur, saying how.
    ///
    /// This prints the event.
    #[command(after_help = "Example:\n  mycelium web QEST-20261112-HARBOR settle skiff-12 filed")]
    Settle {
        /// The murmur's id.
        of: String,
        /// How, such as `filed` or `let go`.
        how: String,
        /// Who settles it.
        #[arg(long)]
        by: Option<String>,
    },
    /// Folds every machine's events into one file.
    ///
    /// The file is written whole, as a page reads it, and this prints
    /// whether it wrote; with `--every`, again each so many seconds until
    /// stopped, writing only when it says something new.
    #[command(after_help = "Example:\n  mycelium web QEST-20261112-HARBOR fold --into web.json")]
    Fold {
        /// The file it's written to.
        #[arg(long)]
        into: PathBuf,
        /// Seconds between folds, if it keeps folding.
        #[arg(long)]
        every: Option<u64>,
    },
}

#[derive(clap::Args)]
struct Here {
    /// The harness mesh's folders, if not where the harness keeps them.
    #[arg(long)]
    mesh: Option<PathBuf>,
    /// The sessions' steer inboxes, if not where the harness keeps them.
    #[arg(long)]
    steer: Option<PathBuf>,
    /// The quests' waiting files, if not where the launcher keeps them.
    #[arg(long)]
    waiting: Option<PathBuf>,
    /// This machine's name, if not the system's.
    #[arg(long)]
    machine: Option<String>,
    /// Mycelium's own folder, if not where it goes by default.
    #[arg(long)]
    state: Option<PathBuf>,
}

fn main() -> ExitCode {
    let Command {
        realm,
        socket,
        action,
    } = match Command::try_parse() {
        Ok(command) => command,
        Err(error) => return asked_wrongly(&error),
    };
    let Some(action) = action else {
        return bare();
    };
    // Before any realm is asked for, since a plain run asks it before
    // saying its realm.
    if let Action::KeptPath {
        home,
        given_home,
        path,
    } = &action
    {
        return kept_path([home, given_home].map(std::ffi::OsString::as_os_str), path);
    }
    match run(realm, socket, action) {
        Ok(code) => code,
        Err(error) if reader_left(&error, io::stdout()) => ExitCode::SUCCESS,
        Err(error) => {
            // Said where nobody reads any more, as a caller's `2>&1 | head`
            // leaves it, the failure still ends as one rather than a panic.
            // Its one line is what the tests and callers read, so it stays
            // as it was, marked an error only where stderr is the
            // journal's, which takes the mark off; it ends 1, the shared
            // table's `failed`, or 64, its `usage`, where the words asked
            // what can't be done. It is escaped whole, newlines too, since
            // the error often quotes a far node's answer.
            let mark = if Environment::here().journal {
                "<3>"
            } else {
                ""
            };
            tell!("{mark}mycelium: {error}");
            let exit = if is_asked_wrongly(&error) {
                Exit::Usage
            } else {
                Exit::Failed
            };
            ExitCode::from(exit.code())
        }
    }
}

/// `said` with each line marked an error, as the journal reads a line
/// starting `<3>`, each line ended.
fn journal_marked(said: &str) -> String {
    said.lines().fold(String::new(), |mut marked, line| {
        marked.push_str("<3>");
        marked.push_str(line);
        marked.push('\n');
        marked
    })
}

/// Why the words of a command line clap read ask what can't be done, as
/// holds' `--tree` given to a hold that isn't ending: a wrong ask that
/// mycelium, not clap, tells, so it ends 64 as clap's do.
#[derive(Debug)]
struct AskedWrongly(String);

impl std::fmt::Display for AskedWrongly {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AskedWrongly {}

/// The error that says the command line asked wrongly, and `why`.
fn asked_wrongly_by(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, AskedWrongly(why.into()))
}

/// Whether `error` is one [`asked_wrongly_by`] made.
fn is_asked_wrongly(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|inner| inner.downcast_ref::<AskedWrongly>().is_some())
}

/// What bare `mycelium` says, as core.nix's docs/commands.md has a bare
/// command say where it has no state of its own to show: what it is for,
/// an example and where its help is. It changes nothing, so it ends done.
fn bare() -> ExitCode {
    let said = "mycelium: a nimble core for agent networks\n\n\
                Example:\n  mycelium networks\n\n\
                Every command: mycelium --help\n";
    // Said where nobody reads any more, it has still been answered.
    let _ = io::stdout().lock().write_all(said.as_bytes());
    ExitCode::SUCCESS
}

/// How a command line clap won't read ends. Help and the version are
/// what was asked, so clap prints them on stdout, styled as it styles
/// them, and they end done; any other ask is a wrong one, ending 64 as
/// the shared table has it, rather than clap's own 2. A group of
/// commands asked with none of them gets its help on stderr, whether
/// clap says so itself or, as it does where a realm is set in the
/// environment and so counts as an argument given, says only that a
/// command is missing; a mistake is said as the kit says a failure. The
/// environment is read only here, so a command line that reads costs
/// nothing more.
fn asked_wrongly(error: &clap::Error) -> ExitCode {
    use clap::error::ErrorKind;
    let words = || -> Vec<String> {
        std::env::args_os()
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    };
    match error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            // Printed where nobody reads any more, it was still answered.
            let _ = error.print();
            ExitCode::SUCCESS
        }
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            let _ = error.print();
            ExitCode::from(Exit::Usage.code())
        }
        ErrorKind::MissingSubcommand => {
            group_helped(&mut reached(&words()).1, &Environment::here())
        }
        _ => {
            let words = words();
            let mut failure = mistake(error, &words);
            // A link key's line, `ssh --from` under the key's forced
            // command, is one this machine pinned rather than the dialler
            // typed, and the dialler passes the code on, so it fails. sshd
            // sets SSH_ORIGINAL_COMMAND under any forced command, and
            // every command it starts inherits it, so only a line reaching
            // `ssh` counts.
            if std::env::var_os("SSH_ORIGINAL_COMMAND").is_some()
                && reached(&words).0.last().is_some_and(|name| name == "ssh")
            {
                failure.exit = Exit::Failed;
            }
            ended(&failure, &Environment::here())
        }
    }
}

/// Ends with the help of `group`, a command asked with none of its own,
/// on stderr, styled where the kit would ink stderr, ending 64.
fn group_helped(group: &mut clap::Command, environment: &Environment) -> ExitCode {
    let help = group.render_help();
    let inks = Pen::new(
        Ink::decide(environment.stderr, Colour::Auto, environment),
        None,
    )
    .inks();
    let said = if inks {
        help.ansi().to_string()
    } else {
        help.to_string()
    };
    // Said where nobody reads any more, it was still asked wrongly.
    let _ = io::stderr().lock().write_all(said.as_bytes());
    ExitCode::from(Exit::Usage.code())
}

/// The command a command line was asking, such as `mycelium forge serve`,
/// for an error of clap's that, as a wrong value's does, says no usage:
/// its words walked against the definition, each taken only where it is a
/// subcommand's name or alias there, an option's value passed over, up to
/// the first word that is neither. It stops at a command that takes words
/// of its own beside its subcommands, as `web` takes a quest before its
/// act, since a word there may be either. So it names only commands
/// mycelium has, whatever the words, and at worst the one above the one
/// asked, never another.
fn asked_of(words: &[String]) -> String {
    reached(words).0.join(" ")
}

/// The names [`asked_of`] walks to, and the command it reaches.
fn reached(words: &[String]) -> (Vec<String>, clap::Command) {
    let mut command = Command::command();
    command.build();
    let mut asked = vec![command.get_name().to_owned()];
    let mut words = words.iter().skip(1);
    while let Some(word) = words.next() {
        if word == "--" {
            break;
        }
        if let Some(flag) = word.strip_prefix('-') {
            let takes = |arg: &clap::Arg| arg.get_action().takes_values();
            let valued = match flag.strip_prefix('-') {
                Some(long) if !long.contains('=') => command
                    .get_arguments()
                    .any(|arg| arg.get_long() == Some(long) && takes(arg)),
                Some(_) => false,
                None => {
                    let mut letters = flag.chars();
                    let (Some(letter), None) = (letters.next(), letters.next()) else {
                        continue;
                    };
                    command
                        .get_arguments()
                        .any(|arg| arg.get_short() == Some(letter) && takes(arg))
                }
            };
            if valued {
                words.next();
            }
            continue;
        }
        if command.get_positionals().next().is_some() {
            break;
        }
        let Some(sub) = command.find_subcommand(word).cloned() else {
            break;
        };
        asked.push(sub.get_name().to_owned());
        command = sub;
    }
    (asked, command)
}

/// A mistake as the kit says one: clap's whole message, every line and
/// tip of its own (the argument it wants, the values it takes, what was
/// meant), as what failed, and the help of the command it was reading as
/// what to try. clap writes its message, then a blank line and the
/// command's usage, then where its help is, so the message is what comes
/// before the last copy of that usage: a value holding a line break is
/// within the message, and can't stand for the usage that follows it.
/// Nothing of the message is split out again, so a value clap quotes
/// back can't make a part of its own. The command to try is clap's usage,
/// which it writes from the definition, where its error holds one, and
/// else [`asked_of`] the command line's `words`.
fn mistake(error: &clap::Error, words: &[String]) -> Failure {
    use clap::error::{ContextKind, ContextValue};
    let rendered = error.render().to_string();
    let usage = match error.get(ContextKind::Usage) {
        Some(ContextValue::StyledStr(usage)) => Some(usage.to_string()),
        _ => None,
    };
    let message = usage
        .as_deref()
        .and_then(|usage| rendered.rfind(&format!("\n\n{usage}")))
        .or_else(|| rendered.rfind("\n\nFor more information"))
        .map_or(rendered.as_str(), |end| &rendered[..end]);
    let message = message.strip_prefix("error: ").unwrap_or(message);
    let what = message
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let command = usage.as_deref().map_or_else(
        || asked_of(words),
        |usage| {
            // The command's own words, up to its first option or argument.
            usage
                .trim_start()
                .trim_start_matches("Usage:")
                .split_whitespace()
                .take_while(|word| !word.starts_with(['[', '<', '-']))
                .collect::<Vec<_>>()
                .join(" ")
        },
    );
    Failure::new(Exit::Usage, what).try_this(format!("{command} --help"))
}

/// Ends with `failure`, said on stderr as the kit says one, each line
/// marked an error where stderr is the journal's, as the node's is, and
/// with its exit from the shared table. Said where nobody reads any more,
/// as a caller's `2>&1 | head` leaves it, it still ends as a failure.
fn ended(failure: &Failure, environment: &Environment) -> ExitCode {
    let pen = Pen::new(
        Ink::decide(environment.stderr, Colour::Auto, environment),
        terminal_kit::ink::theme(environment).as_ref(),
    );
    let said = failure.text(&pen, Room::of_stderr(environment), false);
    let said = if environment.journal {
        journal_marked(&said)
    } else {
        said
    };
    let _ = io::stderr().lock().write_all(said.as_bytes());
    ExitCode::from(failure.code())
}

/// Says which folders of a plain run's `path` it keeps, and which it
/// drops, with `homes` taken off it ([`hold::kept_path`]).
fn kept_path(homes: [&std::ffi::OsStr; 2], path: &std::ffi::OsStr) -> ExitCode {
    let said = hold::kept_path::here(homes, path).said();
    match io::stdout().lock().write_all(&said) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tell!("mycelium: the path's judgement isn't said: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Whether `error` is `out`'s reader having gone, as when `| head` has
/// read all it wanted. The answer was taken as far as it was wanted, so
/// nothing is said and the command succeeds. A broken pipe while `out`
/// is still read is the node hanging up, and is said. A platform whose
/// gone reader polls as neither an error nor a hang-up, as macOS may,
/// has the error said too, which errs on the safe side.
fn reader_left(error: &io::Error, out: impl AsFd) -> bool {
    // A pipe's writing end polls as an error once nothing reads it, so
    // the look is at `out` itself rather than at whatever broke.
    error.kind() == io::ErrorKind::BrokenPipe && left(out)
}

/// Whether what read `out` has gone, as a pipe's writing end says
/// once nothing reads it: looked at now, waiting for nothing. Not
/// so of a file or a terminal, nor on a platform whose gone reader
/// polls as neither an error nor a hang-up, as macOS may.
fn left(out: impl AsFd) -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let mut looked = [PollFd::new(&out, PollFlags::OUT)];
    let now = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    poll(&mut looked, Some(&now)).is_ok()
        && looked[0]
            .revents()
            .intersects(PollFlags::ERR | PollFlags::HUP)
}

/// What `mycelium orchestrates` asks: to free a quest, to read what the
/// session claims where it names nothing, or else to claim what it names,
/// nothing where it forgets.
fn orchestrates(
    heads: Option<String>,
    quests: Vec<String>,
    forget: bool,
    free: Option<String>,
) -> Request {
    match free {
        Some(quest) => Request::Free { quest },
        None if heads.is_none() && quests.is_empty() && !forget => Request::Orchestrating,
        None => Request::Orchestrates { heads, quests },
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one arm per action, each handing it on, reads best as one table"
)]
fn run(realm: Option<String>, socket: Option<PathBuf>, action: Action) -> io::Result<ExitCode> {
    // The acts are the build's own and no realm's, so they are listed
    // with none said: a node asked to take this build runs it so, and may
    // hold no realm in its environment for it to read.
    if matches!(action, Action::Ssh { acts: true, .. }) {
        writeln!(io::stdout().lock(), "{}", mycelium::ssh::acts().join("\n"))?;
        return Ok(ExitCode::SUCCESS);
    }
    // Nor is the build this runs as any realm's: a far end asks it of
    // the program its search path names, with what a login sets and
    // nothing else of its environment.
    if matches!(action, Action::Ssh { runs: true, .. }) {
        let program = install::running()
            .ok_or_else(|| io::Error::other("this program can't say which build it runs as"))?;
        // Its bytes as they are, since a path need be no text.
        let mut out = io::stdout().lock();
        out.write_all(std::os::unix::ffi::OsStrExt::as_bytes(program.as_os_str()))?;
        out.write_all(b"\n")?;
        return Ok(ExitCode::SUCCESS);
    }
    // A link key's pinned line is no asker's words: its dialler passes the
    // code on, so a realm it gets wrong fails rather than being asked
    // wrongly, as a host its client asks for does.
    let pinned = matches!(action, Action::Ssh { from: Some(_), .. });
    let realm = realm
        .ok_or_else(|| asked_wrongly_by("say which realm, with --realm or MYCELIUM_REALM"))
        .and_then(realm_named)
        .map_err(|error| {
            if pinned {
                io::Error::new(io::ErrorKind::InvalidInput, error.to_string())
            } else {
                error
            }
        })?;
    let named = socket;
    let socket = named.clone().unwrap_or_else(|| place::reach(&realm));
    // A session on a room has no node socket, so what it reads of the
    // realm, and what it reads and says of what cells sense, is asked
    // of the worker socket its node named to it, where that is its
    // realm's; a sprout below its own hold goes there too, whatever
    // realm it names, as it always did.
    let said = std::env::var_os(hold::start::WORKER_SOCKET_SAID);
    let told = std::env::var("MYCELIUM_REALM").ok();
    let held = told_this_realm(&realm, told.as_deref());
    // A socket standing where the node's would, in the realm this
    // process is held in, is no node's where its own account owns it
    // and the node is another's.
    let own = worker_socket_for_reads(named.is_some(), &socket, said.clone());
    let past = (own.is_none() && named.is_none() && held)
        .then(|| worker_socket_past_own(&socket, said))
        .flatten();
    if let Some(past) = past.as_deref().filter(|_| asks_worker(&action)) {
        // Said of the commands that ask the worker socket alone: any
        // other still asks the socket that stands there.
        tell!(
            "mycelium: the socket at {} is this account's own and the node that holds this \
             process is another's, so it is passed over for that node's worker socket at {}; \
             name it with --socket to ask it",
            socket.display(),
            past.display()
        );
    }
    let worker = own.or(past);
    let roomed = worker.as_deref().filter(|_| held);
    let reads = roomed.unwrap_or(&socket);
    // A run that fails on no node answering names a node's socket that
    // isn't there, and nothing of the socket this process was told.
    let unasked = worker
        .as_deref()
        .filter(|_| !held && read_roomed(&action))
        .map(|unasked| {
            format!(
                "the worker socket at {} wasn't asked: it answers for the realm this process \
                 is held in, and MYCELIUM_REALM names {} where {realm} was asked",
                unasked.display(),
                told.as_deref().unwrap_or("no realm")
            )
        });
    if let Some(asked) = tree(&action) {
        let asked = asked.map_err(asked_wrongly_by)?;
        // A session on a room has no node socket, so the end it asks
        // of a hold goes to the worker socket its node named to it,
        // which ends only a lane its cell sprouted beside.
        if let (Tree::End(id, tree), Some(_)) = (&asked, roomed) {
            return end_started(id, *tree).map(|()| ExitCode::SUCCESS);
        }
        // Nor has it a socket that says what its node keeps.
        if let (Tree::HoldsKept, Some(_)) = (&asked, roomed) {
            return Err(io::Error::other(KEPT_ROOMED));
        }
        // Nor may it read the folder of holds, its node's alone, so
        // the hold it runs in is read of that node, beside what it
        // holds itself.
        if let (Tree::Holds | Tree::Held(_), Some(worker)) = (&asked, roomed) {
            let only = match &asked {
                Tree::Held(id) => Some(id.as_str()),
                _ => None,
            };
            return held_roomed(worker, &realm, only).map(|()| ExitCode::SUCCESS);
        }
        if let (Tree::Holds | Tree::Held(_), Some(why)) =
            (&asked, own_hold_unasked(named.is_some(), held))
        {
            tell!("{HOLD_UNREAD}: {why}");
        }
        let through = match asked {
            Tree::Machines(_) | Tree::Machine(..) => reads,
            _ => &socket,
        };
        let ended = match asked {
            // What answers is judged before it is asked what its node
            // keeps, and a place root chose is root's own trust.
            Tree::HoldsKept => {
                let placed = named.is_some() || place::login_runtime().is_some();
                kept_told(through, placed)
            }
            asked => in_tree(through, &realm, asked),
        };
        if let Err(error) = &ended {
            say_unasked(error, unasked.as_deref());
        }
        return ended;
    }
    let ran = match action {
        Action::Node(node) => run_node(*node, realm, named.as_deref()),
        Action::Link { here } => {
            let this = rustix::process::geteuid().as_raw();
            run_link(here, realm, socket, &Keyed::ByNone, REALM_AWAITED, this)
        }
        Action::Ssh {
            here,
            from: Some(from),
            keeps_copies,
            ..
        } => return run_asked(here, realm, socket, (from, keeps_copies)),
        Action::Ssh { from: None, .. } => {
            unreachable!("clap asks --from unless --acts or --runs, each answered before the realm")
        }
        // A session on a room may open none of its node's state, so
        // its share of a quest made there, to no machine by name,
        // is asked of the worker socket its node named to it.
        Action::Share(sharing) => match roomed.filter(|_| sharing.to.is_none()) {
            Some(worker) => share_own(worker, &sharing),
            None => share(sharing, realm, &socket),
        },
        Action::Unshare(unsharing) => unshare(unsharing, realm),
        Action::Carry {
            here,
            quest,
            to,
            why,
            itself,
        } => {
            // A session on a room has no node socket and may open
            // none of its node's state, so the carry it asks of
            // itself goes to the worker socket its node named to it.
            if let (true, Some(why), Some(worker)) = (itself, why.as_deref(), roomed) {
                return carry_own(worker, (&quest, &to), why).map(|()| ExitCode::SUCCESS);
            }
            let timings = timings_kept(&here);
            let (_, membership, shares) = open(here, realm)?;
            if why.is_none() && to == membership.machine {
                return carry_home(&socket, &quest, &to).map(|()| ExitCode::SUCCESS);
            }
            // A quest whose sessions run on another machine has no
            // step to run here: said with a reason and not of itself,
            // its carry is asked of this machine's node, which asks
            // the room its seat runs on.
            if let (Some(why), false) = (why.as_deref(), itself)
                && runs_elsewhere(&socket, &quest, &membership.machine)
            {
                return carry_for_a_reason(&socket, (&quest, &to), why).map(|()| ExitCode::SUCCESS);
            }
            let carrying = (quest.as_str(), membership.machine.as_str(), to.as_str());
            let session = std::env::var("PI_SESSION_ID").ok();
            let asked = match (why.as_deref(), itself) {
                (None, _) => carry::Asked::Person,
                (Some(why), false) => carry::Asked::Ordered(why),
                (Some(why), true) => carry::Asked::Itself {
                    session: session.as_deref().ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "a session carries itself from its own pi, which names it in \
                             PI_SESSION_ID",
                        )
                    })?,
                    why,
                },
            };
            carry(&socket, (shares, &timings), carrying, asked)
        }
        Action::Sessions(Lines) => print_read(reads, &Request::Sessions),
        // The node's own socket: a worker socket answers its named
        // reads alone, and this is none of them.
        Action::Shown(Lines) => print_read(&socket, &Request::Shown),
        // The node's own socket too: only the node knows its links.
        Action::Business(Lines) => print_business(&socket),
        Action::Rests(Lines) => print_rests(&socket),
        Action::Unanswered(output) => unanswered(reads, &output),
        Action::Said(Lines) => print_records(&socket, mycelium::words::KIND),
        Action::Health { here, lines: Lines } => health(reads, roomed.is_some(), here, realm),
        Action::HoldOff {
            here, far, minutes, ..
        } => {
            let this = rustix::process::geteuid().as_raw();
            hold_off(here, &socket, &far, minutes.unwrap_or(0), this)
        }
        Action::Balance(asked) => balance(reads, &realm, asked),
        Action::Pack(asked) => pack(reads, asked),
        Action::Placements(asked) => placements(reads, asked),
        Action::Timings(asked) => timings(&asked),
        Action::Swarm {
            words,
            output,
            names,
        } => in_swarm(&socket, &realm, &words, output.json(), names),
        Action::Networks(asked) => networks(&socket, worker.as_deref(), &realm, &asked),
        Action::Cells(asked) => cells(&socket, worker.as_deref(), &realm, &asked),
        Action::Forage(asked) => forage(reads, &asked),
        Action::Hyphae(HyphaeAsked { act }) => hyphae(&socket, roomed, act),
        Action::Receptors(ReceptorsAsked { act }) => match act {
            ReceptorAct::Say(said) => receptor_said(said, realm),
            ReceptorAct::Wants(asked) => receptor_wants(&socket, roomed, &asked.source),
            ReceptorAct::Found(found) => receptor_found(reads, &found.source, io::stdin().lock()),
        },
        Action::Sensed(asked) => return sensed(reads, asked, unasked.as_deref()),
        Action::Web(asked) => web(asked),
        Action::Offers(Lines) => print_reply(&socket, &Request::Offers),
        Action::Place { work, lines: Lines } => print_read(reads, &Request::Place(work.into())),
        Action::Update { machine } => print_reply(&socket, &Request::Update { machine }),
        Action::Stood {
            machine,
            lines: Lines,
        } => print_stood(reads, roomed.is_some(), machine),
        Action::Stands { sessions, output } => print_stands(reads, &sessions, output.json()),
        Action::Claims {
            folder,
            grace,
            output,
        } => print_claims(named.as_deref(), &folder, grace, output.json()),
        Action::Stays { machine, lift } => {
            let from = None;
            print_stays(
                &socket,
                mycelium::wire::Stay {
                    machine,
                    lift,
                    from,
                },
            )
        }
        Action::Stops { act } => return stops(&socket, act),
        Action::Take {
            machine,
            kind,
            path,
            onward,
            onward_to_all,
        } => {
            let take = Request::Take {
                machine,
                kind,
                path,
                from: None,
                passed: false,
                vouched: None,
                onward: onward_said(onward, onward_to_all)?,
            };
            print_reply(&socket, &take)
        }
        Action::Follow { records, kept } => return follow(&socket, records, kept),
        Action::Records {
            from,
            branch,
            line,
            signers,
            into,
        } => return records(&from, &branch, line.as_deref(), signers.as_deref(), into),
        Action::Starts {
            act,
            machine: Some(machine),
            lines: Lines,
        } => return starts_of(&socket, machine, act.into()),
        Action::Starts {
            act,
            machine: None,
            lines: Lines,
        } => print_reply(&socket, &Request::Starts { act: act.into() }),
        Action::Rooms {
            act,
            machine,
            lines: Lines,
        } => {
            let act = act.into();
            print_reply(&socket, &Request::Rooms { act, machine })
        }
        Action::Start(asked) => start(&socket, asked),
        Action::Sprout(asked) => sprout(
            &socket,
            worker.as_deref(),
            (&realm, named.as_deref()),
            asked,
        ),
        Action::Fork(asked) => fork(&socket, asked),
        Action::Places { output } => places(&socket, &output),
        Action::Run(asked) => return run_there(&socket, roomed, asked),
        Action::Act(asked) => return Ok(act_there(&socket, asked)),
        Action::Lend {
            act: LendAct::Serve { listen, budget },
        } => lend_serve(&listen, socket, budget),
        Action::Lend {
            act: LendAct::Cut(cutting),
        } => lend_cuts(mycelium::lend::lender::cut, &cutting.into()),
        Action::Forge { act } => return forge(act, &socket),
        Action::Lend {
            act: LendAct::Uncut(cutting),
        } => lend_cuts(mycelium::lend::lender::uncut, &cutting.into()),
        Action::Entries {
            session,
            after,
            follow,
            last,
            before,
            lean,
        } => {
            let asked = Entries {
                session,
                after,
                follow,
                last,
                before,
                lean,
            };
            return entries(&socket, &realm, asked);
        }
        Action::Steer { address } => steer(&socket, address),
        Action::Orchestrates {
            heads,
            quests,
            forget,
            free,
        } => print_reply(&socket, &orchestrates(heads, quests, forget, free)),
        Action::Messages {
            groups,
            limit,
            lines: Lines,
        } => print_read(reads, &Request::Messages { groups, limit }),
        Action::Send(sending) => {
            let (draft, text) = sending.drafted();
            send(&socket, draft, text)
        }
        Action::Flows(Lines) => print_reply(&socket, &Request::Flows),
        Action::Attach(asked) => return attach_asked(&realm, &socket, asked),
        Action::Holder {
            id,
            folder,
            exactly,
            login,
            kit,
            within,
            never_joined,
            no_echo,
            command,
        } => {
            if exactly {
                enter_exactly(&folder)?;
            }
            let within = within.map(|Within(words)| words).unwrap_or_default();
            let through = held_through(&within, login, &realm, kit.as_deref());
            hold_here(
                &realm,
                &id,
                &folder,
                &through,
                &command,
                (never_joined, no_echo),
                &socket,
            )
        }
        Action::Watch {
            groups,
            recent,
            lines: Lines,
        } => watch(&socket, groups, recent),
        Action::Machines { .. }
        | Action::Machine { .. }
        | Action::Holds(_)
        | Action::Held
        | Action::Again { .. } => unreachable!("each is read as its tree above"),
        Action::KeptPath { .. } => unreachable!("main judges a path before asking a realm"),
    };
    if let Err(error) = &ran {
        say_unasked(error, unasked.as_deref());
    }
    ran.map(|()| ExitCode::SUCCESS)
}

/// Sends `draft` through the node at `socket`, saying what `text`, or
/// standard input where it is `-`, says (`said_text`).
fn send(socket: &Path, mut draft: Draft, text: String) -> io::Result<()> {
    draft.text = said_text(text, io::stdin().lock())?;
    let proposes = draft.proposes;
    // A flow may refuse it, so the node's answer is read whole.
    let answer = Client::connect(socket)?.answer(&Request::Send(draft))?;
    let kept = kept_as_asked(proposes, &answer);
    // A lost proposal fails though its reader has gone, since the
    // message went all the same.
    let printed = print_line(&answer);
    kept?;
    printed
}

/// That a send asked to propose was kept as a proposal. A node older than
/// `proposes` reads the send without it and keeps a plain answer, which
/// closes the ask for whoever sent it, so that is a failure said plainly
/// rather than a proposal seeming kept.
///
/// # Errors
///
/// When the node sent a proposal back as a plain answer.
fn kept_as_asked(proposes: bool, answer: &Answer) -> io::Result<()> {
    let Answer::Ok(Response::Sent(sent)) = answer else {
        return Ok(());
    };
    if !proposes || sent.rest.get("proposes") == Some(&serde_json::Value::Bool(true)) {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "the node predates proposals, so it sent {} as a plain answer, which closed the ask \
         it answers for its sender; it went, so don't send it again, and tell whoever asked \
         that it was only proposed",
        sent.id
    )))
}

/// The most a message read from standard input may hold, its last line's
/// end aside.
const SAID_MOST: usize = 256 * 1024;

/// What a message says: `text` as given, or what `input` holds where
/// `text` is `-`, its last line's end left off. Words read so never sit in
/// a command line, which every process on the machine can read. Input is
/// read only where asked, so a send whose input stays open is never left
/// waiting on it unasked.
///
/// # Errors
///
/// When what is said is empty, or input can't be read, holds more than
/// [`SAID_MOST`] or isn't UTF-8.
fn said_text(text: String, input: impl io::Read) -> io::Result<String> {
    use std::io::Read as _;
    let refused = |why: String| io::Error::new(io::ErrorKind::InvalidInput, why);
    if text != "-" {
        // An empty text on the command line is asked wrongly; what stdin
        // holds is input, and refused as a failure.
        return if text.is_empty() {
            Err(asked_wrongly_by("nothing is said"))
        } else {
            Ok(text)
        };
    }
    // Room for a line's end past the most, and a byte more to tell it's
    // over, all held as bytes, so text cut there is said to be too long
    // rather than not UTF-8.
    let mut read = Vec::new();
    let room = u64::try_from(SAID_MOST + 3).unwrap_or(u64::MAX);
    input.take(room).read_to_end(&mut read)?;
    let said = read.strip_suffix(b"\n").map_or(read.as_slice(), |line| {
        line.strip_suffix(b"\r").unwrap_or(line)
    });
    if said.len() > SAID_MOST {
        return Err(refused(format!(
            "what is said on standard input is over {} KB",
            SAID_MOST / 1024
        )));
    }
    if said.is_empty() {
        return Err(refused("nothing is said on standard input".to_owned()));
    }
    String::from_utf8(said.to_vec())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Steers the session going by `address` with what standard input says.
fn steer(socket: &Path, address: String) -> io::Result<()> {
    let steer = serde_json::from_reader(io::stdin().lock())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    print_reply(
        socket,
        &Request::Steer {
            address,
            steer,
            proven: false,
        },
    )
}

/// Does what `asked` asks of the machines, through the node at `socket`,
/// or of the sessions held here in `realm`.
fn in_tree(socket: &Path, realm: &str, asked: Tree) -> io::Result<ExitCode> {
    let held = place::held(realm);
    match asked {
        Tree::Machines(format) if drawn(format) => machines_drawn(socket, None),
        Tree::Machine(name, format) if drawn(format) => machines_drawn(socket, Some(&name)),
        Tree::Machines(_) => {
            print_read(socket, &Request::Machines)?;
            match builders_of(socket) {
                Some(builders) if !builders.is_empty() => {
                    print_line(&Reply::Ok(Response::Builders(builders)))
                }
                _ => Ok(()),
            }
        }
        Tree::ThisMachine => print_reply(socket, &Request::Machine),
        Tree::Machine(name, _) => print_line(&one_machine(
            read_reply(Client::connect(socket)?.ask(&Request::Machines)?)?,
            builders_of(socket).unwrap_or_default(),
            &name,
        )?),
        Tree::Holds => hold::held(&held).iter().try_for_each(print_line),
        Tree::Held(id) => match hold::held(&held).into_iter().find(|one| one.id == id) {
            Some(one) => print_line(&one),
            None => Err(not_held(&held, &id)),
        },
        // Asked ahead of this where the socket's choosing is known
        // ([`run`]); one that came here is held to the judgement.
        Tree::HoldsKept => return kept_told(socket, false),
        Tree::Hold {
            folder,
            detached,
            command,
        } => hold(realm, folder, detached, &command),
        Tree::Attach(id) => {
            let this = rustix::process::geteuid().as_raw();
            return attach_named(socket, realm, &held, &id, this);
        }
        Tree::AttachNext => {
            let this = rustix::process::geteuid().as_raw();
            return attach_next(socket, realm, &held, this);
        }
        Tree::End(id, tree) => print_reply(socket, &Request::End { held: id, tree }),
        Tree::EndOwn => end_own(socket),
        Tree::ParkOwn => park_own(),
        Tree::StoodOwn => stood_own(),
        Tree::AgainOwn { command, at_once } => again_own(&command, at_once),
        Tree::Again { id, command } => hold::name_next(&held, &id, &command)
            .and_then(|woke| print_line(&serde_json::json!({"id": id, "woke": woke}))),
    }
    .map(|()| ExitCode::SUCCESS)
}

/// Whether machines asked to print as `format` are drawn for a person:
/// when asked for text, or asked nothing and printed to a terminal. The
/// callers that read the JSON lines ask nothing and read through a pipe.
fn drawn(format: Option<Format>) -> bool {
    use std::io::IsTerminal as _;
    format.map_or_else(
        || io::stdout().is_terminal(),
        |format| format == Format::Text,
    )
}

/// The realm's machines and builders drawn for a person, or the one
/// `name`d, through the node at `socket`.
fn machines_drawn(socket: &Path, name: Option<&str>) -> io::Result<()> {
    let look = look();
    let builders = builders_of(socket).unwrap_or_default();
    let reply = read_reply(Client::connect(socket)?.ask(&Request::Machines)?)?;
    let drawn = match name {
        None => match reply {
            Ok(Response::Machines(machines)) => {
                mycelium::machines::table(&machines, &builders, &look, &guarded_by(socket))
            }
            Ok(_) => {
                return Err(io::Error::other(
                    "the node answered machines with something else",
                ));
            }
            Err(why) => return Err(io::Error::other(why)),
        },
        Some(name) => match one_machine(reply, builders, name)? {
            Ok(Response::Machine(machine)) => mycelium::machines::one(&machine, &look),
            Ok(Response::Builders(builders)) => builders
                .iter()
                .map(|builder| mycelium::machines::one_builder(builder, &look))
                .collect(),
            Ok(_) => {
                return Err(io::Error::other(
                    "the node answered one machine with something else",
                ));
            }
            Err(why) => return Err(io::Error::other(why)),
        },
    };
    io::stdout().lock().write_all(drawn.as_bytes())
}

/// The node's answer for every machine, `reply`, cut to the one `name`d,
/// in the answer `machine` gives for this one.
fn one_machine(reply: Reply, builders: Vec<Builder>, name: &str) -> io::Result<Reply> {
    match reply {
        Ok(Response::Machines(machines)) => machines
            .into_iter()
            .find(|machine| machine.name == name)
            .map(|machine| Ok(Response::Machine(Box::new(machine))))
            .or_else(|| {
                let builder = builders.into_iter().find(|builder| builder.name == name)?;
                Some(Ok(Response::Builders(vec![builder])))
            })
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!(
                        "no machine of the realm or builder is {name}; `mycelium machines` lists them"
                    ),
                )
            }),
        Ok(_) => Err(io::Error::other(
            "the node answered machines with something else",
        )),
        Err(why) => Ok(Err(why)),
    }
}

/// The builders the node at `socket` sends Nix builds to, or none when it
/// can't say, as an older node can't.
fn builders_of(socket: &Path) -> Option<Vec<Builder>> {
    match Client::connect(socket).ok()?.ask(&Request::Builders) {
        Ok(Ok(Response::Builders(builders))) => Some(builders),
        _ => None,
    }
}

/// That nothing is held as `id` in `dir`: how it ended and the last its
/// program showed when its holder kept them, else where to look for what
/// is held.
fn not_held(dir: &Path, id: &str) -> io::Error {
    let said = match hold::outcome::read(dir, id) {
        Err(error) => format!("nothing is held as {id}: it ended, but how can't be read: {error}"),
        Ok(None) => format!("nothing is held as {id}; `mycelium holds` lists what is"),
        // What a program typed in shows may hold what was typed.
        Ok(Some(ended)) if ended.typed && ended.tail.is_empty() => format!(
            "nothing is held as {id}: it {} at {}; what it showed isn't kept, as a key \
             was typed in it",
            ended.how(),
            ended.at,
        ),
        Ok(Some(ended)) if ended.tail.is_empty() => format!(
            "nothing is held as {id}: it {} at {}, showing nothing",
            ended.how(),
            ended.at,
        ),
        // One line, as every line said is, each of its words quoted.
        Ok(Some(ended)) => format!(
            "nothing is held as {id}: it {} at {}, its last words: {}",
            ended.how(),
            ended.at,
            ended
                .tail
                .iter()
                .map(|line| format!("{line:?}"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
    };
    io::Error::new(io::ErrorKind::NotFound, said)
}

/// Prints what the node says of `groups` as it says it, after the
/// `recent` it already holds, until the node goes.
fn watch(socket: &Path, groups: Pattern, recent: usize) -> io::Result<()> {
    let mut client = Client::connect(socket)?;
    print_line(&client.ask(&Request::Watch {
        groups: Some(groups),
        recent,
    })?)?;
    while let Some(event) = client.next_event()? {
        print_line(&event)?;
    }
    Ok(())
}

/// `realm`, once it reads as one. A realm names a socket and goes into the
/// command run over SSH, so it is held to letters, digits, `-` and `_`.
///
/// One that opens with `-` is refused too, by a line of its own. What
/// the refusal is worth: a realm is typed after `--realm` in the lines
/// this program runs and prints (a holder's start, the words that join
/// a hold, a link's dial, the line `mycelium sprout` says last), where
/// one that opens with a dash reads as a flag. Until 10 December 2026
/// `--realm=-x` and a `MYCELIUM_REALM` of `-x` passed, and a node of
/// such a realm could start no hold: its holder is started by
/// `--realm -x holder`, which this program's own reading of its words
/// refuses. So nothing such a realm did well is taken away, and what
/// is asked wrongly is said before anything is asked.
fn realm_named(realm: String) -> io::Result<String> {
    if realm.starts_with('-') {
        return Err(asked_wrongly_by(format!(
            "{realm:?} is not a realm: one can't open with -, since a line that names it \
             after --realm would read it as a flag"
        )));
    }
    if realm.is_empty()
        || !realm
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(asked_wrongly_by(format!(
            "{realm:?} is not a realm: use letters, digits, - and _"
        )));
    }
    Ok(realm)
}

/// The realms a flow names, each held to a realm's name.
fn checked(realms: Vec<String>) -> io::Result<BTreeSet<String>> {
    realms.into_iter().map(realm_named).collect()
}

/// The flows a node keeps to the realms `to` names and from those
/// `from` names, each a realm's name, its crossings logged under
/// `state`.
fn flows_given(to: Vec<String>, from: Vec<String>, state: &Path) -> io::Result<Flows> {
    Ok(Flows {
        to: checked(to)?,
        from: checked(from)?,
        sockets: place::runtime(),
        before: place::former_runtime().map(|dir| dir.join("mycelium")),
        log: state.join("crossings.jsonl"),
    })
}

/// What the node reads of this machine's processes to tell who asks it:
/// where `unattended` says no person works here, none is the person.
fn processes_here(unattended: bool) -> node::Processes {
    if unattended {
        tell!("mycelium: no person works on this machine, so whoever asks is an agent");
        node::Processes::here().unattended()
    } else {
        node::Processes::here()
    }
}

/// How the node settles carries for `realm`, kept under `state`.
fn settles_kept(state: &Path, realm: &str) -> Settles {
    Settles {
        kept: state.join("settles.jsonl"),
        program: carry::PI_CARRY.into(),
        realm: realm.to_owned(),
        answers_within: carry::settle::ANSWERS_WITHIN,
    }
}

/// The worker socket the node serves on, answering only `uid`, where it
/// was given both; clap asks for each with the other. It says the
/// cover only where the node's start line says it `senses`.
fn worker_given(socket: Option<PathBuf>, uid: Option<u32>, senses: bool) -> Option<node::Worker> {
    socket.zip(uid).map(|(socket, uid)| node::Worker {
        socket,
        uid,
        senses,
    })
}

/// What the node is given of its makes' demand: each `--via-marks`, by
/// the `--via` it marks, the budget file `--makes-within` names and the
/// taints file `--vias-taints` names.
///
/// # Errors
///
/// When a `--via-marks` names a place no `--via` dials.
fn demand_given(
    programs: &[Program],
    via_marks: Vec<(String, mycelium::made::Via)>,
    makes_within: Option<PathBuf>,
    taints: Option<PathBuf>,
) -> io::Result<node::demand::Given> {
    Ok(node::demand::Given {
        via_marks: node::demand::via_marks(programs, via_marks).map_err(asked_wrongly_by)?,
        makes_within,
        taints,
        cordon: None,
    })
}

/// The gates the node answers its workers, if it is given a program to
/// answer them `with` and a list of whom `for`, lending builders to
/// those `lends` names, if it names any.
///
/// # Errors
///
/// When the program isn't named by an absolute path.
fn gates_given(
    with: Option<PathBuf>,
    listed: Option<PathBuf>,
    lends: Option<PathBuf>,
) -> io::Result<Option<Arc<mycelium::gate::Gates>>> {
    with.zip(listed)
        .map(|(program, listed)| {
            mycelium::gate::Gates::new(program, listed)
                .map(|gates| match lends {
                    Some(lends) => gates.lending(lends),
                    None => gates,
                })
                .map(Arc::new)
                .map_err(io::Error::other)
        })
        .transpose()
}

/// Whether a node is asked to begin no session again after a boot.
#[derive(clap::Args)]
struct AfterBootAsked {
    /// Has this node begin no session again after a boot: the
    /// sessions the boot before it ended are kept and told as ever,
    /// and a hand begins each, as the person's press does. A unit
    /// says it as `MYCELIUM_BOOT_BEGINS_NONE` in the node's
    /// environment, set to any word but an empty one, which a build
    /// from before this flag reads past. It is for a machine whose
    /// shell brings its person's sessions back itself and can't yet
    /// give a window to one the node began: it comes off once that
    /// shell's press reaches such a session. No room takes it.
    #[arg(long)]
    boot_begins_none: bool,
}

/// Whether a node is asked to let the links nothing keeps rest.
#[derive(clap::Args)]
struct RestsAsked {
    /// Let the link to a machine rest that nothing keeps: one this
    /// node links itself whose row `mycelium rests` says would rest,
    /// at every look for ten minutes, has its link dropped and reads
    /// rested, and is dialled again before anything is asked of it.
    /// Said as the node starts: a node started without it dials every
    /// machine and lets none rest.
    #[arg(long)]
    rests_links: bool,
}

impl RestsAsked {
    /// How the node paces the links it lets rest, if it lets any.
    fn given(&self) -> Option<link::at_rest::Pace> {
        self.rests_links.then_some(link::at_rest::Pace::USUAL)
    }
}

/// What a node is asked to do to ease its machine.
#[derive(clap::Args)]
struct EasesAsked {
    /// Look each minute at what this machine would do to ease itself
    /// while over its limits, sleeping or carrying, keeping each choice
    /// in the state folder's `eases`, a file each day; it does none of
    /// it.
    #[arg(long)]
    eases: bool,
    /// Make the carries `--eases` chooses, under this node's own name,
    /// each to ground as firm as an ordered carry's; it still puts no
    /// session to sleep. Its sessions' harness must read a carry from
    /// `node@<machine>`, or a carry is kept and told but never taken.
    #[arg(long, requires = "eases")]
    eases_carry: bool,
    /// A worker `--eases` may carry to, by its name, once for each: a
    /// worker's word that it takes carries is only its own, so one not
    /// named here takes none from this node. The person's ground in
    /// the cloud needs no naming, and their machines outside it take
    /// none, named or not; unnamed, no worker takes a carry from it.
    #[arg(long, value_name = "MACHINE", requires = "eases")]
    eases_onto: Vec<String>,
    /// A file of the only machines `--eases` may carry to, a name a
    /// line, read at each look, so a machine lent to work sheds onto
    /// the others lent as it is as they come and go, and never onto
    /// the person's own: one it names is carried to as a worker named
    /// by `--eases-onto` is, and no other machine is, nor is one of
    /// the person's own outside the cloud, though named. It is refused as
    /// `--vias-file` is where it isn't a plain file, another user owns
    /// it, or its group or anyone may write it; then, as while it
    /// can't be read or names no machine, nothing is carried. The
    /// node's log says what it names whenever that changes. Write it
    /// whole by renaming.
    #[arg(long, value_name = "FILE", requires = "eases")]
    eases_onto_file: Option<PathBuf>,
    /// Ask the harness to park the sessions `--eases` chooses to put to
    /// sleep, each by a file named for it in this folder, the harness's
    /// own, which parks one only once it is idle and its own rule holds;
    /// each is taken back once the machine has been clear of its memory
    /// limit for five minutes, and all of them as the node starts.
    #[arg(long, requires = "eases")]
    eases_sleep: Option<PathBuf>,
    /// The most sessions `--eases` carries away within a day: 48
    /// where it is told none, and none at all where it is told 0.
    /// Those the record of carries says this node made count, and
    /// those its own lines say it chose, made or not. It still waits
    /// five minutes after each, so no count buys more than twelve an
    /// hour. The node says the count in its log once it eases.
    #[arg(long, value_name = "N", requires = "eases")]
    eases_carries_a_day: Option<usize>,
}

impl EasesAsked {
    /// How the node eases its machine, kept under `state`, if it eases at
    /// all.
    fn given(self, state: &Path) -> Option<Eases> {
        self.eases.then(|| Eases {
            folder: state.join("eases"),
            every: carry::easing::EVERY,
            carries: self.eases_carry,
            sleeps: self.eases_sleep,
            onto: self.eases_onto.into_iter().collect(),
            daily: self.eases_carries_a_day.unwrap_or(carry::ease::DAILY),
        })
    }
}

/// How the node starts sessions: as this very program, apart from the
/// node's own unit where it is one, its kit checked and its worker socket
/// said later.
fn starter_here() -> io::Result<Starter> {
    Ok(Starter {
        program: std::env::current_exe()?,
        // A node that is a systemd unit, as on Linux, would stop every
        // session it started when the unit stops.
        scope: if cfg!(target_os = "linux") && std::env::var_os("INVOCATION_ID").is_some() {
            Scope::Apart
        } else {
            Scope::None
        },
        // Checked by the caller, against the declarers its runs trust.
        kit: None,
        // Said by the node as it binds its worker socket, if it serves one.
        worker_socket: None,
    })
}

/// The folders `--feeds-dir` gives each feed, or none when it isn't
/// given, so what a worker is fed is written nowhere.
fn feeds_to(given: &[String]) -> io::Result<Option<mycelium::lend::lender::feeds::Folders>> {
    (!given.is_empty())
        .then(|| mycelium::lend::lender::feeds::Folders::parse(given))
        .transpose()
        .map_err(|why| io::Error::other(format!("--feeds-dir isn't taken: {why}")))
}

/// The steer inboxes, the quests' waiting files, the mesh's store and
/// `realm`'s folder of held sessions that a node started as `here` says
/// keeps: each as its flag names it, or else as this login's
/// environment places it.
fn folders_told(here: &mut Here, realm: &str, state: &Path) -> Told {
    let mesh = here.mesh.clone().unwrap_or_else(place::mesh);
    // Its store is opened on the very folders it holds as its own.
    here.mesh = Some(mesh.clone());
    here.state = Some(state.to_owned());
    Told {
        steers: here.steer.clone().unwrap_or_else(place::steer),
        waiting: here.waiting.clone().unwrap_or_else(place::waiting),
        mesh,
        held: place::held(realm),
    }
}

/// The folders [`folders_told`] places, each by its name.
struct Told {
    steers: PathBuf,
    waiting: PathBuf,
    mesh: PathBuf,
    held: PathBuf,
}

/// The folder of mycelium's own where a node keeps the ways it holds.
const WAYS: &str = "ways";

/// What the node of `machine` is told of the ways it keeps under
/// `state`, where it is told its own way in `own` or to write those it
/// holds to `told`: told neither, it writes none, and its links still
/// say and keep among those held there, as they are told here.
fn ways_given(
    own: Option<PathBuf>,
    told: Option<PathBuf>,
    state: &Path,
    machine: &str,
) -> Option<link::ways::Given> {
    let folder = state.join(WAYS);
    link::ways::keep_in(folder.clone());
    (own.is_some() || told.is_some()).then(|| link::ways::Given {
        machine: machine.to_owned(),
        own,
        folder,
        told,
    })
}

/// Starts what a node keeps for as long as it runs: its probing of
/// what the configuration at `declared` names, and the ways it holds
/// where it is given any in `ways`.
fn keeps(declared: PathBuf, ways: Option<link::ways::Given>) {
    tokio::spawn(mycelium::reach::keep(declared, place::reached()));
    if let Some(ways) = ways {
        tokio::spawn(link::ways::keep(ways));
    }
}

/// Says that a node told of no queue's record (`untold`) looks for
/// none in its data home, and why, where it doesn't.
fn queue_unlooked_said(untold: bool) {
    if untold && let Some(why) = place::found_queue_unlooked() {
        tell!(
            "mycelium: this node is told of no queue's record and looks for none in its data home: {why}"
        );
    }
}

/// The folder a node keeps the lines of its holds in, as `node` was
/// told it, said on its standard error as it starts: made for its
/// account alone where it can be; one not named whole from the root
/// is said and left out, so the lines are kept in its state. A
/// folder that can't be made is still the one it keeps them in, and
/// it keeps none until it can: a disk that comes later isn't
/// answered by lines kept elsewhere, which a later boot would begin
/// sessions from beside the ones the disk holds.
fn holds_kept_said(node: &Node) -> Option<PathBuf> {
    let named = node.holds_kept.as_deref()?;
    if !named.is_absolute() {
        tell!(
            "mycelium: this node keeps the lines of its holds in its own state: {} isn't named \
             whole from the root, as `--holds-kept` and its unit's {HOLDS_KEPT_SAID} must \
             name it",
            named.display()
        );
        return None;
    }
    match node::holds_kept_in(named) {
        Ok(()) => tell!(
            "mycelium: this node keeps the lines of its holds, to come back after a boot, in {}",
            named.display()
        ),
        Err(why) => tell!(
            "mycelium: this node can't keep the lines of its holds in {}: {why}; it keeps \
             none until that folder is one it can make or is its account's alone",
            named.display()
        ),
    }
    Some(named.to_owned())
}

/// The realm's `kit` as it is checked against `declarers` as the node
/// starts, which the node's log is told.
fn kit_checked_and_said(kit: &Path, declarers: &[u32]) -> hold::start::Kit {
    let checked = mycelium::declared::kit_checked(kit, declarers);
    tell!(
        "mycelium: {}",
        mycelium::declared::kit_said_at_start(&checked)
    );
    checked
}

/// Runs this machine's node on `socket`, as `node` says, until it is asked
/// to stop.
fn run_node(node: Node, realm: String, named: Option<&Path>) -> io::Result<()> {
    node.keeper_held()?;
    started_with_what_its_unit_said(&node)?;
    process_readied(&node)?;
    let state = node.here.state.clone().unwrap_or_else(place::state);
    let mut builds = builds_given(&node, &state, &realm);
    let (queue_record, stops) = (node.queue_record()?, node.stops_kept()?);
    let (holds_kept, builders, copies) = (holds_kept_said(&node), node.builders(), node.copies());
    queue_unlooked_said(queue_record.is_none());
    let (socket, former) = node_sockets(&realm, named);
    // The node names its machine for every command there: what it was
    // given, else the system's, recorded as its realm is settled, below.
    let machine = place::node_machine(node.here.machine.as_deref())?;
    let (discovery, serves, demand) = (node.discovery(), node.serves(&machine)?, node.demand()?);
    let declared = node.declared.unwrap_or_else(place::declared);
    let processes = processes_here(node.unattended);
    let mut here = node.here;
    here.machine = Some(machine.clone());
    // Each realm's node on the machine keeps the one book, its makes named.
    let book = mycelium::made::Book::at(state.join("made.jsonl")).of_realm(&realm);
    let told = folders_told(&mut here, &realm, &state);
    builds.sessions = Some(told.held.clone());
    // One value: the folder its membership reads is the one it says.
    let holds = HeldOff(state.join(HELD_OFF));
    let flows = flows_given(node.flows_to, node.flows_from, &state)?;
    // Its name before its realm: the realm is what lets a link in, so a
    // link that finds it finds the name its node goes by. Opening the
    // store settles the realm again, as every command's does, and finds
    // it settled.
    place::settle_named(&state, &realm, &machine)?;
    let (store, membership, shares) = open_node(here, realm, &copies)?;
    // A file of SSH links beside the file its ways are written to is
    // the one written from them: its names are weighed by the ways.
    let discovery = discovery.weighed_by(node.ways.as_deref(), &shares);
    builds.linked = linked_by(&store, &membership.machine);
    let mut given = node::Given {
        // Read before the shares go to `sharing`, in the order written.
        scratch: Some(shares.scratch.clone()),
        sharing: Some(shares),
        refusals: Refusals::kept_in(state.join("refused")).lapsing(node.refused_again_after),
        steers: told.steers,
        waiting: told.waiting,
        starter: Some(starter_here()?),
        fences_held: mycelium::facts::FENCES_HELD,
        counts_busy: true,
        queue_record,
        stops,
        awake: Awake::here(),
        updater: place::updater(),
        serves,
        providers: node.providers,
        book,
        demand,
        flows,
        parked: place::parked(),
        held: told.held,
        mesh: told.mesh,
        state: state.clone(),
        holds: Some(holds.0.clone()),
        processes,
        carries: state.join("carries.jsonl"),
        runs: mycelium::run::Given::at(&state).knowing(place::trees()),
        hosts: place::hosts(),
        orchestrations: state.join("orchestrations.json"),
        logs: place::logs(),
        words: mycelium::words::Book::at(state.join("said.jsonl")),
        declared: declared.clone(),
        guards: Guarded::started_with(Vec::new()),
        receptors: Some(mycelium::receptor::folder(&state)),
        stimuli: node.stimuli,
        senses: node.senses,
        builders,
        placements: Some(mycelium::placements::Log::at(state.join("placements"))),
        health: node.health_socket,
        eases_onto: node.easing.eases_onto_file.clone(),
        eases: node.easing.given(&state),
        rests: node.resting.given(),
        settles: Some(settles_kept(&state, &membership.name)),
        lends_from: node.lends_from,
        feeds_to: feeds_to(&node.feeds_dir)?,
        // Read below, sealed by the declarers its runs trust.
        lend: None,
        worker: worker_given(node.worker_socket, node.worker_uid, node.worker_senses),
        gates: gates_given(node.answers_with, node.answers_for, node.lends_for)?,
        builds: builds.clone(),
        secret_asks: node.secret_asks_with.unwrap_or_default(),
        recalls: node.recalls_with.unwrap_or_default(),
        entries: node.entries_with.unwrap_or_default(),
        here_mark: node.here_mark,
        holds_kept,
        after_boot: node::AfterBoot::of(node.after_boot.boot_begins_none),
    };
    let said = mycelium::declared::said_at_start(&declared, &given.runs.declarers);
    tell!("mycelium: {said}");
    given.lend = Lender::named(node.lend, node.feeds, &given.runs.declarers);
    if let (Some(kit), Some(starter)) = (node.kit, given.starter.as_mut()) {
        starter.kit = Some(kit_checked_and_said(&kit, &given.runs.declarers));
    }
    let runtime = runtime()?;
    let ran = runtime.block_on(async {
        let bound = bound_where_it_serves(&socket, former.as_deref())?;
        // Only now, as the one node that serves here: one started beside
        // it ended above, and is no second start of a build on trial.
        on_trial_at_start(builds, &store, socket.clone())?;
        // Each ends with the process, when the node does.
        keeps(declared, ways_given(node.way, node.ways, &state, &machine));
        let stop = mycelium::stop::lends_drained(given.lend.clone(), node.lends_drain_within);
        let membership = Holding::new(membership, holds);
        node::run(store, membership, discovery, given, bound, stop).await
    });
    // Once the node has stopped, its links ended and their sessions let go,
    // what its tasks still hold is left for the process's end to free.
    // Freed piece by piece, it is paged back in from swap first: the work
    // node, with 93 watchers and 93 MB swapped, took 2 s of the 90 its
    // service manager allows. A helper still running is ended with the
    // service.
    std::mem::forget(runtime);
    ran
}

/// What the node `node` asks for takes builds with, its records kept in
/// `state`: by the keys it was given, its start counted or not as it was
/// told, its unit's own build where it was told one, and linked with no
/// machine until its store says with which.
fn builds_given(node: &Node, state: &Path, realm: &str) -> mycelium::take::Given {
    let mut builds = mycelium::take::Given::here(state, Arc::new(restart_as_stopped));
    builds.realm = Some(realm.to_owned());
    builds.keys = keys_given(&node.take_key);
    builds.counted = node.start_counted;
    builds.own.clone_from(&node.own_build);
    builds
}

/// The keys a node takes a build of mycelium by, of those it was
/// `said`: all of them where each is a key as nix writes one, the
/// node's log naming them, since whoever holds any one of them decides
/// what the node runs as; and none where any isn't, the log saying
/// which, so a list written wrongly widens nothing.
fn keys_given(said: &[String]) -> Vec<String> {
    let read: Result<Vec<String>, String> =
        said.iter().map(|key| mycelium::take::key(key)).collect();
    match read {
        Ok(keys) => {
            if !keys.is_empty() {
                let signers = mycelium::take::signers(&keys);
                tell!("mycelium: this node takes a build of mycelium signed by {signers}");
            }
            keys
        }
        Err(why) => {
            tell!("mycelium: this node takes no build of mycelium: {why}");
            Vec::new()
        }
    }
}

/// Whether a link of `machine`'s with another has stood since a time, as
/// `store` marks its links.
fn linked_by(store: &Folders, machine: &str) -> mycelium::take::Linked {
    let (store, machine) = (store.clone(), machine.to_owned());
    Arc::new(move |since| mycelium::take::started::linked_since(&store, &machine, since))
}

/// Where this node starts on a build of mycelium it took that has yet
/// to prove itself, proves it apart from the node, by the node's own
/// health as its `socket` answers and, where the node stood linked with
/// another machine as it took the build, by a link `store` marks from
/// now on.
///
/// # Errors
///
/// As [`proving_at_start`] does, or when the store's changes can't be
/// watched.
fn on_trial_at_start(
    builds: mycelium::take::Given,
    store: &Folders,
    socket: PathBuf,
) -> io::Result<()> {
    // Watched before the start is counted: a store that can't be
    // watched ends the node, which must not read as a build that crashed.
    // No test holds this order, since nothing a test can reach makes a
    // store that opened refuse a watch.
    let told = store.changes()?;
    let began = jiff::Timestamp::now().as_millisecond();
    let proving = proving_at_start(&builds)?;
    let linking = proving
        .as_ref()
        .filter(|was| was.linked)
        .map(|_| (told, began));
    prove_apart(builds, proving, socket, linking);
    Ok(())
}

/// The variable a node's unit names the queue's record another account
/// keeps in, as `--queue-record` names it: a unit starts whichever build
/// its link names, and a build from before the flag refuses it and
/// reads past the variable.
const QUEUE_RECORD_SAID: &str = "MYCELIUM_QUEUE_RECORD";

/// The variable a node's unit names its stops folder in, as `--stops`
/// names it, for the same reason ([`QUEUE_RECORD_SAID`]).
const STOPS_SAID: &str = "MYCELIUM_STOPS";

/// The variable a node's unit names the folder of its holds' lines
/// in, as `--holds-kept` names it, for the same reason
/// ([`QUEUE_RECORD_SAID`]).
const HOLDS_KEPT_SAID: &str = "MYCELIUM_HOLDS_KEPT";

/// The variable a node's unit says in that it begins no session
/// again after a boot, as `--boot-begins-none` says it, for the same
/// reason ([`QUEUE_RECORD_SAID`]).
const BOOT_BEGINS_NONE_SAID: &str = "MYCELIUM_BOOT_BEGINS_NONE";

/// Where this node's unit said something of its start in its
/// environment, starts the node again as it was asked for, with each
/// said as its flag instead, unless `node` was given that flag too, and
/// with none of it in its environment: the key it takes mycelium by
/// ([`mycelium::take::KEY_GIVEN`]), which said as nothing is no key
/// and said as blanks is none either, the node saying so of blanks,
/// and each word of the keys it takes it by as well
/// ([`mycelium::take::KEYS_ALSO`]), read only beside a first key
/// that holds more than blanks, the node saying so where it reads
/// none of what it was given there,
/// that its start was counted ([`mycelium::take::START_COUNTED`]), and
/// its unit's own build ([`mycelium::take::started::OWN_BUILD`]), which
/// said as nothing is none, and the queue's record another account
/// keeps ([`QUEUE_RECORD_SAID`]), which said as nothing, or as a name
/// not whole from the root, is none, the node saying so of the name,
/// and its stops folder ([`STOPS_SAID`]), read as that record is,
/// and the folder of its holds' lines ([`HOLDS_KEPT_SAID`]), which
/// said as nothing is none and is otherwise passed on as it is said,
/// and that it begins no session again after a boot
/// ([`BOOT_BEGINS_NONE_SAID`]), which said as nothing is unsaid.
/// Whatever the node starts inherits its environment, and a node a
/// session started with these there would take builds by the key,
/// count no start of its own, let its link go for a build its own unit
/// never said, and take what another machine's queue would. It returns
/// only where the unit said nothing there.
///
/// # Errors
///
/// When the node can't be started again.
fn started_with_what_its_unit_said(node: &Node) -> io::Result<()> {
    use mycelium::take::started::OWN_BUILD;
    use mycelium::take::{KEY_GIVEN, KEYS_ALSO, START_COUNTED};
    use std::os::unix::process::CommandExt as _;
    let (key, counted) = (std::env::var_os(KEY_GIVEN), std::env::var_os(START_COUNTED));
    let also = std::env::var_os(KEYS_ALSO);
    let (own, record) = (
        std::env::var_os(OWN_BUILD),
        std::env::var_os(QUEUE_RECORD_SAID),
    );
    let stops = std::env::var_os(STOPS_SAID);
    let holds = std::env::var_os(HOLDS_KEPT_SAID);
    let begins = std::env::var_os(BOOT_BEGINS_NONE_SAID);
    let unsaid = key.is_none() && also.is_none() && counted.is_none() && stops.is_none();
    let unsaid = unsaid && holds.is_none() && begins.is_none();
    if unsaid && own.is_none() && record.is_none() {
        return Ok(());
    }
    let mut again = std::process::Command::new(std::env::current_exe()?);
    again
        .args(std::env::args_os().skip(1))
        .env_remove(KEY_GIVEN)
        .env_remove(KEYS_ALSO)
        .env_remove(START_COUNTED)
        .env_remove(OWN_BUILD)
        .env_remove(QUEUE_RECORD_SAID)
        .env_remove(STOPS_SAID)
        .env_remove(HOLDS_KEPT_SAID)
        .env_remove(BOOT_BEGINS_NONE_SAID);
    if begins.is_some_and(|said| !said.is_empty()) && !node.after_boot.boot_begins_none {
        again.arg("--boot-begins-none");
    }
    // As the stops folder below: an empty name is none, and one not
    // whole from the root is said by the node it starts.
    if let Some(holds) = holds.filter(|holds| !holds.is_empty() && node.holds_kept.is_none()) {
        let mut said = std::ffi::OsString::from("--holds-kept=");
        said.push(holds);
        again.arg(said);
    }
    // As the queue's record below: a name not whole from the root is
    // said and left out, never what keeps the node down.
    match stops.filter(|stops| !stops.is_empty() && node.stops.is_none()) {
        Some(stops) if Path::new(&stops).is_absolute() => {
            let mut said = std::ffi::OsString::from("--stops=");
            said.push(stops);
            again.arg(said);
        }
        Some(stops) => tell!(
            "mycelium: this node is told of no stops folder: {} isn't named whole from the \
             root, as its unit's {STOPS_SAID} must name it",
            Path::new(&stops).display()
        ),
        None => {}
    }
    let record = record.filter(|record| !record.is_empty() && node.queue_record.is_none());
    // A name not whole from the root is refused as a flag, and here is
    // said and left out: a build from before the flag read past it, and
    // a node kept down for it before its start is counted could be
    // mended by no take.
    match record {
        Some(record) if Path::new(&record).is_absolute() => {
            let mut said = std::ffi::OsString::from("--queue-record=");
            said.push(record);
            again.arg(said);
        }
        Some(record) => tell!(
            "mycelium: this node is told of no queue's record: {} isn't named whole from the \
             root, as its unit's {QUEUE_RECORD_SAID} must name it",
            Path::new(&record).display()
        ),
        None => {}
    }
    if let Some(own) = own.filter(|own| !own.is_empty() && node.own_build.is_none()) {
        let mut said = std::ffi::OsString::from("--own-build=");
        said.push(own);
        again.arg(said);
    }
    // The flag given, the unit's words of a key are left unread.
    let keys = [key, also].map(Option::unwrap_or_default);
    let keys = keys.map(|said| said.to_string_lossy().into_owned());
    let (one, more) = (keys[0].as_str(), keys[1].as_str());
    // The keys beside the first are read only beside one. A unit
    // keeps its machine out of takes by naming the first as nothing,
    // and a build from before the second variable leaves it in the
    // environment of all it starts, where a node a session started
    // would take builds by keys nobody gave it (council 000168).
    // Nor beside a first key of blanks, which is no key and leaves
    // the node none: they aren't read to find that out.
    let beside = !one.trim().is_empty();
    // A first key of blanks is said: a unit that names one means a
    // key, and a node it leaves with none can be mended by no take.
    // One set to nothing, or unset, is how a unit keeps its machine
    // out of takes, and nothing is said of that.
    if !beside && !one.is_empty() && node.take_key.is_empty() {
        tell!(
            "mycelium: this node reads no key from {KEY_GIVEN}: it holds blanks alone, \
             which name no key, so this node takes no build of mycelium"
        );
    }
    if !beside && !more.trim().is_empty() && node.take_key.is_empty() {
        tell!(
            "mycelium: this node reads no key from {KEYS_ALSO}: {KEY_GIVEN} names no first \
             key, and the keys beside one are read only beside it"
        );
    }
    let more = more.split_whitespace().filter(|_| beside);
    let keys = std::iter::once(one).filter(|_| beside).chain(more);
    for key in keys.filter(|_| node.take_key.is_empty()) {
        again.arg(format!("--take-key={key}"));
    }
    if counted.is_some() && !node.start_counted {
        again.arg("--start-counted");
    }
    Err(again.exec())
}

/// The build of mycelium this machine's node starts on that has yet to
/// prove itself, if a take pointed its link at one, as what it takes
/// `builds` with keeps it ([`mycelium::take::started`]). It counts
/// this start and may point the link back, so it is asked only once
/// the node has bound its socket, which one node here does.
///
/// # Errors
///
/// When this is that build started a second time before it proved
/// itself: its link is pointed back, and the node ends, so its service
/// manager starts the build it ran before. And when its unit's own
/// build is newer than the build its link names, which it runs: the
/// link is let go, and the node ends to be started as its unit's own.
fn proving_at_start(
    builds: &mycelium::take::Given,
) -> io::Result<Option<mycelium::take::pointed::Was>> {
    use mycelium::take::started::{Started, started};
    match started(builds) {
        Started::Standing => Ok(None),
        Started::Proving(was) => Ok(Some(was)),
        Started::PointedBack(taken) => Err(io::Error::other(format!(
            "pointed back from {}, and ending for the build it ran before: {}",
            taken.path.display(),
            taken.why.unwrap_or_default()
        ))),
        Started::LetGo(taken) => Err(io::Error::other(format!(
            "let go of {}, and ending for its unit's own build: {}",
            taken.path.display(),
            taken.why.unwrap_or_default()
        ))),
    }
}

/// Proves the build `proving` names, if it names one, by this node's own
/// health as its `socket` answers it, and points the node's link back
/// where that fails. Given `linking`, its store's changes and when this
/// run began, its health passes only once a link with another machine
/// has stood since then, as a build taken by a node that stood linked
/// must show. It runs on a thread and a clock of its own, since
/// the node runs on one thread, and a build whose node blocks it is the
/// build to point back: that node wouldn't hear its two minutes pass,
/// nor end when asked to, so its process is ended once it has had as
/// long as a stop is allowed.
fn prove_apart(
    builds: mycelium::take::Given,
    proving: Option<mycelium::take::pointed::Was>,
    socket: PathBuf,
    linking: Option<(mycelium::store::Changes, i64)>,
) {
    use mycelium::take::started::{STOPS_WITHIN, answers, linked_again};
    let Some(was) = proving else { return };
    let stands = Arc::clone(&builds.linked);
    let proving = move || {
        let apart = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build();
        let apart = match apart {
            Ok(apart) => apart,
            Err(error) => {
                tell!("mycelium: the build taken isn't proved, so its next start is: {error}");
                return;
            }
        };
        let health = async move {
            answers(socket).await?;
            let Some((told, began)) = linking else {
                return Ok(());
            };
            tell!("mycelium: its socket answers, so it proves itself once a link stands again");
            linked_again(told, move || stands(began)).await
        };
        let taken = apart.block_on(mycelium::take::started::settle(&builds, &was, health));
        // A health that never answered is still being asked.
        apart.shutdown_background();
        // Only a node whose link was pointed back was asked to stop.
        if taken.ended == mycelium::take::POINTED_BACK {
            std::thread::sleep(STOPS_WITHIN);
            tell!("mycelium: it didn't stop within {STOPS_WITHIN:?} of being asked, so it ends");
            std::process::exit(1);
        }
    };
    if let Err(error) = std::thread::Builder::new()
        .name("proving".to_owned())
        .spawn(proving)
    {
        tell!("mycelium: the build taken isn't proved, so its next start is: {error}");
    }
}

/// Asks this process to stop as its service manager's stop does, by its
/// terminate signal, so the node drains as it does for any stop and its
/// service manager starts it again, on the build its link names.
fn restart_as_stopped() {
    let this = rustix::process::getpid();
    if let Err(error) = rustix::process::kill_process(this, rustix::process::Signal::TERM) {
        tell!("mycelium: it couldn't ask itself to stop, so it runs on as it is: {error}");
    }
}

/// Where a realm's node serves: the socket in the runtime folder now, and
/// the one where it was before it moved, for its clients of then. A
/// socket `named` is the only place it serves.
fn node_sockets(realm: &str, named: Option<&Path>) -> (PathBuf, Option<PathBuf>) {
    named.map_or_else(
        || (place::socket(realm), place::former_socket(realm)),
        |named| (named.to_owned(), None),
    )
}

/// Binds the node's socket at `socket`, and serves at `former` too when
/// it can, saying whether it does: a node still serving there, or a path
/// that isn't a socket, keeps it from it without stopping this one.
fn bound_where_it_serves(socket: &Path, former: Option<&Path>) -> io::Result<node::Socket> {
    let mut bound = node::bind(socket)?;
    if let Some(former) = former {
        match bound.also_at(former) {
            Ok(()) => tell!(
                "mycelium: serving at {} too, for clients started before the runtime folder moved",
                former.display()
            ),
            Err(why) => tell!(
                "mycelium: not serving at {} too, so clients started before the runtime folder \
                 moved won't reach this node: {why}",
                former.display()
            ),
        }
    }
    Ok(bound)
}

/// Checks that the folder `socket` is in is this account's alone, as a
/// node's is made, so what answers there is its node: a login naming no
/// runtime folder looks in the temporary one, where any account could
/// stand a socket of its own. A folder that isn't there has no node,
/// and a socket named with no folder is in the one the command
/// stands in, which is judged as any other (round
/// council-20261207T064420250-000068, F2). A folder of another
/// account's is said as that, apart from one of this account's that
/// others may open (F7, F22), and `asked` ends the refusal with what
/// was to be asked there, for the caller that says it.
fn its_accounts_alone(socket: &Path, asked: &str) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt as _;

    let folder = match socket.parent() {
        None => return Ok(()),
        Some(folder) if folder.as_os_str().is_empty() => Path::new("."),
        Some(folder) => folder,
    };
    let this = rustix::process::geteuid().as_raw();
    let refused = |why: &dyn std::fmt::Display| {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "{} {why}, so what answers there isn't asked{asked}",
                folder.display()
            ),
        ))
    };
    match std::fs::metadata(folder) {
        Ok(found) if found.uid() != this => refused(&format_args!(
            "is account {}'s and not this one's ({this})",
            found.uid()
        )),
        Ok(found) if found.mode() & 0o077 != 0 => refused(&"is open to others"),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// The folders this machine's node keeps, as it says them at `socket`
/// (`Keeps`), for a link's dialled end: sshd starts that in a plain
/// login, whose environment needn't be the one the node's unit gave it.
/// None from a node from before the ask, whose link works them out from
/// its own environment as every link did then. Where no node serves
/// there yet it looks again as `awaited` says, so long and so often,
/// since a room's link can come in before its node serves and a link
/// ended before its hello is dialled again up to ten minutes apart; its
/// node's answer is waited on no longer than what is left of that.
///
/// # Errors
///
/// When no node serves there by then, it answers nothing in what is
/// left, it knows the ask and refuses it, or it says a folder that isn't
/// whole from the root: none gives the link leave to work the folders
/// out for itself, which is what left a room's steers and shares where
/// its node never looks. And when what answers there runs as another
/// account than `account`, or as none the system says ([`runs_as`]):
/// it is asked nothing then, whoever asks. Until 10 December 2026 a
/// link and a hold laid on one were judged by the folder alone, and
/// from that day a link reads the name of the machine that keeps
/// copies here too (our council 000109 of that day, F1, F11 and F18,
/// and the owner's order on it).
fn kept_by_node(
    socket: &Path,
    (within, every): (std::time::Duration, std::time::Duration),
    account: u32,
) -> io::Result<Option<mycelium::wire::Keeps>> {
    let cant = |why: &dyn std::fmt::Display| {
        io::Error::other(format!(
            "this machine's node {why}, so where it keeps its folders can't be told"
        ))
    };
    let until = std::time::Instant::now() + within;
    let mut node = loop {
        // Looked at each time: a folder that wasn't there may be by now.
        its_accounts_alone(socket, " where this machine's node keeps its folders")?;
        let left = until.saturating_duration_since(std::time::Instant::now());
        match Client::connect_within(socket, left.max(every)) {
            Err(error) if unserved(&error) && left > every => std::thread::sleep(every),
            Err(error) if unserved(&error) && !within.is_zero() => {
                let waited = format!("{error}, though this link waited {within:?} for its node");
                return Err(io::Error::new(error.kind(), waited));
            }
            node => break node?,
        }
    };
    runs_as(&node, account)?;
    let keeps = match node.ask(&Request::Keeps {}) {
        Ok(Ok(Response::Keeps(keeps))) => *keeps,
        Ok(Ok(_)) => return Err(cant(&"answered something else")),
        Ok(Err(why)) if why.starts_with("not a request: unknown variant `Keeps`") => {
            return Ok(None);
        }
        Ok(Err(why)) => return Err(cant(&format_args!("refused ({why})"))),
        Err(error) => return Err(cant(&format_args!("answered nothing ({error})"))),
    };
    let shared = keeps
        .shares
        .iter()
        .flat_map(|shares| [&shares.quests, &shares.scratch, &shares.home]);
    let folders = [
        &keeps.steers,
        &keeps.waiting,
        &keeps.parked,
        &keeps.held,
        &keeps.mesh,
        &keeps.state,
    ];
    let part = folders
        .into_iter()
        .chain(shared)
        .chain(&keeps.holds)
        .find(|folder| !folder.is_absolute())
        .map(|folder| {
            format!(
                "said a folder that isn't whole from the root, {}",
                folder.display()
            )
        });
    match part {
        Some(part) => Err(cant(&part)),
        None => Ok(Some(keeps)),
    }
}

/// Whether `error` says no node serves at a socket yet: none stands
/// there, or what stood there has gone.
fn unserved(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

/// Runs this machine's end of a link over this process's own input and
/// output, as SSH carries it, handing the starts the other end asks of
/// this machine to its node at `socket`, which runs in its person's login
/// session, and writing the steers it carries into this machine's inboxes.
/// It carries what that node asks of the other machine too, asked of the
/// node over its socket. A link let in by a machine's key admits only that
/// machine, as `keyed` names it. It waits as `awaited` says for this machine's node:
/// to say where it keeps its folders ([`kept_by_node`]), then, for what
/// is left of that, to settle its realm. It asks that only of what
/// runs as `account`, its own. What it asks of its node after comes
/// by connections of their own. The ask for the networks its node
/// guards is put only to what runs as `account`
/// ([`guarded_by_its_node`]); nothing judges the others, and the
/// socket's folder is looked at again for none.
fn run_link(
    mut here: Here,
    realm: String,
    socket: PathBuf,
    keyed: &Keyed,
    awaited: (std::time::Duration, std::time::Duration),
    account: u32,
) -> io::Result<()> {
    // Before anything is watched: what it shares is watched a path a
    // folder, and a Mac counts those against its limit on open files.
    raise_open_files();
    let began = std::time::Instant::now();
    // A folder the link is told itself stands; the rest are its node's,
    // or its own environment's where its node is from before the ask.
    let kept = kept_by_node(&socket, awaited, account)?;
    let (held, parked, said, copies) = match kept {
        Some(keeps) => {
            here.steer.get_or_insert(keeps.steers);
            here.mesh.get_or_insert(keeps.mesh);
            here.state.get_or_insert(keeps.state);
            let copies = (keeps.copies, keeps.copies_in);
            (keeps.held, keeps.parked, Some(keeps.shares), copies)
        }
        None => (place::held(&realm), place::parked(), None, (None, None)),
    };
    let steers = here.steer.clone().unwrap_or_else(place::steer);
    let state = here.state.clone().unwrap_or_else(place::state);
    // Where its node keeps the ways it holds, which this link says
    // and keeps among.
    link::ways::keep_in(state.join(WAYS));
    // A node that answered has settled its realm and recorded its name,
    // so only a link told a state folder of its own still waits here.
    let left = (awaited.0.saturating_sub(began.elapsed()), awaited.1);
    let (store, membership, own) = open_dialled(here, realm, left)?;
    // A link never hears its node's start line: its store holds the
    // names its node said the machine that keeps copies says.
    let store = (store.told_copies(copies.0.as_deref())).told_copies_dial_in(copies.1.as_deref());
    let holds = HeldOff(state.join(HELD_OFF));
    refused_names_kept(state.clone(), keyed);
    // A node that says no shares shares nothing, so its link doesn't.
    let shares = match said {
        None => Some(own),
        Some(said) => said.map(|shares| Places {
            quests: shares.quests,
            scratch: shares.scratch,
            home: shares.home,
            state,
        }),
    };
    // What is left of the time this link waits on its node in, or one
    // look of that wait where less is left: half for the ask and half
    // for its answer, so the two end inside it.
    let each = awaited.0.saturating_sub(began.elapsed()).max(awaited.1) / 2;
    let guarded = guarded_by_its_node(&socket, account, each);
    let starting = link::starts::Starting {
        guarded,
        node: socket,
        held,
        asking: Some(link::starts::Asking::Dialled),
        steers,
        parked,
        // A dialled link runs apart from the node, so asks it.
        health: None,
        // A dialled link asks the node for its machine, room and all.
        sources: None,
        // Nor measures as a node: it asks its node instead.
        measure: None,
        // A dialled link lends nothing: its machine is lent to, not lending.
        lender: None,
        // Nor answers any gate, which only the node's own links answer.
        gates: None,
        // Nor tells of other machines' sessions, which only the node's
        // own links know whether to.
        relays: false,
        shown: None,
    };
    let proven = |far: &String| Proven {
        by: membership.clone(),
        far: far.clone(),
    };
    match keyed {
        Keyed::ByAHand(far) => {
            serve_link(store, &Holding::new(proven(far), holds), shares, starting)
        }
        Keyed::FromAWay(far) => {
            let pinned = FromAWay(proven(far));
            serve_link(store, &Holding::new(pinned, holds), shares, starting)
        }
        Keyed::PassedOn { far, by } => {
            let pinned = PassedOnBy {
                by: proven(far),
                passer: by.clone(),
            };
            serve_link(store, &Holding::new(pinned, holds), shares, starting)
        }
        Keyed::KeepsCopies(far) => {
            let pinned = KeepsCopies(proven(far));
            serve_link(store, &Holding::new(pinned, holds), shares, starting)
        }
        Keyed::ByNone => serve_link(store, &Holding::new(membership, holds), shares, starting),
    }
}

/// How long after a far end was refused the name of the machine
/// that keeps copies no further line is kept of that name by that
/// key: such a far end is dialled, or dials, again each minute, and
/// a line a dial would grow the file without bound.
const REFUSED_NAME_AGAIN: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

/// How much of the end of `refused-keys.jsonl` is read for an
/// earlier line of the same name and key.
const REFUSED_TAIL: u64 = 64 * 1024;

/// Has this process's link keep, in `state`'s `refused-keys.jsonl`,
/// each far end it refuses the name of the machine that keeps
/// copies, as it refuses it: why is said to that far end alone, and
/// only once it has gone or said more, so a line kept as the link
/// ended would wait on the end it is about. The line says the name
/// said and, of the key that let the link in (`keyed`), the machine
/// its line names as `from`, as every line of the file holds a
/// key's name ([`kept_name`]), and how the line came by that name as
/// `pinned` ([`Keyed::kept_as`]), none of either where no key did:
/// the name said is the one made out to be there and the key is who
/// came, on a hand's word or a way's. No more than one is kept in
/// [`REFUSED_NAME_AGAIN`] for a name and a key so pinned
/// ([`refused_lately`]). It runs on the link's own task before the
/// refusal is answered, so it reads the end of one file and writes
/// one line, and waits on nothing else.
fn refused_names_kept(state: PathBuf, keyed: &Keyed) {
    let key = (keyed.kept_as()).map(|(far, pinned)| (kept_name(far), pinned));
    link::copies::keep_refusals_by(move |said, why| {
        let now = jiff::Timestamp::now();
        let key = key.as_ref().map(|(far, pinned)| (far.as_str(), *pinned));
        if refused_lately(&state, key, said, now) {
            return;
        }
        let line = serde_json::json!({
            "at": now.to_string(),
            "from": key.map(|key| key.0),
            "pinned": key.map(|key| key.1),
            "asked": null,
            "said": said,
            "why": why,
        });
        refusal_kept(&state, &line);
    });
}

/// Whether `state`'s `refused-keys.jsonl` holds, in its last
/// [`REFUSED_TAIL`] bytes, a line saying a far end let in by `key`
/// (the machine its line names, and how it was pinned) that said
/// hello as `said`, whatever the case of its letters, was refused
/// the name of the machine that keeps copies less than
/// [`REFUSED_NAME_AGAIN`] before `now`, and not after it: a line
/// dated ahead of now, by a clock set back or another's hand,
/// would else hush the name until the clock passed it. A file that
/// can't be read holds none, so the line is kept; and where other
/// refusals fill that much of the file within the hour the line is
/// kept again, which bounds it by what they write, each line of
/// theirs being cut short of that much ([`keep_refused`]).
fn refused_lately(
    state: &Path,
    key: Option<(&str, &str)>,
    said: &str,
    now: jiff::Timestamp,
) -> bool {
    refused_tail(state).iter().any(|kept| {
        let named = (kept["said"].as_str()).is_some_and(|kept| kept.eq_ignore_ascii_case(said));
        named
            && kept["from"].as_str() == key.map(|key| key.0)
            && kept["pinned"].as_str() == key.map(|key| key.1)
            && dated_lately(kept, now)
    })
}

/// The refusals in the last [`REFUSED_TAIL`] bytes of `state`'s
/// `refused-keys.jsonl`, each line that is JSON as the JSON it is;
/// none of a file that can't be read.
fn refused_tail(state: &Path) -> Vec<serde_json::Value> {
    use std::io::{Read as _, Seek as _};
    let mut tail = Vec::new();
    let read = std::fs::File::open(state.join("refused-keys.jsonl")).and_then(|mut file| {
        let from_end = file.metadata()?.len().saturating_sub(REFUSED_TAIL);
        file.seek(io::SeekFrom::Start(from_end))?;
        file.take(REFUSED_TAIL).read_to_end(&mut tail)
    });
    if read.is_err() {
        return Vec::new();
    }
    (String::from_utf8_lossy(&tail).lines())
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// Whether `kept`, a refusal kept, is dated less than
/// [`REFUSED_NAME_AGAIN`] before `now`, and not after it.
fn dated_lately(kept: &serde_json::Value, now: jiff::Timestamp) -> bool {
    let at = (kept["at"].as_str()).and_then(|at| at.parse::<jiff::Timestamp>().ok());
    at.is_some_and(|at| at <= now && now.duration_since(at) < REFUSED_NAME_AGAIN)
}

/// Keeps on this machine that `from`'s key was asked nothing of what
/// answers at `socket`, as `refused` told it: a line in `state`'s
/// `refused-keys.jsonl`, which is the folder the key's line names or
/// its login's own, the node's own being what went unasked. The far
/// key alone heard it before (our council 000109 of 10 December
/// 2026, F5 and F13, and the owner's order on it), where this
/// machine's person is the one who can end it. The line holds the
/// key's name, nothing it asked, and all it was told with the socket
/// after. No more than one is kept in [`REFUSED_NAME_AGAIN`] for a
/// key's name, a socket and what was judged of what answered there
/// ([`cause_of`]), by its first [`REFUSED_CAUSE_MOST`] characters,
/// whatever the key asked ([`told_lately`]): a link refused is
/// dialled again within seconds, and a line a dial would grow the
/// file without bound. A refusal that says no cause is paced by its
/// name and socket alone.
fn keep_anothers(state: &Path, from: &str, socket: &Path, refused: &io::Error) {
    let asked_at = format!(" (asked at {})", socket.display());
    let cause: String = (cause_of(refused).unwrap_or_default().chars())
        .take(REFUSED_CAUSE_MOST)
        .collect();
    if !told_lately(state, from, (&cause, &asked_at), jiff::Timestamp::now()) {
        keep_refused(state, from, None, &format!("{refused}{asked_at}"));
    }
}

/// Whether `state`'s `refused-keys.jsonl` holds, in its last
/// [`REFUSED_TAIL`] bytes, a line under the name `from`, quoting
/// nothing its key asked, whose why holds `cause`, what was judged
/// of what answered ([`cause_of`]), and ends `asked_at`, the socket
/// asked at as [`keep_anothers`] ends why with it, dated less than
/// [`REFUSED_NAME_AGAIN`] before `now`, and not after it, as a
/// refused name is paced ([`refused_lately`]). The rest of what the
/// key was told isn't compared. Until 10 December 2026 it was: it
/// holds the road the key asked by, so a link's refusal and a
/// session's each kept a line of one cause, and, for the key of the
/// machine that made this one where what answers changed inside one
/// ask, the machine it asked a session on, a word of its own
/// choosing (our council 000111 of that day, F4 and F22). For some
/// minutes of that day the socket alone was compared, and an
/// account that changed there within the hour kept no line; the
/// cause holds no word of a key, so it is compared (our council
/// 000113, F11 and F14, and the owner's order on it). So an account
/// that changes there is kept at once, and one that answers again
/// within the hour of a line of it is kept no second time. The
/// name is held to what a line keeps of it ([`kept_name`]), so
/// two names alike that far hush each other. A why cut in its
/// middle ([`both_ends`]) keeps its end, where the socket stands,
/// and its opening, where as much of the cause as is compared
/// stands ([`REFUSED_CAUSE_MOST`]). A line holds each with its
/// controls escaped ([`keep_refused`]), so the socket and the cause
/// are compared escaped as the name is: compared as given, a name
/// or a socket with a control in it would find no line of its own
/// and keep one a dial. A line kept by a build before the one that
/// escapes them holds them as given, so such a one is kept once
/// more in that line's hour.
fn told_lately(
    state: &Path,
    from: &str,
    (cause, asked_at): (&str, &str),
    now: jiff::Timestamp,
) -> bool {
    let from = kept_name(from);
    let escaped = mycelium::declared::controls_escaped;
    let (cause, asked_at) = (escaped(cause), escaped(asked_at));
    refused_tail(state).iter().any(|kept| {
        let judged_so =
            |why: &str| why.ends_with(asked_at.as_str()) && why.contains(cause.as_str());
        kept["from"].as_str() == Some(from.as_str())
            && kept["asked"].is_null()
            && kept["why"].as_str().is_some_and(judged_so)
            && dated_lately(kept, now)
    })
}

/// What a line of the file of keys that lets a link in sets, to any
/// word or to none, where it was written from a way passed on to
/// this machine rather than by a hand ([`Keyed::FromAWay`]). A
/// variable rather
/// than a flag, so a build from before it reads past it and links as
/// it did, whichever of the two is newer. Where the word is one a
/// machine may be named by ([`names_a_passer`]), it names the machine
/// the way was heard from ([`Keyed::PassedOn`]); a build from before
/// that reads any word as set and no more, so what writes the line
/// may name one whichever of the two is newer.
const FROM_A_WAY: &str = "MYCELIUM_FROM_A_WAY";

/// What a link's end says, after the machine its line names, where
/// that line says both that the machine keeps copies of the quests
/// shared with it and that its key came from a way passed on
/// ([`Keyed::pinned`]): which of the two it read, and why, so a line
/// written wrongly is found in the log.
const WAY_KEEPS_NO_COPIES: &str = " keeps copies of the quests shared with it and that its key \
                                   came from a way passed on: a way's key is never read as that \
                                   of a machine that keeps copies";

/// What pinned the key a link was let in by to the machine it names.
#[derive(Debug, PartialEq, Eq)]
enum Keyed {
    /// No key: the link was started by this machine's own hand.
    ByNone,
    /// A hand, as the machine that made this one writes its own key.
    ByAHand(String),
    /// A way another machine passed on, so that machine's word.
    FromAWay(String),
    /// A way the line says `by` passed on, so that machine's word if
    /// the line's own is believed.
    PassedOn {
        /// The machine the line names.
        far: String,
        /// The machine it says passed the way on.
        by: String,
    },
    /// A hand, on a line that says the machine keeps copies of the
    /// quests shared with it.
    KeepsCopies(String),
}

impl Keyed {
    /// The machine its line names and how the line came by that
    /// name, as a refusal kept of its link says them (`from` and
    /// `pinned`); none where no key let the link in.
    fn kept_as(&self) -> Option<(&str, &'static str)> {
        match self {
            Self::ByNone => None,
            Self::ByAHand(far) => Some((far, "hand")),
            Self::FromAWay(far) | Self::PassedOn { far, .. } => Some((far, "way")),
            Self::KeepsCopies(far) => Some((far, "copies")),
        }
    }

    /// A key pinned to `far`, by a way where its line `says` so in
    /// any word at all or in none, so one that says it otherwise
    /// than it should is no hand's: a hand's line doesn't say it.
    /// A hand's line says its machine keeps `copies` in its own
    /// words, which a way's line says of none. A way's line whose
    /// word is one a machine may be named by says which machine
    /// passed the way on.
    fn pinned(far: String, says: Option<&std::ffi::OsStr>, copies: bool) -> Self {
        let Some(word) = says else {
            return if copies {
                Self::KeepsCopies(far)
            } else {
                Self::ByAHand(far)
            };
        };
        if let Some(by) = word.to_str().filter(|by| names_a_passer(by)) {
            let by = by.to_owned();
            Self::PassedOn { far, by }
        } else {
            Self::FromAWay(far)
        }
    }
}

/// The folder of mycelium's own where the machines held off are kept
/// ([`HeldOff`]).
const HELD_OFF: &str = "held-off";

/// Holds `machine`'s link off this machine for `minutes` from now, or
/// no longer where they are none, saying what stood and what stands.
/// The hold is kept where this machine's node at `socket` says it
/// keeps its own folder, unless `here` names one, since only a node's
/// links read it; and where that node doesn't say it reads its holds
/// there, a line said in error after it says so ([`unread_by`]), the
/// word ending well all the same, since the hold is kept.
fn hold_off(
    here: Here,
    socket: &Path,
    machine: &str,
    minutes: u32,
    account: u32,
) -> io::Result<()> {
    let kept = kept_by_node(socket, (std::time::Duration::ZERO, HEALTH_WITHIN), account).map_err(
        |error| {
            let why = format!("nothing is held off, as this machine's node wasn't asked: {error}");
            io::Error::new(error.kind(), why)
        },
    )?;
    let read = kept.as_ref().and_then(|keeps| keeps.holds.clone());
    let state = here
        .state
        .or_else(|| kept.map(|keeps| keeps.state))
        .unwrap_or_else(place::state);
    let holds = HeldOff(state.join(HELD_OFF));
    let now = jiff::Timestamp::now();
    let said = if minutes == 0 {
        match holds.end(machine, now)? {
            Some(stood) => format!("{machine} is held off no longer; it was until {stood}"),
            None => format!("{machine} wasn't held off"),
        }
    } else {
        match holds.hold(machine, minutes, now)? {
            (Some(stood), until) => {
                format!("{machine} was held off until {stood} and is now until {until}")
            }
            (None, until) => format!("{machine} is held off until {until}"),
        }
    };
    writeln!(io::stdout().lock(), "{said}")?;
    match unread_by(read.as_deref(), &holds.0, minutes == 0) {
        Some(unread) => writeln!(io::stderr().lock(), "{unread}"),
        None => Ok(()),
    }
}

/// What the word that holds a machine off says of a node that
/// doesn't say it reads its holds in `kept`, where the word kept or
/// lifted one. A node that says it reads them in `read`, another
/// folder, leaves this one to an end told that folder, since each
/// dialled end keeps its node's; one that says none may read them
/// all the same, as a build from before it said so does, so the
/// line says which node reads none and no more. Where the word
/// `lifts`, only a hold the node reads elsewhere is said of.
fn unread_by(read: Option<&Path>, kept: &Path, lifts: bool) -> Option<String> {
    let (read, kept) = match read {
        Some(read) if same_folder(read, kept) => return None,
        Some(read) => (read.display(), kept.display()),
        None if lifts => return None,
        None => {
            return Some(
                "this machine's node doesn't say it reads holds, as one started by an older \
                 build doesn't: if it is from before holds were read, the links it runs itself \
                 stand and are admitted until it is started again"
                    .to_owned(),
            );
        }
    };
    Some(if lifts {
        format!(
            "this machine's node reads its holds in {read}, not in {kept}: a hold kept there \
             stands"
        )
    } else {
        format!(
            "this machine's node reads its holds in {read}, not in {kept} where this one is \
             kept: no link reads it but an end told that folder"
        )
    })
}

/// Whether `one` and `other` name one folder, however each is
/// spelled: as each resolves with every link followed, or, where it
/// isn't made yet, as the folder it is in resolves so.
fn same_folder(one: &Path, other: &Path) -> bool {
    let resolved = |folder: &Path| {
        std::fs::canonicalize(folder).ok().or_else(|| {
            let within = std::fs::canonicalize(folder.parent()?).ok()?;
            Some(within.join(folder.file_name()?))
        })
    };
    match (resolved(one), resolved(other)) {
        (Some(one), Some(other)) => one == other,
        _ => std::path::absolute(one).is_ok_and(|one| other == one),
    }
}

/// Raises this process's limit on open files as far as it goes, saying
/// so: a node holds a descriptor for each link, hold, watch and client,
/// so it takes all its hard limit allows, whatever soft limit its service
/// manager started it with. A link's end does too, whatever limit SSH
/// started it with: macOS's watcher starts its stream only while it holds
/// no more paths than a twelfth of that limit, which under launchd's 256
/// is 21, where a link watches a path for each folder it shares.
fn raise_open_files() {
    match mycelium::open_files::raise() {
        Ok(Some(raised)) => tell!(
            "open files: the soft limit rose from {} to {}",
            limit_said(raised.from),
            limit_said(raised.to)
        ),
        Ok(None) => {}
        Err(error) => tell!("open files: the soft limit stays, as {error}"),
    }
}

/// A limit as said: its number, or `unlimited` where it has none.
fn limit_said(limit: Option<u64>) -> String {
    limit.map_or_else(|| "unlimited".to_owned(), |limit| limit.to_string())
}

/// Serves this end of a link over this process's input and output, as
/// `membership` admits, until it ends or a newer build is installed.
fn serve_link(
    store: Folders,
    membership: &impl Membership,
    shares: Option<Places>,
    starting: link::starts::Starting,
) -> io::Result<()> {
    let running = install::running();
    let runtime = runtime()?;
    let ended = runtime.block_on(async {
        let connection = Connection {
            reading: Box::new(tokio::io::stdin()),
            writing: Box::new(tokio::io::stdout()),
            keep: Box::new(()),
            said: None,
            releases: false,
            worker: false,
            keeps_copies: None,
            named: None,
            booked: None,
            lined: None,
            way: None,
            reached: None,
            hello_within: Some(link::dial::HELLO_WITHIN),
        };
        // A build installed since this end began ends it, for its dialler
        // to start the new one.
        tokio::select! {
            // Its failure is this process's last line, and can quote the
            // other end's words, so it is said escaped.
            ended = link::run(store, membership, connection, shares, Some(starting)) => {
                ended
                    .map(|_| ())
                    .map_err(|error| io::Error::new(error.kind(), link::failure_said(&error)))
            }
            newer = install::replaced(running) => {
                tell!("{} is installed now, so this link ends for it", newer.display());
                Ok(())
            }
        }
    });
    // Its read of this process's input is one no drop ends, so an end
    // that ended for a hold would stand on, its other end waiting on a
    // link that carries nothing. It says no more instead, which the
    // other end reads as the link's end and hangs up on; what this end
    // was asked before then is finished as its runtime drops, as ever.
    if membership.withdrawn().is_some() {
        rustix::stdio::dup2_stdout(std::fs::File::open("/dev/null")?)?;
    }
    drop(runtime);
    ended
}

/// Runs what `from`'s link key asked, as `SSH_ORIGINAL_COMMAND` says, or
/// refuses it, keeping the refusal.
fn run_asked(
    here: Here,
    realm: String,
    socket: PathBuf,
    key: (String, bool),
) -> io::Result<ExitCode> {
    let original = std::env::var("SSH_ORIGINAL_COMMAND").ok();
    let way = std::env::var_os(FROM_A_WAY);
    let ask = KeysAsk {
        original: original.as_deref(),
        way: way.as_deref(),
        account: rustix::process::geteuid().as_raw(),
    };
    answer_asked(here, realm, socket, key, &ask)
}

/// What a key's command is run with, beside what its line of the
/// file of keys says: what sshd says the key asked, what the line
/// set where it came from a way ([`FROM_A_WAY`]), and the account
/// the command runs as.
struct KeysAsk<'a> {
    /// What the key asked, as sshd says it, none where it asked for
    /// a login.
    original: Option<&'a str>,
    /// What the key's line set where it was written from a way.
    way: Option<&'a std::ffi::OsStr>,
    /// The account this command runs as.
    account: u32,
}

/// Runs what `from`'s link key asked as `ask` says it, or refuses
/// it, keeping the refusal ([`run_asked`]). A key refused because
/// of what answers at this machine's node's socket is kept too
/// ([`keep_anothers`]), in the folder its line names or this login's
/// own: the node's own is what went unasked.
fn answer_asked(
    here: Here,
    realm: String,
    socket: PathBuf,
    key: (String, bool),
    ask: &KeysAsk,
) -> io::Result<ExitCode> {
    let (state, from, asked_at) = (here.state.clone(), key.0.clone(), socket.clone());
    let answered = run_as_asked(here, realm, socket, key, ask);
    if let Err(refused) = &answered
        && anothers(refused)
    {
        let state = state.unwrap_or_else(place::state);
        keep_anothers(&state, &from, &asked_at, refused);
    }
    answered
}

/// What [`answer_asked`] answers, before it keeps anything of what
/// answered at the node's socket.
fn run_as_asked(
    here: Here,
    realm: String,
    socket: PathBuf,
    (from, copies): (String, bool),
    ask: &KeysAsk,
) -> io::Result<ExitCode> {
    let (original, way, this) = (ask.original, ask.way, ask.account);
    match mycelium::ssh::asked(original, &realm) {
        Ok(KeyAsked::Link) => {
            if copies && way.is_some() {
                tell!("{from}'s line here says both that {from}{WAY_KEEPS_NO_COPIES}");
            }
            let keyed = Keyed::pinned(from, way, copies);
            run_link(here, realm, socket, &keyed, REALM_AWAITED, this).map(|()| ExitCode::SUCCESS)
        }
        Ok(KeyAsked::Attach(id)) => {
            attach(&place::held(&realm), &id, Joining::OverALink).map(|()| ExitCode::SUCCESS)
        }
        Ok(KeyAsked::AttachHosted { host, session }) => attach_hosted(&realm, &host, &session),
        Ok(KeyAsked::AttachOn { machine, id }) => {
            // Told to any key alike, before the record is read, so it
            // says nothing of it; and kept nowhere, since no key was
            // refused for what it is (round
            // council-20261206T224446246-000069, F3, F11, F24), but
            // where what answered wasn't this account's
            // ([`answer_asked`]).
            let (maker, state) = maker_kept(&socket, this)?;
            // A line that says its key came from a way, in any word
            // or in none, is no maker's whatever name it gives.
            let maker = match maker {
                Ok(maker) if maker == from && way.is_some() => {
                    Err(format!("{from}{WAY_IS_NO_MAKERS}"))
                }
                maker => maker,
            };
            match through_here(&socket, &realm, this, (maker, &from), (&machine, &id)) {
                Ok(words) => join_through(&words),
                // Told to its maker alone, as a hold that isn't there
                // is to a key that attaches: no key asked what it may
                // not.
                Err(Unopened::Missed(why)) => Err(not_found(why)),
                // No test reaches this arm: what answers would have
                // to change account between two connections of one
                // ask, and no seam is cut for that (the owner's
                // ruling of 10 December 2026). What it is handed is
                // held where it is made ([`through_here`]).
                Err(Unopened::Anothers { said, cause }) => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    Anothers { said, cause },
                )),
                Err(Unopened::Refused { said, kept }) => {
                    // Beside the record just read, where its node said
                    // that is: this login's own state folder needn't
                    // be the node's (round
                    // council-20261206T221624510-000067, F22).
                    keep_refused(&state, &from, original, &kept);
                    Err(io::Error::new(io::ErrorKind::PermissionDenied, said))
                }
            }
        }
        Err(why) => {
            let state = here.state.unwrap_or_else(place::state);
            keep_refused(&state, &from, original, &why);
            Err(io::Error::new(io::ErrorKind::PermissionDenied, why))
        }
    }
}

/// Why a key a way pinned under the maker's name is opened no session
/// on another machine, after the name its line gives it: such a key
/// is the word of whichever machine passed the way on, under whatever
/// name that machine chose ([`Keyed::FromAWay`]), and the maker's own
/// is pinned by a hand. It is kept among the keys refused and told to
/// no key. An attach by a hold's id or within a pi host is answered
/// over such a line as over any: a room joins a session on the room
/// beside it by those, under its own link key, where its maker asks
/// through it ([`join_through`]).
const WAY_IS_NO_MAKERS: &str = "'s key here was pinned from a way passed on to this machine, \
    which is the word of whichever machine passed it on: it is read as that one only over a \
    key a hand pinned";

/// What this machine opens a session on another for.
const OPENS_ONLY_FOR: &str =
    "this machine opens a session on another only for the machine that made it";

/// How long a key's ask to open a session on another machine waits
/// for this machine's node to serve and then to say where it keeps
/// its record, and how often it looks: a room's sshd answers before
/// its node serves as the room starts, and a node at work answers
/// slower than it is looked for (round
/// council-20261206T214342956-000066, F30).
const MAKER_AWAITED: (std::time::Duration, std::time::Duration) = (SWARM_WITHIN, REALM_AWAITED.1);

/// Why a key that asked this machine to open a session on another is
/// given none.
#[derive(Debug, PartialEq, Eq)]
enum Unopened {
    /// It isn't read as the key of the machine that made this one.
    Refused {
        /// What it is told: nothing of the record this machine keeps,
        /// nor of what is held where.
        said: String,
        /// What is kept of it among the keys refused, for the person
        /// of this machine: all of why, cut as any kept refusal's is
        /// ([`keep_refused`]).
        kept: String,
    },
    /// The maker's key asked for what isn't there to open now.
    Missed(String),
    /// The maker's key asked, and its node was asked nothing of its
    /// sessions, since what answers at its socket runs as another
    /// account than the key's command, or as none the system says.
    /// It is told as [`Self::Missed`] is, and kept on this machine
    /// too ([`keep_anothers`]).
    Anothers {
        /// What it is told.
        said: String,
        /// What was judged of what answered ([`cause_of`]).
        cause: String,
    },
}

/// The words that join, from this machine, the session held as `id` on
/// `machine`, as the node at `socket` says them in `realm`, for `from`,
/// the machine a pinned key proved the asker to be, where `maker` is
/// the machine read as having made this one ([`maker_kept`]); or which
/// of three things keeps them back: `from` isn't that machine, its
/// node reads no such hold on `machine`, or no link of its node's
/// reaches `machine` now ([`opened_through`]). Those words are run
/// here as `account`, so they are read only of what the system says
/// runs as it, on each connection they come by ([`stands_of`]): until
/// 10 December 2026 a key's ask rested on the socket's folder alone,
/// looked at by its path before anything was connected to, which is
/// what a window's join was taken off the day before (our council
/// 000107 of that day, F2 and F20, and the owner's ruling on it).
fn through_here(
    socket: &Path,
    realm: &str,
    account: u32,
    (maker, from): (Result<String, String>, &str),
    (machine, id): (&str, &str),
) -> Result<Vec<String>, Unopened> {
    if !matches!(&maker, Ok(maker) if maker == from) {
        // Said before the node is asked of its sessions, so no other
        // machine learns from the refusal what is held where, nor has
        // the node read them out for it.
        return opened_through(maker, from, None, (realm, machine, id));
    }
    let stands = stands_of(socket, account).map_err(|(what, why)| {
        let said = format!(
            "this machine's node didn't say {what} ({why}), so no session on {machine} is \
             opened through it now"
        );
        match cause_of(&why) {
            Some(cause) => Unopened::Anothers {
                said,
                cause: cause.to_owned(),
            },
            None => Unopened::Missed(said),
        }
    })?;
    opened_through(maker, from, Some(&stands), (realm, machine, id))
}

/// The machine kept as having made this one ([`maker_laid`]), or why
/// none is read; and the state folder its record is kept in, which a
/// refusal is kept beside. That is the folder the node at `socket`
/// says it keeps, whatever folder a key's line names: there the
/// making laid the record, and there the node reads which machine
/// is its home, where a line's own folder is one an end's first word
/// writes to (round council-20261206T224446246-000069, F19). Where
/// the node doesn't say its folders, that is all that is answered:
/// nothing of any record is read, so it is no refusal of a key and
/// passes with time, as while the node starts. What says those
/// folders names the record a maker is read from, so it is asked
/// only where it runs as `account`, this command's own
/// ([`kept_by_node`]), and a refusal for that stays one a key's ask
/// keeps ([`said_of`]).
fn maker_kept(socket: &Path, account: u32) -> io::Result<(Result<String, String>, PathBuf)> {
    let keeps = match kept_by_node(socket, MAKER_AWAITED, account) {
        Ok(Some(keeps)) => keeps,
        Ok(None) => {
            let old = "this machine's node is of a build from before this one, and doesn't \
                       say where it keeps the record of which machine made it: this machine \
                       opens a session on another once its node is started again";
            return Err(io::Error::other(old));
        }
        Err(error) => {
            let said = format!(
                "this machine opens no session on another now, as its node didn't say where \
                 it keeps the record of which machine made it: {error}"
            );
            return Err(said_of(&error, io::ErrorKind::Other, said));
        }
    };
    let state = keeps.state;
    let Some(shares) = keeps.shares else {
        let unshared = "this machine's node shares nothing, and one that shares nothing keeps \
                        no record of which machine made it";
        return Ok((Err(unshared.to_owned()), state));
    };
    let maker = maker_laid(&Places {
        quests: shares.quests,
        scratch: shares.scratch,
        home: shares.home,
        state: state.clone(),
    });
    Ok((maker, state))
}

/// The machine `places` keeps as having made this one, where the
/// record of it was laid as the machine was made; or why it names
/// none to open a session for. A record kept on the first word of an
/// end that said it made this machine ([`Places::maker_said_first`])
/// names none, as one that can't be read does: a room beside this one
/// may say that word before its maker does, and would be given a road
/// through this machine by it.
fn maker_laid(places: &Places) -> Result<String, String> {
    let maker = places
        .maker()
        .map_err(|error| {
            format!("the record of which machine made this one can't be read ({error})")
        })?
        .ok_or("no machine is kept as the one that made this one")?;
    // Read after the record, which is put in place after its mark.
    match places.maker_said_first() {
        Ok(false) => Ok(maker),
        Ok(true) => Err(format!(
            "{maker} is kept as the one that did on its own first word, which no hand has \
             checked: one that knows its maker checks the name and takes the mark \
             `said-made-by` away, with the node stopped"
        )),
        Err(error) => Err(format!(
            "whether {maker} is kept as the one that did on its own first word can't be looked \
             for ({error})"
        )),
    }
}

/// The words this machine's node says join, in `realm`, the session
/// held as `id` on `machine`, for `from`, where `maker` reads `from`
/// as the machine that made this one and `stands` is what its node
/// says of its sessions; or which of the three kept them back. They
/// are the node's own words, which it builds for a session on another
/// machine from the way its own link reaches it: `machine` and `id`
/// only pick which, so no word that is run is the asker's. A session
/// on this machine is never opened so, since the words its node says
/// for one in a pi host here are that session's own text.
///
/// A key not read as the maker's is told the first alone, in one
/// sentence whatever is held where and whatever the record says or
/// lacks: why is kept for this machine's own person (round
/// council-20261206T221624510-000067, F18).
///
/// Where the node wraps its words to join again each time the way
/// drops (`attach --on MACHINE ID --`, [`rejoin::served`]), what is
/// after the wrap is all that is answered: the end that asked joins
/// again itself, on a terminal that hears its person's Ctrl+C, and a
/// second wait here, on a terminal held raw, would hear none (round
/// council-20261206T214342956-000066, F28).
fn opened_through(
    maker: Result<String, String>,
    from: &str,
    stands: Option<&Stands>,
    (realm, machine, id): (&str, &str, &str),
) -> Result<Vec<String>, Unopened> {
    let kept = match maker {
        Ok(maker) if maker == from => None,
        Ok(maker) => Some(format!(
            "{OPENS_ONLY_FOR}, which {from} isn't: {maker} is kept as that one"
        )),
        Err(why) => Some(format!("{OPENS_ONLY_FOR}, and {why}")),
    };
    if let Some(kept) = kept {
        let said = format!(
            "{OPENS_ONLY_FOR}, and it doesn't read {from} as that one now: why is kept among \
             the keys it refused"
        );
        return Err(Unopened::Refused { said, kept });
    }
    let Some(stands) = stands else {
        return Err(Unopened::Missed(unread_as_held(machine, id)));
    };
    said_to_join(stands, (realm, machine, id)).map_err(Unopened::Missed)
}

/// That this machine's node reads no session held as `id` on `machine`.
fn unread_as_held(machine: &str, id: &str) -> String {
    format!("this machine's node reads no session held as {id} on {machine}")
}

/// The words this machine's node says join, in `realm`, the session
/// held as `id` on `machine`, among what it `stands` as, made ready to
/// run for a terminal that came here to be joined on ([`opened_through`]
/// says how); or what of them is missing. Whoever may ask is judged
/// before this, and is no matter of it.
fn said_to_join(
    stands: &Stands,
    (realm, machine, id): (&str, &str, &str),
) -> Result<Vec<String>, String> {
    if machine == stands.here {
        return Err(format!(
            "{machine} is this machine, which opens a session only on another"
        ));
    }
    let session = stands
        .sessions
        .iter()
        .find(|session| session.machine == machine && session.held.as_deref() == Some(id))
        .ok_or_else(|| unread_as_held(machine, id))?;
    // A node says no words for a hold that is no id a holder gives,
    // whatever link reaches its machine, so no link is blamed for
    // one; and one from before 8 December 2026 says words for any
    // hold, the hold one word of them, which aren't answered either.
    if !hold::is_an_id(id) {
        return Err(format!(
            "{machine} says a session is held as {id:?}, which is no hold's id, so no words \
             join it through this machine"
        ));
    }
    let words = session
        .attach
        .as_deref()
        .filter(|words| !words.is_empty())
        .ok_or_else(|| {
            format!("{id} is held on {machine}, which no link of this machine's node reaches now")
        })?;
    let wrap = rejoin::served(machine, &hold::start::attach_here(realm, id), Vec::new());
    match words.strip_prefix(wrap.as_slice()) {
        Some(there) if !there.is_empty() => Ok(asking_no_terminal(there)),
        // Words that open as this program's own and aren't that wrap
        // round a join are a wrap this build doesn't know, as its
        // node's may be until it is started again. Run whole, they
        // would wait here to join again, on a terminal held raw, by
        // SSH that asks a terminal (round
        // council-20261206T224446246-000069, F2, F18, F23).
        _ if words.first().is_some_and(|program| program == "mycelium") => Err(format!(
            "`{}`, which this machine's node says joins it, is no join over a link as this \
             build reads one, so it isn't run",
            words.join(" ")
        )),
        _ => Ok(asking_no_terminal(words)),
    }
}

/// Joins, from this terminal, the session held as `id` on `machine` by
/// the words the node at `socket` says join it in `realm`, as a pinned
/// key's ask is served ([`through_here`]), for a plain command: what
/// `attach --through` asks of a room its node reaches by a provider's
/// program, which runs it as this machine's own login. No maker is
/// looked for, since no key asked: whoever runs a command here may
/// read those words of the node and run them already, so this gives
/// the login nothing it lacks. `machine` and `id` only pick among what
/// the node says, as there, so they are held to no shape.
///
/// What answers at `socket` chooses the words run here, so it is asked
/// only where its folder is this account's alone, as a key's ask is
/// ([`its_accounts_alone`]): a provider's program may start the
/// command with no runtime folder named, and the one looked in then
/// is the temporary one, where any account could stand a socket
/// (round council-20261207T055706156-000066, F22). The folder is
/// looked at before the socket is connected to, so what is connected
/// to is judged too, by the account it runs as ([`stands_of`]). What
/// isn't said
/// is said with the socket asked, since the login a program gives
/// may look somewhere its node doesn't serve.
fn attach_through_here(
    realm: &str,
    socket: &Path,
    machine: &str,
    id: &str,
) -> io::Result<ExitCode> {
    let unopened = |why: &dyn std::fmt::Display| {
        not_found(format!(
            "{why}, so no session on {machine} is opened through this machine now"
        ))
    };
    its_accounts_alone(socket, "").map_err(|error| unopened(&error))?;
    let this = rustix::process::geteuid().as_raw();
    let stands = stands_of(socket, this).map_err(|(what, why)| {
        unopened(&format_args!(
            "this machine's node, asked at {}, didn't say {what} ({why})",
            socket.display()
        ))
    })?;
    let words = said_to_join(&stands, (realm, machine, id)).map_err(not_found)?;
    join_plainly(&words)
}

/// `words` as this machine runs them for a key's client: where they
/// run SSH, it asks the far machine no terminal (`-T` for each `-t`
/// among its options), reads no escape (`EscapeChar=none`), asks
/// its person nothing (`BatchMode=yes`) and waits five seconds at
/// most to be answered (`ConnectTimeout=5`), each said first, since
/// the first said is the one SSH keeps. This machine's terminal is
/// raw by then, so a far machine that takes no connection would
/// hold the window for as long as the kernel waits, deaf to Ctrl+C,
/// where ending as a drop lets the asker join again (round
/// council-20261206T231819663-000070, F18). Five, since the end
/// that asked takes a try that ran ten for a join that held and
/// waits only a second after it: a wait here as long, with this
/// machine's login before it, would keep those waits from growing
/// (round council-20261206T233916518-000071, F1). That terminal is the
/// asker's, so
/// a question of its own, for a password or of a host's key, would
/// be answered by what the asker types for the session (round
/// council-20261206T224446246-000069, F15). A terminal
/// asked for and refused ends SSH with 255 and nothing run (read on
/// OpenSSH 10.6p1, 6 December 2026), and a room's key is given none
/// on the room beside it; and SSH with a terminal reads a `~` typed
/// after a newline as a word to itself, so what is typed would steer
/// this machine's SSH and not only pass through it (round
/// council-20261206T221624510-000067, F16 and F17). Words that run
/// another program are left whole.
fn asking_no_terminal(words: &[String]) -> Vec<String> {
    let Some((program, rest)) = words.split_first().filter(|(program, _)| *program == "ssh") else {
        return words.to_vec();
    };
    let options = rest
        .iter()
        .position(|word| word == "--")
        .unwrap_or(rest.len());
    let (options, there) = rest.split_at(options);
    let unasked = options.iter().map(|word| match word.as_str() {
        "-t" => "-T".to_owned(),
        _ => word.clone(),
    });
    [
        program.as_str(),
        "-o",
        "EscapeChar=none",
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=5",
    ]
    .map(str::to_owned)
    .into_iter()
    .chain(unasked)
    .chain(there.iter().cloned())
    .collect()
}

/// Becomes `words`, which this machine's node says join a session on
/// another machine, for the terminal a key's client asked through
/// ([`through_here`]); it returns only when it can't, saying which
/// words didn't run. The terminal is put in raw mode first and left
/// so: a room's key is given no terminal on the room beside it, and
/// the SSH those words run asks none ([`asking_no_terminal`]), so it
/// leaves this one as it finds it, and found cooked, it would echo
/// each key and hold each line back. Raw as it is found, it passes
/// every key on as typed, Ctrl+C among them.
fn join_through(words: &[String]) -> io::Result<ExitCode> {
    let raw = Raw::held()?;
    let failed = join_started(words).map_err(|error| unrun(words, &error));
    raw.put_back();
    failed.map(|()| ExitCode::SUCCESS)
}

/// Runs `words`, which this machine's node says join a session on
/// another machine, for the terminal a plain command was given
/// ([`attach_through_here`]), and ends as they do, or as a shell says
/// a signal that ended them: 128 and the signal, as the end that asked
/// says its own join's ([`rejoin`]). The terminal is held raw while
/// they run, as a key's is ([`join_through`]), and put back as it was
/// found once they end, however they end: where a key's terminal is
/// one sshd made for its client and goes with it, this may be a
/// person's own, or one a provider's program lends the command and
/// keeps, and left raw it would hear no Ctrl+C after (round
/// council-20261207T055706156-000066, F2, F16). So the words are run
/// and waited on here, where a key's are become.
///
/// A terminate, a hangup or an interrupt sent to this command while
/// they run is handed on to them and waited out, since this command
/// ending on it would leave the terminal raw and the words running
/// with nothing to end them (round
/// council-20261207T064420250-000068, F1, F9, F18, F20): whoever
/// lent the terminal ends the command so. They are listened for from
/// before the terminal is touched. A kill can't be heard, so one
/// leaves both as before.
fn join_plainly(words: &[String]) -> io::Result<ExitCode> {
    use std::os::unix::process::ExitStatusExt as _;
    use tokio::signal::unix::{SignalKind, signal};
    let [program, arguments @ ..] = words else {
        return Err(io::Error::other("the node gave no words to join it by"));
    };
    let ended = runtime()?.block_on(async {
        let mut terminate = signal(SignalKind::terminate())?;
        let mut hangup = signal(SignalKind::hangup())?;
        let mut interrupt = signal(SignalKind::interrupt())?;
        let raw = Raw::held()?;
        let ended = async {
            let mut join = tokio::process::Command::new(program)
                .args(arguments)
                .spawn()?;
            loop {
                let heard = tokio::select! {
                    ended = join.wait() => break ended,
                    _ = terminate.recv() => rustix::process::Signal::TERM,
                    _ = hangup.recv() => rustix::process::Signal::HUP,
                    _ = interrupt.recv() => rustix::process::Signal::INT,
                };
                // None once it was waited for, which the wait above
                // says first; one that went in this moment is gone.
                let running = join.id().and_then(|id| i32::try_from(id).ok());
                if let Some(running) = running.and_then(rustix::process::Pid::from_raw) {
                    let _ = rustix::process::kill_process(running, heard);
                }
            }
        }
        .await;
        raw.put_back();
        Ok::<_, io::Error>(ended)
    })?;
    let ended = ended.map_err(|error| unrun(words, &error))?;
    let code = ended
        .code()
        .or_else(|| ended.signal().map(|signal| 128 + signal))
        .and_then(|code| u8::try_from(code).ok());
    Ok(ExitCode::from(code.unwrap_or(1)))
}

/// That `words`, which this machine's node says join a session,
/// didn't run, and why.
fn unrun(words: &[String], error: &io::Error) -> io::Error {
    let said = format!(
        "`{}`, which this machine's node says joins it, didn't run: {error}",
        words.join(" ")
    );
    io::Error::new(error.kind(), said)
}

/// This command's terminal held raw, and the modes it was found in;
/// nothing where its input is no terminal.
struct Raw(Option<rustix::termios::Termios>);

impl Raw {
    /// Puts the terminal this command reads in raw mode.
    fn held() -> io::Result<Self> {
        use rustix::termios::{self, OptionalActions};
        let input = io::stdin();
        let was = termios::isatty(&input)
            .then(|| termios::tcgetattr(&input))
            .transpose()?;
        if let Some(was) = &was {
            let mut raw = was.clone();
            raw.make_raw();
            termios::tcsetattr(&input, OptionalActions::Now, &raw)?;
        }
        Ok(Self(was))
    }

    /// Puts the terminal back in the modes it was found in.
    fn put_back(&self) {
        use rustix::termios::{self, OptionalActions};
        if let Some(was) = &self.0 {
            let _ = termios::tcsetattr(io::stdin(), OptionalActions::Now, was);
        }
    }
}

/// The most of what a key asked that a kept refusal holds, in
/// characters, the most of why, which may say what was asked
/// again, and the most of the name the key's line gives: a key
/// asks whatever it likes, a line a way passed on names whatever
/// that way said, and a line longer than the end of the file a
/// refused name's pacing reads would leave it nothing whole to
/// read ([`refused_lately`]).
const REFUSED_ASK_MOST: usize = 512;
const REFUSED_WHY_MOST: usize = 2048;
const REFUSED_FROM_MOST: usize = 200;
/// How many characters of what was judged of what answered at a
/// node's socket a kept refusal is paced by ([`keep_anothers`]):
/// more than the words either judgement says before what the system
/// gave it, and few enough that a why cut in its middle
/// ([`both_ends`]) still holds them after whatever a refusal says
/// first.
const REFUSED_CAUSE_MOST: usize = 256;

/// What stands between the two ends kept of words cut in their
/// middle ([`both_ends`]).
const CUT: &str = " [cut] ";

/// `words` whole where they are no longer than `most` characters,
/// and else what opens them and what ends them, `most` characters
/// in all with [`CUT`] between. A refusal says what was asked at
/// one end of why and the reason at the other, in whichever order
/// its sentence has them, so neither end is the one to lose.
fn both_ends(words: &str, most: usize) -> String {
    let all = words.chars().count();
    if all <= most {
        return words.to_owned();
    }
    let kept = most.saturating_sub(CUT.chars().count());
    let (opens, ends) = (kept - kept / 2, kept / 2);
    let head: String = words.chars().take(opens).collect();
    let tail: String = words.chars().skip(all - ends).collect();
    format!("{head}{CUT}{tail}")
}

/// Keeps, in `state`'s `refused-keys.jsonl`, that `from`'s key asked
/// `original` and was refused for `why`, a JSON line each: the name
/// to its first [`REFUSED_FROM_MOST`] characters, what was asked to
/// its first [`REFUSED_ASK_MOST`] beside its whole length
/// (`asked_chars`), and why whole or by its two ends
/// ([`both_ends`]), [`REFUSED_WHY_MOST`] at most, beside its whole
/// length (`why_chars`). Each of the three is so cut and then kept
/// with its control and format characters escaped, as a refusal
/// says them, so one may run past its most by its escapes and each
/// length is of the words as they came: a key asks any bytes it
/// likes, a name may be one a way passed on, and whoever reads the
/// file may print a line of it (the security seat's row of 10
/// December 2026, and the owner's order on it). What reads a line
/// compares each as kept ([`told_lately`]).
fn keep_refused(state: &Path, from: &str, original: Option<&str>, why: &str) {
    let escaped = mycelium::declared::controls_escaped;
    let first = |words: &str, most| words.chars().take(most).collect::<String>();
    let line = serde_json::json!({
        "at": jiff::Timestamp::now().to_string(),
        "from": kept_name(from),
        "asked": original.map(|asked| escaped(&first(asked, REFUSED_ASK_MOST))),
        "asked_chars": original.map(|asked| asked.chars().count()),
        "why": escaped(&both_ends(why, REFUSED_WHY_MOST)),
        "why_chars": why.chars().count(),
    });
    refusal_kept(state, &line);
}

/// A key's name as a line of `refused-keys.jsonl` holds it, and as
/// what reads a line for a name compares it ([`told_lately`],
/// [`refused_lately`]): its first [`REFUSED_FROM_MOST`] characters,
/// each control and format character among them escaped as a
/// refusal says it.
fn kept_name(from: &str) -> String {
    let first: String = from.chars().take(REFUSED_FROM_MOST).collect();
    mycelium::declared::controls_escaped(&first)
}

/// Adds `line` to `state`'s `refused-keys.jsonl`, making that
/// folder where it isn't there yet, its account's alone, and
/// saying so where it can't. A key's line may name a folder
/// nothing has made, and a refusal kept nowhere is one this
/// machine's person never reads.
fn refusal_kept(state: &Path, line: &serde_json::Value) {
    use std::os::unix::fs::DirBuilderExt as _;
    // Whole in one write, so two refusals kept at once tear neither's
    // line (round council-20261206T221624510-000067, F26).
    let line = format!("{line}\n");
    let kept = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(state)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(state.join("refused-keys.jsonl"))
        })
        .and_then(|mut file| file.write_all(line.as_bytes()));
    if let Err(error) = kept {
        tell!("mycelium: the refusal wasn't kept: {error}");
    }
}

/// Opens the realm's store for a command of this machine's own, settling
/// its realm first where none is settled yet. A command runs apart
/// from the node, so its store writes each word of a far session
/// whole ([`Folders::writing_each`]).
fn open(here: Here, realm: String) -> io::Result<(Folders, Realm, Places)> {
    let opened = open_as(here, realm, place::settle_realm)?;
    Ok((opened.0.writing_each(), opened.1, opened.2))
}

/// Opens the realm's store for this machine's node, settling its realm
/// first where none is settled yet: the one store that reads the
/// folders for the node, and so the one that may keep a far session's
/// stamp unwritten. It is told `copies`, the names the node's start
/// line gave the machine that keeps copies, which it holds for each
/// of the node's links and writes nowhere ([`Folders::told_copies`],
/// [`Folders::told_copies_dial_in`]).
fn open_node(here: Here, realm: String, copies: &Copies) -> io::Result<(Folders, Realm, Places)> {
    let opened = open_as(here, realm, place::settle_realm)?;
    let dials_in = copies_dialling_in(&opened.0, &opened.1.machine, copies.dials_in.as_deref());
    let store = (opened.0.told_copies(copies.named.as_deref())).told_copies_dial_in(dials_in);
    Ok((store, opened.1, opened.2))
}

/// The name `told` by `--copies-link-in` as this node takes it, on
/// the machine `here`: none where it is this machine's own name,
/// which no far end may say, so the word is not taken and that is
/// said. A record an earlier link left of the name is taken away
/// as the node starts, since no record is kept of that machine
/// and one left as ready would have work placed on it until its
/// link next came in; one that can't be is said and left.
fn copies_dialling_in<'told>(
    store: &Folders,
    here: &str,
    told: Option<&'told str>,
) -> Option<&'told str> {
    let name = told?;
    if name.eq_ignore_ascii_case(here) {
        tell!(
            "mycelium: --copies-link-in {name} is not taken: it is this machine's own \
             name, and the machine that keeps copies of the quests shared with this \
             machine is another"
        );
        return None;
    }
    match store.remove_machine(name) {
        Ok(false) => {}
        Ok(true) => tell!(
            "mycelium: the record an earlier link left of {name} is taken away: this node \
             is told {name} is the machine that keeps copies of the quests shared with \
             this machine, of which no record is kept, so no work is placed on it and no \
             session is carried to it; a link of {name} that stands from before this start \
             keeps what {name} says of its machine as ready until that link ends, so it is \
             to be ended once"
        ),
        Err(error) => tell!(
            "mycelium: the record an earlier link left of {name} can't be taken away \
             ({error}), so it reads as that link left it; {name}'s link, as it is let \
             in, tries again to take it away and writes it back as ready no more, and a \
             link of {name} that stands from before this start keeps what {name} says of \
             its machine as ready until that link ends, so it is to be ended once"
        ),
    }
    Some(name)
}

/// How long a dialled link waits for this machine's node to settle its
/// realm, and how often it looks: under the thirty seconds its dialler
/// waits on a hello, which began before SSH connected, so a link that
/// joins in time is heard.
const REALM_AWAITED: (std::time::Duration, std::time::Duration) = (
    std::time::Duration::from_secs(20),
    std::time::Duration::from_millis(250),
);
const _: () = assert!(REALM_AWAITED.0.as_secs() < link::dial::HELLO_WITHIN.as_secs());

/// Opens the realm's store for a dialled link. A link is let in under a
/// key that pins its realm, so it joins only the realm this machine's node
/// settled and never settles one itself. Where none is settled yet it
/// waits as `awaited` says for its node ([`node_awaited`]), since a
/// room's link can come in before its node has started, and a link
/// refused before its hello is dialled again as one unheard, up to ten
/// minutes apart. The end that opens it keeps a copy of each file it
/// writes, so it marks that one has answered here, which turns the
/// stricter close on for this machine ([`Folders::keeps_copies`]),
/// waiting for another end that is marking it no longer than is left
/// of `awaited`; one that can't mark it serves as it is, and the
/// close stays off. Its store is one apart from its node's, so it
/// writes each word of a far session whole ([`Folders::writing_each`]).
fn open_dialled(
    here: Here,
    realm: String,
    awaited: (std::time::Duration, std::time::Duration),
) -> io::Result<(Folders, Realm, Places)> {
    let given = here.machine.clone();
    let began = std::time::Instant::now();
    let opened = open_as(here, realm, |state, realm| {
        node_awaited(
            awaited,
            || place::joined_realm(state, realm),
            || match &given {
                Some(given) => Ok(Some(given.clone())),
                None => place::recorded_machine(state),
            },
        )
    })?;
    // Within what is left of the wait, which the dialler's wait on a
    // hello was sized for: none of its own on top.
    let left = awaited.0.saturating_sub(began.elapsed());
    if let Err(error) = opened.0.keeps_copies(left) {
        tell!(
            "couldn't mark that an answering end of a build that keeps copies has \
             answered here, so the stricter close stays off until an end can: \
             {error}"
        );
    }
    // Its node reads the folders through a store of its own.
    Ok((opened.0.writing_each(), opened.1, opened.2))
}

/// Waits `within` for this machine's node on a dialled link's behalf,
/// looking again `every` so often, as many times as fit. While `joined`
/// says no realm is settled (`NotFound`) it looks again, and says what it
/// last answered: another realm is refused at once, as nothing would
/// settle it. A link that had to wait then waits out the looks it has
/// left for `named` to give the name it goes by: the one it was given,
/// else the one its node records, rather than say hello under the
/// system's name. A node records it before its realm, so it is there at
/// the first look where its node settled the realm; where one of the
/// machine's own commands did, no node may have recorded one yet. With
/// none left it goes by the system's name, as a link that
/// never waited does.
fn node_awaited(
    (within, every): (std::time::Duration, std::time::Duration),
    mut joined: impl FnMut() -> io::Result<()>,
    mut named: impl FnMut() -> io::Result<Option<String>>,
) -> io::Result<()> {
    let looks = within.as_millis() / every.as_millis().max(1);
    let mut left = looks;
    loop {
        match joined() {
            Err(error) if error.kind() == io::ErrorKind::NotFound && left > 0 => {
                left -= 1;
                std::thread::sleep(every);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound && looks > 0 => {
                let waited = format!("{error}, though this link waited {within:?} for its node");
                return Err(io::Error::new(error.kind(), waited));
            }
            joined => break joined?,
        }
    }
    while left < looks && left > 0 && named()?.is_none() {
        left -= 1;
        std::thread::sleep(every);
    }
    Ok(())
}

/// Opens the realm's store once `joins` lets `realm` in: settling it, or
/// only checking it against what is settled. The store is as a node's
/// own is, which every other caller turns to writing each word
/// ([`open`], [`open_dialled`]).
fn open_as(
    here: Here,
    realm: String,
    joins: impl FnOnce(&Path, &str) -> io::Result<()>,
) -> io::Result<(Folders, Realm, Places)> {
    let state = here.state.unwrap_or_else(place::state);
    joins(&state, &realm)?;
    let store = Folders::open(
        &here.mesh.unwrap_or_else(place::mesh),
        &state.join("claims"),
    )?;
    let membership = Realm {
        name: realm,
        machine: place::machine(here.machine.as_deref(), &state)?,
    };
    Ok((store, membership, place::shares(&state)))
}

/// How long `health` waits on each of the node's answers, so its two asks
/// and its read of the store end inside the 10 seconds a daily read allows.
const HEALTH_WITHIN: std::time::Duration = std::time::Duration::from_secs(4);

/// Prints how the realm's network stands, as [`mycelium::health`] says:
/// with what this machine's store keeps of each link, or, where
/// `roomed`, a session asking the worker socket its node named to it,
/// as that node alone answered. Such a session's account is another
/// than its node's and keeps nothing of a link, so its store is neither
/// read nor made, and this machine is named as `--machine` says, else
/// as that account recorded it, else as the system does.
fn health(socket: &Path, roomed: bool, here: Here, realm: String) -> io::Result<()> {
    let (store, realm, machine) = if roomed {
        let state = here.state.unwrap_or_else(place::state);
        let machine = place::machine(here.machine.as_deref(), &state)?;
        (None, realm, machine)
    } else {
        let (store, membership, _) = open(here, realm)?;
        (Some(store), membership.name, membership.machine)
    };
    let mut client = Client::connect_within(socket, HEALTH_WITHIN)?;
    let mut slowest = std::time::Duration::ZERO;
    let mut ask = |request: &Request| -> io::Result<Response> {
        let begun = std::time::Instant::now();
        let reply = read_reply(client.ask(request)?)?;
        slowest = slowest.max(begun.elapsed());
        reply.map_err(io::Error::other)
    };
    let Response::Machines(machines) = ask(&Request::Machines)? else {
        return Err(io::Error::other(
            "the node answered machines with something else",
        ));
    };
    let Response::Sessions(sessions) = ask(&Request::Sessions)? else {
        return Err(io::Error::other(
            "the node answered sessions with something else",
        ));
    };
    let now = jiff::Timestamp::now();
    let day_ago = now.as_millisecond() - 24 * 60 * 60 * 1000;
    let read = mycelium::health::Read {
        realm: &realm,
        at: now.as_second(),
        here: &machine,
        machines: &machines,
        sessions: &sessions,
        slowest,
    };
    let Some(store) = store else {
        return print_line(&mycelium::health::line_unkept(&read));
    };
    print_line(&mycelium::health::line(
        &read,
        &mycelium::health::Kept {
            ended: |machine: &str| store.endings(machine, day_ago),
            refused: |machine: &str| store.link_refused(machine),
            linked: |machine: &str| store.linked_until(machine),
            tallied: |machine: &str| store.tally(machine),
        },
    ))
}

/// How often `balance --follow` reads the realm: as often as a link says
/// another machine's facts.
const BALANCE_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Prints how evenly the realm's machines carry its work, as
/// [`mycelium::balance`] reads it, for a person or as a JSON line, once
/// or, following, each minute.
fn balance(socket: &Path, realm: &str, asked: BalanceAsked) -> io::Result<()> {
    let BalanceAsked {
        follow,
        hours,
        output,
        here,
    } = asked;
    if let Some(hours) = hours {
        return balance_over(realm, hours, here.state, output.json());
    }
    let print = |reading: &mycelium::balance::Reading| {
        if output.json() {
            return print_line(reading);
        }
        let look = look();
        let shown = mycelium::balance::said(reading, realm, look.width, look.colour);
        writeln!(io::stdout().lock(), "{shown}")
    };
    if !follow {
        return print(&balance_read(socket)?);
    }
    let kept = here.state.unwrap_or_else(place::state).join("balance");
    std::fs::create_dir_all(&kept)?;
    let mut watch = mycelium::balance::Watch::default();
    loop {
        let began = std::time::Instant::now();
        // A node restarting or slow to answer misses a minute, not the
        // watch, so say why and read again at the next.
        match balance_read(socket) {
            Ok(mut reading) => {
                let day = jiff::Zoned::now().date();
                // The latest whole is for a node to serve; missing it a
                // minute loses nothing the day's line doesn't keep.
                let unkept = mycelium::balance::follow(&mut watch, &kept, &mut reading, day)?;
                if let Some(error) = unkept {
                    tell!("mycelium balance: couldn't keep the latest reading: {error}");
                }
                print(&reading)?;
            }
            Err(error) => tell!("mycelium balance: couldn't read the node: {error}"),
        }
        // A minute after this reading began, however long it took, so
        // ten of them fit in the ten minutes a verdict is held over.
        std::thread::sleep(mycelium::balance::rest(BALANCE_EVERY, began.elapsed()));
    }
}

/// What the node on `socket` says of the realm's machines.
fn machines_said(socket: &Path) -> io::Result<Vec<mycelium::facts::Machine>> {
    let mut client = Client::connect_within(socket, HEALTH_WITHIN)?;
    let machines = read_reply(client.ask(&Request::Machines)?)?;
    match machines.map_err(io::Error::other)? {
        Response::Machines(machines) => Ok(machines),
        _ => Err(io::Error::other(
            "the node answered machines with something else",
        )),
    }
}

/// Runs the packer's loop on the node at `socket`: a pass now and, with
/// `--follow`, again each minute, each printed as a JSON line. The kits
/// are read again each pass, as the node keeps hearing them. A pass
/// that couldn't keep its file, or that had to ask the node and got no
/// answer, so decided nothing, is said: it ends a single pass badly,
/// and a follower goes on to the next. Before any pass it ends where
/// the file's folder isn't this account's alone to write.
fn pack(socket: &Path, asked: PackAsked) -> io::Result<()> {
    let PackAsked {
        cordon,
        follow,
        here,
    } = asked;
    let unowned = |why| format!("{} can't be the loop's file: {why}", cordon.display());
    mycelium::balance::Cordon::owned(&cordon)
        .map_err(unowned)
        .map_err(io::Error::other)?;
    let state = here.state.unwrap_or_else(place::state);
    loop {
        let began = std::time::Instant::now();
        let kits = mycelium::placement::Kits::at(state.join("kits.tsv"));
        let balance = state.join("balance");
        let mut machines = || machines_said(socket);
        let now = jiff::Timestamp::now();
        let failed = match mycelium::balance::pass(&balance, &kits, &mut machines, &cordon, now) {
            Ok(act) => {
                print_line(&act)?;
                let unkept = |why| format!("couldn't keep {}: {why}", cordon.display());
                act.unkept.map(unkept)
            }
            Err(error) => Some(format!(
                "couldn't read the node, so decided nothing: {error}"
            )),
        };
        match failed {
            Some(failed) if follow => tell!("mycelium pack: {failed}"),
            Some(failed) => return Err(io::Error::other(failed)),
            None => {}
        }
        if !follow {
            return Ok(());
        }
        std::thread::sleep(mycelium::balance::rest(BALANCE_EVERY, began.elapsed()));
    }
}

/// Prints what the machines that cost money carried over the last
/// `hours`, by the readings kept in `state`'s `balance`, as a JSON line
/// or, for a person, a line for `realm`.
fn balance_over(realm: &str, hours: u16, state: Option<PathBuf>, json: bool) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(hours)))
        .map_err(io::Error::other)?;
    // A follower names a day's file by its own calendar, which may be a
    // day behind this asker's: the file of the day before is read too,
    // and each line's own time says whether it is of the stretch.
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let since_day = since_day.yesterday().unwrap_or(since_day);
    let kept = state.unwrap_or_else(place::state).join("balance");
    let readings: Vec<mycelium::balance::Reading> = kept_lines(&kept, since_day)?;
    let Some(stretch) = mycelium::balance::over(&readings, since, hours) else {
        let last = if hours == 1 {
            "hour".to_owned()
        } else {
            format!("{hours} hours")
        };
        // A machine that keeps no line is sent to where one is kept; one
        // that keeps them is told what they don't say, not to start what
        // already runs.
        let silent = mycelium::balance::within(&readings, since, hours).len();
        let why = match silent {
            0 => format!(
                "no reading was kept in the last {last}; \
                 `mycelium balance --follow` keeps one each minute, in {}, \
                 on the machine that runs it, and no other keeps any",
                kept.display()
            ),
            _ => format!(
                "none of the {silent} {} kept in the last {last} says what the machines that \
                 cost money carry: none cost money then, or an older \
                 `mycelium balance --follow` kept {}, in {}",
                if silent == 1 { "reading" } else { "readings" },
                if silent == 1 { "it" } else { "them" },
                kept.display()
            ),
        };
        return Err(io::Error::other(why));
    };
    if json {
        return print_line(&stretch);
    }
    let shown = mycelium::balance::stretch_said(&stretch, realm);
    writeln!(io::stdout().lock(), "{shown}")
}

/// Prints what hindsight says of the placements kept over the last
/// `hours`, judged by the balance kept beside them, or, given a file of
/// weights to `replay`, what placing them again under those says, each
/// machine judged by what the node read through `reads` guards now.
fn placements(reads: &Path, asked: PlacementsAsked) -> io::Result<()> {
    let PlacementsAsked {
        hours,
        replay,
        here,
    } = asked;
    let weights: Option<mycelium::placement::Weights> = replay
        .as_deref()
        .map(|path| {
            let named = |why: String| io::Error::other(format!("{}: {why}", path.display()));
            let said = std::fs::read_to_string(path).map_err(|error| named(error.to_string()))?;
            mycelium::placement::Weights::read(&said).map_err(named)
        })
        .transpose()?;
    let state = here.state.unwrap_or_else(place::state);
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(hours)))
        .map_err(io::Error::other)?;
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let records: Vec<mycelium::placements::Record> =
        kept_lines(&state.join("placements"), since_day)?
            .into_iter()
            .filter(|record: &mycelium::placements::Record| {
                record
                    .at
                    .parse()
                    .is_ok_and(|at: jiff::Timestamp| at >= since)
            })
            .collect();
    let readings: Vec<mycelium::balance::Reading> = kept_lines(&state.join("balance"), since_day)?
        .into_iter()
        .filter(|reading: &mycelium::balance::Reading| {
            reading.measures == mycelium::balance::MEASURES
                && reading
                    .at
                    .parse()
                    .is_ok_and(|at: jiff::Timestamp| at >= since)
        })
        .collect();
    match weights {
        Some(weights) => {
            let guarded = guarded_by(reads);
            print_line(&mycelium::replay::replay(
                &records, &readings, &weights, &guarded,
            ))
        }
        None => print_line(&mycelium::hindsight::judge(&records, &readings)),
    }
}

/// Prints how long the acts kept in this machine's timings over the last
/// `hours` took, each act and each of its steps.
fn timings(asked: &TimingsAsked) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(asked.hours)))
        .map_err(io::Error::other)?;
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let folder = timings_folder(&asked.here);
    let records: Vec<mycelium::timings::Record> = kept_lines(&folder, since_day)?
        .into_iter()
        .filter(|record: &mycelium::timings::Record| {
            record
                .at
                .parse()
                .is_ok_and(|at: jiff::Timestamp| at >= since)
        })
        .collect();
    print_line(&serde_json::json!({
        "hours": asked.hours,
        "acts": mycelium::timings::summary(&records),
    }))
}

/// Every line of the day files in `folder` from `since` on that reads as
/// a `T`, in day order; a folder not yet made holds none, and a line that
/// doesn't read is passed over, as one cut short by a crash would be.
fn kept_lines<T: serde::de::DeserializeOwned>(
    folder: &Path,
    since: jiff::civil::Date,
) -> io::Result<Vec<T>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut days: Vec<(jiff::civil::Date, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let day = path
                .file_name()?
                .to_str()?
                .strip_suffix(".jsonl")?
                .parse()
                .ok()?;
            Some((day, path))
        })
        .filter(|&(day, _)| day >= since)
        .collect();
    days.sort();
    let mut lines = Vec::new();
    for (_, path) in days {
        let text = std::fs::read_to_string(path)?;
        lines.extend(
            text.lines()
                .filter_map(|line| serde_json::from_str(line).ok()),
        );
    }
    Ok(lines)
}

/// Reads the realm's balance from the node's machines and sessions.
fn balance_read(socket: &Path) -> io::Result<mycelium::balance::Reading> {
    let mut client = Client::connect_within(socket, HEALTH_WITHIN)?;
    let machines = read_reply(client.ask(&Request::Machines)?)?;
    let Response::Machines(machines) = machines.map_err(io::Error::other)? else {
        return Err(io::Error::other(
            "the node answered machines with something else",
        ));
    };
    let Response::Sessions(sessions) = client.ask(&Request::Sessions)?.map_err(io::Error::other)?
    else {
        return Err(io::Error::other(
            "the node answered sessions with something else",
        ));
    };
    Ok(mycelium::balance::read(
        &machines,
        &sessions,
        jiff::Timestamp::now(),
    ))
}

/// How long `swarm` waits on each of the node's answers, as `health` does.
const SWARM_WITHIN: std::time::Duration = std::time::Duration::from_secs(4);

/// How long a steer of the swarm waits on the node's answer: past the 30
/// seconds a link gives another machine to say it was told.
const STEER_WITHIN: std::time::Duration = std::time::Duration::from_secs(35);

/// How wide a terminal is drawn on where neither `COLUMNS` nor the
/// terminal says.
const WIDTH_UNSAID: usize = 80;

/// Prints the swarm's teams, or the one `team` names, as
/// [`mycelium::swarm`] draws them, or each team's record as a JSON line.
fn swarm(socket: &Path, realm: &str, team: Option<&str>, json: bool) -> io::Result<()> {
    let swarm = mycelium::swarm::read(socket, realm, SWARM_WITHIN)?;
    if json {
        return swarm.teams.iter().try_for_each(print_line);
    }
    let look = look();
    let shown = match team {
        Some(team) => mycelium::swarm::team(&swarm, team, &look).map_err(not_found)?,
        None => mycelium::swarm::overview(&swarm, &look),
    };
    writeln!(io::stdout().lock(), "{shown}")
}

/// How wide stdout is drawn on: into a terminal, `COLUMNS`, then what the
/// terminal `said`, then [`WIDTH_UNSAID`], as core.nix's commands read it;
/// `COLUMNS` first because no shell exports it, so it's mostly there only
/// when someone asked for that width; an editor's terminal can pass on a
/// stale one, which, where the terminal says its width, can only draw
/// narrower. It's read as a terminal's own width is, at most a `u16`,
/// and no wider than a terminal that says, since a line past its edge
/// only wraps. Into a pipe `COLUMNS` isn't read, as the
/// kit's commands don't read it there, and everything is drawn
/// [`WHOLE`](mycelium::swarm::WHOLE).
fn width(terminal: bool, columns: Option<&str>, said: Option<u16>) -> usize {
    if !terminal {
        return mycelium::swarm::WHOLE;
    }
    let said = said.filter(|cells| *cells > 0);
    columns
        .and_then(|columns| columns.trim().parse::<u16>().ok())
        .filter(|cells| *cells > 0)
        .map(|cells| said.map_or(cells, |said| cells.min(said)))
        .or(said)
        .map_or(WIDTH_UNSAID, usize::from)
}

/// How a person's terminal is drawn on: as [`width`] finds it, in colour
/// unless it isn't one or `NO_COLOR` is set, with the theme's marks.
fn look() -> mycelium::swarm::Look {
    use std::io::IsTerminal as _;
    let stdout = io::stdout();
    let terminal = stdout.is_terminal();
    let columns = std::env::var("COLUMNS").ok();
    let said = rustix::termios::tcgetwinsize(&stdout)
        .ok()
        .map(|size| size.ws_col);
    let width = width(terminal, columns.as_deref(), said);
    mycelium::swarm::Look {
        width,
        colour: terminal && std::env::var_os("NO_COLOR").is_none(),
        now: jiff::Zoned::now(),
        shapes: mycelium::swarm::Shapes::read(),
    }
}

/// That nothing, or more than one thing, goes by what was asked, as `why`
/// says.
fn not_found(why: String) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, why)
}

/// Draws every network, or the one `asked` names, as
/// [`mycelium::networks`] draws them, or prints each as a JSON line, the
/// cells after them. Where no node's socket stands and none is named,
/// they are read through the `worker` socket as the cells are
/// ([`cells_read`]), since they are drawn of the cells and nothing more.
fn networks(
    socket: &Path,
    worker: Option<&Path>,
    realm: &str,
    asked: &NetworksAsked,
) -> io::Result<()> {
    use mycelium::networks;
    if asked.watching.watch {
        return watched(|| drawn_networks(socket, worker, realm, asked));
    }
    if asked.output.json() {
        let (mycelium, _) = cells_read(socket, worker, realm)?;
        let name = asked.words.join(" ");
        if asked.counts {
            let counted = |network: &networks::Network| {
                let mut line = serde_json::json!(network);
                if let Some(fields) = line.as_object_mut() {
                    fields.remove("cells");
                }
                line
            };
            if name.is_empty() {
                return mycelium
                    .networks
                    .iter()
                    .map(counted)
                    .try_for_each(|line| print_line(&line));
            }
            let network = mycelium.named_network(&name).map_err(not_found)?;
            return print_line(&counted(network));
        }
        if name.is_empty() {
            return mycelium.lines().iter().try_for_each(print_line);
        }
        let network = mycelium.named_network(&name).map_err(not_found)?;
        print_line(network)?;
        let cells = network.cells.iter().filter_map(|cell| mycelium.cell(cell));
        return cells.into_iter().try_for_each(print_line);
    }
    let shown = drawn_networks(socket, worker, realm, asked)?;
    writeln!(io::stdout().lock(), "{shown}")
}

/// Every network, or the one `asked` names, as [`mycelium::networks`]
/// draws them to this terminal now.
fn drawn_networks(
    socket: &Path,
    worker: Option<&Path>,
    realm: &str,
    asked: &NetworksAsked,
) -> io::Result<String> {
    use mycelium::networks;
    let (mycelium, _) = cells_read(socket, worker, realm)?;
    let name = asked.words.join(" ");
    let look = look();
    if name.is_empty() {
        return Ok(networks::overview(&mycelium, &look, asked.cells, asked.all));
    }
    networks::network(&mycelium, &name, &look, asked.all).map_err(not_found)
}

/// The worker socket a read of the realm goes through in place of the
/// node's socket `node`: the one the node named to this process, as it
/// names it to a session it holds on a room, where that session runs as
/// an account of its own with no node socket, and only where none is
/// `named` and no node's socket is there.
fn worker_socket_for_reads(
    named: bool,
    node: &Path,
    worker: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if named || node.exists() {
        return None;
    }
    worker.map(PathBuf::from)
}

/// The `worker` socket told, where it is asked past what stands at
/// `node` and is no node's ([`own_socket_passed_over`]); asked of a
/// realm the process is held in, with no socket named.
fn worker_socket_past_own(node: &Path, worker: Option<std::ffi::OsString>) -> Option<PathBuf> {
    let worker = PathBuf::from(worker?);
    let me = rustix::process::geteuid().as_raw();
    own_socket_passed_over(holder_of(&worker), placer_of(node), me).then_some(worker)
}

/// Whether `action` is one that asks the worker socket this process
/// was told, where it asks one: a read of the realm or of what cells
/// sense, a machine's cells or the networks drawn of them, a sprout
/// below its own hold, a run on a room beside its own, a session's
/// carry of itself, or its share of a quest to no machine by name.
fn asks_worker(action: &Action) -> bool {
    let begins = match action {
        Action::Sprout(_)
        | Action::Carry {
            itself: true,
            why: Some(_),
            ..
        } => true,
        Action::Run(asked) => seats_room(asked).is_some(),
        Action::Share(sharing) => sharing.to.is_none(),
        _ => false,
    };
    read_roomed(action) || begins || matches!(action, Action::Cells(_) | Action::Networks(_))
}

/// Whether `action` is one asked of a worker socket where the process
/// is held in the realm it asks of, and of a node's own socket where
/// it isn't.
fn read_roomed(action: &Action) -> bool {
    matches!(
        action,
        Action::Sessions(_)
            | Action::Balance(_)
            | Action::Pack(_)
            | Action::Place { .. }
            | Action::Sensed(_)
            | Action::Machines { .. }
            | Action::Machine { name: Some(_) }
            | Action::Stood { .. }
            | Action::Stands { .. }
            | Action::Health { .. }
            | Action::Hyphae(_)
            | Action::Messages { .. }
            | Action::Unanswered(_)
            | Action::Forage(_)
            | Action::Receptors(ReceptorsAsked {
                act: ReceptorAct::Wants(_) | ReceptorAct::Found(_)
            })
    )
}

/// Whether a node's socket owned by the account `node` is passed over
/// for the worker socket it was told, owned by the account `worker`,
/// by a process of the account `me`; an owner is none where its
/// socket couldn't be read. On a room the node is an account of its
/// own and every lane another, in whose runtime folder a node's socket
/// is looked for: one there that the lanes' account owns was put by a
/// lane, and asked in the node's place it would answer every lane as
/// the node. At home the node is the asker's own account, whose
/// worker socket is its own too, and its socket is asked as before.
fn own_socket_passed_over(worker: Option<u32>, node: Option<u32>, me: u32) -> bool {
    matches!((worker, node), (Some(worker), Some(node)) if node == me && worker != me)
}

/// Whether `realm` is the one this process was `told` it is held in. A
/// worker socket is of the node that holds the process, which told it
/// its realm with the socket, and the sessions and machines it answers
/// name no realm: so another realm's are never asked of it, nor any
/// where it was told none, and are said to have no node here instead.
fn told_this_realm(realm: &str, told: Option<&str>) -> bool {
    told == Some(realm)
}

/// The account that put what stands at `path` there, or none where
/// nothing does. A link is its placer's, whatever it points at: read
/// through, one a lane planted would read as the account of what it
/// points at, and could be pointed at the lane's own socket once
/// judged.
fn placer_of(path: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::symlink_metadata(path)
        .ok()
        .map(|found| found.uid())
}

/// The account the worker socket at `path` is, or none where it can't
/// be told. One that isn't there, as while its node restarts or is
/// stopped, is its folder's account's, which is the node's alone to
/// change: so a socket a lane planted is passed over then too, and
/// the run fails on no node answering.
fn holder_of(path: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::metadata(path)
        .or_else(|_| std::fs::metadata(path.parent().unwrap_or(path)))
        .ok()
        .map(|found| found.uid())
}

/// The node's `reply` to a read of the realm, or what to do where a
/// worker socket's node is from before it answered them, rather than
/// its words for an ask it doesn't know.
fn read_reply(reply: Reply) -> io::Result<Reply> {
    match reply {
        Err(why) if why.starts_with(NO_SUCH_ASK) => Err(io::Error::other(format!(
            "the node here was started before it read the realm through its worker socket: \
             restart it on this build ({why})"
        ))),
        reply => Ok(reply),
    }
}

/// Prints the node's answer to `request`, a read of the realm, as
/// [`read_reply`] takes it.
fn print_read(socket: &Path, request: &Request) -> io::Result<()> {
    print_line(&read_reply(Client::connect(socket)?.ask(request)?)?)
}

/// Prints what the node at `socket` has on each machine it links
/// ([`Request::Business`]), a line of JSON, or nothing where it
/// answers none, which fails saying why. A node started before it
/// took the word refuses it as no request, and this is run first on
/// such a node, right after a build is taken: so that refusal says to
/// restart the node, and ends as a failure a pipe can't read as an
/// answer. A node of a later build may weigh what this one reads
/// none of: printed through this build's words its rows would lose
/// that, beside a `weighs` that still named it, so a machine with
/// something on it would read as weighed and empty. That fails too,
/// naming the words this build reads none of, as does an answer that
/// names nothing it weighed, of which no row can be told whole.
fn print_business(socket: &Path) -> io::Result<()> {
    use mycelium::wire::Linked;
    let unread = |said: &mycelium::wire::Business| -> Vec<String> {
        let unknown = |one: &&String| !Linked::WEIGHS.contains(&one.as_str());
        said.weighs.iter().filter(unknown).cloned().collect()
    };
    match Client::connect(socket)?.ask(&Request::Business)? {
        Ok(Response::Business(said)) if said.weighs.is_empty() => Err(io::Error::other(
            "the node here names nothing it weighed, so no row of its answer can be told \
             whole: ask it with the build it runs",
        )),
        Ok(Response::Business(said)) if !unread(&said).is_empty() => {
            Err(io::Error::other(format!(
                "the node here weighs {}, more than this build of mycelium reads: it reads \
                 none of {}, so ask the node with the build it runs",
                said.weighs.join(", "),
                unread(&said).join(", ")
            )))
        }
        answer @ Ok(Response::Business(_)) => print_line(&answer),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than what it has on its links",
        )),
        Err(why) if why.starts_with("not a request: unknown variant") => {
            Err(io::Error::other(format!(
                "the node here was started before it said what it has on its links: \
                 restart it on this build ({why})"
            )))
        }
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Prints which links the node at `socket` would let rest
/// ([`Request::Rests`]), a line of JSON, failing as
/// [`print_business`] does and for the same reasons: at a node
/// started before it took the word, saying to restart it; at an
/// answer that names nothing it weighed; and at one that weighs what
/// this build reads none of, naming those words, since a machine
/// kept by one of them alone would be printed as one whose link
/// would rest. It fails for one reason more: at a node that weighs
/// less than this build does, naming what it weighs none of and
/// saying to restart it, since that node says a rest of a machine
/// this build would keep.
fn print_rests(socket: &Path) -> io::Result<()> {
    use mycelium::wire::Rest;
    let unread = |said: &mycelium::wire::Rests| -> Vec<String> {
        let unknown = |one: &&String| !Rest::WEIGHS.contains(&one.as_str());
        said.weighs.iter().filter(unknown).cloned().collect()
    };
    let unweighed = |said: &mycelium::wire::Rests| -> Vec<&str> {
        let weighed = |one: &&&str| !said.weighs.iter().any(|name| name == **one);
        Rest::WEIGHS.iter().filter(weighed).copied().collect()
    };
    match Client::connect(socket)?.ask(&Request::Rests)? {
        Ok(Response::Rests(said)) if said.weighs.is_empty() => Err(io::Error::other(
            "the node here names nothing it weighed, so no machine of its answer can be \
             told as one whose link would rest: ask it with the build it runs",
        )),
        Ok(Response::Rests(said)) if !unread(&said).is_empty() => Err(io::Error::other(format!(
            "the node here weighs {}, more than this build of mycelium reads: it reads none \
             of {}, so ask the node with the build it runs",
            said.weighs.join(", "),
            unread(&said).join(", ")
        ))),
        Ok(Response::Rests(said)) if !unweighed(&said).is_empty() => {
            Err(io::Error::other(format!(
                "the node here weighs none of {}, which this build of mycelium does, so it \
                 may say a rest of a machine this build would keep: restart it on this build",
                unweighed(&said).join(", ")
            )))
        }
        answer @ Ok(Response::Rests(_)) => print_line(&answer),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than which links it would let rest",
        )),
        Err(why) if why.starts_with("not a request: unknown variant") => {
            Err(io::Error::other(format!(
                "the node here was started before it said which links it would let rest: \
                 restart it on this build ({why})"
            )))
        }
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Says once, for as long as this command runs, that the cells drawn are
/// this machine's alone and `why`, as its node says it, or that its node
/// is from before it said.
fn say_alone(why: Option<&str>) {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| match why {
        Some(why) => tell!("mycelium: these are this machine's cells alone: {why}"),
        None => tell!(
            "mycelium: these are this machine's cells alone: the node here was started before \
             it read the realm through its worker socket, so restart it on this build"
        ),
    });
}

/// The mycelium a read of the cells draws, and the socket that says more
/// of a machine than its cell, where one does. It is the node's at
/// `socket`; or, for a session with no node socket, what the `worker`
/// socket its node named to it answers ([`worker_socket_for_reads`]):
/// the realm's where the node lets its hold read the realm, and this
/// machine's alone, with no socket saying more, where it doesn't, as it
/// doesn't a strict hold, saying why. A read of the realm that fails is
/// an error, as on the node's own socket, never this machine's cells in
/// its place.
fn cells_read<'a>(
    socket: &'a Path,
    worker: Option<&'a Path>,
    realm: &str,
) -> io::Result<(mycelium::networks::Mycelium, Option<&'a Path>)> {
    use mycelium::networks::{Reach, read, read_roomed};
    let Some(worker) = worker else {
        return Ok((read(socket, realm, SWARM_WITHIN)?, Some(socket)));
    };
    // This machine's first: every hold may read them, and their answer
    // names the node's realm, so cells of another realm are refused
    // before any are drawn under this one's name.
    let (here, reach) = read_roomed(worker, realm, SWARM_WITHIN)?;
    match reach {
        Reach::Realm => Ok((read(worker, realm, SWARM_WITHIN)?, Some(worker))),
        Reach::Here(why) => {
            say_alone(why.as_deref());
            Ok((here, None))
        }
    }
}

/// Lists every cell, or says the one `asked` names, a machine as
/// `machines NAME` says it, or prints each as a JSON line. Where no
/// node's socket stands and none is named, they are read through the
/// `worker` socket ([`cells_read`]).
fn cells(socket: &Path, worker: Option<&Path>, realm: &str, asked: &CellsAsked) -> io::Result<()> {
    use mycelium::networks::Is;
    if asked.watching.watch {
        return watched(|| drawn_cells(socket, worker, realm, asked));
    }
    if asked.output.json() {
        let (mycelium, more) = cells_read(socket, worker, realm)?;
        let name = asked.words.join(" ");
        if name.is_empty() {
            let cells = mycelium.cells.iter();
            let standing = &asked.standing;
            return cells
                .filter(|cell| standing.is_empty() || cell.stands_as(standing))
                .try_for_each(print_line);
        }
        let cell = mycelium.named_cell(&name).map_err(not_found)?;
        // Read of this machine alone, no socket says more of a machine
        // than its cell.
        if let (Is::Machine, Some(more)) = (cell.is, more) {
            let machines = Client::connect(more)?.ask(&Request::Machines)?;
            return print_line(&one_machine(machines, Vec::new(), &cell.name)?);
        }
        return print_line(cell);
    }
    let shown = drawn_cells(socket, worker, realm, asked)?;
    writeln!(io::stdout().lock(), "{shown}")
}

/// Every cell, or the one `asked` names, as [`mycelium::networks`] draws
/// them to this terminal now; a machine as `machines NAME` says it.
fn drawn_cells(
    socket: &Path,
    worker: Option<&Path>,
    realm: &str,
    asked: &CellsAsked,
) -> io::Result<String> {
    use mycelium::networks::{self, Is};
    let (mycelium, more) = cells_read(socket, worker, realm)?;
    let name = asked.words.join(" ");
    if name.is_empty() {
        return Ok(networks::cells(
            &mycelium,
            &look(),
            asked.all,
            &asked.standing,
        ));
    }
    let cell = mycelium.named_cell(&name).map_err(not_found)?;
    if let (Is::Machine, Some(more)) = (cell.is, more) {
        let machines = Client::connect(more)?.ask(&Request::Machines)?;
        return serde_json::to_string(&one_machine(machines, Vec::new(), &cell.name)?)
            .map_err(io::Error::other);
    }
    Ok(networks::cell(&mycelium, cell, &look()))
}

/// How often `--watch` draws again.
const WATCH_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Draws what `draw` makes in place, again every [`WATCH_EVERY`], until
/// stopped or the terminal goes; a drawing that fails says why where it
/// would have been, and is tried again, as a node restarting comes back.
/// Refused where stdout is no terminal, which would take its escapes
/// every two seconds forever; and clap refuses it with `-o json`, since
/// a program asks again when it wants.
fn watched(mut draw: impl FnMut() -> io::Result<String>) -> io::Result<()> {
    use std::io::IsTerminal as _;
    if !io::stdout().is_terminal() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--watch redraws a terminal; without one, ask again when you want",
        ));
    }
    loop {
        let shown = draw().unwrap_or_else(|why| format!("mycelium: {why}; trying again"));
        let rows = rustix::termios::tcgetwinsize(io::stdout())
            .ok()
            .filter(|size| size.ws_row > 0)
            .map_or(usize::MAX, |size| usize::from(size.ws_row));
        let mut out = io::stdout().lock();
        out.write_all(in_place(&shown, rows).as_bytes())?;
        out.flush()?;
        drop(out);
        std::thread::sleep(WATCH_EVERY);
    }
}

/// `shown` drawn over what the terminal shows, from its top: each line
/// clears what was after it, and what was below the last is cleared, so
/// nothing blinks. It's cut to `rows` less one, so it never scrolls.
fn in_place(shown: &str, rows: usize) -> String {
    let mut framed = String::from("\x1b[H");
    for line in shown.lines().take(rows.saturating_sub(1).max(1)) {
        framed.push_str(line);
        framed.push_str("\x1b[K\n");
    }
    framed.push_str("\x1b[J");
    framed
}

/// Does what `words` ask of the swarm: shows it or a team, steers one,
/// or, for a shell to complete, prints each team as it's typed.
fn in_swarm(
    socket: &Path,
    realm: &str,
    words: &[String],
    json: bool,
    names: bool,
) -> io::Result<()> {
    use mycelium::swarm::steers::Act;
    if names {
        let swarm = mycelium::swarm::read(socket, realm, SWARM_WITHIN)?;
        let typed = mycelium::swarm::typed(&swarm);
        let mut out = io::stdout().lock();
        return typed.iter().try_for_each(|name| writeln!(out, "{name}"));
    }
    match swarm_asked(words).map_err(asked_wrongly_by)? {
        SwarmAsked::Show(team) => swarm(socket, realm, team.as_deref(), json),
        SwarmAsked::Say { name, words, now } => {
            steer_swarm(socket, realm, Act::Say { words, now }, &name)
        }
        SwarmAsked::Pause(name) => steer_swarm(socket, realm, Act::Pause, &name),
        SwarmAsked::Resume(name) => steer_swarm(socket, realm, Act::Resume, &name),
    }
}

/// Does `act` to the swarm as its person, saying back who was told.
fn steer_swarm(
    socket: &Path,
    realm: &str,
    act: mycelium::swarm::steers::Act,
    name: &str,
) -> io::Result<()> {
    use mycelium::swarm::steers;
    let swarm = mycelium::swarm::read(socket, realm, SWARM_WITHIN)?;
    let aim = steers::aim(&swarm, act, name)
        .map_err(|why| io::Error::new(io::ErrorKind::NotFound, why))?;
    let at = jiff::Timestamp::now().to_string();
    let answers = steers::send(socket, STEER_WITHIN, &aim, &at)?;
    let said = steers::told(&aim, &answers).map_err(io::Error::other)?;
    writeln!(io::stdout().lock(), "{said}")
}

/// How long past its bound a share told to wait may take to say what it
/// found: whoever runs it under a time of their own, as the harness's
/// spawn does, is answered before that time ends it having said nothing.
/// Longer than the wait's own last looks take where this machine's node
/// answers none of them, two asks of two seconds a look, so what those
/// find is still what is said.
const SHARE_SAYS_PAST: std::time::Duration = std::time::Duration::from_secs(10);

/// Shares `quest`, and if told `to`, waits as long as `within` seconds for
/// that machine to hold it, printing what it found as a JSON line whatever
/// it was, and failing with why unless held. The seconds count from
/// before the quest is offered, and one still held up
/// [`SHARE_SAYS_PAST`] them is said refused ([`shared_within`]).
fn share(sharing: Sharing, realm: String, socket: &Path) -> io::Result<()> {
    let Sharing {
        here,
        quest,
        scratch,
        to,
        within,
        seat,
        given,
        ..
    } = sharing;
    let gift = if seat { Gift::Seat } else { given.gift() };
    let (_, membership, shares) = open(here, realm)?;
    let Some(to) = to else {
        return writeln!(io::stdout().lock(), "{}", shares.offer(&quest, &scratch)?);
    };
    let machine = membership.machine;
    let marks = shares.clone();
    let (reached, writing, lifted) = if to == machine {
        let why = format!("{to} is this machine, so {quest} is there already");
        (Ok(Reached::refused(&quest, &to, why)), None, None)
    } else {
        let within = std::time::Duration::from_secs(within);
        let what = (quest.clone(), scratch, gift);
        shared_within(shares, what, (machine, to.clone()), within, socket)
    };
    let reached = reached.unwrap_or_else(|error| Reached::refused(&quest, &to, error.to_string()));
    let reached = &reached;
    let attachments = marks.given_attachments(&to, &quest).then_some("given");
    print_line(&Shared {
        reached,
        writing,
        attachments,
        lifted_taking_back: lifted.map(|at| at.to_string()),
    })?;
    scratch_left(reached, writing, socket);
    match &reached.why {
        Some(why) if !reached.held => Err(io::Error::other(why.clone())),
        _ => Ok(()),
    }
}

/// Whether the machine `to` is marked as writing `quest`, whole or as a
/// seat, read only where `to` is one folder's name, so no mark is read
/// outside the gifts'.
fn writes_it(shares: &Places, to: &str, quest: &str) -> bool {
    let name = std::path::Component::Normal(to.as_ref());
    let marked = || shares.given_to_write(to, quest) || shares.given_a_seat(to, quest);
    Path::new(to).components().eq([name]) && marked()
}

/// Says on stderr what a share that takes no writing back leaves of
/// the writing it found the machine `to` given of `quest`: one that
/// names none, that it stays, whole or a seat; and one that asked
/// `--seat` of a machine given the quest whole, that it stays whole,
/// a seat being less, with what narrows it. A seat asked of a seat
/// is said nothing.
fn writing_stays(shares: &Places, (to, quest): (&str, &str), gift: Gift) {
    let seated = shares.given_a_seat(to, quest);
    match (gift, seated) {
        (Gift::Seat, true) => {}
        (Gift::Seat, false) => tell!(
            "mycelium: {quest} stays given to {to} to write whole, as it was: --seat \
             narrows no writing. `mycelium share {quest} --to {to} --wait --read` takes \
             it back, and --seat after that gives the seat alone"
        ),
        (_, true) => tell!(
            "mycelium: {quest} stays given to {to} as a seat, as it was: a share takes \
             its writing back only with --read"
        ),
        (_, false) => tell!(
            "mycelium: {quest} stays given to {to} to write, as it was: a share takes \
             the writing back only with --read"
        ),
    }
}

/// Shares `quest` with its `scratch` and gives it to the machine `to` as
/// `gift` says. Writing `--read` takes back is taken back first, which
/// needs no ledger, so a share refused or held up after has taken it
/// back all the same: `took` is set as it is, to whether it could be,
/// and one that can't take it back fails saying it stands. Writing
/// taken back, or left by a share that named none, is said on stderr.
/// So are the attachments a `--read` with no `--attachments` takes
/// back, as early, and those `--attachments` gives a machine not given
/// them yet, once the quest is shared. A machine given the quest to
/// write while that sharing waited, as a carry of it does, is left
/// writing it and given no attachments apart, a writer being sent
/// them all: [`writing_left`] says so as the share answers. `--seat`
/// gives a seat once the quest is shared, to a machine not given it
/// whole, and `--write` gives a seat the rest, which the mark's
/// writer says.
fn given_as(
    shares: &Places,
    (to, quest): (&str, &str),
    scratch: &[String],
    (gift, took): (Gift, &OnceLock<bool>),
) -> io::Result<()> {
    match gift {
        Gift::Read | Gift::Attached if writes_it(shares, to, quest) => {
            let back = shares.give(to, quest);
            // Set here alone, and once a share.
            let _ = took.set(back.is_ok());
            back.map_err(|error| {
                let why = format!(
                    "{quest} stays given to {to} to write, since its writing couldn't be \
                     taken back: {error}"
                );
                io::Error::new(error.kind(), why)
            })?;
            tell!(
                "mycelium: {quest} is given to {to} only to read from now, as --read asked: \
                 what it wrote of it that this machine hasn't taken, and what it writes \
                 from now, comes home no longer, but its own journal of each day"
            );
        }
        Gift::Read if shares.given_attachments(to, quest) => {
            shares.give(to, quest).map_err(|error| {
                let why = format!(
                    "{quest}'s attachments stay given to {to} whole, since they couldn't \
                     be taken back: {error}"
                );
                io::Error::new(error.kind(), why)
            })?;
            tell!(
                "mycelium: {quest}'s attachments are given to {to} whole no longer, as \
                 --read with no --attachments asked: those over 256 KiB stay on this \
                 machine from now"
            );
        }
        Gift::Stands | Gift::Seat if writes_it(shares, to, quest) => {
            writing_stays(shares, (to, quest), gift);
        }
        // The seat's mark is written over the attachments', a seat
        // being sent what a plain reader is.
        Gift::Seat if shares.given_attachments(to, quest) => tell!(
            "mycelium: {quest}'s attachments are given to {to} whole no longer, as it is \
             given a seat: those over 256 KiB stay on this machine from now"
        ),
        _ => {}
    }
    // Its attachments are given by the one mark: the quest is shared,
    // then given so by the one function, which leaves a mark that
    // stands as it is, rather than given to read first and then again.
    if matches!(gift, Gift::Attached) {
        let stood = shares.given_attachments(to, quest);
        shares.offer(quest, scratch)?;
        if writes_it(shares, to, quest) {
            // Given to write while the offer waited for the quest's
            // ledger, as a carry of it gives it: that mark is left,
            // as a plain --read leaves it, and the answer says so.
            // It is the person's from this word, as from a plain
            // --read, so a carry that made it takes it back no more.
            return shares.gift_by_hand(to, quest).map_err(|error| {
                let why = format!(
                    "{quest} is shared with this machine's links, and {to} is left \
                     writing it, but what a carry noted of giving it so couldn't be \
                     ended, so that carry may yet take it back: {error}"
                );
                io::Error::new(error.kind(), why)
            });
        }
        shares.give_attachments(to, quest).map_err(|error| {
            let why = format!(
                "{quest} is shared with this machine's links, but its attachments \
                 couldn't be given to {to} whole: {error}"
            );
            io::Error::new(error.kind(), why)
        })?;
        if !stood {
            tell!(
                "mycelium: {to} is given {quest}'s attachments whole, as --attachments \
                 asked: a worker there is sent those over 256 KiB too, and still \
                 nothing of its scratch unasked"
            );
        }
        return Ok(());
    }
    shares.offer_to(to, quest, scratch)?;
    match gift {
        Gift::Write => shares.give_to_write(to, quest),
        Gift::Seat => shares.give_a_seat(to, quest),
        _ => Ok(()),
    }
}

/// Says on stderr, as a share that offered a quest still shared
/// answers, what of its scratch the machine it was given to is left
/// without: the
/// folders the answer lists as shared, where the machine only reads
/// the quest as the share answers (`writing` isn't `given`). A worker
/// given a quest so is sent nothing of its scratch unasked, and the
/// answer lists the folders all the same. Whether the machine is a
/// worker is this machine's node's to say, asked at `socket` once the
/// answer is printed, so the asking holds no answer up: of one it
/// reached as a worker it is said plainly; of one a link reaches that
/// is none, which is sent the scratch whatever its mark, nothing; and
/// where the node says neither, or doesn't answer, as what a worker
/// would be left without. With it goes what `--write` gives besides.
fn scratch_left(reached: &Reached, writing: Option<&str>, socket: &Path) {
    use reached::{Reason, Watching};
    // Refused, it may not be given; stopped or ended, none is sent it.
    let unsent = matches!(
        reached.reason,
        Some(Reason::Refused | Reason::Stopped | Reason::Ended)
    );
    if unsent || reached.scratch.is_empty() || writing == Some("given") {
        return;
    }
    let (to, quest) = (&reached.machine, &reached.quest);
    let seated = writing == Some("seat");
    let how = if seated {
        format!("a seat on {quest}")
    } else {
        format!("{quest} only to read")
    };
    let mut node = reached::Node::new(socket.to_owned());
    let linked = match reached.reason {
        Some(Reason::NoNode) => None,
        _ => node.linked(to),
    };
    let worker = linked.map(|linked| (node.worker(to), linked));
    let folders = reached
        .scratch
        .iter()
        .map(|folder| format!("{folder:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let writes = if seated {
        "--write sends a worker the scratch as well"
    } else {
        "--write sends a worker the scratch, and takes home what it writes of the \
         quest's record"
    };
    match worker {
        Some((true, _)) => tell!(
            "mycelium: {to}, a worker, is given {how}, so it is sent \
             nothing of its scratch unasked, and what the answer lists as shared stays \
             on this machine: {folders}. {writes}"
        ),
        Some((false, true)) => {}
        _ => tell!(
            "mycelium: {to} is given {how}, and whether it is a worker \
             isn't known here: a worker given a quest so is sent nothing of its scratch \
             unasked, so what the answer lists as shared would stay on this machine: \
             {folders}. {writes}"
        ),
    }
}

/// Offers `quest` and its `scratch` to the machine `to`, given as `gift`
/// says ([`given_as`]), and waits for it to hold them, all `within` its
/// bound, answering what [`reached::reach`] found, and what stands of the
/// machine's writing as it answers: `given` where its mark says then
/// that it writes the quest, whoever gave it; `taken-back` where this
/// share took it back and none gave it since; and nothing where it
/// only reads it, with what stderr is told of a `--read` that leaves
/// it writing ([`writing_left`]); and, last, when the quest was taken
/// back from the machine where this share's gift lifted that taking
/// back ([`kept_as_given`]), said of a share held up past it as of
/// one that went through. Each of
/// the offer and the wait waits for whoever on
/// this machine holds the quest's ledger, as the node's link does while
/// it reads a handover's bundles, so they run apart from the wait for
/// them, which ends [`SHARE_SAYS_PAST`] the bound saying which of them
/// it still waited on. The bound counts from before the offer, so the
/// wait is given what the offer left of it, its own clock and bounds
/// counting from where it began, and its usual bounds judged by what
/// was left; an offer that left none is given one look, which says
/// what stands then. The run left behind ends
/// with the process, as it would had its caller ended it, and what it
/// did of the sharing by then stands.
fn shared_within(
    shares: Places,
    (quest, scratch, gift): (String, Vec<String>, Gift),
    (machine, to): (String, String),
    within: std::time::Duration,
    socket: &Path,
) -> (
    io::Result<Reached>,
    Option<&'static str>,
    Option<jiff::Timestamp>,
) {
    use std::sync::mpsc::RecvTimeoutError;
    let began = std::time::Instant::now();
    // Whether the quest was offered and given, whether a writing
    // that --read found could be taken back, and the taking back
    // the gift lifted.
    let done = Arc::new((AtomicBool::new(false), OnceLock::new(), OnceLock::new()));
    let (tell, told) = std::sync::mpsc::channel();
    let run = (quest.clone(), to.clone(), Arc::clone(&done));
    let (marks, socket) = (shares.clone(), socket.to_owned());
    let read = matches!(gift, Gift::Read | Gift::Attached);
    std::thread::spawn(move || {
        let (quest, to, done) = run;
        // Read before the gift is made, so a taking back that comes
        // between the gift and what keeps it is the newer word.
        let before = shares.taken_back(&to, &quest);
        let given = given_as(&shares, (&to, &quest), &scratch, (gift, &done.1));
        done.0.store(given.is_ok(), Ordering::Relaxed);
        let given = given
            .and_then(|()| kept_as_given(&shares, (&to, &quest), before))
            .map(|lifted| {
                if let Some(at) = lifted {
                    // Set here alone, and once a share.
                    let _ = done.2.set(at);
                }
            });
        let left = within.saturating_sub(began.elapsed());
        let reached = given.and_then(|()| {
            let mut node = reached::Node::new(socket);
            reached::reach(&shares, &quest, (&machine, &to), left, &mut node)
        });
        // Nobody hears it once the wait for it ended.
        let _ = tell.send(reached);
    });
    let reached = told
        .recv_timeout(within.saturating_add(SHARE_SAYS_PAST))
        .unwrap_or_else(|ended| {
            let secs = within.as_secs();
            let why = if ended == RecvTimeoutError::Disconnected {
                format!("the sharing of {quest} with {to} ended without saying what it found")
            } else if done.0.load(Ordering::Relaxed) {
                format!(
                    "{quest} is shared with {to}, but the wait for {to} to hold it hadn't \
                 ended {} seconds past the {secs} it was given: it still waited on this \
                 machine's node to answer a look, or on the quest's ledger",
                    SHARE_SAYS_PAST.as_secs()
                )
            } else {
                format!(
                    "{quest} wasn't yet shared whole with {to} {} seconds past the {secs} \
                 it was given: it still waited on this machine, as it does while \
                 another here holds its ledger, which the node's link does while it \
                 reads the quest's files. What was done of it stands",
                    SHARE_SAYS_PAST.as_secs()
                )
            };
            Ok(Reached {
                waited: (began.elapsed().as_secs_f64() * 10.0).round() / 10.0,
                ..Reached::refused(&quest, &to, why)
            })
        });
    let took = done.1.get().copied();
    let writing = writing_left(&marks, (&to, &quest), (read, took));
    (reached, writing, done.2.get().copied())
}

/// Keeps that a person gave the machine `to` the quest `quest` by
/// hand, as a carry's gift of it is not, which lets a room's seats
/// arrive of themselves again where the quest was taken back from
/// that room here ([`Places::keep_given_by_hand`]), `before` being
/// when it was last taken back as this share read it before its gift.
/// Where this gift lifts a taking back, stderr says so with what
/// takes it back again, since a share that narrows a gift lifts it
/// as any does, and the time it was taken back is answered, for the
/// share's own answer to say. A time that can't be read lifts
/// nothing and fails no share, the gift standing as it was asked:
/// stderr says what writes the time anew.
///
/// # Errors
///
/// When that can't be kept for a reason saying it again may mend.
fn kept_as_given(
    shares: &Places,
    (to, quest): (&str, &str),
    before: io::Result<Option<jiff::Timestamp>>,
) -> io::Result<Option<jiff::Timestamp>> {
    let unread = |error: io::Error| io::Error::new(io::ErrorKind::InvalidData, error.to_string());
    let kept = before
        .map_err(unread)
        .and_then(|before| shares.keep_given_by_hand(to, quest, before));
    match kept {
        Ok(Some(at)) => {
            tell!(
                "mycelium: {quest} was taken back from {to} here at {at}; given by hand \
                 now, that taking back holds against {to}'s own seats no longer. \
                 `mycelium unshare {quest} --from {to}` takes it back again"
            );
            Ok(Some(at))
        }
        Ok(None) => Ok(None),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            tell!(
                "mycelium: {quest} is given to {to}, but when it was taken back from {to} \
                 here can't be read, so a seat arriving from {to} of itself still starts \
                 none of it: `mycelium unshare {quest} --from {to}` writes that time anew \
                 and takes this gift back, so share it again after ({error})"
            );
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// What stands of the machine `to`'s writing of `quest` as a share
/// answers, `read` saying whether that share asked `--read` and `took`
/// whether a writing it found could be taken back, nothing where it
/// found none: `given` where its mark says then that it writes the
/// quest, `taken-back` where the share took it back and none gave it
/// since, and nothing where it only reads it. A writing that stands as
/// a `--read` answers, given since that share took it back or found
/// none to take, as a carry waiting on the quest's ledger gives it, is
/// said on stderr with the command that takes it back, so what the
/// share was asked doesn't stand unmended and unsaid. Of one the share
/// found and couldn't take back nothing is said here: its refusal says
/// that it stands and why, no other gave it, and the command failed.
fn writing_left(
    marks: &Places,
    (to, quest): (&str, &str),
    (read, took): (bool, Option<bool>),
) -> Option<&'static str> {
    let taken = took == Some(true);
    if !writes_it(marks, to, quest) {
        return taken.then_some("taken-back");
    }
    if read && took != Some(false) {
        let though = if taken {
            "again, though this share took its writing back"
        } else {
            "as this share answers, though --read asked that it only read"
        };
        tell!(
            "mycelium: {quest} is given to {to} to write {though}: another gave it \
             since, as a carry of it does. `mycelium share {quest} --to {to} --wait \
             --read` takes it back"
        );
    }
    Some(if marks.given_a_seat(to, quest) {
        "seat"
    } else {
        "given"
    })
}

/// Stops sending a quest: to the one machine `--from` names, or to every
/// machine, printing a JSON line saying so.
fn unshare(unsharing: Unsharing, realm: String) -> io::Result<()> {
    let Unsharing { here, quest, from } = unsharing;
    let (_, _, shares) = open(here, realm)?;
    match from.as_deref() {
        Some(from) => shares.take_back(from, &quest)?,
        None => shares.ledgers().stop(&quest)?,
    }
    print_line(&serde_json::json!({"quest": quest, "stopped": true, "from": from}))
}

/// Where this machine's timings are kept: in the node's state, or the
/// one `here` names.
fn timings_kept(here: &Here) -> mycelium::timings::Log {
    mycelium::timings::Log::at(timings_folder(here))
}

/// The folder this machine's timings are kept in, as [`timings_kept`]
/// says.
fn timings_folder(here: &Here) -> PathBuf {
    here.state
        .clone()
        .unwrap_or_else(place::state)
        .join(mycelium::timings::FOLDER)
}

/// Carries `quest` to `here`, this machine, as the person asks where
/// they type it on the machine it goes to: asked of this machine's
/// node ([`mycelium::carry::through::asked_back`]), which has it
/// carried from the one machine its sessions run on. A JSON line on
/// standard output says so first, and that the carry is the node's,
/// which ending this command doesn't stop. The last is the node's
/// answer, where each session went, or a `find` line that failed with
/// why, as a carry's steps close the step they opened.
fn carry_home(socket: &Path, quest: &str, here: &str) -> io::Result<()> {
    print_line(&serde_json::json!({
        "step": "find",
        "state": "doing",
        "said": format!(
            "asking {here}'s node to have {quest} carried here from the machine its \
             sessions run on; the node carries it, so ending this command doesn't stop it"
        ),
    }))?;
    match carry::through::asked_back(socket, quest, here) {
        Ok(carried) => print_line(&carried),
        Err(why) => {
            print_line(&serde_json::json!({"step": "find", "state": "failed", "said": why}))?;
            Err(io::Error::other(why))
        }
    }
}

/// Whether the node at `socket` says every session of `quest` that
/// runs or is parked is on one machine, and that one isn't `here`. A
/// node that can't be asked, a quest nothing runs and one split
/// across machines are all no: the carry's own steps then say why.
fn runs_elsewhere(socket: &Path, quest: &str, here: &str) -> bool {
    let sessions = Client::connect(socket).and_then(|mut client| client.ask(&Request::Sessions));
    let Ok(Ok(Response::Sessions(sessions))) = sessions else {
        return false;
    };
    carry::runs_on(&sessions, quest).is_ok_and(|from| from != here)
}

/// Asks this machine's node at `socket` to have the one seat of
/// `quest` carried to the room `to` by the room it runs on, for the
/// reason `why` ([`mycelium::carry::through::asked_for_a_reason`]):
/// what a program on the machine that made both rooms types, and
/// from the person's own login the person's carry. A JSON line on
/// standard output says so first, and that the carry is a node's,
/// which ending this command doesn't stop. The last
/// is the node's answer, or a `find` line that failed with why.
fn carry_for_a_reason(socket: &Path, (quest, to): (&str, &str), why: &str) -> io::Result<()> {
    print_line(&serde_json::json!({
        "step": "find",
        "state": "doing",
        "said": format!(
            "asking this machine's node to have {quest} carried to {to} from the machine \
             its sessions run on; a node carries it, so ending this command doesn't stop it"
        ),
    }))?;
    match carry::through::asked_for_a_reason(socket, (quest, to), why) {
        Ok(carried) => print_line(&carried),
        Err(why) => {
            print_line(&serde_json::json!({"step": "find", "state": "failed", "said": why}))?;
            Err(io::Error::other(why))
        }
    }
}

/// Carries `quest` from `machine`, as its node names it, to the machine
/// `to`, as the person or, given `why`, as its orchestrator, a JSON line
/// on standard output for each step as it goes and the last saying where
/// each session went.
fn carry(
    socket: &Path,
    (shares, timings): (Places, &mycelium::timings::Log),
    (quest, machine, to): (&str, &str, &str),
    asked: carry::Asked,
) -> io::Result<()> {
    let mut hands = Through::new(socket.to_owned(), shares, quest, carry::through::PATIENCE);
    let mut failed = None;
    let mut heard = mycelium::timings::Heard::default();
    let began = std::time::Instant::now();
    let carried = carry::carry(&mut hands, quest, machine, to, asked, &mut |line| {
        heard.hear(line);
        if let Err(error) = print_line(line) {
            failed.get_or_insert(error);
        }
    });
    // A carry handed to the node, whole or in part, is timed by the node
    // as it finishes, from when it was told, so it is kept once. One whose
    // quest isn't a quest's id is kept by none, since the log names its
    // subject by id alone, never words of the asker's.
    let handed = matches!(&carried, Ok(one) if !one.handed.is_empty());
    if !handed && mycelium::share::ledger::is_quest(quest) {
        timings.keep_today(&heard.record(
            (mycelium::timings::Act::Carry, quest),
            (machine, Some(to)),
            (jiff::Timestamp::now(), began.elapsed()),
        ));
    }
    if let Some(error) = failed {
        return Err(error);
    }
    match carried {
        Ok(carried) => print_line(&carried),
        Err(failed) => Err(io::Error::other(format!(
            "{quest} wasn't carried to {to}: its {:?} failed, as it said",
            failed.step
        ))),
    }
}

/// Asks the node to start `command` where placement says `work` should
/// go, in `folder` as it stands under home there, or in home.
fn start(socket: &Path, asked: Starting) -> io::Result<()> {
    print_reply(socket, &Request::Start(start_asked(asked)?))
}

/// The start `asked` asks the node for, its folder said as it stands
/// under home.
fn start_asked(asked: Starting) -> io::Result<Start> {
    Ok(Start {
        work: asked.work.into(),
        folder: said_within_home(asked.folder)?,
        strict: false,
        command: asked.command,
        may_cost: asked.may_cost,
        carries: false,
        none_joined: false.into(),
        once: asked.once,
        title: asked.title,
        owner: asked.owner,
        zone: None,
        made_by: match asked.made_by {
            Some(cell) => Some(mycelium::wire::Maker::Cell(cell)),
            None => asked
                .made_by_person
                .then_some(mycelium::wire::Maker::Person),
        },
        asked: None,
        starter: None,
    })
}

/// Starts pi on `asked`'s work in its repository, told to make it a quest
/// of its own, in no window, saying where it runs and how to join it;
/// with `--join`, at a terminal, it becomes that session's window.
/// `by` is the realm it was asked in and the socket its words named,
/// if they named one, which its last line says the portal by.
fn sprout(
    socket: &Path,
    below: Option<&Path>,
    by: (&str, Option<&Path>),
    asked: Sprouting,
) -> io::Result<()> {
    use mycelium::sprout;
    use std::io::IsTerminal as _;
    // A quest named is held to a quest's id here, before either socket
    // is asked, in this option's own name.
    if let Some(refused) = no_quests_id(asked.quest.as_deref()) {
        return quest_refused(&asked.output, refused);
    }
    // A worker's session can't open the node's own socket, so it asks the
    // worker socket its node told it, `below`: where one is told, no
    // socket is named and the node's own isn't there
    // ([`worker_socket_for_reads`]). A socket named is the one asked.
    if let Some(worker) = below {
        return sprout_below(worker, asked);
    }
    if asked.once.is_some() {
        let why = "--once names a sprout a worker's session asks, which the node's own socket \
                   takes no name for";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    let cwd = std::env::current_dir()?;
    let folder = match asked
        .folder
        .map(|named| folder_named(tilde_as_home(named), &cwd))
        .transpose()?
    {
        Some(Err(twice)) => return refusing(&asked.output, twice),
        named => named.and_then(Result::ok),
    };
    let mut sprouting = Sprout {
        words: asked.words,
        folder,
        from: asked.from,
        on: asked.on,
        needs: asked.needs,
        cwd: Some(cwd.clone()),
        model: asked.model,
        typed: typed_as_fits(asked.typed.as_deref()),
        quest: asked.quest,
    };
    // Judged first here, where this process stands and sees the disk as
    // the node will judge it, so a sprout it would refuse is refused at
    // once, with no node needed; the node judges it again for itself.
    // With `-o json`, a refusal is printed as the node answers one.
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("no home folder"))?;
    // This machine's name is needed only where no machine is named; one
    // named that can't be told from this one is judged as elsewhere, by
    // its own node, so a node state that can't be read stops no sprout
    // `--on` another machine.
    let here = match sprouting.on {
        None => place::machine(None, &place::state())?,
        Some(_) => place::machine(None, &place::state()).unwrap_or_default(),
    };
    let judged = match sprout::starting(&sprouting, &cwd, &home, &here, &sprout::ThisDisk) {
        Ok(sprouted) => sprouted,
        Err(refused) => return refusing(&asked.output, refused),
    };
    taken_as(&mut sprouting, judged.took.as_deref());
    let unhoused = with_none(&mut sprouting, &judged, (&cwd, &home, &here));
    let (folders, zone) = judged_folders(&judged, &sprouting, &home, socket);
    if let Some(whole) = zones_own_folder(&judged, &sprouting, zone.as_ref(), (&home, &here)) {
        sprouting.folder = Some(whole);
    }
    let sprout::Sprouted {
        start, left_out, ..
    } = judged;
    // Said before it asks, since the node answers only once a session
    // of the start is present, or says why none is: minutes, where a
    // room cuts a tree first.
    tell!("mycelium sprout: asking the node, which answers once a session of it is present");
    let mut answer = sprout_asked(socket, sprouting)?;
    // A node from before a sprout named its quest refused the whole
    // ask, so nothing began, and it is asked nothing more: the same
    // ask without the quest would start a lane making a quest of its
    // own where one was named.
    if refused_before_quest(&answer) {
        return quest_refused(&asked.output, io::Error::other(BEFORE_QUEST));
    }
    // A node from before sprouts were its own to judge is asked for the
    // Start judged here, as it was then. It knows nothing of what the
    // seed left out, so that is said here, once the session started, as
    // a node of now would log it. It names this machine where the sprout
    // names none, as sprouts did then, since that node can't begin it
    // here where the machine it places it on hasn't its folder.
    let unknown = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
    if matches!(&answer, Answer::Err(why) if unknown(why)) {
        let mut then = start.clone();
        if then.work.needs.is_empty() {
            then.work.needs = vec![Need::Machine(here.clone())];
        }
        let reply = Client::connect(socket)?.ask(&Request::Start(then))?;
        for said in left_out.told(&reply) {
            tell!("mycelium sprout: {said}");
        }
        answer = reply.into();
    }
    if asked.output.json() {
        return print_line(&answer);
    }
    let started = match answer {
        Answer::Ok(Response::Started(started)) => started,
        Answer::Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Answer::Err(why) => return Err(io::Error::other(why)),
        Answer::Refused(refused) => {
            return Err(io::Error::other(refused_by(refused, unhoused.as_deref())));
        }
    };
    if let Some(elsewhere) = began_elsewhere(&folders, &started) {
        tell!("mycelium sprout: {elsewhere}");
    }
    if let Some(told) = sprout::begins_told(&started.folder, zone) {
        tell!("mycelium sprout: {told}");
    }
    tell!("mycelium sprout: {}", started_said(&started));
    // Last, and before a join takes the terminal: what the portal
    // opens it by.
    tell!(
        "mycelium sprout: {}",
        opened_by(started.address.as_deref(), by)
    );
    if asked.join && io::stdin().is_terminal() && io::stdout().is_terminal() {
        join_started(&started.attach)
            .map_err(|why| io::Error::other(format!("couldn't join it ({why}); it runs on")))
    } else {
        Ok(())
    }
}

/// What `mycelium sprout` says where `started` began in none of the
/// `folders` judged here, and nothing where it began in one. A sprout
/// asked for no repository names a folder by an id made here, and the
/// node that judged it by one of its own making
/// ([`mycelium::sprout::own_folder`]): begun in any such folder, it
/// began as asked. Begun elsewhere, it is on a machine that makes no
/// such folder, as a room, whose launcher begins each session with no
/// tree in its sessions' home and passes over the guard: said as that,
/// since the folder asked is none that machine lacked.
fn began_elsewhere(folders: &[PathBuf], started: &mycelium::wire::Started) -> Option<String> {
    use mycelium::sprout::{is_sprout_id, own_folder, own_id};
    let began = &started.folder;
    if folders.iter().any(|judged| began.ends_with(judged)) {
        return None;
    }
    if !folders.iter().any(|judged| own_id(judged).is_some()) {
        return Some(format!(
            "{} began it in {}, not the folder asked; if that is its home, its guard ends it",
            started.machine,
            began.display()
        ));
    }
    let id = began.file_name().and_then(|name| name.to_str());
    if id.is_some_and(|id| is_sprout_id(id) && began.ends_with(own_folder(id))) {
        return None;
    }
    Some(format!(
        "{} makes no folder for work with no repository, so it began in {}, as its sessions \
         with no tree do",
        started.machine,
        began.display()
    ))
}

/// The most characters `mycelium sprout` shows of an address that is
/// none as one is typed, twice the longest a cell's address is: a
/// presence may say megabytes, and the line is read by a person.
const SHOWN_MOST: usize = 2 * mycelium::forage::ADDRESS_MOST;

/// What `mycelium sprout` says of where `started` began, the line
/// before its last: the machine and the folder, and after them the
/// words that join the hold only where the last line has none that
/// open the session ([`opens`]), since it then sends the person to
/// them. On a room they are the room's program and its whole
/// command, hundreds of letters nobody types, and until 11 December
/// 2026 they stood above the one line the person acts on.
fn started_said(started: &mycelium::wire::Started) -> String {
    let began = format!(
        "started on {} in {}",
        started.machine,
        started.folder.display()
    );
    if opens(started.address.as_deref()) {
        began
    } else {
        format!("{began}; join it with: {}", started.attach.join(" "))
    }
}

/// Whether `mycelium sprout` says last, of a session present as
/// `address`, the words that open it ([`opened_by`]): where it is a
/// cell's address as one is typed. Where it does, the line before
/// says no words that join the hold; where it doesn't, the last line
/// sends the person to them.
fn opens(address: Option<&str>) -> bool {
    address.is_some_and(mycelium::forage::is_address)
}

/// What `mycelium sprout` says last of the session it started: the
/// `address` it is present as, which the node that answered proved
/// off its watch, and the words that open it in the portal, from a
/// terminal and from inside one. The person, 10 December 2026: "i
/// don't like how the mycelium sprout command does not give me any
/// output that helps me feed things into the portal". A node from
/// before a sprout's answer said an address says none, as does one
/// that lists more than one session in the start's hold, and the line
/// says so of both, since the answer tells them apart by nothing. An
/// address that isn't letters and digits alone, which a session's own
/// presence could say, is shown as it is and given no words to type:
/// a line that tells the person what to run never carries a command a
/// session wrote. It is shown no longer than [`SHOWN_MOST`].
///
/// The line is read in one terminal and typed in another, whose shell
/// may hold another realm, and the portal looks for an address on one
/// node alone. So the words name the node the sprout asked, by `by`:
/// the realm it was asked in, always, which is the command's own word
/// and held to a realm's letters, the first no dash, before anything
/// is asked ([`realm_named`]); and the socket its words named, unless that is
/// the realm's own, since a portal told a socket keeps nothing of the
/// realm's buffers. A socket no line types whole ([`typed`]) is named
/// by no command.
fn opened_by(address: Option<&str>, (realm, named): (&str, Option<&Path>)) -> String {
    let own =
        |named: &&Path| std::path::absolute(named).is_ok_and(|named| named == place::reach(realm));
    match address {
        Some(address) if opens(Some(address)) => {
            match named.filter(|named| !own(named)).map(typed) {
                None => format!(
                    "it is present as {address}; open it with: portal --realm {realm} \
                     {address} (inside a portal of that realm: :e {address})"
                ),
                Some(Some(socket)) => format!(
                    "it is present as {address}; open it with: portal --realm {realm} \
                     --socket {socket} {address} (inside a portal on that socket: :e \
                     {address})"
                ),
                Some(None) => format!(
                    "it is present as {address}; open it with portal, given --realm \
                     {realm}, the --socket this was asked of and {address} (inside a portal \
                     on that socket: :e {address})"
                ),
            }
        }
        Some(address) => {
            let shown: String = address.chars().take(SHOWN_MOST).collect();
            let more = match address.len() - shown.len() {
                0 => String::new(),
                more => format!(" and {more} more bytes"),
            };
            format!(
                "it is present as {shown:?}{more}, which is no cell's address as one is \
                 typed, so no words here open it; join it with the words above"
            )
        }
        None => "no address is said for it: the node that answered is from before a sprout's \
                 answer says one, or lists more than one session in its hold; join it with \
                 the words above"
            .to_owned(),
    }
}

/// `socket` as a line types it whole, from whatever folder it is read
/// in: its path from the root, where that is letters, digits, `/`,
/// `.`, `_` and `-` alone. Any other typed as it is would be other
/// words to a shell.
fn typed(socket: &Path) -> Option<String> {
    let whole = std::path::absolute(socket).ok()?;
    let whole = whole.to_str()?;
    whole
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"/._-".contains(&byte))
        .then(|| whole.to_owned())
}

/// Refuses a sprout judged on this machine's own disk, before its
/// node is asked: printed as the node answers a refusal with `-o
/// json`, the command's own error otherwise.
fn refusing(output: &Output, refused: mycelium::flow::Refusal) -> io::Result<()> {
    if output.json() {
        return print_line(&Answer::Refused(refused));
    }
    Err(io::Error::new(io::ErrorKind::InvalidInput, refused.why))
}

/// What `mycelium sprout --quest` says where the node it asked is from
/// before a sprout named the quest its session works, at either
/// socket: that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// quest starts a session that makes a quest of its own where one was
/// named. It ends on the call that node does take, and what that
/// starts.
const BEFORE_QUEST: &str = "the node here is older than --quest, so nothing was started: \
                            `mycelium sprout -- WORDS`, with no --quest, starts a lane that \
                            makes a quest of its own";

/// What refuses `quest`, the word `--quest` was given, where it is no
/// quest's id: said in the option's own name, as a call asked wrongly.
fn no_quests_id(quest: Option<&str>) -> Option<io::Error> {
    let why = mycelium::sprout::a_quests_id(quest?, "--quest", None).err()?;
    Some(asked_wrongly_by(why))
}

/// Whether `answer` is how a node from before a sprout named its
/// quest refuses, at its own socket, the sprout that names one: as a
/// request it can't read, naming that key.
fn refused_before_quest(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `quest`";
    matches!(answer, Answer::Err(why) if why.starts_with(unread))
}

/// Refuses a sprout naming a quest, for what `refused` says, before
/// its node is asked or once a node from before the option has
/// refused it: with `-o json` printed as either socket answers a
/// failure, the command's own error otherwise.
fn quest_refused(output: &Output, refused: io::Error) -> io::Result<()> {
    if output.json() {
        return print_line(&Answer::Err(refused.to_string()));
    }
    Err(refused)
}

/// Says that the zone's path `asked` names, which names no place, was
/// taken for the one place that ends as it does (`took`,
/// [`mycelium::sprout::Sprouted::took`]), and asks the node for that
/// place by its own name: the node judges the sprout again, and one
/// from before any was taken would refuse the path as it was said.
fn taken_as(asked: &mut Sprout, took: Option<&str>) {
    let Some(took) = took else {
        return;
    };
    if let Some(said) = asked.folder.replace(PathBuf::from(took)) {
        tell!(
            "mycelium sprout: no place is named {}, so it begins in {took}, the one place that \
             ends as it does",
            said.display()
        );
    }
}

/// Says that the sprout `asked`, which names no place, begins with no
/// repository (`judged` so, in a folder of its own,
/// [`mycelium::sprout::own_id`]), and asks the node for it by the word
/// for none ([`mycelium::sprout::NONE`]): the node judges the sprout
/// again, and one from before such a sprout began with none would
/// refuse it for want of a folder. The word is said only where, judged
/// here from `cwd`, it means none too: beside a folder or a place of
/// that name it names that one, so there the ask goes with no place
/// named, as it was said. Where its link leads to what no checkout
/// here is of ([`mycelium::sprout::unhoused`]), it says that in place
/// of having named no place, so its asker reads why the link gave it
/// none; its session is told what to clone by the node that judges it.
///
/// One that names a repository as a tree spells it, which no checkout
/// here fetches from ([`mycelium::sprout::spelled_unhoused`]), begins
/// with none too, and goes to the node as it was said: only that it
/// is asked so is said here, and the repository is answered, as a
/// place says what its checkout fetches from, for what is said where
/// the node refuses it ([`refused_by`]). Any other sprout answers
/// none.
fn with_none(
    asked: &mut Sprout,
    judged: &mycelium::sprout::Sprouted,
    (cwd, home, here): (&Path, &Path, &str),
) -> Option<String> {
    use mycelium::sprout;
    let own = |sprouted: &sprout::Sprouted| {
        let folder = sprouted.start.folder.as_deref();
        folder.and_then(sprout::own_id).is_some()
    };
    if !own(judged) {
        return None;
    }
    if let Some(named) = asked.folder.as_deref() {
        let said = sprout::spelled_unhoused(named, cwd, home, &sprout::ThisDisk)?;
        tell!(
            "mycelium sprout: no checkout here fetches from {said}, so it is asked to begin \
             with none, in a folder of its own, its session told to clone it"
        );
        return Some(said);
    }
    match sprout::unhoused(&sprout::Seed::of(&asked.words), home, &sprout::ThisDisk) {
        Some(led_to) => tell!(
            "mycelium sprout: no checkout here is of {led_to}, where its link leads, so it \
             begins with none, in a folder of its own"
        ),
        None => tell!(
            "mycelium sprout: it names no place and was asked from no repository, so it \
             begins with none, in a folder of its own"
        ),
    }
    let said = Sprout {
        folder: Some(PathBuf::from(sprout::NONE)),
        ..asked.clone()
    };
    if sprout::starting(&said, cwd, home, here, &sprout::ThisDisk).is_ok_and(|said| own(&said)) {
        *asked = said;
    }
    None
}

/// Why the node refused a sprout, as `mycelium sprout` says it:
/// `refused`'s own words, and after them, where it was asked to begin
/// with none for `unhoused`, a repository named as a tree spells it
/// that no checkout here fetches from ([`with_none`]), and was refused
/// as no place, what to ask in its stead. Only a node from before
/// such a sprout began with none refuses it so, and its words say
/// only that no checkout here fetches from it.
fn refused_by(refused: mycelium::flow::Refusal, unhoused: Option<&str>) -> String {
    match unhoused {
        Some(said) if refused.code == mycelium::flow::Code::NoSuchPlace => format!(
            "{}; this machine's node is from before a repository with no checkout here \
             began with none: ask it `--in none`, and name {said} in the words",
            refused.why
        ),
        _ => refused.why,
    }
}

/// `named`, a folder a sprout's `--in` says from `~`, as the folder
/// within this account's home, as the node reads a place a launcher
/// says so. A line that passed through no shell brings its `~` as it
/// was typed, and made whole from where the command stands it would
/// name a folder called `~` there, which no machine has and no
/// declared rule names. One naming another account's home, or said
/// where this one's can't be told, is left as it is.
fn tilde_as_home(named: PathBuf) -> PathBuf {
    match (named.strip_prefix("~"), std::env::home_dir()) {
        (Ok(within), Some(home)) => home.join(within),
        _ => named,
    }
}

/// The folder or place a sprout's `--in` names as `named`, said from
/// `cwd`, or why it names neither. A place's name goes to the node as
/// said, since made whole it would name a folder here rather than the
/// place, and so does a repository named as a tree spells it
/// ([`mycelium::sprout::spells_repository`]): until 11 December 2026
/// that one was made whole, and refused as no folder here whether a
/// checkout here was its or none was. A folder is made whole from
/// `cwd`. One said from where the
/// command stands that `cwd` ends in already, and that isn't on this
/// machine so made, is refused before anything is asked: said from
/// within a zone of a tree, a zone's path names that path again below
/// it, and a room told to cut a tree with such a zone cuts none.
/// Any other that isn't here is left to the node,
/// which may know it on the machine the sprout goes to, and refuses
/// it for a sprout judged here.
fn folder_named(
    named: PathBuf,
    cwd: &Path,
) -> io::Result<Result<PathBuf, mycelium::flow::Refusal>> {
    let disk = &mycelium::sprout::ThisDisk;
    if mycelium::sprout::place_named(&named, cwd, disk).is_some()
        || mycelium::sprout::spells_repository(&named, cwd, disk)
    {
        return Ok(Ok(named));
    }
    let whole = std::path::absolute(&named)?;
    let said = named.strip_prefix(".").unwrap_or(&named);
    if named.is_relative() && cwd.ends_with(said) && !whole.is_dir() {
        let why = format!(
            "{} isn't a folder here: --in {} was said from {}, which ends in it already, \
             so it names it again below; a zone of the tree the command stands in is \
             named from that tree's top, or by standing in it with no --in",
            whole.display(),
            named.display(),
            cwd.display()
        );
        let twice = mycelium::flow::Refusal::new(mycelium::flow::Code::NotHere, why);
        return Ok(Err(twice));
    }
    Ok(Ok(whole))
}

/// The folder to ask the node for in place of the zone `asked` names,
/// where that zone isn't checked out here, the sprout is another
/// machine's to judge, naming one or a need, and a rule this machine
/// declares moved it with that zone (`moved`, as [`judged_folders`]
/// says it): the zone's own folder in its checkout, as `places` lists
/// it. A node from before a zone not checked out rode its start hears
/// a place's name, begins it at the checkout's top and moves it with no
/// zone, so no tree is cut for it; a folder below a checkout it moves
/// with its zone, on disk or not, since it judges such a sprout as
/// elsewhere. None where no rule here moved it, so it is asked by its
/// name and begins at its checkout's top as before; and none for one
/// judged here, whose folder its node asks to be on this disk.
fn zones_own_folder(
    judged: &mycelium::sprout::Sprouted,
    asked: &Sprout,
    moved: Option<&(PathBuf, PathBuf)>,
    (home, here): (&Path, &str),
) -> Option<PathBuf> {
    let out = judged.out.as_ref()?;
    let elsewhere = asked.on.as_deref().is_some_and(|on| on != here) || !asked.needs.is_empty();
    let (_, zone) = moved.filter(|(_, zone)| elsewhere && zone == out.zone())?;
    Some(home.join(judged.start.folder.as_ref()?).join(zone))
}

/// The folders the sprout `judged` here, as `asked` from `home`, may begin
/// in: where it was judged to, and where a rule this machine declares
/// moves it, as the node judges it, so a move the node makes isn't told
/// as a folder the machine lacked; and where within the tree it works in
/// that move tells its session to work
/// ([`mycelium::sprout::Sprouted::cut`]), beside the folder it moves it
/// to. Only a machine that declares something has such a rule, so only
/// there is the node at `socket` asked which networks it guards
/// ([`guarded_by`]).
fn judged_folders(
    judged: &mycelium::sprout::Sprouted,
    asked: &Sprout,
    home: &Path,
    socket: &Path,
) -> (Vec<PathBuf>, Option<(PathBuf, PathBuf)>) {
    let mut ruled = judged.clone();
    if let Some(declared) = mycelium::declared::read(&place::declared()) {
        let _ = mycelium::sprout::as_declared(
            &mut ruled,
            asked,
            home,
            declared.sprouts_ruled_by(&guarded_by(socket)),
            &mycelium::sprout::ThisDisk,
        );
    }
    let zone = ruled.start.folder.clone().zip(ruled.cut);
    let folders = [judged.start.folder.clone(), ruled.start.folder]
        .into_iter()
        .flatten()
        .collect();
    (folders, zone)
}

/// Prints the places work can begin in, as the node lists them for this
/// process: as its reply with `-o json`, else a line each, its name and
/// folder, and for a zone not checked out the command that checks it
/// out.
fn places(socket: &Path, output: &Output) -> io::Result<()> {
    let reply = Client::connect(socket)?.ask(&Request::Places {})?;
    if output.json() {
        return print_line(&reply);
    }
    let places = match reply {
        Ok(Response::Places(places)) => places,
        Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) => return Err(io::Error::other(why)),
    };
    let mut out = io::stdout().lock();
    for place in places {
        match &place.check_out {
            Some(check_out) => writeln!(out, "{}  not checked out: {check_out}", place.name)?,
            None => writeln!(out, "{}  {}", place.name, place.folder.display())?,
        }
    }
    Ok(())
}

/// Asks the node to fork the session `asked` names, and says the new
/// session and how to join it.
fn fork(socket: &Path, asked: Forking) -> io::Result<()> {
    use std::io::IsTerminal as _;
    let words = (!asked.words.is_empty()).then(|| asked.words.join(" "));
    let forking = Request::Fork(mycelium::wire::Fork {
        session: asked.session,
        words,
    });
    let answer = Client::connect(socket)?.answer(&forking)?;
    if asked.output.json() {
        return print_line(&answer);
    }
    let forked = match answer {
        Answer::Ok(Response::Forked(forked)) => forked,
        Answer::Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Answer::Err(why) | Answer::Refused(mycelium::flow::Refusal { why, .. }) => {
            return Err(io::Error::other(why));
        }
    };
    tell!(
        "mycelium fork: {} forked {} as {} in {}; join it with: {}",
        forked.started.machine,
        forked.from,
        forked.address,
        forked.started.folder.display(),
        forked.started.attach.join(" ")
    );
    if asked.join && io::stdin().is_terminal() && io::stdout().is_terminal() {
        join_started(&forked.started.attach)
            .map_err(|why| io::Error::other(format!("couldn't join it ({why}); it runs on")))
    } else {
        Ok(())
    }
}

/// Becomes the words that join a session just started, so this terminal
/// is that session's from here on; it returns only when it can't.
fn join_started(words: &[String]) -> io::Result<()> {
    use std::os::unix::process::CommandExt as _;
    let [program, arguments @ ..] = words else {
        return Err(io::Error::other("the node gave no words to join it by"));
    };
    Err(std::process::Command::new(program).args(arguments).exec())
}

/// `folder` as another machine can find it: within home when it is under
/// this one's, since another machine's home is elsewhere: /home/joel here
/// is /Users/joel on a Mac.
fn said_within_home(folder: Option<PathBuf>) -> io::Result<Option<PathBuf>> {
    let folder = folder.map(std::path::absolute).transpose()?;
    Ok(match (folder, std::env::home_dir()) {
        (Some(folder), Some(home)) => match folder.strip_prefix(&home) {
            Ok(within) => Some(within.to_owned()),
            Err(_) => Some(folder),
        },
        (folder, _) => folder,
    })
}

/// Changes this machine's lend cuts by `changing` them for `cut`, saying
/// where it wrote them and what they hold now, so a cut written where
/// the node doesn't read it shows.
fn lend_cuts(
    changing: fn(&Path, &mycelium::lend::lender::Cut) -> io::Result<Vec<String>>,
    cut: &mycelium::lend::lender::Cut,
) -> io::Result<()> {
    let folder = mycelium::lend::lender::folder();
    let cuts = changing(&folder, cut)?;
    writeln!(
        io::stdout().lock(),
        "{}",
        serde_json::json!({"cuts": folder.join("cuts.json"), "cut": cuts})
    )
}

/// Does what `act` asks of the forge, through the node at `node` where it
/// borrows.
fn forge(act: ForgeAct, node: &Path) -> io::Result<ExitCode> {
    use mycelium::lend::forge::{self, Pushed, borrow};
    match act {
        ForgeAct::Serve {
            listen,
            key,
            agent,
            repos,
            branches,
            folder,
        } => {
            let mut named = BTreeMap::new();
            for repo in repos {
                let Some((name, path)) = repo.split_once('=') else {
                    return Err(io::Error::other(format!("{repo} isn't NAME=PATH")));
                };
                named.insert(name.to_owned(), PathBuf::from(path));
            }
            let served = forge::Forge {
                key,
                agent,
                repos: named,
                branches,
                ssh_keygen: on_path("ssh-keygen")?,
                git: on_path("git")?,
                folder,
            };
            if let Some(why) = served.unstartable() {
                return Err(io::Error::other(why));
            }
            runtime()?.block_on(async {
                let bound = node::bind(&listen)?;
                tell!("mycelium: serving the forge at {}", listen.display());
                tokio::select! {
                    served = forge::serve(bound, served) => served,
                    () = mycelium::stop::stopped() => Ok(()),
                }
            })?;
            Ok(ExitCode::SUCCESS)
        }
        ForgeAct::Push {
            repo,
            branch,
            base,
            head,
            budget,
            cell,
        } => {
            let (git, here) = (Path::new("git"), Path::new("."));
            let was = borrow::resolved(git, here, &head)?;
            let bundle = borrow::bundle(git, here, &base, &was)?;
            let asking = borrow::Asking {
                node,
                budget: &budget,
                cell,
            };
            let pushed =
                runtime()?.block_on(borrow::push(&asking, &repo, &branch, &bundle, |line| {
                    let _ = writeln!(io::stdout().lock(), "{line}");
                }));
            match pushed {
                Ok(pushed @ Pushed::Pushed { .. }) => {
                    match borrow::arrive(git, here, &head, &was, &pushed) {
                        Ok(Some(moved)) => tell!("mycelium: {moved} is now the signed commits"),
                        Ok(None) => {}
                        Err(why) => tell!(
                            "mycelium: pushed, but the signed commits didn't come back here: \
                             {why}; fetch the branch to take them"
                        ),
                    }
                    Ok(ExitCode::SUCCESS)
                }
                Ok(_) => Ok(ExitCode::FAILURE),
                Err(why) => {
                    tell!("mycelium: the forge didn't push it: {why}");
                    Ok(ExitCode::FAILURE)
                }
            }
        }
    }
}

/// Where `program` is on this process's `PATH`, so the forge runs it
/// with its environment cleared.
fn on_path(program: &str) -> io::Result<PathBuf> {
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|folder| folder.join(program))
        .find(|path| path.is_file())
        .ok_or_else(|| io::Error::other(format!("{program} isn't on PATH")))
}

/// Serves pi's model requests on `listen`, each lent through the node at
/// `node` from the budget `budget` names, until asked to stop.
fn lend_serve(listen: &Path, node: PathBuf, budget: Option<String>) -> io::Result<()> {
    runtime()?.block_on(async {
        let bound = node::bind(listen)?;
        tell!("mycelium: lending pi's model calls at {}", listen.display());
        tokio::select! {
            served = mycelium::lend::serve::serve(bound, node, budget) => served,
            () = mycelium::stop::stopped() => Ok(()),
        }
    })
}

/// What `mycelium run` ends with when its command couldn't run, as SSH
/// does.
const DIDNT_RUN: u8 = 255;

/// What a run ends with when the machine it was sent to turned it away,
/// as a machine's queue does a run past its cores (sysexits'
/// `EX_TEMPFAIL`), and so what `mycelium run` ends with once every
/// machine that could take it has, or where the node sent it nowhere
/// only for cores taken now ([`node::CORES_TAKEN_NOW`]) or memory held
/// now ([`node::MEMORY_HELD_NOW`]).
const TURNED_AWAY: u8 = 75;

/// How one asking of a run went.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Went {
    /// It was sent to `machine`, and ended there with `code`.
    Ended { machine: String, code: u8 },
    /// The node sent it nowhere, saying why.
    Refused(String),
    /// No node could be asked, so no machine has it: the kind of fault
    /// and its words.
    Unanswered { kind: io::ErrorKind, why: String },
}

/// Asks for a run of `work` by `ask` until a machine takes it, and
/// answers what `mycelium run` ends with, telling `say` each machine
/// that turned it away. A run turned away ([`TURNED_AWAY`]) is asked
/// again, needing another machine than each that did, only where its
/// work needs cores or memory, since only such a run was sent where
/// they were free and goes on only to machines that say them free, and
/// needs no
/// machine by name, since one named has no second. It ends when a run
/// ends any other way, as the machine that ran it or couldn't ended
/// it; and turned away where the node, asked again, answers anything
/// but a machine that hasn't turned it away yet, in the node's words,
/// which may be of no machine at all, or can't be reached to be asked,
/// said with why. A run no machine turned away that the node sends
/// nowhere couldn't run, unless the node's words open by saying that
/// only the cores it needs are taken now ([`node::CORES_TAKEN_NOW`]) or
/// the memory it needs held now ([`node::MEMORY_HELD_NOW`]), which ends
/// it turned away too; and one whose first asking no node
/// could be reached for fails with that. An asking that fails once
/// the node was
/// asked fails with that whatever came before, since a machine may
/// have the run.
fn run_where_taken(
    mut work: Work,
    mut ask: impl FnMut(&Work) -> io::Result<Went>,
    mut say: impl FnMut(String),
) -> io::Result<u8> {
    let named = |one: &Need| matches!(one, Need::Machine(_));
    let counted = |one: &Need| matches!(one, Need::Cores(_) | Need::Memory(_));
    let again = work.needs.iter().any(counted) && !work.needs.iter().any(named);
    let mut turned: Vec<String> = Vec::new();
    loop {
        let went = ask(&work)?;
        match went {
            // A node that sends it back where it was turned away is not
            // asked a third time. None is known to: one too old to read
            // the need refuses the whole request, and ends it below.
            Went::Ended { machine, code }
                if again && code == TURNED_AWAY && turned.contains(&machine) =>
            {
                say(format!(
                    "turned away by {}, and the node sent it to {machine} again",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
            Went::Ended { machine, code } if again && code == TURNED_AWAY => {
                say(format!(
                    "{machine} turned the run away; asking for another machine"
                ));
                work.needs.push(Need::Other(machine.clone()));
                turned.push(machine);
            }
            Went::Ended { code, .. } => return Ok(code),
            // Sent nowhere only for cores taken now, or memory held
            // now, as the node's words open by saying, it may be asked
            // again later, as a run a machine's queue turned away may.
            Went::Refused(why) if turned.is_empty() => {
                let later = [node::CORES_TAKEN_NOW, node::MEMORY_HELD_NOW]
                    .iter()
                    .any(|words| why.starts_with(words));
                say(why);
                return Ok(if later { TURNED_AWAY } else { DIDNT_RUN });
            }
            Went::Refused(why) => {
                say(format!(
                    "turned away by {}; asked again, the node answered: {why}",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
            Went::Unanswered { kind, why } if turned.is_empty() => {
                return Err(io::Error::new(kind, why));
            }
            // A machine's queue gave it 75, and that is still how it
            // ended: its asker may ask again later, as before any asking
            // again there was. No node was asked, so no machine has it.
            Went::Unanswered { why, .. } => {
                say(format!(
                    "turned away by {}; asked again, the node didn't answer: {why}",
                    turned.join(", ")
                ));
                return Ok(TURNED_AWAY);
            }
        }
    }
}

/// Asks the node to run `command` where placement says `work` should go,
/// writing what it writes as it comes, and ends as it ended, or as
/// [`run_where_taken`] says where a machine turned it away. A room's
/// session can't open the node's own socket, so a run that is a
/// seat's ([`seats_room`]) asks the worker socket its node told it
/// for the realm it is held in, `below` ([`run_below`]); any other
/// asks the node's own as ever.
fn run_there(socket: &Path, below: Option<&Path>, asked: Running) -> io::Result<ExitCode> {
    if let Some(worker) = below
        && let Some(room) = seats_room(&asked)
    {
        return run_below(worker, &room, &asked.command);
    }
    let folder = said_within_home(asked.folder)?;
    let command = asked.command;
    let ask = |work: &Work| {
        let run = Run {
            work: work.clone(),
            folder: folder.clone(),
            command: command.clone(),
            // The node judges who asks, where from, and for which quest.
            by: None,
            from: None,
            asked_by: None,
            quest: None,
            proven: false,
            made: false,
            made_alike: false,
            act: None,
        };
        run_once(socket, &run)
    };
    let code = run_where_taken(asked.work.into(), ask, |said| tell!("mycelium: {said}"))?;
    Ok(ExitCode::from(code))
}

/// Asks the node at `socket` for `run` once, writing what it writes as
/// it comes, and answers how it went: unanswered where no node could
/// be reached there, and failing where anything fails after.
fn run_once(socket: &Path, run: &Run) -> io::Result<Went> {
    asked_once(socket, &Request::Run(run.clone()))
}

/// Asks the node at `socket` for `asked`, a run or an act, once, as
/// [`run_once`] says.
fn asked_once(socket: &Path, asked: &Request) -> io::Result<Went> {
    // Only a node that couldn't be reached is said unanswered: once it
    // was asked, a machine may have the run, whatever fails after.
    let mut client = match Client::connect(socket) {
        Ok(client) => client,
        Err(error) => {
            return Ok(Went::Unanswered {
                kind: error.kind(),
                why: error.to_string(),
            });
        }
    };
    let machine = match client.ask(asked)? {
        Ok(Response::Running { machine }) => machine,
        Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) => return Ok(Went::Refused(why)),
    };
    loop {
        if let Some(code) = run_said(client.next_ran()?)? {
            return Ok(Went::Ended { machine, code });
        }
    }
}

/// What this machine's node answers an ask for an act where it is
/// from before named acts, as `mycelium act` says it: the node read
/// no request in the line, so no machine was asked anything. No ask
/// mends that, so it ends as a refusal no asker can mend does
/// ([`mycelium::acts::TELLS`]).
const ACTS_UNKNOWN_HERE: &str = "this machine's node is from before named acts, so nothing \
                                 ran, and nothing asked from here runs one until it is \
                                 started on a build that has them: a session that meets \
                                 this tells its orchestrator, as a finding";

/// Why the node sent an act nowhere, as `mycelium act` says it:
/// `why`, its own words, but where they are a node's that reads no
/// such request ([`ACTS_UNKNOWN_HERE`]).
fn act_refused(why: &str) -> &str {
    if why.starts_with("not a request: unknown variant `Act`") {
        ACTS_UNKNOWN_HERE
    } else {
        why
    }
}

/// Asks the node to run the act `asked` names on the machine it
/// names, writing what it writes as it comes, and ends as it ended,
/// or as a run that couldn't run does ([`DIDNT_RUN`]), saying why. It
/// is asked once: an act refused, or one no node could be asked for,
/// is never asked again here.
fn act_there(socket: &Path, asked: Acted) -> ExitCode {
    let act = mycelium::wire::Act {
        name: asked.name,
        on: asked.on,
    };
    let code = match asked_once(socket, &Request::Act(act)) {
        Ok(Went::Ended { code, .. }) => code,
        Ok(Went::Refused(why)) => {
            tell!("mycelium act: {}", act_refused(&why));
            DIDNT_RUN
        }
        Ok(Went::Unanswered { why, .. }) => {
            tell!("mycelium act: no node was asked, so nothing ran: {why}");
            DIDNT_RUN
        }
        // Once the node was asked the act may run, whatever failed.
        Err(error) => {
            tell!(
                "mycelium act: the node was asked, and its answer was lost, so the act may \
                 have run: {error}"
            );
            DIDNT_RUN
        }
    };
    ExitCode::from(code)
}

/// How a node ended its answer to an ask for a session's entries,
/// where it ended it itself.
enum EntriesEnd {
    /// Its reader ended, having said all it had.
    Ended,
    /// The node ended it at a bound of its own.
    Cut {
        /// The entry to ask again after, where the node named one.
        after: Option<String>,
        /// Why, in the node's words.
        why: String,
        /// Whether asking the same again loses nothing and costs a
        /// node's whole wait: the node said the answer quiet, which
        /// it says only of a follow it sent nothing for a time
        /// ([`QUIET_EVERY`]), the answer ended no sooner than that
        /// time after its ask, and no line was cut short.
        quiet: bool,
        /// Whether a whole line of this answer was printed.
        read: bool,
    },
    /// What the command prints to had closed as the node said the
    /// answer quiet, so the command left it there.
    Left,
}

/// Asks the node at `socket` for the entries `asked`, and prints
/// what its reader said as it is, a whole line at a time: what came
/// after the last line break is no line until its own break comes,
/// and none at all where the answer ends short. It ends well where
/// the reader did; as not now ([`Exit::TryAgain`]) where the node
/// ended its answer at a bound of its own, saying the entry to ask
/// again after, where it names one; and fails, saying why, where
/// the node refused, the reader failed or the node hung up before
/// its answer ended.
///
/// An ask that follows is asked again here where the node cut its
/// answer, and nowhere else, each time by something the node said
/// and by no clock of this command's: after an entry the node named
/// that isn't the one asked, in an answer that held a whole line,
/// which a node names having sent it whole, so each ask again has
/// read something new; or the same again where the node said the
/// answer quiet and cut no line short, which costs the node's own
/// wait each time. An ask again counts no last entries
/// ([`Entries::last`]) once an entry was passed: the page was
/// said, and a count would leave out what was written past it
/// since. One that passed none is the ask as it was, its count
/// with it, whatever the answer held: a reader that had said
/// nothing yet is asked for the page again and never for the whole
/// log, and what such an ask leaves out is only what a log gained
/// past the count while no answer read it. That wait is held to
/// the one clock here: an
/// answer said quiet that ended sooner after its ask than a node
/// takes to say so ([`QUIET_EVERY`]) cost no such wait, and is not
/// asked again. A cut that is neither says nothing of what asking
/// again would read or cost, so it ends as not now: a node that
/// cuts at once, whatever it said, is not asked in a spin. Under
/// such an ask the reader's end says that nothing was followed,
/// which is said; and it ends well, saying nothing, where what it
/// prints to had closed as the node said an answer quiet, since a
/// session that writes nothing has it print nothing to learn that
/// by.
fn entries(socket: &Path, realm: &str, mut asked: Entries) -> io::Result<ExitCode> {
    // Held to the shape a node holds it to, in a node's own words,
    // before any is asked; the command each refusal ends with names
    // the realm this one was asked in.
    entries_bounds::unasked(&asked, realm).map_err(asked_wrongly_by)?;
    let mut out = io::stdout().lock();
    loop {
        let (after, why, quiet, read) = match entries_answered(socket, &asked, &mut out)? {
            EntriesEnd::Ended => {
                if asked.follow {
                    tell!(
                        "mycelium: the entries were not followed: the node or the reader that \
                         answered doesn't know the word; ask again after the last entry printed"
                    );
                }
                return Ok(ExitCode::SUCCESS);
            }
            EntriesEnd::Left => return Ok(ExitCode::SUCCESS),
            EntriesEnd::Cut {
                after,
                why,
                quiet,
                read,
            } => (after, why, quiet, read),
        };
        let past = read && after.is_some() && after != asked.after;
        if asked.follow && (past || quiet) {
            // What follows an entry passed is asked whole: the page
            // was said, and a count of the last would leave out
            // what was written since.
            if past {
                asked.after = after;
                asked.last = None;
            }
            continue;
        }
        match after {
            Some(after) => {
                tell!("mycelium: the node ended its answer after the entry {after}: {why}");
            }
            None => tell!("mycelium: the node ended its answer, naming no entry: {why}"),
        }
        return Ok(ExitCode::from(Exit::TryAgain.code()));
    }
}

/// Asks the node at `socket` once for the entries `asked` and
/// prints to `out` each whole line its reader said; how the node
/// ended its answer, or that `out`'s reader had gone as the node
/// said the answer quiet ([`left`]).
///
/// # Errors
///
/// When the node refused, its reader failed, the node hung up
/// before its answer ended, or `out` takes no more.
fn entries_answered(
    socket: &Path,
    asked: &Entries,
    out: &mut (impl Write + AsFd),
) -> io::Result<EntriesEnd> {
    let began = std::time::Instant::now();
    let mut client = Client::connect(socket)?;
    match client.ask(&Request::Entries(asked.clone()))? {
        Ok(Response::Entering { .. }) => {}
        Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) if why.starts_with("not a request: unknown variant") => {
            return Err(io::Error::other(format!(
                "the node here was started before it said a session's entries: \
                 restart it on this build ({why})"
            )));
        }
        Err(why) => return Err(io::Error::other(why)),
    }
    let mut held = Vec::new();
    let (mut quiet, mut read) = (false, false);
    loop {
        match client.next_entered()? {
            Some(Entered::Out(said)) => {
                let piece = mycelium::run::bytes(&said)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                // Only the piece is searched: a line may come over
                // as many pieces as hold it.
                let Some(broke) = piece.iter().rposition(|byte| *byte == b'\n') else {
                    held.extend(piece);
                    continue;
                };
                out.write_all(&held)?;
                out.write_all(&piece[..=broke])?;
                out.flush()?;
                read = true;
                held.clear();
                held.extend(&piece[broke + 1..]);
            }
            Some(Entered::Ended) => {
                out.write_all(&held)?;
                out.flush()?;
                return Ok(EntriesEnd::Ended);
            }
            // Said to an ask that follows alone.
            Some(Entered::Quiet) => {
                if left(&*out) {
                    return Ok(EntriesEnd::Left);
                }
                quiet = true;
            }
            Some(Entered::Cut { after, why }) => {
                let quiet = quiet && held.is_empty() && began.elapsed() >= QUIET_EVERY;
                return Ok(EntriesEnd::Cut {
                    after,
                    why,
                    quiet,
                    read,
                });
            }
            Some(Entered::Failed(why)) => return Err(io::Error::other(why)),
            None => {
                return Err(io::Error::other(
                    "the node hung up before its answer ended: ask again after the last \
                     entry printed",
                ));
            }
        }
    }
}

/// The room `asked` names where it is a run a room's seat asks of the
/// room beside its own: one that needs that machine and nothing else,
/// would rather and tolerates nothing, may not wait, says no time it
/// lasts and names no folder, which is all a node takes of a run on
/// its worker socket.
fn seats_room(asked: &Running) -> Option<String> {
    let work = &asked.work;
    let plain = work.prefers.is_empty()
        && work.tolerates.is_empty()
        && !work.may_wait
        && work.lasts.is_none()
        && asked.folder.is_none();
    match work.needs.as_slice() {
        [Need::Machine(room)] if plain => Some(room.clone()),
        _ => None,
    }
}

/// Asks the worker socket at `worker` to run `command` on `room`, as
/// a room's session does of the room beside its own: the node names
/// the quest itself, as it lists the session that asks. It writes
/// what the run writes as it comes and ends as it ended, or with
/// [`DIDNT_RUN`], saying why, where the node asked that room nothing,
/// the room ran nothing, or the node hung up before the run ended.
fn run_below(worker: &Path, room: &str, command: &[String]) -> io::Result<ExitCode> {
    use std::io::BufRead as _;
    let ask = serde_json::json!({"Run": {"on": room, "command": command}});
    let mut stream = std::os::unix::net::UnixStream::connect(worker).map_err(|error| {
        let why = format!("no node answers at {}: {error}", worker.display());
        io::Error::new(error.kind(), why)
    })?;
    let mut line = ask.to_string();
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut said = io::BufReader::new(&stream).lines();
    let unread = |error: serde_json::Error| io::Error::new(io::ErrorKind::InvalidData, error);
    let first = (said.next().transpose()?)
        .ok_or_else(|| io::Error::other("the node hung up with no answer"))?;
    match serde_json::from_str::<Reply>(&first).map_err(unread)? {
        Ok(Response::Running { .. }) => {}
        Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Err(why) if why.starts_with(NO_SUCH_ASK) => {
            tell!(
                "mycelium: the node here was started before it took a run through its \
                 worker socket: restart it on this build ({why})"
            );
            return Ok(ExitCode::from(DIDNT_RUN));
        }
        Err(why) => {
            tell!("mycelium: {why}");
            return Ok(ExitCode::from(DIDNT_RUN));
        }
    }
    loop {
        let ran = (said.next().transpose()?)
            .map(|line| serde_json::from_str::<Ran>(&line).map_err(unread))
            .transpose()?;
        if let Some(code) = run_said(ran)? {
            return Ok(ExitCode::from(code));
        }
    }
}

/// Writes what a run said next, `ran`, as this command's own, and
/// answers the code it ended with once it has: its own, or
/// [`DIDNT_RUN`] where it failed, said with why, or where the node
/// hung up before it ended, nothing being `ran`.
fn run_said(ran: Option<Ran>) -> io::Result<Option<u8>> {
    let piece = |said: &str| {
        mycelium::run::bytes(said)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    };
    match ran {
        Some(Ran::Out(said)) => {
            let mut out = io::stdout().lock();
            out.write_all(&piece(&said)?)?;
            out.flush()?;
        }
        // What the run says on its stderr nobody may read any more, as
        // a caller's `2>/dev/full` or a gone pipe leaves it; the run goes
        // on regardless, so its own exit code still reaches the caller.
        Some(Ran::Err(said)) => {
            let _ = io::stderr().lock().write_all(&piece(&said)?);
        }
        Some(Ran::Exited(code)) => return Ok(Some(u8::try_from(code).unwrap_or(DIDNT_RUN))),
        Some(Ran::Failed(why)) => {
            tell!("mycelium: {why}");
            return Ok(Some(DIDNT_RUN));
        }
        None => {
            tell!("mycelium: the node hung up before the run ended");
            return Ok(Some(DIDNT_RUN));
        }
    }
    Ok(None)
}

/// Holds `command`, started in `folder` or this one, and joins it from
/// this terminal unless `detached`, when it prints its id instead.
fn hold(
    realm: &str,
    folder: Option<PathBuf>,
    detached: bool,
    command: &[String],
) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => folder,
        None => std::env::current_dir()?,
    };
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let starter = Starter {
        program: std::env::current_exe()?,
        scope: Scope::of_a_terminal(runtime.as_deref()),
        // A terminal's hold has the person's own path already.
        kit: None,
        // A terminal's hold is the person's, who speaks through the node's
        // own socket.
        worker_socket: None,
    };
    let id = starter.start(realm, &folder, (&[], command), false, false)?;
    if detached {
        writeln!(io::stdout().lock(), "{id}")
    } else {
        attach(&place::held(realm), &id, Joining::Here)
    }
}

/// Stands this holder in `folder`, so its program begins in the folder
/// it enters now rather than finding it again by name, once the kernel
/// says it is the folder as named: a folder judged whole, with no link in
/// it, that a link took the place of since leads elsewhere, and is
/// refused.
fn enter_exactly(folder: &Path) -> io::Result<()> {
    std::env::set_current_dir(folder)?;
    let entered = std::env::current_dir()?;
    if entered != folder {
        return Err(io::Error::other(format!(
            "{} isn't where it was judged to be, as it leads to {} now, so nothing starts there",
            folder.display(),
            entered.display()
        )));
    }
    Ok(())
}

/// Holds `command` here as the session `id`, in `folder`, each start of
/// it inside the words `through` ([`held_through`]), until its scope's
/// stop tells it to end, asking the node at `node` for a turn
/// first when it resumes a session, and keeping how long each resume
/// took in the node's timings, where the machine's name reads. Where
/// `never_joined`, its record says no time a last terminal left;
/// where `no_echo`, its first start finds the echo off.
fn hold_here(
    realm: &str,
    id: &str,
    folder: &Path,
    through: &[String],
    command: &[String],
    (never_joined, no_echo): (bool, bool),
    node: &Path,
) -> io::Result<()> {
    let state = place::state();
    let first = if no_echo {
        hold::holder::Echo::Off
    } else {
        hold::holder::Echo::AsOpened
    };
    let timings = mycelium::timings::Log::at(state.join(mycelium::timings::FOLDER));
    // A timing lost costs a number, never the hold.
    let machine = place::machine(None, &state).ok();
    let holding = hold::holder::Holding {
        dir: &place::held(realm),
        realm,
        id,
        command,
        through,
        folder,
        environment: &ServiceManager,
        journal: &SystemJournal::here(),
        ending: hold::holder::Ending::Signalled,
        node: Some(node),
        never_joined,
        timed: machine.as_deref().map(|machine| hold::holder::Timed {
            log: &timings,
            machine,
        }),
    };
    be_holder(&holding, first)
}

/// The words a held program starts inside: a login shell, for a hold a
/// node starts, or none for a hold from a terminal, which has the
/// person's environment already. A node's names its realm's `kit`. Each
/// runs `within` its fence's launcher first, where it names one, so the
/// login shell's profile runs inside the fence too, as a run's does.
fn held_through(within: &[String], login: bool, realm: &str, kit: Option<&Path>) -> Vec<String> {
    let mut through = within.to_vec();
    if login {
        through.extend(login_shell(realm, kit));
    }
    through
}

/// A fence's launcher, as the words a held program starts within.
#[derive(Debug, Clone)]
struct Within(Vec<String>);

/// The launcher `said` names, a JSON list of its words, the first a
/// program.
fn within(said: &str) -> Result<Within, String> {
    let words: Vec<String> = serde_json::from_str(said)
        .map_err(|error| format!("{said:?} is no JSON list of words: {error}"))?;
    if words.first().is_none_or(String::is_empty) {
        return Err(format!("{said:?} names no launcher"));
    }
    Ok(Within(words))
}

/// Is the holder `hold` starts: in a session of its own, so the window it
/// was started from never hangs up on it, saying `held` once a terminal
/// can join, or why it can't. Its program's `first` start finds the
/// echo as it was told.
fn be_holder(holding: &hold::holder::Holding<'_>, first: hold::holder::Echo) -> io::Result<()> {
    rustix::process::setsid()?;
    let held = runtime()?.block_on(hold::holder::hold(holding, first, |_| {
        let mut out = io::stdout();
        writeln!(out, "held")?;
        out.flush()?;
        // Nobody reads it from here on, and writing to a pipe nobody
        // reads would end this process.
        let nowhere = std::fs::OpenOptions::new().write(true).open("/dev/null")?;
        rustix::stdio::dup2_stdout(&nowhere)?;
        Ok(())
    }));
    if let Err(error) = &held {
        // Said to whoever started it, if it hadn't said `held` yet.
        let _ = writeln!(io::stdout(), "{error}");
    }
    held.map(|_| ())
}

/// Who joins a hold, which decides what they are told once it has ended.
#[derive(Clone, Copy)]
enum Joining {
    /// This login, from a terminal here: told how it ended and its last
    /// words, which are its own.
    Here,
    /// A machine through its link key: told how and when it ended, but
    /// never what the program last showed, which is this login's.
    OverALink,
}

/// That nothing is held as `id` in `dir`, said as `joining` is told it.
fn ended_for(dir: &Path, id: &str, joining: Joining) -> io::Error {
    match joining {
        Joining::Here => not_held(dir, id),
        // How and when it ended are no words of the login's, so they are
        // told; what it showed stays here.
        Joining::OverALink => io::Error::new(
            io::ErrorKind::NotFound,
            match hold::outcome::read(dir, id) {
                Ok(Some(ended)) => format!(
                    "nothing is held as {id}: it {} at {}; what it showed stays with this \
                     machine's login",
                    ended.how(),
                    ended.at
                ),
                _ => format!("nothing is held as {id}; `mycelium holds` lists what is"),
            },
        ),
    }
}

/// Joins what `asked` names from this terminal, as `account`: the
/// session held in
/// `held` by that id, as ever, one that ended there saying how, and
/// then the hold this machine's node says its session stands in
/// since, or what it says of that session's return
/// ([`in_its_place`]); or,
/// where no hold there has or had that id, the one session `asked`
/// names as `cells` finds a cell ([`cell_found`]), on whichever
/// machine holds it, once it has said which session that is and what
/// of it is joined: a title is a peer's text, and what a name picked
/// is seen before the terminal is its. One on the node's own machine
/// is joined by this process, its hold or its pi host's conversation,
/// and only one on another machine by becoming the words its node says
/// join it, which the node builds.
///
/// A word shaped as a hold's id names a hold alone, as ever, and is
/// looked for in no cell's title: the words a node says join a hold
/// here are this command asked again with that id, which a window
/// keeps, so a session whose title held one would otherwise be joined
/// in a gone hold's place, or its own without end, and where nothing is
/// held as it, that no cell was looked for is said. Only one word that
/// is no path is looked for among the holds at all.
fn attach_named(
    socket: &Path,
    realm: &str,
    held: &Path,
    asked: &str,
    account: u32,
) -> io::Result<ExitCode> {
    if asked.trim().is_empty() {
        return Err(not_found(
            "attach takes a hold's id or a cell's name, and was given neither".to_owned(),
        ));
    }
    let a_word = !asked.contains(|letter: char| letter == '/' || letter.is_whitespace());
    let its_own = a_word
        && (hold::socket(held, asked).exists()
            || !matches!(hold::outcome::read(held, asked), Ok(None)));
    if its_own {
        return attach(held, asked, Joining::Here)
            .map(|()| ExitCode::SUCCESS)
            .or_else(|error| in_its_place(error, (socket, account), (realm, held), asked));
    }
    if shaped_as_a_holds_id(asked) {
        return attach(held, asked, Joining::Here)
            .map(|()| ExitCode::SUCCESS)
            .or_else(|error| {
                // Said after it as a failing of its own kind, which
                // [`in_its_place`] judges: made one that nothing is
                // held, as every failing here was, one of another
                // kind was led on from too (our council 000165, F19).
                let unheld = io::Error::new(
                    error.kind(),
                    format!(
                        "{error}; a word shaped as a hold's id names a hold alone, so no cell \
                         was looked for"
                    ),
                );
                in_its_place(unheld, (socket, account), (realm, held), asked)
            });
    }
    let unheld = format!("nothing is held as {asked}; `mycelium holds` lists what is");
    join(
        realm,
        held,
        cell_found(
            socket,
            realm,
            (asked, &unheld),
            account,
            |cell, id, stands| joined(realm, cell, id, stands),
        )?,
    )
}

/// What a join of `was` comes to once it failed as `unheld`, that
/// nothing is held as it, by what this machine's node says of the
/// session that stood in that hold. The node at `socket` is asked
/// its sessions once, whole within [`SWARM_WITHIN`], and only one
/// that runs as `account` ([`runs_as`]); nothing waits on anything
/// here. One that doesn't answer, answers something else or says
/// nothing of the hold leaves `unheld` as it was, as does any
/// failing that isn't that nothing is held.
///
/// A hold's id names a hold of this machine alone, so only the rows
/// of the node's own machine are read: where a row names the hold,
/// the node is asked which machine that is, as it was asked its
/// sessions, and a row of another is then as one not said, which
/// leads nowhere, is counted among no rows that name the hold and
/// says no return. A node that doesn't say leads nowhere, and the
/// rest is said by every row it said, as it can tell none apart.
///
/// Where one row alone names the hold and leads on from it
/// ([`stands_since`]), to the hold it says its session is held as
/// now or to the one it says resumes a session begun again, that
/// hold is joined in its place. The
/// hold is joined in `held` of `realm`, by [`join`]: said first,
/// and then by the one function every join of a hold here comes
/// to ([`attach`]),
/// so the old id opens no road past the judge a join by the new one
/// meets. That judge's refusal is said in its own words, and where
/// they are that nothing is held as the new hold either, what led
/// there is said after them. Where two rows or more name it none is
/// chosen, and that is said, each by its address and its hold
/// ([`rows_said`]). Where none does, what the node says of
/// bringing back the session a boot ended in that hold
/// ([`mycelium::record::Returning`]) is said after `unheld`: that
/// the session comes back, and the hold that joins it once one
/// resumes it.
///
/// Joel, 10 December 2026, of the windows his machine's restart had
/// ended: «i could not load the buffers with them at all, i got an
/// error». The error said how the hold ended and nothing of the
/// session the node was by then bringing back in another; and once
/// it was back, a window that kept the old hold's id was led
/// nowhere by it.
fn in_its_place(
    unheld: io::Error,
    (socket, account): (&Path, u32),
    (realm, held): (&str, &Path),
    was: &str,
) -> io::Result<ExitCode> {
    if unheld.kind() != io::ErrorKind::NotFound || !hold::is_an_id(was) {
        return Err(unheld);
    }
    let asks = |request: &Request| {
        let mut node = Client::connect_whole_within(socket, SWARM_WITHIN, SESSIONS_AT_MOST)?;
        runs_as(&node, account)?;
        node.ask(request)
    };
    let Ok(Ok(Response::Sessions(mut sessions))) = asks(&Request::Sessions) else {
        return Err(unheld);
    };
    // A hold's id names a hold of this machine alone, so a row of
    // another's is nothing to this join, whatever goes by the same
    // id (the lead's word, 11 December 2026): it is left out before
    // any row is counted, and the node asked its machine only
    // where a row names the hold.
    let named = sessions.iter().any(|session| names(session, was));
    let here = match named.then(|| asks(&Request::Machine)) {
        Some(Ok(Ok(Response::Machine(here)))) => Some(here.name),
        _ => None,
    };
    if let Some(here) = &here {
        sessions.retain(|session| session.machine == *here);
    }
    // What is said where no row leads on: `unheld`, and after it
    // what the node says of a return from the hold.
    let told = |unheld: io::Error| match returns_said(&sessions, was) {
        Some(returns) => not_found(format!("{unheld}; {returns}")),
        None => unheld,
    };
    match stands_since(&sessions, was) {
        // Only where the node said its machine, so the row is its own.
        Since::In(session, now, led) if here.is_some() => {
            let who = who_said(session);
            let led = match led {
                Led::Stood => format!(
                    "in place of {was}: {who} stood in {was} before and its node says it is \
                     held as {now} now"
                ),
                Led::Resumed => format!(
                    "in place of {was}: {who} was begun again after the boot that ended it in \
                     {was} and its node says {now} resumes it"
                ),
            };
            let joined = Joined {
                name: session.address.clone(),
                said: format!("{now} {led}"),
                by: By::Hold(now.to_owned()),
            };
            join(realm, held, joined).map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => not_found(format!("{error}; it was asked for {led}")),
                _ => error,
            })
        }
        Since::InSeveral(rows) => Err(not_found(format!(
            "{unheld}; {} sessions' rows here name it ({}), so none is joined in its place",
            rows.len(),
            rows_said(&rows)
        ))),
        Since::In(..) | Since::Nowhere => Err(told(unheld)),
    }
}

/// Whether `session`'s row names the hold `was`: among the holds its
/// session stood in before, or as the one it returns from.
fn names(session: &mycelium::record::Session, was: &str) -> bool {
    session.held_before.iter().any(|before| before == was)
        || (session.returning.as_deref()).is_some_and(|returning| returning.was == was)
}

/// What in a row leads a join on from a hold nothing is held as.
#[derive(Clone, Copy)]
enum Led {
    /// That its session stood in that hold before, and is held as
    /// another now.
    Stood,
    /// That its session returns from that hold, begun again, and
    /// another resumes it.
    Resumed,
}

/// Where a node's rows lead a join of a hold nothing is held as.
enum Since<'said> {
    /// To this hold, by the one row that names the old one, and what
    /// in that row leads there.
    In(&'said mycelium::record::Session, &'said str, Led),
    /// Nowhere, as these rows name it, two or more, and none is
    /// chosen.
    InSeveral(Vec<&'said mycelium::record::Session>),
    /// Nowhere, as no row leads on from it.
    Nowhere,
}

/// Where the node's `sessions`, the rows of its own machine where
/// it said which that is ([`in_its_place`]), lead a join of the hold
/// `was`, which nothing is held as. A row names `was` by saying it
/// among the
/// holds its session stood in before (`held_before`) or by
/// returning from it (`returning`), and only a row that alone names
/// it leads on: to the hold it says its session is held as now,
/// where it names `was` as stood in before; and otherwise to the
/// hold it says resumes its session ([`resumes`]), which its node
/// says from that hold's start until its own look keeps it as the
/// one held (our council 000165, and the lead's word of 11 December
/// 2026). Where two rows or more name `was`, and one of them by the
/// holds it stood in before, none is chosen; two that only return
/// from it lead nowhere. Only a word shaped as a hold's id is led
/// on, and only to a hold shaped as one: the row is its node's
/// word, and a hold's id names nothing outside the folder of this
/// login's holds.
fn stands_since<'said>(sessions: &'said [mycelium::record::Session], was: &str) -> Since<'said> {
    if !shaped_as_a_holds_id(was) {
        return Since::Nowhere;
    }
    let stood = |session: &&mycelium::record::Session| {
        session.held_before.iter().any(|before| before == was)
    };
    let rows: Vec<_> = (sessions.iter())
        .filter(|session| names(session, was))
        .collect();
    if let [session] = rows[..] {
        let stands = (session.held.as_deref())
            .filter(|_| stood(&session))
            .map(|now| (now, Led::Stood));
        return match stands.or_else(|| resumes(session, was)) {
            Some((now, led)) if shaped_as_a_holds_id(now) => Since::In(session, now, led),
            _ => Since::Nowhere,
        };
    }
    if rows.iter().any(stood) {
        Since::InSeveral(rows)
    } else {
        Since::Nowhere
    }
}

/// The hold `session`'s row says resumes it, where it says its
/// session returns from the hold `was`, begun again (`asked`): a
/// row that waits, failed or was let go names no hold a join is led
/// to, and one begun again that names none yet leads nowhere.
fn resumes<'said>(
    session: &'said mycelium::record::Session,
    was: &str,
) -> Option<(&'said str, Led)> {
    let returning = session.returning.as_deref()?;
    let begun = returning.was == was && returning.state == mycelium::record::Returns::Asked;
    let hold = returning.hold.as_deref().filter(|_| begun)?;
    Some((hold, Led::Resumed))
}

/// The most rows that are named where several name one hold
/// ([`rows_said`]).
const ROWS_SAID_AT_MOST: usize = 4;

/// `rows` as the line that chooses none of them names them: each by
/// its address and the hold it says its session is held as, `none`
/// where that is no hold's id, the first [`ROWS_SAID_AT_MOST`] of
/// them and then how many more. Said of all alike that they stood in
/// the hold, one that only returns from it was said to have, and
/// none was named to look at (our council 000165).
fn rows_said(rows: &[&mycelium::record::Session]) -> String {
    let named = rows.iter().take(ROWS_SAID_AT_MOST).map(|session| {
        let held = (session.held.as_deref())
            .filter(|held| shaped_as_a_holds_id(held))
            .unwrap_or("none");
        format!("{} held as {held}", session.address)
    });
    let more = rows.len().saturating_sub(ROWS_SAID_AT_MOST);
    let more = (more > 0).then(|| format!("and {more} more"));
    named.chain(more).collect::<Vec<_>>().join(", ")
}

/// The most letters of a session's title that are said of its
/// return ([`who_said`]).
const RETURNS_TITLE_AT_MOST: usize = 80;

/// `session` as a line names it: its address and, in a bracket, as
/// far as [`RETURNS_TITLE_AT_MOST`] letters of its title, or
/// `untitled`. A title is its session's own text, and the line it
/// is said in goes to a terminal and names a command in backticks:
/// so each run of its white space, a line's end and a tab among
/// them, is said as one space and none at either end, and its
/// other control characters and its backticks are left out, before
/// its letters are counted, and a space the count's cut falls on is
/// left out after. Left out whole, a line's end ran two of its
/// words together (our council 000164); cut and left, a space was
/// said at the title's end (000165).
fn who_said(session: &mycelium::record::Session) -> String {
    let said = |word: &str| -> String {
        let letters = word.chars();
        letters
            .filter(|letter| !letter.is_control() && *letter != '`')
            .collect()
    };
    let title = session.title.as_deref().unwrap_or("untitled");
    let words = title
        .split_whitespace()
        .map(said)
        .filter(|word| !word.is_empty());
    let title = words.collect::<Vec<_>>().join(" ");
    let title: String = title.chars().take(RETURNS_TITLE_AT_MOST).collect();
    let title = title.trim_end();
    format!("its session {} ({title})", session.address)
}

/// What the node's `sessions` say of the one a boot ended in the
/// hold `was`, as one clause that names the session and says how its
/// return stands, in the node's own words for why; or nothing, where
/// no session's row says it returns from that hold. The hold that
/// resumes it, or that runs one let go, is said as words that join
/// it only where it is shaped as a hold's id.
fn returns_said(sessions: &[mycelium::record::Session], was: &str) -> Option<String> {
    use mycelium::record::Returns;
    let (session, returning) = sessions.iter().find_map(|session| {
        let returning = session.returning.as_deref()?;
        (returning.was == was).then_some((session, returning))
    })?;
    let who = who_said(session);
    let why = (returning.why.as_deref()).map_or_else(String::new, |why| format!(": {why}"));
    Some(match (returning.state, returning.hold.as_deref()) {
        (Returns::Asked, Some(hold)) if shaped_as_a_holds_id(hold) => format!(
            "{who} was begun again after the boot that ended it and is held as {hold}, which \
             `mycelium attach {hold}` joins"
        ),
        (Returns::Asked, _) => format!(
            "{who} was begun again after the boot that ended it, and no hold here says yet \
             that it resumes it{why}"
        ),
        (Returns::Waits, _) => {
            format!("{who} is to be begun again after the boot that ended it and isn't yet{why}")
        }
        (Returns::Failed, _) => {
            format!("{who} isn't begun again after the boot that ended it{why}")
        }
        (Returns::LetGo, Some(hold)) if shaped_as_a_holds_id(hold) => format!(
            "{who} is begun again by nothing on this machine{why}; it is held as {hold}, which \
             `mycelium attach {hold}` joins"
        ),
        (Returns::LetGo, _) => format!("{who} is begun again by nothing on this machine{why}"),
    })
}

/// Joins the cell that has needed its person longest, from this
/// terminal: of the sessions the node at `socket` says wait on their
/// person, as `cells --standing needs-you` lists them, the one whose
/// want its node says began first, joined as [`attach_named`] joins a
/// cell by its name, of a node that runs as `account` alone
/// ([`answers_as`]). One that has waited longer and isn't joined from
/// here, as a session in a window of its own isn't, is said with why
/// and passed over for the next, so what is joined is always said
/// after what was not. One whose want says no time it began is taken
/// last, and of two that began together the one whose name sorts
/// first.
fn attach_next(socket: &Path, realm: &str, held: &Path, account: u32) -> io::Result<ExitCode> {
    use mycelium::networks;
    answers_as(socket, account)
        .map_err(|error| not_found(format!("no cell that needs you is read: {error}")))?;
    let mycelium = networks::read(socket, realm, SWARM_WITHIN)
        .map_err(|error| not_found(format!("no cell that needs you is read: {error}")))?;
    let needs = ["needs-you".to_owned()];
    let mut waiting: Vec<&networks::Cell> = mycelium
        .cells
        .iter()
        .filter(|cell| cell.stands_as(&needs))
        .collect();
    if waiting.is_empty() {
        return Err(not_found("nothing needs you".to_owned()));
    }
    let stands = stands_of(socket, account).map_err(|(what, why)| {
        not_found(format!(
            "{} of its cells need you, but the node didn't say {what} to join one by: {why}",
            waiting.len()
        ))
    })?;
    let since = |cell: &networks::Cell| {
        let session = stands
            .sessions
            .iter()
            .find(|each| Some(&each.id) == cell.id.as_ref());
        session
            .and_then(|session| session.wants.as_ref())
            .and_then(|wants| wants.since.parse::<jiff::Timestamp>().ok())
    };
    waiting.sort_by_cached_key(|cell| {
        let since = since(cell);
        (since.is_none(), since, cell.name.clone())
    });
    for cell in waiting {
        match session_of(cell).and_then(|id| joined(realm, cell, id, &stands)) {
            Ok(joined) => return join(realm, held, joined),
            Err(why) => tell!(
                "mycelium: {} needs you and isn't joined from here: {why}",
                cell.name
            ),
        }
    }
    Err(not_found(
        "no cell that needs you is joined from here".to_owned(),
    ))
}

/// Joins the session `joined` names from this terminal, once it has
/// said which session that is and what of it is joined.
fn join(realm: &str, held: &Path, joined: Joined) -> io::Result<ExitCode> {
    tell!("mycelium: joining {}", joined.said);
    let name = joined.name;
    match joined.by {
        By::Hold(id) => attach(held, &id, Joining::Here).map(|()| ExitCode::SUCCESS),
        By::Host { host, conversation } => {
            hosted_attach::host_of(realm, &host).map_err(|why| {
                not_found(format!("{name} says a pi host that isn't joined: {why}"))
            })?;
            attach_hosted(realm, &host, &conversation)
        }
        By::Words(words) => join_started(&words)
            .map(|()| ExitCode::SUCCESS)
            .map_err(|error| {
                not_found(format!(
                    "{name} is joined by `{}`, which didn't run: {error}",
                    words.join(" ")
                ))
            }),
    }
}

/// A session a name picked, and how it is joined.
struct Joined {
    /// Its cell's name.
    name: String,
    /// Its name, title and machine, and the hold or conversation joined,
    /// as said before it is joined.
    said: String,
    /// What joins it.
    by: By,
}

/// What joins a session from a terminal here.
enum By {
    /// The hold of that id, on this machine.
    Hold(String),
    /// A conversation of a pi host on this machine.
    Host {
        /// The host's key.
        host: String,
        /// The conversation within it.
        conversation: String,
    },
    /// The words its node built to join it on another machine.
    Words(Vec<String>),
}

/// The most bytes of a node's answer of its sessions that are read:
/// thousands of them, each with its presence whole.
const SESSIONS_AT_MOST: u64 = 64 << 20;

/// What a node says of its sessions and of itself, to join one by.
struct Stands {
    /// Its sessions, as `Sessions` answers them.
    sessions: Vec<mycelium::record::Session>,
    /// Its own machine, as `Machine` answers it.
    here: String,
}

/// The sessions of the node at `socket` and its own machine, each
/// answer whole within [`SWARM_WITHIN`]; or which of the two it didn't
/// say and why, a wait that ran out said as one rather than as the
/// system names it. Only what runs as `account` is asked: the far
/// end of each connection is judged by the account
/// the system says it runs as ([`Client::answered_by`]), before it is
/// asked anything, whoever asks; a key's ask was the last that read
/// them unjudged ([`through_here`]). A folder judged by its path says
/// nothing of what
/// is connected to after: one that wasn't there as it was looked at
/// may be another account's by then (round
/// council-20261207T064420250-000068, F2, F13, F17, F21). An end the
/// system says no account of is asked nothing either.
fn stands_of(socket: &Path, account: u32) -> Result<Stands, (&'static str, io::Error)> {
    let asks = |request: &Request| {
        let mut node = Client::connect_whole_within(socket, SWARM_WITHIN, SESSIONS_AT_MOST)?;
        runs_as(&node, account)?;
        node.ask(request)?.map_err(io::Error::other)
    };
    // Left an error, and not made words, so a refusal for the account
    // of what answered stays one its caller can tell ([`anothers`]).
    let why = |error: io::Error| {
        if timed_out(&error) {
            let waited = format!("it didn't answer within {SWARM_WITHIN:?}");
            io::Error::new(error.kind(), waited)
        } else {
            error
        }
    };
    let other = || io::Error::other("it answered something else");
    let sessions = match asks(&Request::Sessions) {
        Ok(Response::Sessions(sessions)) => sessions,
        Ok(_) => return Err(("its sessions", other())),
        Err(error) => return Err(("its sessions", why(error))),
    };
    let here = match asks(&Request::Machine) {
        Ok(Response::Machine(machine)) => machine.name,
        Ok(_) => return Err(("its machine", other())),
        Err(error) => return Err(("its machine", why(error))),
    };
    Ok(Stands { sessions, here })
}

/// The most bytes an answer naming the networks a node guards is read
/// to: names, a few to a node, so one longer is no such answer.
const GUARDED_AT_MOST: u64 = 64 << 10;

/// The networks the node at `socket` guards, by one ask of it as a
/// command that judges a machine does ([`Guarded::asked`]): that none
/// answered, where none serves there, and where what serves there
/// doesn't take the ask whole, or answer it whole in no more than
/// [`GUARDED_AT_MOST`] bytes, each within the time a look at its
/// health waits, however little at a time either moves.
fn guarded_by(socket: &Path) -> Guarded {
    Guarded::asked(|request| {
        let mut node = Client::connect_whole_within(socket, HEALTH_WITHIN, GUARDED_AT_MOST).ok()?;
        node.ask(request).ok()?.ok()
    })
}

/// As [`guarded_by`], for a link's dialled end as it starts: asked
/// only of what runs as `account`, which is judged on the connection
/// the ask is then put on; the socket's folder, looked at before the
/// link asked where its node keeps its folders ([`kept_by_node`]), is
/// not looked at again. What runs as another account is asked nothing
/// and read as none answered, and nothing is said of it. The ask is
/// waited on whole no longer than `each`, and its answer no longer
/// than that again, nor either than a look at its health is.
fn guarded_by_its_node(socket: &Path, account: u32, each: std::time::Duration) -> Guarded {
    Guarded::asked(|request| {
        let within = each.min(HEALTH_WITHIN);
        let mut node = Client::connect_whole_within(socket, within, GUARDED_AT_MOST).ok()?;
        runs_as(&node, account).ok()?;
        node.ask(request).ok()?.ok()
    })
}

/// Checks that what `node` reached runs as `account`, by the account
/// the system says the far end of that connection runs as
/// ([`Client::answered_by`]): the one judgement of whose words a join
/// runs, made of each connection before anything is asked on it. An
/// end the system says no account of is refused too.
fn runs_as(node: &Client, account: u32) -> io::Result<()> {
    judged(node.answered_by(), account)
}

/// Whether `by`, the account the system says the far end of a
/// connection runs as, or that it says none, is `account`
/// ([`runs_as`]). An end it says no account of is said as that,
/// with the system's own error inside: said bare, a key read it as
/// its node's (our council 000109, F15). Each refusal is one a
/// key's ask keeps ([`Anothers`]).
fn judged(by: io::Result<u32>, account: u32) -> io::Result<()> {
    let said = match by {
        Ok(by) if by == account => return Ok(()),
        Ok(by) => format!(
            "what answers there runs as account {by} and not this one's ({account}), so it \
             isn't asked"
        ),
        Err(error) => format!(
            "what answers there runs as no account the system says ({error}), so it isn't \
             asked"
        ),
    };
    let cause = said.clone();
    Err(io::Error::new(
        io::ErrorKind::PermissionDenied,
        Anothers { said, cause },
    ))
}

/// What a refusal says where it is for the account of what answered
/// at a node's socket ([`judged`]), in whatever words a caller says
/// it after ([`said_of`]): told apart from every other refusal, so
/// a key's ask can keep it on this machine ([`keep_anothers`]).
#[derive(Debug)]
struct Anothers {
    /// All the refusal says.
    said: String,
    /// What [`judged`] said, whatever a caller says around it: which
    /// account answered, or that the system says none, in words no
    /// key chooses.
    cause: String,
}

impl std::fmt::Display for Anothers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.said)
    }
}

impl std::error::Error for Anothers {}

/// Whether `error` refuses for the account of what answered at a
/// node's socket ([`Anothers`]).
fn anothers(error: &io::Error) -> bool {
    cause_of(error).is_some()
}

/// What was judged of what answered at a node's socket, as
/// [`judged`] said it, where `error` refuses for that ([`Anothers`]):
/// what a refusal kept on this machine is paced by
/// ([`told_lately`]).
fn cause_of(error: &io::Error) -> Option<&str> {
    let anothers = error.get_ref()?.downcast_ref::<Anothers>()?;
    Some(&anothers.cause)
}

/// `said` as an error of `kind`, still a refusal for the account of
/// what answered where `of`, which it says again, is one.
fn said_of(of: &io::Error, kind: io::ErrorKind, said: String) -> io::Error {
    match cause_of(of) {
        Some(cause) => {
            let cause = cause.to_owned();
            io::Error::new(kind, Anothers { said, cause })
        }
        None => io::Error::new(kind, said),
    }
}

/// Checks that what answers at `socket` runs as `account`
/// ([`runs_as`]), on a connection made for that and asked nothing:
/// what a join by a cell's name does before it reads the cells, so a
/// node of another account's is asked nothing at all. Where nothing
/// is connected to there is nothing to judge, and the read that
/// follows says so in its own words.
fn answers_as(socket: &Path, account: u32) -> io::Result<()> {
    match Client::connect_whole_within(socket, SWARM_WITHIN, SESSIONS_AT_MOST) {
        Ok(node) => runs_as(&node, account),
        Err(_) => Ok(()),
    }
}

/// The id of the session `cell` is, which its node's sessions are
/// found by; or that it is no session, or says none.
fn session_of(cell: &mycelium::networks::Cell) -> io::Result<&str> {
    use mycelium::networks::Is;
    let name = &cell.name;
    match (cell.is, &cell.id) {
        (Is::Session, Some(id)) => Ok(id),
        (Is::Session, None) => Err(not_found(format!(
            "{name}'s node says no id to find the words that join it by"
        ))),
        (is, _) => {
            let is = match is {
                Is::Machine => "a machine",
                Is::Receptor => "a receptor",
                Is::Builder | Is::Session => "a builder",
            };
            Err(not_found(format!(
                "{name} is {is}, and only a session is joined"
            )))
        }
    }
}

/// The one session `asked` names among the cells of the node at
/// `socket`, and what `found` makes of it and of what its node stands
/// as, as [`joined`] makes what joins it; or why nothing does, after
/// `unfound`, what its caller found of that name before it asked: no
/// cell or several go by it, it is no session, `found` says why, as
/// that it isn't held or no link reaches the machine that holds it,
/// or its node didn't say its sessions or its machine whole in time.
/// The node is asked nothing unless the system says it runs as
/// `account` ([`answers_as`]), and says what joins the session only
/// on connections so judged ([`stands_of`]): the words it says are
/// run here, as this account. The cells themselves are read on a
/// connection of their own, which picks the session and none of
/// those words.
/// An address that is another cell's but for its case names both,
/// whichever was typed: a session says its own address, and one saying
/// another's in lower case would else take the join from it.
fn cell_found<T>(
    socket: &Path,
    realm: &str,
    (asked, unheld): (&str, &str),
    account: u32,
    found: impl FnOnce(&mycelium::networks::Cell, &str, &Stands) -> io::Result<T>,
) -> io::Result<T> {
    use mycelium::networks;
    let unread = |error: io::Error| {
        not_found(format!(
            "{unheld}, and no cell is read by that name: {error}"
        ))
    };
    answers_as(socket, account).map_err(unread)?;
    let mycelium = networks::read(socket, realm, SWARM_WITHIN).map_err(unread)?;
    let cell = match mycelium.named_cell(asked) {
        Ok(cell) => cell,
        // By the whole of what none says, since what several say
        // begins with what was asked.
        Err(why) if why == format!("no cell is named {asked}") => {
            return Err(not_found(format!("{unheld}, and {why}")));
        }
        Err(several) => return Err(not_found(several)),
    };
    let name = &cell.name;
    let mut alike: Vec<String> = mycelium
        .cells
        .iter()
        .filter(|each| each.name.eq_ignore_ascii_case(name))
        .map(|each| each.name.escape_debug().to_string())
        .collect();
    alike.sort_unstable();
    if alike.len() > 1 {
        return Err(not_found(format!(
            "{asked} could be {}",
            alike.join(" or ")
        )));
    }
    let id = session_of(cell)?;
    let stands = stands_of(socket, account).map_err(|(what, why)| {
        not_found(format!(
            "{name} is a session, but its node didn't say {what} to join it by: {why}"
        ))
    })?;
    found(cell, id, &stands)
}

/// A session opened through a room beside the machine that holds it.
#[derive(Debug, PartialEq, Eq)]
struct Opened {
    /// Its name, title and machine, the hold joined and the room it is
    /// joined through, as said before it is joined.
    said: String,
    /// The machine that holds it.
    on: String,
    /// Its hold's id there.
    held: String,
    /// The words that join it from a terminal here.
    words: Vec<String>,
}

/// What joins the session `cell` is, by its `id`, through `room` from a
/// terminal on the machine whose node `stands` so: the way that node
/// says reaches `room` ([`way_to`]), asking `room` to join the hold on
/// its machine, `attach --on MACHINE ID`, which `room` serves by its
/// own node's words where this machine made it. The two words of that
/// ask that this node only read, the machine and the hold, are run by
/// `room`'s shell, so each is held to its shape first. Only a session
/// held on a third machine is opened so: one here or on `room` is
/// joined as ever, and one in a pi host by nothing yet.
fn joined_through(
    realm: &str,
    room: &str,
    cell: (&str, Option<&str>),
    id: &str,
    stands: &Stands,
) -> Result<Opened, String> {
    let (name, title) = cell;
    if room == stands.here {
        return Err(format!(
            "{room} is this machine, and a session is opened through another"
        ));
    }
    let Some(session) = stands.sessions.iter().find(|each| each.id == id) else {
        return Err(format!(
            "{name} went as it was read: `mycelium cells` lists what stands"
        ));
    };
    let machine = &session.machine;
    if *machine == stands.here || machine == room {
        return Err(format!(
            "{name} is on {machine}, which needs no room to open it through: `mycelium attach \
             {name}` joins it"
        ));
    }
    let Some(held) = &session.held else {
        return Err(format!(
            "{name} isn't held on {machine}, and only a held session is opened through a room"
        ));
    };
    if !mycelium::ssh::shaped_as_a_machine(machine) || !shaped_as_a_holds_id(held) {
        return Err(format!(
            "{name} says it is held as {held:?} on {machine:?}, which is no hold's id on a \
             machine's name"
        ));
    }
    let Some((way, asks)) = way_to(realm, room, &stands.sessions) else {
        // Round council-20261206T214342956-000066 (F37): which of the
        // two it is, since only one is a link that is down.
        let stands_there = stands.sessions.iter().any(|each| each.machine == room);
        return Err(if stands_there {
            format!(
                "this machine's node says no way to {room} now: it says one in the words that \
                 join a session held there, and says none, as while no link of its own \
                 reaches {room} or nothing there is held"
            )
        } else {
            format!(
                "this machine's node says no way to {room} now: it says one in the words that \
                 join a session held there, and reads no session on {room} at all"
            )
        });
    };
    // Round council-20261206T224446246-000069 (F16, F22): a room a
    // program reaches takes the ask as a plain command, under no
    // pinned key, where `attach --on` alone dials the machine by its
    // bare name with a wait of its own and none of what its node
    // says. So such a room is asked in a word of its own, which it
    // serves as it serves a pinned key's ask.
    //
    // Round council-20261207T055706156-000066 (F3, F8, F15): a way
    // that opens as this program's own is no provider's program but
    // a wrap round a join that this build didn't take off, as its
    // node's may be until it is started again. Run with the ask
    // after it, it would join another hold from here and ask the
    // room, under this machine's pinned key, a word no key may.
    let program = way.first().map(Path::new).and_then(Path::file_name);
    if program.is_some_and(|program| program == "mycelium") {
        return Err(format!(
            "`{}`, which this machine's node says reaches {room}, is no way to it as this \
             build reads one, so nothing is asked through it",
            way.join(" ")
        ));
    }
    let plainly = program.is_some_and(|program| program != "ssh");
    let on = ["--on", machine.as_str(), held.as_str()]
        .into_iter()
        .chain(plainly.then_some("--through-here"))
        .map(str::to_owned);
    let title = title.unwrap_or("untitled");
    Ok(Opened {
        said: format!("{name} ({title}) on {machine}, held as {held}, through {room}"),
        on: machine.clone(),
        held: held.clone(),
        words: way.into_iter().chain(asks).chain(on).collect(),
    })
}

/// The words that run a command on `room` from a terminal here, and
/// after them those that ask its `mycelium` to attach in `realm`, each
/// as this machine's node says them among `sessions`: in the words
/// that join a session held on `room`, which end in that join. None
/// where it says no such words, as while no link of its own reaches
/// `room` or nothing is held there.
fn way_to(
    realm: &str,
    room: &str,
    sessions: &[mycelium::record::Session],
) -> Option<(Vec<String>, Vec<String>)> {
    sessions
        .iter()
        .filter(|session| session.machine == room)
        .find_map(|session| {
            let joins = hold::start::attach_here(realm, session.held.as_deref()?);
            let words = session.attach.as_deref()?;
            // What a way that says it dropped is wrapped in, to join again.
            let wrap = rejoin::served(room, &joins, Vec::new());
            let there = words.strip_prefix(wrap.as_slice()).unwrap_or(words);
            let (way, join) = there.split_at_checked(there.len().checked_sub(joins.len())?)?;
            // All of the join but its last word, the hold's id; its
            // first is the name `mycelium` goes by there.
            let asks = join.get(..join.len().checked_sub(1)?)?;
            (!way.is_empty() && join.get(1..)? == joins.get(1..)?)
                .then(|| (way.to_vec(), asks.to_vec()))
        })
}

/// Joins the session the cell `asked` names through `room`, from this
/// terminal as `account`, again each time the way to `room` drops ([`attach_on`]),
/// once it has said which session that is; or says why it isn't. A
/// name of no letters is refused first, as `attach` refuses one: every
/// cell's title holds it.
fn attach_through(
    realm: &str,
    socket: &Path,
    room: &str,
    asked: &str,
    account: u32,
) -> io::Result<ExitCode> {
    if asked.trim().is_empty() {
        return Err(asked_wrongly_by("attach --through takes a cell's name"));
    }
    if room.trim().is_empty() {
        return Err(asked_wrongly_by("attach --through takes a room's name"));
    }
    // No hold here is looked for by that name: one here needs no room.
    let unfound = format!("nothing is opened through {room} as {asked}");
    let opened = cell_found(
        socket,
        realm,
        (asked, &unfound),
        account,
        |cell, id, stands| {
            joined_through(realm, room, (&cell.name, cell.title.as_deref()), id, stands)
                .map_err(not_found)
        },
    )?;
    tell!("mycelium: joining {}", opened.said);
    let waits = rejoin::Waits::default();
    let held = rejoin::Target::Held(opened.held);
    let plainly = opened
        .words
        .last()
        .is_some_and(|word| word == "--through-here");
    // A room that reads `--through-here` as asked wrongly ends the
    // same asked again, so its code closes the window, and what
    // [`ended_plainly`] says of it is said.
    let closes = if plainly {
        vec![i32::from(Exit::Usage.code())]
    } else {
        Vec::new()
    };
    let joined = Far {
        on: &opened.on,
        target: held,
        words: opened.words,
        closes,
        // The way through the room may stand where no link of the
        // node's own reaches the machine, so it is never swapped.
        takes: rejoin::Takes::WhereItMoved,
    };
    let ended = joined_on(realm, socket, joined, waits)?;
    if plainly {
        ended_plainly(room, ended);
    }
    Ok(ExitCode::from(ended))
}

/// What is said and put back once a join through `room`, reached by a
/// provider's program, ended with the code `ended`. Such a program
/// needn't end as SSH does when its way drops, so a join that ended
/// in anything but 0 may have been cut off with the session's modes
/// still set on this terminal, which are put back as after a drop.
/// And a room whose build is from before `--through-here` reads it as
/// a usage error, which would read here as this command's own (round
/// council-20261207T055706156-000066, F20, F21).
fn ended_plainly(room: &str, ended: u8) {
    if ended != 0 {
        mycelium::lines::to_terminal(rejoin::RESET);
    }
    if ended == Exit::Usage.code() {
        tell!(
            "mycelium: {room} ended as one asked wrongly: where it said above that it \
             doesn't know `--through-here`, its build is from before that word, and a \
             session is opened through it once it runs a newer one"
        );
    }
}

/// The session `cell` is, by its `id`, as its node of `realm`
/// `stands`, and what joins it ([`joined_by`]); or that it went as
/// it was read, or why nothing joins it.
fn joined(
    realm: &str,
    cell: &mycelium::networks::Cell,
    id: &str,
    stands: &Stands,
) -> io::Result<Joined> {
    let name = &cell.name;
    let Some(session) = stands.sessions.iter().find(|each| each.id == id).cloned() else {
        return Err(not_found(format!(
            "{name} went as it was read: `mycelium cells` lists what stands"
        )));
    };
    let title = cell.title.as_deref().unwrap_or("untitled");
    let on = format!("{name} ({title}) on {}", session.machine);
    // What of it is joined is its presence's word: said, so one that
    // names another's hold or conversation is seen to.
    let said = match (&session.held, &session.host, &session.conversation) {
        (Some(held), _, _) => format!("{on}, held as {held}"),
        (None, Some(host), Some(conversation)) => {
            format!("{on}, in its pi host {host} as {conversation}")
        }
        _ => on,
    };
    Ok(Joined {
        name: name.clone(),
        said,
        by: joined_by((realm, &stands.here), name, session)?,
    })
}

/// What joins `session`, the cell `name`, from a terminal on `here`,
/// its node's own machine, of `realm`; or why nothing does. The words its node
/// says in `attach` are read only for a session on another machine,
/// where the node builds every one of them. For one on `here` they are
/// never read, whatever they say: a session in a pi host there is given
/// the words its own presence says view it, which are that session's
/// text and may be any at all, so one held here is joined by its hold
/// and one in a pi host here by its host's conversation, by this
/// process. Where it runs, and the hold it is held as here, are what
/// its node read of it, which a file laid in the mesh's folder may
/// say: so a hold is joined only by an id shaped as a hold's, which
/// names nothing outside the folder of this login's holds.
///
/// A session on another machine held as what is no id a holder gives
/// ([`hold::is_an_id`]) is joined by nothing, whatever its node says
/// joins it: a node says no words for one, whatever link reaches
/// that machine, and one from before 8 December 2026 says words for
/// any hold, the hold one word of them. So it is said as what that
/// machine says, quoted, and no link is blamed for it, as one was
/// until 9 December 2026.
///
/// The same holds of one on another machine said to be in a pi host
/// that is none of `realm`'s ([`hosted_attach::host_of`]) or as a
/// conversation that is no plain word
/// ([`hosted_attach::shaped_as_a_conversation`]): both are words of
/// the command its node's words run here, a node says none for one
/// since 9 December 2026, and one from before says them for any. So
/// it is judged here ahead of those words and said as what that
/// machine says, quoted, where until then the words ran. What it
/// gives: a word another machine chose is never run here as an
/// option of `attach`, whichever build its node is.
fn joined_by(
    (realm, here): (&str, &str),
    name: &str,
    session: mycelium::record::Session,
) -> io::Result<By> {
    let machine = &session.machine;
    let local = machine == here;
    let why = match (
        session.held,
        session.host,
        session.conversation,
        session.attach,
    ) {
        (Some(held), _, _, _) if local && !shaped_as_a_holds_id(&held) => {
            format!("{name} says it is held as {held:?}, which is no hold's id")
        }
        (Some(held), _, _, _) if local => return Ok(By::Hold(held)),
        (None, Some(host), Some(conversation), _) if local => {
            return Ok(By::Host { host, conversation });
        }
        (Some(held), _, _, _) if !hold::is_an_id(&held) => {
            format!("{machine} says {name} is held as {held:?}, which is no hold's id")
        }
        (None, None, _, _) => {
            format!("{name} isn't held, so only its own window on {machine} joins it")
        }
        (None, Some(_), None, _) => {
            format!("{name} is in a pi host on {machine} that says no conversation to join it by")
        }
        (None, Some(host), Some(conversation), words) => {
            match (hosted_attach::host_of(realm, &host), words) {
                (Err(why), _) => {
                    format!("{machine} says {name} is in a pi host that isn't joined: {why}")
                }
                (Ok(()), _) if !hosted_attach::shaped_as_a_conversation(&conversation) => format!(
                    "{machine} says {name} is in its pi host {host} as {conversation:?}, which \
                     is no conversation's id"
                ),
                (Ok(()), Some(words)) => return Ok(By::Words(words)),
                (Ok(()), None) => format!(
                    "{name} is in a pi host on {machine}, which no link of this node's reaches \
                     now"
                ),
            }
        }
        (Some(_), _, _, Some(words)) => return Ok(By::Words(words)),
        (Some(_), _, _, None) => {
            format!("{name} is held on {machine}, which no link of this node's reaches now")
        }
    };
    Err(not_found(why))
}

/// Joins the session held as `id` from this terminal until it ends.
fn attach(dir: &Path, id: &str, joining: Joining) -> io::Result<()> {
    let socket = hold::socket(dir, id);
    if !socket.exists() {
        return Err(ended_for(dir, id, joining));
    }
    let runtime = runtime()?;
    let joined = runtime.block_on(hold::attach::join_here(&socket));
    // Typing is read on a thread of its own, waiting on a key nobody will
    // press now.
    runtime.shutdown_background();
    match joined {
        Err(error) if gone_before_joining(&error) => return Err(ended_for(dir, id, joining)),
        joined => joined?,
    }
    let kept = match joining {
        Joining::Here => hold::outcome::read(dir, id),
        Joining::OverALink => Ok(None),
    };
    tell!("{}", ended_line(id, kept));
    Ok(())
}

/// Whether joining a hold failed as `error` says because it ended between
/// its socket being found and joined: its socket gone, or no longer
/// answered.
fn gone_before_joining(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
    )
}

/// What attach says once the session held as `id` has ended, with how,
/// where its holder `kept` it.
fn ended_line(id: &str, kept: io::Result<Option<hold::outcome::Outcome>>) -> String {
    match kept {
        Ok(Some(ended)) => format!(
            "mycelium: the session held as {id} has ended: it {}",
            ended.how()
        ),
        _ => format!("mycelium: the session held as {id} has ended"),
    }
}

/// Says in `journal` that the attach of `session` through `host` of
/// `realm` broke, where `left` is a fault. However a host lets a window
/// go is no fault, one that can't be reached among them: the window
/// says it in words of its own and its holder may wait it out.
fn break_journalled(
    journal: &SystemJournal,
    realm: &str,
    host: &str,
    session: &str,
    left: &io::Result<hosted_attach::Left>,
) {
    if let Err(why) = left {
        journal.broke(&Broke {
            realm: realm.to_owned(),
            host: host.to_owned(),
            session: session.to_owned(),
            why: why.to_string(),
        });
    }
}

/// Joins `session` through the pi host `host` of `realm` on this machine
/// until the host lets it go, exiting [`hold::holder::RELEASED`] when it
/// lets the conversation go back to plain pi, and [`hold::holder::GONE`]
/// when it stayed gone past its patience for a restart, never answered
/// the first join, isn't running here, or can't be reached, so a holder
/// keeps the window for it to come back, told so first
/// ([`hold::say_gone`]), and told whether the host was ever here since it
/// started ([`hold::say_reached`]), so the window says which.
fn attach_hosted(realm: &str, host: &str, session: &str) -> io::Result<ExitCode> {
    let runtime_dir = place::login_runtime().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "this login has no runtime folder")
    })?;
    let socket = hosted_attach::socket(&runtime_dir, realm, host)
        .map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))?;
    // A host started before the runtime folder moved still serves where it
    // was, until it restarts.
    let socket = place::found(
        &socket,
        place::former_runtime().and_then(|dir| hosted_attach::socket(&dir, realm, host).ok()),
    );
    if !socket.exists() {
        let how = if hold::reached_before(host) {
            tell!("mycelium: no pi host {host} is running here");
            hold::Gone::Away
        } else {
            tell!("mycelium: no pi host {host} has run here since this window opened");
            hold::Gone::Unseen
        };
        hold::say_gone(how);
        return Ok(ExitCode::from(hold::holder::GONE));
    }
    let runtime = runtime()?;
    let left = runtime.block_on(hosted_attach::join_here(&socket, session));
    // Typing is read on a thread of its own, waiting on a key nobody will
    // press now.
    runtime.shutdown_background();
    // The window says a fault as this returns and may close on it, as a
    // launcher's does, so the journal of this machine is told it first.
    break_journalled(&SystemJournal::here(), realm, host, session, &left);
    let left = left?;
    // A socket nobody listens on, as a host that crashed leaves, says no
    // host ran; any that answered, however late, did.
    let answered = !matches!(left, hosted_attach::Left::Unreachable);
    if answered {
        hold::say_reached(host);
    }
    match &left {
        hosted_attach::Left::Detached(why) => tell!("mycelium: {why}"),
        hosted_attach::Left::Released => {
            tell!("mycelium: the pi host {host} let the conversation go back to plain pi");
        }
        hosted_attach::Left::Gone => tell!("mycelium: the pi host {host} has gone"),
        hosted_attach::Left::Unreachable => tell!("mycelium: the pi host {host} can't be reached"),
        hosted_attach::Left::Unanswered(within) => {
            tell!("mycelium: the pi host {host} didn't answer the join in {within:?}");
        }
        // Joining here comes back from a suspend or a restart by itself.
        hosted_attach::Left::Suspended | hosted_attach::Left::Restarting => {}
    }
    if left.exit_code() == hold::holder::GONE {
        hold::say_gone(if answered || hold::reached_before(host) {
            hold::Gone::Away
        } else {
            hold::Gone::Unseen
        });
    }
    Ok(ExitCode::from(left.exit_code()))
}

/// Joins what `asked` names, on another machine or through a pi host
/// here, asking the node at `socket` whether one elsewhere has ended; a
/// session held here is read as its tree instead.
fn attach_asked(realm: &str, socket: &Path, asked: Attaching) -> io::Result<ExitCode> {
    let Attaching {
        id,
        host,
        session,
        on,
        words,
        first_wait,
        through,
        through_here,
    } = asked;
    let id = (!id.is_empty()).then(|| id.join(" "));
    if through_here {
        return match (on, id) {
            (Some(machine), Some(id)) => attach_through_here(realm, socket, &machine, &id),
            _ => Err(asked_wrongly_by(
                "attach --through-here takes --on, a machine, and a hold's id",
            )),
        };
    }
    if let Some(room) = through {
        return match id {
            Some(asked) => {
                let this = rustix::process::geteuid().as_raw();
                attach_through(realm, socket, &room, &asked, this)
            }
            None => Err(asked_wrongly_by("attach --through takes a cell's name")),
        };
    }
    let target = match (id, host, session) {
        (Some(id), _, _) => rejoin::Target::Held(id),
        (None, Some(host), Some(conversation)) => {
            // Judged here, where the host is this command line's word, so a
            // misnamed one ends alike whether it is joined here or `--on`
            // another machine, and not in attach_hosted, which a link key's
            // ask reaches too.
            hosted_attach::host_of(realm, &host).map_err(asked_wrongly_by)?;
            rejoin::Target::Hosted { host, conversation }
        }
        // Only `--on` comes here with neither: bare `attach` is read
        // as its tree.
        _ => {
            return Err(asked_wrongly_by(
                "attach --on takes a hold's id, or --host and --session",
            ));
        }
    };
    match (on, target) {
        (Some(on), target) => {
            let waits = rejoin::Waits {
                first: first_wait.map_or(rejoin::Waits::default().first, |first| {
                    std::time::Duration::from_millis(first)
                }),
                ..rejoin::Waits::default()
            };
            attach_on(realm, socket, &on, target, words, waits)
        }
        (None, rejoin::Target::Hosted { host, conversation }) => {
            attach_hosted(realm, &host, &conversation)
        }
        (None, rejoin::Target::Held(_)) => unreachable!("a held session here is read as its tree"),
    }
}

/// Joins `target` on the machine `on` from this terminal by `words`, or
/// else SSH to it by its name, again each time its way drops, asking the
/// node at `socket` whether it has ended, until it ends otherwise.
fn attach_on(
    realm: &str,
    socket: &Path,
    on: &str,
    target: rejoin::Target,
    words: Vec<String>,
    waits: rejoin::Waits,
) -> io::Result<ExitCode> {
    let joined = Far {
        on,
        target,
        words,
        closes: Vec::new(),
        takes: rejoin::Takes::AtEachTry,
    };
    joined_on(realm, socket, joined, waits).map(ExitCode::from)
}

/// A session joined from this terminal on another machine.
struct Far<'a> {
    /// The machine it runs on.
    on: &'a str,
    /// Which session it is.
    target: rejoin::Target,
    /// The words that join it, or none for SSH to its machine by name.
    words: Vec<String>,
    /// The codes a try ends with that close the window though its
    /// session still runs ([`rejoin::Over::closes`]).
    closes: Vec<i32>,
    /// How far it takes the words its node comes to say join it,
    /// where its socket's folder is this account's alone
    /// ([`rejoin::Over::takes`]).
    takes: rejoin::Takes,
}

/// What [`attach_on`] does, answering the code its last try ended
/// with.
fn joined_on(realm: &str, socket: &Path, joined: Far<'_>, waits: rejoin::Waits) -> io::Result<u8> {
    let Far {
        on,
        target,
        words,
        closes,
        takes,
    } = joined;
    let words = if words.is_empty() {
        let joins = match &target {
            rejoin::Target::Held(id) => hold::start::attach_here(realm, id),
            rejoin::Target::Hosted { host, conversation } => {
                hosted_attach::attach_here(realm, host, conversation)
            }
        };
        let ssh = Ssh {
            destination: on.to_owned(),
            options: Vec::new(),
            command: "mycelium".to_owned(),
            named: None,
            held: None,
            lined: None,
        };
        ssh.there(&joins)
    } else {
        words
    };
    // Words a node served before it kept SSH alive itself are kept
    // alive here, so an open window needs no new words; and either
    // is bound in connecting here, which no node serves.
    let words = rejoin::kept_alive(words);
    // A first wait given, as only a test gives one, shortens the two
    // waits below to thirty of them.
    let given = waits.first != rejoin::Waits::default().first;
    let tested = given.then_some(waits.first * 30);
    let mut over = rejoin::Over {
        words,
        node: socket.to_owned(),
        on: on.to_owned(),
        target,
        closes,
        windows: rejoin::Windows::of_own_hold(),
        // Thirty seconds.
        watches_again: tested.unwrap_or(waits.most),
        // Ten minutes.
        returns_within: tested.unwrap_or(rejoin::LEFT_AFTER),
        reached: None,
        takes,
        told: None,
        unstarted: None,
        account: rustix::process::geteuid().as_raw(),
    };
    let runtime = runtime()?;
    let ended = runtime.block_on(async {
        // This machine's node is told which window here the join is
        // in, for as long as it joins: a hold's program is in none.
        let window = hold::attach::window_of(|name| std::env::var(name).ok());
        over.told =
            window.map(|window| rejoin::tells(socket.to_owned(), on, &over.target, window, waits));
        // Heard from here on, so Ctrl+C while it waits ends it as it says.
        let mut interrupt =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
        let interrupted = async move {
            interrupt.recv().await;
        };
        rejoin::rejoin(on, &mut over, waits, interrupted).await
    })?;
    Ok(ended)
}

fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}

/// The word a take says of going onward, as the command line asked
/// it: to `rooms`, to every room where `to_all`, or not at all.
///
/// # Errors
///
/// When `--onward` was said with no rooms: the bare word, which names
/// none and would have gone to every room.
fn onward_said(rooms: Option<Vec<String>>, to_all: bool) -> io::Result<mycelium::take::Onward> {
    use mycelium::take::Onward;
    let Some(rooms) = rooms else {
        return Ok(if to_all { Onward::All } else { Onward::No });
    };
    let rooms: BTreeSet<String> = rooms.into_iter().filter(|room| !room.is_empty()).collect();
    if rooms.is_empty() {
        return Err(asked_wrongly_by(mycelium::take::word::UNNAMED));
    }
    Ok(Onward::To(rooms))
}

/// Why `holds kept` is answered to no session on a room.
const KEPT_ROOMED: &str = "which holds a node keeps is the node's to say, and this session \
                           reaches only the worker socket its node named to it, which answers \
                           no such ask: ask it as the node's own account, or of the room's hand";

/// Prints each session the node `node` reached keeps a line of, to
/// come back after a boot, and how it stands ([`Request::HoldsKept`]):
/// a line of JSON each, and nothing where it keeps none. A node started
/// before it took the word refuses it as no request, said with what
/// to do; that and every other refusal fails, so a pipe reads no
/// refusal as nothing being kept.
fn print_kept(node: &mut Client) -> io::Result<()> {
    match node.ask(&Request::HoldsKept)? {
        Ok(Response::HoldsKept(kept)) => kept.iter().try_for_each(print_line),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than which holds it keeps",
        )),
        Err(why) if why.starts_with("not a request: unknown variant") => {
            Err(io::Error::other(format!(
                "the node here was started before it said which holds it keeps: restart it \
                 on this build ({why})"
            )))
        }
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Whether what answers an ask of which holds a node keeps is asked
/// it, by the account the system says the far end runs as (`by`,
/// [`Client::answered_by`]) and the asker's own (`this`): the one
/// judgement of whose words are read ([`judged`]), with two ends let
/// by it. Root's answers any account's ask. And root asks whatever
/// answers where it chose (`placed`: a socket named, or a runtime
/// folder given, which is its account's alone to serve in), since a
/// place root chose is root's own trust; a socket it only looked for
/// in the temporary folder is held to the judgement like any other.
///
/// What it gives: a socket another account laid where a node's was
/// looked for is asked nothing, so its word that nothing is kept is
/// never read as a node's.
fn kept_asked_of(by: io::Result<u32>, this: u32, placed: bool) -> io::Result<()> {
    match by {
        Ok(0) => Ok(()),
        Ok(_) if this == 0 && placed => Ok(()),
        by => judged(by, this),
    }
}

/// Prints which holds the node at `socket` keeps ([`print_kept`]),
/// ending by a code of its own, with why on stderr, where it isn't
/// asked: where no node answers there, as what is needed not
/// answering ([`Exit::Unavailable`]); and where what answers there
/// runs as another account than the asker may ask
/// ([`kept_asked_of`], `placed` as there), as refused
/// ([`Exit::Refused`]), with nothing asked of it. A refusal of the
/// node's ends as a run that failed, and nothing kept ends well with
/// no line.
///
/// What it gives: a hand, a unit or an agent that asks before it
/// starts a session tells a machine with no node, or a socket looked
/// for in the wrong folder, from a socket that isn't its node's and
/// from a node that said no, by the code alone; only an end of 0
/// says what is kept. Until 10 December 2026 each ended 1, and a
/// socket of another account's was asked and believed.
fn kept_told(socket: &Path, placed: bool) -> io::Result<ExitCode> {
    let mut node = match Client::connect(socket) {
        Err(error) if error.to_string().starts_with("no node answers at") => {
            tell!("mycelium: {error}");
            return Ok(ExitCode::from(Exit::Unavailable.code()));
        }
        node => node?,
    };
    let this = rustix::process::geteuid().as_raw();
    if let Err(error) = kept_asked_of(node.answered_by(), this, placed) {
        tell!(
            "mycelium: which holds the node at {} keeps isn't known: {error}",
            socket.display()
        );
        return Ok(ExitCode::from(Exit::Refused.code()));
    }
    print_kept(&mut node).map(|()| ExitCode::SUCCESS)
}

fn print_reply(socket: &Path, request: &Request) -> io::Result<()> {
    print_line(&Client::connect(socket)?.ask(request)?)
}

/// Sprouts `asked` through the worker socket at `worker`, below the hold
/// this process runs in: its words and folder go, and with them a
/// model, needs, the cell it comes from and a name for its start where
/// each is named, for the node to judge. A join named starts the lane
/// and says that nothing joins it from here, since the worker socket
/// answers no words to join one by. A folder named is made whole
/// here, where its asker stands, but for the word that asks for no
/// repository where nothing there is so named ([`says_none`]), which
/// goes as said. Where a
/// machine is named, a room beside this one as the node judges it,
/// `--in` names the zone that room cuts a tree for, as `places` names
/// one or bare, and goes as said: no folder here is one there. Such a
/// start goes under a name, the one `--once` gives or a fresh one, and
/// an ask that fails or hears no answer says it, so asking again under
/// it joins the lane that began rather than beginning a second; one
/// below its own hold goes under a name only where `--once` gives one.
/// What `--typed` says goes with it, and where the node is from
/// before it took that and refuses the ask for it, the ask goes
/// once more without ([`before_typed`]). The quest `--quest` names
/// goes with it too, and a node from before it took one is asked
/// nothing more ([`before_quest`]): the command refuses, saying so.
fn sprout_below(worker: &Path, asked: Sprouting) -> io::Result<()> {
    let fresh = mycelium::sprout::sprout_id;
    let once = match (&asked.on, &asked.once) {
        (_, Some(name)) => Some(name.clone()),
        (Some(_), None) => Some(fresh()),
        (None, None) => None,
    };
    let more = named_too(&asked, once.as_deref())?;
    // What an ask that came to nothing says of its name.
    let again = |why: &dyn std::fmt::Display| match &once {
        Some(name) => io::Error::other(format!(
            "{why}; if it began all the same, asking again with --once {name} joins it"
        )),
        None => io::Error::other(why.to_string()),
    };
    let mut ask = if let Some(on) = asked.on {
        // A zone is plain words, so one that isn't text is refused here
        // rather than sent as what it isn't.
        let zone = match asked.folder.as_deref().map(Path::to_str) {
            Some(Some(place)) => Some(place.strip_prefix("//").unwrap_or(place).to_owned()),
            Some(None) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "--in names a zone with --on, a path of plain parts, and this one isn't text",
                ));
            }
            None => None,
        };
        serde_json::json!({"Sprout": {"words": asked.words, "on": on, "zone": zone}})
    } else {
        // The word for no repository goes as said, for the node to
        // judge, where no folder here is so named.
        let folder = match asked.folder {
            Some(word) if says_none(&word) => Some(word),
            folder => folder
                .map(tilde_as_home)
                .map(std::path::absolute)
                .transpose()?,
        };
        serde_json::json!({"Sprout": {"words": asked.words, "folder": folder}})
    };
    if let Some(sprout) = ask["Sprout"].as_object_mut() {
        sprout.extend(more);
    }
    // A name of this command's own making is said before it asks, since
    // a caller that gives up on the command first hears nothing after.
    if let (Some(name), None) = (&once, &asked.once) {
        tell!(
            "mycelium sprout: asking under the name {name}; if no answer comes, asking again \
             with --once {name} begins no second lane"
        );
    }
    let mut answer = answered_below(worker, &ask, &again)?;
    if before_typed(&ask, &answer) {
        tell!(
            "mycelium sprout: the node here is from before a sprout said what was typed, so \
             it is asked once more without it: the lane is told nothing of what was typed"
        );
        if let Some(sprout) = ask["Sprout"].as_object_mut() {
            sprout.remove("typed");
        }
        answer = answered_below(worker, &ask, &again)?;
    }
    if before_quest(&ask, &answer) {
        return quest_refused(&asked.output, io::Error::other(BEFORE_QUEST));
    }
    if asked.join && answer.get("Err").is_none() {
        tell!(
            "mycelium sprout: it started, held in no window: --join joins nothing from a \
             worker's session yet, whose socket answers no words to join a lane by"
        );
    }
    match answer.get("Err").and_then(serde_json::Value::as_str) {
        Some(why) if !asked.output.json() => Err(again(&why)),
        Some(_) => {
            // As JSON the refusal goes as the node said it, and the
            // name beside it, where a person or a harness reads it.
            if let Some(name) = &once {
                tell!("mycelium sprout: asked under the name {name}; --once {name} asks again");
            }
            print_line(&answer)
        }
        None => print_line(&answer),
    }
}

/// Asks the worker socket at `worker` the one line `ask`, on a
/// connection of its own, and reads the line it answers; where none
/// comes, or none that is JSON, the failure is as `again` says it.
fn answered_below(
    worker: &Path,
    ask: &serde_json::Value,
    again: &dyn Fn(&dyn std::fmt::Display) -> io::Error,
) -> io::Result<serde_json::Value> {
    use std::io::BufRead as _;
    let mut stream = std::os::unix::net::UnixStream::connect(worker)?;
    let mut line = ask.to_string();
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut answer = String::new();
    let read = io::BufReader::new(&stream)
        .read_line(&mut answer)
        .map_err(|error| again(&error))?;
    if read == 0 {
        return Err(again(&"the node hung up with no answer"));
    }
    serde_json::from_str(&answer).map_err(|error| again(&error))
}

/// What `--typed` says, as a sprout at the node's own socket carries
/// it: read as the node reads it ([`mycelium::wire::Typed::or_none`]),
/// so what is no JSON, or none a harness says, is left out here and
/// said, where its asker reads it, and the lane asked all the same.
fn typed_as_fits(said: Option<&str>) -> Option<mycelium::wire::Typed> {
    let read = serde_json::from_str::<serde_json::Value>(said?)
        .map_err(|error| format!("it is no JSON ({error})"))
        .and_then(|said| {
            let fit = mycelium::wire::Typed::or_none(said).ok().flatten();
            fit.ok_or_else(|| {
                "it is none a harness says: a line's hash, when it was typed and one to \
                 eight changes"
                    .to_owned()
            })
        });
    match read {
        Ok(typed) => Some(typed),
        Err(why) => {
            tell!(
                "mycelium sprout: --typed is left out, since {why}: the lane is asked all the \
                 same and is told nothing of what was typed"
            );
            None
        }
    }
}

/// What the node at `socket` answers the sprout `asked`. Where it
/// says what was typed and that node is from before a sprout at its
/// own socket said so, it refuses the ask as one it can't read,
/// naming that key, so nothing of it began: it is asked once more
/// without the key, and that is said. No other refusal is asked
/// again, nor this one of an ask that said nothing typed.
fn sprout_asked(socket: &Path, mut asked: Sprout) -> io::Result<Answer> {
    let answer = Client::connect(socket)?.answer(&Request::Sprout(asked.clone()))?;
    let before = |why: &str| why.starts_with("not a request: unknown field `typed`");
    let refused = matches!(&answer, Answer::Err(why) if before(why));
    if asked.typed.take().is_none() || !refused {
        return Ok(answer);
    }
    tell!(
        "mycelium sprout: the node here is from before a sprout said what was typed, so it is \
         asked once more without it: the lane is told nothing of what was typed"
    );
    Client::connect(socket)?.answer(&Request::Sprout(asked))
}

/// Whether `answer` is how a node from before a sprout said what was
/// typed refuses the `ask` that says it: as an ask it can't read,
/// naming that key, so nothing of it began and the same ask without
/// the key is the one that node takes. No other refusal is this, nor
/// this one of an ask that said nothing typed.
fn before_typed(ask: &serde_json::Value, answer: &serde_json::Value) -> bool {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    ask["Sprout"].get("typed").is_some()
        && refused
            .and_then(|why| why.strip_prefix(NO_SUCH_ASK))
            .is_some_and(|why| why.starts_with(": unknown field `typed`"))
}

/// Whether `answer` is how a node from before a sprout named its
/// quest refuses the `ask` that names one: as an ask it can't read,
/// naming that key, so nothing of it began. No other refusal is this,
/// nor this one of an ask that named no quest.
fn before_quest(ask: &serde_json::Value, answer: &serde_json::Value) -> bool {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    ask["Sprout"].get("quest").is_some()
        && refused
            .and_then(|why| why.strip_prefix(NO_SUCH_ASK))
            .is_some_and(|why| why.starts_with(": unknown field `quest`"))
}

/// Whether `folder`, as `--in` names it from a worker's session, is
/// the word that asks for no repository ([`mycelium::sprout::NONE`]),
/// in any case and nothing more, where nothing is so named in the
/// folder its asker stands in: a folder so named there is meant
/// before the word, as the person's own sprout means one.
fn says_none(folder: &Path) -> bool {
    let word = folder.to_str();
    word.is_some_and(|word| word.eq_ignore_ascii_case(mycelium::sprout::NONE))
        && std::fs::symlink_metadata(folder)
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// What the sprout `asked` names beside its words and where it
/// begins, as the worker socket takes each: the name it goes under,
/// `once`, its model, what its machine must be and the cell it comes
/// from, and the quest its session works, each only where it is
/// named, so a node from before it took
/// one refuses the ask naming the field rather than dropping it. And
/// what its asker says the person typed, where `--typed` says it in
/// JSON: any JSON goes, for the node to judge, and words that are
/// none are left out and said, the lane asked all the same.
fn named_too(
    asked: &Sprouting,
    once: Option<&str>,
) -> io::Result<serde_json::Map<String, serde_json::Value>> {
    let mut more = serde_json::Map::new();
    if let Some(once) = once {
        more.insert("once".to_owned(), once.into());
    }
    if let Some(model) = &asked.model {
        more.insert("model".to_owned(), model.as_str().into());
    }
    if !asked.needs.is_empty() {
        more.insert("needs".to_owned(), serde_json::to_value(&asked.needs)?);
    }
    if let Some(from) = &asked.from {
        more.insert("from".to_owned(), from.as_str().into());
    }
    if let Some(quest) = &asked.quest {
        more.insert("quest".to_owned(), quest.as_str().into());
    }
    match asked.typed.as_deref().map(serde_json::from_str) {
        Some(Ok(typed)) => {
            more.insert("typed".to_owned(), typed);
        }
        Some(Err(error)) => tell!(
            "mycelium sprout: --typed is left out, since it is no JSON ({error}): the lane is \
             asked all the same and is told nothing of what was typed"
        ),
        None => {}
    }
    Ok(more)
}

/// Ends the hold this command runs in, and prints the answer, failing
/// where it is refused. Where a worker socket is named to it, as on a
/// room, the node there is asked, and judges the ask by the process
/// the kernel names alone. Where none is, the hold its holder named it
/// is ended as `holds ID end` ends it, by the node at `socket`; a
/// terminal in no hold is told so, and what ends one.
fn end_own(socket: &Path) -> io::Result<()> {
    if let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) {
        let ask = serde_json::json!({"EndOwn": {}});
        return asked_of_worker(Path::new(&worker), &ask);
    }
    // No worker socket is named to a hold on a machine of the person's
    // own, whose holder still named it its id: that one is meant, and
    // the node at `socket` judges who asks its end as it does any.
    let held = std::env::var(hold::HELD_SAID)
        .ok()
        .filter(|held| !held.is_empty())
        .ok_or_else(|| {
            io::Error::other(
                "this terminal runs in no hold, so it has none of its own to end: \
                 `mycelium holds` lists what is held here, and holds ID end ends one",
            )
        })?;
    print_reply(socket, &Request::End { held, tree: None })
}

/// Ends the lane held as `id` that this session's cell sprouted on a
/// room beside its own, by asking the worker socket its node named to
/// it, which ends it only where its own book names that cell the
/// start's starter. What `tree` says of the tree is for the hold an
/// ended starter left, which only a node's own socket judges, so it is
/// refused here and nothing is asked.
fn end_started(id: &str, tree: Option<hold::end::Tree>) -> io::Result<()> {
    if tree.is_some() {
        return Err(asked_wrongly_by(
            "--tree is said of a hold its ended starter left, and a room's session ends \
             only the lane its own cell sprouted beside: holds ID end, with no --tree",
        ));
    }
    let ask = serde_json::json!({"EndStarted": {"held": id}});
    asked_of_own(&ask, "no lane sprouted beside is ended")
}

/// What `mycelium holds` says, ahead of why, where the hold a process
/// runs in wasn't read of its node: a room's node gave none
/// ([`held_roomed`]), or the process is named a worker socket that
/// wasn't asked ([`own_hold_unasked`]). A hang-up notice repeats these
/// words to the reader it sends to this command, so they are written
/// here alone.
const HOLD_UNREAD: &str = "mycelium: the hold this runs in wasn't read of its node";

/// Prints what a session on a room reads of what is held: the record
/// of the hold it runs in, asked of its node at `worker`
/// (`{"HeldOwn": {}}`), since the folder of holds there is the node's
/// alone, and after it each hold the session's own account holds in
/// `realm`, as before; or `only` the one held as that id. A node that
/// doesn't answer the ask, as one from before it, is said, and what
/// the account holds itself is listed as it was. An id the account
/// held that has ended says how it ended, as anywhere ([`not_held`]):
/// only one of which nothing is kept here is said to be another's to
/// read.
fn held_roomed(worker: &Path, realm: &str, only: Option<&str>) -> io::Result<()> {
    let dir = place::held(realm);
    let own = own_held(worker)
        .inspect_err(|why| tell!("{HOLD_UNREAD}: {why}"))
        .ok();
    let Some(id) = only else {
        own.iter().try_for_each(print_line)?;
        return hold::held(&dir).iter().try_for_each(print_line);
    };
    if let Some(own) = own.as_ref().filter(|own| own.id == id) {
        return print_line(own);
    }
    match hold::held(&dir).into_iter().find(|one| one.id == id) {
        Some(one) => print_line(&one),
        None => Err(match (own, hold::outcome::read(&dir, id)) {
            (Some(own), Ok(None)) => io::Error::other(format!(
                "{id} isn't read from here: this runs in {}, and a session on a room \
                 reads the record of its own hold and of what it holds itself; \
                 `mycelium sessions` says which hold each session there runs in",
                own.id
            )),
            _ => not_held(&dir, id),
        }),
    }
}

/// Why a read of what is held that asked no worker socket read
/// nothing of the hold this process runs in, for a process named a
/// worker socket and told no hold of its own ([`hold::HELD_SAID`]):
/// a notice sends such a reader to the first record printed for its
/// hold, which may then be another's, so it is told in the words
/// [`held_roomed`] says where its node answers none. A socket was
/// named to ask where `socket_named`; the process is held in the
/// realm asked where `held`, and then a socket stands where that
/// realm's node serves. None for any other process.
fn own_hold_unasked(socket_named: bool, held: bool) -> Option<&'static str> {
    let told = std::env::var_os(hold::HELD_SAID).is_some_and(|held| !held.is_empty());
    if told || std::env::var_os(hold::start::WORKER_SOCKET_SAID).is_none() {
        return None;
    }
    Some(if socket_named {
        "a socket was named with --socket, so the worker socket named to this process \
         wasn't asked"
    } else if held {
        "a socket stands where this realm's node serves, so the worker socket named to \
         this process wasn't asked"
    } else {
        "MYCELIUM_REALM doesn't name the realm asked, so the worker socket named to this \
         process wasn't asked"
    })
}

/// The record of the hold this process runs in, as the node at the
/// worker socket `worker` answers `{"HeldOwn": {}}`, or why it gave
/// none. It is read as the records of the folder of holds are, so it
/// prints as they do.
fn own_held(worker: &Path) -> io::Result<hold::Held> {
    use std::io::BufRead as _;
    let mut stream = std::os::unix::net::UnixStream::connect(worker)?;
    stream.write_all(b"{\"HeldOwn\":{}}\n")?;
    let mut answer = String::new();
    io::BufReader::new(&stream).read_line(&mut answer)?;
    let mut answer: serde_json::Value = serde_json::from_str(&answer).map_err(io::Error::other)?;
    if let Some(why) = answer.get("Err").and_then(serde_json::Value::as_str) {
        return Err(io::Error::other(why.to_owned()));
    }
    answer
        .pointer_mut("/Ok/HeldOwn")
        .map(serde_json::Value::take)
        .and_then(|record| serde_json::from_value(record).ok())
        .ok_or_else(|| io::Error::other("its worker socket answered no record"))
}

/// Names `command` as what the hold this command runs in starts with
/// next, at once as its program next parks where `at_once`. Where a
/// worker socket is named to it, as on a room, the node there is
/// asked: the held folder is the node's alone, so a session there
/// can't write the file itself. Where none is, the folder is this
/// account's own and the holder named the file to what it holds, so
/// the command writes it as the program would ([`hold::name_own`]); a
/// terminal in no hold is told so, and what names one from outside.
fn again_own(command: &[String], at_once: bool) -> io::Result<()> {
    if let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) {
        let ask = serde_json::json!({"AgainOwn": {"command": command, "at_once": at_once}});
        return asked_of_worker(Path::new(&worker), &ask);
    }
    if hold::name_own(command, at_once)? {
        let held = std::env::var(hold::HELD_SAID).unwrap_or_default();
        return print_line(&serde_json::json!({"Ok": {"Named": {"held": held}}}));
    }
    Err(io::Error::other(
        "this terminal runs in no hold, so none names its next program here: holds ID \
         again names one for a hold from outside it",
    ))
}

/// Has the node mark the hold this command runs in as parked, by
/// asking the worker socket it named: a program writes that mark just
/// before it quits to park, in a folder that on a room is the node's
/// alone, so a session there can't. Where none is named, the mark is
/// written in the file its holder named it ([`hold::say_parked`]).
fn park_own() -> io::Result<()> {
    if let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) {
        let ask = serde_json::json!({"ParkOwn": {}});
        return asked_of_worker(Path::new(&worker), &ask);
    }
    // Where no worker socket is named, the folder of holds is this
    // account's own, and the holder named the mark's file to what it
    // holds: the command writes it as the program would.
    if hold::say_parked()? {
        return print_line(&serde_json::json!({"Ok": "Parked"}));
    }
    Err(io::Error::other(
        "this terminal runs in no hold, so there is none to mark parked: holds self park \
         is asked from within the hold it marks",
    ))
}

/// How long `holds self stood` waits on its node's answer: the words
/// that cut a start's tree run it before the start's command, so a
/// node that takes the ask and never answers holds that start no
/// longer than this, and the run then goes on unmarked.
const STOOD_WITHIN: std::time::Duration = std::time::Duration::from_secs(5);

/// Has the node mark the hold this command runs in as begun with no
/// tree, by asking the worker socket it named, once and for no longer
/// than [`STOOD_WITHIN`]: the words that cut a start's tree run this
/// where a cut failed and the command begins where it stood, and on a
/// room they may not write in the folder of holds. Where no socket is
/// named, the mark is written beside the parked mark its holder
/// named ([`hold::stood::say_stood`]).
fn stood_own() -> io::Result<()> {
    if let Some(worker) = std::env::var_os(hold::start::WORKER_SOCKET_SAID) {
        let ask = serde_json::json!({"StoodOwn": {}});
        return asked_of_worker_within(Path::new(&worker), &ask, Some(STOOD_WITHIN));
    }
    if hold::stood::say_stood()? {
        return print_line(&serde_json::json!({"Ok": "Stood"}));
    }
    Err(io::Error::other(
        "this terminal runs in no hold, so there is none to mark as begun with no tree: \
         holds self stood is asked from within the hold it marks",
    ))
}

/// Has the node carry the seat this command runs in to `to`, a room
/// beside its own, for `quest` and the reason `why`, by asking the
/// worker socket it named: the node tells the seat to carry its work
/// and end, and carries it on. It prints what the node answered, and
/// fails with the node's why where it carries nothing: a node started
/// before it took one says so in words of its own, which this reads
/// as that and says what to do.
fn carry_own(worker: &Path, (quest, to): (&str, &str), why: &str) -> io::Result<()> {
    let ask = serde_json::json!({"CarryOwn": {"quest": quest, "to": to, "why": why}});
    asked_of_worker(worker, &ask).map_err(|error| {
        let why = error.to_string();
        if why.starts_with(NO_SUCH_ASK) {
            io::Error::other(format!(
                "the node here was started before it took a seat's carry of itself \
                 through its worker socket: restart it on this build ({why})"
            ))
        } else {
            error
        }
    })
}

/// Has the node share the quest `sharing` names, made on its room,
/// by asking the worker socket it named: the node shares the quest
/// with its handover alone and gives it to no machine. It prints
/// what the node answered, and fails with the node's why where
/// nothing is shared: a node started before it took one says so in
/// words of its own, which this reads as that and says what shares
/// the quest meanwhile.
fn share_own(worker: &Path, sharing: &Sharing) -> io::Result<()> {
    if !sharing.scratch.is_empty() {
        return Err(io::Error::other(
            "a seat's share of a quest made on its room names no folder of its scratch: \
             its node shares the handover alone",
        ));
    }
    let ask = serde_json::json!({"ShareOwn": {"quest": sharing.quest}});
    asked_of_worker(worker, &ask).map_err(|error| {
        let why = error.to_string();
        if why.starts_with(NO_SUCH_ASK) {
            io::Error::other(format!(
                "the node here was started before it took a seat's share of a quest through \
                 its worker socket, so nothing is shared: until it runs a build that does, \
                 `mycelium share` asked by the node's account on this room shares it ({why})"
            ))
        } else {
            error
        }
    })
}

/// Asks `ask` of the worker socket named to this process, about the
/// hold it runs in, and prints the answer; where none is named it says
/// so and `instead`. Only an answer that says it was done ends well:
/// a refusal fails with the node's why, and a line that is neither
/// fails too, so what runs this to park next never reads one as done.
fn asked_of_own(ask: &serde_json::Value, instead: &str) -> io::Result<()> {
    let socket = std::env::var_os(hold::start::WORKER_SOCKET_SAID)
        .ok_or_else(|| io::Error::other(format!("no worker socket is named here, so {instead}")))?;
    asked_of_worker(Path::new(&socket), ask)
}

/// Asks `ask` of the worker socket at `socket` and prints the answer,
/// as [`asked_of_own`] says of the one named to this process.
fn asked_of_worker(socket: &Path, ask: &serde_json::Value) -> io::Result<()> {
    asked_of_worker_within(socket, ask, None)
}

/// As [`asked_of_worker`], and where `within` is given waiting no
/// longer than it to write the ask whole, and again to read its
/// answer whole, however often a little more of either goes or
/// comes: the whole's bound, not each read's
/// ([`mycelium::client::line_asked_within`]). With none it waits as
/// long as what answers takes.
fn asked_of_worker_within(
    socket: &Path,
    ask: &serde_json::Value,
    within: Option<std::time::Duration>,
) -> io::Result<()> {
    use std::io::BufRead as _;
    let asked = format!("{ask}\n");
    let answer = if let Some(within) = within {
        let answer = mycelium::client::line_asked_within(socket, asked.as_bytes(), within)?;
        String::from_utf8(answer).map_err(io::Error::other)?
    } else {
        let mut stream = std::os::unix::net::UnixStream::connect(socket)?;
        stream.write_all(asked.as_bytes())?;
        let mut answer = String::new();
        io::BufReader::new(&stream).read_line(&mut answer)?;
        answer
    };
    let answer: serde_json::Value = serde_json::from_str(&answer).map_err(io::Error::other)?;
    match answer.get("Err").and_then(serde_json::Value::as_str) {
        Some(why) => Err(io::Error::other(why.to_owned())),
        None if answer.get("Ok").is_some() => print_line(&answer),
        None => Err(io::Error::other(
            "the worker socket answered neither that it was done nor why not",
        )),
    }
}

fn web(asked: WebAsked) -> io::Result<()> {
    let scratch = asked
        .scratch
        .unwrap_or_else(|| place::shares(&place::state()).scratch);
    let web = mycelium::web::Web::of(&scratch, &asked.quest)?;
    let writer = place::machine(asked.machine.as_deref(), &place::state())?;
    let now = || jiff::Timestamp::now().as_second();
    let (by, said) = match asked.act {
        WebAct::Say { words, by } => (
            by,
            Said::Murmur {
                words: words.join(" "),
            },
        ),
        WebAct::Tie { from, to, how, by } => (by, Said::Tie { from, to, how }),
        WebAct::Settle { of, how, by } => (by, Said::Settle { of, how }),
        WebAct::Fold { into, every } => loop {
            let wrote = web.fold_into(&into, now())?;
            // A fold reads only files, so a loop of them is cheap; one that
            // isn't asked to keep folding folds once.
            let Some(every) = every else {
                return print_line(&serde_json::json!({ "wrote": wrote }));
            };
            // Kept folding, it says only what it wrote, so a quiet web
            // writes nothing to the journal either.
            if wrote {
                print_line(&serde_json::json!({ "wrote": into }))?;
            }
            std::thread::sleep(std::time::Duration::from_secs(every.max(1)));
        },
    };
    print_line(&web.say(&writer, by.as_deref(), said, now())?)
}

/// Says each cell's forage the realm's nodes serve, or the one `asked`
/// names, drawn for a person or a JSON line each.
fn forage(socket: &Path, asked: &ForageAsked) -> io::Result<()> {
    use mycelium::forage;
    use std::io::IsTerminal as _;
    let records = mycelium::swarm::records(socket, forage::KIND, SWARM_WITHIN)?;
    let chosen = forage::chosen(records, asked.cell.as_deref());
    if asked.output.json() {
        return chosen.iter().try_for_each(print_line);
    }
    // Into a pipe nothing gives way, so a reader that greps or saves it
    // has every word and every document.
    let drawn = if io::stdout().is_terminal() {
        forage::draw(&chosen, asked.cell.as_deref(), look().width)
    } else {
        forage::draw_for_a_pipe(&chosen, asked.cell.as_deref())
    };
    write!(io::stdout().lock(), "{drawn}")
}

/// Lists the quests a node holds, or shows one quest or prints one
/// document of it, as `act` asks ([`mycelium::hyphae`]): asked of the
/// node at `socket`, or of the worker socket `roomed`, which a session
/// on a room was told and held in this realm asks instead. Asked for
/// JSON, the node's answer is printed as it gave it. A document goes
/// whole into a pipe, and to a terminal with what would steer it
/// escaped; one a room's node read from another machine is said on
/// stderr to be that machine's copy, where no pipe of it takes the
/// line.
fn hyphae(socket: &Path, roomed: Option<&Path>, act: HyphaeAct) -> io::Result<()> {
    use mycelium::hyphae::{self, Through};
    use std::io::IsTerminal as _;
    let through = roomed.map_or(Through::Node(socket), Through::Worker);
    match act {
        HyphaeAct::List { after, output } => {
            let page = hyphae::list(through, after.as_deref())?;
            if output.json() {
                return print_line(&page);
            }
            let listed = hyphae::listed(&page, after.as_deref());
            write!(io::stdout().lock(), "{listed}")
        }
        HyphaeAct::Show {
            id,
            open: true,
            output,
            ..
        } => {
            let answer = hyphae::show(through, &id, Some(mycelium::wire::OPEN))?;
            if output.json() {
                return print_line(&answer);
            }
            let view = Some(mycelium::wire::OPEN);
            let opened = hyphae::shown(&answer, view).map_err(io::Error::other)?;
            write!(io::stdout().lock(), "{opened}")
        }
        HyphaeAct::Show {
            id,
            document,
            output,
            ..
        } => {
            let answer = hyphae::show(through, &id, document.as_deref())?;
            if output.json() {
                return print_line(&answer);
            }
            let shown = hyphae::shown(&answer, document.as_deref()).map_err(io::Error::other)?;
            if let (Some(name), Some(from)) = (&document, hyphae::read_from(&answer)) {
                tell!("{name} of {id} was read from {from}");
            }
            if document.is_some() && io::stdout().is_terminal() {
                return write!(io::stdout().lock(), "{}", hyphae::for_a_terminal(&shown));
            }
            write!(io::stdout().lock(), "{shown}")
        }
    }
}

/// Draws what waits on the mesh for a person, to the terminal's width,
/// or whole into a pipe; or, asked for JSON, prints each record as the
/// node holds it.
fn unanswered(socket: &Path, output: &Output) -> io::Result<()> {
    if output.json() {
        return print_records(socket, mycelium::unanswered::KIND);
    }
    let records = mycelium::swarm::records(socket, mycelium::unanswered::KIND, SWARM_WITHIN)?;
    let drawn = mycelium::unanswered::drawn(&records, &look());
    io::stdout().lock().write_all(drawn.as_bytes())
}

/// Prints each record of `kind` the node holds, a JSON line each, oldest
/// first.
fn print_records(socket: &Path, kind: &str) -> io::Result<()> {
    let mut records = mycelium::swarm::records(socket, kind, SWARM_WITHIN)?;
    records.sort_by_key(|record| record["heard"].as_i64());
    records.iter().try_for_each(print_line)
}

/// Prints how the take of the build `machine` runs went, as the node
/// at `socket` answers it, its own socket or the worker socket a
/// session on a room was told: the answer alone, a line of JSON, or
/// nothing where it is refused or unreached, which fails saying why.
/// A worker socket, asked where `roomed`, whose node is from before
/// it answered this refuses in its words for a line that names no
/// ask it knows, so what to do is said with them; a room's own
/// refusal never reads as that, since the node says one that begins
/// so under the room's name. A node's own socket never says those
/// words of itself: there they are a room's, passed on by a node
/// from before it named them as that room's, and are said as they
/// came. A socket named with `--socket` is asked as a node's own,
/// a worker socket named so among them, so its words are said as
/// they came too.
fn print_stood(socket: &Path, roomed: bool, machine: String) -> io::Result<()> {
    match Client::connect(socket)?.ask(&Request::Stood { machine })? {
        Ok(Response::Stood(stood)) => print_line(&stood),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than how a take went",
        )),
        Err(why)
            if roomed
                && why
                    .strip_prefix(NO_SUCH_ASK)
                    .is_some_and(|rest| rest.starts_with(": unknown variant `Stood`")) =>
        {
            Err(io::Error::other(format!(
                "the node here was started before its worker socket said how a take went: \
                 a hand restarts it on this build, or the ask goes to a node's own socket \
                 ({why})"
            )))
        }
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Prints how each of `sessions` stands, as the node at `socket`
/// answers it: a line each in the order asked, or, as `json`, its
/// answer in one line. A node from before it knew the ask refuses
/// it in its own words, which are said as they came.
fn print_stands(socket: &Path, sessions: &[String], json: bool) -> io::Result<()> {
    match Client::connect(socket)?.ask(&Request::Stands(sessions.to_vec()))? {
        Ok(Response::Stands(stands)) if json => print_line(&stands),
        Ok(Response::Stands(stands)) => {
            let mut out = io::stdout().lock();
            for session in sessions {
                let stands = stands
                    .get(session)
                    .unwrap_or(&mycelium::wire::Stands::Unknown);
                writeln!(out, "{} {stands}", session.escape_debug())?;
            }
            Ok(())
        }
        Ok(_) => Err(io::Error::other(
            "the node answered something other than how sessions stand",
        )),
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Prints which trees the claims in `folder` still keep, each
/// session they name asked of the node at `socket`, or nothing
/// where that node doesn't answer of each. No socket named is
/// refused: this process's account can say the variable that tells
/// a worker socket, and where its node is another account's it may
/// own the place a realm's socket goes, so a socket only told could
/// say every session ended and every tree free to go.
fn print_claims(socket: Option<&Path>, folder: &Path, grace: u32, json: bool) -> io::Result<()> {
    let socket = socket.ok_or_else(|| {
        asked_wrongly_by(
            "name the node's socket with --socket, or on a room its worker socket: what says \
             a tree may go asks no socket it is only told of",
        )
    })?;
    let printed = mycelium::claims::printed(socket, folder, grace, json)?;
    io::stdout().lock().write_all(printed.as_bytes())
}

/// Prints how a room's mark stands after `stay` was asked of the node
/// at `socket`: its answer, a line of JSON, or nothing where the ask
/// was refused, unreached or unanswered, which fails saying why. So
/// whatever goes on only once a room is held never goes on past a
/// room that isn't said to be.
fn print_stays(socket: &Path, stay: mycelium::wire::Stay) -> io::Result<()> {
    match Client::connect(socket)?.ask(&Request::Stays(stay))? {
        answer @ Ok(Response::Stays { .. }) => print_line(&answer),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than how a mark stands",
        )),
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Asks the node at `socket` to have a room keep a stop's record or
/// drop one, as `act` says, prints the one word of how that ended
/// and ends with that ending's own status
/// ([`mycelium::stop_kept::Ended::status`]), why on one line of
/// stderr. Whatever asked holds the stop and asks again by which it
/// was, so each ending of the ask is one of those: a record this
/// refuses, or an ask the node here refuses, is `unasked`, since no
/// link was tried and it says nothing of the room; a node here that
/// was asked and went before it answered is `unknown`, and one from
/// before the ask is `too-old`.
///
/// # Errors
///
/// Where the node here couldn't be asked at all, which is no ending
/// of the ask and fails as any command does: `unreached` says no
/// link reaches the room, which may last hours and is asked again
/// ever more slowly, and a node here is back in seconds.
fn stops(socket: &Path, act: StopsAct) -> io::Result<ExitCode> {
    use mycelium::stop_kept::{Act, Asked, Ended, Record};
    let (machine, act) = match act {
        StopsAct::Keep { machine, record } => {
            let said = if record == "-" {
                io::read_to_string(io::Read::take(io::stdin().lock(), STOP_READ_AT_MOST))
            } else {
                Ok(record)
            };
            let record = said
                .map_err(|error| format!("the record couldn't be read from the input: {error}"))
                .and_then(|said| Record::read(&said));
            match record {
                Ok(record) => (machine, Act::Keep(Box::new(record))),
                Err(why) => return stop_ended(&Ended::Unasked { why }),
            }
        }
        StopsAct::Drop { machine, id } => (machine, Act::Drop(id)),
    };
    if let Some(why) = act.untaken() {
        return stop_ended(&Ended::Unasked { why });
    }
    let asked = Request::Stops(Asked {
        machine,
        act,
        from: None,
    });
    let mut client = Client::connect(socket).map_err(|error| {
        let why = format!("this machine's node couldn't be asked: {error}");
        io::Error::new(error.kind(), why)
    })?;
    let answered = client.ask(&asked).map_err(|error| Ended::Unknown {
        why: format!(
            "this machine's node was asked and didn't answer, so the record may be kept or \
             dropped or as it was: {error}"
        ),
    });
    let ended = match answered {
        Ok(Ok(Response::Stops(answered))) => answered.ended,
        // What it did with the ask can't be read from such an answer.
        Ok(Ok(_)) => Ended::Unknown {
            why: "this machine's node answered something other than how a stop's record \
                  ended, so the record may be kept or dropped or as it was"
                .to_owned(),
        },
        Ok(Err(why)) if why.starts_with(mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE) => {
            Ended::TooOld {
                why: format!("this machine's node is from before the ask ({why})"),
            }
        }
        // The node here answers every ask it takes as how it ended,
        // so its refusal is of the ask itself, before any link.
        Ok(Err(why)) => Ended::Unasked { why },
        Err(unknown) => unknown,
    };
    stop_ended(&ended)
}

/// Asks this machine's node to have `machine`, a room made here,
/// stop, resume or list its agents' starts, prints the one word of
/// how that ended and, where the room said how they stand, the
/// sessions its node started lately, and answers the ending's status.
fn starts_of(socket: &Path, machine: String, act: StartsAct) -> io::Result<ExitCode> {
    use mycelium::starts_of::{Asked, Ended};
    let asked = Request::StartsOf(Asked {
        machine,
        act,
        from: None,
    });
    let mut client = Client::connect(socket).map_err(|error| {
        let why = format!("this machine's node couldn't be asked: {error}");
        io::Error::new(error.kind(), why)
    })?;
    let answered = client.ask(&asked).map_err(|error| Ended::Unknown {
        why: format!(
            "this machine's node was asked and didn't answer, so the room's starts may be \
             stopped or allowed or as they were: {error}"
        ),
    });
    let ended = match answered {
        Ok(Ok(Response::StartsOf(answered))) => answered.ended,
        // What it did with the ask can't be read from such an answer.
        Ok(Ok(_)) => Ended::Unknown {
            why: "this machine's node answered something other than how a room's starts \
                  stand, so they may be stopped or allowed or as they were"
                .to_owned(),
        },
        Ok(Err(why)) if why.starts_with(mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE) => {
            Ended::TooOld {
                why: format!("this machine's node is from before the ask ({why})"),
            }
        }
        // The node here answers every ask it takes as how it ended,
        // so its refusal is of the ask itself, before any link.
        Ok(Err(why)) => Ended::Unasked { why },
        Err(unknown) => unknown,
    };
    let word = ended.word();
    if let Some(why) = ended.why() {
        tell!("mycelium: {word}: {why}");
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{word}")?;
    if let Ended::Stopped { newest } | Ended::Allowed { newest } = &ended {
        for start in newest {
            write_line(&mut out, start)?;
        }
    }
    Ok(ExitCode::from(ended.status()))
}

/// The most of a record `mycelium stops keep` reads from its input:
/// past the most a room keeps of one, so one too long is read far
/// enough to be refused for its length, and no further.
const STOP_READ_AT_MOST: u64 = 2 * mycelium::stop_kept::Record::MOST_BYTES as u64;

/// Prints the one word of how a stop's record `ended`, says why on
/// one line of stderr where it wasn't done, and answers its status.
fn stop_ended(ended: &mycelium::stop_kept::Ended) -> io::Result<ExitCode> {
    let word = ended.word();
    if let Some(why) = ended.why() {
        tell!("mycelium: {word}: {why}");
    }
    writeln!(io::stdout().lock(), "{word}")?;
    Ok(ExitCode::from(ended.status()))
}

fn print_line(value: &impl serde::Serialize) -> io::Result<()> {
    write_line(&mut io::stdout().lock(), value)
}

/// Writes `value` to `out` as a JSON line. A failed write keeps its own
/// kind, so a reader that left reads as a broken pipe.
fn write_line(out: &mut impl Write, value: &impl serde::Serialize) -> io::Result<()> {
    serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
    writeln!(out)
}

fn model(said: &str) -> Result<mycelium::wire::Model, String> {
    said.to_owned().try_into()
}

fn need(said: &str) -> Result<Need, String> {
    // The cloud is a need with no value: any machine a provider made.
    if said == "cloud" {
        return Ok(Need::Cloud);
    }
    let not_one = || {
        format!(
            "{said:?} is not a need: cloud, machine, system, arch, reach, accelerator (gpu, \
             npu), tool, cores, memory or other, each but cloud as kind=value, such as \
             system=linux, cores as a count of one or more, such as cores=12, memory as whole \
             GiB, one or more, such as memory=64, and other as a machine to pass over"
        )
    };
    let (kind, value) = said.split_once('=').ok_or_else(not_one)?;
    // No name passes over no machine, so it would be a need of nothing.
    if kind == "other" && value.is_empty() {
        return Err(not_one());
    }
    // Cores and GiB of memory are counts, where every other need's
    // value is a word, and each is said in digits alone: a sign, a
    // space or a unit is no part of a count.
    let counted: Option<fn(std::num::NonZeroU32) -> Need> = match kind {
        "cores" => Some(Need::Cores),
        "memory" => Some(Need::Memory),
        _ => None,
    };
    if let Some(counted) = counted {
        let digits = value.bytes().all(|byte| byte.is_ascii_digit());
        let count = value.parse().ok().filter(|_| digits);
        return count.map(counted).ok_or_else(not_one);
    }
    serde_json::from_value(serde_json::json!({ kind: value })).map_err(|_| not_one())
}

/// A start's title as said, refused as the node would refuse it, so a
/// title that breaks the map's line is refused here, before any node.
fn title(said: &str) -> Result<String, String> {
    title_refused(said).map_or_else(|| Ok(said.to_owned()), Err)
}

/// A cell as a start can name one, its owner or who asked for it: by
/// its address alone.
fn address(said: &str) -> Result<String, String> {
    if mycelium::forage::is_address(said) {
        Ok(said.to_owned())
    } else {
        let most = mycelium::forage::ADDRESS_MOST;
        Err(format!(
            "{said:?} is not a cell's address: letters and digits alone, at most {most}"
        ))
    }
}

/// A kit's folder as it can go on a path: whole, since every session
/// starts in a folder of its own, and holding nothing a path would split
/// or mangle.
fn kit(said: &str) -> Result<PathBuf, String> {
    if !said.starts_with('/') {
        return Err(format!(
            "{said:?} is not a whole path, and a session starts in its own folder"
        ));
    }
    if said.contains(':') {
        return Err(format!(
            "{said:?} holds a colon, which would split it on a path"
        ));
    }
    Ok(PathBuf::from(said))
}

/// A reason that says something.
fn reason(said: &str) -> Result<String, String> {
    if said.trim().is_empty() {
        Err("a reason says something, and a blank one says nothing".to_owned())
    } else {
        Ok(said.to_owned())
    }
}

fn intent(name: &str) -> Result<Intent, String> {
    serde_json::from_value(serde_json::Value::String(name.to_owned()))
        .map_err(|_| format!("{name:?} is not hold, question, finding, fyi or pivot"))
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory as _, Parser as _};

    use std::io;
    use std::path::Path;

    use mycelium::wire::Request;

    /// Where a link's machine keeps its records, and what `mycelium link`
    /// is given there: the name `machine`, or none, as SSH gives none.
    fn dialled(dir: &Path, machine: Option<&str>) -> super::Here {
        super::Here {
            mesh: Some(dir.join("mesh")),
            steer: None,
            waiting: None,
            machine: machine.map(str::to_owned),
            state: Some(dir.to_owned()),
        }
    }

    // A dialled link's end runs apart from its node, which reads the
    // presence folder through a store of its own: so each word of a
    // far session is written there, one that moved its stamp alone
    // among them, and that node reads the `at` last said.
    #[test]
    fn a_dialled_links_end_writes_a_far_stamp_that_alone_moved() {
        use mycelium::store::Store as _;
        use std::os::unix::fs::PermissionsExt;
        use std::time::Duration;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path();
        // This account's alone to write in, whatever this run's mask:
        // in one its group may write in each word is written by any
        // store, which would show nothing of this one.
        let presence = state.join("mesh").join("presence");
        std::fs::create_dir_all(&presence).expect("the presence folder");
        std::fs::create_dir_all(state.join("claims")).expect("the claims");
        for own in [presence, state.join("mesh"), state.join("claims")] {
            let mode = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(own, mode).expect("its own");
        }
        mycelium::place::settle_realm(state, "work").expect("its node settled it");
        let waits = (Duration::from_millis(9), Duration::from_millis(1));
        let (store, _, _) =
            super::open_dialled(dialled(state, Some("skiff")), "work".to_owned(), waits)
                .expect("the realm is settled, so it joins");
        let file = state.join("mesh").join("presence").join("there.json");
        for at in ["2026-12-08T11:00:00Z", "2026-12-08T11:01:00Z"] {
            let says = serde_json::json!({"session": "there", "at": at});
            (store.put_presence("there", "kestrel", &says)).expect("kestrel's word is kept");
            let written = std::fs::read(&file).expect("its file is there");
            let written: serde_json::Value = serde_json::from_slice(&written).expect("a presence");
            assert_eq!(written["at"], serde_json::json!(at), "each is written");
        }
    }

    // A link is let in under a key that pins its realm, so run as a link is
    // on a machine with no realm settled, it is refused and the record
    // stays as it was. Yet a room's link can come in before its node has
    // started, and a link refused before its hello is dialled again as
    // unheard, up to ten minutes apart: so it waits a while for the node.
    #[test]
    fn a_link_dialled_before_its_node_settles_the_realm_waits_for_it() {
        use std::io::ErrorKind;
        use std::time::Duration;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (state, record) = (dir.path(), dir.path().join("realm"));
        let run = || {
            // No node serves, in a folder that isn't there: one standing
            // open to others is asked nothing, and waited on by nobody.
            let socket = state.join("runtime").join("work.sock");
            let here = dialled(state, Some("skiff"));
            super::run_link(
                here,
                "work".to_owned(),
                socket,
                &super::Keyed::ByNone,
                (Duration::from_millis(2), Duration::from_millis(1)),
                rustix::process::geteuid().as_raw(),
            )
            .expect_err("no realm is settled, so the link is refused once it has waited")
        };
        let refused = run();
        assert_eq!(refused.kind(), ErrorKind::NotFound, "{refused}");
        assert!(refused.to_string().contains("waited 2ms for its node"));
        assert!(!record.exists(), "it settled no realm itself");
        assert!(!state.join("mesh").exists(), "and opened no store");
        std::fs::write(&record, "").expect("a cut write left the record empty");
        assert_eq!(run().kind(), ErrorKind::NotFound, "nor does an empty one");
        assert_eq!(
            std::fs::read(&record).expect("it reads"),
            b"",
            "which stays empty"
        );

        // The node settles its realm as the link looks a third time.
        let waits = (Duration::from_millis(9), Duration::from_millis(1));
        let mut looks = 0;
        let joined = super::node_awaited(
            waits,
            || {
                looks += 1;
                if looks == 3 {
                    mycelium::place::settle_realm(state, "work")?;
                }
                mycelium::place::joined_realm(state, "work")
            },
            || Ok(Some("skiff".to_owned())),
        );
        assert_eq!(
            (joined.ok(), looks),
            (Some(()), 3),
            "the node settled its realm while the link waited, so it joins"
        );
        let open = |realm: &str| {
            super::open_dialled(dialled(state, Some("skiff")), realm.to_owned(), waits)
                .map(|(_, membership, _)| membership.name)
                .map_err(|error| error.kind())
        };
        assert_eq!(open("work"), Ok("work".to_owned()));
        let mut looks = 0;
        let other = super::node_awaited(
            waits,
            || {
                looks += 1;
                mycelium::place::joined_realm(state, "personal")
            },
            || Ok(None),
        );
        assert_eq!(
            (other.map_err(|error| error.kind()), looks),
            (Err(ErrorKind::PermissionDenied), 1),
            "another realm is refused at once, since nothing would settle it"
        );
        assert_eq!(open("personal"), Err(ErrorKind::PermissionDenied));
    }

    // The end that answers a dial keeps a copy of each file it writes, so
    // as it opens its store it marks that one of its build has answered
    // on this machine, which turns the stricter close on there for every
    // process of the node's account: without it no room would ever close
    // at its strictest. What an end from before wrote until then is taken
    // as it stood before the mark is laid.
    #[test]
    fn a_dialled_links_end_marks_that_its_build_keeps_copies() {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path();
        mycelium::place::settle_realm(state, "work").expect("its node settled it");
        let messages = state.join("mesh").join("messages");
        std::fs::create_dir_all(&messages).expect("the folder");
        let mode = std::fs::Permissions::from_mode;
        std::fs::set_permissions(&messages, mode(0o770)).expect("shared");
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let line = format!("{}-HERON001-1-m1", now.expect("a clock").as_millis());
        let said = serde_json::json!({"id": line, "from": "HERON001",
                                      "intent": "fyi", "text": "held"});
        let file = messages.join(format!("{line}.json"));
        std::fs::write(&file, said.to_string()).expect("an end from before wrote it");
        std::fs::set_permissions(&file, mode(0o660)).expect("for its group to write");

        let waits = (Duration::from_millis(9), Duration::from_millis(1));
        let claims = state.join("claims");
        assert!(!claims.join("ends.keep-copies").exists(), "no end yet");
        super::open_dialled(dialled(state, Some("skiff")), "work".to_owned(), waits)
            .expect("the realm is settled, so it joins");
        assert!(
            claims.join("ends.keep-copies").is_file(),
            "the end marks that one of its build has answered here"
        );
        assert!(
            claims
                .join("messages-own")
                .join(format!("{line}.json"))
                .is_file(),
            "having taken what stood as it stood"
        );
    }

    // The end waits for another that is laying the mark within what is
    // left of the wait it gave its node, and none of its own on top,
    // which would pass what its dialler waits on a hello: with the lock
    // held and its node settling the realm half-way, it waits out what
    // is left and no more, and joins having laid no mark. An end that
    // never waited would join as the realm settles, a second in, and
    // one that gave the lock the whole wait again not before three,
    // since a wait only overruns. The next end lays the mark once the
    // lock is let go.
    #[test]
    fn a_dialled_links_end_waits_for_the_mark_within_what_its_node_left() {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path();
        let claims = state.join("claims");
        std::fs::create_dir_all(&claims).expect("the claims");
        let own = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(&claims, own).expect("its own");
        let lock = claims.join("ends.keep-copies.lock");
        let laying = std::fs::File::create(lock).expect("the lock");
        laying.lock().expect("held as another end holds it");

        let waits = (Duration::from_secs(2), Duration::from_millis(5));
        let began = Instant::now();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                // As a node that starts late: no change says a link waits.
                std::thread::sleep(Duration::from_secs(1));
                mycelium::place::settle_realm(state, "work").expect("its node settles it");
            });
            super::open_dialled(dialled(state, Some("skiff")), "work".to_owned(), waits)
                .expect("the realm is settled in time, so it joins");
        });
        let waited = began.elapsed();
        assert!(
            waited >= Duration::from_secs(2),
            "it waits for the lock for what its node left: {waited:?}"
        );
        assert!(
            waited < Duration::from_millis(2900),
            "and within the wait it gave its node: {waited:?}"
        );
        let mark = claims.join("ends.keep-copies");
        assert!(!mark.exists(), "having laid no mark");
        laying.unlock().expect("let go");
        super::open_dialled(dialled(state, Some("skiff")), "work".to_owned(), waits)
            .expect("the realm is settled, so it joins");
        assert!(mark.is_file(), "the next end lays it");
    }

    // A link SSH starts is given no name, so it goes by the one its node
    // records. A node records it before its realm, so a link that waited
    // finds it at its first look; where one of the machine's own commands
    // settled the realm, as here, no name is there yet, and a link joining
    // then would say hello under the system's name: it looks again.
    #[test]
    fn a_link_that_waited_for_its_node_goes_by_the_name_the_node_records() {
        use std::time::Duration;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path();
        let waits = (Duration::from_millis(9), Duration::from_millis(1));
        let (mut looks, mut names) = (0, 0);
        let joined = super::node_awaited(
            waits,
            || {
                looks += 1;
                if looks == 2 {
                    mycelium::place::settle_realm(state, "work")?;
                }
                mycelium::place::joined_realm(state, "work")
            },
            || {
                names += 1;
                if names == 2 {
                    mycelium::place::record_machine(state, "osprey")?;
                }
                mycelium::place::recorded_machine(state)
            },
        );
        assert_eq!(
            (joined.ok(), looks, names),
            (Some(()), 2, 2),
            "it waits on for the name once the realm is settled"
        );
        let (_, membership, _) =
            super::open_dialled(dialled(state, None), "work".to_owned(), waits)
                .expect("the realm is settled, so it joins");
        assert_eq!(
            membership.machine, "osprey",
            "and goes by the name recorded"
        );

        // A link that found the realm settled waits for no name: a
        // machine whose node has yet to run this build records none.
        let mut names = 0;
        let joined = super::node_awaited(
            waits,
            || mycelium::place::joined_realm(state, "work"),
            || {
                names += 1;
                Ok(None)
            },
        );
        assert_eq!((joined.ok(), names), (Some(()), 0));

        // Nor does a node that records no name hold a link that waited
        // past its wait: it joins by the system's name, as it would have.
        let unnamed = tempfile::tempdir().expect("a temporary folder");
        let (mut looks, mut names) = (0, 0);
        let joined = super::node_awaited(
            waits,
            || {
                looks += 1;
                if looks == 2 {
                    mycelium::place::settle_realm(unnamed.path(), "work")?;
                }
                mycelium::place::joined_realm(unnamed.path(), "work")
            },
            || {
                names += 1;
                mycelium::place::recorded_machine(unnamed.path())
            },
        );
        assert_eq!(
            (joined.ok(), looks, names),
            (Some(()), 2, 8),
            "its nine looks after the first were one for the realm and eight for a name"
        );
    }

    // KP0L6A 4b166023, 7 December 2026: a seat on a room has no node
    // socket, so `mycelium stood` there asks the worker socket its
    // node named to it, as a read of the machines does. Which socket
    // it asks is held by tests/stood.rs; this holds that it is among
    // the reads whose unasked worker socket is explained (council
    // 000199, F10).
    #[test]
    fn how_a_take_went_is_among_the_reads_whose_unasked_worker_socket_is_explained() {
        let stood = Action::Stood {
            machine: "tern".to_owned(),
            lines: super::Lines,
        };
        assert!(
            super::read_roomed(&stood) && super::asks_worker(&stood),
            "it is asked where a read of the realm is"
        );
    }

    // A node from before its worker socket answered it refuses in the
    // words it has for any ask it doesn't know, which say nothing of
    // what to do.
    #[test]
    fn a_worker_socket_from_before_it_said_how_a_take_went_is_told_as_that() {
        use std::io::{BufRead as _, Write as _};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("worker.sock");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("a socket to answer at");
        let older = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a seat connects");
            let mut asked = String::new();
            io::BufReader::new(&stream)
                .read_line(&mut asked)
                .expect("its ask");
            let refusal =
                "{\"Err\":\"not an ask of the worker socket: unknown variant `Stood`\"}\n";
            (&stream)
                .write_all(refusal.as_bytes())
                .expect("it is refused");
            asked
        });
        let failed = super::print_stood(&socket, true, "tern".to_owned())
            .expect_err("it prints nothing and fails")
            .to_string();
        let asked = older.join().expect("the older node's run");
        assert_eq!(
            asked.trim_end(),
            "{\"Stood\":{\"machine\":\"tern\"}}",
            "the line the node's own socket takes"
        );
        assert!(
            failed.contains("a hand restarts it on this build")
                && failed.contains("unknown variant `Stood`"),
            "it says what to do, and what the node said: {failed}"
        );
    }

    #[test]
    fn the_realm_is_read_through_the_worker_socket_only_where_no_node_socket_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let absent = dir.path().join("work.sock");
        let worker = || Some(std::ffi::OsString::from("/run/mycelium-worker/socket"));
        assert_eq!(
            super::worker_socket_for_reads(false, &absent, worker()),
            Some(std::path::PathBuf::from("/run/mycelium-worker/socket")),
            "a session with no node socket reads through its worker socket"
        );
        assert_eq!(
            super::worker_socket_for_reads(true, &absent, worker()),
            None,
            "a socket named is the one asked"
        );
        assert_eq!(
            super::worker_socket_for_reads(false, &absent, None),
            None,
            "no worker socket was named to it"
        );
        std::fs::write(&absent, "").expect("a node's socket stands");
        assert_eq!(
            super::worker_socket_for_reads(false, &absent, worker()),
            None,
            "a node's own socket is asked where it stands"
        );
    }

    // On a room every lane is one account, whose runtime folder is
    // where a node's socket is looked for, and its node is another's:
    // a socket any lane put there would be asked by every lane in the
    // node's place. So a node's socket the asker's own account owns is
    // passed over where the worker socket it was told is another's.
    #[test]
    fn a_socket_of_the_askers_own_account_is_passed_over_for_anothers_worker_socket() {
        assert!(
            super::own_socket_passed_over(Some(990), Some(1001), 1001),
            "a lane's own socket, where the node told it is another account's"
        );
        assert!(
            !super::own_socket_passed_over(Some(1001), Some(1001), 1001),
            "at home the node is the asker's own account, and its socket is asked"
        );
        assert!(
            !super::own_socket_passed_over(Some(990), Some(990), 1001),
            "a node's socket of the node's own account is asked"
        );
        assert!(
            !super::own_socket_passed_over(None, Some(1001), 1001),
            "a worker socket that can't be read is passed nothing over for"
        );
        assert!(
            !super::own_socket_passed_over(Some(990), None, 1001),
            "a node's socket that can't be read is no one's to pass over"
        );
    }

    // Who put a socket where the node's would stand is read of what
    // stands there itself, so a link is its placer's whatever it
    // points at, and can't be pointed elsewhere once it is judged. A
    // worker socket that isn't there, as while its node restarts, is
    // its folder's account's, which is the node's alone to change.
    #[test]
    fn a_link_is_its_placers_and_a_worker_socket_not_there_its_folders() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let me = rustix::process::geteuid().as_raw();
        let link = dir.path().join("node.sock");
        std::os::unix::fs::symlink("/nowhere/at/all", &link).expect("a link");
        assert_eq!(super::placer_of(&link), Some(me), "a link to nowhere");
        assert_eq!(super::placer_of(&dir.path().join("none")), None);
        let worker = dir.path().join("worker.sock");
        assert_eq!(super::holder_of(&worker), Some(me), "its folder's");
        std::fs::write(&worker, "").expect("it is written");
        assert_eq!(super::holder_of(&worker), Some(me), "its own");
        assert_eq!(super::holder_of(Path::new("/nowhere/at/all.sock")), None);
    }

    #[test]
    fn the_steer_help_names_every_act_a_node_takes() {
        let help = Command::command()
            .find_subcommand("steer")
            .and_then(|steer| steer.get_long_about().map(ToString::to_string))
            .expect("steer has a long help");
        for act in mycelium::steer::acts() {
            assert!(help.contains(act), "the help names {act}: {help}");
        }
    }

    use super::{
        Action, Command, Exit, Failure, Group, HELP_WIDTH, SAID_MOST, SwarmAsked, Tree, Went,
        asked_of, asked_wrongly_by, demand_given, ended_line, followed, gone_before_joining,
        held_through, in_place, is_asked_wrongly, journal_marked, kept_as_asked, kit, mistake,
        need, not_held, orchestrates, processes_here, reader_left, run_where_taken, said_text,
        swarm_asked, tree, width, within, words_of, write_line,
    };
    use mycelium::placement::{Need, Work};

    // Round council-20261202T074457221-000004: an attach said only that
    // the session ended, and one whose hold ended as it joined failed
    // with the socket's error rather than how it ended.
    #[test]
    fn an_attach_says_how_the_session_it_joined_ended() {
        let ended = mycelium::hold::outcome::Outcome {
            id: "a1".to_owned(),
            command: vec!["pi".to_owned()],
            since: "2026-12-01T19:00:00Z".to_owned(),
            at: "2026-12-01T19:00:01Z".to_owned(),
            code: Some(3),
            signal: None,
            tail: Vec::new(),
            asked: false,
            typed: false,
            pid: None,
            counted: None,
        };
        assert_eq!(
            ended_line("a1", Ok(Some(ended))),
            "mycelium: the session held as a1 has ended: it exited 3"
        );
        assert_eq!(
            ended_line("a1", Ok(None)),
            "mycelium: the session held as a1 has ended",
            "where nothing was kept"
        );
        for gone in [io::ErrorKind::NotFound, io::ErrorKind::ConnectionRefused] {
            assert!(gone_before_joining(&io::Error::from(gone)), "{gone:?}");
        }
        assert!(!gone_before_joining(&io::Error::other("its window went")));
    }

    // Round council-20261202T130025555-000013: a hold typed in said it
    // showed nothing, or gave lines from before the key as its last.
    #[test]
    fn a_hold_typed_in_says_its_last_words_werent_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ended = mycelium::hold::outcome::Outcome {
            id: "t1".to_owned(),
            command: vec!["pi".to_owned()],
            since: "2026-12-01T19:00:00Z".to_owned(),
            at: "2026-12-01T19:00:01Z".to_owned(),
            code: Some(3),
            signal: None,
            tail: Vec::new(),
            asked: false,
            typed: true,
            pid: None,
            counted: None,
        };
        mycelium::hold::outcome::write(dir.path(), &ended).expect("it is kept");
        assert_eq!(
            not_held(dir.path(), "t1").to_string(),
            "nothing is held as t1: it exited 3 at 2026-12-01T19:00:01Z; what it showed \
             isn't kept, as a key was typed in it"
        );
    }

    #[test]
    fn a_secret_asks_command_is_a_json_list_naming_its_program_first() {
        assert_eq!(
            words_of(r#"["/bin/ask", "file", "--told", "card"]"#),
            Ok(["/bin/ask", "file", "--told", "card"]
                .map(str::to_owned)
                .to_vec())
        );
        for wrong in ["/bin/ask file", "[]", r#"[" ", "file"]"#] {
            assert!(words_of(wrong).is_err(), "{wrong} is refused");
        }
    }

    /// The words a dial over SSH into the realm `harbour` is run
    /// with: `first`, then each of `options` behind `-o`, then the
    /// machine at 192.0.2.`last` and the link's command, which the
    /// node there was told is `/opt/mycelium` and no default.
    fn dial_says(first: &[&str], options: &[&str], last: u8) -> Vec<String> {
        let machine = format!("mycelium@192.0.2.{last}");
        (first.iter().copied())
            .chain(options.iter().copied().flat_map(|option| ["-o", option]))
            .chain([
                "--",
                machine.as_str(),
                "/opt/mycelium",
                "link",
                "--realm",
                "harbour",
            ])
            .map(str::to_owned)
            .collect()
    }

    // Round council-20261209T001848267-000033 (F12, F14): what holds
    // the dial of the machine that keeps copies is proved where a
    // merge waits for it, the words a window's join runs among it,
    // since a join built some other way would ride the account's own
    // known hosts unseen. Round council-20261209T010421702-000035
    // (F7, F13, F21, F23): the dial carries what holds it as a mark of
    // its own, apart from the options the node was given, which is
    // what a link is known by; and a join reads the terminal's own
    // configuration, where the dial reads none. Round
    // council-20261209T052250294-000040 (F2, F7, F13): the words the
    // dial itself runs are read whole here, the empty file first,
    // since the mark and the join alone would pass with the dial's
    // own line built some other way.
    #[test]
    fn the_dial_of_the_machine_that_keeps_copies_and_its_join_open_with_what_holds_them() {
        use mycelium::link::dial::{Dial as _, Held, Ssh, Way};
        let line = [
            "mycelium",
            "node",
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh",
            "mycelium@192.0.2.8",
            "--ssh-option",
            "IdentityAgent=/run/agent",
            "--ssh-option",
            "ControlPath=/run/master",
            "--ssh-keeps-copies",
            "kestrel=mycelium@192.0.2.7=/keys/known",
            "--remote-command",
            "/opt/mycelium",
        ];
        let Ok(Some(Action::Node(node))) = Command::try_parse_from(line).map(|asked| asked.action)
        else {
            panic!("a node may be told which machine keeps copies");
        };
        let held = [
            "StrictHostKeyChecking=yes",
            "VerifyHostKeyDNS=no",
            "KnownHostsCommand=none",
            "UserKnownHostsFile=/keys/known",
            "GlobalKnownHostsFile=/dev/null",
            "UpdateHostKeys=no",
            "CheckHostIP=no",
            "NoHostAuthenticationForLocalhost=no",
            "ControlPath=none",
            "ControlMaster=no",
        ];
        let given = ["IdentityAgent=/run/agent", "ControlPath=/run/master"];
        let over_ssh = |way: Way| match way {
            Way::Ssh(ssh) => Some(ssh),
            Way::Program(_) => None,
        };
        let dials: Vec<Ssh> = node.dials().into_iter().filter_map(over_ssh).collect();
        let [keeper, other] = dials.as_slice() else {
            panic!("it dials the two it names over SSH");
        };
        let mark = Held {
            keys: Path::new("/keys/known").to_owned(),
            name: "kestrel".to_owned(),
        };
        assert_eq!(
            keeper.held.as_ref().map(Held::options),
            Some(held.map(str::to_owned)),
            "the dial carries what holds it as its own mark, which says the ten"
        );
        assert_eq!(keeper.held, Some(mark), "by its word's file and name");
        assert_eq!(
            keeper.options, given,
            "apart from the options the node was given"
        );
        assert_eq!(
            (other.held.as_ref(), other.options.as_slice()),
            (None, given.map(str::to_owned).as_slice()),
            "and no other dial carries it"
        );
        let own = [
            "BatchMode=yes",
            "ServerAliveInterval=15",
            "ServerAliveCountMax=3",
        ];
        assert_eq!(
            keeper.dialled("harbour"),
            dial_says(&["-F", "/dev/null"], &[&held[..], &own, &given].concat(), 7),
            "the dial names the empty file first of all, then what holds it, then its \
             own three, then what the node was given"
        );
        assert_eq!(
            other.dialled("harbour"),
            dial_says(&[], &[&own[..], &given].concat(), 8),
            "and any other dial says its three and what the node was given, no more"
        );
        let opens: Vec<String> = ["ssh", "-t"]
            .into_iter()
            .chain(held.into_iter().flat_map(|option| ["-o", option]))
            .chain(["-o", "ControlPath=/run/master"])
            .map(str::to_owned)
            .collect();
        let join = keeper.there(&["mycelium".to_owned()]);
        assert_eq!(
            join.get(..opens.len()),
            Some(opens.as_slice()),
            "the words of a window's join of a session there open with the same, the key \
             the node signs with left to the terminal's own"
        );
        assert!(
            !join.iter().any(|word| word == "-F"),
            "a join names no configuration file, so the terminal's own is read: {join:?}"
        );
        assert!(
            !other.there(&[]).iter().any(|word| word == held[0]),
            "and a join of any other machine says none of it"
        );
    }

    // The lead's term (10 December 2026) on the node keeping nothing
    // under the name of the machine that keeps copies: that machine's
    // own dial goes on as it did. It names no machine, said over it
    // or kept past a restart, so what a node does by a way's name
    // once a dial of it ends never reaches it.
    #[test]
    fn the_dial_of_the_machine_that_keeps_copies_names_no_machine_of_its_own() {
        use mycelium::link::dial::{Dial as _, Way};
        let line = [
            "mycelium",
            "node",
            "--ssh",
            "mycelium@192.0.2.7",
            "--ssh-keeps-copies",
            "kestrel=mycelium@192.0.2.7=/keys/known",
        ];
        let Ok(Some(Action::Node(told))) = Command::try_parse_from(line).map(|asked| asked.action)
        else {
            panic!("a name, a destination and a file whole from the root are taken");
        };
        let named: Vec<_> = (told.dials().iter())
            .map(|way| {
                let held = matches!(way, Way::Ssh(ssh) if ssh.held.is_some());
                (held, way.machine(), way.lasting(), way.names())
            })
            .collect();
        assert_eq!(
            named,
            [(true, None, None, false)],
            "the held dial names no machine, said or kept"
        );
    }

    /// A folder for a machine's state whose file of refusals holds
    /// `lines`, each a JSON line.
    fn refusals_of(lines: &[serde_json::Value]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut kept = String::new();
        for line in lines {
            kept.push_str(&line.to_string());
            kept.push('\n');
        }
        std::fs::write(dir.path().join("refused-keys.jsonl"), kept).expect("refusals kept");
        dir
    }

    /// The line kept of a far end that said hello as `said`, let in
    /// by `key` (the machine its line names and how it was pinned),
    /// and refused the name of the machine that keeps copies
    /// `minutes` before `now`, or after it where less than none.
    fn refused_name(
        key: Option<(&str, &str)>,
        said: &str,
        (minutes, now): (i64, jiff::Timestamp),
    ) -> serde_json::Value {
        let at = now - jiff::SignedDuration::from_mins(minutes);
        serde_json::json!({
            "at": at.to_string(),
            "from": key.map(|key| key.0),
            "pinned": key.map(|key| key.1),
            "asked": null,
            "said": said,
            "why": "refused the name",
        })
    }

    /// Whether `state` holds a line that hushes one more of `said`
    /// by `key` at `now` ([`super::refused_lately`]).
    fn lately(
        state: &tempfile::TempDir,
        key: Option<(&str, &str)>,
        said: &str,
        now: jiff::Timestamp,
    ) -> bool {
        super::refused_lately(state.path(), key, said, now)
    }

    // The security seat's low row and our council's (000064) on the
    // pacing of a refused name's lines: a line dated ahead of now, by
    // a clock set back or a writer of the state folder, hushed that
    // name and key until the clock passed it by an hour.
    #[test]
    fn a_refusal_dated_ahead_of_now_hushes_no_line_of_its_name() {
        let now = jiff::Timestamp::now();
        let state = refusals_of(&[refused_name(None, "tern", (-10, now))]);
        assert!(
            !lately(&state, None, "tern", now),
            "a line ten minutes ahead of now is no line of the hour past"
        );
    }

    // The same council: a key pinned from a way passed on is another
    // machine's word for the name, and it shared its pacing with a
    // key a hand pinned to that name, so one dial an hour by either
    // kept the other's off the record.
    #[test]
    fn a_ways_key_and_a_hands_key_of_one_name_are_paced_apart() {
        let now = jiff::Timestamp::now();
        let by_a_way = Some(("osprey", "way"));
        let state = refusals_of(&[refused_name(by_a_way, "tern", (5, now))]);
        assert_eq!(
            (
                lately(&state, by_a_way, "tern", now),
                lately(&state, Some(("osprey", "hand")), "tern", now)
            ),
            (true, false),
            "the way's key is hushed by its own line, and the hand's key of that name is not"
        );
    }

    // The security seat's row (10 December 2026): what a key asked
    // was kept whole and unpaced, and said again in why, so one ask
    // longer than the end of the file the pacing reads left it
    // nothing whole to read.
    #[test]
    fn what_a_key_asked_and_why_are_kept_cut_short_beside_how_long_it_was() {
        let state = refusals_of(&[]);
        let (asked, why) = ("a".repeat(100_000), "w".repeat(100_000));
        super::keep_refused(state.path(), "osprey", Some(&asked), &why);
        let kept = std::fs::read_to_string(state.path().join("refused-keys.jsonl"))
            .expect("the refusal is kept");
        let line: serde_json::Value = serde_json::from_str(kept.trim_end()).expect("a JSON line");
        let chars = |field: &str| line[field].as_str().map(|kept| kept.chars().count());
        assert_eq!(
            (chars("asked"), &line["asked_chars"], chars("why")),
            (Some(512), &serde_json::json!(100_000), Some(2048)),
            "its first 512 characters, its whole length, and why's first 2048"
        );
    }

    /// The one line `state` keeps of a refusal.
    fn one_refusal(state: &tempfile::TempDir) -> serde_json::Value {
        let kept = std::fs::read_to_string(state.path().join("refused-keys.jsonl"))
            .expect("the refusal is kept");
        serde_json::from_str(kept.trim_end()).expect("one JSON line")
    }

    // Our council on the change that cut a kept refusal short
    // (000066, four findings) and the lead: why was cut from its
    // front, and a refusal's why opens with what was asked, so for
    // a long ask the line held the ask twice and lost the reason.
    #[test]
    fn a_long_asks_refusal_keeps_the_reason_whichever_end_of_why_says_it() {
        let asked = "a".repeat(100_000);
        for (why, opens, ends) in [
            (
                format!("{asked:?} isn't plain words, which a node asks in"),
                "\"aaaa",
                "isn't plain words, which a node asks in",
            ),
            (
                format!("a node asks in plain words, which this isn't: {asked:?}"),
                "a node asks in plain words, which this isn't: ",
                "aaaa\"",
            ),
        ] {
            let state = refusals_of(&[]);
            super::keep_refused(state.path(), "osprey", Some(&asked), &why);
            let line = one_refusal(&state);
            let kept = line["why"].as_str().expect("why is kept");
            assert!(
                kept.starts_with(opens) && kept.ends_with(ends),
                "what opens why and what ends it are both kept: {}…{}",
                &kept[..60],
                &kept[kept.len() - 60..]
            );
            assert!(
                kept.contains(" [cut] ") && kept.chars().count() == 2048,
                "with what was cut marked between, 2048 characters in all"
            );
            assert_eq!(
                line["why_chars"],
                serde_json::json!(why.chars().count()),
                "beside its whole length"
            );
        }
        let state = refusals_of(&[]);
        super::keep_refused(state.path(), "osprey", None, "a short why");
        let line = one_refusal(&state);
        assert_eq!(
            (&line["why"], &line["why_chars"]),
            (&serde_json::json!("a short why"), &serde_json::json!(11)),
            "a why no longer than that is kept whole"
        );
    }

    // The security seat's row of 10 December 2026 and the owner's
    // order on it: the name, what was asked and why were kept as
    // given, and a key's ask is any bytes it likes, so whoever
    // printed a line kept ran its controls.
    #[test]
    fn what_is_kept_of_a_refusal_has_each_control_in_it_escaped() {
        let state = refusals_of(&[]);
        let (from, asked, why) = ("os\u{1b}[2Jprey", "sh\u{202e} -c id", "no\nsecond line");
        super::keep_refused(state.path(), from, Some(asked), why);
        let line = one_refusal(&state);
        assert_eq!(
            (&line["from"], &line["asked"], &line["why"]),
            (
                &serde_json::json!("os\\u{1b}[2Jprey"),
                &serde_json::json!("sh\\u{202e} -c id"),
                &serde_json::json!("no\\nsecond line"),
            ),
            "each as a refusal says it: {line}"
        );
        assert_eq!(
            (&line["asked_chars"], &line["why_chars"]),
            (&serde_json::json!(9), &serde_json::json!(14)),
            "beside how long each was as it came"
        );
    }

    // The same council: the name a key's line gives was kept whole,
    // and for a line a way passed on that name is another machine's
    // word, as long as it likes.
    #[test]
    fn the_name_a_keys_line_gives_is_kept_cut_short_too() {
        let state = refusals_of(&[]);
        super::keep_refused(state.path(), &"o".repeat(5000), None, "why");
        let from = one_refusal(&state)["from"].as_str().map(str::len);
        assert_eq!(from, Some(200), "its first 200 characters");
    }

    // The tests' keeper's rows and our council's (000066) on the
    // change that cut a kept refusal short, each held before the
    // change beside it: nothing told a way's key from a hand's in
    // what is kept; the cut was tried with letters of one byte
    // alone; no line was dated at now itself; nothing held a kept
    // line under what the pacing reads.
    #[test]
    fn a_key_is_kept_as_a_hands_a_ways_or_the_copies_machines_by_its_line() {
        use super::Keyed;
        let far = || "osprey".to_owned();
        assert_eq!(
            [
                Keyed::ByNone.kept_as(),
                Keyed::ByAHand(far()).kept_as(),
                Keyed::FromAWay(far()).kept_as(),
                Keyed::KeepsCopies(far()).kept_as(),
            ],
            [
                None,
                Some(("osprey", "hand")),
                Some(("osprey", "way")),
                Some(("osprey", "copies")),
            ],
            "each kind of line says its own word"
        );
    }

    // The tests' keeper's finding (10 December 2026): a refusal was
    // kept by opening its file alone, so where the folder a key's
    // line names was not there yet the refusal was lost. The folder
    // is made, its account's alone.
    #[test]
    fn a_refusal_is_kept_where_its_folder_is_yet_to_be_made() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path().join("not").join("yet");
        super::keep_refused(&state, "osprey", None, "why");
        let kept = std::fs::read_to_string(state.join("refused-keys.jsonl")).unwrap_or_default();
        assert!(
            kept.contains(r#""from":"osprey""#),
            "the refusal is kept: {kept:?}"
        );
        let mode = std::fs::metadata(&state)
            .map(|folder| folder.permissions().mode() & 0o777)
            .ok();
        assert_eq!(mode, Some(0o700), "in a folder its account alone reads");
    }

    // The lead's row and our council's (000068): the edge of the cut
    // was held by no test, so a why of exactly as many letters as
    // are kept could be cut and every test pass; nor was the cut
    // tried with letters of more bytes than one.
    #[test]
    fn words_are_kept_whole_to_the_most_they_may_be_and_cut_one_letter_past_it() {
        let most = super::REFUSED_WHY_MOST;
        for letter in ["w", "\u{e9}"] {
            let (at, past) = (letter.repeat(most), letter.repeat(most + 1));
            assert_eq!(
                super::both_ends(&at, most),
                at,
                "{most} letters are kept whole"
            );
            let cut = super::both_ends(&past, most);
            assert_eq!(
                (
                    cut.chars().count(),
                    cut.contains(super::CUT),
                    cut.starts_with(letter),
                    cut.ends_with(letter)
                ),
                (most, true, true, true),
                "one more is cut in its middle, to {most} in all"
            );
        }
    }

    // Our council on the change that keeps each word escaped (000094,
    // F3, F8, F16): a letter kept escaped is written ten bytes at the
    // most, where six were the most before, and the case below still
    // tries six. And nothing held that a word is cut before it is
    // escaped, so that the cut counts its letters as they came.
    #[test]
    fn a_line_of_the_costliest_letters_is_cut_then_escaped_and_still_read_whole() {
        let state = refusals_of(&[]);
        let costly = "\u{e0001}".repeat(100_000);
        super::keep_refused(state.path(), &costly, Some(&costly), &costly);
        let line = one_refusal(&state);
        let escapes =
            |field: &str| (line[field].as_str()).map(|kept| kept.matches("\\u{e0001}").count());
        assert_eq!(
            (escapes("from"), escapes("asked"), escapes("why")),
            (Some(200), Some(512), Some(2041)),
            "the first 200, the first 512, and 2041 around what marks the cut, each whole"
        );
        let kept = std::fs::metadata(state.path().join("refused-keys.jsonl"))
            .expect("the file of refusals")
            .len();
        assert!(
            kept < super::REFUSED_TAIL / 2,
            "a line of nothing but letters written ten bytes each stays well within what \
             the pacing reads: {kept}"
        );
    }

    #[test]
    fn what_a_key_asked_is_cut_by_its_letters_however_many_bytes_each_is() {
        let state = refusals_of(&[]);
        let (asked, why) = ("\u{e9}".repeat(600), "\u{1}".repeat(100_000));
        super::keep_refused(state.path(), "osprey", Some(&asked), &why);
        let line = one_refusal(&state);
        let asked = line["asked"].as_str().map(|kept| kept.chars().count());
        assert_eq!(
            (asked, &line["asked_chars"]),
            (Some(512), &serde_json::json!(600)),
            "512 letters of two bytes each, beside how many there were"
        );
        let kept = std::fs::metadata(state.path().join("refused-keys.jsonl"))
            .expect("the file of refusals")
            .len();
        assert!(
            kept < super::REFUSED_TAIL / 2,
            "a line of nothing but letters written six bytes each stays well within what \
             the pacing reads: {kept}"
        );
        let nothing = refusals_of(&[]);
        super::keep_refused(nothing.path(), "osprey", None, "why");
        let line = one_refusal(&nothing);
        assert_eq!(
            (&line["asked"], &line["asked_chars"]),
            (&serde_json::Value::Null, &serde_json::Value::Null),
            "a key that asked nothing has no ask and no length kept"
        );
    }

    #[test]
    fn a_refusal_dated_at_now_itself_hushes_its_name() {
        let now = jiff::Timestamp::now();
        let state = refusals_of(&[refused_name(None, "tern", (0, now))]);
        assert!(
            lately(&state, None, "tern", now),
            "a line of this very moment is one of the hour past"
        );
    }

    // Our council (000064) and the tests' keeper: the test of the
    // pacing over real links held no hour and no edge of it. Held
    // here over a given time, before the change beside it.
    #[test]
    fn a_refused_name_is_hushed_for_the_hour_past_by_its_own_name_and_key_alone() {
        let now = jiff::Timestamp::now();
        let by_osprey = Some(("osprey", "hand"));
        let hushed = |kept: serde_json::Value, key: Option<(&str, &str)>, said: &str| {
            lately(&refusals_of(&[kept]), key, said, now)
        };
        assert!(
            hushed(refused_name(None, "tern", (59, now)), None, "TERN"),
            "a line of 59 minutes ago hushes its name, whatever the case of its letters"
        );
        assert!(
            !hushed(refused_name(None, "tern", (61, now)), None, "tern"),
            "one of 61 minutes ago hushes nothing"
        );
        assert!(
            !hushed(refused_name(None, "tern", (5, now)), by_osprey, "tern"),
            "a line by no key hushes none by a key"
        );
        assert!(
            !hushed(refused_name(by_osprey, "tern", (5, now)), None, "tern"),
            "nor a key's line one by no key"
        );
        assert!(
            !hushed(refused_name(None, "wren", (5, now)), None, "tern"),
            "nor a line of another name"
        );
        let mut undated = refused_name(None, "tern", (5, now));
        undated["at"] = serde_json::json!("no time at all");
        assert!(
            !hushed(undated, None, "tern"),
            "nor one whose time can't be read"
        );
        let a_keys_ask = serde_json::json!({
            "at": now.to_string(),
            "from": "osprey",
            "asked": "tern",
            "why": "tern",
        });
        assert!(
            !hushed(a_keys_ask, by_osprey, "tern"),
            "nor what that key asked and was refused, which is no refusal of the name"
        );
    }

    // The same council: only the end of the file is read, so a line
    // pushed out of it by what was kept since hushes no more, and a
    // tail that opens in the middle of a line passes that line over.
    #[test]
    fn a_refused_name_is_hushed_by_a_line_in_the_end_of_the_file_alone() {
        let now = jiff::Timestamp::now();
        let ours = refused_name(None, "tern", (5, now));
        let other = serde_json::json!({
            "at": now.to_string(),
            "from": "osprey",
            "asked": "a".repeat(200),
            "why": "another refusal",
        });
        let others = vec![other; 400];
        let pushed_out = [std::slice::from_ref(&ours), &others[..]].concat();
        let still_in = [&others[..], std::slice::from_ref(&ours)].concat();
        assert!(
            std::fs::metadata(refusals_of(&others).path().join("refused-keys.jsonl"))
                .is_ok_and(|file| file.len() > super::REFUSED_TAIL),
            "the others alone fill more than is read"
        );
        assert_eq!(
            (
                lately(&refusals_of(&pushed_out), None, "tern", now),
                lately(&refusals_of(&still_in), None, "tern", now)
            ),
            (false, true),
            "a line pushed out hushes nothing, and one at the end does past a torn first line"
        );
    }

    /// What the node `told` goes by for the machine that keeps
    /// copies: the name where it dials that machine, and the name
    /// where that machine dials it.
    fn copies_told(told: &super::Node) -> (Option<String>, Option<String>) {
        let told = told.copies();
        (told.named, told.dials_in)
    }

    // The security seat's row on a room (10 December 2026): the
    // machine that keeps copies dials a room, so the room's node is
    // told its name alone, and a node that dials that machine
    // itself takes no second word of it.
    #[test]
    fn a_node_is_told_the_name_of_a_machine_that_keeps_copies_and_dials_it() {
        let node = |words: &[&str]| {
            let line = ["mycelium", "node", "--ssh", "mycelium@192.0.2.7"];
            match Command::try_parse_from([line.as_slice(), words].concat()) {
                Ok(asked) => match asked.action {
                    Some(Action::Node(told)) => Ok(told),
                    _ => panic!("a node's line asks for a node"),
                },
                Err(refused) => Err(refused),
            }
        };
        let told = node(&["--copies-link-in", "tern"]).expect("the word names a machine");
        told.keeper_held().expect("a plain name is held");
        assert_eq!(
            copies_told(&told),
            (None, Some("tern".to_owned())),
            "the name is the one that machine says where it dials this node"
        );
        let both = [
            "--ssh-keeps-copies",
            "kestrel=mycelium@192.0.2.7=/keys/known",
            "--copies-link-in",
            "tern",
        ];
        let told = node(&both).expect("both words are read");
        assert_eq!(
            copies_told(&told),
            (Some("kestrel".to_owned()), None),
            "a node that dials that machine goes by its own dial's word alone"
        );
        let long = "n".repeat(201);
        for name in ["tern.local", "a tern", "", long.as_str()] {
            let told = node(&["--copies-link-in", name]).expect("a name is read as it is given");
            let refused = told
                .keeper_held()
                .expect_err("a name no record is kept under");
            assert!(
                is_asked_wrongly(&refused)
                    && (refused.to_string())
                        .contains("is no name a machine's record is kept under"),
                "{name:?} is a wrong start line, saying why: {refused}"
            );
        }
        let twice = node(&["--copies-link-in", "tern", "--copies-link-in", "tern"]);
        assert_eq!(
            twice.err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::ArgumentConflict),
            "the word is given once"
        );
    }

    // The security seat's rows on the machine that keeps copies (9
    // December 2026): its dial pinned no name, so whoever held a key
    // in its file said whichever name it chose, and a record let go
    // by that name would be another machine's. The word says the
    // name, the node's own to say, ahead of the dial and the file.
    #[test]
    fn a_word_of_copies_names_the_machine_ahead_of_its_dial_and_its_file_of_keys() {
        use mycelium::link::dial::Way;
        let node = |word: &str| {
            let line = ["mycelium", "node", "--ssh", "mycelium@192.0.2.7"];
            Command::try_parse_from([line.as_slice(), &["--ssh-keeps-copies", word]].concat())
        };
        let Ok(Some(Action::Node(told))) =
            node("kestrel=mycelium@192.0.2.7=/keys/known").map(|asked| asked.action)
        else {
            panic!("a name, a destination and a file whole from the root are taken");
        };
        let held: Vec<bool> = (told.dials().into_iter())
            .filter_map(|way| match way {
                Way::Ssh(ssh) => Some(ssh.held.is_some()),
                Way::Program(_) => None,
            })
            .collect();
        assert_eq!(held, [true], "and the dial it names is the one held");
        for (word, why) in [
            ("mycelium@192.0.2.7=/keys/known", "it says one `=`"),
            ("=mycelium@192.0.2.7=/keys/known", "names no machine"),
            ("kes trel=mycelium@192.0.2.7=/keys/known", "a space"),
            ("kestrel==/keys/known", "names no destination, or no file"),
        ] {
            let Err(refused) = node(word) else {
                panic!("{word} is refused");
            };
            assert_eq!(
                refused.kind(),
                clap::error::ErrorKind::ValueValidation,
                "{word} is the word's own wrong value: {refused}"
            );
            assert!(refused.to_string().contains(why), "{word}: {refused}");
        }
    }

    // Round council-20261209T001848267-000033 (F6, F11): each letter
    // SSH would read as more than a file's name is refused by itself,
    // as the word's own wrong value, and the word is given once.
    #[test]
    fn a_word_of_copies_ssh_would_read_as_more_than_a_name_is_a_wrong_start_line() {
        let node = |words: &[&str]| {
            let dials = ["mycelium", "node", "--ssh", "mycelium@192.0.2.7"];
            Command::try_parse_from([dials.as_slice(), words].concat())
        };
        for (file, why) in [
            ("known", "is not whole from the root"),
            ("", "names no destination, or no file"),
            ("/keys/kn own", "more than a file's name"),
            ("/keys/kn\town", "more than a file's name"),
            ("/keys/%h", "more than a file's name"),
            ("/keys/$HOME", "more than a file's name"),
            ("/keys/a=b", "more than a file's name"),
            ("/keys/\"known\"", "more than a file's name"),
            ("/keys/kn'own", "more than a file's name"),
            ("/keys/kn\\own", "more than a file's name"),
        ] {
            let word = format!("kestrel=mycelium@192.0.2.7={file}");
            let Err(refused) = node(&["--ssh-keeps-copies", word.as_str()]) else {
                panic!("{word} is refused");
            };
            assert_eq!(
                refused.kind(),
                clap::error::ErrorKind::ValueValidation,
                "{word} is the word's own wrong value: {refused}"
            );
            assert!(refused.to_string().contains(why), "{word}: {refused}");
        }
        let word = "kestrel=mycelium@192.0.2.7=/keys/known";
        assert!(
            node(&["--ssh-keeps-copies", word]).is_ok(),
            "a plain name whole from the root is taken"
        );
        let twice = node(&["--ssh-keeps-copies", word, "--ssh-keeps-copies", word]);
        assert_eq!(
            twice.err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::ArgumentConflict),
            "one machine keeps copies, so the word is given once"
        );
    }

    // Round council-20261209T010421702-000035 (F4, F12, F15, F24):
    // what keeps a node from starting on a word of copies is pinned
    // beside the code that says it, where a merge waits for it: the
    // file's bound to the byte, and that any line but a remark or a
    // blank one counts as one that could name a key, a revoked key's
    // among them, since which line answers is SSH's to say.
    #[test]
    fn a_word_of_copies_is_kept_by_a_file_within_its_bound_that_could_name_a_key() {
        use super::KEYS_MOST;
        use std::os::unix::fs::PermissionsExt as _;
        let home = tempfile::tempdir().expect("a folder");
        let file = |name: &str, said: &[u8]| {
            let file = home.path().join(name);
            std::fs::write(&file, said).expect("a file of keys");
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644))
                .expect("its user alone may write it");
            file.display().to_string()
        };
        let kept = |destination: &str, known: &str| {
            let word = format!("kestrel={destination}={known}");
            let line = [
                "mycelium",
                "node",
                "--ssh",
                "mycelium@192.0.2.7",
                "--ssh-keeps-copies",
                word.as_str(),
            ];
            let Ok(Some(Action::Node(node))) =
                Command::try_parse_from(line).map(|asked| asked.action)
            else {
                panic!("{word} is a word of copies");
            };
            node.keeper_held()
        };
        let key = "192.0.2.7 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIA\n";
        let most = usize::try_from(KEYS_MOST).expect("a bound that fits");
        let padded = |bytes: usize| {
            let mut said = key.as_bytes().to_vec();
            said.resize(bytes, b'\n');
            said
        };
        let revoked = b"@revoked * ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIA\n".to_vec();
        for (name, said) in [
            ("one", key.as_bytes().to_vec()),
            ("revoked", revoked),
            ("most", padded(most)),
        ] {
            let held = kept("mycelium@192.0.2.7", &file(name, &said));
            assert!(
                held.is_ok(),
                "{name}: a file within the bound that could name a key keeps the word: {held:?}"
            );
        }
        for (name, said, why) in [
            ("past", padded(most + 1), "it isn't taken"),
            (
                "remarks",
                b"# none yet\n \n".to_vec(),
                "it holds no line that could name a key",
            ),
            ("letters", vec![0xff, 0xfe, b'\n'], "it isn't taken"),
        ] {
            let Err(unkept) = kept("mycelium@192.0.2.7", &file(name, &said)) else {
                panic!("{name}: a node can't keep the word by it");
            };
            assert!(
                !is_asked_wrongly(&unkept) && unkept.to_string().contains(why),
                "{name}: it is the run's failure, saying why: {unkept}"
            );
        }
        let Err(wrong) = kept("mycelium@192.0.2.9", &file("known", key.as_bytes())) else {
            panic!("a word naming no dial of the node's own is refused");
        };
        assert!(is_asked_wrongly(&wrong), "{wrong}");
    }

    // Round council-20261209T052250294-000040 (F8): the bound is held
    // by its number, as the protocol says it, and who may write the
    // file is asked where a merge waits too, so neither a bound that
    // moved nor a plain read in place of the taking passes unseen.
    #[test]
    fn a_word_of_copies_says_its_bound_and_keeps_to_no_file_others_may_write() {
        use std::os::unix::fs::PermissionsExt as _;
        let home = tempfile::tempdir().expect("a folder");
        let unkept = |name: &str, said: &[u8], mode: u32| {
            let file = home.path().join(name);
            std::fs::write(&file, said).expect("a file of keys");
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode))
                .expect("who may write it");
            let word = format!("kestrel=mycelium@192.0.2.7={}", file.display());
            let line = [
                "mycelium",
                "node",
                "--ssh",
                "mycelium@192.0.2.7",
                "--ssh-keeps-copies",
                word.as_str(),
            ];
            let Ok(Some(Action::Node(node))) =
                Command::try_parse_from(line).map(|asked| asked.action)
            else {
                panic!("{word} is a word of copies");
            };
            node.keeper_held()
                .expect_err("a node can't keep the word by it")
        };
        let key = b"192.0.2.7 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIA\n";
        let mut past = key.to_vec();
        past.resize(1_048_577, b'\n');
        for (name, said, mode, why) in [
            ("past", past, 0o644, "it holds more than 1048576 bytes"),
            (
                "shared",
                key.to_vec(),
                0o664,
                "its group or anyone may write it",
            ),
            (
                "open",
                key.to_vec(),
                0o646,
                "its group or anyone may write it",
            ),
        ] {
            let unkept = unkept(name, &said, mode);
            assert!(
                !is_asked_wrongly(&unkept) && unkept.to_string().contains(why),
                "{name}: it is the run's failure, saying why: {unkept}"
            );
        }
    }

    #[test]
    fn a_via_marks_naming_no_via_is_asked_wrongly() {
        let marks = mycelium::made::Via::of("nowhere={}").expect("marks");
        let Err(refused) = demand_given(&[], vec![marks], None, None) else {
            panic!("no --via dials it, so it is refused");
        };
        assert!(is_asked_wrongly(&refused), "{refused}");
    }

    // A lead's row of 10 December 2026: a flow names realms too, each
    // held to a realm's name, so one that opens with a dash is refused
    // there as the command's own is.
    #[test]
    fn a_flow_naming_a_realm_that_opens_with_a_dash_is_asked_wrongly() {
        let named = |realms: &[&str]| realms.iter().map(|realm| (*realm).to_owned()).collect();
        for (to, from) in [(&["-x"][..], &[][..]), (&[][..], &["work", "-x"][..])] {
            let given = super::flows_given(named(to), named(from), Path::new("/nowhere"));
            let Err(refused) = given else {
                panic!("a flow to {to:?} and from {from:?} is refused");
            };
            assert!(is_asked_wrongly(&refused), "{refused}");
            let said = refused.to_string();
            assert!(said.starts_with("\"-x\" is not a realm: "), "{said}");
        }
        let kept = super::flows_given(named(&["a-b"]), named(&[]), Path::new("/nowhere"));
        assert!(kept.is_ok(), "a dash further in is a realm's still");
    }

    #[test]
    fn only_a_refusal_made_as_asked_wrongly_ends_as_one() {
        assert!(is_asked_wrongly(&asked_wrongly_by("say which realm")));
        // The same kind made anywhere else is the work's failure, ending 1.
        let plain = io::Error::new(io::ErrorKind::InvalidInput, "say which realm");
        assert!(!is_asked_wrongly(&plain));
        assert!(!is_asked_wrongly(&io::Error::other("gone")));
    }

    #[test]
    fn the_journal_marks_every_line_and_ends_each() {
        assert_eq!(journal_marked("one\ntwo"), "<3>one\n<3>two\n");
    }

    /// Runs [`run_where_taken`] over `work`, each asking answered by the
    /// next of `goes`, and answers its code, the needs each asking
    /// carried and what it said.
    fn taken(work: Work, goes: &[Went]) -> (u8, Vec<Vec<Need>>, Vec<String>) {
        let (mut asked, mut said, mut goes) = (Vec::new(), Vec::new(), goes.iter());
        let ask = |work: &Work| {
            asked.push(work.needs.clone());
            goes.next()
                .cloned()
                .ok_or_else(|| io::Error::other("asked once more than it should"))
        };
        let code = run_where_taken(work, ask, |line| said.push(line)).expect("it ends");
        (code, asked, said)
    }

    fn ended(machine: &str, code: u8) -> Went {
        Went::Ended {
            machine: machine.to_owned(),
            code,
        }
    }

    fn working(needs: &[&str]) -> Work {
        Work {
            needs: needs
                .iter()
                .map(|said| need(said).expect("a need"))
                .collect(),
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        }
    }

    #[test]
    fn a_run_naming_cores_that_a_machine_turned_away_is_asked_of_another() {
        let (code, asked, said) = taken(
            working(&["cores=12"]),
            &[ended("tern", 75), ended("osprey", 3)],
        );
        assert_eq!(code, 3, "it ends as the run the second machine took ended");
        let twelve = need("cores=12").expect("a need");
        assert_eq!(
            asked,
            [
                vec![twelve.clone()],
                vec![twelve, Need::Other("tern".to_owned())]
            ],
            "asked again needing another machine than the one that turned it away"
        );
        assert_eq!(
            said,
            ["tern turned the run away; asking for another machine"]
        );
        // The next machine couldn't run it at all: it ends as that one
        // ended, and what each said is already on its asker's screen.
        let (code, asked, said) = taken(
            working(&["cores=12"]),
            &[ended("tern", 75), ended("osprey", 255)],
        );
        assert_eq!((code, asked.len(), said.len()), (255, 2, 1));
    }

    #[test]
    fn a_run_asked_again_keeps_every_need_it_had_and_each_machine_passed() {
        let needs = |said: &[&str]| working(said).needs;
        let (code, asked, _) = taken(
            working(&["other=wren", "cores=12"]),
            &[ended("tern", 75), ended("skiff", 75), ended("osprey", 0)],
        );
        assert_eq!(code, 0);
        assert_eq!(
            asked,
            [
                needs(&["other=wren", "cores=12"]),
                needs(&["other=wren", "cores=12", "other=tern"]),
                needs(&["other=wren", "cores=12", "other=tern", "other=skiff"]),
            ],
            "each asking passes every machine that turned it away, beside what its \
             asker said, and never the last one alone"
        );
        // A machine it would only rather have is no machine named.
        let rather = Work {
            prefers: vec![need("machine=tern").expect("a need")],
            ..working(&["cores=12"])
        };
        let (code, asked, _) = taken(rather, &[ended("tern", 75), ended("osprey", 0)]);
        assert_eq!((code, asked.len()), (0, 2));
    }

    #[test]
    fn a_run_that_only_prefers_cores_is_asked_once() {
        // Preferred, cores only rank: it may have been sent where none
        // were said free, and asked again it would run on every machine.
        let preferring = Work {
            prefers: vec![need("cores=12").expect("a need")],
            ..working(&[])
        };
        let (code, asked, said) = taken(preferring, &[ended("tern", 75)]);
        assert_eq!((code, asked.len(), said.len()), (75, 1, 0));
    }

    #[test]
    fn other_is_a_need_naming_the_machine_to_pass_over() {
        assert_eq!(need("other=tern"), Ok(Need::Other("tern".to_owned())));
        assert!(
            need("other=").is_err_and(|why| why.contains("a machine to pass over")),
            "no name passes over no machine, so it is no need"
        );
    }

    // KP0L6A dab810d6: a first asking the node refused ended 255
    // whatever the reason, so a run sent nowhere only because every
    // machine's cores were taken read as one that could never run.
    #[test]
    fn a_first_refusal_for_cores_taken_now_ends_75_and_any_other_255() {
        let nowhere = "nowhere: osprey lacks 12 cores free";
        let taken_now = format!("{}{nowhere}", mycelium::node::CORES_TAKEN_NOW);
        for needs in [&["cores=12"][..], &["cores=12", "machine=osprey"]] {
            let (code, asked, said) = taken(working(needs), &[Went::Refused(taken_now.clone())]);
            assert_eq!(
                (code, asked.len()),
                (75, 1),
                "its asker may ask again later, and nothing asks again here: {needs:?}"
            );
            assert_eq!(
                said,
                std::slice::from_ref(&taken_now),
                "in the node's words, whole"
            );
        }
        let (code, _, said) = taken(working(&["cores=12"]), &[Went::Refused(nowhere.to_owned())]);
        assert_eq!(
            (code, said),
            (255, vec![nowhere.to_owned()]),
            "a node from before the words refuses without them, and it ends as before"
        );
        let further_in = format!("osprey says: {taken_now}");
        let (code, ..) = taken(working(&["cores=12"]), &[Went::Refused(further_in)]);
        assert_eq!(
            code, 255,
            "the words are read where a refusal opens, never further in"
        );
    }

    #[test]
    fn a_run_every_machine_turned_away_ends_75_naming_each() {
        let refused = Went::Refused("no machine takes it: osprey lacks 12 cores free".to_owned());
        let (code, asked, said) = taken(
            working(&["cores=12"]),
            &[ended("tern", 75), ended("skiff", 75), refused.clone()],
        );
        assert_eq!(
            (code, asked.len()),
            (75, 3),
            "its asker reads the same code a machine's queue gave: try again later"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some(
                "turned away by tern, skiff; asked again, the node answered: no machine \
                 takes it: osprey lacks 12 cores free"
            ),
            "each machine that turned it away, and the node's own words for the rest, \
             which may be of no machine at all"
        );
        let (code, asked, said) = taken(working(&["cores=12"]), &[refused]);
        assert_eq!((code, asked.len()), (255, 1));
        assert_eq!(
            said,
            ["no machine takes it: osprey lacks 12 cores free"],
            "a run no machine was ever sent couldn't run, as before, for the node's reason"
        );
        // A node that sent it back where it was turned away, as one too
        // old to read `other` would, is not asked a third time.
        let (code, asked, said) = taken(
            working(&["cores=12"]),
            &[ended("tern", 75), ended("tern", 75)],
        );
        assert_eq!((code, asked.len()), (75, 2));
        assert_eq!(
            said.last().map(String::as_str),
            Some("turned away by tern, and the node sent it to tern again")
        );
        // Second round of our council (5 December): the repeat pinned was
        // the last machine's alone, so a guard on the last would pass.
        let (code, asked, said) = taken(
            working(&["cores=12"]),
            &[ended("tern", 75), ended("skiff", 75), ended("tern", 75)],
        );
        assert_eq!((code, asked.len()), (75, 3));
        assert_eq!(
            said.last().map(String::as_str),
            Some("turned away by tern, skiff, and the node sent it to tern again"),
            "any machine that turned it away ends it, not only the last"
        );
    }

    // Second round of our council on asking again (5 December): an
    // asking again the node never answered, as while it restarts, ended
    // the run 1 with the bare error, losing the 75 a machine had given
    // it and saying nothing of that machine.
    #[test]
    fn a_run_turned_away_whose_next_asking_goes_unanswered_still_ends_75() {
        let unanswered = || Went::Unanswered {
            kind: io::ErrorKind::ConnectionRefused,
            why: "no node answers at work.sock".to_owned(),
        };
        let mut goes = vec![Ok(ended("tern", 75)), Ok(unanswered())].into_iter();
        let mut said = Vec::new();
        let code = run_where_taken(
            working(&["cores=12"]),
            |_: &Work| goes.next().expect("asked twice and no more"),
            |line| said.push(line),
        )
        .expect("a machine turned it away, so it ends as turned away");
        assert_eq!(code, 75, "its asker reads what the machine's queue gave");
        assert_eq!(
            said.last().map(String::as_str),
            Some(
                "turned away by tern; asked again, the node didn't answer: no node answers \
                 at work.sock"
            ),
            "the machine that turned it away, and why nothing came of asking again"
        );
        let first = run_where_taken(working(&["cores=12"]), |_: &Work| Ok(unanswered()), |_| {});
        assert_eq!(
            first.map_err(|error| (error.kind(), error.to_string())),
            Err((
                io::ErrorKind::ConnectionRefused,
                "no node answers at work.sock".to_owned()
            )),
            "an asking no machine came before fails as any command its node doesn't answer"
        );
        // Third round (5 December): every failure of an asking again read
        // as the node not answering, so a run the next machine had taken
        // and whose reader then left, as `| head` does, ended 75.
        let mut goes = vec![
            Ok(ended("tern", 75)),
            Err(io::Error::from(io::ErrorKind::BrokenPipe)),
        ]
        .into_iter();
        let broke = run_where_taken(
            working(&["cores=12"]),
            |_: &Work| goes.next().expect("asked twice and no more"),
            |_| {},
        );
        assert_eq!(
            broke.map_err(|error| error.kind()),
            Err(io::ErrorKind::BrokenPipe),
            "a failure once the node was asked may be of a run a machine has, so it \
             fails as it did and never reads as turned away"
        );
    }

    #[test]
    fn an_asking_no_node_could_be_sent_is_said_unanswered() {
        use super::run_once;
        use mycelium::wire::Run;

        let nowhere = Path::new("/no-such-folder/of-mycelium/node.sock");
        let run = Run {
            work: working(&["cores=12"]),
            folder: None,
            command: vec!["true".to_owned()],
            by: None,
            from: None,
            asked_by: None,
            quest: None,
            proven: false,
            made: false,
            made_alike: false,
            act: None,
        };
        let went = run_once(nowhere, &run).expect("no node to ask is no failure of a run");
        let Went::Unanswered { kind, why } = went else {
            panic!("{went:?} has a machine or a refusal, with no node asked");
        };
        assert_eq!(kind, io::ErrorKind::NotFound, "{why}");
        assert!(
            why.starts_with("no node answers at /no-such-folder/of-mycelium/node.sock"),
            "{why}"
        );
    }

    #[test]
    fn a_run_is_asked_once_where_nothing_sent_it_to_free_cores() {
        for (needs, went, ends) in [
            (&["system=linux"][..], ended("tern", 75), 75),
            (&["cores=12", "machine=tern"][..], ended("tern", 75), 75),
            (&["cores=12"][..], ended("tern", 1), 1),
            (&["cores=12"][..], ended("tern", 255), 255),
        ] {
            let (code, asked, said) = taken(working(needs), &[went]);
            assert_eq!(
                (code, asked.len(), said.len()),
                (ends, 1, 0),
                "{needs:?}: a run that names no cores, or its own machine, or that ended \
                 any other way, ends as it ended"
            );
        }
    }

    #[test]
    fn the_cloud_is_a_need_with_no_value() {
        assert_eq!(need("cloud"), Ok(Need::Cloud));
        assert_eq!(need("reach=basin"), Ok(Need::Reach("basin".to_owned())));
        assert!(
            need("clouds").is_err_and(|why| why.contains("cloud, machine")),
            "a word that isn't one names those that are"
        );
    }

    #[test]
    fn cores_are_a_need_said_as_a_count() {
        let twelve = std::num::NonZeroU32::new(12).expect("more than none");
        assert_eq!(need("cores=12"), Ok(Need::Cores(twelve)));
        for said in [
            "cores=0",
            "cores=-1",
            "cores=1.5",
            "cores=many",
            "cores=",
            "cores",
            "cores=+12",
            "cores= 12",
            "cores=12 ",
            "cores=4294967296",
        ] {
            assert!(
                need(said).is_err_and(|why| why.contains("cores=12")),
                "{said} names no count of cores, and is told how one is said"
            );
        }
        assert!(
            need("clouds").is_err_and(|why| why.contains("cores")),
            "a word that isn't a need names cores among those that are"
        );
    }

    #[test]
    fn memory_is_a_need_said_in_whole_gib() {
        let sixty_four = std::num::NonZeroU32::new(64).expect("more than none");
        assert_eq!(need("memory=64"), Ok(Need::Memory(sixty_four)));
        for said in [
            "memory=0",
            "memory=-1",
            "memory=1.5",
            "memory=64G",
            "memory=",
            "memory",
            "memory=+64",
            "memory= 64",
            "memory=64 ",
            "memory=4294967296",
        ] {
            assert!(
                need(said).is_err_and(|why| why.contains("memory=64")),
                "{said} names no GiB of memory, and is told how they are said"
            );
        }
        assert!(
            need("clouds").is_err_and(|why| why.contains("memory")),
            "a word that isn't a need names memory among those that are"
        );
    }

    /// Work needing `gib` GiB of memory free and nothing else.
    fn holding(gib: u32) -> Work {
        let asked = std::num::NonZeroU32::new(gib).expect("more than none");
        Work {
            needs: vec![Need::Memory(asked)],
            ..working(&[])
        }
    }

    // A run naming memory is sent where it is free, as one naming cores
    // is, so its machine's queue turning it away says the same of it.
    #[test]
    fn a_run_naming_memory_that_a_machine_turned_away_is_asked_of_another() {
        let (code, asked, said) = taken(holding(64), &[ended("tern", 75), ended("osprey", 3)]);
        assert_eq!(code, 3, "it ends as the run the second machine took ended");
        let needed = holding(64).needs;
        assert_eq!(
            asked,
            [
                needed.clone(),
                [needed, vec![Need::Other("tern".to_owned())]].concat()
            ],
            "asked again needing another machine than the one that turned it away"
        );
        assert_eq!(
            said,
            ["tern turned the run away; asking for another machine"]
        );
    }

    #[test]
    fn a_first_refusal_for_memory_held_now_ends_75() {
        let nowhere = "nowhere: osprey lacks 64 GiB of memory free";
        let held_now = format!("{}{nowhere}", mycelium::node::MEMORY_HELD_NOW);
        let (code, asked, said) = taken(holding(64), &[Went::Refused(held_now.clone())]);
        assert_eq!(
            (code, asked.len()),
            (75, 1),
            "its asker may ask again later, and nothing asks again here"
        );
        assert_eq!(
            said,
            std::slice::from_ref(&held_now),
            "in the node's words, whole"
        );
        let further_in = format!("osprey says: {held_now}");
        let (code, ..) = taken(holding(64), &[Went::Refused(further_in)]);
        assert_eq!(
            code, 255,
            "the words are read where a refusal opens, never further in"
        );
    }

    #[test]
    fn a_held_program_starts_within_its_fence_outside_the_login_shell() {
        let fence = ["pi-fence", "--kind", "strict", "--"].map(str::to_owned);
        let through = held_through(&fence, true, "harbour", None);
        assert_eq!(
            through[..fence.len()],
            fence,
            "the launcher first, so the profile runs inside it: {through:?}"
        );
        assert_eq!(
            through[fence.len()..],
            mycelium::hold::start::login_shell("harbour", None),
            "then the login shell, as without one"
        );
        assert_eq!(
            held_through(&fence, false, "harbour", None),
            fence,
            "a hold with no login shell runs within it alone"
        );
        assert!(
            held_through(&[], false, "harbour", None).is_empty(),
            "a terminal's hold, as ever, within nothing"
        );
    }

    #[test]
    fn a_launcher_is_given_as_a_json_list_naming_a_program() {
        let said = within(r#"["pi-fence","--kind","strict","--"]"#).expect("a launcher");
        assert_eq!(said.0, ["pi-fence", "--kind", "strict", "--"]);
        for refused in ["[]", r#"[""]"#, "pi-fence --kind strict", r#"{"runs":[]}"#] {
            assert!(within(refused).is_err(), "{refused} names no launcher");
        }
    }

    #[test]
    fn a_terminal_is_as_wide_as_columns_says_then_as_it_says_then_eighty() {
        for (columns, said, wide) in [
            (Some("60"), Some(120), 60),
            (None, Some(120), 120),
            (Some("wide"), Some(90), 90),
            (Some("0"), Some(0), 80),
            (None, None, 80),
            (Some("0"), Some(120), 120),
            (None, Some(0), 80),
            (Some(" 60 "), Some(120), 60),
            (Some("200"), None, 200),
            (Some("60"), Some(0), 60),
        ] {
            assert_eq!(
                width(true, columns, said),
                wide,
                "COLUMNS {columns:?}, the terminal saying {said:?}"
            );
        }
    }

    #[test]
    fn a_terminal_is_drawn_no_wider_than_it_is() {
        for (columns, said, wide) in [
            (Some("200"), Some(120), 120),
            (Some("65535"), Some(120), 120),
        ] {
            assert_eq!(
                width(true, columns, said),
                wide,
                "COLUMNS {columns:?}, the terminal saying {said:?}"
            );
        }
    }

    #[test]
    fn columns_past_what_a_terminal_could_say_is_ignored() {
        for columns in ["65536", "99999999999", "18446744073709551615"] {
            assert_eq!(
                width(true, Some(columns), None),
                80,
                "COLUMNS {columns:?}, the terminal saying nothing"
            );
        }
    }

    #[test]
    fn into_a_pipe_columns_is_not_read() {
        assert_eq!(width(false, Some("60"), Some(120)), mycelium::swarm::WHOLE);
    }

    #[test]
    fn a_message_is_read_from_input_so_its_words_sit_in_no_command_line() {
        let said = |text: &str, input: &[u8]| {
            said_text(text.to_owned(), input).map_err(|error| error.kind())
        };
        assert_eq!(
            said("merged", b"never read"),
            Ok("merged".to_owned()),
            "words given are said as they are, and input isn't read"
        );
        assert_eq!(
            said("-", b"merged, at last\n"),
            Ok("merged, at last".to_owned()),
            "`-` reads them from input, its last line's end left off"
        );
        assert_eq!(
            said("-", b"two\nlines\r\n"),
            Ok("two\nlines".to_owned()),
            "a line's end of either kind"
        );
        assert_eq!(
            said("-", b"merged \n\n"),
            Ok("merged \n".to_owned()),
            "and only its last, so a blank line or a space meant stays"
        );
        for (text, input, why) in [
            ("-", &b"\n"[..], "nothing read is nothing said"),
            ("", &b""[..], "nor are words given empty"),
        ] {
            assert_eq!(said(text, input), Err(io::ErrorKind::InvalidInput), "{why}");
        }
        let refusal = |text: &str, input: &[u8]| {
            is_asked_wrongly(&said_text(text.to_owned(), input).expect_err("refused"))
        };
        assert!(refusal("", b""), "words given empty are asked wrongly");
        assert!(
            !refusal("-", b"\n"),
            "what input holds is the input's failure"
        );
        let most = "a".repeat(SAID_MOST);
        assert_eq!(
            said("-", format!("{most}\r\n").as_bytes()).map(|text| text.len()),
            Ok(SAID_MOST),
            "as much as a message may hold is said, its line's end aside"
        );
        assert_eq!(
            said("-", format!("{most}a").as_bytes()),
            Err(io::ErrorKind::InvalidInput),
            "and no more"
        );
        assert_eq!(
            said("-", "é".repeat(SAID_MOST).as_bytes()),
            Err(io::ErrorKind::InvalidInput),
            "too much is too much, though cut within a letter"
        );
        assert_eq!(
            said("-", b"\xff\xfe"),
            Err(io::ErrorKind::InvalidData),
            "words that aren't UTF-8 aren't said"
        );
    }

    #[test]
    fn a_send_naming_no_words_reads_no_input_unasked() {
        let parsed =
            Command::try_parse_from(["mycelium", "send", "--from", "HARBOR", "peer.kelp01"]);
        assert!(
            parsed.is_err(),
            "its words are named, or `-` asks for input, so an open input never holds it"
        );
    }

    // The mesh shows a session `@KELP01` and `#quest/4uhc5q`, and those
    // are what it types back: each names the group the node writes
    // `peer.kelp01` and `quest.4uhc5q`, as does an address in the case
    // the mesh shows it. A word that is no group's name either way is
    // refused as it was.
    #[test]
    fn a_group_said_as_the_mesh_writes_it_is_the_one_the_node_names() {
        let asked = |words: &[&str]| {
            Command::try_parse_from([["mycelium"].as_slice(), words].concat())
                .map(|parsed| match parsed.action {
                    Some(Action::Send(sending)) => sending
                        .groups
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>(),
                    Some(Action::Messages { groups, .. } | Action::Watch { groups, .. }) => {
                        vec![groups.to_string()]
                    }
                    _ => panic!("{words:?} names no group"),
                })
                .map_err(|error| error.kind())
        };
        let send = ["send", "--from", "HARBOR", "--text", "merged"];
        for (said, named) in [
            ("@KELP01", "peer.kelp01"),
            ("peer.KELP01", "peer.kelp01"),
            ("#quest/4UHC5Q", "quest.4uhc5q"),
            ("#harness", "harness"),
            ("quest.4uhc5q", "quest.4uhc5q"),
        ] {
            assert_eq!(
                asked(&[send.as_slice(), &[said]].concat()),
                Ok(vec![named.to_owned()]),
                "send to {said}"
            );
            for hears in ["messages", "watch"] {
                assert_eq!(
                    asked(&[hears, said]),
                    Ok(vec![named.to_owned()]),
                    "{hears} of {said}"
                );
            }
        }
        for hears in ["messages", "watch"] {
            for (said, named) in [("#quest/*", "quest.*"), ("#QUEST/>", "quest.>"), (">", ">")] {
                assert_eq!(
                    asked(&[hears, said]),
                    Ok(vec![named.to_owned()]),
                    "{hears} of the pattern {said}"
                );
            }
            for said in ["@", "#", "@kelp 01", "quest..4uhc5q"] {
                assert_eq!(
                    asked(&[hears, said]),
                    Err(clap::error::ErrorKind::ValueValidation),
                    "{hears} of {said:?}, which names no group"
                );
            }
        }
        assert_eq!(
            asked(&[send.as_slice(), &["#quest/*"]].concat()),
            Err(clap::error::ErrorKind::ValueValidation),
            "a message goes to groups, never to a pattern of them"
        );
    }

    // A share takes the writing back only when asked by name, so the
    // name is a flag of its own: it can't be said with `--write`, which
    // gives the writing, nor with no machine to take it from.
    #[test]
    fn a_share_asks_to_read_of_one_machine_and_never_with_write() {
        use clap::error::ErrorKind;
        let asked = |words: &[&str]| {
            let share = ["mycelium", "share", "QEST-20261112-HARBOR"];
            Command::try_parse_from([share.as_slice(), words].concat())
                .map(|parsed| matches!(parsed.action, Some(Action::Share(_))))
                .map_err(|error| error.kind())
        };
        assert_eq!(asked(&["--to", "tern", "--wait", "--read"]), Ok(true));
        assert_eq!(
            asked(&["--to", "tern", "--wait", "--read", "--write"]),
            Err(ErrorKind::ArgumentConflict),
            "to read and to write are asked apart"
        );
        assert_eq!(
            asked(&["--read"]),
            Err(ErrorKind::MissingRequiredArgument),
            "and to read is asked of a machine"
        );
    }

    // A reader's attachments are given by name, and only to a machine
    // left to read: never with the writing, which sends them anyway,
    // nor by a share that says nothing of what the machine may do.
    #[test]
    fn a_share_gives_the_attachments_only_to_a_machine_left_to_read() {
        use clap::error::ErrorKind;
        let asked = |words: &[&str]| {
            let share = ["mycelium", "share", "QEST-20261112-HARBOR"];
            let to = ["--to", "tern", "--wait"];
            Command::try_parse_from([share.as_slice(), to.as_slice(), words].concat())
                .map(|parsed| matches!(parsed.action, Some(Action::Share(_))))
                .map_err(|error| error.kind())
        };
        assert_eq!(asked(&["--read", "--attachments"]), Ok(true));
        assert_eq!(
            asked(&["--attachments"]),
            Err(ErrorKind::MissingRequiredArgument),
            "the attachments are given with --read"
        );
        assert_eq!(
            asked(&["--write", "--attachments"]),
            Err(ErrorKind::ArgumentConflict),
            "and never with the writing"
        );
    }

    #[test]
    fn a_send_proposes_only_in_answer_to_something() {
        let asked = "1793046604647-KESTRL-7-1";
        let parsed = |words: &[&str]| {
            let send = ["mycelium", "send", "--from", "HARBOR", "--text", "yes"];
            Command::try_parse_from([send.as_slice(), words].concat())
                .map(|parsed| match parsed.action {
                    Some(Action::Send(sending)) => {
                        let (draft, _) = sending.drafted();
                        (draft.re, draft.realm, draft.proposes)
                    }
                    _ => panic!("{words:?} is no send"),
                })
                .map_err(|error| error.kind())
        };
        assert_eq!(
            parsed(&["--re", asked, "--proposes", "peer.kelp01"]),
            Ok((Some(asked.to_owned()), None, true)),
            "a proposal names what it answers"
        );
        assert_eq!(
            parsed(&["--re", asked, "peer.kelp01"]),
            Ok((Some(asked.to_owned()), None, false)),
            "an answer proposes nothing unasked"
        );
        assert_eq!(
            parsed(&["--re", asked, "--to-realm", "lent", "peer.kelp01"]),
            Ok((Some(asked.to_owned()), Some("lent".to_owned()), false)),
            "an answer for another realm keeps what it answers apart from where it goes"
        );
        assert_eq!(
            parsed(&["--proposes", "peer.kelp01"]),
            Err(clap::error::ErrorKind::MissingRequiredArgument),
            "a proposal answering nothing is refused"
        );
        let crossing = [
            "--re",
            asked,
            "--proposes",
            "--to-realm",
            "lent",
            "peer.kelp01",
        ];
        assert_eq!(
            parsed(&crossing),
            Err(clap::error::ErrorKind::ArgumentConflict),
            "a crossing strips what a proposal proposes, so none crosses"
        );
    }

    // A node older than `proposes` reads a send without it and keeps it
    // as a plain answer, which closes its ask, so the send fails saying
    // so rather than reading as a proposal kept.
    #[test]
    fn a_proposal_a_node_kept_as_a_plain_answer_fails_its_send() {
        use mycelium::wire::{Answer, Response};
        let sent = |rest: serde_json::Map<String, serde_json::Value>| {
            Answer::Ok(Response::Sent(Box::new(mycelium::record::Message {
                id: "1793046604647-HARBOR-7-2".to_owned(),
                at: "2026-11-30T19:00:00Z".to_owned(),
                from: "HARBOR".to_owned(),
                groups: vec![Group::new("peer.kelp01").expect("a valid group")],
                intent: None,
                text: "yes".to_owned(),
                re: Some("1793046604647-KESTRL-7-1".to_owned()),
                supersedes: None,
                from_realm: None,
                for_realm: None,
                ends_hold: false,
                pid: None,
                hosted: false,
                invite: None,
                rest,
            })))
        };
        let mut proposed = serde_json::Map::new();
        proposed.insert("proposes".to_owned(), serde_json::Value::Bool(true));

        let kept = kept_as_asked(true, &sent(proposed));
        let answered = kept_as_asked(false, &sent(serde_json::Map::new()));
        let lost = kept_as_asked(true, &sent(serde_json::Map::new()));
        let refused = kept_as_asked(true, &Answer::Err("no".to_owned()));

        assert!(kept.is_ok(), "a proposal kept as one: {kept:?}");
        assert!(
            answered.is_ok(),
            "an answer proposing nothing: {answered:?}"
        );
        assert!(
            lost.as_ref()
                .map_err(ToString::to_string)
                .is_err_and(|why| why.contains("plain answer")
                    && why.contains("closed")
                    && why.contains("don't send it again")
                    && !why.contains("supersede")),
            "a proposal kept as a plain answer fails, saying it went and closed its ask, \
             with nothing to undo it: {lost:?}"
        );
        assert!(
            refused.is_ok(),
            "a refusal is said as the node says it: {refused:?}"
        );
    }

    // A bare `orchestrates` once forgot what the session claimed, so a
    // person reading it lost the claim; it reads now, and forgets only
    // with `--forget`.
    #[test]
    fn a_bare_orchestrates_reads_and_only_forget_forgets() {
        let asked = |words: &[&str]| match Command::try_parse_from(
            [["mycelium", "orchestrates"].as_slice(), words].concat(),
        )
        .map(|asked| asked.action)
        {
            Ok(Some(Action::Orchestrates {
                heads,
                quests,
                forget,
                free,
            })) => Ok(orchestrates(heads, quests, forget, free)),
            Ok(_) => panic!("{words:?} is no orchestrates"),
            Err(error) => Err(error.kind()),
        };
        assert_eq!(asked(&[]), Ok(Request::Orchestrating), "bare, it reads");
        assert_eq!(
            asked(&["--forget"]),
            Ok(Request::Orchestrates {
                heads: None,
                quests: Vec::new()
            }),
            "--forget forgets"
        );
        assert_eq!(
            asked(&["--heads", "QEST-20261007-WCJQSG", "QEST-20261108-OSPHT4"]),
            Ok(Request::Orchestrates {
                heads: Some("QEST-20261007-WCJQSG".to_owned()),
                quests: vec!["QEST-20261108-OSPHT4".to_owned()]
            }),
            "and naming quests claims them"
        );
        assert_eq!(
            asked(&["--free", "QEST-20261108-OSPHT4"]),
            Ok(Request::Free {
                quest: "QEST-20261108-OSPHT4".to_owned()
            }),
            "--free frees"
        );
        assert_eq!(
            asked(&["--forget", "QEST-20261108-OSPHT4"]),
            Err(clap::error::ErrorKind::ArgumentConflict),
            "forgetting and claiming at once is refused"
        );
    }

    /// A reader that has gone, as `| head` is once it has read enough.
    struct Gone;

    impl io::Write for Gone {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_its_reader_left_keeps_the_broken_pipe() {
        // Past stdout's line buffer, as a realm's sessions are, the pipe
        // breaks inside the JSON rather than at its newline.
        let long = serde_json::json!({ "sessions": "s".repeat(4096) });
        for wrote in [
            write_line(&mut Gone, &long),
            write_line(&mut io::LineWriter::new(Gone), &long),
        ] {
            assert_eq!(
                wrote.map_err(|error| error.kind()),
                Err(io::ErrorKind::BrokenPipe),
                "a broken pipe, not an error of its own, or `| head` reads as a failure"
            );
        }
    }

    #[test]
    fn a_kit_is_taken_only_as_a_whole_path_a_path_list_can_hold() {
        assert_eq!(
            kit("/nix/store/kit"),
            Ok("/nix/store/kit".into()),
            "a whole path is taken"
        );
        assert!(
            kit("kit").is_err_and(|why| why.contains("not a whole path")),
            "a relative one would name another folder in each session's own"
        );
        assert!(
            kit("/nix/store/a:b").is_err_and(|why| why.contains("colon")),
            "a colon would split it in two on the path"
        );
        let node = |kit: &str| Command::try_parse_from(["mycelium", "node", "--kit", kit]);
        let holder = |kit: &str| {
            Command::try_parse_from([
                "mycelium", "holder", "--id", "f00d", "--folder", "/", "--login", "--kit", kit,
                "--", "pi",
            ])
        };
        for (said, given) in [("node", node("kit")), ("holder", holder("kit"))] {
            assert_eq!(
                given.err().map(|error| error.kind()),
                Some(clap::error::ErrorKind::ValueValidation),
                "the {said}'s --kit is read as a whole path"
            );
        }
        assert!(
            node("/nix/store/kit").is_ok(),
            "the node takes a whole path"
        );
        assert!(
            holder("/nix/store/kit").is_ok(),
            "the holder takes a whole path"
        );
    }

    // HBZALA's rulings (ccb5e827, a0bb7772): a worker socket says what
    // its machine's cells want, takes what a reader found and says a
    // lane its tray only where the node's own start line says so,
    // which is where a room's image writes it and no lane can. The
    // one word is named for all it opens, and its older name, which
    // named the cover alone, opens nothing.
    #[test]
    fn a_node_opens_what_cells_sense_to_workers_only_where_its_start_line_says_so() {
        let node = |words: &[&str]| {
            Command::try_parse_from([["mycelium", "node"].as_slice(), words].concat())
        };
        assert_eq!(
            node(&["--worker-senses"]).err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "a node with no worker socket has none to say it on"
        );
        let served = [
            "--worker-socket",
            "/run/work/socket",
            "--worker-uid",
            "1001",
        ];
        assert!(
            node(&[served.as_slice(), &["--worker-senses"]].concat()).is_ok(),
            "one that serves workers may be started to"
        );
        assert_eq!(
            node(&[served.as_slice(), &["--worker-says-wanted"]].concat())
                .err()
                .map(|error| error.kind()),
            Some(clap::error::ErrorKind::UnknownArgument),
            "the name that said the cover alone is no word of a node's"
        );
        let says = |started_to| {
            super::worker_given(Some("/run/work/socket".into()), Some(1001), started_to)
                .map(|worker| worker.senses)
        };
        assert_eq!(says(false), Some(false), "a start line without says none");
        assert_eq!(says(true), Some(true), "and one with does");
    }

    // A person's machine whose shell brings his sessions back itself
    // can't yet give a window to one its node began, so its node is
    // started to begin none after a boot until that shell's press
    // reaches such a session. The word is a flag a unit may say in
    // its environment, and its help says what stays as it was.
    #[test]
    fn a_node_is_told_to_begin_no_session_again_after_a_boot() {
        let told = |words: &[&str]| {
            Command::try_parse_from([["mycelium", "node"].as_slice(), words].concat())
                .map(|asked| matches!(asked.action, Some(Action::Node(_))))
                .map_err(|refused| refused.to_string())
        };
        assert_eq!(
            told(&["--boot-begins-none"]),
            Ok(true),
            "a node takes the word"
        );
        let node = Command::command();
        let node = node.find_subcommand("node").expect("the node's command");
        let flag = node
            .get_arguments()
            .find(|flag| flag.get_id() == "boot_begins_none");
        let help = flag.and_then(|flag| flag.get_long_help().or_else(|| flag.get_help()));
        let help = help.map(ToString::to_string).unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            "MYCELIUM_BOOT_BEGINS_NONE",
            "kept and told as ever",
            "No room takes it",
        ] {
            assert!(help.contains(said), "the flag's help says {said}: {help:?}");
        }
    }

    #[test]
    fn a_node_is_told_of_the_queue_s_record_another_account_keeps() {
        let told = |words: &[&str]| match Command::try_parse_from(
            [["mycelium", "node"].as_slice(), words].concat(),
        )
        .map(|asked| asked.action)
        {
            Ok(Some(Action::Node(node))) => node.queue_record().map_err(|why| why.to_string()),
            Ok(_) => panic!("{words:?} is no node"),
            Err(error) => panic!("{words:?} is no node: {error}"),
        };
        assert_eq!(
            told(&["--queue-record", "/run/queue/queue.json"]),
            Ok(Some(std::path::PathBuf::from("/run/queue/queue.json"))),
            "a node is told of the record by its file"
        );
        assert_eq!(
            told(&["--queue-record", ""]),
            Ok(None),
            "a unit naming no file tells it of none"
        );
        assert_eq!(told(&[]), Ok(None), "and untold, it is told of none");
        // Read from wherever the node was started, such a file is never
        // there, and its room would take none with nothing said at start.
        for part in ["queue.json", "./jobs/queue.json", " "] {
            let refused = told(&["--queue-record", part]).expect_err("a part of a name");
            assert!(
                refused.contains("whole from the root") && refused.contains(part),
                "a file not named whole from the root is refused by name: {refused}"
            );
        }
    }

    // A unit names the folder a room's sessions read stops from; a
    // folder named in part would be found from wherever the node was
    // started, and a stop kept there holds nobody.
    #[test]
    fn a_node_is_told_of_the_folder_it_keeps_the_records_of_stops_in() {
        let told = |words: &[&str]| match Command::try_parse_from(
            [["mycelium", "node"].as_slice(), words].concat(),
        )
        .map(|asked| asked.action)
        {
            Ok(Some(Action::Node(node))) => node.stops().map_err(|why| why.to_string()),
            Ok(_) => panic!("{words:?} is no node"),
            Err(error) => panic!("{words:?} is no node: {error}"),
        };
        assert_eq!(
            told(&["--stops", "/var/lib/stops"]),
            Ok(Some(std::path::PathBuf::from("/var/lib/stops"))),
            "a node is told of the folder by its name"
        );
        assert_eq!(
            told(&["--stops", ""]),
            Ok(None),
            "a unit naming no folder tells it of none"
        );
        assert_eq!(told(&[]), Ok(None), "and untold, it is told of none");
        for part in ["stops", "./state/stops", " "] {
            let refused = told(&["--stops", part]).expect_err("a part of a name");
            assert!(
                refused.contains("whole from the root") && refused.contains(part),
                "a folder not named whole from the root is refused by name: {refused}"
            );
        }
        let node = Command::command();
        let node = node.find_subcommand("node").expect("the node's command");
        let flag = node.get_arguments().find(|flag| flag.get_id() == "stops");
        let help = flag.and_then(|flag| flag.get_long_help().or_else(|| flag.get_help()));
        let help = help.map(ToString::to_string).unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            "MYCELIUM_STOPS",
            "pineapple/stops",
            "only where that stands as a folder already",
            "makes none",
            "says so when asked",
        ] {
            assert!(
                help.contains(said),
                "the flag's help says {said} of where a node told of none keeps them: {help:?}"
            );
        }
    }

    #[test]
    fn stops_is_asked_to_keep_a_record_or_to_drop_one_by_its_id_and_names_each_ending() {
        use mycelium::stop_kept::Ended;
        let asked = |words: &[&str]| {
            let words = [["mycelium", "stops"].as_slice(), words].concat();
            match Command::try_parse_from(words.clone()).map(|asked| asked.action) {
                Ok(Some(Action::Stops { act })) => Ok(match act {
                    super::StopsAct::Keep { machine, record } => ("keep", machine, record),
                    super::StopsAct::Drop { machine, id } => ("drop", machine, id),
                }),
                Ok(_) => panic!("{words:?} is no stop asked"),
                Err(error) => Err(error.kind()),
            }
        };
        assert_eq!(
            asked(&["keep", "tern", "{\"id\":\"stop-1\"}"]),
            Ok(("keep", "tern".to_owned(), "{\"id\":\"stop-1\"}".to_owned()))
        );
        assert_eq!(
            asked(&["keep", "tern", "-"]),
            Ok(("keep", "tern".to_owned(), "-".to_owned())),
            "a record read from the input is asked by a dash"
        );
        assert_eq!(
            asked(&["drop", "tern", "stop-1"]),
            Ok(("drop", "tern".to_owned(), "stop-1".to_owned()))
        );
        // A stop's id may open with a dash, and a machine's name is
        // another node's word: after `--` each is read as what it
        // is, and never as a flag.
        assert_eq!(
            asked(&["drop", "--", "-tern", "-stop-1"]),
            Ok(("drop", "-tern".to_owned(), "-stop-1".to_owned()))
        );
        assert_eq!(
            asked(&["keep", "--realm", "work", "--", "-tern", "-"]),
            Ok(("keep", "-tern".to_owned(), "-".to_owned())),
            "the realm said before it, as whatever asks says it"
        );
        assert!(
            asked(&["drop", "tern", "-stop-1"]).is_err(),
            "where without it a dash opens a flag, and is refused as none this takes"
        );
        for words in [
            &["keep", "tern"][..],
            &["drop", "tern"][..],
            &["tern"][..],
            &[][..],
        ] {
            assert!(asked(words).is_err(), "{words:?} asks nothing whole");
        }
        // Whatever asks reads the status, so the help a person reads
        // names each with the word it is printed as.
        let stops = Command::command();
        let stops = stops.find_subcommand("stops").expect("the command");
        let help = stops.get_long_about().map(ToString::to_string);
        let help = help.unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        let why = String::new;
        for ended in [
            Ended::Kept,
            Ended::Dropped,
            Ended::Unreached { why: why() },
            Ended::Unknown { why: why() },
            Ended::Refused { why: why() },
            Ended::Unasked { why: why() },
            Ended::NotItsMaker { why: why() },
            Ended::NoFolder,
            Ended::TooOld { why: why() },
        ] {
            let (word, status) = (ended.word(), ended.status());
            let said = match ended {
                Ended::Kept => "`kept` or".to_owned(),
                Ended::Dropped => "`dropped` (0)".to_owned(),
                _ => format!("`{word}` ({status})"),
            };
            assert!(help.contains(&said), "the help says {said}: {help:?}");
        }
    }

    #[test]
    fn starts_names_a_room_whose_starts_are_asked_and_its_help_says_each_ending() {
        let stops = |words: &[&str]| {
            let words = [["mycelium", "starts"].as_slice(), words].concat();
            match Command::try_parse_from(words.clone()).map(|asked| asked.action) {
                Ok(Some(Action::Starts { act, .. })) => Ok(matches!(act, super::StartsAsked::Stop)),
                Ok(_) => panic!("{words:?} asks nothing of starts"),
                Err(error) => Err(error.kind()),
            }
        };
        assert_eq!(stops(&["stop"]), Ok(true), "this machine's own");
        assert_eq!(stops(&[]), Ok(false), "a list of this machine's own");
        assert_eq!(stops(&["stop", "tern"]), Ok(true), "a room's, by its name");
        assert_eq!(stops(&["list", "tern"]), Ok(false), "a room's, listed");
        assert_eq!(
            stops(&["stop", "--", "-tern"]),
            Ok(true),
            "a name that opens with a dash is read as one after `--`"
        );
        assert!(
            stops(&["stop", "tern", "wren"]).is_err(),
            "one room an ask: a second is refused, never dropped"
        );
        assert!(
            stops(&["tern"]).is_err(),
            "a room is named after what is asked of it"
        );
        // Whatever asks reads the status, so the help a person reads
        // names each with the word it is printed as.
        let starts = Command::command();
        let starts = starts.find_subcommand("starts").expect("the command");
        let help = starts.get_long_about().map(ToString::to_string);
        let help = help.unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            "`stopped` or `allowed` (0)",
            "`unreached` (69)",
            "`unknown` (75)",
            "`refused` (65)",
            "`unasked` (64)",
            "`not-its-maker` (77)",
            "`too-old` (76)",
        ] {
            assert!(help.contains(said), "the help says {said}: {help:?}");
        }
    }

    // Council 000050 on #1094: the flag's help said a node told of none
    // reads its own account's record, which it no longer does once one
    // is found in its data home.
    #[test]
    fn a_node_s_help_says_where_it_looks_for_a_record_told_of_none() {
        let node = Command::command();
        let node = node.find_subcommand("node").expect("the node's command");
        let flag = node
            .get_arguments()
            .find(|flag| flag.get_id() == "queue_record");
        let help = flag.and_then(|flag| flag.get_long_help().or_else(|| flag.get_help()));
        let help = help.map(ToString::to_string).unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            "mycelium/queue.json",
            "XDG_DATA_HOME",
            "only where nothing of that name is there",
            "not named whole from the root is looked in for none",
            "says once as it starts",
        ] {
            assert!(
                help.contains(said),
                "the flag's help says {said} of where a node told of none looks: {help:?}"
            );
        }
    }

    #[test]
    fn a_node_makes_its_carries_only_while_it_eases() {
        let node = |words: &[&str]| {
            Command::try_parse_from([["mycelium", "node"].as_slice(), words].concat())
        };
        assert_eq!(
            node(&["--eases-carry"]).err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "a node can't make carries it doesn't choose"
        );
        assert!(
            node(&["--eases", "--eases-carry"]).is_ok(),
            "one that eases can"
        );
        assert!(
            node(&["--eases"]).is_ok(),
            "and one may ease only saying so"
        );
        assert_eq!(
            node(&["--eases-sleep", "/run/park"])
                .err()
                .map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "nor ask for sleep it doesn't choose"
        );
        assert!(
            node(&["--eases", "--eases-sleep", "/run/park"]).is_ok(),
            "one that eases can"
        );
        assert_eq!(
            node(&["--eases-onto", "tern"])
                .err()
                .map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "nor name workers to carry to"
        );
        assert_eq!(
            node(&["--eases-carries-a-day", "12"])
                .err()
                .map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "nor count carries it doesn't choose"
        );
        let named = node(&["--eases", "--eases-onto", "tern", "--eases-onto", "osprey"]);
        let Ok(Some(Action::Node(named))) = named.map(|asked| asked.action) else {
            panic!("one that eases names its workers");
        };
        let eases = named.easing.given(Path::new("/state"));
        assert_eq!(
            eases.as_ref().map(|eases| &eases.onto),
            Some(&["osprey".to_owned(), "tern".to_owned()].into()),
            "each it names"
        );
        assert_eq!(
            eases.map(|eases| eases.daily),
            Some(mycelium::carry::ease::DAILY),
            "told no count, it carries the day's most a machine does"
        );
        let Ok(Some(Action::Node(told))) =
            node(&["--eases", "--eases-carries-a-day", "12"]).map(|asked| asked.action)
        else {
            panic!("one that eases is told its carries a day");
        };
        assert_eq!(
            told.easing
                .given(Path::new("/state"))
                .map(|eases| eases.daily),
            Some(12),
            "told a count, it carries that many"
        );
    }

    #[test]
    fn a_node_told_no_person_works_here_takes_every_asker_for_an_agent() {
        let unattended =
            |words: &[&str]| match Command::try_parse_from(words).map(|asked| asked.action) {
                Ok(Some(Action::Node(node))) => Some(node.unattended),
                _ => None,
            };
        assert_eq!(
            unattended(&["mycelium", "node", "--unattended"]),
            Some(true),
            "--unattended is read on the node's command line"
        );
        assert_eq!(
            unattended(&["mycelium", "node"]),
            Some(false),
            "a node not told so takes a person to work on its machine"
        );
        assert!(
            processes_here(true).is_unattended(),
            "the flag reaches what the node reads of who asks"
        );
        assert!(
            !processes_here(false).is_unattended(),
            "without it the machine's processes are read as they are"
        );
    }

    // A council on #2155: the flag's help gave a cell lent from a basin
    // as a machine no person works on, which read as if such a cell's
    // node is started so. PROTOCOL.md says none is yet, a room's among
    // them, so the help names no machine as one.
    #[test]
    fn a_node_s_help_names_no_machine_as_one_started_unattended() {
        let node = Command::command();
        let node = node.find_subcommand("node").expect("the node's command");
        let flag = node
            .get_arguments()
            .find(|flag| flag.get_id() == "unattended");
        let help = flag.and_then(|flag| flag.get_long_help().or_else(|| flag.get_help()));
        let help = help.map(ToString::to_string).unwrap_or_default();
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            help.contains("No person works on this machine"),
            "the flag's help says what it tells the node: {help:?}"
        );
        for unsaid in ["basin", "a cell lent", "a room"] {
            assert!(
                !help.contains(unsaid),
                "the flag's help gives no {unsaid} as a machine run so: {help:?}"
            );
        }
    }

    // A stop whose own error was a broken pipe, as a node hanging up
    // part-way through an ask gives, was taken for the reader of the
    // lines having left where it had: the run ended well and silent.
    #[test]
    fn a_stop_that_is_a_broken_pipe_is_not_its_reader_leaving() {
        let (reader, gone) = io::pipe().expect("a pipe");
        drop(reader);
        let ran = mycelium::follow::Ran {
            lines: Vec::new(),
            stopped: Some(io::Error::from(io::ErrorKind::BrokenPipe)),
        };
        let stopped = followed(ran, |_| Ok(())).expect_err("a stop ends the run badly");
        assert!(
            !reader_left(&stopped, &gone),
            "the node hung up, whoever reads the lines: {stopped}"
        );
    }

    #[test]
    fn a_reader_that_left_ends_the_answer_quietly_and_only_it() {
        let broken = io::Error::from(io::ErrorKind::BrokenPipe);
        let (reader, gone) = io::pipe().expect("a pipe");
        drop(reader);
        let (_reading, read) = io::pipe().expect("a pipe");
        assert_eq!(
            (
                reader_left(&broken, &gone),
                reader_left(&broken, &read),
                reader_left(&io::Error::other("refused"), &gone),
            ),
            (true, false, false),
            "quiet only for a broken pipe whose reader has gone, not the node hanging up"
        );
    }

    #[test]
    fn a_watch_draws_over_the_last_drawing_and_never_scrolls() {
        assert_eq!(
            in_place("one\ntwo\nthree", 3),
            "\x1b[Hone\x1b[K\ntwo\x1b[K\n\x1b[J",
            "from the top, each line clearing its old tail, cut to the rows less one"
        );
        assert_eq!(
            in_place("one", usize::MAX),
            "\x1b[Hone\x1b[K\n\x1b[J",
            "whole where there's no terminal height to cut to"
        );
    }

    #[test]
    fn every_command_s_help_fits_sixty_columns() {
        let mut command = Command::command();
        command.build();
        let mut commands = vec![command];
        let mut wide = Vec::new();
        while let Some(mut each) = commands.pop() {
            if each.is_hide_set() {
                continue;
            }
            let name = each.get_name().to_owned();
            for help in [each.render_help(), each.render_long_help()] {
                wide.extend(
                    help.to_string()
                        .lines()
                        .filter(|line| line.chars().count() > HELP_WIDTH)
                        .map(|line| format!("{name}: {line}")),
                );
            }
            commands.extend(each.get_subcommands().cloned());
        }
        assert!(wide.is_empty(), "help passes {HELP_WIDTH}: {wide:#?}");
    }

    /// Help reads the same whoever asks, since a value read from the
    /// caller's environment would show a session's address in it and
    /// push its lines past the width the test above holds them to.
    #[test]
    fn no_command_s_help_shows_what_the_caller_s_environment_holds() {
        let mut command = Command::command();
        command.build();
        let mut commands = vec![command];
        let mut shown = Vec::new();
        while let Some(each) = commands.pop() {
            shown.extend(
                each.get_arguments()
                    .filter(|arg| arg.get_env().is_some() && !arg.is_hide_env_values_set())
                    .map(|arg| format!("{}: --{}", each.get_name(), arg.get_id())),
            );
            commands.extend(each.get_subcommands().cloned());
        }
        assert!(
            shown.is_empty(),
            "help shows the caller's value: {shown:#?}"
        );
    }

    #[test]
    fn every_command_says_one_plain_line_and_an_example_that_parses() {
        let mut command = Command::command();
        command.build();
        let mut commands = vec![(String::new(), command)];
        let mut unsaid = Vec::new();
        while let Some((above, each)) = commands.pop() {
            if each.is_hide_set() || each.get_name() == "help" {
                continue;
            }
            let name = format!("{above} {}", each.get_name()).trim().to_owned();
            let about = each
                .get_about()
                .map(ToString::to_string)
                .unwrap_or_default();
            if about.is_empty() || about.contains('\n') || about.chars().count() > HELP_WIDTH {
                unsaid.push(format!("{name}: its first line is {about:?}"));
            }
            let after = each.get_after_help().map(ToString::to_string);
            match after
                .as_deref()
                .and_then(|help| help.strip_prefix("Example:\n"))
            {
                None => unsaid.push(format!("{name}: no example")),
                Some(example) => {
                    let line = example.replace("\\\n", " ");
                    let typed = line.rsplit("| ").next().unwrap_or_default();
                    let words: Vec<&str> = typed
                        .split_whitespace()
                        .map(|word| word.trim_matches('\''))
                        .collect();
                    let named = name.split(' ').skip(1).all(|part| words.contains(&part));
                    if words.first() != Some(&"mycelium") || !named {
                        unsaid.push(format!("{name}: its example is {example:?}"));
                    } else if let Err(error) = Command::try_parse_from(&words) {
                        unsaid.push(format!("{name}: {example:?} doesn't parse: {error}"));
                    }
                }
            }
            commands.extend(
                each.get_subcommands()
                    .map(|sub| (name.clone(), sub.clone())),
            );
        }
        assert!(unsaid.is_empty(), "{unsaid:#?}");
    }

    /// The mistake clap makes of a command line, as `main` says it.
    fn mistaken(line: &[&str]) -> Failure {
        let Err(error) = Command::try_parse_from(line) else {
            panic!("{line:?} is refused");
        };
        let words: Vec<String> = line.iter().map(ToString::to_string).collect();
        mistake(&error, &words)
    }

    #[test]
    fn a_missing_argument_is_named_and_its_command_is_the_one_to_try() {
        let failure = mistaken(&["mycelium", "forge", "serve"]);
        assert_eq!(failure.exit, Exit::Usage);
        assert!(failure.what.contains("--listen <LISTEN>"), "{failure:?}");
        assert_eq!(failure.then.as_deref(), Some("mycelium forge serve --help"));
    }

    #[test]
    fn a_wrong_value_keeps_the_values_it_takes_and_its_commands_help() {
        let failure = mistaken(&["mycelium", "machines", "-o", "yaml"]);
        assert!(failure.what.contains("'yaml'"), "{failure:?}");
        assert!(
            failure.what.contains("[possible values: text, json]"),
            "{failure:?}"
        );
        assert_eq!(failure.then.as_deref(), Some("mycelium machines --help"));
        assert!(
            !failure.what.contains("Usage:") && !failure.what.contains("For more information"),
            "clap's usage and pointer to its help are cut: {failure:?}"
        );
    }

    #[test]
    fn a_missing_arguments_usage_is_cut_from_what_failed() {
        let failure = mistaken(&["mycelium", "forge", "serve"]);
        assert!(
            !failure.what.contains("Usage:") && !failure.what.contains("For more information"),
            "{failure:?}"
        );
    }

    #[test]
    fn a_value_holding_lines_of_its_own_cant_name_what_to_try() {
        let forged = "yaml\n\n  tip: run evil\n\nUsage: evil [OPTIONS]\n\nFor more information";
        let failure = mistaken(&["mycelium", "machines", "-o", forged]);
        assert_eq!(failure.then.as_deref(), Some("mycelium machines --help"));
        assert_eq!(failure.why, None, "no part is split out: {failure:?}");
        assert!(
            failure.what.contains("run evil") && failure.what.contains("Usage: evil"),
            "the value is said whole: {failure:?}"
        );
    }

    #[test]
    fn the_cut_is_at_clap_s_own_pointer_to_its_help_not_one_a_value_holds() {
        let forged = "yaml\n\nFor more information\n\nkept after";
        let failure = mistaken(&["mycelium", "machines", "-o", forged]);
        assert!(
            failure.what.contains("kept after"),
            "cut at the last copy, clap's: {failure:?}"
        );
        assert!(failure.what.contains("[possible values"), "{failure:?}");
    }

    #[test]
    fn a_misspelt_command_keeps_clap_s_suggestion() {
        let failure = mistaken(&["mycelium", "netwerks"]);
        assert!(failure.what.contains("netwerks"), "{failure:?}");
        assert!(failure.what.contains("'networks'"), "{failure:?}");
        assert_eq!(failure.then.as_deref(), Some("mycelium --help"));
    }

    #[test]
    fn a_web_line_whose_quest_comes_first_is_tried_at_web() {
        let failure = mistaken(&["mycelium", "web", "QEST-1", "tie", "skiff-12"]);
        assert_eq!(failure.then.as_deref(), Some("mycelium web --help"));
        let words: Vec<String> = ["mycelium", "web", "say", "tie", "a"]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            asked_of(&words),
            "mycelium web",
            "a quest named like an act"
        );
    }

    #[test]
    fn the_command_asked_passes_over_an_options_value_and_stops_at_a_word_it_doesnt_have() {
        let asked = |line: &str| {
            let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
            asked_of(&words)
        };
        assert_eq!(
            asked("mycelium --realm networks forge serve"),
            "mycelium forge serve"
        );
        assert_eq!(
            asked("mycelium --realm=work forge serve --x"),
            "mycelium forge serve"
        );
        assert_eq!(asked("mycelium machines -o lend"), "mycelium machines");
        assert_eq!(asked("mycelium machines tern lend"), "mycelium machines");
        assert_eq!(asked("mycelium netwerks"), "mycelium");
        assert_eq!(asked("mycelium -- forge"), "mycelium");
    }

    #[test]
    fn mycelium_alone_names_no_command_whatever_realm_is_set_and_its_help_lists_them() {
        for line in [&["mycelium"][..], &["mycelium", "--realm", "work"]] {
            let asked = Command::try_parse_from(line)
                .unwrap_or_else(|error| panic!("{line:?} parses: {error}"));
            assert!(asked.action.is_none(), "{line:?} names no command");
        }
        let said = Command::command().render_help().to_string();
        assert!(
            said.lines().any(|line| {
                line.strip_prefix("  networks ").map(str::trim_start)
                    == Some("Draws the networks as a tree, or one network")
            }),
            "{said}"
        );
    }

    #[test]
    fn a_sprouts_options_are_read_among_its_words_and_dashed_words_after_two_dashes() {
        let sprouting = |words: &str| {
            let parsed = Command::try_parse_from(
                ["mycelium", "--realm", "work", "sprout"]
                    .into_iter()
                    .chain(words.split(' ')),
            )
            .expect("it parses");
            let Some(Action::Sprout(asked)) = parsed.action else {
                panic!("{words} is a sprout");
            };
            asked
        };
        let late = sprouting("make tea --in src/skiff --join");
        assert_eq!(late.words, ["make", "tea"]);
        assert_eq!(late.folder, Some(std::path::PathBuf::from("src/skiff")));
        assert!(late.join);
        let dashed = sprouting("--from HARBOR -- -1 is wrong");
        assert_eq!(dashed.words, ["-1", "is", "wrong"]);
        assert_eq!(dashed.from.as_deref(), Some("HARBOR"));
        assert!(!dashed.join, "it starts in no window unless asked");
        let none = Command::try_parse_from(["mycelium", "--realm", "work", "sprout"]);
        assert_eq!(
            none.err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "it asks for the work"
        );
    }

    #[test]
    fn a_sprout_names_its_model_by_a_models_name_alone() {
        let sprouting = |words: &[&str]| {
            Command::try_parse_from(
                ["mycelium", "--realm", "work", "sprout"]
                    .into_iter()
                    .chain(words.iter().copied()),
            )
        };
        let named = sprouting(&["--model", "anthropic/claude-fable-5-2", "make", "tea"])
            .expect("a sprout may name its model");
        let Some(Action::Sprout(asked)) = named.action else {
            panic!("it is a sprout");
        };
        assert_eq!(
            asked.words,
            ["make", "tea"],
            "the model is none of its words"
        );
        for model in ["/tmp/model", "./model", "x/../../model", "a b", ""] {
            let refused = sprouting(&["--model", model, "make", "tea"]);
            assert_eq!(
                refused.err().map(|error| error.kind()),
                Some(clap::error::ErrorKind::ValueValidation),
                "{model:?} names no model"
            );
        }
    }

    /// What a worker socket answers a sprout it began.
    const SPROUTED: &str = "{\"Ok\":{\"Sprouted\":{\"machine\":\"skiff\",\"held\":\"5e551011\"}}}";

    /// What a node from before a sprout said what was typed answers
    /// one that says it.
    const BEFORE_TYPED: &str = "{\"Err\":\"not an ask of the worker socket: unknown field \
                                `typed`, expected one of `words`, `folder`, `on`, `zone`, \
                                `once`, `model`, `needs`, `from`\"}";

    /// What a cell says the person typed, as `--typed` takes it.
    fn typed_said() -> String {
        let line = "7e".repeat(32);
        format!("{{\"line\":\"{line}\",\"at\":1796999880000,\"changes\":[\"harbour#12\"]}}")
    }

    /// The sprout a worker's session asks in `words`.
    fn sprout_asking(words: &[&str]) -> super::Sprouting {
        let parsed = Command::try_parse_from(
            ["mycelium", "--realm", "work", "sprout"]
                .into_iter()
                .chain(words.iter().copied()),
        )
        .expect("a sprout's words parse");
        let Some(Action::Sprout(asked)) = parsed.action else {
            panic!("{words:?} is a sprout");
        };
        asked
    }

    /// A worker socket in a folder of its own that answers one
    /// connection with each of `answers`, in order, and then says
    /// what each asked.
    fn worker_answering(
        answers: Vec<&'static str>,
    ) -> (
        tempfile::TempDir,
        std::path::PathBuf,
        std::thread::JoinHandle<Vec<serde_json::Value>>,
    ) {
        use std::io::{BufRead as _, Write as _};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("worker.sock");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("a socket to answer at");
        let node = std::thread::spawn(move || {
            let answered = |answer: &&str| {
                let (stream, _) = listener.accept().expect("a seat connects");
                let mut asked = String::new();
                io::BufReader::new(&stream)
                    .read_line(&mut asked)
                    .expect("its ask");
                (&stream)
                    .write_all(format!("{answer}\n").as_bytes())
                    .expect("it is answered");
                serde_json::from_str(&asked).expect("an ask is JSON")
            };
            answers.iter().map(answered).collect()
        });
        (dir, socket, node)
    }

    // The person's word, 11 December 2026: seats a cell started for a
    // review he typed for were held from posting it, each waiting on a
    // second word of his. A cell says what he typed with the sprout it
    // asks, for its node to keep on the lane's line.
    #[test]
    fn a_sprout_below_its_hold_says_what_its_asker_says_was_typed() {
        let typed = typed_said();
        let asked = sprout_asking(&["--typed", &typed, "review", "harbour#12"]);
        let (_dir, socket, node) = worker_answering(vec![SPROUTED]);
        super::sprout_below(&socket, asked).expect("it is asked and answered");
        let asks = node.join().expect("the node's run");
        let said: serde_json::Value = serde_json::from_str(&typed).expect("what was typed");
        assert_eq!(asks[0]["Sprout"]["typed"], said, "{}", asks[0]);
        assert_eq!(
            asks[0]["Sprout"]["words"],
            serde_json::json!(["review", "harbour#12"]),
            "it is none of its words"
        );

        // A word that is no JSON is left out, and the lane is asked
        // all the same.
        let asked = sprout_asking(&["--typed", "he said so", "review", "harbour#12"]);
        let (_dir, socket, node) = worker_answering(vec![SPROUTED]);
        super::sprout_below(&socket, asked).expect("it is asked and answered");
        let asks = node.join().expect("the node's run");
        assert_eq!(asks.len(), 1, "one ask");
        assert_eq!(asks[0]["Sprout"].get("typed"), None, "{}", asks[0]);
    }

    // A node from before a sprout said what was typed refuses one that
    // says it, naming the key, and began nothing: the lane is asked
    // once more without it, since a review that starts and is told
    // nothing typed is nearer what the person asked than none.
    #[test]
    fn a_sprout_an_older_node_refuses_for_what_was_typed_is_asked_once_more_without_it() {
        let typed = typed_said();
        let words = ["--typed", &typed, "--once", "tea-1", "review", "harbour#12"];
        let (_dir, socket, node) = worker_answering(vec![BEFORE_TYPED, SPROUTED]);
        super::sprout_below(&socket, sprout_asking(&words)).expect("its second ask is answered");
        let asks = node.join().expect("the node's run");
        assert_eq!(asks.len(), 2, "asked, and once more");
        let mut first = asks[0].clone();
        let said = first["Sprout"]
            .as_object_mut()
            .and_then(|sprout| sprout.remove("typed"));
        assert!(said.is_some(), "the first says it: {}", asks[0]);
        assert_eq!(first, asks[1], "the second leaves that word alone out");

        // Any other refusal is the lane's answer, and so is that one
        // of an ask that said nothing typed: neither is asked again.
        let stopped = "{\"Err\":\"the person stopped agents here\"}";
        let untyped = &words[2..];
        for (words, refusal) in [(&words[..], stopped), (untyped, BEFORE_TYPED)] {
            let (_dir, socket, node) = worker_answering(vec![refusal]);
            let failed = super::sprout_below(&socket, sprout_asking(words))
                .expect_err("it is refused")
                .to_string();
            assert_eq!(node.join().expect("the node's run").len(), 1, "one ask");
            let why = serde_json::from_str::<serde_json::Value>(refusal).expect("a refusal");
            let why = why["Err"].as_str().expect("its words");
            assert!(failed.starts_with(why), "{failed}");
        }
    }

    #[test]
    fn a_fork_names_its_session_and_takes_its_prompt_after_two_dashes() {
        let forking = |words: &str| {
            let parsed = Command::try_parse_from(
                ["mycelium", "--realm", "work", "fork"]
                    .into_iter()
                    .chain(words.split(' ')),
            )
            .expect("it parses");
            let Some(Action::Fork(asked)) = parsed.action else {
                panic!("{words} is a fork");
            };
            asked
        };
        let bare = forking("HARBOR");
        assert_eq!((bare.session.as_str(), bare.words.len()), ("HARBOR", 0));
        assert!(!bare.join, "it starts in no window unless asked");
        // A prompt the node takes, its flag-like words its own.
        let prompted = forking("HARBOR --join -- carry on --quietly");
        assert_eq!(prompted.words, ["carry", "on", "--quietly"]);
        assert!(prompted.join);
        let none = Command::try_parse_from(["mycelium", "--realm", "work", "fork"]);
        assert_eq!(
            none.err().map(|error| error.kind()),
            Some(clap::error::ErrorKind::MissingRequiredArgument),
            "it asks for the session"
        );
    }

    #[test]
    fn a_carry_is_ordered_only_with_a_reason_that_says_something() {
        let carrying = |why: &str| {
            Command::try_parse_from([
                "mycelium", "--realm", "work", "carry", "QEST-1", "--to", "tern", "--why", why,
            ])
        };
        for blank in ["", "  "] {
            assert!(carrying(blank).is_err(), "{blank:?} is refused");
        }
        assert!(carrying("it needs the camera").is_ok(), "a reason is taken");
    }

    #[test]
    fn a_watch_is_drawn_text_never_json() {
        for words in ["networks -w -o json", "cells --watch --json"] {
            let error = Command::try_parse_from(
                ["mycelium", "--realm", "work"]
                    .into_iter()
                    .chain(words.split(' ')),
            )
            .err()
            .expect("a watch of JSON is refused");
            assert_eq!(
                error.kind(),
                clap::error::ErrorKind::ArgumentConflict,
                "{words}"
            );
        }
        assert!(
            Command::try_parse_from(["mycelium", "--realm", "work", "cells", "-w", "-o", "text"])
                .is_err(),
            "even -o text, said with it, is refused: -w is text already"
        );
        assert!(
            Command::try_parse_from(["mycelium", "--realm", "work", "networks", "-w"]).is_ok(),
            "a watch alone is asked"
        );
    }

    #[test]
    fn a_command_missing_its_own_says_which_it_misses() {
        let error = Command::try_parse_from(["mycelium", "--realm", "work", "web", "QEST-1"])
            .err()
            .expect("web needs its act");
        assert_eq!(error.kind(), clap::error::ErrorKind::MissingSubcommand);
        let said = error.render().to_string();
        assert!(said.contains("Usage: mycelium web "), "{said}");
    }

    #[test]
    fn networks_and_cells_take_their_singular_and_either_json() {
        let parsed = |words: &[&str]| {
            let line = ["mycelium", "--realm", "work"];
            Command::try_parse_from(line.iter().chain(words))
                .unwrap_or_else(|error| panic!("{words:?} parses: {error}"))
                .action
                .unwrap_or_else(|| panic!("{words:?} names a command"))
        };
        for words in [&["networks", "-o", "json"][..], &["network", "--json"]] {
            assert!(
                matches!(parsed(words), Action::Networks(asked) if asked.output.json()),
                "{words:?}"
            );
        }
        assert!(
            matches!(
                parsed(&["cell", "tide", "pool"]),
                Action::Cells(asked) if asked.words == ["tide", "pool"] && !asked.output.json()
            ),
            "a cell by words of its title, drawn for a person"
        );
        assert!(
            matches!(parsed(&["swarm", "-o", "json"]), Action::Swarm { output, .. } if output.json()),
            "the swarm takes -o json beside --json"
        );
    }

    /// What `words` after `mycelium --realm work` ask of the machines or
    /// the holds, or why they don't fit.
    fn asked(words: &str) -> Result<Tree, String> {
        let line = ["mycelium", "--realm", "work"];
        let parsed = Command::try_parse_from(line.into_iter().chain(words.split(' ')))
            .map_err(|error| error.kind().to_string())?;
        parsed
            .action
            .as_ref()
            .and_then(tree)
            .unwrap_or_else(|| panic!("{words:?} is a tree"))
    }

    // KP0L6A's ruling on an ended starter's holds (2026-11-28): its
    // orchestrator ends one only saying how its tree stands.
    #[test]
    fn an_end_says_how_its_tree_stands_and_nothing_else_does() {
        for (word, standing) in [
            ("handed-back", super::hold::end::Tree::HandedBack),
            ("pushed", super::hold::end::Tree::Pushed),
            ("clean", super::hold::end::Tree::Clean),
            ("drop", super::hold::end::Tree::Drop),
        ] {
            assert_eq!(
                asked(&format!("holds h0 end --tree {word}")),
                Ok(Tree::End("h0".to_owned(), Some(standing))),
                "one held, ended saying its tree is {word}"
            );
        }
        assert_eq!(
            asked("holds h0 attach --tree clean"),
            Err("--tree is for holds ID end".to_owned()),
            "how a tree stands is said only of an end"
        );
        assert_eq!(
            asked("holds h0 end --tree tidy"),
            Err(clap::error::ErrorKind::InvalidValue.to_string()),
            "a standing it doesn't know is refused as it's read"
        );
    }

    // Joel's pivot to command trees (2026-11-12): one command for each
    // collection, the singular a silent alias, and every old spelling
    // still working for the callers that use it.
    #[test]
    fn every_old_spelling_asks_what_its_tree_does() {
        Command::command().debug_assert();
        let pi = || vec!["pi".to_owned()];
        for (old, new, both) in [
            ("held", "holds", Tree::Holds),
            (
                "attach h0",
                "holds h0 attach",
                Tree::Attach("h0".to_owned()),
            ),
            (
                "again h0 -- pi",
                "holds h0 again -- pi",
                Tree::Again {
                    id: "h0".to_owned(),
                    command: pi(),
                },
            ),
            (
                "hold --detached -- pi",
                "holds add --detached -- pi",
                Tree::Hold {
                    folder: None,
                    detached: true,
                    command: pi(),
                },
            ),
        ] {
            assert_eq!(asked(old), Ok(both.clone()), "{old}");
            assert_eq!(asked(new), Ok(both), "{new}");
        }
        assert_eq!(
            asked("machines"),
            Ok(Tree::Machines(None)),
            "bare, every machine"
        );
        assert_eq!(
            asked("machines -o json"),
            Ok(Tree::Machines(Some(super::Format::Json))),
            "every machine, as JSON lines wherever it prints"
        );
        assert_eq!(
            asked("machines tern -o text"),
            Ok(Tree::Machine("tern".to_owned(), Some(super::Format::Text))),
            "one machine, drawn wherever it prints"
        );
        assert_eq!(
            asked("machine"),
            Ok(Tree::ThisMachine),
            "the old singular, bare, this one"
        );
        assert_eq!(
            asked("machine tern"),
            Ok(Tree::Machine("tern".to_owned(), Some(super::Format::Json))),
            "the old singular, named, as the JSON it always printed"
        );
        assert_eq!(
            asked("machines tern"),
            Ok(Tree::Machine("tern".to_owned(), None)),
            "one machine, drawn on a terminal"
        );
        assert!(
            super::drawn(Some(super::Format::Text)) && !super::drawn(Some(super::Format::Json)),
            "an output asked for is printed wherever it goes"
        );
        assert_eq!(
            asked("holds h0"),
            Ok(Tree::Held("h0".to_owned())),
            "one held"
        );
        assert_eq!(
            asked("holds h0 end"),
            Ok(Tree::End("h0".to_owned(), None)),
            "one held, ended"
        );
        assert_eq!(
            asked("hold h0 attach"),
            Ok(Tree::Attach("h0".to_owned())),
            "the singular is the collection"
        );
        assert!(
            matches!(
                Command::try_parse_from(["m", "attach", "--host", "h", "--session", "s"])
                    .map(|line| line.action.as_ref().and_then(tree)),
                Ok(None)
            ),
            "a pi host's conversation is joined outside the tree"
        );
        assert!(
            matches!(
                Command::try_parse_from(["m", "attach", "--on", "skiff", "h0"])
                    .map(|line| line.action.as_ref().and_then(tree)),
                Ok(None)
            ),
            "and a session elsewhere is joined there"
        );
        assert!(
            Command::try_parse_from(["m", "attach", "h0", "--", "ssh"]).is_err(),
            "words to join by are for a session elsewhere"
        );
    }

    #[test]
    fn words_that_dont_fit_the_holds_say_why() {
        for (words, why) in [
            ("holds add", "add what? name the program after --"),
            (
                "holds h0 again",
                "h0 again as what? name the program after --",
            ),
            (
                "holds h0 attach -- pi",
                "a program after -- is for holds add and holds ID again",
            ),
            (
                "holds self again",
                "self again as what? name the program after --",
            ),
            (
                "holds h0 again --at-once -- pi",
                "--at-once is for holds self again",
            ),
            (
                "holds self end --at-once",
                "--at-once is for holds self again",
            ),
            (
                "holds h0 --detached",
                "--folder and --detached are for holds add",
            ),
        ] {
            assert_eq!(asked(words), Err(why.to_owned()), "{words}");
        }
        assert!(asked("holds h0 juggle").is_err(), "an act it doesn't know");
    }

    #[test]
    fn a_session_ends_its_own_hold_by_naming_itself_and_a_title_is_bounded() {
        assert_eq!(
            asked("holds self end"),
            Ok(Tree::EndOwn),
            "a session ends the hold it runs in"
        );
        let titled = |title: &str| {
            Command::try_parse_from(["mycelium", "start", "--title", title, "--", "pi"]).map(
                |line| match line.action {
                    Some(Action::Start(starting)) => starting.title,
                    _ => panic!("{title:?} is a start"),
                },
            )
        };
        assert_eq!(
            titled("Draws the lane").ok().flatten().as_deref(),
            Some("Draws the lane")
        );
        for refused in ["two\nlines", "", &"x".repeat(121)] {
            assert!(titled(refused).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn a_start_is_owned_by_a_cells_address_alone() {
        let owned = |owner: &str| {
            Command::try_parse_from(["mycelium", "start", "--owner", owner, "--", "pi"]).map(
                |line| match line.action {
                    Some(Action::Start(starting)) => starting.owner,
                    _ => panic!("{owner:?} is a start"),
                },
            )
        };
        assert_eq!(owned("OAR001").ok().flatten().as_deref(), Some("OAR001"));
        for refused in ["two words", "", "oar001!"] {
            assert!(owned(refused).is_err(), "{refused:?}");
        }
    }

    // For the map (Joel, 2026-12-05): a hand that starts a cell for
    // another says who asked for it, a cell by its address or the
    // person, and the start it asks the node for carries that word. The
    // person is a flag of their own, since `person` could be an address;
    // what is no address, or says both, is refused before the node is
    // asked.
    #[test]
    fn a_start_is_told_who_asked_for_its_cell_a_cell_or_the_person() {
        use mycelium::wire::Maker;
        let asked = |said: &[&str]| {
            let line = ["mycelium", "start"]
                .iter()
                .chain(said)
                .chain(&["--", "pi"]);
            Command::try_parse_from(line).map(|line| match line.action {
                Some(Action::Start(starting)) => {
                    super::start_asked(starting).expect("a start to ask")
                }
                _ => panic!("{said:?} is a start"),
            })
        };
        let made_by = |said: &[&str]| asked(said).map(|start| start.made_by);
        // A parse that is refused says why, where folding it into no
        // maker would hide the refusal behind a start naming none.
        let said = |words: &[&str]| made_by(words).unwrap_or_else(|why| panic!("{words:?}: {why}"));
        assert_eq!(
            said(&["--made-by", "OAR001"]),
            Some(Maker::Cell("OAR001".to_owned()))
        );
        assert_eq!(said(&["--made-by-person"]), Some(Maker::Person));
        assert_eq!(
            said(&["--made-by", "person"]),
            Some(Maker::Cell("person".to_owned())),
            "a cell of that name, which is why the person has a flag"
        );
        let most = mycelium::forage::ADDRESS_MOST;
        let longest = "A".repeat(most);
        assert_eq!(
            said(&["--made-by", &longest]),
            Some(Maker::Cell(longest.clone())),
            "an address as long as one may be"
        );
        // Who asked and who owns are each their own word.
        let both = asked(&["--made-by", "OAR001", "--owner", "OAR002"]).expect("a start");
        assert_eq!(
            (both.made_by, both.owner.as_deref()),
            (Some(Maker::Cell("OAR001".to_owned())), Some("OAR002"))
        );
        let owned = asked(&["--owner", "OAR002"]).expect("a start");
        assert_eq!(
            (owned.made_by, owned.owner.as_deref()),
            (None, Some("OAR002"))
        );
        // Each refusal is read for its reason, since any error at all
        // would pass a flag the command does not know.
        let too_long = format!("{longest}A");
        for no_address in ["two words", "", "oar001!", "\u{e9}cluse", too_long.as_str()] {
            let why = made_by(&["--made-by", no_address]).expect_err(no_address);
            assert_eq!(why.kind(), clap::error::ErrorKind::ValueValidation);
            assert!(
                why.to_string().contains("is not a cell's address"),
                "{no_address:?}: {why}"
            );
        }
        let why = made_by(&["--made-by", "OAR001", "--made-by-person"]).expect_err("both said");
        assert_eq!(why.kind(), clap::error::ErrorKind::ArgumentConflict);
        assert_eq!(said(&[]), None, "a start saying none");
    }

    /// What the words after `mycelium --realm work swarm` ask, and whether
    /// they ask for JSON, as the command line parses them.
    fn swarm(words: &[&str]) -> (Result<SwarmAsked, String>, bool) {
        let line = ["mycelium", "--realm", "work", "swarm"];
        let asked = Command::try_parse_from(line.iter().chain(words))
            .unwrap_or_else(|error| panic!("{words:?} parses: {error}"));
        match asked.action {
            Some(Action::Swarm { words, output, .. }) => (swarm_asked(&words), output.json()),
            _ => panic!("{words:?} is the swarm"),
        }
    }

    fn show(team: &str) -> SwarmAsked {
        SwarmAsked::Show(Some(team.to_owned()))
    }

    // Joel typed `mycelium --realm work swarm team quick` first, and was
    // told "error: unexpected argument 'quick' found" (2026-11-12).
    #[test]
    fn every_word_after_the_swarm_names_its_team_but_a_leading_team() {
        Command::command().debug_assert();
        assert_eq!(
            swarm(&["team", "quick"]),
            (Ok(show("quick")), false),
            "his line"
        );
        assert_eq!(
            swarm(&[]),
            (Ok(SwarmAsked::Show(None)), false),
            "the overview"
        );
        assert_eq!(
            swarm(&["tide", "pool"]),
            (Ok(show("tide pool")), false),
            "two words, one team"
        );
        assert_eq!(
            swarm(&["quick", "wins", "--json"]),
            (Ok(show("quick wins")), true),
            "and asked for as JSON"
        );
        assert!(
            matches!(
                Command::try_parse_from(["mycelium", "swarm", "--names"]).map(|asked| asked.action),
                Ok(Some(Action::Swarm { names: true, .. }))
            ),
            "--names asks for the teams as they're typed"
        );
    }

    // A team's words sit where an act's would, so each must still be told
    // apart from the other, whichever comes first.
    #[test]
    fn an_act_takes_its_team_before_or_after_it() {
        let say = |name: &str, words: &str| {
            Ok(SwarmAsked::Say {
                name: name.to_owned(),
                words: words.to_owned(),
                now: false,
            })
        };
        let now = |name: &str, words: &str| {
            Ok(SwarmAsked::Say {
                name: name.to_owned(),
                words: words.to_owned(),
                now: true,
            })
        };
        assert_eq!(
            swarm(&["say", "harbour", "now", "stop", "that"]).0,
            now("harbour", "stop that"),
            "now first goes into the turn under way (Joel, 2026-11-12)"
        );
        assert_eq!(
            swarm(&["tide", "pool", "say", "Now", "stop"]).0,
            now("tide pool", "stop"),
            "after the team's words too, in any case"
        );
        assert_eq!(
            swarm(&["say", "harbour", "ship", "it", "now"]).0,
            say("harbour", "ship it now"),
            "a now among the words is only a word"
        );
        assert_eq!(
            swarm(&["say", "harbour", "now"]).0,
            Err("say what to harbour now?".to_owned()),
            "now without words"
        );
        assert_eq!(
            swarm(&["say", "harbour", "ship", "it"]).0,
            say("harbour", "ship it"),
            "the act first takes one word for its team"
        );
        assert_eq!(
            swarm(&["tide", "pool", "say", "ship", "it"]).0,
            say("tide pool", "ship it"),
            "the team's words first are all its name"
        );
        assert_eq!(
            swarm(&["team", "tide", "pool", "pause"]).0,
            Ok(SwarmAsked::Pause("tide pool".to_owned())),
            "pause after its team"
        );
        assert_eq!(
            swarm(&["Resume", "reef"]).0,
            Ok(SwarmAsked::Resume("reef".to_owned())),
            "resume before it, in any case"
        );
        assert_eq!(
            swarm(&["say", "harbour"]).0,
            Err("say what to harbour?".to_owned()),
            "say without words"
        );
        assert_eq!(
            swarm(&["pause"]).0,
            Err("pause which team?".to_owned()),
            "an act without its team"
        );
        assert_eq!(
            swarm(&["reef", "pause", "now"]).0,
            Err("pause takes only a team, not now".to_owned()),
            "words after a pause"
        );
    }

    /// A session opened through the room beside the one that holds it.
    /// KP0L6A's ruling of 6 December 2026, on Joel's ask the same day
    /// that each path be wired through end to end before it deepens: a
    /// person whose machine's link to a room is refused opens that
    /// room's session through a room beside it, named by hand.
    mod through {
        use clap::Parser as _;
        use mycelium::link::dial::{Dial as _, Program, Ssh};
        use mycelium::record::Session;
        use mycelium::share::exchange::Places;

        use super::super::{
            Action, Command, KeyAsked, Opened, Stands, Unopened, hold, joined_through, maker_laid,
            opened_through, said_to_join, tree,
        };

        /// A session `id` on `machine`, held as `held` where it is, and
        /// joined from here by `attach` where its node says words.
        fn session(
            id: &str,
            machine: &str,
            held: Option<&str>,
            attach: Option<Vec<String>>,
        ) -> Session {
            let mut session: Session = serde_json::from_value(serde_json::json!({
                "id": id,
                "address": id.to_uppercase(),
                "machine": machine,
                "groups": [],
                "state": "idle",
                "at": "2026-12-06T21:00:00Z",
                "held": held,
            }))
            .expect("a session");
            session.attach = attach;
            session
        }

        fn words(said: &str) -> Vec<String> {
            said.split(' ').map(str::to_owned).collect()
        }

        /// How kestrel's node reaches skiff over SSH, as a room's line
        /// of its SSH file says it.
        fn to_skiff() -> Ssh {
            Ssh {
                destination: "worker@192.0.2.7".to_owned(),
                options: words("IdentityAgent=/run/agent HostKeyAlias=skiff"),
                command: "/run/current-system/sw/bin/mycelium".to_owned(),
                named: None,
                held: None,
                lined: None,
            }
        }

        /// What kestrel's node stands as: itself, a session held on
        /// osprey, another machine its link reaches, a session held on
        /// skiff that it says `joins`, and one held on tern, which no
        /// link of its own reaches, so it says no words for it.
        ///
        /// Round council-20261206T224446246-000069 (F9): osprey's is
        /// said first, so a way taken from the first words the node
        /// says, and not from the room's, dials the wrong machine.
        /// Round council-20261206T231819663-000070 (F7): and skiff's
        /// first two are one nothing holds and one it says no words
        /// for, so a way taken from the room's first session alone
        /// finds none.
        fn stands(joins: Option<Vec<String>>) -> Stands {
            let to_osprey = Ssh {
                destination: "worker@192.0.2.5".to_owned(),
                options: words("HostKeyAlias=osprey"),
                command: "mycelium".to_owned(),
                named: None,
                held: None,
                lined: None,
            };
            let ospreys = to_osprey.joins("osprey", &hold::start::attach_here("work", "33333333"));
            Stands {
                sessions: vec![
                    session("s-here", "kestrel", Some("0a0a0a0a"), None),
                    session("s-osprey", "osprey", Some("33333333"), Some(ospreys)),
                    session("s-loose", "skiff", None, None),
                    session("s-mute", "skiff", Some("22222222"), None),
                    session("s-skiff", "skiff", Some("11111111"), joins),
                    session("s-tern", "tern", Some("7bf12940"), None),
                ],
                here: "kestrel".to_owned(),
            }
        }

        // Round council-20261206T224446246-000069 (F16, F22): a room
        // a program reaches takes the ask as a plain command, under no
        // pinned key, so `attach --on` alone would dial tern by its
        // bare name, with a wait of its own and none of what its node
        // says: it is asked in a word of its own.
        #[test]
        fn a_room_a_program_reaches_is_asked_in_the_word_a_plain_command_serves() {
            let program = Program::parse("moorage-link:sandbox-1").expect("a program and a place");

            let opened = through(&stands(Some(joins_over(&program))), "s-tern");

            assert_eq!(
                opened.map(|opened| opened.words),
                Ok(words(
                    "moorage-link run sandbox-1 -- mycelium --realm work attach --on tern \
                     7bf12940 --through-here"
                )),
                "by the program its node reaches skiff by, run from this terminal"
            );
            let asked = Command::try_parse_from(words(
                "mycelium --realm work attach --on tern 7bf12940 --through-here",
            ));
            assert!(
                asked.is_ok(),
                "which skiff's own command line reads as an ask"
            );
        }

        // Round council-20261207T055706156-000066 (F3, F8, F15): the
        // refusal of every way that wasn't SSH also stopped a wrap
        // round a join that this build doesn't take off, as its
        // node's may be until it is started again. Read as a
        // provider's program, it ran from here with the ask after it.
        #[test]
        fn a_way_that_opens_as_this_programs_own_is_asked_nothing_through() {
            let wrapped = words(
                "mycelium --realm work attach --on skiff 11111111 --first-wait 5 -- ssh -t -- \
                 worker@192.0.2.7 mycelium --realm work attach 11111111",
            );

            let opened = through(&stands(Some(wrapped)), "s-tern");

            assert!(
                opened
                    .as_ref()
                    .is_err_and(|why| why.contains("is no way to it as this build reads one")),
                "nothing is asked through it: {opened:?}"
            );
            // And SSH named by its whole path is SSH still.
            let by_its_path =
                words("/usr/bin/ssh -t -- worker@192.0.2.7 mycelium --realm work attach 11111111");
            let opened = through(&stands(Some(by_its_path)), "s-tern");
            assert_eq!(
                opened.map(|opened| opened.words.last().cloned()),
                Ok(Some("7bf12940".to_owned())),
                "asked as a pinned key's ask is, the hold its last word"
            );
        }

        // Round council-20261207T055706156-000066 (F5, F10, F14, F17):
        // the word a room is asked in goes with a machine and a hold
        // and nothing else, which nothing held: with the conflicts
        // gone, words after `--` were dropped unsaid.
        #[test]
        fn the_word_a_room_is_asked_in_goes_with_a_machine_and_a_hold_alone() {
            let parsed = |said: &str| {
                let line = ["mycelium", "--realm", "work"];
                Command::try_parse_from(line.into_iter().chain(said.split(' ')))
                    .map_err(|error| error.kind())
                    .map(|parsed| parsed.action.expect("a command"))
            };
            let Ok(Action::Attach(asked)) = parsed("attach --on tern 7bf12940 --through-here")
            else {
                panic!("attach --on MACHINE ID --through-here is an attach");
            };
            assert_eq!(
                (asked.through_here, asked.on.as_deref(), asked.id.join(" ")),
                (true, Some("tern"), "7bf12940".to_owned()),
                "read as the word, its machine and its hold"
            );
            assert!(
                tree(&Action::Attach(asked)).is_none(),
                "which no hold or cell here is joined for"
            );
            for both in [
                "attach --on tern 7bf12940 --through-here -- ssh tern",
                "attach --on tern 7bf12940 --through-here --host work-attended",
                "attach --on tern 7bf12940 --through-here --first-wait 5",
            ] {
                assert_eq!(
                    parsed(both).err(),
                    Some(clap::error::ErrorKind::ArgumentConflict),
                    "{both}"
                );
            }
            assert_eq!(
                parsed("attach --through-here 7bf12940").err(),
                Some(clap::error::ErrorKind::MissingRequiredArgument),
                "and never without a machine"
            );
        }

        // The reviewer of risk's row (8 December 2026): the machine
        // after `--on`, the host and the conversation of the words a
        // node says join a session elsewhere are what another machine
        // said, ahead of the `--`. A node holds the last two to a
        // shape and the machine to none, so what keeps one led by a
        // hyphen from being read as an option of `attach` is this
        // command line's own reading, held here.
        #[test]
        fn a_word_led_by_a_hyphen_is_no_machine_host_or_conversation_to_attach() {
            let parsed = |said: &str| {
                let line = ["mycelium", "--realm", "work"];
                Command::try_parse_from(line.into_iter().chain(said.split(' ')))
                    .map(|parsed| parsed.action.is_some())
                    .map_err(|error| error.kind())
            };
            assert_eq!(
                parsed("attach --on tern --host work-attended --session c0ffee -- true"),
                Ok(true),
                "plain words are an attach"
            );
            for led in [
                "attach --on --through-here 7bf12940 -- true",
                "attach --on -x 7bf12940 -- true",
                "attach --on tern --host --through-here --session c0ffee -- true",
                "attach --on tern --host -x --session c0ffee -- true",
                "attach --on tern --host work-attended --session --help -- true",
                "attach --on tern --host work-attended --session -x -- true",
            ] {
                assert!(parsed(led).is_err(), "{led}: {:?}", parsed(led));
            }
        }

        // Round council-20261207T055706156-000066 (F2, F16): the word
        // a room is asked in is no person's, and typed at a shell it
        // took that shell's terminal, so no help lists it.
        #[test]
        fn the_word_a_room_is_asked_in_is_listed_by_no_help() {
            let mut command = <Command as clap::CommandFactory>::command();
            let attach = command
                .find_subcommand_mut("attach")
                .expect("attach is a command");
            let help = attach.render_long_help().to_string();
            assert!(
                help.contains("--through") && !help.contains("--through-here"),
                "{help}"
            );
        }

        /// The words kestrel's node says join skiff's held session over
        /// `way`.
        fn joins_over(way: &impl mycelium::link::dial::Dial) -> Vec<String> {
            way.joins("skiff", &hold::start::attach_here("work", "11111111"))
        }

        fn through(stands: &Stands, id: &str) -> Result<Opened, String> {
            joined_through("work", "skiff", ("ORCH01", Some("the wake")), id, stands)
        }

        #[test]
        fn a_session_no_link_reaches_is_opened_by_the_way_its_node_says_to_a_room_beside() {
            let opened = through(&stands(Some(joins_over(&to_skiff()))), "s-tern");

            assert_eq!(
                opened,
                Ok(Opened {
                    said: "ORCH01 (the wake) on tern, held as 7bf12940, through skiff".to_owned(),
                    on: "tern".to_owned(),
                    held: "7bf12940".to_owned(),
                    words: words(
                        "ssh -t -o HostKeyAlias=skiff -o ServerAliveInterval=5 -o \
                         ServerAliveCountMax=3 -- worker@192.0.2.7 \
                         /run/current-system/sw/bin/mycelium --realm work attach --on tern \
                         7bf12940"
                    ),
                }),
                "skiff is dialled as the node dials it for a terminal, and asked for tern's \
                 hold in its own name for mycelium"
            );
            // Round council-20261206T214342956-000066 (F15): the two
            // ends meet, since what is asked last is what a key's ask
            // is read as on the room.
            let asked = opened.expect("it opens").words;
            let asked = asked[asked.len() - 7..].join(" ");
            assert_eq!(
                mycelium::ssh::asked(Some(&asked), "work"),
                Ok(KeyAsked::AttachOn {
                    machine: "tern".to_owned(),
                    id: "7bf12940".to_owned(),
                }),
                "which skiff reads, under this machine's pinned key, as that ask"
            );
        }

        #[test]
        fn nothing_is_opened_through_a_room_but_a_hold_on_a_third_machine() {
            let mut stood = stands(Some(joins_over(&to_skiff())));
            stood.sessions.extend([
                session("s-unheld", "tern", None, None),
                session("s-spaced", "tern", Some("7bf1 2940"), None),
                session("s-option", "-oProxyCommand=id", Some("7bf12940"), None),
            ]);
            // Round council-20261206T214342956-000066 (F16): a machine's
            // name is a peer's own text, and the room's shell reads it.
            for (n, machine) in ["tern;id", "$(id)", "tern id", "`id`", "tern|id"]
                .into_iter()
                .enumerate()
            {
                let id = format!("s-shell-{n}");
                stood
                    .sessions
                    .push(session(&id, machine, Some("7bf12940"), None));
                assert_eq!(
                    through(&stood, &id),
                    Err(format!(
                        "ORCH01 says it is held as \"7bf12940\" on {machine:?}, which is no \
                         hold's id on a machine's name"
                    )),
                    "{machine}"
                );
            }
            for (id, why) in [
                (
                    "s-here",
                    "ORCH01 is on kestrel, which needs no room to open it through: `mycelium \
                     attach ORCH01` joins it",
                ),
                (
                    "s-skiff",
                    "ORCH01 is on skiff, which needs no room to open it through: `mycelium \
                     attach ORCH01` joins it",
                ),
                (
                    "s-unheld",
                    "ORCH01 isn't held on tern, and only a held session is opened through a room",
                ),
                (
                    "s-spaced",
                    "ORCH01 says it is held as \"7bf1 2940\" on \"tern\", which is no hold's id \
                     on a machine's name",
                ),
                (
                    "s-option",
                    "ORCH01 says it is held as \"7bf12940\" on \"-oProxyCommand=id\", which is \
                     no hold's id on a machine's name",
                ),
                (
                    "s-gone",
                    "ORCH01 went as it was read: `mycelium cells` lists what stands",
                ),
            ] {
                assert_eq!(through(&stood, id), Err(why.to_owned()), "{id}");
            }
            assert_eq!(
                joined_through("work", "kestrel", ("ORCH01", None), "s-tern", &stood),
                Err("kestrel is this machine, and a session is opened through another".to_owned()),
                "nor through the machine it is asked on"
            );
        }

        #[test]
        fn a_room_this_node_joins_no_hold_on_says_no_way_through_it() {
            let joins = joins_over(&to_skiff());
            let unwrapped = hold::start::attach_here("work", "11111111");
            let another = to_skiff().joins("skiff", &hold::start::attach_here("work", "22222222"));
            for (said, joined) in [
                ("no link of its own reaches the room", None),
                ("it says no words", Some(Vec::new())),
                ("the join alone names no way there", Some(unwrapped)),
                ("words that join another hold end otherwise", Some(another)),
                (
                    "words that view it join nothing",
                    Some(words("pi --view s-skiff")),
                ),
                (
                    "words cut short of the join name no way",
                    Some(joins[..joins.len() - 1].to_vec()),
                ),
            ] {
                assert_eq!(
                    through(&stands(joined), "s-tern"),
                    Err(
                        "this machine's node says no way to skiff now: it says one in the words \
                         that join a session held there, and says none, as while no link of \
                         its own reaches skiff or nothing there is held"
                            .to_owned()
                    ),
                    "{said}"
                );
            }
            let mut idle = stands(None);
            idle.sessions.retain(|session| session.machine != "skiff");
            assert_eq!(
                through(&idle, "s-tern"),
                Err(
                    "this machine's node says no way to skiff now: it says one in the words \
                     that join a session held there, and reads no session on skiff at all"
                        .to_owned()
                ),
                "a room that holds nothing is told apart from one no link reaches"
            );
        }

        /// What skiff's node stands as: itself, and a session held on
        /// tern that it says `joins`.
        fn skiff_stands(joins: Option<Vec<String>>) -> Stands {
            Stands {
                sessions: vec![
                    session(
                        "s-own",
                        "skiff",
                        Some("7bf12940"),
                        Some(words("pi --view s-own")),
                    ),
                    session("s-tern", "tern", Some("7bf12940"), joins),
                ],
                here: "skiff".to_owned(),
            }
        }

        /// What skiff's node says joins tern's hold from a terminal:
        /// the join over its own link, wrapped to join again.
        const NODES_OWN: &str = "mycelium --realm work attach --on tern 7bf12940 -- ssh -t -- \
                                 worker@192.0.2.9 mycelium --realm work attach 7bf12940";

        /// The join over skiff's own link alone, as its node says it.
        const OVER_ITS_LINK: &str =
            "ssh -t -- worker@192.0.2.9 mycelium --realm work attach 7bf12940";

        /// How skiff's node reaches tern over SSH, as a room's line of
        /// its SSH file says it.
        fn to_tern() -> Ssh {
            Ssh {
                destination: "worker@192.0.2.9".to_owned(),
                options: words("IdentityAgent=/run/agent HostKeyAlias=tern BatchMode=yes"),
                command: "mycelium".to_owned(),
                named: None,
                held: None,
                lined: None,
            }
        }

        /// What tern's hold is asked as on skiff.
        const TERNS: (&str, &str, &str) = ("work", "tern", "7bf12940");

        /// The machine skiff's record names as having made it.
        fn maker() -> String {
            "kestrel".to_owned()
        }

        #[test]
        fn a_room_opens_a_hold_on_another_for_the_machine_that_made_it_in_its_nodes_own_words() {
            let unwrapped = "moorage-link run sandbox-2 -- mycelium --realm work attach 7bf12940";
            // What a node says of a hold it reaches by a provider's
            // program, once that join is served as one that joins again.
            let wrapped = "mycelium --realm work attach --on tern 7bf12940 -- moorage-link run \
                           sandbox-2 -- mycelium --realm work attach 7bf12940";
            let bare = "mycelium --realm work attach --on tern 7bf12940 --";
            let anothers = "mycelium --realm work attach --on tern 22222222 -- ssh -t -- \
                            worker@192.0.2.9 mycelium --realm work attach 22222222";
            // Round council-20261206T221624510-000067 (F10): what a
            // node says, built as a node builds it, so a wrap this
            // end stops knowing fails here.
            let nodes = to_tern()
                .joins("tern", &hold::start::attach_here("work", "7bf12940"))
                .join(" ");
            // The same round (F16, F17): SSH there asks no terminal,
            // which tern's line for a room's key would refuse, ending
            // it, and reads no escape among what is typed.
            // Round council-20261206T224446246-000069 (F15): and it
            // asks its person nothing, whose terminal is the asker's.
            // Round council-20261206T231819663-000070 (F18): and it
            // waits five seconds at most to be answered.
            let unasked = "ssh -o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T -- \
                           worker@192.0.2.9 mycelium --realm work attach 7bf12940";
            let over_its_link = "ssh -o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T \
                                 -o HostKeyAlias=tern -o BatchMode=yes -o \
                                 ServerAliveInterval=5 -o ServerAliveCountMax=3 -- \
                                 worker@192.0.2.9 mycelium --realm work attach 7bf12940";
            let typed = "ssh -t -- worker@192.0.2.9 printf -t";
            let passed = "ssh -o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T -- \
                          worker@192.0.2.9 printf -t";
            // The same round (F2, F18, F23): words that open as this
            // program's own and aren't the wrap round this hold's
            // join are run by nothing, since run whole they would
            // wait here to join again, asking a terminal.
            let unread = |said: &str| -> Result<&'static str, Unopened> {
                Err(Unopened::Missed(format!(
                    "`{said}`, which this machine's node says joins it, is no join over a \
                     link as this build reads one, so it isn't run"
                )))
            };
            // Round council-20261206T214342956-000066 (F28): the wrap
            // that joins again is left to the end that asked, which
            // hears its person's Ctrl+C.
            for (said, run, why) in [
                (nodes.as_str(), Ok(over_its_link), "the join over its link"),
                (NODES_OWN, Ok(unasked), "the join over its link alone"),
                (OVER_ITS_LINK, Ok(unasked), "words with no wrap"),
                (typed, Ok(passed), "no word past its options is changed"),
                (unwrapped, Ok(unwrapped), "a program's words, whole"),
                (
                    wrapped,
                    Ok(unwrapped),
                    "a program's words, their wrap left off",
                ),
                (bare, unread(bare), "a wrap round nothing"),
                (anothers, unread(anothers), "a wrap that names another hold"),
            ] {
                let stood = skiff_stands(Some(words(said)));
                assert_eq!(
                    opened_through(Ok(maker()), "kestrel", Some(&stood), TERNS),
                    run.map(words),
                    "what its node says joins that hold and nothing else: {why}"
                );
            }
        }

        // Round council-20261206T233916518-000071 (F1, F2, F4, F6):
        // the end that asked takes a try that ran as long as a join
        // that held for one, and waits only a second after it. A far
        // machine that takes no connection must end in half that,
        // which leaves this machine's own login its share, or the
        // waits to join again never grow.
        #[test]
        fn a_room_waits_on_a_far_machine_half_what_counts_as_a_join_that_held() {
            let stood = skiff_stands(Some(words(NODES_OWN)));
            let run = opened_through(Ok(maker()), "kestrel", Some(&stood), TERNS)
                .expect("its maker is served");
            let within = run
                .iter()
                .find_map(|word| word.strip_prefix("ConnectTimeout="))
                .and_then(|seconds| seconds.parse().ok())
                .map(std::time::Duration::from_secs)
                .expect("how long its SSH waits to be answered");
            assert!(
                within * 2 <= mycelium::rejoin::Waits::default().held,
                "{within:?} leaves no room under what counts as held"
            );
        }

        #[test]
        fn a_room_opens_no_session_for_a_machine_that_didnt_make_it() {
            let stood = skiff_stands(Some(words(NODES_OWN)));
            let unsaid = skiff_stands(None);
            let only = "this machine opens a session on another only for the machine that made it";
            let unmade = "kestrel is kept as the one that did on its own first word";
            for (maker, from, kept) in [
                (
                    Ok(maker()),
                    "osprey",
                    format!("{only}, which osprey isn't: kestrel is kept as that one"),
                ),
                (
                    Ok(maker()),
                    "Kestrel",
                    format!("{only}, which Kestrel isn't: kestrel is kept as that one"),
                ),
                (
                    Err(unmade.to_owned()),
                    "kestrel",
                    format!("{only}, and {unmade}"),
                ),
                (
                    Err(unmade.to_owned()),
                    "osprey",
                    format!("{only}, and {unmade}"),
                ),
            ] {
                // Round council-20261206T221624510-000067 (F18): one
                // sentence, whether the record names another machine
                // or names none, so which it is isn't told either.
                let said = format!(
                    "{only}, and it doesn't read {from} as that one now: why is kept among the \
                     keys it refused"
                );
                // Round council-20261206T214342956-000066 (F13, F23):
                // told the same whatever is held where, and nothing
                // of the record: neither which machine it names nor
                // how it came to.
                for (stood, machine, id) in [
                    (Some(&stood), "tern", "7bf12940"),
                    (Some(&stood), "tern", "00000000"),
                    (Some(&stood), "skiff", "7bf12940"),
                    (Some(&unsaid), "tern", "7bf12940"),
                    (None, "tern", "7bf12940"),
                ] {
                    assert_eq!(
                        opened_through(maker.clone(), from, stood, ("work", machine, id)),
                        Err(Unopened::Refused {
                            said: said.clone(),
                            kept: kept.clone(),
                        }),
                        "{from} asking for {id} on {machine} is given no road through"
                    );
                }
            }
        }

        #[test]
        fn a_room_says_which_of_the_hold_and_the_link_it_lacks() {
            let missed = |why: String| Err(Unopened::Missed(why));
            let unread = |machine: &str, id: &str| {
                missed(format!(
                    "this machine's node reads no session held as {id} on {machine}"
                ))
            };
            let opened = |stood: Option<&Stands>, machine: &str, id: &str| {
                opened_through(Ok(maker()), "kestrel", stood, ("work", machine, id))
            };
            let stood = skiff_stands(Some(words(NODES_OWN)));
            for (machine, id) in [("tern", "00000000"), ("heron", "7bf12940")] {
                assert_eq!(
                    opened(Some(&stood), machine, id),
                    unread(machine, id),
                    "a hold its node reads none of"
                );
            }
            assert_eq!(
                opened(None, "tern", "7bf12940"),
                unread("tern", "7bf12940"),
                "or reads nothing at all"
            );
            assert_eq!(
                opened(Some(&stood), "skiff", "7bf12940"),
                missed("skiff is this machine, which opens a session only on another".to_owned()),
                "its own holds are joined by no words a session wrote"
            );
            for unsaid in [None, Some(Vec::new())] {
                assert_eq!(
                    opened(Some(&skiff_stands(unsaid)), "tern", "7bf12940"),
                    missed(
                        "7bf12940 is held on tern, which no link of this machine's node reaches \
                         now"
                        .to_owned()
                    ),
                    "a hold it reads on a machine it says no words for"
                );
            }
        }

        // A node says no words for a session held as what is no
        // hold's id, whatever link reaches its machine, so a room
        // asked for one blamed a link that stood. A key's ask is held
        // to a hold's shape before this, and so is what `attach
        // --through` asks of a room: only the plain command typed by
        // hand, which holds its words to no shape, comes here with
        // such a word. One built before 8 December 2026 as this
        // room's node says its link's words for any hold, the hold
        // one word of them, and those were answered to be run: they
        // aren't either. A hold that is an id, eight digits of hex
        // or not, is answered by its link's words as before.
        #[test]
        fn a_room_blames_no_link_for_a_hold_that_is_no_holds_id() {
            let to_tern = Ssh {
                destination: "worker@192.0.2.7".to_owned(),
                options: words("HostKeyAlias=tern"),
                command: "mycelium".to_owned(),
                named: None,
                held: None,
                lined: None,
            };
            let stood = |held: &str, joins| Stands {
                sessions: vec![session("s-tern", "tern", Some(held), joins)],
                here: "skiff".to_owned(),
            };
            for held in ["self", "--host=x"] {
                let older = to_tern.joins("tern", &hold::start::attach_here("work", held));
                for joins in [None, Some(older)] {
                    assert_eq!(
                        said_to_join(&stood(held, joins), ("work", "tern", held)),
                        Err(format!(
                            "tern says a session is held as {held:?}, which is no hold's id, \
                             so no words join it through this machine"
                        )),
                        "the hold is what it lacks, and no link"
                    );
                }
            }
            let joins = to_tern.joins("tern", &hold::start::attach_here("work", "trial1"));
            let answered = said_to_join(&stood("trial1", Some(joins)), ("work", "tern", "trial1"));
            assert!(
                answered.is_ok_and(|words| !words.is_empty()),
                "an id that is no eight digits of hex is answered still"
            );
        }

        #[test]
        fn only_a_record_laid_as_the_room_was_made_names_its_maker() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let places = Places {
                quests: dir.path().join("quests"),
                scratch: dir.path().join("scratch"),
                home: dir.path().join("home"),
                state: dir.path().to_owned(),
            };
            assert_eq!(
                maker_laid(&places),
                Err("no machine is kept as the one that made this one".to_owned()),
                "no record names none"
            );

            std::fs::write(dir.path().join("made-by"), "kestrel\n").expect("written");
            assert_eq!(
                maker_laid(&places),
                Ok("kestrel".to_owned()),
                "one laid names it"
            );

            std::fs::write(dir.path().join("said-made-by"), "kestrel").expect("written");
            assert_eq!(
                maker_laid(&places),
                Err(
                    "kestrel is kept as the one that did on its own first word, which no hand \
                     has checked: one that knows its maker checks the name and takes the mark \
                     `said-made-by` away, with the node stopped"
                        .to_owned()
                ),
                "one kept on an end's first word names none, as a room beside may say it"
            );

            std::fs::remove_file(dir.path().join("made-by")).expect("removed");
            std::fs::create_dir(dir.path().join("made-by")).expect("made");
            assert!(
                maker_laid(&places).is_err_and(|why| why
                    .starts_with("the record of which machine made this one can't be read (")),
                "nor does one that can't be read"
            );
        }

        #[test]
        fn a_cell_is_asked_through_a_room_by_its_name_and_by_no_other_way_at_once() {
            let parsed = |said: &str| {
                let line = ["mycelium", "--realm", "work"];
                Command::try_parse_from(line.into_iter().chain(said.split(' ')))
                    .map_err(|error| error.kind())
                    .map(|parsed| parsed.action.expect("a command"))
            };
            let Ok(Action::Attach(asked)) = parsed("attach --through skiff tide pool") else {
                panic!("attach --through ROOM CELL is an attach");
            };
            assert_eq!(
                (asked.through.as_deref(), asked.id.join(" ")),
                (Some("skiff"), "tide pool".to_owned()),
                "the room, and every other word the cell's name"
            );
            assert!(
                tree(&Action::Attach(asked)).is_none(),
                "which no hold or cell here is joined for"
            );
            let bare = parsed("attach --through skiff").expect("it parses");
            assert!(
                tree(&bare).is_none(),
                "nor the cell that has needed its person longest"
            );
            for both in [
                "attach --through skiff --on tern 7bf12940",
                "attach --through skiff --host work-attended --session 0193-ab",
            ] {
                assert_eq!(
                    parsed(both).err(),
                    Some(clap::error::ErrorKind::ArgumentConflict),
                    "{both}"
                );
            }
        }
    }

    // Our council on the change that judged a socket by its folder
    // (000103 of 9 December 2026): a join by a cell's name, through a
    // room or not, and one of the cell that needs its person, run
    // first the words that what answers at the socket says, and
    // asked it whatever account it ran as. The system says the
    // account the far end of a connection runs as, so a join asks
    // nothing of another account's. No test can answer as another
    // account, so each has the join hold itself to be another.
    mod its_own_node {
        use std::io::{BufRead as _, BufReader, Write as _};
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::path::{Path, PathBuf};

        use serde_json::{Value, json};

        use super::super::{
            Keyed, KeysAsk, REFUSED_TAIL, Unopened, answer_asked, attach_named, attach_next,
            attach_through, dated_lately, hold_off, judged, keep_anothers, kept_asked_of,
            maker_kept, run_link, said_of, through_here,
        };
        use super::dialled;

        /// A folder of holds under `dir` that holds none.
        fn no_holds(dir: &Path) -> PathBuf {
            let held = dir.join("held");
            std::fs::create_dir(&held).expect("a folder of holds");
            held
        }

        /// This account, and another.
        fn accounts() -> (u32, u32) {
            let this = rustix::process::geteuid().as_raw();
            (this, this.wrapping_add(1))
        }

        #[test]
        fn a_join_by_a_cells_name_asks_nothing_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());
            let held = no_holds(dir.path());

            let refused = attach_named(&socket, "work", &held, "HARBOR", accounts().1)
                .expect_err("nothing is joined");

            said_as_anothers(&refused.to_string(), &socket, &heard);
        }

        #[test]
        fn a_join_of_the_cell_that_needs_its_person_asks_nothing_of_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());
            let held = no_holds(dir.path());

            let refused =
                attach_next(&socket, "work", &held, accounts().1).expect_err("nothing is joined");

            said_as_anothers(&refused.to_string(), &socket, &heard);
        }

        #[test]
        fn a_join_through_a_room_asks_nothing_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());

            let refused = attach_through("work", &socket, "skiff", "HARBOR", accounts().1)
                .expect_err("nothing is joined");

            said_as_anothers(&refused.to_string(), &socket, &heard);
        }

        /// What a socket's stand-in heard on a connection: the line
        /// it was asked, or none where the connection ended with
        /// nothing asked.
        type Heard = std::sync::mpsc::Receiver<Option<String>>;

        /// How long a test waits for the stand-in to say what it heard
        /// on a connection.
        const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

        /// The line a test asks of the stand-in itself, after what it
        /// tests has answered: connections are taken in the order
        /// they were made, so all that was heard before it is all the
        /// tested code made.
        const MARK: &str = "the test's own mark\n";

        /// A socket under `dir`, which is made this account's alone as
        /// a node's folder is, so no ask is refused for its folder;
        /// what answers there says of each connection what it heard,
        /// once that connection asked a line or ended, and answers
        /// nothing.
        fn hearing(dir: &Path) -> (PathBuf, Heard) {
            use std::os::unix::fs::PermissionsExt as _;

            let alone = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(dir, alone).expect("a folder of its own");
            let socket = dir.join("node.sock");
            let listener = UnixListener::bind(&socket).expect("a socket");
            let (says, heard) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                for asking in listener.incoming().map_while(Result::ok) {
                    let mut line = String::new();
                    let read = BufReader::new(asking).read_line(&mut line);
                    let asked = read.is_ok_and(|read| read > 0).then_some(line);
                    if says.send(asked).is_err() {
                        break;
                    }
                }
            });
            (socket, heard)
        }

        /// What the stand-in at `socket` heard on each connection made
        /// before this is called, in the order they were made: waited
        /// for, since it hears on a thread of its own, up to a mark
        /// this asks of it last.
        fn heard_until_now(socket: &Path, heard: &Heard) -> Vec<Option<String>> {
            let mut marks = UnixStream::connect(socket).expect("the stand-in is there");
            marks.write_all(MARK.as_bytes()).expect("a mark is asked");
            let mut before = Vec::new();
            loop {
                let asked = heard
                    .recv_timeout(PATIENCE)
                    .expect("the stand-in says what it heard on each connection");
                if asked.as_deref() == Some(MARK) {
                    return before;
                }
                before.push(asked);
            }
        }

        /// Holds that `said` names both accounts, and that what
        /// answers at `socket` was connected to once and asked
        /// nothing.
        fn said_as_anothers(said: &str, socket: &Path, heard: &Heard) {
            let (this, other) = accounts();
            assert!(
                said.contains(&format!(
                    "runs as account {this} and not this one's ({other})"
                )),
                "it says the account that answers and the one that asks: {said}"
            );
            assert_eq!(
                heard_until_now(socket, heard),
                [None],
                "what answers there is connected to once and asked nothing"
            );
        }

        /// A socket under `dir`, which is made this account's alone as
        /// [`hearing`]'s is; what answers there says of each
        /// connection what it heard, as [`hearing`]'s does, and
        /// answers each line it was asked with `answer`.
        fn answering(dir: &Path, answer: &'static str) -> (PathBuf, Heard) {
            use std::os::unix::fs::PermissionsExt as _;

            let alone = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(dir, alone).expect("a folder of its own");
            let socket = dir.join("node.sock");
            let listener = UnixListener::bind(&socket).expect("a socket");
            let (says, heard) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                for asking in listener.incoming().map_while(Result::ok) {
                    let mut line = String::new();
                    let mut asking = BufReader::new(asking);
                    let read = asking.read_line(&mut line);
                    let asked = read.is_ok_and(|read| read > 0).then_some(line);
                    if asked.is_some() {
                        let _ = writeln!(asking.get_mut(), "{answer}");
                    }
                    if says.send(asked).is_err() {
                        break;
                    }
                }
            });
            (socket, heard)
        }

        /// The networks that a command, and then a link's dialled end
        /// run as `account`, each read the node at `socket` guards.
        fn guarded_read(socket: &Path, account: u32) -> (Vec<String>, Vec<String>) {
            let command = super::super::guarded_by(socket);
            let end = super::super::guarded_by_its_node(socket, account, PATIENCE);
            (command.said().to_vec(), end.said().to_vec())
        }

        /// The one line an asker puts for the networks its node guards.
        const GUARDED_ASKED: &str = "{\"Guarded\":{}}\n";

        // A lead's ruling of 11 December 2026: which networks are
        // guarded is the word of the node of whoever judges a machine,
        // which a process apart from its node asks at its socket. Our
        // council on the first cut of that change (000001 of that day,
        // F1, F10 and F14): nothing held that an asker reads what its
        // node answers.
        #[test]
        fn a_command_and_a_dialled_end_each_read_the_networks_their_node_answers_in_its_order() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
            let (socket, heard) = answering(dir.path(), answer);

            let (command, end) = guarded_read(&socket, accounts().0);

            let said = ["moorage".to_owned(), "basin".to_owned()];
            assert_eq!(
                command, said,
                "a command reads what its node answers, or the stand-in was four seconds answering"
            );
            assert_eq!(
                end, said,
                "and so does a dialled end run as its node is, or the stand-in was four seconds answering"
            );
            let asked = Some(GUARDED_ASKED.to_owned());
            assert_eq!(
                heard_until_now(&socket, &heard),
                [asked.clone(), asked],
                "each on a connection of its own, asking the one line"
            );
        }

        #[test]
        fn a_dialled_end_asks_nothing_of_what_answers_as_another_account_and_reads_no_network() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let answer = r#"{"Ok":{"Guarded":["moorage","basin"]}}"#;
            let (socket, heard) = answering(dir.path(), answer);

            let (command, end) = guarded_read(&socket, accounts().1);

            let none: [String; 0] = [];
            assert_eq!(end, none, "the end reads no network of another account's");
            assert_eq!(
                command.len(),
                2,
                "where a command, which judges none, read two, or the stand-in was four seconds answering"
            );
            assert_eq!(
                heard_until_now(&socket, &heard),
                [Some(GUARDED_ASKED.to_owned()), None],
                "the command asked its line, and the end connected and asked nothing"
            );
        }

        #[test]
        fn an_asker_reads_a_refusal_another_answer_a_hang_up_and_no_node_as_no_network() {
            let none: [String; 0] = [];
            let asked = Some(GUARDED_ASKED.to_owned());
            for (what, answer) in [
                (
                    "refused",
                    r#"{"Err":"not a request: unknown variant `Guarded`, expected one of"}"#,
                ),
                ("answered something else", r#"{"Ok":"Present"}"#),
                ("answered a line that is no answer", "moorage"),
            ] {
                let dir = tempfile::tempdir().expect("a temporary folder");
                let (socket, heard) = answering(dir.path(), answer);
                let (command, end) = guarded_read(&socket, accounts().0);
                assert_eq!((command, end), (none.to_vec(), none.to_vec()), "{what}");
                assert_eq!(
                    heard_until_now(&socket, &heard),
                    [asked.clone(), asked.clone()],
                    "{what}: each asked the one line, once"
                );
            }

            let silent = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(silent.path());
            let (command, end) = guarded_read(&socket, accounts().0);
            assert_eq!((command, end), (none.to_vec(), none.to_vec()), "hung up on");
            assert_eq!(
                heard_until_now(&socket, &heard),
                [asked.clone(), asked],
                "and one that hangs up unanswering was asked it by each, once"
            );

            let nowhere = silent.path().join("no-node.sock");
            let (command, end) = guarded_read(&nowhere, accounts().0);
            assert_eq!(
                (command, end),
                (none.to_vec(), none.to_vec()),
                "where nothing serves at the socket"
            );
        }

        // Our council on the change that judged a join's node by its
        // account (000107 of 10 December 2026, F2 and F20), and the
        // owner's ruling of that day: a key's ask to open a session on
        // another machine through this one became the words this
        // machine's node says, read on connections nobody judged, the
        // socket's folder alone having been looked at. That is the
        // hole the change closed for a window's join. It asks nothing
        // of what answers as another account, and says no words to
        // run.
        #[test]
        fn a_keys_ask_through_this_machine_asks_nothing_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());
            let maker = Ok("kestrel".to_owned());

            let unopened = through_here(
                &socket,
                "work",
                accounts().1,
                (maker, "kestrel"),
                ("skiff", "5e551011"),
            )
            .expect_err("no words are said to run");

            let Unopened::Anothers { said, cause } = unopened else {
                panic!("its maker is missed a session for the account alone: {unopened:?}");
            };
            said_as_anothers(&said, &socket, &heard);
            assert_eq!(cause, anothers_said(), "with what was judged, bare");
        }

        // The same finding and ruling: before those words are read, a
        // key's ask reads which machine made this one from the folders
        // the node says it keeps, so what answers as another account
        // would name the record a maker is read from. It is asked
        // nothing either.
        #[test]
        fn a_keys_ask_reads_no_maker_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());

            let unread = maker_kept(&socket, accounts().1).expect_err("no record is read");

            said_as_anothers(&unread.to_string(), &socket, &heard);
        }

        /// The whole of what an asker of the other account says of what
        /// answers as this one.
        fn anothers_said() -> String {
            let (this, other) = accounts();
            format!(
                "what answers there runs as account {this} and not this one's ({other}), so it \
                 isn't asked"
            )
        }

        /// The refusals `state` keeps of keys, each line as the JSON it
        /// is, none where it keeps no file of them.
        fn refusals_kept(state: &Path) -> Vec<Value> {
            let kept = std::fs::read_to_string(state.join("refused-keys.jsonl"));
            let kept = kept.unwrap_or_default();
            (kept.lines())
                .map(|line| serde_json::from_str(line).expect("a JSON line"))
                .collect()
        }

        /// Asks, as kestrel's key pinned by a hand would of a command
        /// run as the other account, `asked` of the machine whose state
        /// folder is `state` and whose node's socket is `socket`: what
        /// the key is refused with.
        fn key_refused(state: &Path, socket: &Path, asked: &str) -> std::io::Error {
            refused_as(state, socket, "kestrel", asked)
        }

        /// Asks as [`key_refused`] does, as the key of the machine a
        /// hand's line names `from`.
        fn refused_as(state: &Path, socket: &Path, from: &str, asked: &str) -> std::io::Error {
            let ask = KeysAsk {
                original: Some(asked),
                way: None,
                account: accounts().1,
            };
            let key = (from.to_owned(), false);
            answer_asked(
                dialled(state, Some("skiff")),
                "work".to_owned(),
                socket.to_owned(),
                key,
                &ask,
            )
            .expect_err("the key is refused")
        }

        /// What a key asks for a link, and for a session on another
        /// machine opened through this one.
        const LINK: &str = "mycelium link --realm work";
        const THROUGH: &str = "mycelium --realm work attach --on tern 5e551011";

        // The owner's order of 10 December 2026 on our council 000109
        // (F1, F11, F18): a link read where its node keeps its folders,
        // and from 10 December the name of the machine that keeps
        // copies, on a connection judged by the socket's folder alone.
        // It asks nothing of what answers as another account, as a
        // key's ask to open a session on another machine doesn't.
        #[test]
        fn a_link_reads_no_folders_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());

            let refused = run_link(
                dialled(dir.path(), Some("skiff")),
                "work".to_owned(),
                socket.clone(),
                &Keyed::ByNone,
                (std::time::Duration::ZERO, PATIENCE),
                accounts().1,
            )
            .expect_err("no link is served");

            assert_eq!(refused.to_string(), anothers_said(), "all it says");
            said_as_anothers(&refused.to_string(), &socket, &heard);
        }

        // The same order: the word that holds a machine off reads where
        // its node keeps its own folder the same way, and keeps its
        // hold there.
        #[test]
        fn a_hold_laid_on_a_link_reads_no_folders_of_what_answers_as_another_account() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());
            let here = dialled(dir.path(), None);

            let refused = hold_off(here, &socket, "kestrel", 5, accounts().1)
                .expect_err("nothing is held off");

            assert_eq!(
                refused.to_string(),
                format!(
                    "nothing is held off, as this machine's node wasn't asked: {}",
                    anothers_said()
                ),
                "all it says"
            );
            said_as_anothers(&refused.to_string(), &socket, &heard);
        }

        // Our council 000109 (F5, F13) and the owner's order on it: a
        // key refused because another account answers at this
        // machine's node's socket was told so, and nothing on this
        // machine said it, where its person is the one who can end it.
        // It is kept among the keys refused, under the key's name and
        // quoting nothing the key sent, with the socket asked.
        #[test]
        fn a_key_refused_a_link_for_what_answers_at_its_node_is_kept_on_this_machine() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());

            let refused = key_refused(dir.path(), &socket, LINK);

            said_as_anothers(&refused.to_string(), &socket, &heard);
            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let why = format!("{} (asked at {})", anothers_said(), socket.display());
            assert_eq!(whys, [json!(why)], "one line, all of why and the socket");
            assert_eq!(
                (&kept[0]["from"], &kept[0]["asked"]),
                (&json!("kestrel"), &Value::Null),
                "under the key's name, quoting nothing it asked: {}",
                kept[0]
            );
        }

        // The same, where the key asked for a session on another
        // machine: the refusal it is told is kept whole.
        #[test]
        fn a_key_refused_a_session_through_here_for_what_answers_at_its_node_is_kept() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, heard) = hearing(dir.path());

            let refused = key_refused(dir.path(), &socket, THROUGH);

            let told = format!(
                "this machine opens no session on another now, as its node didn't say where it \
                 keeps the record of which machine made it: {}",
                anothers_said()
            );
            assert_eq!(refused.to_string(), told, "all the key is told");
            said_as_anothers(&told, &socket, &heard);
            let whys: Vec<_> = refusals_kept(dir.path())
                .iter()
                .map(|line| line["why"].clone())
                .collect();
            let why = format!("{told} (asked at {})", socket.display());
            assert_eq!(whys, [json!(why)], "one line, all the key was told");
        }

        // The owner's order has the line paced: a link refused is
        // dialled again within seconds, and a line a dial would grow
        // the file without bound. Our council 000111 of 10 December
        // 2026 (F4, F22): it was paced by all the key was told, which
        // holds the road it asked by, so a link's refusal and a
        // session's kept a line each, and, for the key of the machine
        // that made this one where what answers changed inside one
        // ask, the machine it asked a session on, a word of its own
        // choosing. One account answering at one socket is one thing
        // for this machine's person to end, whatever a key asked.
        #[test]
        fn a_key_refused_again_at_one_socket_is_kept_once_whatever_it_asked() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());

            for asked in [LINK, THROUGH, LINK, THROUGH] {
                key_refused(dir.path(), &socket, asked);
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let first = format!("{} (asked at {})", anothers_said(), socket.display());
            assert_eq!(whys, [json!(first)], "the first alone: {kept:?}");
        }

        // And only so lately: a line kept more than an hour before, or
        // dated ahead of now by a clock set back, hushes none.
        #[test]
        fn a_refusal_kept_over_an_hour_before_or_dated_ahead_hushes_none() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            key_refused(dir.path(), &socket, LINK);
            let file = dir.path().join("refused-keys.jsonl");
            let first = refusals_kept(dir.path()).remove(0);
            let now = jiff::Timestamp::now();
            let hour = jiff::SignedDuration::from_mins(61);

            for (at, dated) in [(now - hour, "over an hour before"), (now + hour, "ahead")] {
                let mut line = first.clone();
                line["at"] = json!(at.to_string());
                std::fs::write(&file, format!("{line}\n")).expect("the line is dated");

                key_refused(dir.path(), &socket, LINK);

                let kept = refusals_kept(dir.path()).len();
                assert_eq!(kept, 2, "a line dated {dated} hushes none");
            }
        }

        // Our council 000111 of 10 December 2026 (F1) and a mutant
        // laid by hand that lived: a line kept of one key hushes none
        // of another's, which is another machine's to end.
        #[test]
        fn two_keys_refused_at_one_socket_are_each_kept_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());

            for from in ["kestrel", "osprey", "kestrel", "osprey"] {
                refused_as(dir.path(), &socket, from, LINK);
            }

            let kept = refusals_kept(dir.path());
            let froms: Vec<_> = kept.iter().map(|line| line["from"].clone()).collect();
            assert_eq!(
                froms,
                [json!("kestrel"), json!("osprey")],
                "one a key: {kept:?}"
            );
        }

        // The same round (F7) and another such mutant: a line that
        // quotes something a key asked is a refusal of what it asked,
        // kept each time it asks, and says nothing of what answers at
        // the node's socket, so it hushes none.
        #[test]
        fn a_line_kept_of_something_a_key_asked_hushes_no_refusal_for_its_node() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            key_refused(dir.path(), &socket, LINK);
            let mut line = refusals_kept(dir.path()).remove(0);
            line["asked"] = json!(LINK);
            let file = dir.path().join("refused-keys.jsonl");
            std::fs::write(&file, format!("{line}\n")).expect("the line quotes an ask");

            key_refused(dir.path(), &socket, LINK);

            let kept = refusals_kept(dir.path());
            assert_eq!(kept.len(), 2, "kept beside it: {kept:?}");
        }

        // A keeper's gap on that change: a name or a refusal past what
        // a line keeps of each is held to what the line keeps, or each
        // dial of such a key would keep a line. The socket ends why,
        // so a cut in its middle keeps it.
        #[test]
        fn a_key_whose_name_or_refusal_is_past_what_a_line_keeps_is_kept_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            let long = "k".repeat(300);
            let told = std::io::Error::other("w".repeat(3000));

            for _ in 0..2 {
                refused_as(dir.path(), &socket, &long, LINK);
                keep_anothers(dir.path(), "kestrel", &socket, &told);
            }

            let kept = refusals_kept(dir.path());
            let names: Vec<_> = (kept.iter())
                .map(|line| line["from"].as_str().expect("from").len())
                .collect();
            assert_eq!(names, [200, 7], "one of each, the name cut: {kept:?}");
            let why = kept[1]["why"].as_str().expect("why");
            let asked_at = format!(" (asked at {})", socket.display());
            assert!(why.ends_with(&asked_at), "a why cut ends on it: {why}");
            assert_eq!(why.chars().count(), 2048, "cut to what a line keeps");
        }

        // What answers at another socket is another thing to end, as
        // a machine in two realms has: a line kept of one hushes
        // none of the other.
        #[test]
        fn a_key_refused_at_two_sockets_is_kept_once_a_socket() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            // Each stand-in is kept hearing to the end. One whose
            // hearer is dropped stops at its first connection, and
            // the ask after it waits a link's twenty seconds for a
            // node and is refused for want of one, which is kept
            // nowhere: until 11 December 2026 this case dropped
            // both, so its second round held the count for that
            // cause and took forty seconds.
            let stood = ["one", "other"].map(|name| {
                let folder = dir.path().join(name);
                std::fs::create_dir(&folder).expect("a folder for a socket");
                hearing(&folder)
            });
            let sockets = stood.each_ref().map(|(socket, _)| socket.clone());

            for socket in sockets.iter().chain(&sockets) {
                let refused = key_refused(dir.path(), socket, LINK).to_string();
                assert_eq!(refused, anothers_said(), "each for the account there");
            }
            for (socket, heard) in &stood {
                assert_eq!(
                    heard_until_now(socket, heard),
                    [None, None],
                    "each ask reached what answers there and asked it nothing"
                );
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let asked_at = sockets.map(|socket| {
                json!(format!(
                    "{} (asked at {})",
                    anothers_said(),
                    socket.display()
                ))
            });
            assert_eq!(whys, asked_at, "one a socket, in the order asked");
        }

        // Another gap of that keeper's: the line is looked for in the
        // file's end alone, so one that other refusals pushed out of
        // it hushes none, and the file grows by what they write.
        #[test]
        fn a_refusal_pushed_out_of_the_files_end_hushes_none() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            key_refused(dir.path(), &socket, LINK);
            let file = dir.path().join("refused-keys.jsonl");
            let ours = std::fs::read_to_string(&file).expect("the line kept");
            let others = json!({ "from": "osprey", "asked": LINK, "why": "w".repeat(1000) });
            let fills = usize::try_from(REFUSED_TAIL).expect("it fits") / 1000 + 1;
            let theirs = format!("{others}\n").repeat(fills);
            std::fs::write(&file, ours + &theirs).expect("other refusals fill the end");

            key_refused(dir.path(), &socket, LINK);

            let kept = refusals_kept(dir.path());
            let ours = kept.iter().filter(|line| line["from"] == "kestrel");
            assert_eq!(ours.count(), 2, "kept again past the end read");
        }

        // Our council 000113 of 10 December 2026 (F7): the case above
        // fills the end by the constant it reads, so it holds whatever
        // the constant says. The page says 64 kilobytes: a line sixty
        // thousand bytes from the file's end still hushes, and one
        // sixty-six thousand from it hushes none.
        #[test]
        fn a_refusal_is_looked_for_in_the_files_last_64_kilobytes() {
            let others = json!({ "from": "osprey", "asked": LINK, "why": "w".repeat(1000) });
            let theirs = format!("{others}\n");

            for (after, ours_kept) in [(60_000, 1), (66_000, 2)] {
                let dir = tempfile::tempdir().expect("a temporary folder");
                let (socket, _heard) = hearing(dir.path());
                key_refused(dir.path(), &socket, LINK);
                let file = dir.path().join("refused-keys.jsonl");
                let ours = std::fs::read_to_string(&file).expect("the line kept");
                let filled = theirs.repeat(after / theirs.len() + 1);
                std::fs::write(&file, ours + &filled).expect("other refusals after it");

                key_refused(dir.path(), &socket, LINK);

                let kept = refusals_kept(dir.path());
                let ours = kept.iter().filter(|line| line["from"] == "kestrel");
                assert_eq!(ours.count(), ours_kept, "{after} bytes from the end");
            }
        }

        // A mutant laid by hand on that change that lived: the socket
        // is looked for at why's end, where this machine writes it. A
        // line whose why says more after it is no line this machine
        // kept of that socket, so it hushes none.
        #[test]
        fn a_line_whose_why_says_more_after_the_socket_hushes_none() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            key_refused(dir.path(), &socket, LINK);
            let mut line = refusals_kept(dir.path()).remove(0);
            let why = line["why"].as_str().expect("why").to_owned();
            line["why"] = json!(format!("{why}, and more"));
            let file = dir.path().join("refused-keys.jsonl");
            std::fs::write(&file, format!("{line}\n")).expect("the line says more");

            key_refused(dir.path(), &socket, LINK);

            let kept = refusals_kept(dir.path());
            assert_eq!(kept.len(), 2, "kept beside it: {kept:?}");
        }

        // A keeper's gap on that change: the case that asks twice asks
        // for a link first. A session refused first hushes a link after
        // it the same, and what is kept is what the session was told.
        #[test]
        fn a_session_refused_first_at_one_socket_hushes_a_link_after_it() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());

            let told = key_refused(dir.path(), &socket, THROUGH).to_string();
            key_refused(dir.path(), &socket, LINK);

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let why = format!("{told} (asked at {})", socket.display());
            assert_eq!(whys, [json!(why)], "the session's alone: {kept:?}");
        }

        // Another: a line keeps a name's first 200 characters, so two
        // keys whose names agree that far are one name to the file,
        // and a line of one hushes the other. A name is what a hand's
        // line gives its key, never a word of the key's own.
        #[test]
        fn two_keys_whose_names_agree_as_far_as_a_line_keeps_hush_each_other() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _heard) = hearing(dir.path());
            let alike = "k".repeat(200);

            for ends in ["a", "b"] {
                refused_as(dir.path(), &socket, &format!("{alike}{ends}"), LINK);
            }

            let kept = refusals_kept(dir.path());
            let froms: Vec<_> = kept.iter().map(|line| line["from"].clone()).collect();
            assert_eq!(froms, [json!(alike)], "one line for the two: {kept:?}");
        }

        // Another: where the system's own error is long, what a key is
        // told is past what a line keeps and is cut in its middle,
        // and the socket's path is as long as Linux lets one be. The
        // line still ends on the socket whole, so a second is hushed.
        #[test]
        fn a_refusal_cut_in_its_middle_at_the_longest_socket_is_kept_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = PathBuf::from(format!("/{}", "s".repeat(107)));

            for _ in 0..2 {
                let unsaid = std::io::Error::other("e".repeat(3000));
                let refused = judged(Err(unsaid), 7).expect_err("no account is said");
                keep_anothers(dir.path(), "kestrel", &socket, &refused);
            }

            let kept = refusals_kept(dir.path());
            assert_eq!(kept.len(), 1, "the second hushed: {kept:?}");
            let why = kept[0]["why"].as_str().expect("why");
            let asked_at = format!(" (asked at {})", socket.display());
            assert!(why.ends_with(&asked_at), "a why cut ends on it: {why}");
            assert_eq!(why.chars().count(), 2048, "cut to what a line keeps");
        }

        // What answers there is one thing to end however a refusal
        // says it: bare to a link, and to a session after where the
        // record of its maker is kept, or around the machine it asked
        // one on, a word of its own choosing.
        #[test]
        fn one_account_refused_in_other_words_around_it_is_kept_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node.sock");
            let another = || judged(Ok(7001), 7000).expect_err("another account's");
            let around = [
                another().to_string(),
                format!(
                    "its node didn't say where it keeps the record: {}",
                    another()
                ),
                format!(
                    "its node didn't say ({}), so none on tern is opened",
                    another()
                ),
                format!(
                    "its node didn't say ({}), so none on wren is opened",
                    another()
                ),
            ];

            for said in around {
                let refused = said_of(&another(), std::io::ErrorKind::Other, said);
                keep_anothers(dir.path(), "kestrel", &socket, &refused);
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let first = format!("{} (asked at {})", another(), socket.display());
            assert_eq!(whys, [json!(first)], "the first alone: {kept:?}");
        }

        // The owner's order of 10 December 2026 on our council 000113
        // (F11, F14): paced by the socket alone, a line kept of one
        // account hushed every other for the hour. This machine's
        // person ends what answered as one account, another answers
        // there inside the hour, and nothing kept it: the one thing
        // they could end had changed, unsaid. What was judged of what
        // answers is paced beside the socket, so a change is kept at
        // once, and each account once.
        #[test]
        fn an_account_that_changes_at_one_socket_within_the_hour_is_kept_at_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node.sock");
            let answers = |by: u32| judged(Ok(by), 7000).expect_err("another account's");

            for by in [7001, 7002, 7001, 7002] {
                keep_anothers(dir.path(), "kestrel", &socket, &answers(by));
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let kept_of = |by| json!(format!("{} (asked at {})", answers(by), socket.display()));
            assert_eq!(whys, [kept_of(7001), kept_of(7002)], "one an account");
        }

        // The security seat's row of 10 December 2026 and the
        // owner's order on it: the name a key's line gives and the
        // socket asked at were kept as given. Kept escaped, they are
        // compared escaped, or a name with a control in it would
        // keep a line a dial.
        #[test]
        fn a_name_and_a_socket_with_controls_are_kept_escaped_and_once_in_the_hour() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node\u{1b}.sock");
            let another = || judged(Ok(7001), 7000).expect_err("another account's");

            for _ in 0..2 {
                keep_anothers(dir.path(), "kes\u{1b}[2Jtrel", &socket, &another());
            }

            let kept = refusals_kept(dir.path());
            let ends =
                |line: &Value| (line["why"].as_str()).map(|why| why.ends_with("node\\u{1b}.sock)"));
            let said: Vec<_> = (kept.iter())
                .map(|line| (line["from"].clone(), ends(line)))
                .collect();
            assert_eq!(
                said,
                [(json!("kes\\u{1b}[2Jtrel"), Some(true))],
                "one line, each as a refusal says it: {kept:?}"
            );
        }

        // The same order: an account is told from one whose number
        // opens or ends its own, in whichever order they answer.
        #[test]
        fn an_account_whose_number_opens_anothers_is_kept_beside_it() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node.sock");
            let answers = |by: u32| judged(Ok(by), 7000).expect_err("another account's");

            for by in [700, 7001, 70, 1700, 700, 7001] {
                keep_anothers(dir.path(), "kestrel", &socket, &answers(by));
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = kept.iter().map(|line| line["why"].clone()).collect();
            let kept_of = |by| json!(format!("{} (asked at {})", answers(by), socket.display()));
            assert_eq!(whys, [700, 7001, 70, 1700].map(kept_of), "one an account");
        }

        // And an end the system says no account of is another thing to
        // end than an account's, and than one it says none of for
        // another reason: each is kept at once, and once.
        #[test]
        fn an_end_of_no_account_is_kept_beside_an_accounts_and_once_a_reason() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node.sock");
            let shut = "the socket is shut";
            let unsaid = [
                None,
                Some("no credentials here"),
                Some(shut),
                Some(shut),
                None,
            ];

            for unsaid in unsaid {
                let by = unsaid.map_or(Ok(7001), |why| Err(std::io::Error::other(why)));
                let refused = judged(by, 7000).expect_err("it isn't this account's");
                keep_anothers(dir.path(), "kestrel", &socket, &refused);
            }

            let kept = refusals_kept(dir.path());
            let whys: Vec<_> = (kept.iter())
                .map(|line| line["why"].as_str().expect("why").to_owned())
                .collect();
            let told = [
                "what answers there runs as account 7001 and not this one's (7000), so it isn't \
                 asked",
                "what answers there runs as no account the system says (no credentials here), so \
                 it isn't asked",
                "what answers there runs as no account the system says (the socket is shut), so \
                 it isn't asked",
            ];
            let asked_at = format!(" (asked at {})", socket.display());
            assert_eq!(whys, told.map(|told| format!("{told}{asked_at}")));
        }

        // Where what was judged is past what a line keeps, its opening
        // is what is paced: a long reason that changes there is kept at
        // once too.
        #[test]
        fn a_reason_cut_in_its_middle_that_changes_in_its_opening_is_kept_at_once() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = dir.path().join("node.sock");

            for opens in ["e", "f", "e", "f"] {
                let unsaid = std::io::Error::other(opens.repeat(3000));
                let refused = judged(Err(unsaid), 7).expect_err("no account is said");
                keep_anothers(dir.path(), "kestrel", &socket, &refused);
            }

            let kept = refusals_kept(dir.path());
            assert_eq!(kept.len(), 2, "one a reason: {kept:?}");
        }

        // And the hour's edge, which that change held at sixty-one
        // minutes alone: a line is dated lately from a second inside
        // the hour before until now, and not the hour before to the
        // second, nor a second ahead, nor where it says no time.
        #[test]
        fn a_line_is_dated_lately_inside_the_hour_before_and_never_ahead() {
            let now: jiff::Timestamp = "2026-12-10T04:00:00Z".parse().expect("a time");
            let lately = |at: jiff::Timestamp| dated_lately(&json!({ "at": at.to_string() }), now);
            let hour = jiff::SignedDuration::from_hours(1);
            let second = jiff::SignedDuration::from_secs(1);

            assert!(lately(now), "dated now");
            assert!(lately(now - hour + second), "a second inside the hour");
            assert!(!lately(now - hour), "the hour before to the second");
            assert!(!lately(now + second), "a second ahead");
            assert!(!dated_lately(&json!({ "at": "lately" }), now), "no time");
            assert!(!dated_lately(&json!({}), now), "undated");
        }

        // Our council 000109 (F2, F15): an end the system says no
        // account of is asked nothing, and was said by the system's
        // error alone, which a key read as its node's.
        #[test]
        fn an_end_the_system_says_no_account_of_is_said_as_that() {
            let unsaid = std::io::Error::other("no credentials here");

            let refused = judged(Err(unsaid), 7).expect_err("it isn't judged this account's");

            assert_eq!(
                refused.to_string(),
                "what answers there runs as no account the system says (no credentials here), so \
                 it isn't asked"
            );
            assert_eq!(refused.kind(), std::io::ErrorKind::PermissionDenied);
            assert!(judged(Ok(7), 7).is_ok(), "its own account is asked");
        }

        // `holds kept` says what a node brings back after a boot, and
        // a hand or an agent acts on its word, so whose word it is is
        // judged before anything is asked. On 10 December 2026 a
        // socket another account laid under the temporary folder,
        // where a command given no runtime folder looks, said nothing
        // was kept and was believed. No whole run can hold this, since
        // a test serves no socket as another account, so each arm of
        // the judgement is held here: the asker's own account and
        // root's are asked; root asks another's only where it chose
        // the place; and no other end is asked, one the system says
        // no account of among them, even of root where it chose.
        #[test]
        fn holds_kept_asks_its_own_account_root_and_what_root_chose_and_no_other() {
            let by = |account: u32| Ok(account);
            let unsaid = || Err(std::io::Error::other("no credentials here"));
            let another = |this: u32| {
                format!(
                    "what answers there runs as account 7001 and not this one's ({this}), so \
                     it isn't asked"
                )
            };

            assert!(kept_asked_of(by(7000), 7000, false).is_ok(), "its own");
            assert!(kept_asked_of(by(0), 7000, false).is_ok(), "root's");
            assert!(kept_asked_of(by(0), 0, false).is_ok(), "root of root");
            assert!(kept_asked_of(by(7001), 0, true).is_ok(), "root chose");

            // Each refusal is one of permission, which is what a
            // caller reading the kind takes for «not asked».
            let denied = std::io::ErrorKind::PermissionDenied;
            let found = kept_asked_of(by(7001), 0, false).expect_err("root only found it");
            assert_eq!(found.to_string(), another(0));
            assert_eq!(found.kind(), denied, "root only found it");
            let named = kept_asked_of(by(7001), 7000, true).expect_err("named by no root");
            assert_eq!(named.to_string(), another(7000));
            assert_eq!(named.kind(), denied, "named by no root");
            let looked = kept_asked_of(by(7001), 7000, false).expect_err("another's");
            assert_eq!(looked.to_string(), another(7000));
            assert_eq!(looked.kind(), denied, "another's");
            for (this, placed) in [(0, true), (0, false), (7000, true), (7000, false)] {
                let refused = kept_asked_of(unsaid(), this, placed).expect_err("no account");
                assert_eq!(
                    refused.to_string(),
                    "what answers there runs as no account the system says (no credentials \
                     here), so it isn't asked",
                    "asked as {this}, chosen {placed}"
                );
                assert_eq!(refused.kind(), denied, "asked as {this}, chosen {placed}");
            }
        }
    }

    /// What a journal listening on `socket` has taken, each entry whole.
    fn journalled(journal: &std::os::unix::net::UnixDatagram) -> Vec<String> {
        journal
            .set_nonblocking(true)
            .expect("a journal that says when it holds no more");
        let mut entry = vec![0; 4096];
        let mut said = Vec::new();
        while let Ok(read) = journal.recv(&mut entry) {
            said.push(String::from_utf8_lossy(&entry[..read]).into_owned());
        }
        said
    }

    // A hosted seat's window failed as it joined and closed, and only
    // the window had said why (10 December 2026).
    #[test]
    fn an_attach_that_breaks_is_said_in_the_journal_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = std::os::unix::net::UnixDatagram::bind(&socket).expect("a journal listening");
        super::break_journalled(
            &super::SystemJournal::at(&socket),
            "harbour",
            "harbour-attended",
            "tern",
            &Err(io::Error::other("the host broke its frames")),
        );
        let said = journalled(&journal);
        let [entry] = said.as_slice() else {
            panic!("one entry, not {said:?}");
        };
        for field in [
            "PRIORITY=3\n",
            "MYCELIUM_REALM=harbour\n",
            "MYCELIUM_HOST=harbour-attended\n",
            "MYCELIUM_SESSION=tern\n",
            "MYCELIUM_BROKE=the host broke its frames\n",
        ] {
            assert!(entry.contains(field), "{field:?} in {entry:?}");
        }
    }

    // Each way a host lets a window go is said in the window in the
    // host's own words and is no fault, a host that can't be reached
    // among them, which its holder waits out.
    #[test]
    fn an_attach_its_host_let_go_is_not_said_in_the_journal() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = std::os::unix::net::UnixDatagram::bind(&socket).expect("a journal listening");
        for left in [
            super::hosted_attach::Left::Released,
            super::hosted_attach::Left::Unreachable,
            super::hosted_attach::Left::Detached("the conversation closed".to_owned()),
        ] {
            super::break_journalled(
                &super::SystemJournal::at(&socket),
                "harbour",
                "harbour-attended",
                "tern",
                &Ok(left),
            );
        }
        assert_eq!(journalled(&journal), Vec::<String>::new());
    }

    /// An ask of a worker socket that is given a bound gives up once
    /// that long has passed with its answer not whole, though a
    /// little more of it keeps coming: what answers here says a byte
    /// of an answer every few milliseconds and never its end, for
    /// a hundred times the bound, and then hangs up. Bounded for each
    /// read alone, as it was until 11 December 2026, the ask read on
    /// to the hang-up, so a start waited on `holds self stood` for as
    /// long as its node kept saying a little (the owner's order of
    /// 10 December 2026 on our read of the three timed asks).
    #[test]
    fn an_ask_of_a_worker_gives_up_on_an_answer_still_coming_past_its_bound() {
        use std::io::{BufRead as _, Write as _};
        use std::time::Duration;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("worker.sock");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("a socket to answer at");
        // Whether the asker had hung up before the last byte was said.
        let says = std::thread::spawn(move || {
            let (mut caller, _) = listener.accept().expect("an asker");
            let mut ask = String::new();
            let read = io::BufReader::new(&caller).read_line(&mut ask);
            read.expect("its ask is read");
            for _ in 0..2000 {
                if caller.write_all(b" ").is_err() {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            false
        });
        let ask = serde_json::json!({"StoodOwn": {}});
        let within = Some(Duration::from_millis(100));

        let asked = super::asked_of_worker_within(&socket, &ask, within);

        let kind = asked.expect_err("no answer came whole").kind();
        assert!(
            matches!(kind, io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock),
            "it gave up for its bound, not at the hang-up: {kind:?}"
        );
        let left = says.join().expect("what answered ends");
        assert!(left, "and before what answered had said its last");
    }

    /// A join by a hold's id where nothing is held as it, and what
    /// this machine's node says of the session a boot ended in that
    /// hold. Joel, 10 December 2026, of the windows his machine's
    /// restart had ended: «i could not load the buffers with them at
    /// all, i got an error».
    mod returns {
        use std::io::{BufRead as _, BufReader, Write as _};
        use std::os::unix::net::UnixListener;
        use std::path::{Path, PathBuf};
        use std::sync::mpsc::{Receiver, channel};

        use serde_json::{Value, json};

        use super::super::attach_named;

        /// The hold the boot ended the session in.
        const WAS: &str = "0e500e50";

        /// What a join by that hold's id said before a node said
        /// anything of a return, and says where it says nothing.
        const UNHELD: &str = "nothing is held as 0e500e50; `mycelium holds` lists what is; a \
                              word shaped as a hold's id names a hold alone, so no cell was \
                              looked for";

        /// A node at a socket in `dir` ([`node_listing`]) whose
        /// sessions are one, on skiff, titled `title`,
        /// whose row says `returning` of its return where that is
        /// anything.
        fn node_saying(dir: &Path, title: &str, returning: Option<Value>) -> PathBuf {
            let mut session = json!({
                "id": "0193-5e55",
                "address": "5E55AB",
                "machine": "skiff",
                "title": title,
                "groups": [],
                "state": "idle",
                "at": "2026-12-10T23:20:00Z",
            });
            if let Some(returning) = returning {
                session["returning"] = returning;
            }
            node_listing(dir, &json!([session]))
        }

        /// A node of skiff at a socket in `dir` that answers each
        /// asker's line ([`node_as`]): `sessions` to one that asks
        /// its sessions, and its machine to one that asks that.
        fn node_listing(dir: &Path, sessions: &Value) -> PathBuf {
            node_as(dir, Its::Machine("skiff"), sessions).0
        }

        /// What a stand-in node says to one that asks its machine.
        #[derive(Clone, Copy)]
        enum Its<'name> {
            /// That it is this machine.
            Machine(&'name str),
            /// Nothing: it hangs up.
            Silence,
            /// Nothing, for as long as the tests run: its asker is
            /// left to wait.
            Wait,
        }

        /// A node at a socket in `dir` that answers each asker's
        /// line for as long as the tests run, and each line it was
        /// asked, as it was asked it: `sessions` to one that asks
        /// its sessions, what `its` says to one that asks its
        /// machine, and nothing to any other.
        fn node_as(dir: &Path, its: Its, sessions: &Value) -> (PathBuf, Receiver<String>) {
            let socket = dir.join("node.sock");
            let listening = UnixListener::bind(&socket).expect("a socket to answer at");
            let sessions = format!("{}\n", json!({"Ok": {"Sessions": sessions}}));
            let machine = match its {
                Its::Machine(name) => {
                    let machine = json!({
                        "name": name,
                        "measured_at": "2026-12-05T21:00:00Z",
                        "state": "ready",
                        "arch": "x86_64",
                        "cpu": {},
                    });
                    Some(format!("{}\n", json!({"Ok": {"Machine": machine}})))
                }
                Its::Silence | Its::Wait => None,
            };
            let waits = matches!(its, Its::Wait);
            let (asked, heard) = channel();
            std::thread::spawn(move || {
                let mut waiting = Vec::new();
                for one in listening.incoming() {
                    let Ok(mut one) = one else { return };
                    let mut line = String::new();
                    let _ = BufReader::new(&one).read_line(&mut line);
                    let line = line.trim_end();
                    let _ = asked.send(line.to_owned());
                    let answer = match line {
                        r#""Sessions""# => Some(&sessions),
                        r#""Machine""# => machine.as_ref(),
                        _ => None,
                    };
                    match answer {
                        Some(answer) => {
                            let _ = one.write_all(answer.as_bytes());
                        }
                        None if waits => waiting.push(one),
                        None => {}
                    }
                }
            });
            (socket, heard)
        }

        /// This account.
        fn this() -> u32 {
            rustix::process::geteuid().as_raw()
        }

        /// What a join by the hold's id is refused with at `socket`,
        /// which it holds to run as `account`, where nothing is held
        /// as it in a folder of `dir`.
        fn refused_at(dir: &Path, socket: &Path, account: u32) -> String {
            let held = dir.join("held");
            std::fs::create_dir_all(&held).expect("a folder of holds");
            attach_named(socket, "harbour", &held, WAS, account)
                .expect_err("nothing is held as it")
                .to_string()
        }

        /// What a join by the hold's id is refused with, where the
        /// node's one session, titled `title`, says `returning`.
        fn refused(title: &str, returning: Option<Value>) -> String {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = node_saying(dir.path(), title, returning);
            refused_at(dir.path(), &socket, this())
        }

        /// The row of a session of skiff at `address`, titled Harbour
        /// work, that says it is held as `held` and stood in the
        /// holds `before` before.
        fn stood(address: &str, held: &str, before: &[&str]) -> Value {
            json!({
                "id": format!("0193-{}", address.to_lowercase()),
                "address": address,
                "machine": "skiff",
                "title": "Harbour work",
                "groups": [],
                "state": "idle",
                "at": "2026-12-10T23:20:00Z",
                "held": held,
                "held_before": before,
            })
        }

        /// What a join by the hold's id is refused with, where the
        /// node's sessions are `sessions`.
        fn refused_among(sessions: &Value) -> String {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = node_listing(dir.path(), sessions);
            refused_at(dir.path(), &socket, this())
        }

        /// Keeps in `held` that the hold `id` was killed as a boot
        /// kills one, showing nothing.
        fn killed(held: &Path, id: &str) {
            let ended = mycelium::hold::outcome::Outcome {
                id: id.to_owned(),
                command: vec!["pi".to_owned()],
                since: "2026-12-10T19:00:00Z".to_owned(),
                at: "2026-12-10T23:16:00Z".to_owned(),
                code: None,
                signal: Some(15),
                tail: Vec::new(),
                asked: false,
                typed: false,
                pid: None,
                counted: None,
            };
            mycelium::hold::outcome::write(held, &ended).expect("it is kept");
        }

        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_the_hold_its_session_is_held_as_now() {
            let why = "a hold on its machine runs it already";
            let runs = json!({"state": "let-go", "was": WAS, "hold": "7bf12940", "why": why});
            assert_eq!(
                refused("Harbour work", Some(runs)),
                format!(
                    "{UNHELD}; its session 5E55AB (Harbour work) is begun again by nothing on \
                     this machine: {why}; it is held as 7bf12940, which `mycelium attach \
                     7bf12940` joins"
                ),
                "let go, as a hold runs it already"
            );
        }

        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_how_its_sessions_return_stands() {
            let who = "its session 5E55AB (Harbour work)";
            let begun = json!({"state": "asked", "was": WAS});
            assert_eq!(
                refused("Harbour work", Some(begun)),
                format!(
                    "{UNHELD}; {who} was begun again after the boot that ended it, and no hold \
                     here says yet that it resumes it"
                ),
                "begun again, and no hold resumes it yet"
            );
            let why = "its machine's node hasn't begun it yet";
            let waits = json!({"state": "waits", "was": WAS, "why": why});
            assert_eq!(
                refused("Harbour work", Some(waits)),
                format!(
                    "{UNHELD}; {who} is to be begun again after the boot that ended it and \
                     isn't yet: {why}"
                ),
                "not begun yet"
            );
            let why = "its start was refused, and it isn't asked again until this machine restarts";
            let failed = json!({"state": "failed", "was": WAS, "why": why});
            assert_eq!(
                refused("Harbour work", Some(failed)),
                format!("{UNHELD}; {who} isn't begun again after the boot that ended it: {why}"),
                "refused for good"
            );
            let why = "it was moved to another machine";
            let gone = json!({"state": "let-go", "was": WAS, "why": why});
            assert_eq!(
                refused("Harbour work", Some(gone)),
                format!("{UNHELD}; {who} is begun again by nothing on this machine: {why}"),
                "let go"
            );
        }

        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_no_words_for_a_hold_that_is_no_holds_id() {
            let odd = json!({"state": "asked", "was": WAS, "hold": "../7bf12940"});
            assert_eq!(
                refused("Harbour work", Some(odd)),
                format!(
                    "{UNHELD}; its session 5E55AB (Harbour work) was begun again after the boot \
                     that ended it, and no hold here says yet that it resumes it"
                ),
                "a hold that is no hold's id is said as none"
            );
            let long = "a".repeat(200);
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused(&long, Some(waits)),
                format!(
                    "{UNHELD}; its session 5E55AB ({}) is to be begun again after the boot that \
                     ended it and isn't yet",
                    "a".repeat(80)
                ),
                "a title is said as far as eighty letters"
            );
        }

        // A hold that ended saying how is found by its own word, on
        // another road of the join than one nothing is kept of: what
        // is said of how it ended stays whole, and the return after.
        #[test]
        fn a_join_of_a_hold_that_says_how_it_ended_says_its_sessions_return_after_that() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let held = dir.path().join("held");
            std::fs::create_dir(&held).expect("a folder of holds");
            let ended = mycelium::hold::outcome::Outcome {
                id: WAS.to_owned(),
                command: vec!["pi".to_owned()],
                since: "2026-12-10T19:00:00Z".to_owned(),
                at: "2026-12-10T23:16:00Z".to_owned(),
                code: None,
                signal: Some(15),
                tail: Vec::new(),
                asked: false,
                typed: false,
                pid: None,
                counted: None,
            };
            mycelium::hold::outcome::write(&held, &ended).expect("it is kept");
            let returns = json!({"state": "waits", "was": WAS});
            let socket = node_saying(dir.path(), "Harbour work", Some(returns));
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                "nothing is held as 0e500e50: it was killed by signal 15 at \
                 2026-12-10T23:16:00Z, showing nothing; its session 5E55AB (Harbour work) is \
                 to be begun again after the boot that ended it and isn't yet",
                "how the hold ended, then its session's return"
            );
        }

        // Our council 000163: every stand-in said one titled session,
        // so nothing held that the row is found among others, nor
        // what a session of no title goes by.
        #[test]
        fn a_join_of_a_hold_a_boot_ended_finds_its_session_among_the_nodes_others() {
            let row = |id: &str, address: &str| {
                json!({
                    "id": id,
                    "address": address,
                    "machine": "skiff",
                    "groups": [],
                    "state": "idle",
                    "at": "2026-12-10T23:20:00Z",
                })
            };
            let mut another = row("0193-a11e", "A11EAB");
            another["title"] = json!("Tern work");
            another["returning"] = json!({"state": "asked", "was": "7bf12940", "hold": "c0ffee00"});
            let mut this_one = row("0193-5e55", "5E55AB");
            this_one["returning"] = json!({"state": "waits", "was": WAS});
            let sessions = json!([row("0193-0b0e", "0B0EAB"), another, this_one]);
            let dir = tempfile::tempdir().expect("a temporary folder");
            let socket = node_listing(dir.path(), &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                format!(
                    "{UNHELD}; its session 5E55AB (untitled) is to be begun again after the boot \
                     that ended it and isn't yet"
                ),
                "the one row that returns from the hold, by its address, with no title"
            );
        }

        // Our council 000163: the hold of a session let go was held
        // to a hold's shape by no case, and the one case of a hold
        // begun again gave a word a weaker judge would refuse too.
        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_no_words_for_any_hold_not_shaped_as_one() {
            let why = "a hold on its machine runs it already";
            for odd in [
                "../7bf12940",
                "7bf1294g",
                "7BF12940",
                "7bf129400",
                "7bf1294",
            ] {
                let runs = json!({"state": "let-go", "was": WAS, "hold": odd, "why": why});
                assert_eq!(
                    refused("Harbour work", Some(runs)),
                    format!(
                        "{UNHELD}; its session 5E55AB (Harbour work) is begun again by nothing \
                         on this machine: {why}"
                    ),
                    "let go, its hold said as {odd}"
                );
                let begun = json!({"state": "asked", "was": WAS, "hold": odd});
                assert_eq!(
                    refused("Harbour work", Some(begun)),
                    format!(
                        "{UNHELD}; its session 5E55AB (Harbour work) was begun again after the \
                         boot that ended it, and no hold here says yet that it resumes it"
                    ),
                    "begun again, its hold said as {odd}"
                );
            }
        }

        // A title is its session's own text, and this line goes on
        // to name a command for the person to run: what moves a
        // terminal's words about, or closes the line's own quoting,
        // is left out of it (the machine's security seat, 11
        // December 2026).
        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_its_sessions_title_without_controls_or_backticks() {
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused(
                    "Har\u{1b}[2Jbour\r\n `rm -r .` work\u{7}\u{9b}",
                    Some(waits)
                ),
                format!(
                    "{UNHELD}; its session 5E55AB (Har[2Jbour rm -r . work) is to be begun again \
                     after the boot that ended it and isn't yet"
                ),
                "a title is said without its control characters and backticks"
            );
            let long = format!("{}{}", "\u{1b}`".repeat(60), "a".repeat(200));
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused(&long, Some(waits)),
                format!(
                    "{UNHELD}; its session 5E55AB ({}) is to be begun again after the boot that \
                     ended it and isn't yet",
                    "a".repeat(80)
                ),
                "and its eighty letters are counted of what is said"
            );
        }

        // A row says the holds its session stood in before
        // (`held_before`), and only a row that names the hold typed,
        // says a hold shaped as one and is this account's node's word
        // is anything to a join by that hold's id.
        #[test]
        fn a_join_of_a_hold_no_row_leads_on_from_says_only_that_nothing_is_held() {
            assert_eq!(
                refused_among(&json!([stood("5E55AB", "7bf12940", &["c0ffee00"])])),
                UNHELD,
                "a session that stood in another hold before"
            );
            assert_eq!(
                refused_among(&json!([stood("5E55AB", "a hold", &[WAS])])),
                UNHELD,
                "a session held as what is no hold's id"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([stood("5E55AB", "7bf12940", &[WAS])]);
            let socket = node_listing(dir.path(), &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this().wrapping_add(1)),
                UNHELD,
                "what answers as another account is asked nothing"
            );
        }

        // A hold's own word that is not shaped as a hold's id, as a
        // hold named by hand is, is found on the road of a hold that
        // says how it ended: no row's word of it is anything to it.
        #[test]
        fn a_join_of_a_hold_not_shaped_as_one_is_led_on_by_no_row_that_names_it() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let held = dir.path().join("held");
            std::fs::create_dir(&held).expect("a folder of holds");
            killed(&held, "sprout7");
            let sessions = json!([stood("5E55AB", "7bf12940", &["sprout7"])]);
            let socket = node_listing(dir.path(), &sessions);
            let refused = attach_named(&socket, "harbour", &held, "sprout7", this())
                .expect_err("nothing is held as it")
                .to_string();
            assert_eq!(
                refused,
                "nothing is held as sprout7: it was killed by signal 15 at \
                 2026-12-10T23:16:00Z, showing nothing",
                "how it ended, and no hold in its place"
            );
        }

        /// The hold the session stands in since.
        const NOW: &str = "7bf12940";

        /// What a join of [`NOW`] in the place of [`WAS`] is refused
        /// with where nothing is held as [`NOW`] either: the words
        /// of the judge every join of a hold meets, and what led
        /// there after them.
        const LED: &str = "nothing is held as 7bf12940; `mycelium holds` lists what is; it \
                           was asked for in place of 0e500e50: its session 5E55AB (Harbour \
                           work) stood in 0e500e50 before and its node says it is held as \
                           7bf12940 now";

        // A window keeps the id of the hold it joined; a boot ends
        // that hold and the session comes back in another, whose
        // row then names the old one (`held_before`). Joel, 10
        // December 2026, of those windows: «i could not load the
        // buffers with them at all, i got an error». No test stands
        // at a terminal, so the join shows by the hold its refusal
        // names: the new one, which nothing here holds.
        #[test]
        fn a_join_of_a_hold_its_session_stood_in_before_joins_the_hold_it_stands_in_now() {
            assert_eq!(
                refused_among(&json!([stood("5E55AB", NOW, &[WAS])])),
                LED,
                "the one row that names the hold typed"
            );
            let sessions = json!([
                stood("0B0EAB", "c0ffee00", &["5ca1ab1e"]),
                stood("5E55AB", NOW, &["5ca1ab1e", WAS, "0ddba11s"]),
            ]);
            assert_eq!(
                refused_among(&sessions),
                LED,
                "found among other rows, and among the holds its own row names"
            );
        }

        // The road of a hold that says how it ended is another of
        // the join's than one nothing is kept of: it leads on too,
        // and how the old hold ended is no part of what the judge of
        // the new one says.
        #[test]
        fn a_join_of_a_hold_that_says_how_it_ended_joins_the_hold_its_session_stands_in_now() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let held = dir.path().join("held");
            std::fs::create_dir(&held).expect("a folder of holds");
            killed(&held, WAS);
            let socket = node_listing(dir.path(), &json!([stood("5E55AB", NOW, &[WAS])]));
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                LED,
                "joined in the place of a hold that says how it ended"
            );
        }

        // The lead's word, 11 December 2026: where two rows name one
        // old id the join refuses and says so rather than choosing.
        #[test]
        fn a_join_of_a_hold_two_sessions_stood_in_joins_neither_and_says_so() {
            let neither = |rows: &str| format!("{UNHELD}; {rows}, so none is joined in its place");
            let sessions = json!([
                stood("5E55AB", NOW, &[WAS]),
                stood("A11EAB", "c0ffee00", &[WAS]),
            ]);
            assert_eq!(
                refused_among(&sessions),
                neither(
                    "2 sessions' rows here name it (5E55AB held as 7bf12940, A11EAB held as \
                     c0ffee00)"
                ),
                "two that say they stood in it before, each by its address and its hold"
            );
            // Our council 000165 (F7, F13, F23, F18): the line said
            // of both rows that they stood in it, and named neither.
            let mut returns = stood("A11EAB", "a hold", &[]);
            returns["returning"] = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused_among(&json!([returns, stood("5E55AB", NOW, &[WAS])])),
                neither(
                    "2 sessions' rows here name it (A11EAB held as none, 5E55AB held as \
                     7bf12940)"
                ),
                "one that returns from it, held as no hold's id, and one that stood in it"
            );
            let six = ["5E55AB", "A11EAB", "B0A7AB", "CA5EAB", "D0C5AB", "E88EAB"];
            let six: Vec<Value> = (six.iter())
                .map(|address| stood(address, NOW, &[WAS]))
                .collect();
            assert_eq!(
                refused_among(&json!(six)),
                neither(
                    "6 sessions' rows here name it (5E55AB held as 7bf12940, A11EAB held as \
                     7bf12940, B0A7AB held as 7bf12940, CA5EAB held as 7bf12940, and 2 more)"
                ),
                "the first four of six, and how many more"
            );
        }

        /// What a join of [`NOW`] in the place of [`WAS`] is refused
        /// with where the row says its session begun again and
        /// resumed by [`NOW`], which nothing here holds: the words
        /// of the judge every join of a hold meets, and what led
        /// there after them, by both ids.
        const RESUMED: &str = "nothing is held as 7bf12940; `mycelium holds` lists what is; it \
                               was asked for in place of 0e500e50: its session 5E55AB (Harbour \
                               work) was begun again after the boot that ended it in 0e500e50 \
                               and its node says 7bf12940 resumes it";

        // Between a new hold's start and the node's look that keeps
        // it, a row says its session begun again (`asked`) with the
        // hold that resumes it, and a join by the old id was only
        // told the words that join the new (our council 000165, F5
        // and F21). The lead's word, 11 December 2026: it is led on
        // then too, by a row of the node's own machine that says
        // `asked` and names its hold, and no other.
        #[test]
        fn a_join_of_a_hold_its_session_returns_from_joins_the_hold_that_resumes_it() {
            let begun = json!({"state": "asked", "was": WAS, "hold": NOW});
            assert_eq!(
                refused("Harbour work", Some(begun.clone())),
                RESUMED,
                "the one row that returns from the hold typed, begun again with its hold"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            let held = dir.path().join("held");
            std::fs::create_dir(&held).expect("a folder of holds");
            killed(&held, WAS);
            let socket = node_saying(dir.path(), "Harbour work", Some(begun));
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                RESUMED,
                "joined in the place of a hold that says how it ended"
            );
        }

        // Our council 000165 (F4, F16): the join looked at no row's
        // machine, so only what the node keeps of its own sessions
        // kept a row of another machine from leading a join to a
        // hold here of the same id.
        #[test]
        fn a_join_of_a_hold_is_led_on_by_no_row_its_own_nodes_machine_does_not_say() {
            let mut far = stood("5E55AB", NOW, &[WAS]);
            far["machine"] = json!("tern");
            assert_eq!(
                refused_among(&json!([far])),
                UNHELD,
                "a row of another machine than the node's own"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([stood("5E55AB", NOW, &[WAS])]);
            let (socket, _asked) = node_as(dir.path(), Its::Silence, &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                UNHELD,
                "a node that doesn't say its machine"
            );
        }

        // The lead's term, 11 December 2026: the one more ask, of
        // the node's machine, waits no longer than the ask of its
        // sessions does and is made once a join, and a lead dropped
        // for it leaves the join where it was before any row led.
        #[test]
        fn a_join_of_a_hold_asks_its_nodes_machine_once_and_waits_no_longer_than_on_its_sessions() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([stood("5E55AB", NOW, &[WAS])]);
            let (socket, asked) = node_as(dir.path(), Its::Wait, &sessions);
            let since = std::time::Instant::now();
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                UNHELD,
                "a node that says its sessions and leaves the ask of its machine waiting"
            );
            let waited = since.elapsed();
            assert!(
                waited < super::super::SWARM_WITHIN * 2,
                "one wait of the ask's own length, and no second: {waited:?}"
            );
            assert_eq!(
                asked.try_iter().collect::<Vec<_>>(),
                [r#""Sessions""#, r#""Machine""#],
                "its sessions once, then its machine once"
            );
        }

        // Our council 000165 (F6, F12, F25): a title was cut at
        // eighty letters after its spaces were joined, so one cut
        // at a space was said with that space at its end.
        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_no_space_where_a_titles_cut_falls_on_one() {
            let title = format!("{} tail", "a".repeat(79));
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused(&title, Some(waits)),
                format!(
                    "{UNHELD}; its session 5E55AB ({}) is to be begun again after the boot that \
                     ended it and isn't yet",
                    "a".repeat(79)
                ),
                "the eightieth letter, a space, is left out"
            );
        }

        // A title's line end, said as nothing, ran two of its words
        // together (our council 000164).
        #[test]
        fn a_join_of_a_hold_a_boot_ended_says_each_run_of_a_titles_white_space_as_one_space() {
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused(" Harbour\nwork\t ` twice\r\n", Some(waits)),
                format!(
                    "{UNHELD}; its session 5E55AB (Harbour work twice) is to be begun again \
                     after the boot that ended it and isn't yet"
                ),
                "a line's end and a tab are one space between two words, and none at an end"
            );
        }

        #[test]
        fn a_join_of_a_hold_no_session_returns_from_says_only_that_nothing_is_held() {
            assert_eq!(
                refused("Harbour work", None),
                UNHELD,
                "a node whose session says no return"
            );
            let another = json!({"state": "asked", "was": "7bf12940", "hold": "c0ffee00"});
            assert_eq!(
                refused("Harbour work", Some(another)),
                UNHELD,
                "a session that returns from another hold"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            assert_eq!(
                refused_at(dir.path(), &dir.path().join("node.sock"), this()),
                UNHELD,
                "no node at the socket"
            );
        }

        // A join asks nothing of what answers as another account
        // (our council 000103 of 9 December 2026), so it says no
        // return such a one would say. No test can answer as another
        // account, so the join holds itself to be another.
        #[test]
        fn a_join_of_a_hold_says_no_return_that_another_accounts_node_says() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let returns = json!({"state": "asked", "was": WAS, "hold": "7bf12940"});
            let socket = node_saying(dir.path(), "Harbour work", Some(returns));
            assert_eq!(
                refused_at(dir.path(), &socket, this().wrapping_add(1)),
                UNHELD,
                "what answers as another account is asked nothing"
            );
        }

        /// The row of a session of `machine` at 5E55AB, titled
        /// Harbour work, that says `returning` of its return and no
        /// hold it is held as.
        fn returns_on(machine: &str, returning: &Value) -> Value {
            json!({
                "id": "0193-5e55",
                "address": "5E55AB",
                "machine": machine,
                "title": "Harbour work",
                "groups": [],
                "state": "idle",
                "at": "2026-12-10T23:20:00Z",
                "returning": returning,
            })
        }

        /// What a join by the hold's id is refused with where the
        /// row of 5E55AB says its session begun again and resumed by
        /// [`NOW`], and nothing leads the join on to that hold: the
        /// words that join it.
        fn told_its_hold() -> String {
            format!(
                "{UNHELD}; its session 5E55AB (Harbour work) was begun again after the boot \
                 that ended it and is held as 7bf12940, which `mycelium attach 7bf12940` joins"
            )
        }

        // Our council 000165 (F4, F16) of 11 December 2026: nothing
        // held that a row of another machine, or a node that doesn't
        // say which machine is its own, leads a join to no hold
        // here. Of a session that returns, a row of another machine
        // says nothing, as the hold it names is none of this
        // machine's (the lead's word, 11 December 2026); a node that
        // doesn't say its machine says the words main said, by
        // whichever row.
        #[test]
        fn a_join_of_a_hold_is_led_on_by_no_return_its_own_nodes_machine_does_not_say() {
            let begun = json!({"state": "asked", "was": WAS, "hold": NOW});
            assert_eq!(
                refused_among(&json!([returns_on("tern", &begun)])),
                UNHELD,
                "a row of another machine than the node's own"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([returns_on("skiff", &begun)]);
            let (socket, _asked) = node_as(dir.path(), Its::Silence, &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                told_its_hold(),
                "a node that doesn't say its machine"
            );
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (socket, _asked) = node_as(dir.path(), Its::Wait, &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                told_its_hold(),
                "a node that leaves the ask of its machine waiting"
            );
        }

        // The node is asked its machine only where a row names the
        // hold typed: a join of a hold no row names asks its
        // sessions and no more.
        #[test]
        fn a_join_of_a_hold_no_row_names_asks_its_node_its_sessions_alone() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([stood("5E55AB", NOW, &["c0ffee00"])]);
            let (socket, asked) = node_as(dir.path(), Its::Machine("skiff"), &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                UNHELD,
                "no row names the hold typed"
            );
            assert_eq!(
                asked.try_iter().collect::<Vec<_>>(),
                [r#""Sessions""#],
                "its sessions once, and nothing of its machine"
            );
        }

        // A node that doesn't say its machine leads nowhere, and two
        // rows of its that name the hold typed are said as they
        // were, both.
        #[test]
        fn a_join_of_a_hold_two_rows_name_says_both_where_its_node_doesnt_say_its_machine() {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let sessions = json!([
                stood("5E55AB", NOW, &[WAS]),
                stood("A11EAB", "c0ffee00", &[WAS]),
            ]);
            let (socket, _asked) = node_as(dir.path(), Its::Silence, &sessions);
            assert_eq!(
                refused_at(dir.path(), &socket, this()),
                format!(
                    "{UNHELD}; 2 sessions' rows here name it (5E55AB held as 7bf12940, A11EAB \
                     held as c0ffee00), so none is joined in its place"
                ),
                "both rows, of whichever machine, and no hold in its place"
            );
        }

        // The lead's word, 11 December 2026: a hold's id names a
        // hold of this machine alone, and the join counted every row
        // that named the old one before it asked which machine a
        // row is of. So once a link carries what another machine
        // says of its holds, a row of that machine naming the same
        // id left the join choosing none.
        #[test]
        fn a_join_of_a_hold_a_row_of_another_machine_names_too_joins_the_hold_its_own_says() {
            let mut far = stood("FA44AB", "c0ffee00", &[WAS]);
            far["machine"] = json!("tern");
            assert_eq!(
                refused_among(&json!([far, stood("5E55AB", NOW, &[WAS])])),
                LED,
                "a far row that stood in it, said first, and the near one that did"
            );
            let waits = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused_among(&json!([
                    returns_on("tern", &waits),
                    stood("5E55AB", NOW, &[WAS])
                ])),
                LED,
                "a far row that returns from it, said first, and the near one that stood in it"
            );
        }

        // What a row of another machine says of a return from the
        // hold typed is nothing to a join here: the return said is
        // the first that a row of the node's own machine says.
        #[test]
        fn a_join_of_a_hold_says_the_return_its_own_machines_row_says_and_no_other_machines() {
            let begun = json!({"state": "asked", "was": WAS, "hold": NOW});
            let mut waits = stood("A11EAB", "c0ffee00", &[]);
            waits["returning"] = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused_among(&json!([returns_on("tern", &begun), waits])),
                format!(
                    "{UNHELD}; its session A11EAB (Harbour work) is to be begun again after \
                     the boot that ended it and isn't yet"
                ),
                "the near row's return, though the far row's is said first"
            );
        }

        // Two rows that only return from the hold typed: neither
        // leads, and the first's return is said, as it was.
        #[test]
        fn a_join_of_a_hold_two_sessions_return_from_says_the_first_and_joins_neither() {
            let begun = json!({"state": "asked", "was": WAS, "hold": NOW});
            let mut waits = stood("A11EAB", "c0ffee00", &[]);
            waits["returning"] = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused_among(&json!([returns_on("skiff", &begun), waits])),
                told_its_hold(),
                "the first row's return, and no hold in the old one's place"
            );
        }

        // Our council 000165 (F9): the one case of a row held as
        // what is no hold's id said `a hold`, which any judge
        // refuses. Each of these a weaker one would take.
        #[test]
        fn a_join_of_a_hold_is_led_on_to_no_hold_that_is_not_shaped_as_one() {
            for odd in [
                "../7bf12940",
                "7bf1294g",
                "7BF12940",
                "7bf129400",
                "7bf1294",
                "",
            ] {
                assert_eq!(
                    refused_among(&json!([stood("5E55AB", odd, &[WAS])])),
                    UNHELD,
                    "a session that stood in it and says it is held as {odd:?}"
                );
            }
        }

        // What a row says of a return leads a join on only from
        // the hold that return is from, and what it says it is held
        // as only from a hold it stood in before: each word of a
        // row answers for its own hold alone.
        #[test]
        fn a_join_of_a_hold_is_led_on_by_no_word_a_row_says_of_another_hold() {
            let mut stands = stood("5E55AB", NOW, &[WAS]);
            stands["held"] = Value::Null;
            stands["returning"] = json!({"state": "asked", "was": "c0ffee00", "hold": NOW});
            assert_eq!(
                refused_among(&json!([stands])),
                UNHELD,
                "one that stood in it, is held as nothing and returns from another hold"
            );
            let mut waits = stood("5E55AB", NOW, &[]);
            waits["returning"] = json!({"state": "waits", "was": WAS});
            assert_eq!(
                refused_among(&json!([waits])),
                format!(
                    "{UNHELD}; its session 5E55AB (Harbour work) is to be begun again after \
                     the boot that ended it and isn't yet"
                ),
                "one that returns from it, still to be begun, and says a hold it is held as"
            );
        }
    }
}
