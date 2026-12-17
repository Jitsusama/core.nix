//! The differences this build makes between a session on a worker
//! machine and one on a machine made for the person: each thing the
//! first is refused that the second is given, with the name it is
//! counted by. Nothing is counted that isn't on this list, and a
//! refusal that goes takes its line out with it, so the list is
//! whole: whoever reads it can say which differences he keeps.
//!
//! Most are refused by this crate and counted as they are. Two are
//! refused the node itself, by its machine's own unit, and counted as
//! the node hears them. The last few are refused by a session's own
//! harness, where no node stands, so the harness says each to its
//! node by name ([`Kind::said`]) and the node counts it as any other.

/// A thing a session on a worker machine is refused that a session on
/// a machine made for the person is given. Each says what is refused,
/// what the other session gets, and what the refusal is there to
/// guard, so whoever reads this list can say which he keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A message that is a hold or a pivot, or any intent but news, a
    /// question or a finding. A session on a machine made for the
    /// person says any: its hold parks every session it names. It
    /// guards against a session on a shared machine stopping or
    /// turning the work of others.
    SayIntent,
    /// A message that ends a hold. A session on a machine made for the
    /// person ends its own hold, and another's on the person's word.
    /// It guards the same as [`Self::SayIntent`].
    EndHold,
    /// A message to the whole machine's group. A session on a machine
    /// made for the person says there, as before a restart. A worker's
    /// session hears that group and may only answer by address.
    SayToMachine,
    /// A message to a whole kind of group named alone, as every
    /// quest's at once. A session on a machine made for the person
    /// says to it. It guards against one session reaching wider than
    /// its machine.
    SayToKind,
    /// A message to the receptors' network, where what is said is
    /// weighed as a fact sensed outside. A session on a machine made
    /// for the person says there too; only a receptor should.
    SayToReceptors,
    /// A message that answers what the whole machine heard, or is of a
    /// shape this node's build doesn't know, either of which every
    /// session of the machine would hear as steering it. A session on
    /// a machine made for the person answers there.
    Steer,
    /// A message that names a program as what says it, for a process
    /// that is no session (`mycelium send --program`). A program a
    /// session runs on a machine made for the person says one at its
    /// node's own socket. A line kept with the name let go would read
    /// as one no program said.
    SayProgram,
    /// A run of a command on a machine named that is no worker machine
    /// beside this one and that this node asks through no other: this
    /// machine itself, or any other where this node reads no machine
    /// as having made it or no link here reaches that one. One it can
    /// name no other way is asked through the machine that made this
    /// one and counted nowhere here, whatever that machine answers. A
    /// session on a machine made for the person runs a command on any
    /// machine of its realm.
    RunThere,
    /// A session started on a machine named that is no worker machine
    /// beside this one, as [`Self::RunThere`] says. A session on a
    /// machine made for the person starts one on any machine.
    SproutThere,
    /// A run of a command on a machine beside this one, asked from a
    /// hold this node doesn't say it started looser than strict: one
    /// it started strict, one it said no fence of, or any where its
    /// sessions run as the node's own account. It is refused before
    /// any machine is named. A session on a machine made for the
    /// person asks its node's own socket, which asks no such word of
    /// its hold.
    RunFence,
    /// A session started on a machine beside this one from such a
    /// hold, as [`Self::RunFence`] says, or by a sprout that asks for
    /// the strict fence itself: its lane would be strict, and a
    /// strict start that names no folder begins nowhere. A session
    /// on a machine made for the person is asked no such word.
    SproutFence,
    /// A session started in a folder that isn't within its asker's
    /// own tree. A session on a machine made for the person starts
    /// one in any folder there.
    SproutFolder,
    /// A start of a session on the machine asked, over a link, that is
    /// no gate, lend or arrival it answers a worker. A machine made
    /// for the person has any machine of its realm start one.
    LinkStart,
    /// A gate or a lend of a quest the machine asked didn't give the
    /// worker that asks. A session on a machine made for the person
    /// runs the gate of any quest its machine holds.
    LinkGate,
    /// A steer of a session on the machine asked: the person's words
    /// carried to it. A machine made for the person steers any session
    /// of its realm.
    LinkSteer,
    /// An update of the machine asked to the build its realm runs. A
    /// machine made for the person asks it of any.
    LinkUpdate,
    /// The mark that stays every start on the machine asked, laid or
    /// lifted. A machine made for the person lays and lifts it on any.
    LinkBrake,
    /// A stop's record kept or dropped on the machine asked. A machine
    /// made for the person keeps one there.
    LinkStop,
    /// The agents' starts of the machine asked stopped, resumed or
    /// listed. A machine made for the person does each of any.
    LinkStartsOf,
    /// The entries of a session on the machine asked: what it said and
    /// did, read from its log. A machine made for the person reads
    /// those of any session of its realm.
    LinkEntries,
    /// A build handed to the machine asked to take and run as its
    /// node. A machine made for the person hands one to any.
    LinkTake,
    /// A carry of a quest and its sessions to or from the machine
    /// asked. A machine made for the person carries any quest it
    /// holds.
    LinkCarry,
    /// The end of a session held on the machine asked. A machine made
    /// for the person ends any session of its realm.
    LinkEnd,
    /// A command run on the machine asked for a session waiting on it.
    /// A machine made for the person runs one on any machine.
    LinkRun,
    /// The record of a quest, or a document of one, asked of the
    /// machine that holds it, which gave the asking machine no such
    /// quest and whose book of starts doesn't read the asking session
    /// as one of its own. A session on a machine made for the person
    /// reads any quest its machine holds.
    LinkQuestRead,
    /// A model call or a push of a machine cut off from the lend
    /// (`mycelium lend cut`). A machine made for the person holds its
    /// own keys, so nothing cuts it off. It guards against a made
    /// machine that spends or pushes what it shouldn't.
    LendCutOff,
    /// A call of a machine no lend names, one more than one lend
    /// names, or one its link named by word alone. A machine made for
    /// the person asks with its own key and is named by nothing.
    LendNotNamed,
    /// A call through a budget that isn't the machine's own, or of a
    /// model where its lend caps no spend of the machine's or names
    /// no budget in spend-watch. A machine made for the person spends
    /// whatever its key reaches.
    LendBudget,
    /// A call by a method or to a path its budget doesn't list. A
    /// machine made for the person asks its upstream anything.
    LendPath,
    /// A call of a model the lend holds no price for. A session on a
    /// machine made for the person chooses any model its key reaches.
    /// It is there so a made machine's spend can be bounded.
    LendModel,
    /// A call whose cost the lend can't bound from its body: no most
    /// tokens named or more than the model's, a service tier with no
    /// price, a conversation or prompt its upstream keeps, more than
    /// one answer, or a body past the lend's most. A session on a
    /// machine made for the person makes each of those calls.
    LendCost,
    /// A call past the machine's requests or dollars of the day, its
    /// own or what is kept from the workers beside it. A machine made
    /// for the person has no day's cap of the lend's.
    LendDay,
    /// A model call while spend-watch is silent, declares no such
    /// budget, or says the budget is past an allowance. A session on
    /// a machine made for the person is held to no word of
    /// spend-watch's by a lend.
    LendSpendWatch,
    /// A call of a worker beside the machine asked that is no model
    /// call, or that the machine has nothing handed it to lend. A
    /// machine made for the person is beside nothing.
    LendBeside,
    /// A harness the node asked its machine's own unit to take, which
    /// the unit refused: the machine's sessions go on starting under
    /// the harness it had, whatever was merged since. A machine made
    /// for the person has no such unit, and its harness is laid by
    /// its own update. The unit is root's and takes only a build it
    /// finds to be the one that was signed, so a session's account
    /// moves no profile of root's.
    TakeHarness,
    /// A pi the node asked the same unit to take, which the unit
    /// refused: the machine's sessions go on starting the pi it had.
    /// It guards the same as [`Self::TakeHarness`].
    TakePi,
    /// A session its harness would start on a cloud machine at the
    /// strict fence, or with any command but pi named bare with plain
    /// words: nothing is started. A session on a machine made for the
    /// person starts either there. The cloud machine would end the
    /// first as it began, or hold the second and never start it,
    /// each after answering that it started.
    HarnessSpawn,
    /// A git its harness runs for it outside the sandbox: a push
    /// where the repository's hooks would be off, any git where the
    /// repository's own settings name a program or can't be read, and
    /// one queued whose settings moved since. A session on a machine
    /// made for the person has each run. On a cloud machine a
    /// sandboxed command can write those settings and hooks, and git
    /// would run what they name outside the sandbox.
    HarnessGit,
    /// A git of a carry in a tree where a repository's own settings
    /// can't be put aside. A session on a machine made for the person
    /// has it run. It guards the same as [`Self::HarnessGit`].
    HarnessCarryGit,
    /// A reload of its harness onto a tree, where pi's settings name
    /// no package for the harness: nothing is swapped. A session on a
    /// machine made for the person, whose pi takes the harness as a
    /// package, reloads onto any tree. A cloud machine hands pi the
    /// harness as a folder, which a reload has no way to swap.
    HarnessReload,
}

