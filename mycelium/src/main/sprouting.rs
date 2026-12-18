//! What `mycelium sprout` takes, what refuses it before a socket is
//! asked, what of it a worker socket is named, and what it says of a
//! node from before a sprout said nobody attends its session, what
//! it tolerates, or that its session has no screen of pi's. Each
//! option opens on one line, which is all its short help says of it;
//! the options only a cell's session says are left out of that help,
//! and listed by the one asked at length.

use std::io;
use std::path::PathBuf;

use mycelium::placement::Need;
use mycelium::wire::{Answer, KindOfWork, NO_SUCH_ASK, PersonsModel, Sprout};

use super::{Output, model, need};

/// Whether a sprout says the person typed its words where it is
/// asked.
#[derive(clap::Args)]
pub(super) struct TypedHere {
    /// Says the person typed the sprout's words where it is asked.
    ///
    /// For a surface of the person's that takes their words and runs
    /// this command with them: the person typed these words at it.
    /// The node keeps that with its mark of the start, which the
    /// session asks of. The person's alone to say, of words: not
    /// with `--asker`, not of a link alone and not from a worker's
    /// session. A node from before the option is asked once more
    /// without it, and this command says so.
    #[arg(long = "typed-here", hide_short_help = true)]
    pub(super) said: bool,
}

