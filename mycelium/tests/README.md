# Tests

Tests of the `mycelium` command as its own process, for what only shows
across one: what it reads from its environment, what it leaves on disk,
and how much memory it holds.
The rest of the tests sit beside the code they prove, in `src/`.

Many entries because cargo builds a test of its own only from an entry
right in this folder, and each is one thing the command does across a
process, named for it, so two sharing a file would hide one from a
reader.

- `acted.rs`: `mycelium act NAME --on MACHINE` asking its node once
  for the act by its name and its machine alone, writing what the act
  writes and ending as it ended; a refusal said in the node's words
  and ending 255, never asked again; a node from before named
  acts said as that, with nothing run; and, as a worker's process
  with no node's socket, the act asked of the worker socket by its
  machine and name alone, a refusal there said once and an older
  node's as who to tell
- `another_accounts_node.rs`: the command told a worker socket that
  another account holds, with no node's socket where its realm's
  goes, as a session is where the node on its machine runs as
  another account: a read that socket takes, what the holds ask of
  it and what asks no node each asked as before and refused
  nothing, but the list of its holds, refused where nothing answers
  there and none is held, saying the hold it runs in wasn't read;
  and an act, and `holds kept`, asked where the worker
  socket is the asker's own, or its holder can't be told, each asked
  of its node's socket; an act a node alone does refused
  whole, by each word of the command and whichever realm it is held
  in, saying whose the node is and who can ask it; a share, a carry
  and a run in a shape that socket doesn't take refused naming the
  one call it takes, and so a send for a program, for another realm
  or that only proposes, while a line under a session's name is
  asked of that socket and refused nothing; `said` refused saying where the person's
  words are read, and `holds kept` where a node's kept holds are;
  each refusal ending 77 with nothing printed; and a session's
  entries asked of the worker socket it was told and printed, said
  of a node from before it read them, a refusal that only quotes
  the parser's words said as that socket said it, and refused
  nothing where another account holds that socket
- `as_a_node/`: a socket answered as a node's is, one answer an ask
  and every machine it knows whenever asked, that `followed.rs` asks
- `asked.rs`: the command line ending by core.nix's terminal kit's
  table, with a realm set and without: a wrong ask 64, said as the kit
  says a failure with what to try, each line marked where stderr is
  the journal's and none where it isn't, words mycelium itself
  refuses 64 with their line, a misnamed host `--on` another machine
  among them before any dial and a realm that opens with a dash
  however it is said, a group whose line goes on and names none of
  its commands or asks for JSON 64, help, the version, bare
  `mycelium` and a group typed with none of its commands 0, each of
  the last two printing its help on stdout, the help of `--may-wait` saying what it does for a
  placing, a run and a start and that of `--need` naming the machine
  as what says and uses its cores and memory, that of a sprout's
  `--tolerate` saying what a key is, where a machine says it and what
  an older node does, that of the commands that read calling a
  machine a machine or a worker machine, that of what is asked of a
  machine this one made calling it a machine, as does that of a
  sprout, a start, an attach, the receptors and a node's flags, that
  of `entries` saying a held session is answered for a session it
  started, and a run's own failure still 1 with its line, marked
  where stderr is the journal's
- `asked_directly_or_through.rs`: `mycelium receptors say github`
  keeping how each review was asked of its person, directly or
  through a team, and the cell told it in its words, one said in no
  way keeping none; a way that is neither, of a change none of the
  items names, or one change said in two ways ending 64 on the two
  ways with the items as they stood; Slack's and the reviews
  receptor saying a way ending 64; and a file holding a way no
  receptor writes read as unsound
- `authored.rs`: `mycelium receptors say github` keeping the login
  said to have written a change, a say of what is no login ending 64
  with the items as they stood, a change standing from when it was
  first said whatever login comes or goes, one naming a change twice
  and not by one author ending 64 too, a wrong change told what is
  wrong with it whatever follows its number, a say past what the
  writer keeps ending 1, and Slack's receptor saying a login ending
  64 with nothing written
- `called/`: the call a refusal names in backticks, run by a shell as
  it is written with what the refused ask was given of its
  environment, that `names_refused.rs`, `paused_named.rs` and
  `through.rs` share
- `carried_back.rs`: `mycelium carry QUEST --to` the machine it is
  typed on, against a stand-in node: with no `--why` asking that node
  a launcher's hello and its one-act carry and running no step,
  printing a `find` line and then the node's answer, or a `find` line
  that failed with the node's refusal; and an ordered carry to that
  machine, or the person's to another, asking no such carry. One
  said with a reason asks its node where the quest's sessions run on
  another machine, or on this one with no session running the
  command, and runs its own steps where a session runs it
- `calls.md`: each call the sources name in backticks, by its shape,
  with the case that runs it from where its words are said, or
  `unrun` and the keeper who owes that case, held to the sources by
  `sources/calls.rs`
- `claims.rs`: `mycelium claims` reading a folder of the claims a
  harness keeps of the trees it cut and asking the node at the socket
  named how each session they name stands: a tree said free to go only
  where each ended by rules it takes and past the grace, one ended by
  fewer of them said neither kept nor free, every other answer and a
  claim it can't read keeping it, a tree one claim keeps
  kept for every claim of it, one that reads or not, and every tree
  beside a claim that names none, the counts last, more ids than one ask
  takes asked in several, no socket asked that isn't named, a node
  that refuses any ask freeing nothing, and nothing removed
- `claims_node/`: the stand-in node of the cases of `claims.rs`: the
  socket it answers at, and how it says each session a case names
  stands
- `counted.rs`: the node the command starts counting how busy its
  machine's processors are, as a test's node built in the crate is told
  not to
- `declared.rs`: a node given `--declared` saying its machine as that
  file declares, never as the account's own declaration says; and one
  given `--guards` saying those networks at its socket and in its
  journal, each once in the order first given, and ending as a wrong
  ask does, showing the name, where one is no network's name
- `eased.rs`: a node given `--eases-carries-a-day` saying once it eases
  how many sessions it carries away in a day at most, 48 where it is
  told none, and ending at once, naming the flag, where what it is told
  is no count or it doesn't ease; and one given `--eases-onto-file`
  saying the machines the file names, or that it carries nowhere where
  the file can't be trusted
- `ended.rs`: `holds <id>` and its `attach` asked of a hold that ended,
  saying how and the last its program showed
- `featured.rs`: `mycelium attach --host`, run on a terminal of its
  own, saying a stand-in pi host what its viewer can do in the
  `features` of the attach its join opens with: the three it judges of
  its own terminal and no more, where `MYCELIUM_VIEWER_FEATURES` is
  unset or set to nothing; after them the names a viewer that wraps
  it says of itself in that variable, as given and in the order
  given; and a list out of shape, or naming one of the three, ending
  the attach 1 in one line that says the shape and the variable, its
  host asked nothing; and `mycelium attach <id>`, run the same way
  against a stand-in holder that says the frames its join opens
  with: its size first where its viewer names nothing; its size
  first and no names where the record beside the socket has no
  `viewers_say`, is nothing a holder wrote, holds names no holder
  would write, is a link to a record or isn't there; its size first
  and no names where a machine's key asks the attach, whatever its
  login's variable says, a list out of shape included; the names as
  given in a frame tagged 3 ahead of its size where that record has
  the key, whatever names it holds; and a list out of shape ending
  the attach 1 in that same line, its holder hearing no join,
  whatever its record says