impl Kind {
    /// Every kind, in the order the list above gives them.
    pub const ALL: [Self; 40] = [
        Self::SayIntent,
        Self::EndHold,
        Self::SayToMachine,
        Self::SayToKind,
        Self::SayToReceptors,
        Self::Steer,
        Self::SayProgram,
        Self::RunThere,
        Self::SproutThere,
        Self::RunFence,
        Self::SproutFence,
        Self::SproutFolder,
        Self::LinkStart,
        Self::LinkGate,
        Self::LinkSteer,
        Self::LinkUpdate,
        Self::LinkBrake,
        Self::LinkStop,
        Self::LinkStartsOf,
        Self::LinkEntries,
        Self::LinkTake,
        Self::LinkCarry,
        Self::LinkEnd,
        Self::LinkRun,
        Self::LinkQuestRead,
        Self::LendCutOff,
        Self::LendNotNamed,
        Self::LendBudget,
        Self::LendPath,
        Self::LendModel,
        Self::LendCost,
        Self::LendDay,
        Self::LendSpendWatch,
        Self::LendBeside,
        Self::TakeHarness,
        Self::TakePi,
        Self::HarnessSpawn,
        Self::HarnessGit,
        Self::HarnessCarryGit,
        Self::HarnessReload,
    ];

    /// The kind a session's harness says by `name`, where it is one
    /// the harness itself refuses: no other is taken on a session's
    /// word, since each of those is counted where this crate refuses
    /// it.
    pub fn said(name: &str) -> Option<Self> {
        let harnesses = |kind: &Self| kind.name().starts_with("harness:");
        (Self::ALL.into_iter().filter(harnesses)).find(|kind| kind.name() == name)
    }