#[derive(clap::Args)]
#[expect(clippy::struct_excessive_bools, reason = "each is a flag, said apart")]
pub(super) struct Sprouting {
    /// The machine it starts on; if none, placement chooses.
    ///
    /// The machine it starts on, by name; if none, where placement
    /// chooses, where its folder is a repository's own checkout under
    /// `~/src` fetching from a remote or a bare repository's trunk (this
    /// one where the machine chosen hasn't it), else this one. Name this
    /// one for work on what a checkout holds uncommitted. On one of the
    /// person's own machines outside the cloud, with a cloud machine in
    /// its node's reach, a sprout that names no machine and no `--need`
    /// is asked as needing `cloud`, so name this machine with `--on` to
    /// begin it here. From a worker's session, its own machine or one
    /// beside it, with `--in` its zone, a repository by its host, or
    /// `none` for no repository.
    #[arg(long, value_name = "MACHINE")]
    pub(super) on: Option<String>,
    /// What that machine must be, such as `cloud`.
    ///
    /// What the machine it starts on must be, as for `place`, such as
    /// `cloud`; given again for each. Where no `--on` names one, it
    /// starts on whichever meets them, made for the person if none does.
    /// From a worker's session they choose no machine: it starts below
    /// its own hold, or on the machine `--on` names, only where that
    /// machine is what they say, and none is made for it.
    #[arg(long = "need", value_name = "NEED", value_parser = need)]
    pub(super) needs: Vec<Need>,
    /// A taint of that machine the work doesn't mind.
    ///
    /// A taint of the machine it starts on that the work doesn't
    /// mind, by its key, such as `on-battery`, as for `place`; given
    /// again for each. A machine that takes only work tolerating a
    /// key says the key where it refuses a sprout that names it. A
    /// node older than the option starts nothing for it, and this
    /// command says so.
    #[arg(long = "tolerate", value_name = "KEY")]
    pub(super) tolerates: Vec<String>,
    /// The model its session runs on.
    ///
    /// The model its session runs on, as pi names one, such as
    /// `anthropic/claude-fable-5-2`; if none, the one the machine it
    /// starts on chooses.
    #[arg(long, value_parser = model)]
    pub(super) model: Option<mycelium::wire::Model>,
    /// The folder or place it works in, or `none`.
    ///
    /// The folder it works in, or a place by name, such as
    /// `//shoals/reef` or `reef`; or `none`, for work with no
    /// repository, which begins in a folder of its own on whichever
    /// machine placement chooses, where no folder or place is so named.
    /// Or a repository by its host, such as `example.com:owner/skiff`
    /// or `github:owner/skiff`, which begins in its checkout here, and
    /// where no checkout here is of it begins with none, its session
    /// told to clone it.
    /// A folder said from `~` is the one in this account's home. From
    /// a worker's session `none` begins it on its own machine, below
    /// no tree, and a repository by its host begins it in a tree its
    /// machine cuts of its own checkout of that repository, at its
    /// origin's trunk, and begins nothing where that machine holds
    /// no checkout of it.
    #[arg(long = "in")]
    pub(super) folder: Option<PathBuf>,
    /// The cell it comes from.
    ///
    /// The cell it comes from, by its address or its hypha's id: one
    /// to forty letters, digits and dashes, opening with no dash. A
    /// seed names it by an address alone: a hypha's id is left out
    /// of the seed, and the log of the node asked says so.
    #[arg(long, value_name = "CELL", hide_short_help = true)]
    pub(super) from: Option<String>,
    /// Says a cell asks, not the person.
    ///
    /// Says a cell asks, not the person: its words are weighed as a
    /// peer's. The cell by its address, with words and never a link
    /// alone, `--typed` or `--behind`; its session is told that cell
    /// sprouted it. The node proves nothing of it and trusts nothing
    /// by it. Not from a worker's session, whose node knows who
    /// asks. A node older than the option starts nothing for it.
    #[arg(long, value_name = "ADDRESS", hide_short_help = true)]
    pub(super) asker: Option<String>,
    /// A name for this one start, given again when asking again.
    ///
    /// A name for this one start, given again when asking again
    /// after no answer came, so the start already beginning is
    /// joined, not begun twice. From a worker's session with `--on`
    /// and none, it is asked under a fresh name, said where the ask
    /// fails. A node from before its own socket took a name is asked
    /// once more under none, and this command says so.
    #[arg(long, value_name = "NAME", hide_short_help = true)]
    pub(super) once: Option<String>,
    /// What the person typed, as a cell's session says it.
    ///
    /// From a cell's session: what the person typed that this
    /// start is asked for, as that session says it, in JSON:
    /// `{"line": the SHA-256 of the typed line, "at": when it was
    /// typed, in milliseconds, "changes": [what it asks a look at,
    /// one to eight]}`. The lane is told it as that session's
    /// word, beside how its hold stood then as the node read it;
    /// one that could not be so is left out, as is one said by a
    /// command the session fenced or started through a shell, and
    /// the lane starts all the same.
    #[arg(long, value_name = "JSON", hide_short_help = true)]
    pub(super) typed: Option<String>,
    /// Says the person is behind the cell's session that asks.
    ///
    /// From a cell's session: the person is behind that session, as
    /// it says. The lane is told so as that session's word, beside
    /// how its hold stood then as the node read it; it is left out
    /// as `--typed` is where a command the session fenced or started
    /// through a shell says it, and the lane starts all the same.
    #[arg(long, hide_short_help = true)]
    pub(super) behind: bool,
    /// The models the person named, as a cell's session says them.
    ///
    /// From a cell's session: the models the person named to it,
    /// as that session says them, in JSON: a list of one to eight
    /// `{"model": the model's name in small letters, "at": when
    /// the person typed it, in milliseconds}`. The lane's session
    /// is handed them in its seed as that session's word; they are
    /// left out as `--typed` is where a command the session fenced
    /// or started through a shell says them, and the lane starts
    /// all the same. Any other shape is refused and nothing asked.
    #[arg(long, value_name = "JSON", hide_short_help = true)]
    pub(super) persons_model: Option<PersonsModel>,
    /// The kind of work it hands over: one word, 1 to 32 of a-z, 0-9 and -, a letter first.
    ///
    /// From a cell's session: the kind of work it hands over, in
    /// a word of that session's own, such as `build`. The lane's
    /// session is handed it in its seed, and its harness may
    /// choose the model it runs on by it; beside `--model` that
    /// model stands, and the seed says no kind. A node from before
    /// the word is asked once more without it, its session handed
    /// none, and this command says so. Any other shape is refused
    /// and nothing asked.
    #[arg(long, value_name = "WORD", hide_short_help = true)]
    pub(super) kind: Option<KindOfWork>,
    /// The hypha its session works, where one is made.
    ///
    /// The hypha its session works, by that hypha's id, where one is
    /// already made for the work: its session is told to load that
    /// hypha and make none, and where the load is refused there, to
    /// say so to the session that asked and do nothing more. Without
    /// it, its session makes a hypha of its own. A hypha a session
    /// extends takes no second session: a sprout that names it is
    /// refused, and its asker is told to sprout naming no hypha.
    /// This shares no hypha: one made on another machine than the
    /// session starts on is shared with that machine first, by
    /// `mycelium share QUEST --to MACHINE`, or as `--give` asks. A
    /// node older than the option starts nothing for it, and this
    /// command says so.
    #[arg(long, value_name = "ID")]
    pub(super) quest: Option<String>,
    /// Gives the machine its session starts on the hypha --quest names.
    ///
    /// Gives the machine its session starts on the hypha --quest
    /// names, to write, before anything starts there: a ramus of the
    /// hypha its asker works, and no other. Where it can't be given,
    /// nothing is started. A node older than the option starts
    /// nothing for it, and this command says so.
    #[arg(long, requires = "quest")]
    pub(super) give: bool,
    /// The id its session makes its hypha under.
    ///
    /// The id its session makes its hypha under, where none is made
    /// for the work yet: one to forty letters, digits and dashes,
    /// opening with no dash, minted by who asks, so the hypha can be
    /// said before its session is up. Never beside `--quest`. The
    /// node keeps no id and judges none: its session makes no hypha
    /// under one that stands already, and says so. A node from
    /// before the word is asked once more without it, its session
    /// making that hypha under an id of its own, and this command
    /// says so.
    #[arg(long, value_name = "ID", hide_short_help = true)]
    pub(super) quest_as: Option<String>,
    /// Says nobody attends its session.
    ///
    /// Nobody attends its session: it is started to work with nobody
    /// watching, so it is to put nothing to the person, and neither
    /// is any session it starts. The node's own --unattended says
    /// another thing: that no person works at its machine. The node
    /// that keeps its session keeps the word. A lane sprouted from a
    /// session nobody attends is kept so without this. A node older
    /// than the option starts nothing for it, and this command says
    /// so.
    #[arg(long)]
    pub(super) unattended: bool,
    /// Has pi draw nothing of its session.
    ///
    /// Its session has no screen of pi's: pi draws nothing of it,
    /// since what asks draws it itself. `none` is the one value; left
    /// out, pi draws the session as it draws any. The person's alone
    /// to say: not with `--asker`, and not from a worker's session. A
    /// node older than the option starts nothing for it, and this
    /// command says so.
    #[arg(long, value_name = "none")]
    pub(super) screen: Option<mycelium::wire::Screen>,
    #[command(flatten)]
    pub(super) typed_here: TypedHere,
    /// Declares its lane the strict fence, from a cell's session.
    ///
    /// The fence its lane is declared, `strict` alone: a lane a
    /// cell's session sprouts is then strict whatever that session's
    /// own fence, begun where a strict session's lane is or nowhere.
    /// The word only tightens, so no other is taken, and the person's
    /// own sprout, which starts in no fence, is refused with it. A
    /// node from before the option starts nothing for it.
    #[arg(long, value_name = "strict", value_parser = strict, hide_short_help = true)]
    pub(super) fence: Option<String>,
    /// Joins it from this terminal once it starts.
    ///
    /// Joins it from this terminal once it starts, rather than leaving it
    /// running in no window for Go To to open when it is wanted.
    #[arg(long)]
    pub(super) join: bool,
    #[command(flatten)]
    pub(super) output: Output,
    /// The work: a link alone, or words.
    ///
    /// Options go before them or among them; words that open with a dash
    /// go after `--`.
    #[arg(required = true)]
    pub(super) words: Vec<String>,
}

