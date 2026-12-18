# The Command's Parts

The files of `../main.rs`, the command, kept apart from it. Each
file of code here is a module of the program alone, named there by
its path, since the crate's own modules sit beside `../main.rs`.

Many entries because `../main.rs` gives up one command's part to a
file at a time and takes no new one itself: each file here is one
command or one thing several share, and a file a part reads better
than fewer, longer ones.

- `acting.rs`: `mycelium act`, the act asked of this machine's node,
  or of the worker socket by a session that has no node's socket,
  with the one word it takes where one is typed and, asked with
  `--input`, fed the command's standard input.
- `agent_machines.rs`: what `mycelium rooms` is asked to do of the
  machines made for agents to share.
- `asking.rs`: the flags that say what a machine must be for work
  placed, run or started.
- `attaching.rs`: what `mycelium attach` takes: which session it
  joins, and where.
- `balancing.rs`: what `mycelium balance` takes and prints, the
  realm's balance now, each minute or over the hours kept, and, asked
  of its providers' programs, what they rent against the node's book.
- `bulk_landing.rs`: the landing end of a bulk stream, as sshd starts
  it for a pinned key that asked `mycelium bulk`, landing where this
  machine's node says it keeps its scratch, and telling that node
  as a session's last part lands.
- `forking.rs`: what `mycelium fork` takes, and the fork it asks
  the node for.
- `sensing.rs`: `mycelium sensed` and `mycelium senseable`, what a
  cell is told of what it senses and what may be sensed on this
  machine, each asked of the node's own socket or the worker socket.
- `glimpsing.rs`: what `mycelium node --glimpse` takes, the daemons
  a node reads a glimpse of.
- `harness_flags.rs`: what `mycelium node` is told of its sessions'
  harness, `--harness-state` and `--harness-link`.
- `held_own.rs`: the hold a session on a worker machine runs in, as
  `mycelium holds` asks it of its node, giving up on a node that
  takes the ask and doesn't answer within its bound.
- `held_within.rs`: what `mycelium holder` is told of the words
  each start of its program runs within, and the words it makes of
  them.
- `helped.rs`: what `mycelium --help` and each command's own help
  print, laid in the one order docs/commands.md gives a help, the
  root's commands set under headings that name what each set holds,
  and the help a command typed with none of those under it prints,
  bare `mycelium` among them.
- `helped_json.rs`: a command's help as a program reads it, the
  terminal kit's `help/1` on one line, made from what each command
  declares to clap and answered where a line that asks for help says
  `--format json`, `--format jsonl` or `--json`.
- `here.rs`: a run that names the machine its asker is on, asked by
  a session on a worker machine: which machine that is, read from
  its worker socket; which run a child of the command gives whole;
  and the command run as that child, written, ended and stopped as
  a run on another machine is, with no node asked a run.
- `hosted.rs`: joining a conversation a pi host on this machine
  holds, `mycelium attach --host`'s work.
- `hyphae_asked.rs`: what is asked of the quests a node holds by the
  words after `hyphae`, and how each is read and printed: the list a
  table at a terminal, of the quests that haven't ended, the one
  changed last at its end and the rest counted under it, and every
  row into a pipe, as it always was.
- `below.rs`: a run or an act asked of the worker socket by a
  session that has no node's socket: the one ask, what it writes as
  it comes, and the input an act is fed after it.
- `bearing.rs`: what `mycelium bearing` takes: a file's text laid
  at this machine's node as the realm's bearing, and the bearing
  the node shows beside the socket printed, the node asked nothing.
- `began.rs`: what `mycelium sprout` says of where the session it
  started began, and of one its node says has no starter.
- `keeper.rs`: the machine that keeps copies of the quests a node
  shares, as `--ssh-keeps-copies` names it.
- `keeps.rs`: what a node keeps going for as long as it runs, beside
  what it serves: its probing, its ways, its counting of itself and,
  built for x86_64 Linux, with glibc or linked whole against musl, the
  allocator whose thread gives the memory it frees back to its
  machine, and which takes no lock for most of what a thread asks.
- `laying.rs`: what `mycelium run --lay` and `mycelium ran` take,
  the laying and the ask each puts to its node's own socket or the
  worker socket it was told, a stranger's laying under its own
  key, and the holder a node starts for a laid run.
- `made_said.rs`: what `mycelium made` takes, and the word it says
  to this machine's node for the program that made a machine.
- `node_awaited.rs`: how long a process a pinned key started waits
  on this machine's node, and what says no node serves at a socket
  yet.
- `of_started.rs`: what a session on a worker machine asks of a
  lane its cell sprouted, by the id its sprout was answered: its
  end and its carry to another machine, each asked of the worker
  socket its node named to it.
- `opened_for.rs`: a session on another machine opened through this
  one for a key a hand pinned, of a machine that didn't make this
  one: only where this machine's node joins it by a provider's
  program, and told in one sentence whatever keeps it back.
- `own_node.rs`: this machine's own node as `mycelium follow` asks
  it: which machine this is, how each machine's last take ended,
  and to take a build; and the run of `mycelium follow` itself,
  with how one a session asked for ends.
- `piped.rs`: `mycelium attach --piped`, the end at a hold of a join
  carried through a pipe for a terminal on another machine, and
  `mycelium attach --back`, which joins back a window that waits,
  and the window's own half: it waits by a token, asks its node to
  have it joined back, and joins through the stream that comes,
  again while the session is held.
