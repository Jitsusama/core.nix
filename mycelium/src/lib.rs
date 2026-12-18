//! Mycelium: one small node per machine that, with the nodes of the other
//! machines in its realm, makes one network of agents talking and sharing
//! in groups.
//!
//! PROTOCOL.md says what crosses between machines and how. Each seam later
//! growth plugs into is a trait with one implementation today:
//!
//! - [`store`]: where a node keeps messages, presence and leases; the harness
//!   mesh's own folders today
//! - [`link`]: two machines' stores kept as one, with its own seams for
//!   how a machine is reached ([`link::dial`]), which machines to reach
//!   ([`link::discovery`]) and which to admit ([`link::membership`])
//! - [`daemon`]: the same socket in the daemon interface every daemon on
//!   a machine speaks alike
//! - [`wire`]: the local socket every client reads, pi, Quickshell or a
//!   terminal
//!
//! Shared files, a quest's record and scratch on every machine sharing it,
//! are kept by content in [`share`]. Sessions whose terminals outlive their
//! windows are kept by holders of their own, in [`hold`]; a conversation
//! a pi host holds among many is joined through the host, in
//! [`hosted_attach`]; one on another machine is joined from here again
//! each time the way there drops, in [`rejoin`]. What the person
//! says to a session from outside its window reaches its inbox through
//! [`steer`], on whichever machine it runs. A machine that says when it
//! leaves tells its own sessions the same way, before it does, and once
//! they are done and the machines it links with hold all it shares, a
//! machine that can release it does, in [`handover`]. A quest the person
//! takes to another machine goes there with its sessions, in [`carry`].
//! A session begun anew from another's past, cut at its last finished
//! turn, is forked in [`fork`].
//!
//! Around them:
//!
//! - [`facts`]: what this machine is, as its node measures it
//! - [`flow`]: the one-way roads a realm's text may take into another
//! - [`room`]: the room it has for more work, as its queue says
//! - [`within`]: the power and room a machine within another has from it
//! - [`disk`]: how full its home's disk is, as its disk guard says
//! - [`own_health`]: how it stands, as its own health daemon says
//! - [`declared`]: what its configuration says of it
//! - [`reach`]: whether the networks it reaches only now and then answer
//! - [`placement`]: which machine work goes to, by what each says it is
//! - [`builders`]: the Nix builders it sends builds to, which are no
//!   machines of the realm
//! - [`gate`]: the one program a worker may have it run, nix-offload's
//!   gate, and the gate's files it takes from one
//! - [`offer`]: the shapes of machine a provider's program could make
//! - [`made`]: machines made from offers, and the book of each
//! - [`group`]: groups' names, patterns that hear them, and routes
//! - [`record`]: messages and sessions, as clients read them
//! - [`mesh`]: the harness mesh's files read as records
//! - [`state`]: what one node holds in memory
//! - [`unanswered`]: the questions waiting and holds standing on the mesh
//! - [`unlike`]: what a session on a worker machine is refused that one
//!   on a machine made for the person is given, counted where it is
//!   refused
//! - [`words`]: the person's own words to sessions, and what became of
//!   each
//! - [`node`]: the node itself
//! - [`served`]: files another program keeps, served as kinds of records
//! - [`swarm`]: the swarm's teams as a person reads them in a terminal
//! - [`networks`]: the cells and the networks they join, one model for
//!   every view
//! - [`machines`]: the realm's machines and builders as a person reads
//!   them in a terminal
//! - [`sense`]: what a cell asks to be told of an outside source, as its
//!   presence says it
//! - [`watching`]: watches of folders that hear only what changes them
//! - [`lines`]: the lines a node says in its log, which a test reads
//! - [`client`]: a client of the socket
//! - [`from_before`]: what a session is told where the node behind its
//!   worker socket was started before what it asked there
//! - [`health`]: how a realm's network stands, for a daily read
//! - [`vita`]: the swarm's health as one count of a node's records
//! - [`kept`]: what a follower keeps of each reading it takes
//! - [`timings`]: how long each carry, resume and fork took, and each
//!   start and stop of a machine a node asked, step by step
//! - [`moves`]: the moves of the last hours, each session carried
//!   from one machine to another, as the machine that made the others
//!   reads them
//! - [`place`]: where a node keeps things on its machine
//! - [`places`]: where work can begin, each by the name it is said by
//! - [`awake`]: keeping its machine awake while it holds sessions
//! - [`open_files`]: raising its own limit on open files as far as it goes
//! - [`install`]: whether the build a process runs is still installed
//! - [`ssh`]: what another machine's link key may run on this one
//! - [`bulk`]: a byte stream of its own between two machines, by which
//!   the parts of a carried session's scratch cross at any size
//! - [`ahead`]: a session's scratch sent ahead of its carry, a pass at
//!   a time, and the hands that take one pass to the machine it will
//!   land on
//! - [`stop`]: hearing it is asked to stop, and letting its lends end
//!   first
//! - [`update`]: its configuration's updater, asked to update it to main
//! - [`take`]: a signed build of mycelium or of the harness, taken when
//!   asked, and a build of mycelium that can't stand pointed back
//! - [`murmur`]: what this machine's cells murmured in the quests' webs,
//!   served as records
//! - [`web`]: a quest's shared space of murmurs and ties, one log folded

/// Says a line in the log as `eprintln!` would, through [`lines`], which
/// escapes each control and format character in it and which a test
/// reads. Defined before the modules below, it reaches each of them
/// without a `use`.
macro_rules! said {
    ($($line:tt)*) => {
        $crate::lines::say(&format!($($line)*))
    };
}

pub mod acts;
pub mod ahead;
pub mod awake;
pub mod balance;
pub mod builders;
pub mod bulk;
pub mod busy;
pub mod carry;
pub mod claims;
pub mod client;
pub mod daemon;
pub mod declared;
pub mod disk;
pub mod facts;
pub mod feed;
pub mod flow;
pub mod follow;
pub mod forage;
pub mod fork;
pub mod from_before;
pub mod gate;
pub mod group;
pub mod guarded;
pub mod handover;
pub mod health;
mod heard;
pub mod hidden;
pub mod hindsight;
pub mod hold;
pub mod hosted_attach;
pub mod hyphae;
pub mod idle_bounds;
pub mod install;
pub mod itself;
pub mod kept;
mod lasting;
pub mod lend;
pub mod lines;
pub mod link;
pub mod listed;
pub mod machines;
pub mod made;
pub mod mesh;
pub mod moves;
pub mod murmur;
pub mod networks;
pub mod node;
pub mod offer;
pub mod open_files;
pub mod own_health;
pub mod place;
pub mod placement;
pub mod placements;
pub mod places;
mod plain_file;
pub mod reach;
pub mod receptor;
pub mod record;
pub mod rejoin;
pub mod replay;
pub mod repositories;
pub mod room;
pub mod run;
pub mod sense;
pub mod served;
pub mod share;
pub mod sprout;
pub mod ssh;
#[cfg(test)]
mod stand_in;
pub mod starts_of;
pub mod state;
pub mod steer;
pub mod stimuli;
pub mod stop;
pub mod stop_kept;
pub mod store;
pub mod swarm;
pub mod take;
pub mod timings;
pub mod unanswered;
pub mod unlike;
pub mod unlisted;
pub mod update;
pub mod viewed;
pub mod vita;
pub(crate) mod wake;
pub mod watching;
pub mod web;
pub mod wire;
pub mod within;
pub mod words;