- `fed.rs`: `mycelium run --input` asking its node once for a run
  that names its command beside the bytes to come, then feeding its
  own standard input in pieces and saying its end; input past what a
  run is fed refused with nothing asked; a node from before the
  option said as that, with none of the input sent; a seat's of a
  room beside its own refused with nothing asked; and a run a
  machine turned away asked once, ending turned away
- `run_at_commit.rs`: `mycelium run --commit` naming a repository
  and no commit, refused by the command with nothing asked; and one
  at a commit of a repository its machine doesn't declare, refused
  in the node's words, said whole; and the call each refusal names,
  run as it is written, asked of the node as a run at a commit and
  answered as run
- `run_at_home.rs`: `mycelium run` naming no folder, refused by its
  node as one that would begin at home in the strict fence, ending
  255 with the node's words whole; and the call those words name, run
  as they write it, asking a run in the folder it names and answered
  as run; `mycelium start` naming none, refused so in the node's own
  words, printing them whole; and the call they name, run as they
  write it, asking a start in the folder it names and answered as
  held
- `run_stranger.rs`: `mycelium run --stranger` asked where its node
  lists no machine that says the words a stranger's run goes
  through, refused by the command with its node asked what its
  machines say and no run
- `flowed.rs`: a node given `--flow-to` or `--flow-from` a realm that
  opens with a dash ending 64 with the line that says why, before it
  serves, and serving where the dash is further in
- `followed.rs`: `mycelium follow` asking a node's socket to take the
  builds its records name, by the name the node says the machine has,
  keeping a refusal in mycelium's own folder and ending badly for it;
  following what the machine's `taken` fact says it took without
  asking; asking no node for a build two other machines' facts say
  they pointed back from; and asking no node where no record names
  a build, while a
  record it can't read ends it badly; printing what a run did before
  its node went unanswered; and ending badly for a run that failed
  though nobody reads its lines. And `mycelium records` against a
  remote the test makes: laying a record its branch holds where
  `follow` reads it, so the node is asked to take the path laid;
  refusing a record of mycelium that names a commit off the builds'
  line, ending badly with what is laid left; ending badly with
  nothing laid where its branch isn't fetched; and, given signers,
  laying only from a tip one of them signed, whatever the account's
  own git is told, with what was laid before left, and saying apart,
  before it fetches, that it has no `ssh-keygen` to check by
- `forages.rs`: the node's forage records made for ten thousand cells
  within 64 MB, what was read for them included, in time that grows
  with the cells; short of the 30 MB target while each record carries
  its quest's documents, about 5 KB a cell, made for each ask and never
  held, a gap that closes by noon on 18 November 2026, by writing the
  records as raw bytes as the cells' do
- `glimpse_given.rs`: a node given `--glimpse` past its shape, or
  naming one daemon twice, refusing to start, saying why
- `gone.rs`: a holder of a window on a pi host's conversation keeping
  the window when the host stops before answering its join, trying again
  at a key while nobody takes a join at its socket and while the socket
  is gone, and joining it once it's back
- `handed.rs`: a node started over what the node before it was handed
  and kept in its login's runtime folder, holding it again only where
  no person works on its machine and its sessions run as another
  account, and removing it unread anywhere else, its log saying why
  and never the key
- `helped.rs`: `mycelium --help` setting the command's commands under
  headings that name what each set holds, none under a heading that
  names nothing, a line to each and none past eighty columns at a
  terminal with the width, within sixty through a pipe and within a
  narrower terminal; every help opening with the line to type and
  what it is for, its example ahead of its options, what it says at
  length under them with no word gone, and closing on the next help
  to run; the options every command takes listed at the root alone;
  the same by each way it is asked; a sprout's short help saying each
  option in a line, those only a cell's session says left to the long
  one its closing line names; and bare `mycelium` and a group
  named alone each printing the help its `-h` draws, through a pipe
  and at a terminal
- `refused.rs`: the refusal a command ends on, said through a pipe
  as its one line and at a terminal as what was refused under the
  failed mark with the rest of the sentence under it, wrapped within
  a narrow one; every word kept in its order, and the ending the same
- `here_marked.rs`: a node given `--here-mark` saying with its machine
  whether the person is at it, as the file named holds the one word,
  with when the file was last written; and nothing where the file
  isn't there, is no plain file or holds any other word
- `harness_judged/`: what the cases of `harness_told.rs` judge a real
  node by, with the cases that hold it: which lines of a node's
  journal say a reading of its link wasn't done in time, a case that
  judged nothing run anew until it judges or failed once its runs
  and its wait are out, an asking of a node ended where the node
  doesn't answer or as its case lets it go, told to stop and waited
  for and its end of the socket seen to hang up, and that socket
  telling half a line from a whole one.
- `harness_told.rs`: a node told where its sessions' harness keeps
  its state, by `--harness-state` or its unit's
  `MYCELIUM_HARNESS_STATE`, saying once in its journal that it takes
  the folder; started again by the flag where its unit said it,
  which a node that kept the variable would never end doing; the
  flag's folder taken over the one its unit said; and a name not
  whole from the root said once and left out. And a node told the
  link its sessions' harness stands at, by `--harness-link` or its
  unit's `MYCELIUM_HARNESS_LINK`, saying with its machine the commit
  the harness that link leads to is named by, since the link's own
  time; the flag's link read over the one its unit said; a link
  not named whole from the root said once; a link said with a slash
  or a one-dot part after it read as the link; and a link taken said
  once as the node starts, with what its keeper can do where none
  stands there or it leads to nothing, and read once it or its build
  is laid; a link to nothing said by its first hop, in the link's
  own words, though its way leads on through a second link; a
  folder there said as no link, a place the node can't look at said
  so with the error's own words, and a link whose target can't be
  reached said as one taken, a measure saying why. The node of each
  such case waits one second of the real clock for its look and one
  for each measure's reading of the link, and a machine too busy
  for either passes no case unjudged: a node whose look was given
  no answer is started anew, for as long as a start has, and a
  case, or each part of one that starts more nodes than one, whose
  node says a reading wasn't done in time judged nothing, so it is
  run anew, and fails, saying why and from which line it was
  judged, only where three runs and half a minute judged nothing,
  which cases of their own hold; the node's lines of such a reading
  are counted by no case, and a case holds which lines those are;
  an asking of a node is ended where the node hasn't answered in
  half a minute, and its case fails with that node's journal
- `holds_kept.rs`: a node told where to keep the lines of its holds,
  by `--holds-kept` or its unit's `MYCELIUM_HOLDS_KEPT`, making that
  folder and none above it for its account alone and saying so as it
  starts; a name not whole from the root said and left out; one
  whose disk isn't there made nowhere, the node starting all the
  same; the flag's folder kept over the one its unit said; and
  `holds kept` printing a line a session kept, and ending by a code
  of its own where no node answers, in its runtime folder or in a
  temporary folder of its own where it was given no other; and,
  refused for a folder that is gone or that its node won't read,
  ending by who is told of it