impl Sprouting {
    /// What it asks the node's own socket to start, beginning in
    /// `folder` where one was found for it, asked from `cwd`. It says
    /// this command is the surface that asks, where the person asks
    /// it: one that says a cell asks names no surface, since no
    /// surface of the person's asked it.
    pub(super) fn asks(&self, folder: Option<PathBuf>, cwd: &std::path::Path) -> Sprout {
        Sprout {
            words: self.words.clone(),
            folder,
            from: self.from.clone(),
            asker: self.asker.clone(),
            on: self.on.clone(),
            needs: self.needs.clone(),
            tolerates: self.tolerates.clone(),
            fence: self.fence.clone(),
            cwd: Some(cwd.to_owned()),
            model: self.model.clone(),
            typed: typed_as_fits(self.typed.as_deref()),
            behind: self.behind,
            quest: self.quest.clone(),
            give: self.give,
            unattended: self.unattended.into(),
            once: None,
            surface: self.asker.is_none().then(|| Sprout::COMMAND.to_owned()),
            typed_here: self.typed_here.said,
            screen: self.screen.unwrap_or_default(),
            quest_as: self.quest_as.clone(),
            persons_model: self.persons_model.clone().unwrap_or_default(),
            kind: self.kind.clone(),
        }
    }
}

/// The one fence `--fence` takes, as said, or why another is none.
fn strict(said: &str) -> Result<String, String> {
    if said == "strict" {
        return Ok(said.to_owned());
    }
    Err(
        "a sprout asks for the strict fence or names none, since its lane is never looser \
         than its asker's: say --fence strict or leave the option out"
            .to_owned(),
    )
}