    /// The name the kind is counted by: where it is refused, the
    /// worker socket, a link's end, the lend, a take or a session's
    /// harness, then what, in lower case letters, digits and `:._-` alone and
    /// 64 bytes at the most, since a need is keyed by it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::SayIntent => "socket:say-intent",
            Self::EndHold => "socket:end-hold",
            Self::SayToMachine => "socket:say-to-machine",
            Self::SayToKind => "socket:say-to-kind",
            Self::SayToReceptors => "socket:say-to-receptors",
            Self::Steer => "socket:steer",
            Self::SayProgram => "socket:say-program",
            Self::RunThere => "socket:run-there",
            Self::SproutThere => "socket:sprout-there",
            Self::RunFence => "socket:run-fence",
            Self::SproutFence => "socket:sprout-fence",
            Self::SproutFolder => "socket:sprout-folder",
            Self::LinkStart => "link:start",
            Self::LinkGate => "link:gate",
            Self::LinkSteer => "link:steer",
            Self::LinkUpdate => "link:update",
            Self::LinkBrake => "link:brake",
            Self::LinkStop => "link:stop",
            Self::LinkStartsOf => "link:starts-of",
            Self::LinkEntries => "link:entries",
            Self::LinkTake => "link:take",
            Self::LinkCarry => "link:carry",
            Self::LinkEnd => "link:end",
            Self::LinkRun => "link:run",
            Self::LinkQuestRead => "link:quest-read",
            Self::LendCutOff => "lend:cut-off",
            Self::LendNotNamed => "lend:not-named",
            Self::LendBudget => "lend:budget",
            Self::LendPath => "lend:path",
            Self::LendModel => "lend:model",
            Self::LendCost => "lend:cost",
            Self::LendDay => "lend:day",
            Self::LendSpendWatch => "lend:spend-watch",
            Self::LendBeside => "lend:beside",
            Self::TakeHarness => "take:harness",
            Self::TakePi => "take:pi",
            Self::HarnessSpawn => "harness:spawn",
            Self::HarnessGit => "harness:git",
            Self::HarnessCarryGit => "harness:carry-git",
            Self::HarnessReload => "harness:reload",
        }
    }

    /// What the refused act is of, in eight plain words at the most: a
    /// need is put about these, so a session of that area takes it.
    pub const fn about(self) -> &'static [&'static str] {
        match self {
            Self::SayIntent => &["message", "intent", "hold", "pivot"],
            Self::EndHold => &["message", "hold", "end"],
            Self::SayToMachine => &["message", "machine", "group"],
            Self::SayToKind => &["message", "group", "kind"],
            Self::SayToReceptors => &["message", "receptors", "group"],
            Self::Steer => &["message", "steer", "machine", "answer"],
            Self::SayProgram => &["message", "program", "send", "node"],
            Self::RunThere => &["run", "command", "machine", "named"],
            Self::SproutThere => &["sprout", "session", "machine", "named"],
            Self::RunFence => &["run", "command", "fence", "strict"],
            Self::SproutFence => &["sprout", "session", "fence", "strict"],
            Self::SproutFolder => &["sprout", "session", "folder", "tree"],
            Self::LinkStart => &["link", "start", "session", "machine"],
            Self::LinkGate => &["link", "gate", "lend", "quest", "given"],
            Self::LinkSteer => &["link", "steer", "session"],
            Self::LinkUpdate => &["link", "update", "machine", "build"],
            Self::LinkBrake => &["link", "brake", "starts", "mark"],
            Self::LinkStop => &["link", "stop", "record"],
            Self::LinkStartsOf => &["link", "starts", "agents", "list"],
            Self::LinkEntries => &["link", "entries", "session", "log"],
            Self::LinkTake => &["link", "take", "build", "node"],
            Self::LinkCarry => &["link", "carry", "quest", "session"],
            Self::LinkEnd => &["link", "end", "session"],
            Self::LinkRun => &["link", "run", "command", "machine"],
            Self::LinkQuestRead => &["link", "quest", "read", "record", "document"],
            Self::LendCutOff => &["lend", "cut", "machine", "model"],
            Self::LendNotNamed => &["lend", "machine", "named", "budget"],
            Self::LendBudget => &["lend", "budget", "model", "cap"],
            Self::LendPath => &["lend", "path", "method", "upstream"],
            Self::LendModel => &["lend", "model", "choice", "price"],
            Self::LendCost => &["lend", "request", "cost", "tokens"],
            Self::LendDay => &["lend", "day", "cap", "spend"],
            Self::LendSpendWatch => &["lend", "spend", "watch", "budget"],
            Self::LendBeside => &["lend", "worker", "beside", "handed"],
            Self::TakeHarness => &["take", "harness", "unit", "profile", "build"],
            Self::TakePi => &["take", "pi", "unit", "profile", "build"],
            Self::HarnessSpawn => &["harness", "spawn", "session", "fence"],
            Self::HarnessGit => &["harness", "git", "sandbox", "settings"],
            Self::HarnessCarryGit => &["harness", "carry", "git", "tree"],
            Self::HarnessReload => &["harness", "reload", "package", "tree"],
        }
    }
}