- `no_folder_named.rs`: a program whose login names neither a
  runtime folder nor a temporary one, or names each with no
  letters, going no further: a command that looks for no node and
  a node that serves no socket, its own socket named or not, each
  ending refused (77) and told which variable names the folder;
  and a command that names its socket asking that one all the same
  and looking for the sessions held beside it, as a node told a
  temporary folder alone serves its socket in it and a command told
  one looks for the sessions held there
- `held.rs`: a holder told to end as its scope's stop tells it, with a
  window joined, ending as its program does
- `held_unread.rs`: `mycelium holds` asked where the realm's folder of
  holds is there and can't be read, or is a plain file, listing
  nothing, saying so and ending as refused
- `homes/`: a temporary home short enough for the sockets a test's
  processes bind under it, that `entered_as.rs` makes its own with
- `hours.rs`: `balance --hours` saying, from the readings `--follow`
  kept and with no node asked, what the machines that cost money
  carried over the last hour, as one JSON line and as a line a person
  reads, counting neither a reading before the hour nor one that
  doesn't say it; its sessions a least where a machine didn't say its
  own; and failing, saying what keeps them and where, where none does
- `hubs.rs`: the node's hub records made for `realm/`'s ten thousand
  cells within 18.56 MB, their holders read within 18.38 MB, in time
  that grows with them, and for ten thousand cells each saying 24
  subjects of 120 characters outside ASCII, by addresses of 32
  characters, made within 612 MB and read within 152 MB, so a copy of
  each subject kept beside the records, or of each presence's subjects
  kept while the holders are read, fails them
- `hyphae.rs`: `mycelium hyphae` listing the quests a node holds,
  showing one and reading one document of it, asked of the node's own
  socket on a machine and of the worker socket a room's session was
  told, each printed as JSON just as the node answered it; and a
  refusal, or a document its node keeps, said and failing
- `hyphae_listed.rs`: `mycelium hyphae list` to each of its readers,
  against a stand-in node: through a pipe every quest a row in the
  order of its id, and with `-o json` the page's one line, each byte
  for byte, on a machine and through a worker socket, with `--all`
  as without it, and one line where the node lists none; at a
  terminal a table under its heads, of the quests that haven't ended,
  the one changed last at its end, the rest counted in a closing line
  and listed with `--all`, when it changed going first at a narrow
  one, and what a worker machine read elsewhere in a table of its
  own, each status and priority in the word the hypha tool says for
  the record's, by the crate's copy of the pairs, which it holds
  whole, a word the pairs lack as written, and the help saying whose
  words each reader gets
- `hyphae_whole.rs`: `mycelium hyphae show QUEST NAME` reading a
  document too long for one answer a piece an ask, of a worker socket
  and of a node's own, and printing it whole; the call a read cut
  short ends on, run as it is lettered; and a quest's attachments
  refused as a name no hypha holds, said in the command's words, with
  the call those words end on run as it is lettered
- `joined.rs`: `mycelium attach CELL`, a cell named by its address or
  by words of its title: the one session named joined on whichever
  machine holds it, and a name that joins nothing saying why, one
  that two cells go by but for its case ending on who is told
- `joined_rig/`: what the stand-in node of the cases of `joined.rs`
  lists as its cells, says of its sessions and its machine, and
  answers as each case has it stand
- `judged.rs`: a plain run's path judged by `mycelium kept-path`, its
  words read as the run's shell gives them, an empty `HOME` among them
- `keyed.rs`: a node given more keys than one to take mycelium by, by
  its flag given again or by its unit's words in its environment, the
  keys beside the first in a variable of their own; it says which
  names it takes builds by, and takes none where any word is no key;
  and such a node, cargo built and so no build of its store, refusing
  a take by its machine's name and asking nix nothing
- `kept.rs`: a node given `--mesh`, `--state`, `--steer` and `--waiting`
  from where it stands saying each from the root when asked where it
  keeps its folders, and the rest as its own environment places them;
  and a link started in another login keeping its node's folders, one
  it is told itself, or its own under a node from before the ask,
  waiting for a node that serves only after it was dialled, and ending
  where its node can't say them, answers nothing, or stands in a folder
  open to others
- `led.rs`: `mycelium attach OLD` asked from a terminal, of a stand-in
  node whose one row leads on from that hold and with a real holder
  holding the hold it leads to: the line that says where it is led,
  by both ids, what is typed reaching the program held there, and its
  end; and a machine's key asking the same id, led nowhere
- `made.rs`: a machine made for a start from a provider's offer, linked,
  started on and let go at its time or once it hands over, each node and
  link a process of its own; nothing of the asker's environment, or its
  node's, reaching the work there, as nothing of a carried session's does
- `made_said.rs`: `mycelium made --by WORDS -- PLACE
  stopped|started|released` saying a maker's word to this machine's
  node, a stand-in:
  the line it is asked, its one line printed kept or not, a refusal
  failing in the node's words, a node from before the word said so
  and a refusal that only quotes one said as the node's own, no node
  reached and one that never answers each ending as not now with the
  call that says the word once more, a word that is none of the
  three refused before any ask, the call it names for each place,
  what a shell would act on among them, split by a shell into the
  taught shape's words and run, a bare place that is a flag of the
  command's own read as that flag and refused, one that is no flag
  of its own asked of the node as a place, a help flag beside
  another word refused in one line that ends on that call, behind a
  flag of mycelium's as well, both of its own refusals one line at a
  terminal and marked an error where a journal reads them, help
  printed where a help flag is its one word, another
  command's help and its `--by` given no words left as its own, a
  flag after `--by`, two dashes or nothing refused naming the call
  that joins them, which is run, and its help leading with the call
  that is taught
- `murmurs.rs`: ten thousand cells' murmurs read within 30 MB, in time
  that grows with the cells, and read again after one more in a small
  share of it, the memory counted as `networks.rs` counts it
- `masked.rs`: a message and a presence the node writes where other
  accounts may write, each its account's alone to write in place under
  no mask at all, alone in its process since a mask is a process's
- `named.rs`: a node given `--machine` recording the name, before its
  realm and only in a realm it joins, and a command with none going by
  it rather than the system's; one given a name it refuses ending on
  that, having said and made nothing of where its holds are kept; and
  one whose environment sets its account's folders to nothing recording
  the name under its home and making nothing where it was started
- `names_refused.rs`: `mycelium cells` and `mycelium networks` asked
  for a name nothing goes by, or several do, and `mycelium attach`
  for a name no cell goes by, against a stand-in node by a worker
  socket a session is told, by the realm's own socket and by a
  node's socket named in a folder a shell must be handed quoted:
  each says what it says whole, and the call or the word it names is
  run against the same stand-in and answers
- `paused_named.rs`: `mycelium swarm pause` asked of a session paused
  already, against a stand-in node that keeps each steer it is asked,
  by the realm's own socket and by a node's socket named in a folder
  a shell must be handed quoted: it says what it says whole and
  steers nothing, and the call it names is run against the same
  stand-in, which is asked the one resume of that session