/// What `mycelium sprout --fence strict` says where the node whose
/// own socket it asked is from before a sprout said its fence there:
/// that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// word could start a lane looser than the one asked for. It ends on
/// where the word is taken until a build there reads it.
const BEFORE_FENCE: &str = "the node here is from before --fence at its own socket, so nothing \
                            was started, since without the word a looser lane could start; \
                            ask from a worker's session, whose socket takes it, until a \
                            build of mycelium here reads it";

/// Whether `answer` is how a node from before a sprout said its
/// fence at the node's own socket refuses the sprout that says so:
/// as a request it can't read, naming that key, or, where it is from
/// before a sprout was a node's own to judge, naming the sprout
/// itself, so that node is asked no start either.
fn refused_before_fence(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `fence`";
    let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
    matches!(answer, Answer::Err(why) if why.starts_with(unread) || no_sprouts(why))
}

/// What `mycelium sprout --give` says where the node it asked, at
/// either socket, is from before a sprout asked that its quest be
/// given: nothing began, and the same ask without the word would
/// start a session where its quest isn't held.
const BEFORE_GIVE: &str = "the node here is older than --give, so nothing was started: \
                           `mycelium sprout -- WORDS`, with no --quest and no --give, starts \
                           a lane that makes a hypha of its own";

/// What refuses a sprout a worker socket was asked as `ask`, where
/// `answer` says its node is from before a word it said, each as
/// an ask it can't read, naming that key: that its quest be given
/// ([`BEFORE_GIVE`]), that nobody attends it, or what it tolerates.
pub(super) fn below_before(
    ask: &serde_json::Value,
    answer: &serde_json::Value,
) -> Option<io::Error> {
    let unread = format!("{NO_SUCH_ASK}: unknown field `give`");
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    if ask["Sprout"].get("give").is_some() && refused.is_some_and(|why| why.starts_with(&unread)) {
        return Some(io::Error::other(BEFORE_GIVE));
    }
    if below_before_unattended(ask, answer) {
        return Some(before_unattended());
    }
    below_before_tolerate(ask, answer).then(before_tolerate)
}

/// What refuses `--quest` beside `--quest-as`, before either socket
/// is asked: one names a hypha already made and the other the id one
/// is made under, and a node from before the second, asked once more
/// without it, would start a lane on the first alone.
const QUEST_AND_ITS_ID: &str = "--quest names a hypha already made and --quest-as the id one \
                                is made under, and a sprout takes one of them, so nothing was \
                                started: leave one out";

/// What refuses `--asker` from a worker's session, before its socket
/// is asked: the node there knows who asks by its hold.
const ASKER_BELOW: &str = "--asker says which cell asks at the node's own socket; a worker's \
                           session is known to its node by its hold, so nothing was started: \
                           ask again without it";

/// What refuses `--screen` from a worker's session, before its socket
/// is asked: a session such a one starts is one pi draws.
const SCREEN_BELOW: &str = "--screen asks the node's own socket for a session with no screen \
                            of pi's, which the person alone asks for; a session that a \
                            worker's session starts is one pi draws, so nothing was started: \
                            ask again without it";

/// What refuses `--typed-here` from a worker's session, before its
/// socket is asked: what such a session asks, a cell asks.
const TYPED_HERE_BELOW: &str = "--typed-here says at the node's own socket that the person \
                                typed a sprout's words where it was asked, which a surface of \
                                theirs alone says; a worker's session is none, so nothing was \
                                started: ask again without it";

