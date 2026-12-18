//! What a node is given to run with besides its seams: the files it
//! keeps, the commands it runs and the machines and daemons it is
//! told of, each as the start line or a test says it.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use super::{
    AfterBoot, Awake, Book, Eases, Flows, Guards, Places, Processes, Refusals, Settles, Starter,
    Worker, builders, demand, link, placements, run, served, words,
};

/// What a node is given to run with besides its seams.
pub struct Given {
    /// The quests this machine shares, whose files its links carry.
    pub sharing: Option<Places>,
    /// How it starts the sessions it is asked to, if it starts any.
    pub starter: Option<Starter>,
    /// Whether it starts an agent's held session through the launcher
    /// its fence declares, as a node on a Mac must ([`facts::FENCES_HELD`]).
    /// It says this to its realm as [`facts::Machine::fences_held`], so
    /// what it says and what it does are one value.
    pub fences_held: bool,
    /// Whether it counts how busy its machine's processors are, as a
    /// node measuring the machine it runs on does. The count moves with
    /// whatever else runs there, so a node standing in for another
    /// machine, as a test's does on its builder, leaves it unsaid.
    pub counts_busy: bool,
    /// The queue's record another account than its own keeps, as an agents'
    /// machine's worker does, read for what its machine's queue would start
    /// now ([`facts::Sources::told_queue`]); none where its own account
    /// keeps the queue.
    pub queue_record: Option<PathBuf>,
    /// The folder it keeps the records of the person's stops in, which
    /// its machine's sessions read ([`crate::stop_kept`]): the one its
    /// start told it of, never one an ask names; none where it keeps
    /// none.
    pub stops: Option<PathBuf>,
    /// How it keeps the refusals of links whose way in turned it away.
    pub refusals: Refusals,
    /// This machine's sessions' steer inboxes.
    pub steers: PathBuf,
    /// The quests' waiting files, which its cells' forages say.
    pub waiting: PathBuf,
    /// How it keeps its machine awake while it holds sessions.
    pub awake: Awake,
    /// The socket its machine's updater takes asks on.
    pub updater: PathBuf,
    /// The files it serves in the daemon interface, as kinds of their own.
    pub serves: BTreeMap<String, served::Source>,
    /// The providers' programs asked what machines they could make.
    pub providers: Vec<String>,
    /// Where it keeps each machine it makes and lets go.
    pub book: Book,
    /// The marks of the machines it was given by `--via`, and the budget
    /// its makes are held to.
    pub demand: demand::Given,
    /// The realms its messages may go to and come from, and where it
    /// keeps each crossing.
    pub flows: Flows,
    /// Where the harness marks each session it parks here.
    pub parked: PathBuf,
    /// The realm's folder of held sessions on this machine.
    pub held: PathBuf,
    /// The folder of the mesh's own store on this machine, where the
    /// realm's messages and presences are kept, as the node's store was
    /// opened on it.
    pub mesh: PathBuf,
    /// Mycelium's own folder on this machine, where its realm, its
    /// claims and its ledgers are kept: the very folder its shares keep
    /// their ledgers in, where it shares, or it says no folder at all
    /// ([`folders_said`]).
    pub state: PathBuf,
    /// Where its membership reads which machines it holds off, if it
    /// reads any, which it says with its folders ([`folders_said`])
    /// for the word that holds one off to know it is read.
    pub holds: Option<PathBuf>,
    /// Where the machine tells who runs its processes, which says whether
    /// a client asking to steer as the person is an agent's.
    pub processes: Processes,
    /// Where it keeps each carry an orchestrator ordered, a line each.
    pub carries: PathBuf,
    /// Where it keeps each command it runs, and who may say how a fenced
    /// one runs.
    pub runs: run::Given,
    /// Where pi's hosts each keep their record of the sessions they hold,
    /// which proves who owns a session a host holds.
    pub hosts: PathBuf,
    /// Where pi keeps each session's log, whose first line says which
    /// session it continues.
    pub logs: PathBuf,
    /// Where it keeps what the person says to sessions through it.
    pub words: words::Book,
    /// Where this machine's configuration declares it, whose fences say
    /// what ground a carry ordered from here may land on.
    pub declared: PathBuf,
    /// The networks it guards, as it was started with them.
    pub guards: Guards,
    /// The folder its receptors each say how they stand in, if it serves
    /// any (`receptor`).
    pub receptors: Option<PathBuf>,
    /// The person's table of which receptors' climbs are said, as a
    /// sealed file (`stimuli`); unnamed, every source is silent.
    pub stimuli: Option<PathBuf>,
    /// The person's table of which units of outside sources its cells
    /// may sense, as a sealed file (`sense::Open`); unnamed, none is.
    pub senses: Option<PathBuf>,
    /// The machines files naming the builders this machine sends Nix
    /// builds to, and how each is heard.
    pub builders: builders::Given,
    /// Where it keeps each placement it makes, if it keeps them
    /// (`placements`).
    pub placements: Option<placements::Log>,
    /// The socket its machine's own health daemon answers on, if it asks
    /// one (`own_health`).
    pub health: Option<PathBuf>,
    /// The quests' scratch folders, whose webs its cells murmur in, if it
    /// serves their murmurs (`murmur`).
    pub scratch: Option<PathBuf>,
    /// Where it keeps what it would do to ease its machine, and how
    /// often it looks, if it looks (`carry::easing`).
    pub eases: Option<Eases>,
    /// How it lets the links of machines nothing keeps rest, if it
    /// does (`rested`): said as it starts and read never after, so a
    /// node that starts dials every way it is given.
    pub rests: Option<link::at_rest::Pace>,
    /// The file of the machines its looks may carry onto, a name a
    /// line, if it is held to one ([`EasesOnto`]).
    pub eases_onto: Option<PathBuf>,
    /// The file its machine's desktop keeps one word in, `here` or
    /// `away`, as the person is at the machine or not, if it is told
    /// of one: read each time it says its machine
    /// ([`facts::Machine::here_mark`]), and each time an act held to
    /// the person's line is asked, which runs for no line older than
    /// an away word (`acted/typed_within.rs`).
    pub here_mark: Option<PathBuf>,
    /// The folder it keeps the lines of its holds in, if it is told
    /// of one; told of none, it keeps them beside its record of
    /// carries ([`holds_kept_in`]).
    pub holds_kept: Option<PathBuf>,
    /// Whether it begins sessions again after a boot, or was told
    /// to begin none (`--boot-begins-none`).
    pub after_boot: AfterBoot,
    /// How it lets go of the trees a carry it ordered left here, once the
    /// carry has arrived, if it does (`carry::settle`).
    pub settles: Option<Settles>,
    /// The machine this one borrows model calls from, if it borrows any
    /// (`lend`): a worker's maker, through the link it was accepted by.
    /// Named on the node's own command line; with none, a lend asked
    /// here is refused, so a lender's own node hands on no lend.
    pub lends_from: Option<String>,
    /// The folders this machine writes the tokens the machine it borrows
    /// from feeds it into, if it takes any (`lend::lender::feeds`): each
    /// one's set-group bit gives each file the folder's group, whose
    /// members alone read them.
    pub feeds_to: Option<crate::lend::lender::feeds::Folders>,
    /// What this machine lends the machines it made, as its sealed file
    /// says, if it lends any (`lend::lender`): their links' ends answer
    /// each lend they ask by it, and refuse every one without it. Made
    /// by whoever runs the node, so its stop can wait on its lends.
    pub lend: Option<Arc<crate::lend::lender::Lender>>,
    /// Where this machine's sessions, running as another account, are
    /// present and speak on the mesh through the node, if they do, as a
    /// worker machine's do (`worker`).
    pub worker: Option<Worker>,
    /// The gates this machine answers for the workers it names, the one
    /// start a worker may ask of it, if it answers any (`gate`).
    pub gates: Option<Arc<crate::gate::Gates>>,
    /// What it takes a signed build with when asked (`take`).
    pub builds: crate::take::Given,
    /// The command it runs, its words whole, for each secret a session on
    /// another machine asks for (`secret_asks`); empty, it runs none.
    pub secret_asks: Vec<String>,
    /// The command it runs, its words whole, for a search of what
    /// sessions on this machine wrote (`recall`); empty, it runs none
    /// and answers each session asked of this machine as unread.
    pub recalls: Vec<String>,
    /// The command it runs, its words whole, to say the entries of a
    /// session's log on this machine (`entries`); empty, it runs none
    /// and refuses each ask for them.
    pub entries: Vec<String>,
    /// The daemons on this machine its sessions may glimpse, each
    /// with the kinds it reads of it (`glimpse`); empty, it refuses
    /// every glimpse.
    pub glimpses: Vec<super::glimpse::Daemon>,
}