- `networks.rs` and `cells.rs`: the node's network and cell records each
  built for ten thousand cells within 32 MB, each cell holding two
  trees and woven in a network of ties, short of the 30 MB target by
  what the weaving adds, and within 30 MB with none woven, in time
  that grows with the cells, the memory counted by
  an allocator of its own, which only a program of its own may hold
- `node_itself.rs`: a node counting what it itself takes of its
  machine from its start, keeping the counts beside its socket and
  saying with its machine since when it runs, how long it has
  counted, the memory it holds, the disk its state takes, nothing
  sent or received where it links with none, and the bar it is held
  to, with no rate while it has counted under a minute
- `leaves-unjudged.txt`: the kinds of frame that bear what a session
  wrote or read past no judge of what leaves a machine, a kind a
  line, held to those `sources/leaves.rs` classes so and to main's
  by `nix/counts.sh --name-raised`, so a head that sends a session's
  words by a new kind of frame either has them judged or is refused
- `library-readers.txt`: how many times each file hands a word
  another program said to `serde_json`'s own reader of a value, a
  path, a count and the keeper who owes its going a line, each held
  to its file by `sources/heard.rs`, so a count only falls
- `old-words.txt`: how many words that hold «room» or «seat» each
  Rust file may hold outside its prose, a path and a count a line,
  each held to its file by `sources/old.rs` and their sum, which only
  falls, to main's by `nix/counts.sh --name-raised`, so a head that
  moves such a word between files lowers one line and raises another
- `old-words-kept.txt`: the words among those that stay, a file, one
  word and why a line, which `sources/old.rs` counts for no file that
  keeps them; a new line waits on the lead's yes by sha
- `own_hold.rs`: `holds self end`, `holds self park` and
  `holds self again` asked where no worker socket is named, as in a
  hold on the person's own machine: the end asked of the node for the
  hold its holder named, the parked mark and the next program written
  where its holder said, the mark of a run begun with no tree
  (`holds self stood`) written beside the parked mark, and a terminal
  in no hold told so and what ends, parks or names one; and
  `holds self end` where one is named, as on a room, asking that
  socket once to end the hold its asker runs in and the node nothing
- `one_line/`: what a command asked for JSON printed, read as the one
  line it is, that `hyphae.rs`, `vita.rs` and `vita_humus.rs` share
- `onward.rs`: a take asked with `--onward` saying the word to its
  node, which answers a harness asked so that it goes onward to no
  machine
- `stood.rs`: `mycelium stood` printing what a room says of its take
  alone on one line, and printing nothing and ending badly where the
  room isn't reached, asked of a node's own socket and of the worker
  socket a session on a room was told
- `paced.rs`: a node given `--pace-shares` saying the rates its links
  send quests' files at as it starts, and ending at once, naming the
  file, where that file isn't there or others may write it; and
  reading the file again as it
  runs, so a pace changed is said and takes hold on a link it already
  keeps, what went before it is owed at the new rate, lowered or
  raised, and a link whose ask after the person never comes back
  holds no change up, while a file that names no rate, that others
  may write or that is no plain file leaves the pace last read, the
  program it names never run, said once however often it is read,
  and again a while after it is written again or its link pointed
  elsewhere; how often a file written over and over, or refused and
  taken by turns, is said is held beside the code
- `piped.rs`: a machine's page drawn into a pipe against a node of its
  own, saying when it was measured with its day, date and zone
- `plainly/`: the cases of `through.rs` for a room its provider's
  program reaches, asked as a plain command under no pinned key; a
  module of that file, sharing its stand-in node
- `process/`: the `mycelium` command with its folders under a test's own
  home, and the wait for a path it makes, that `counted.rs`, `declared.rs`,
  `handed.rs`, `kept.rs`, `named.rs`, `piped.rs`, `stopped.rs` and
  `unanswered.rs` share
- `receptor_reading/`: a reading receptor's say with its standing
  words, and what a say refused as a wrong ask printed, that
  `authored.rs` shares
- `receptor_say/`: `mycelium receptors say` run as a receptor runs
  it, that `authored.rs`, `receptors.rs` and `reviewed.rs` share
- `realm/`: the realm of ten thousand cells these are built for, and the
  bar they are held to, with the counting allocator and thread time
  (`counting.rs`) that `ties.rs`, `forages.rs`, `murmurs.rs` and
  `hubs.rs` share
- `pinned.rs`: a node told which of its `--ssh` destinations is the
  machine that keeps copies of the quests it shares dialling that one
  reading no configuration file, with what holds it to the file of
  keys the word names said before all else, as a real SSH asked what
  it would do reads it, and every other as it always did, a file of
  SSH links naming the same destination dialling it no second time;
  and one whose word names none of its destinations, a file it doesn't
  take or that names no key, or a file SSH would read as more than a
  name, not starting, dialling nothing and saying why; and two nodes
  linked over that dial, the far one sent what an open view of a
  quest reads and no more, nothing it says of a quest taken, and the
  log saying once a link which machine is linked so, by which dial
  and on which keys, where a link with no such word shares a quest
  whole
- `regrown.rs`: `mycelium regrow SESSION` asking a stand-in for
  this machine's node, or for the worker socket a worker's session
  was told, for the session named and nothing else: its one line of
  where the session stands, what was ended for it and how long it
  took, the answer printed as given for JSON, a refusal ending 1 in
  the node's words, and a node from before the ask said so
- `rejoined.rs`: a window's join of a session on another machine, run
  again each time SSH drops after saying it reconnects, ending as the
  join there ends, once the node says the session has, or on Ctrl+C,
  and the window that stays on a join that failed, joined again at
  Return and closed at Ctrl+C or Ctrl+D
- `worker/`: the `mycelium` command run as a room's process, with no
  node's socket of its own and told a worker socket and its realm,
  that `tray_on_worker.rs`, `tray_on_worker_ends.rs`, `worker_cells.rs`,
  `worker_health.rs`, `worker_networks.rs`, `worker_sensed.rs`,
  `worker_words.rs`, `session_hold.rs` and `share_read.rs` share
- `on_worker.rs`: a session with no node socket, as on a room, reading
  the realm's sessions, machines, balance and placement through the
  worker socket its node named to it; its cells of this machine alone
  where that socket refuses it the realm's; another realm than the
  one it was told never asked of that socket; and a run it asks of a
  room beside its own, asked of that socket where it names the room
  and nothing else, ending 255 with why where it never ran; and a
  share of a quest it asks of that socket where its node was started
  before it took one, failing with who to tell and no backtick
- `worker_cells.rs`: `mycelium cells` asked by a session with no node
  socket, as on a room, of the worker socket its node named to it:
  each of thirty-one cells listed by its address where `--all` is
  asked, and folded without it, saying the call that lists them all
- `worker_health.rs`: `mycelium health` asked by a session with no
  node socket, as on a room, of the worker socket its node named to
  it, saying only what that node answered and making no store of its
  own; never asked of that socket for another realm than the one it
  was told; and saying who to tell of a node from before it answered
- `worker_networks.rs`: `mycelium networks` asked by a session with
  no node socket, as on a room, read through the worker socket its
  node named to it as its cells are: the realm's where its hold may
  read the realm, and this machine's alone, said so, where it may not