/// What `mycelium sprout --screen none` says where the node it asked
/// is from before a sprout said its session has no screen of pi's:
/// that node refused the whole ask, so nothing began, and the command
/// asks nothing in its stead, since the same ask without the word
/// starts a session pi draws, which what asked for this one shows
/// nothing of. It ends on the two things its asker can do.
const BEFORE_SCREEN: &str = "the node here is from before --screen, so nothing was started, \
                             since without the word a session pi draws would start. Ask again \
                             without --screen for such a session, or with it once this \
                             machine's mycelium is this command's build or a later";

/// Whether `answer` is how a node from before a sprout said its
/// session has no screen of pi's refuses, at its own socket, the
/// sprout that says so: as a request it can't read, naming that key,
/// or, where it is from before a sprout was a node's own to judge,
/// naming the sprout itself, so that node is asked no start either.
fn refused_before_screen(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `screen`";
    let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
    matches!(answer, Answer::Err(why) if why.starts_with(unread) || no_sprouts(why))
}

/// What `mycelium sprout --unattended` says where the node it asked is
/// from before a sprout said nobody attends its session, at either
/// socket: that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// word starts a lane somebody attends. No call mends it, so it says
/// what would and whose that is to bring about, and who is told ends
/// it ([`before_unattended`]).
const BEFORE_UNATTENDED: &str = "the node here is older than --unattended, so nothing was \
                                 started: it would start the lane as one somebody attends. \
                                 What mends it is a build of mycelium here that keeps the \
                                 word, this command's build or a later, which is for whoever \
                                 keeps this machine to bring about. No call starts such a \
                                 lane on this machine until then: ";

/// What refuses a sprout that said nobody attends its session, once a
/// node from before the word has refused it ([`BEFORE_UNATTENDED`],
/// then who is told).
fn before_unattended() -> io::Error {
    io::Error::other(format!("{BEFORE_UNATTENDED}{}", mycelium::acts::TELLS))
}

/// Whether `answer` is how a node from before a sprout said nobody
/// attends its session refuses, at its own socket, the sprout that
/// says so: as a request it can't read, naming that key, or, where it
/// is from before a sprout was a node's own to judge, naming the
/// sprout itself. The command asks that node for the start it judged
/// here, which such a node reads without the word, so it is asked
/// nothing more either.
fn refused_before_unattended(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `unattended`";
    let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
    matches!(answer, Answer::Err(why) if why.starts_with(unread) || no_sprouts(why))
}

/// Whether `answer` is how a worker socket from before a sprout said
/// nobody attends its lane refuses the `ask` that says so: as an ask
/// it can't read, naming that key, so nothing of it began. No other
/// refusal is this, nor this one of an ask that said no such word.
fn below_before_unattended(ask: &serde_json::Value, answer: &serde_json::Value) -> bool {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    ask["Sprout"].get("unattended").is_some()
        && refused
            .and_then(|why| why.strip_prefix(NO_SUCH_ASK))
            .is_some_and(|why| why.starts_with(": unknown field `unattended`"))
}

/// What refuses the sprout `asked` in `realm` before either socket
/// is asked, as a call asked wrongly: `--asker`, `--screen` or
/// `--typed-here` given where it is asked `below`, of a worker socket; the word `--quest`
/// was given, where it is no quest's id, said in the option's own
/// name, or beside `--quest-as` ([`QUEST_AND_ITS_ID`]); or the taints
/// it says it tolerates, where they are more or longer than a sprout
/// may name ([`mycelium::sprout::keys_refused`]), said as a node says
/// it, since a node from before that bound judges nothing of them.
pub(super) fn asked_wrongly(asked: &Sprouting, realm: &str, below: bool) -> Option<io::Error> {
    if below && asked.asker.is_some() {
        return Some(super::asked_wrongly_by(ASKER_BELOW));
    }
    if below && asked.screen.is_some() {
        return Some(super::asked_wrongly_by(SCREEN_BELOW));
    }
    if below && asked.typed_here.said {
        return Some(super::asked_wrongly_by(TYPED_HERE_BELOW));
    }
    if asked.quest.is_some() && asked.quest_as.is_some() {
        return Some(super::asked_wrongly_by(QUEST_AND_ITS_ID));
    }
    let quest = asked.quest.as_deref();
    let quest = quest.and_then(|quest| mycelium::sprout::a_quests_id(quest, "--quest", None).err());
    quest
        .or_else(|| mycelium::sprout::keys_refused(&asked.tolerates, realm))
        .map(super::asked_wrongly_by)
}