- `program_carries.rs`: what `mycelium carry` takes of a program
  that asks one, `--stands` and `--withdrawn`, and the carry and the
  taking back it asks this machine's node for.
- `reader.rs`: whether what read a command's output has gone, as
  `| head` goes once it has read all it wanted, so the command ends
  quietly.
- `receptor_saying.rs`: what `mycelium receptors say` takes, and the
  record and items a receptor's say writes.
- `receptors_listed.rs`: what is asked of the receptors by the words
  after `receptors`, and the list of them that `mycelium receptors
  list` prints: the rows `mycelium cells` draws under its receptors,
  and at a terminal a table.
- `refused.rs`: how the refusal a command ends on is said, its one
  line where a program reads it and, at a terminal, what was refused
  with the rest of the sentence under it.
- `regrowing.rs`: what `mycelium regrow` takes, and the regrow it
  asks its node's own socket or the worker socket it was told.
- `renaming.rs`: what `mycelium rename` takes, and how it asks the
  node which machines and sessions there are before a hypha is
  renamed.
- `running.rs`: what `mycelium run` takes, where a run is asked,
  of the node, of a session's worker socket or of neither where it
  runs here (`here.rs`), a run asked at a
  commit (`--commit REPOSITORY@ID`), asked once of the one machine
  it names, a run fed its asker's input (`--input`), and a
  stranger's run (`--stranger`), asked only where a machine says
  the words one goes through; which run a session asks of its
  worker socket, and the cores and taints it says there; and a run
  asked of a node until a machine takes it, asked of another where
  the one placed turned it away, and how `mycelium run` ends where
  none ran it.
- `sending.rs`: what `mycelium send` takes: who says the line, a
  session by its name or a program that is no session by its label,
  what the node is asked to send for either, and a session's line
  asked of the worker socket where the process was told one.
- `sharing.rs`: what `mycelium share` and `mycelium unshare` take,
  how a share gives its quest, how an unshare stops one, and how
  long past its bound a share told to wait may take to answer.
- `sprout_drawn.rs`: how `mycelium sprout` says its lines, each after
  the command's name where a program reads them and, at a terminal,
  where it started under the done mark with what opens it under that,
  the line to type alone.
- `sprout_gives.rs`: what `mycelium sprout --give` asks, and what the
  command says of a node from before a sprout asked it.
- `sprout_refused.rs`: how `mycelium sprout` refuses what it never
  asks a node, or asks no more of one: as a failure, its refusal
  printed first as a socket answers one where JSON is asked for.
- `sprout_stays.rs`: what `mycelium sprout --stays` says, why its
  session stays on the machine it starts on, and what the command
  says of a node from before a sprout said it; a module of
  `sprouting.rs`.
- `sprouting.rs`: what `mycelium sprout` takes, and the surface it
  says asks.
- `stands_asked.rs`: what `mycelium stands` takes, and how the
  sessions it names stand as the node asked answers, on its own
  machine or on the machine `--on` names; and what `mycelium
  sessions` takes, the node's list or, with `--on`, a machine's own
  sessions as its own node says them.
- `starts_asked.rs`: `mycelium starts MACHINE`, this machine's node
  asked to have a machine it made stop, resume or list its agents'
  starts, at its own socket or, by a session with no node's socket,
  at the worker socket.
- `starting.rs`: what `mycelium start` takes, and the start it asks
  the node for.
- `tabled.rs`: what `mycelium sessions`, `mycelium messages` and
  `mycelium health` draw for a person at a terminal, a table, a list
  and a table, in place of the line of JSON a pipe still gets, and the
  writing of that line; the table any other list draws for a
  person; and the person a list of several parts is set for, read
  once, who draws each table and says each line beside them. And
  what `mycelium business` and `mycelium taken-up` print, each the
  answer of a node asked one thing, as one line whoever reads it:
  what it has on each machine it links, or why none of it can be
  told whole, and the hyphae it took up from the workers that began
  them, the answer's own object.
- `taken.rs`: what a worker socket takes of each of the command's
  acts, and the words that refuse one it doesn't where the node on
  the machine runs as another account.
- `unheld.rs`: what `mycelium holds ID` and `mycelium attach` say of
  a hold that isn't held any more, how it ended and the last it
  showed, and of the last start of its program that failed, which
  `holds ID` says of a hold that stands too.
- `worker_reads.rs`: which socket a read of the realm goes through
  where a session has no node socket of its own.
- `timed.rs`: what `mycelium timings` takes and prints: how long
  the acts this machine kept took or, asked for the moves, one line
  of them and a line a move, read from this machine's folders or,
  for a session on a worker machine, asked of its node at the
  worker socket.
- `unit_said.rs`: what a node's unit said of its start in the node's
  environment, and the node started again with each said as its flag
  instead.
- `updating.rs`: what `mycelium update` asks and of which socket,
  the node's own or the worker socket a session was told.
- `vita.rs`: what `mycelium vita` takes and prints, and what
  `mycelium unanswered` prints, the whole of its row of questions.
- `watching.rs`: what `mycelium watch` takes and prints, the
  messages of groups as the node says them, or what answers the
  lines the node said under a program's label, as a worker socket
  says it.
- `tests/`: the command's cases that stand in files of their own.

Many entries because `../main.rs` gives up one concern of the
command to a file at a time: each file here is read by itself, and a
file a concern reads better than fewer, longer ones.