- `worker_sensed.rs`: `mycelium sensed --cell` asked by a hold: with
  no realm named and none told, refused before it asks anything;
  naming its realm, read through the worker socket where the hold is
  told that realm, through the node's own socket where one stands and
  it is told none, and refused where neither is so
- `share_read.rs`: what a program reads of `mycelium share QUEST`,
  each piece held by its letters, since the harness reads them so
  (`lib/internal/quest/share-asked.ts` there): the code 0 of a share
  its node made, and a line of output with a string at
  `Ok.Shared.said` that holds `is shared here`, for each sentence
  a node says of one; every field a node says beside the sentence
  printed with it, a word this build doesn't know among them; and
  the two failures said of a node or a program from before a
  session's share, each ending other than 0
- `worker_words.rs`: `mycelium messages`, `unanswered` and `forage`
  asked by a session with no node socket, as on a room, of the worker
  socket its node named to it, each as a node's own socket is asked
  it; a hold refused them told why in its node's words, a list
  refused at its hello among them; and the call a session refused a
  quest is told reads its open view, run as it is lettered
- `from_before.rs`: each command that asks a worker socket run where
  that socket's node was started before the ask, a worker machine's
  process with no node's socket in its reach: what a cell senses, a
  read of the realm, a run, a session's carry of itself and a read of
  its quests each failing, told whole who to tell of that node, since
  a session starts none, and then the node's own reason, and what a
  receptor's reader asks there left out; and the cells of its own machine
  drawn where the node is from before it read the realm, the line
  that says whose they are saying who to tell and no reason; and a
  run asked of a worker socket named by `--socket` as a node's own
  takes one, which is no node from before, told whole what the
  socket is and the one run it takes
- `ties.rs`: the node's tie records made for a hundred, a thousand and
  ten thousand cells, five power-law ties a cell, within 30 MB, the
  memory a cell growing within a ceiling of three times from a
  thousand and the time within five, against a target of 1.2; and the
  fold taking, as with the node's lock held, a pointer to each of the
  50,000 messages the node keeps and a copy of none, then reading
  them with the state let go, the time each took said and not held
- `session_hold.rs`: `mycelium holds` and `holds ID` asked by a session
  on a room, which may not read the folder of holds: the record of the
  hold it runs in asked of its node's worker socket and listed, ahead
  of an older hold of its account's, another hold of the room's
  refused with its own named, a node from before the ask said so with
  the list refused where its account holds none, and its own folder
  shut refused in one whole line that names nobody to ask as; a
  process told no hold whose worker socket
  is not asked told on its error output that its hold was not read;
  and a hold of its own account's that ended still told how it ended
- `send_asked.rs`: `mycelium send` asking a stand-in node once: a
  session's line in the bytes it always was, the barest and one that
  says each thing a send may; one that names no sayer asking no node
  and ending as a line typed wrongly does; and a program's line,
  naming no sender, with its label as the one key more
- `sent_on_worker.rs`: `mycelium send --from NAME` as a worker's
  process with no node's socket, asking the worker socket once for
  the line as a message the mesh would write, what it answers and
  asks with it, and printing the node's answer; a node from before
  it said as that, with who to tell; a refusal failing in the node's
  words; and a line for a realm the process isn't held in asking
  that socket nothing and saying why
- `shared.rs`: a quest shared and waited for, printing one JSON line
  however the wait ends and failing unless the machine holds it
- `shown.rs`: `mycelium shown` asking the node, by a word of its
  own, for the sessions rooms told it of that live on rooms beside
  them, and printing its answer as one line
- `bearing.rs`: `mycelium bearing lay FILE` asking this machine's
  node, a stand-in, to keep a file's text whole as the realm's
  bearing, and printing the sum, the length and the instant the
  node keeps it by; failing in the node's words where it is
  refused; a file past 16384 bytes, one that is no text and one
  that isn't there refused before the node is asked; `mycelium
  bearing show` printing the file kept beside the node's socket, of
  its own realm alone, or beside the worker socket it was told,
  and nothing where none is kept, the node asked nothing; and the
  command alone printing what it takes
- `business.rs`: `mycelium business` asking the node, by a word of
  its own, what it has on each machine it links, and printing its
  answer as one line; and failing, saying to restart it, at a node
  started before it took the word, at an answer that names nothing
  it weighed, and at one that weighs more than this build reads,
  where its rows would be printed short, naming the words it can't
- `entered.rs`: `mycelium entries` asking the node, by a word of
  its own, for a session's entries, and printing what its reader
  said as it is, a whole line at a time; ending as not now, saying
  the entry to ask again after, where the node ended its answer at
  a bound of its own; and failing, saying why, where the node
  refuses, the reader failed, the node hung up before its answer
  ended or the node was started before it took the word; and with
  `--follow`, asking again by itself where the node cut its answer
  after a new entry, or after saying it quiet no sooner than a
  node does and cutting no line short, and never where a cut is
  neither, nor where the node refused or hung up, nor once what
  the command prints to has closed, learnt as it prints or as the
  node says the answer quiet
- `entered_paged.rs`: `mycelium entries` asked for a page of a
  log, saying the node how many of its last entries, before which
  and how light, each as it was given; a page out of shape refused
  before any node is asked, in a node's words, ending 64; and a
  follow that began with a page asking again: after the entry the
  node cut it at, with no count of the last, for all that follows,
  and for its page again, the count with it, where an answer said
  quiet passed no entry
- `entered_as.rs`: a session's entries asked as a session over a
  link, of a node and a link's end that each run as a process of
  their own, the test playing the far end: the node's refusal of a
  session it saw begin in no hold crosses back as it said it; and
  an ask the hold and the book of starts allow comes to the gate
  that answers its maker's link alone and is refused there, the
  link's end being a session's own process by its claim, though
  which of the gate's causes refused is not held; each holds,
  before its ask and after its answer, that the node reads the far
  end's machine as its maker; no answer crosses here, which is a
  test of two machines
- `rests.rs`: `mycelium rests` asking the node, by a word of its
  own, which links it would let rest, and printing its answer as one
  line; and failing, printing no machine, at a node started before
  it took the word, at an answer that names nothing it weighed, at
  one that weighs what this build reads none of, and at one that
  weighs less than this build does
- `receptors.rs`: what `mycelium receptors say` leaves on disk, its
  owner's alone, and each word it refuses, so nothing a receptor read can
  reach the file, each ending 64 but a process that isn't running;
  and what `mycelium receptors wants` prints of a node's cover, a unit
  a line, no line and a clean end where it holds none of the source,
  and nothing printed where a word is no source (64), or where no
  node answers, its socket can't be dialled or it says what is no
  unit (1)
- `receptors_listed.rs`: `mycelium receptors list` against a
  stand-in node: the rows `mycelium cells`
  draws under its receptors through a pipe and the lines it prints
  for them with `-o json`, each byte for byte; a table at a terminal,
  each count under its words, what it fed this hour going first at a
  narrow one; and one line where no receptor says how it stands
- `reviewed.rs`: `mycelium receptors say reviews` keeping the changes
  asking review in its own items file, its owner's alone, an author
  said with one kept as the address after its number's `@`, and
  refusing a login, an author that is no address, an event and what
  is no owner and name, each ending 64
- `socket_home/`: a temporary home with the path in it where a
  stand-in node answers, that `hyphae.rs`, `hyphae_listed.rs`,
  `stands.rs`, `vita.rs`,
  `vita_humus.rs` and `vita_kept.rs` share
- `sources/`: what the crate's sources may not hold, read from the
  sources alone, running no command and calling no code of the crate:
  no line reaching stderr but through the log's writer, the link, the
  exchange and its clones printing only through `said!`, no test
  under `src` reading the source, or `PROTOCOL.md`, and a hang-up
  notice repeating what `holds` says of a hold its node did not answer,
  each call the sources name with its row in `calls.md`, the one
  sentence that has a sprouted session load a quest written once, in
  the sprout's own source, and the files a process holds open read by
  what the kernel says of them, none looked at but one named as a
  session's log or said to be locked as a machine's claim is.
  A test that reads the source alone lives here, since the checks a
  merge waits for run this program and no test of the library's
- `spellings.rs`: each old spelling of a command, and each silent alias
  such as `network` or `--json`, saying byte for byte what the tree
  that took it in says; each read that prints only JSON lines asked
  for them with `-o json`, saying what it says without; and a group
  named as the mesh writes it, `@KELP01` or `#quest/4uhc5q`, asking
  what the node's own spelling asks