/// What `mycelium sprout --tolerate` says where the node it asked is
/// from before a sprout said what it tolerates, at either socket:
/// that node refused the whole ask, so nothing began, and the command
/// asks nothing in its stead, since the same ask without its keys is
/// another: the machine it names refuses it again, or it goes to one
/// that asks no toleration. No call mends it, so it says what would
/// and whose that is to bring about, and who is told ends it
/// ([`before_tolerate`]).
const BEFORE_TOLERATE: &str = "the node here is older than a sprout's --tolerate, so nothing \
                               was started: without the word it would weigh each machine as \
                               for work that tolerates nothing. What mends it is a build of \
                               mycelium here that reads the word, this command's build or a \
                               later, which is for whoever keeps this machine to bring about. \
                               Until then no call asked of the node here sprouts a lane that \
                               tolerates a taint: ";

/// What refuses a sprout that said what it tolerates, once a node
/// from before the word has refused it ([`BEFORE_TOLERATE`], then who
/// is told).
fn before_tolerate() -> io::Error {
    io::Error::other(format!("{BEFORE_TOLERATE}{}", mycelium::acts::TELLS))
}

/// Whether `answer` is how a node from before a sprout said what it
/// tolerates refuses, at its own socket, the sprout that says so: as
/// a request it can't read, naming that key. It is asked only of a
/// sprout that said one, since the same words of any other are the
/// node's own to say. One from before a sprout was a node's own to
/// judge is none of this: it is asked the start judged here, whose
/// work tolerates the same, as every node reads a start's.
fn refused_before_tolerate(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `tolerates`";
    matches!(answer, Answer::Err(why) if why.starts_with(unread))
}

/// Whether `answer` is how a worker socket from before a sprout said
/// what it tolerates refuses the `ask` that says so: as an ask it
/// can't read, naming that key, so nothing of it began. No other
/// refusal is this, nor this one of an ask that said no such word.
fn below_before_tolerate(ask: &serde_json::Value, answer: &serde_json::Value) -> bool {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    ask["Sprout"].get("tolerates").is_some()
        && refused
            .and_then(|why| why.strip_prefix(NO_SUCH_ASK))
            .is_some_and(|why| why.starts_with(": unknown field `tolerates`"))
}

/// What refuses a sprout asked at the node's own socket, where
/// `answer` says its node is from before a word it said and so
/// refused the whole ask: the quest it names, where the same ask
/// without it would start a lane making a quest of its own; that
/// nobody attends it, where the same ask without the word starts a
/// lane somebody attends; that its session has no screen of pi's,
/// where the same ask without the word starts one pi draws; the
/// fence it asks for, where the same ask without the word could
/// start a lane looser than that; or what it tolerates, where the
/// same ask without its keys is weighed as work that tolerates
/// nothing. Each is asked only of a sprout that said the word, but
/// the quest, whose refusal only such a sprout meets.
pub(super) fn before_a_word(asked: &Sprouting, answer: &Answer) -> Option<io::Error> {
    let no_give = "not a request: unknown field `give`";
    if matches!(answer, Answer::Err(why) if asked.give && why.starts_with(no_give)) {
        return Some(io::Error::other(BEFORE_GIVE));
    }
    if super::refused_before_quest(answer) {
        return Some(io::Error::other(super::BEFORE_QUEST));
    }
    if asked.unattended && refused_before_unattended(answer) {
        return Some(before_unattended());
    }
    if asked.screen.is_some() && refused_before_screen(answer) {
        return Some(io::Error::other(BEFORE_SCREEN));
    }
    if asked.fence.is_some() && refused_before_fence(answer) {
        return Some(io::Error::other(BEFORE_FENCE));
    }
    (!asked.tolerates.is_empty() && refused_before_tolerate(answer)).then(before_tolerate)
}