- `stood_in/`: the folder a machine's node keeps its socket in, a
  stand-in for that node answering each line it is asked, and a
  command run within a bound with what it printed, that `bearing.rs`
  and `made_said.rs` share
- `sprout/`: a home kept in git with a checkout in it, a node standing
  in that answers each ask in turn, and `mycelium sprout` as a worker's
  session asks it, that `sprouted.rs` and `sprouted_named.rs` share;
  and that node's asks read as JSON (`asks.rs`), which
  `sprouted_behind.rs`, `sprouted_made_as.rs` and
  `sprouted_surface.rs` share
- `sprout_before/`: what the tests of a sprout asked of a node from
  before one of its words share. What a node answers a sprout that
  began at either socket, the one ask a node standing in kept, a node
  that reads a sprout as an older one read it and refuses any key it
  doesn't know in serde's own words, and the command's answer read
  as the JSON it printed
- `sprouted.rs`: `mycelium sprout` refusing a home folder named
  before it asks its node, and asked from one with no place named
  saying it begins with none and asking, and by a link no checkout
  here is of saying what that link leads to; saying what its seed
  left out only to a node from
  before `"Sprout"`, asking the socket it names rather than the
  worker socket it was told, and from a worker's session naming a
  room beside and its zone, under a name it says where the ask fails
  or is cut short, and asking for a folder said from `~` as the one
  in home
- `sprouted_as.rs`: what `mycelium sprout` says last of the session
  it started. The address it is present as and the words that open
  it in the portal, where the node said one, naming the realm the
  sprout was asked in and the socket it named; that none is said,
  where it didn't; no words to type of an address that isn't letters
  and digits alone, 32 at most, and a long one shown by its first
  characters; what it waits on, said before the node answers;
  the address as the node said it with `-o json`; an answer
  saying a key it doesn't know, read all the same; and, asked
  `--in none` for work with no repository, the same last line, the
  folder of its own it began in said the line before, and where a
  worker machine began it in its sessions' home, that said as what
  it is; and, of a session a launcher began, the tree cut for it by
  its name and its zone, or the folder that launcher was asked
  for, with no word of a folder not asked, and both as the node
  said them with `-o json`; and a tree said of a start on another
  machine than the one asked on, said as asked for and not as cut;
  and, of a start its node answers as having no starter, who ends
  it, said after where it began and ahead of the words that join
  it, and the node's own key with `-o json`
- `sprouted_behind.rs`: `mycelium sprout --behind`, which says the
  person is behind the session that asks. Said to the node's own
  socket and to a worker socket, below its hold and on a machine
  beside, and only where its asker said it; a node from before the
  word asked once more without it, and one from before what was
  typed too asked without each in turn, the command saying each
  once; and any other refusal, or that one of an ask that never said
  the word, asked no second time
- `sprouted_drawn.rs`: what `mycelium sprout` says as it starts a
  session, through a pipe each line after the command's name and at
  a terminal where it started under the done mark with what opens it
  under that, the line to type alone and whole; the line that says
  it is asking giving way to what came of it, every word kept in its
  order, and the ending the same
- `sprouted_fenced.rs`: `mycelium sprout --fence strict`, which asks
  a node for a lane declared strict whatever fence its asker's
  session runs in. Said to a worker socket as its asker said it,
  below its hold and on a machine beside, and to the node's own
  socket, and only then; refused for any fence but the strict one,
  the node asked nothing; of a node from before the word, at a
  worker socket and at its own, the one that judges no sprout too,
  asked once and nothing in its stead; and listed by the help asked
  at length alone
- `sprouted_made_as.rs`: `mycelium sprout --quest-as`, which names
  the id a sprouted session makes its hypha under. The id said to
  the node's own socket and to a worker socket alike, and no such
  key where none is named; refused by the command beside `--quest`
  before either socket is asked; and a node from before the word
  asked once more without it alone, the command saying so once
- `sprouted_named.rs`: `mycelium sprout` from a worker's session
  naming a model, what its machine must be, the cell its work comes
  from and a name for its start, each sent to the worker socket below
  its own hold and on a room beside, a join named starting the lane
  and saying it joins none, and one naming none of them sending none,
  its words alone asked once for a lane in no folder named;
  and the word `none` sent as said for a lane with no repository,
  where no folder is so named in the folder it is asked from; and,
  as the person asks it, a zone not checked out here that a rule here
  moves asked of the node as the zone's own folder, and by its name
  where no rule moves it; and a zone's path that names no place asked
  of the node as the one place that ends as it does, its asker told
  which was taken; and one naming no place, asked from no repository,
  asked of the node as the word `none`, and with no place beside a
  folder of that name; and a repository named as a tree spells it
  asked of the node as it was said, its asker told that it is asked
  to begin with none only where no checkout here fetches from it;
  and a place nothing here names refused by the command itself, its
  node asked nothing, in words that end on the name to pick or on
  there being none near, and that name no call; and a name for its
  start sent to the node's own socket, none where it names none, a
  node from before the name asked once more under none with the
  command saying so, and one refusing for anything else, or
  answering nothing, asked once
- `sprouted_quest.rs`: `mycelium sprout --quest`, which names the
  quest a sprouted session works. Said to the node's own socket and
  to a worker socket, below its hold and on a room beside, and by a
  sprout naming none to neither; one that is no quest's id refused by
  the command before either is asked, saying no more than its first
  80 letters and ending on the call that lists quests, which is run
  as lettered, as the one a socket's refusal ends on is; a node from
  before the word asked once, the command ending on the call that
  node takes, run as lettered too, and printing the same as a
  failure with `-o json`; and one from before what was typed too
  asked once more for that alone at its own socket, and once at a
  worker's
- `sprouted_repository.rs`: `mycelium sprout` from a worker's
  session naming a repository by its host where it would name a
  folder. The spelling sent to the worker socket as it was said, for
  a lane in a tree its machine cuts of that repository, and a folder
  so named where it is asked from sent whole, as any folder is
- `sprouted_screenless.rs`: `mycelium sprout --screen none`, which
  asks for a session with no screen of pi's. Said to the node's own
  socket alone, and only where its asker said it; from a worker's
  session, and with any word but the one, refused by the command
  before a socket is asked; and a node from before the word asked
  once, the command ending on what its asker can ask until then, and
  printing the same as a failure with `-o json`

- `sprouted_surface.rs`: the surface `mycelium sprout` says asks
  it. The one word `command` said to the node's own socket where
  the person asks, and none to a worker socket nor where the command
  says a cell asks; and a node from before a sprout said its surface
  asked once more without the word alone, the command saying so once
- `sprouted_typed.rs`: `mycelium sprout --typed` asked of a node's
  own socket. What its asker says was typed sent with the sprout;
  what is no JSON, or none a harness says, left out and said so, the
  lane asked all the same; a node from before the word asked once
  more without it, and said so; and any other refusal, or that one
  of an ask that said nothing typed, asked no second time
- `sprouted_unattended.rs`: `mycelium sprout --unattended`, which
  says nobody attends the session a sprout starts. Said to the
  node's own socket and to a worker socket, below its hold and on a
  room beside, and only where its asker said it; a node from before
  the word asked once, the command ending on what would mend it and
  who is told, and printing the same as a failure with `-o json`;
  one from before a sprout was its own to judge asked no start in
  the sprout's stead; and any other refusal, or that one of an ask
  that left the word out, said as the node said it
- `sprouted_tolerating.rs`: `mycelium sprout --tolerate KEY`, which
  says a taint of the machine a sprout starts on that its work
  doesn't mind. Each key said to the node's own socket and to a
  worker socket, below its hold and on a machine beside, and only
  where its asker said one; a node from before the word asked once,
  the command ending on what would mend it and who is told, and
  printing the same as a failure with `-o json`; one from before a
  sprout was its own to judge asked the start judged here, whose
  work tolerates the same keys; any other refusal, the one that
  names the flag among them, said as the node said it; and a sprout
  naming more taints than one may, or a longer one, refused by the
  command before either socket is asked, ending 64 in a node's words
  whole, 32 keys of 64 characters asked whole, and the call the
  refusal names run as written, sprouting a lane that tolerates its
  key
- `sprouted_waiting.rs`: what `mycelium sprout` from a worker's
  session says before it asks the worker socket, read off its error
  stream as the ask comes. Under a name, its asker's or one of its
  own making, the one line that says the name, that the node
  answers once a session of the lane is present and the command
  waits that long, and that asking again under the name answers
  with that lane or begins it where it never began; under none,
  the one line that says asking again begins a second; and the
  first of them said first where the answer is printed as JSON
- `ssh.rs`: what another machine's link key may run, as SSH runs it,
  a host its key asks for that isn't one, or a realm, or a word after
  `ssh`, its pinned line gets wrong, failing rather than asked wrongly
- `stand_in/`: a stand-in node at a realm's own socket that answers
  each ask as its case says and keeps what it was asked, and a call
  asked of it as a session where a node serves it asks, that
  `run_at_commit.rs`, `run_at_home.rs` and `run_stranger.rs` share
- `standing/`: what a machine declares of itself to the node a test
  starts under a home of its own, a worker's, that `entered_as.rs`,
  `siblings.rs` and `ways.rs` share
- `stands.rs`: `mycelium stands` asking how sessions stand by their
  ids, of the node's own socket and of the worker socket a room's
  session was told, by one line: a line printed for each in the order
  asked with what the node named escaped, its answer as JSON, and a
  refusal said as it came; and with `--on MACHINE`, asking the node
  of that machine's sessions by one line that names it, each line
  opening with the machine, and a node from before the ask or a
  worker socket said by the machine's name with what to do
- `stays.rs`: `mycelium stays ROOM` asking this machine's node to lay
  the mark that keeps a room on the build it runs, `--lift` to lift
  it, and printing what the node answers stands
- `stops.rs`: `mycelium stops keep ROOM RECORD` and `mycelium stops
  drop ROOM ID` asking this machine's node to have a room keep a
  stop's record or drop one: the act reaching the node as said, a
  record read from the input, one word printed and a status of its
  own for each way it ends with why on one line of stderr, and what
  no room keeps refused before any node is asked
- `starts_of.rs`: `mycelium starts ACT ROOM` asking this machine's
  node to have a room stop, resume or list the starts agents ask of
  it: the ask reaching the node as said, one word printed of how the
  room's starts stand with the sessions begun there lately after it,
  a status of its own for each way it ends with why on one line of
  stderr, and no word where no node here answers
- `stopped.rs`: a node told to stop while a client watches it, letting
  go, taking its socket away and ending well
- `tabled.rs`: `mycelium sessions`, `mycelium messages` and `mycelium
  health` asked of a stand-in worker socket: through a pipe, and at a
  terminal where JSON is asked for by name, each the line of JSON it
  always was; at a terminal the sessions a table sorted by address
  that gives up the machine first, the messages a list of who said
  what to whom over the opening of each, and the health a title over a
  machine a line, those with a link down and no session counted; a
  refusal shown as it came
- `taken.rs`: a node started on a build of mycelium a take pointed its
  link at, proving itself by its own health and saying it took, and
  one started a second time before that pointing its link back and
  ending badly, in the state folder it was given; one started beside
  the node that serves leaving a build on trial alone; and a node
  reading the key it takes mycelium by, that its unit counted its
  start, its unit's own build and its queue's record from its
  environment, and keeping each from what it starts; one given what is
  no key starting all the same and taking no mycelium; one that stood
  linked proving itself only once a link stands again; and one whose
  unit's own build is newer than the build its link names letting the
  link go and ending badly; one told of no queue's record saying the
  runs of the one found in its data home; and one whose data home
  isn't named whole from the root saying once, as it starts, that it
  looks for no record there