/// Whether `word`, as `--in` names it from a worker's session, goes
/// to the node as said and not as a folder's whole path: the word
/// that asks for no repository ([`mycelium::sprout::NONE`]), in any
/// case and nothing more, or a repository as a tree's record spells
/// one, `<host>:<owner>/<repo>` ([`mycelium::sprout::carried`]),
/// which its machine cuts a tree of. The node judges each.
pub(super) fn goes_as_said(word: &str) -> bool {
    word.eq_ignore_ascii_case(mycelium::sprout::NONE) || mycelium::sprout::carried(word).is_some()
}

/// What a sprout through a worker socket says before it asks, after
/// the command's name: what the ask waits on, and what its asker is
/// left with where the command is ended first. The node answers only
/// once a session of the lane is present, which may be minutes where
/// a machine cuts a tree first, and the command reads that answer
/// under no bound of its own, so a caller that ends it hears nothing
/// after while the lane may begin all the same. `once` is the name
/// the ask goes under, the command's own making or its asker's:
/// asking again under it joins the lane, and under none begins a
/// second.
pub(super) fn waits_on(once: Option<&str>) -> String {
    match once {
        Some(name) => format!(
            "asking the node under the name {name}. It answers once a session of the lane is \
             present, which may be minutes where a machine cuts a tree first, and this \
             command waits that long. If this command is ended first the lane may begin all \
             the same: asking again with --once {name} answers with that lane, or begins it \
             where it never began, and begins no second"
        ),
        None => "asking the node under no name. It answers once a session of the lane is \
                 present, and this command waits that long. If this command is ended first \
                 the lane may begin all the same, and asking again begins a second: say --once \
                 with a name of your choosing and asking again can't"
            .to_owned(),
    }
}

/// What the sprout `asked` names beside its words and where it
/// begins, as the worker socket takes each: the name it goes under,
/// `once`, its model, what its machine must be and what it tolerates
/// of it, the cell it comes from, the quest its session works and
/// the id it makes one under, the fence it asks for and the kind
/// of work it hands over,
/// each only where it is named, so a node from before it took
/// one refuses the ask naming the field rather than dropping it. And
/// what its asker says the person typed, where `--typed` says it in
/// JSON: any JSON goes, for the node to judge, and words that are
/// none are left out and said, the lane asked all the same. And that
/// the person is behind its asker, where `--behind` says so.
pub(super) fn named_too(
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
    if !asked.tolerates.is_empty() {
        more.insert("tolerates".to_owned(), asked.tolerates.clone().into());
    }
    if let Some(from) = &asked.from {
        more.insert("from".to_owned(), from.as_str().into());
    }
    if let Some(quest) = &asked.quest {
        more.insert("quest".to_owned(), quest.as_str().into());
    }
    if let Some(under) = &asked.quest_as {
        more.insert("quest_as".to_owned(), under.as_str().into());
    }
    if asked.give {
        more.insert("give".to_owned(), true.into());
    }
    if asked.unattended {
        more.insert("unattended".to_owned(), true.into());
    }
    if let Some(fence) = &asked.fence {
        more.insert("fence".to_owned(), fence.as_str().into());
    }
    if asked.behind {
        more.insert("behind".to_owned(), true.into());
    }
    if let Some(named) = &asked.persons_model {
        more.insert(PersonsModel::KEY.to_owned(), named.seeded());
    }
    if let Some(kind) = &asked.kind {
        more.insert(KindOfWork::KEY.to_owned(), kind.as_str().into());
    }
    match asked.typed.as_deref().map(serde_json::from_str) {
        Some(Ok(typed)) => {
            more.insert("typed".to_owned(), typed);
        }
        Some(Err(error)) => mycelium::lines::tell(&format!(
            "mycelium sprout: --typed is left out, since it is no JSON ({error}): the lane is \
             asked all the same and is told nothing of what was typed"
        )),
        None => {}
    }
    Ok(more)
}

/// What `--typed` says, as a sprout at the node's own socket carries
/// it: read as the node reads it ([`mycelium::wire::Typed::or_none`]),
/// so what is no JSON, or none a harness says, is left out here and
/// said, where its asker reads it, and the lane asked all the same.
pub(super) fn typed_as_fits(said: Option<&str>) -> Option<mycelium::wire::Typed> {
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
            super::sprout_drawn::note(&format!(
                "--typed is left out, since {why}: the lane is asked all the same and is told \
                 nothing of what was typed"
            ));
            None
        }
    }
}