- `through.rs`: a session opened through the room beside the machine
  that holds it, each end against a stand-in node: the room becoming,
  for its maker's pinned key alone, the words its node says join the
  hold over its own link, telling any other key only that it isn't
  the maker's with no session read, and keeping each refusal whole;
  the room asked as a plain command in a word of its own, running
  those words on a terminal it holds raw and leaves as found, for
  what answers in a folder its login's alone; and `attach --through
  ROOM CELL` reaching the room by the way its node says, SSH or a
  provider's program, and asking it for that hold
- `terminal/`: one run of a command at a terminal of its own, how it
  ended and all it showed there, that `helped.rs`,
  `hyphae_listed.rs`, `receptors_listed.rs`, `refused.rs`,
  `sprouted_drawn.rs` and `tabled.rs` share
- `timed/`: one read of a holder's window that waits no longer than a
  patience and is made again, for what is left of it, where it was
  interrupted, that `windowed.rs`, `held.rs` and `gone.rs` share
- `tray.rs`: `mycelium receptors found` handing a node its input's
  lines, as many at once as a node takes, printing what became of
  them and ending 1 where any was refused, and `mycelium sensed`
  printing a cell's records a line each, ending 77 where its asker
  isn't the cell and 69 where no node, or an older one, answers
- `tray_on_worker.rs`: `mycelium receptors wants`, `mycelium receptors
  found` and `mycelium sensed` run with no node's socket and told a
  worker socket, as a room's reader and lanes are: each asking that
  socket only where it is told it is held in the realm it asks of, no
  socket is named and no node's own stands, the cover held to the bar
  a node's own answer is, what was found said eight sayings a
  connection and a reading cut short saying what was taken before it
  and what may be, a node that opens its worker socket to no senses or
  is from before it could failing `wants` and `found` (1) and ending
  `sensed` 69, and one that hangs up or says nothing failing `wants`
  saying which
- `tray_on_worker_ends.rs`: the same three run as a room's process whose
  node goes, says nothing or says too much: a refusal left behind a
  saying that broke off told as the node's, a saying never read whole
  as not taken, an answer cut off or a taking that failed part way as
  one that may be taken, `found` and `sensed` given up on after a
  stated wait with `sensed` ending 69, a node that reads no saying
  or never ends its answer given up on as one that says nothing is,
  a cover or an answer past what either runs to read no further, a
  worker socket left unasked for the realm its process is held in
  said to be where that is why it failed, a line sixteen deep said
  and one deeper refused here, and a real node's worker socket taking
  a reading but for such a line
- `unanswered.rs`: what waits on the mesh into a pipe, text for a person
  with nothing cut and each time stamped with its date and zone, and as
  JSON lines with `-o json` or `--json`
- `unlisted.rs`: `balance --provider PROGRAM` asking a provider's
  program once which machines it rents and laying them against the
  book on its disk and what its node lists: a machine the program
  lists and the book lacks said as running on no list, one the book
  holds as running and the program lacks as not running, what was
  found kept and said after by the realm's balance and by the hour's
  line, which it stands in for where no reading says the hour, with
  the program asked no more; a machine two hours on no list printed
  as a finding; and a program that fails ending the read in its
  words, with what was kept before left as it was
- `unpacked.rs`: a line naming the pack loop, which left mycelium,
  by `mycelium pack` or a node's `--cordon`, ending at the parser
- `unread.rs`: a command's failure said to a pipe nobody reads any more
  ending as a failure, not a panic
- `viewed.rs`: `mycelium attach --host` telling this machine's node
  of its join of a conversation a pi host here holds, for as long
  as somebody is at it: in a kitty window and in a terminal that
  names none, to a node that came up after it began, and as a
  hold's own program only while that hold counts a terminal
- `vita.rs`: `mycelium vita` asking a stand-in node once, each kind
  narrowed to the fields it reads, and saying the swarm's health as
  one count: how its cells stand, a stuck one as stuck, and one out
  of reach under three minutes as lately so and nothing wrong; the
  day's ends by how; the questions, the talk, the receptors, what is for
  the person and what landed, each with when it was read; a kind the
  node doesn't hold, and what no record says, unread with why and
  never none; well only where nothing that can be wrong is and all
  of that was read; each web by itself, the worst first; and the
  same drawn for a person, whether it is well on its first line and
  only the webs holding what is wrong named under the rows
- `vita_kept.rs`: `mycelium vita --follow` keeping each count a line
  of its day and the latest whole, with how long it took to count,
  what the node served before it and how many kept minutes running
  each wrong has stood, a minute with no count adding none and
  ending none; `--kept` saying the count the
  node serves, and that it serves none; and `--day` counting a day
  of the lines kept: its minutes read, how the swarm stood, the
  slowest count and answer, a count served that wasn't the last
  kept, and the numbers never read
- `vita_humus.rs`: `mycelium vita` counting the sessions that ended
  in the last day across the realm from the humus, by how each
  ended in the mycelium's words, each session once by its last
  line; a humus named read in place of the one beside its state;
  a machine that keeps none saying so; the row a person reads; and
  a follower keeping the same in each count
- `vita_asked/`: `mycelium vita` as its own process, asked of a node
  at a socket with its state under a temporary home, that `vita.rs`,
  `vita_humus.rs` and `vita_kept.rs` share
- `vita_node/`: a stand-in answering as a node does, each kind with
  the records a test gives it, that `vita.rs`, `vita_humus.rs` and
  `vita_kept.rs` share
- `windowed.rs`: `mycelium attach --on` run as a holder's own
  program, joining its session elsewhere only while a terminal is
  joined to its hold, waiting again as the last goes, ending its
  hold once the node says the session left, and following the
  session, while no terminal is joined, to the machine the node comes
  to list it on, by the node's own words that join it there, one a
  carry took while a terminal was joined among them, by its id kept
  beside the hold
- `woven.rs`: ten thousand cells' ties, about eight a cell, woven into
  networks within 5 s at their fastest and within forty times a
  thousand cells' time, each network two cells or more and holding at
  most eight of the realm's streams of work, and, with the slowest of
  them held to the same 5 s, how many cells are woven among others as
  each of four streams of work ends, which `PROTOCOL.md` says in
  numbers
- `written.rs`: what `PROTOCOL.md` says of the node's own words and
  limits, read against what the crate makes public, and running no
  command but `mycelium entries` where no node listens and
  `mycelium attach --host` at a host's socket of its own: the
  refusals of a page out of shape as the command says them, and
  each command such a refusal names, typed back and refused for
  its shape no more; the fixed words a desk's cell is fed, a named
  folder's
  limits, a worker's largest scratch file, the words that open a
  refusal for cores taken now, what an end or a link too old to
  be asked a build by name answers, how a stop's record asked
  kept on a room ends, by which status, and is bounded, and the
  variable, the bounds and the refusal of the features a viewer
  that wraps an attach says of itself. A test that
  reads `PROTOCOL.md`
  against the crate lives here, since the checks a merge waits for
  run this file and no test of the library's
- `mission_written.rs`: what the socket's page says of a mission's
  bounds, the most bytes of a line and the greatest count of
  changes, read against what a node keeps of a presence each side
  of each, and of the characters a line may not hold, each the page
  names refused by a node in the words of the kind the page names
  it under and every other kept, and a variation selector kept or
  refused in each place the page names, calling only what the crate
  makes public. It is apart from `written.rs`, which is full, and runs
  where that file does: in the check a merge waits for
  (`mycelium-says-its-pages`), which names it beside it
- `idle_written.rs`: seven of the numbers the page of ending an idle
  cell says a node holds, laid there by hand, each read against the
  constant the crate names it by (`idle_bounds`): how often a node
  looks for idle sessions, how long one sits idle before its cells are
  told, how long from a store's opening another account's lease no
  copy is kept of reads as work, how long a message is kept, how often
  the messages are tidied, how many a node holds in memory and how
  long a tie of talk lives. It is apart from `written.rs`, which is
  full, and runs where that file does (`mycelium-says-its-pages`)
- `zone/`: the zone `piped.rs` and `unanswered.rs` draw their stamped
  times in, a POSIX rule needing no zone database