/// The words a sprout is asked once more without, of a node from
/// before one: those of the person its asker says, the id its
/// hypha is made under and the kind of work it hands over. Each by
/// its key on the ask, how a line says a sprout said it, and what
/// comes of a sprout asked without it.
const ASKED_WITHOUT: [(&str, &str, &str); 7] = [
    (
        "typed",
        "what was typed",
        "the lane is told nothing of what was typed",
    ),
    (
        "behind",
        "the person is behind it",
        "the lane is told nothing of who is behind it",
    ),
    (
        "surface",
        "which surface asks it",
        "its start is kept as one no surface asked",
    ),
    (
        "typed_here",
        "its words were typed where it was asked",
        "its session isn't told the person typed them",
    ),
    (
        "quest_as",
        "the id its hypha is made under",
        "its session makes that hypha under an id of its own",
    ),
    (
        PersonsModel::KEY,
        "which models the person named",
        "its session is told of none",
    ),
    (
        KindOfWork::KEY,
        "its kind of work",
        "its session is handed none",
    ),
];

/// What its asker is told of a sprout asked once more without the
/// word a node from before it refused it for, and what `comes` of
/// that.
fn asked_without(said: &str, comes: &str) -> String {
    format!(
        "the node here is from before a sprout said {said}, so it is asked once more without \
         it: {comes}"
    )
}

/// The word of [`ASKED_WITHOUT`] that `why` refuses an ask for as a
/// node from before it took that key does, after `asked`, how that
/// node says it can't read an ask: naming the key as a field it
/// doesn't know.
fn unread(why: &str, asked: &str) -> Option<(&'static str, String)> {
    let named = why.strip_prefix(asked)?.strip_prefix(": unknown field `")?;
    let (key, said, comes) = ASKED_WITHOUT.iter().find(|(key, ..)| {
        let after = named.strip_prefix(*key);
        after.is_some_and(|rest| rest.starts_with('`'))
    })?;
    Some((*key, asked_without(said, comes)))
}

/// Takes out of `ask`, a sprout as a worker socket is asked it, the
/// word of [`ASKED_WITHOUT`] that `answer` refuses it for as a node
/// from before it took that key does: as an ask it can't read, naming
/// the key, so nothing of it began and the same ask without the key
/// is the one that node takes. Answered what to tell its asker.
/// None, and nothing is taken out, of any other refusal, and of
/// this one where the ask said no such word.
pub(super) fn below_before_word(
    ask: &mut serde_json::Value,
    answer: &serde_json::Value,
) -> Option<String> {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str)?;
    let (key, without) = unread(refused, NO_SUCH_ASK)?;
    ask["Sprout"].as_object_mut()?.remove(key).map(|_| without)
}

/// What its asker is told of a sprout asked once more under no name,
/// of a node from before its own socket took one.
const UNDER_NONE: &str = "the node here is from before its own socket took a sprout's name, so \
                          it is asked once more under none: asking again begins a second";

/// As [`below_before_word`], of `asked`, a sprout as the node's own
/// socket is asked it, which refuses an ask it can't read as no
/// request. Its name is taken out the same way where that node
/// refuses the ask naming `once`, and of no other refusal or silence,
/// under which the first ask may have begun something.
pub(super) fn before_word(asked: &mut Sprout, answer: &Answer) -> Option<String> {
    let Answer::Err(why) = answer else {
        return None;
    };
    if why.starts_with("not a request: unknown field `once`") {
        return asked.once.take().map(|_| UNDER_NONE.to_owned());
    }
    let (key, without) = unread(why, "not a request")?;
    let said = match key {
        "typed" => asked.typed.take().is_some(),
        "surface" => asked.surface.take().is_some(),
        "typed_here" => std::mem::take(&mut asked.typed_here),
        "quest_as" => asked.quest_as.take().is_some(),
        PersonsModel::KEY => !std::mem::take(&mut asked.persons_model).unsaid(),
        KindOfWork::KEY => asked.kind.take().is_some(),
        _ => std::mem::take(&mut asked.behind),
    };
    said.then_some(without)
}
