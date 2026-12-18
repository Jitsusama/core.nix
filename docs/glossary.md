# Glossary

What every thing on Joel's machines and in their tooling is called, used the
same way in code, directories, docs, on screen and in what agents say. [The
design][design] says how things look and behave; this says what they're
called. A word that isn't here yet hasn't been settled, and a word under
[Still to Settle](#still-to-settle) waits on one choice.

The words are kept in bounded contexts, one section each. Inside a context,
each concept has one term, and the term is what's written, what's shown and
what Joel types: there are no synonyms, so a term is learned once. An old
name still finds what it named, never shown, so a rename loses nothing
(Joel, 2026-10-26: "i didn't know its name had changed, i was used to
calling it caffeinate"). A word may mean its own thing in another context, and
the launcher's place, with its crumbs, says which: Network › Address is the
machine's, Agents › Sessions › Language › Address is a session's.

Each table has the same columns:

- **Word**: the term, as it's written in prose, shown on screen and typed.
  In prose it's in lower case unless it's a name, such as Bluetooth or Keep
  Awake, which is written as its title everywhere.
- **Means**: what it is, in a few plain words.
- **Not**: names it replaces. They're never written or shown, in any
  context; typed, one still finds the thing it named, whose row says
  "Once called" it.
- **In code**: how code spells it, where code has to spell it otherwise, such
  as a program's name for a module or NixOS's own option.

A title, the name of a place, a row or an act on screen, is in Title Case:
every word takes a capital but a, an, the, and, or, but, of, to, in, on, at,
by, for and with, which take one only as the first or last word, as in Keep
Awake, Do Not Disturb, Start a Session and Turn the Radio Off (Joel,
2026-10-26: "i hate things that look like sentences without punctuation"). A
note, a notice and what an empty list says are sentences, and a command is
written as it's typed, in lower case.

The-glossary-names-each-thing-once holds every table to that: no word names two
things in one context, and no replaced name is written for anything.
No-name-says-a-replaced-word holds core's own names to it: no check's name
and no `jitsusama.*` option's says a replaced name, but the ones
`tests/repository/names-kept.nix` keeps as another sense of the word or as a rename still
waiting on its owner, and what it keeps only shrinks. A repository built on
core holds its own names the same way, through `core.lib.namesSayTheGlossary`.
A launcher row that names a thing gives its term as `Context/word`, and a
place named for a context gives the context alone, as `Network`;
the-launcher-names-each-thing-its-term holds the row's name to it.

## The Context Map

Ten contexts have places in the launcher. Nine are home's rows, in its
order after Now: Agents, Code, Programs, People, Passwords, Desktop, Machine,
Network and Keyboards, so home has ten rows. Disk's place is inside Machine,
beside Processor, Memory and Heat, and Mail and Calendar are places inside
Programs. Security, which the others lean on, has one place, Passwords, on a
machine with a password manager. The Library and Checks, which are core.nix's
own, are never places, and nor is Omnipotus, the whole's own name, whose
words are the `omni` command's, nor Trials, whose words are the `trial`
command's.

- **People reaches across Programs**: a person is found in mail, meetings,
  calls and chat at once, each program a source of people.

- **Desktop shows every context.** Each launcher place belongs to one; Now is a
  view onto the others' rows, each kept in its own place, with rows of its
  own first: For You, the moment (the time, the date, the location, the
  weather and the next meeting), then Lately's. A filling
  disk shows in Now, with its forecast, while it fills.
- **Agents works in Code**: a session works in a tree of a repository, and
  its work is put up as a change.
- **Agents uses Machine's queue**: a session's heavy work waits there, shown on
  the session as what it's waiting on, and listed whole in Agents' Queue.
- **Disk acts on Machine's jobs**: the disk guard freezes and thaws them.
- **Security seals Disk and signs Agents' work**: the TPM unlocks the disk,
  and Joel's key and the agents' key sign commits.
- **Network carries every context's traffic**, and the shaper keeps a call
  quick under it.
- **The Library builds every context**, and Checks prove it.
- **The system reads four at once**: Machine for every machine of the realm,
  Agents' mycelium, Network and Code, each part good, watch or bad as its own
  owner answers, and the whole as its worst part. `system status` says it.

## Omnipotus

The whole of Joel's system, named as one picture read top to bottom: the
garden, the cat in it, the stream through it, the trees and roots, the
fungus joining them, the soil under all of it, and the life in every part.
Each part's name is that thing's real word, and what the thing does in
nature is what the part does, since a mix of pictures can't be followed
(Joel, 2026-11-14: "you are mixing way too many metaphors"). Joel chose
the names on 2026-11-28. Each is a word of one command, `omni`, which
reaches every command of ours through them, as [One Command][one-command]
says; inside a part, each context below keeps its own words.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| Omnipotus | everything of Joel's as one thing, whose three faces are the launcher, the sites and the `omni` command | | `omni` |
| part | one of Omnipotus's eight areas, each a word of `omni` listing what it holds | | `omni <part>` |
| Solum | the part for the ground everything stands on: the machines and the system each runs, its disk, keyboards, desktop and security; soil science's word for the living horizons of soil | | `omni solum` |
| Mycelium | the part for the agents: every cell, network, node, link and realm, and the harness each cell runs, by Agents' own word for them | | `omni mycelium` |
| Arboretum | the part for code: repositories, their trees, changes and checks; a garden of trees kept, labelled and studied | | `omni arboretum` |
| Radix | the part for the home network and the accounts: the network a machine is on, its wifi, the eero and the password manager, each in its tool's own words; a root, which a fungus joins to feed both | | `omni radix` |
| Flumen | the part for the stream of everything receptors and parts say, which every reader follows and catches up on from where it left; a river | receptor bus | `omni flumen` |
| Hortus | the part for the sites, all on one home; a walled garden | | `omni hortus` |
| Felis | the part for the cat in the margin | | `omni felis` |
| Vita | the part for how well every part lives: its health, its healing of itself, and what it costs in machines, cloud and AI spend | | `omni vita` |
| noun | a word of `omni` naming one kind of thing, singular, its plural answered too, listed under its part and still answered typed alone | | `omni <part> <noun>` |
| action | a word of `omni` saying what to do to a noun's thing, from one set: list, show, new, edit, end, drop, watch, pause, resume, move, fork, talk, go and answer | | `omni <noun> <action>` |
| route | one line of `omni`'s table: a noun's action and the command it runs | | the omni module's table |

A cell's actions are what a fungal cell does: new is germination, pause is
dormancy, resume regrowth, move dispersal (today's carry), fork a hyphal tip
branching in two, and end autolysis, what the cell held returning to its
work. Hypha and ramus are Agents' words, since the hypha tool says them
(16 December 2026). A hypha's fields still to come are what it seeks (the
needs it has out and its next open item), what it offers and its reach
(the machines and networks its cells are on); it is to replace forage
too. A hypha that came up beside another becomes a hypha tied to it once
ties are kept, and until then the tool says it as an anastomosis. `omni
hypha` answers to quest too, since the launcher still says quest. Six
more words inside the parts are chosen and wait on the code that says
them, moving into Agents' table as the launcher and the node take them
up:

- **rivus**: a channel drawn off a stream, for one reader's filtered view
  of the flumen, such as the launcher's or Joel's asks.
- **tie**: what joins two cells, counted from their talk, or two hyphae,
  declared on one's record, by its cause. Between cells the cause is talk
  between them, a tree or a file they share, one starting the other, a
  need one answers or a change one reviews; a link joins machines. A
  network then becomes the cells working with each other now, across
  hyphae, joined by their ties and named by what most of them share.
  Between hyphae the cause is one of three the hypha tool's `tie` takes:
  it `fuses` with another it came up beside, as hyphae that meet do, it
  `nourishes` one its landings go to, or it `draws` from one whose
  landings it lives on; the hypha a ramus came off is said as «branched
  from». A hypha's tie is kept on one record, the other end read from it,
  and reaches no hypha on another machine yet.
- **spore**: what a cell germinates from, as a new cell's brief or the
  bundle a moved cell travels as and regrows from; today's carry bundle
  and a spawned session's first words.
- **tip**: a hypha's growing end, its live cell and the files that cell
  is changing, where a fork branches in two.
- **yield**: what a hypha landed for what it ate, its landings against
  its AI spend and machine time, a measure of Vita's.
- **tend**: reading Vita and acting on it, by feeding, pruning or
  sealing a hypha; a cell ended this way leaves a necromass saying it
  was ended by tending.

Until then forage stays Agents' word beside hypha, and a network keeps
the meaning Agents' table gives it.

## Agents

The models working for Joel, what they work on, and what they cost. It
holds the mycelium whole as eight parts in one order: Cells, Networks,
Machines, AI Spend, Footprint, Health, Landed and Start New Work. A
network, a machine and a cell each have a page of the same parts, only
those it has, and no cell stands under another. Cells lists the ones that
need Joel, his favourites and the ones he was with lately, then a count
for each way a cell stands; typing finds any other. Hyphae, Runs and the
Queue are found from the cell, the spend or the check they belong to, and
by typing; Budgets and Spec, how the agents deliver against the bars Joel
set, are checks of Health. A cell can be gone to, talked to, peeked at,
mapped, paused, resumed, woken, carried home, stopped and closed, and an
ended one reopened from Cells' Ended; a hypha can start a session,
orchestrate, go first in the queue and conclude. A cell once said to be
working is moving, one listening is quiet and one parked is dormant. The
trees, checkouts and changes agents work in are [Code](#code)'s words. The
mycelium's wire keeps two older words as names, a machine's `room` and a
session's `seat`: prose and what is shown say machine and session.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| agent | a model working for Joel, as a session or a subagent; For You's Agents holds what they raise | AI, assistant, bot, agents asking | `for-you:kind:agent` |
| sandbox | the fence around a command an agent runs: what it may read, write, reach and be told | | `PI_SANDBOX`, landrun |
| broker | a program outside the sandbox holding a credential or a door the sandbox shuts, which hands what's inside only a short-lived or narrow part of it | | `github-broker`, `gcloud-broker`, `jobs-broker` |
| hypha | one thread of the mycelium: a piece of Joel's work, with its purpose, its own folder, README and documents, its journey and every cell that has worked on it, and at most one live cell at a time; work with an aim of its own beside it is a ramus or an anastomosis, with a cell of its own | quest, task, project, todo | the `hypha` tool, `omni hypha`, `QEST-` ids, `kind: quest` |
| short name | a hypha's name in two or three words, on its windows and in the launcher | | `short:` |
| ramus | a hypha that is part of another's work, branching from its leading hypha | subquest | `kind: subquest` |
| anastomosis | a hypha that came up beside another, not part of it, fused to it as two hyphae fuse; the hypha tool's word for it until a tie says the same | sidequest | `kind: sidequest` |
| leading hypha | the hypha a ramus branches from | parent quest | `parent:`, the hypha tool's `leading` |
| under | where a hypha sits beneath one other, as the daily measure counts it: the hypha leading it, else the hypha of the cell that asked for it, else the one its work split from, a tie making none; what is under a hypha is every hypha beneath it at every depth, its own work left out, said on a cell's page as Under It beside what its own hypha Delivered | child quests, descendants, subtree | `parent` and `under` in the measure's daily file, `agents:under-it` |
| plan | a hypha's document for building something: foraged for, colonised, then fruited | | `PLAN-` ids; stages `think`, `draft`, `build` |
| research | a hypha's document for finding something out: question, method, findings, verdict | | `RSCH-` ids |
| brief | a hypha's document asking someone for something: audience, ask, background, recommendation | | `BRIF-` ids |
| report | a hypha's document on what happened, its outcomes and lessons | | |
| landing | what a session finished and handed Joel: a merged change, a built plan or a hand-off, at its ref, with a line saying what to try | fruiting body | presence `landings` |
| Landed | the group of landings in Agents, named for its state as Unread and Recent are | | `agents:landed` |
| read | a landing Joel has seen, by its drawer or Return, which leaves For You for its History, as mail he has opened is read; only the launcher says it of one | | `agents:landed`'s mark |
| approval | a review a session approved on a change for Joel, said as a landing of its own so he sees it was made and can take it back | | a landing's `approval` |
| bidding | what Joel bids of a post in his name on a change: post, it goes; show, the review is done whole and held for one press of his; decline, not this one, which takes an earlier one back too. The node keeps one for each change, and only of a press at a surface it proves | permission, consent | `"Bid"`, the `bidding` kind |
| withdraw | taking back what a session did for Joel. An approval: asked of the session that made it, which dismisses the review on its host and says how that went; the launcher takes the session's word for it and says so. A landing: said by the session that landed it, of its own alone, which takes it out of to try with nothing marked read and leaves it in Landed, kept apart from what he read | | `agents:landed`'s act, `:withdraw`; presence `landingsWithdrawn`, `agents:landed`'s `withdrawn` |
| Journey | a hypha's dated log of what happened | | `hypha journal` |
| open-work list | what every hypha that hasn't ended leaves open, written each hour into a folder another machine is sent, for a record of open work kept there: each hypha's id, title, active sessions, ties to other hyphae and unticked lines, and no other word of its documents; beside them, each hypha that ended in the last three weeks with when it ended and the lines it left unticked; with it, what the person said these last three days to sessions on open hyphae listed with their lines, as the harness records it, and when and to which session he said a line where no hypha was loaded, with none of its words | open-quests list | `open-quests write`, `jitsusama.open-work.into` |
| open-work record | what of the open-work list no live cell holds, written after each list and again at forty past the hour by a machine that runs a node, from that list and what each of its realms' nodes says of its cells: open hyphae with lines left and no cell on them, up to take a turn or dormant, by how they are marked; those whose cell is dormant, which its node wakes for a message meant for it, counted and listed apart; what ended hyphae left that no word settles; what the person said these last days to a hypha nobody holds now; hyphae their owner put down, apart; and hyphae still marked open with nothing left and nobody on or under them; what a cell or the person said of a hypha is read from a file of words beside it, and a cell kept as carrying a hypha holds it only while that cell is live, such a hypha being named; a hypha whose own record seats a session that is a live cell, as `session-attach` leaves it, is held the same way with no file of words, and so is one a hypha with a live cell on it keeps `nourishes` to, or that keeps `draws` or `fuses` to such a hypha, as `hypha tie` leaves it, the tie being named; a cell out of reach holds its hypha for half an hour; a pass that can't read the list whole or ask a node, or finds the list over two hours old or the words unreadable, writes nothing, so the last record stands | the open-quests list, which says what is open and not who holds it | `open-work-record write`, `open-work.txt`, `open-work-counts.json`, `open-work-words.json` |
| open-work page | the record of open work, written by this machine where it runs a node and otherwise kept on another machine, laid as a page of this machine's sites from that plain text, every character escaped so the page shows its words and runs nothing; it says when the record came, that none has come since once that is two hours past, and why one sent since can't be shown; the last whole record it keeps is what `open-work` says in a terminal, its count and where the work sits or the whole of it | | `open-work-page lay`, the sites' `open-work/`, `open-work show`, `open-work list`, `omni mycelium open-work`, the launcher's Open Work, which opens the page and says at its side how many items no live cell holds |
| session | a pi working for Joel on a hypha, in a window of its own | | `agents` in the launcher |
| carry | moving a hypha's work and its session to another machine; Agents lists the day's in a row of their own, each by its session's title, else its hypha's, how it stands, where it went and when it was ordered, and since a carry asks nothing of Joel, none stands in For You; the session stays the same cell at one address, so while it stands in two places the arriving one is the cell and the leaving one only its shell, never two | | `carry`, `agents:carried` |
| stuck | the node's word for work standing still: a carry it judges stuck, by its own rule, said in alert in Agents' row of carries with the node's reason, or a network's cell standing paused and wanting nothing at all, which the node counts stuck in that network's counts and its site draws stuck; as a cell's standing, a cell its machine's node or its own session says can't go on by itself, said with that reason in Agents' own words and never as the key the record says it by | | a carry's `stuck`, a network's `stuck` count |
| orchestrator | a session whose hypha bears a mark, set before the mark was retired, that it holds other hyphae; nothing sets the mark now | steward | `orchestrator: true` |
| orchestration | an orchestrator and every session on a hypha below it; no mesh group holds one | | |
| talk | Joel's words to an orchestrator or a session, typed in its field from outside its window | steer | `steer/<ADDRESS>/` |
| offered work | words a page's mycelium: link puts in Start New Work's From a Link, which start only on Joel's own Return once he has checked them; the session the page says they're from is its claim, never vouched for | suggested work | `newWork`, Sprouting.js's `offered` |
| the Cloud | where Start New Work's In the Cloud starts work: a machine that costs money, one already up with room or one the node's providers make for it, which the node picks | | the need `cloud`, Cloud.js |
| talk line | one line at the top of the screen, on Super+S, to say something to the focused window's session, else The Void, without opening the launcher | | `agents:line`, TalkLine.qml |
| Your Words | words Joel typed for a session that lives on another machine, which the launcher keeps since none reaches it from here: marked on its row and read and copied on its page while that row stands, and on a row of their own after Agents' parts once it is gone, a row for each such session; each is kept until Joel forgets it, which only Forget Your Words does | drafts | `agents:kept`, `keptStanding`, launcher/Drafts.js |
| pause | Joel stopping a session after its turn, from outside its window, until he resumes it, talks to it or types in it | | presence `paused` |
| resume | Joel letting a paused session carry on where it left off | | |
| Pause All Agents | Joel's own stop on every agent, from the launcher, here and on each machine that stops with this one, until he resumes them from its row in For You | | `agents:pause-all`, `pineapple serve`'s `pause` |
| park | a session ending itself while idle to give back its memory, until a message or a key wakes it in its window | | presence `parked`, park-workflow |
| reopen | opening a closed session again where it left off, in its own window and folder | restore | `restore.json` |
| Sessions to Reopen | the sessions the last boot's end took away or had parked, those the node began again after it that run here held in no window where the last boot kept one, those another machine carried here or pi's host gave back, and those another machine still runs whose window here shut under them, each reopened only when Joel asks | Reopen Last Boot's Sessions | `toReopen` |
| carried | a session another machine handed this one as it went away, to reopen here | | `carried` in `restore.json` |
| given back | a session pi's host on this machine ended and handed back to plain pi, to reopen here; the host's own name is only an identifier | released | `released` in `restore.json` |
| window closed | a session another machine still runs whose window here shut by no key of Joel's, as when the way to its machine dropped, to join again here | | `shut` in the agents daemon's `reopen.json` |
| waiting on | what a session can't go on without: Joel, an answer, or its turn in the queue | | |
| Working on | the line a session tells its peers about its work | Works on | `worksOn` |
| Doing | the step a session is on now: thinking, or a tool and what it's on | | `stepDetail` |
| Needs You For | what a session wants of Joel, said on it: an answer, a yes or an unblock | | `agents:wants` |
| waiting mark | the person with a clock, in the alert's hue, that a session's row wears in place of its own mark while it waits on Joel, so a row cut narrow still says so | | `standing.rs`'s `glyph` and `hue`, `waitsOnJoel` |
| put off | a want Joel set aside for an hour with Put It Off: it rings for nothing and leaves For You, and its session keeps the waiting mark in its own hue, lighting nothing above it, until the hour is up | | `putOff`, wants.rs's `PutOff` |
| saved for later | a want Joel set aside with no hour: put off until he brings it back or it asks something new, whatever the clock says and however long its session is unheard; at most 64 at once, another being refused | | `later`, wants.rs's `NotNow` |
| rehearsal | a session started to prove the road an ask takes to Joel: its node's row says so and so does each thing it asks, a question or a run that ended blocked, and the daemon makes, keeps, answers and hands on what it asks as it does a want of his, served as a record of its own kind that no list, count or bell of his holds; a hand answers it, never a key of his, and where the two words disagree all it asks is his | | `rehearsal`, wants/rehearsed.rs's `rehearsal-want` |
| raising | one time a session asks Joel a thing: its harness counts each on, so an ask raised again is told from the one before it, from one raised over it and from one come up from beneath it, whatever the daemon names it | | `raised`, WantRaisings.js's `wantTold` |
| turn | one round of a session's work, from the message or key that starts it to the answer it ends on | | `attention: "turn"`, for a mesh message that starts one at once |
| peer | another session on the same machine, reached over the mesh | instance, swarm | |
| mesh | how sessions on one machine message each other | | `mesh_send` |
| node | mycelium's program on a machine, carrying its mesh to the machines it links with | | `mycelium node` |
| link | two machines' nodes joined, carrying the mesh's messages and sessions between them | | `mycelium link`, `jitsusama.mycelium.links` |
| named act | one thing a machine lets its node do as root, or as its own account where the act says so: a fixed command a session asks for by its name, passing nothing but the one word an act may say it takes and the input one may say it is fed | root command | `jitsusama.mycelium.acts`, `mycelium act` |
| realm | a set of machines whose nodes link, such as Joel's work or personal ones, with nothing crossing between realms | | `jitsusama.mycelium.realm` |
| link key | the key a realm's node signs in to the realm's other machines with, held apart from every other realm's | | `jitsusama.linkKeys`, `<realm>-link` |
| mycelium | every cell on Joel's machines and the networks they share, seen and steered as one living thing | | `mycelium`, `jitsusama.mycelium` |
| cell | one living thing in the mycelium, such as a session or a receptor, with its own identity and purpose; no two live cells share a purpose | | `mycelium cells`, a cell's `kind` |
| network | a channel cells that engage with each other share: messages passed between them, a shared file surface or a tree on a repository, which a worktree, being one session's alone, can't be | | `mycelium networks`, `tree.<repo key>:<branch>`, shown as `<repo>@<branch>` |
| feeds | what a machine does for a network it runs cells in: a network is fed by every machine its cells run on and belongs to none of them; a cell is never fed this way, only by a receptor (see fed) | hosts, owns | |
| called | what a machine's node says a person can say for it, which Agents says wherever it names the machine; a machine whose node says none, and two called alike, go by their whole name, which is the name the node keys a machine by and stays a fact in its drawer that typing still finds it by | alias, short name (a hypha's) | a machine's `declared.called`; `called.rs`; a row's `keywords` |
| standing | how a cell stands, one of eight, which every row, count and strip of Agents reads by one rule: needs you (it wants something that is Joel's to answer now), stuck, paused, moving (in a turn, or its work in the queue), quiet (between turns, wanting nothing), dormant (parked), out of reach and ended | | `standing.rs`'s `stood` |
| out of reach | of a machine, its node answering none of Joel's other machines; of a cell, on such a machine: kept and shown with what it last said, asking nothing of Joel until its machine answers again | | a cell's `standing: "unreachable"`, `unreachable_since` |
| favourite | a cell Joel starred, listed in Cells after those that need him, The Void always first among them, apart from People's favourite | | `verb:agent:favourite` |
| lately | the cells Joel last spoke to, went to or answered, newest first, twenty at most and none older than seven days | | the third group of `cells` |
| at rest | of a list of cells or of networks, those with nothing moving, stuck or waiting on Joel, folded under one row | | a row of kind `fold` |
| footprint | what the agents take of the machines: processors, memory, disk and traffic, for a cell, a network, a machine or the whole mycelium, apart from what files take on a filesystem | | `agents:footprint` |
| its trees | what the work trees a cell's session holds take on disk, as its machine last measured them; a floor, said with a plus, where the measure was cut short | | `uses.trees` |
| its log | the size of a cell's session log, as its machine's node says it | | `uses.log_bytes` |
| a cell's traffic | what a cell's session sent and received, as its machine's firewall counted it since the session's first packet: out and in across the machine's edge, and apart what stayed on its machine, mostly its model calls through the machine's relay | | `uses.traffic`, `uses.traffic_unsaid` |
| what holds disk | the parts that hold a machine's disk, as its machine last measured them: work trees, session logs, the store and the rest; each measured part a floor, said with a plus, where the measure was cut short | | a machine record's `disk_uses` |
| health | whether the mycelium is well, as ten checks each read good, worth a look or bad: cells, machines, links, the queue, receptors, starts, carries, budgets, Spec and Asked For | | `agents:health` |
| desk | a hypha the person names to be fed what is asked of him on changes no hypha here claims, where a receptor says the change is by an author he names | review desk | `jitsusama.mycelium.desks`, the table's `desks` |
| receptor | a cell that takes in what comes from outside the mycelium, such as Slack, mail or a call, onto a network of its own | | cell type `receptor`, `outside.<source>` networks |
| fed | what a receptor did when it passed a cell something from outside, such as a review asked of Joel or a call's summary; the map draws it as a dot-and-dash arc for ten minutes; a network is fed in the other sense (see feeds) | handed | the node's `fed` |
| reviews receptor | the receptor that keeps the changes whose review is asked of Joel on a host GitHub's receptor doesn't read; an item of its names an owner, a name and a number and never a host, so the account says where they open, and the launcher finds none of them where it says no place; For You is given none either way | | `reviews.items.json`, `jitsusama.to-do.reviewsAt` |
| sense | what a cell asks to be told of something outside the mycelium, such as a change under review: it names units, and its node tells it what moved of them, so the cell holds no credential and reads nothing itself | | `mycelium sensed`, `jitsusama.mycelium.senses` |
| unit | one thing a cell can sense, written `source/part/part`, such as a repository's changes as `changes/HOST/OWNER/NAME` and one of them as that with its number, or a repository's main branch as `refs/WORD/main` and a branch by its name as `refs/WORD/heads/NAME`, WORD being the word the machine names it by, or how a run kept for a cell ended as `runs/WORD/NAME`, WORD the word the machine names a run road by and NAME the name the run was laid under; naming a unit names everything beneath it, but for a unit holding a name a cell spelt, as a branch's or a run's is, which is told only to a sense of that very unit | | a sense's `unit`, `jitsusama.mycelium.readers.refs`, `jitsusama.mycelium.readers.runs` |
| reader | the program on a machine that reads an outside source for the cells that sense it: each round it asks every node what is wanted, runs the programs the machine names for each place the units are kept, hands the nodes what they found, and says to each how it stands as that source's receptor; Slack's is its daemon, which reads with the sign-in it already holds and hands on a stamp, a count and ids alone; a source no node knows by itself is said to it in the machine's table of senses, as the shapes its units take and the fields a reader may say of one, once, by the module that reads it, and a machine this one made writes its own table from this one's, a unit that stays here opened to no strictly fenced cell there | | `sense-reader`, `jitsusama.mycelium.readers`, `jitsusama.mycelium.senses.sources`, `jitsusama.mycelium.madeSenses`, `jitsusama.slack.senseWorkspace`, `jitsusama.slack.senseTeam` |
| tool gateway | a service outside the machine that offers another service's reads as tools, asked with a token lent to the machine; a reader's program asks one for what the machine can't read itself, as the changes of owners a machine names | | `CHANGES_GITHUB_GATEWAY` |
| delegate | what a cell does when its purpose outgrows it but stays one aim: it keeps its identity and purpose, hands needs to other cells and judges the whole itself; a need goes first to the live cell already working on it, and only where none is in reach to a new cell on a ramus of its own, minted with its purpose line | | |
| split | what a cell does when its purpose has become two aims: it ends as an ancestor, and each part goes to a new cell born of it, with its own purpose and networks | | |
| necromass | what a cell leaves when it ends, one line of what its log, its record and its presence said of it, written by a sweep every quarter of an hour, or as it ends on a machine this one made by the gatherer watching the node, saying how the cell ended: landed, septum (handed on to a cell that carries its session on), autolysis (it ended itself unfinished, what it held put to the cells on its mission or to the network), ended by tending, lost or dieback (its log 30 days unwritten with no end), or nothing with the reason none shows; the plural is the same | | `omni necromass`, the necromass module |
| humus | the folder every necromass is written into, a file a day for each machine; not a noun of `omni` | | `~/.local/state/humus/<machine>/<day>.jsonl` |
| own reading | what a session's harness tells it of its own record, and only it: fixed sentences that counts alone fill, of what its hypha named and left open, its landings and whether each is known to have reached Joel, what the hypha spent in seven days, its mission and the questions put to it unanswered; it judges nothing, asks nothing and names no way out, and each saying is kept as one line of counts, a file a day | | the `reading` kind, `readings/<day>.jsonl` |
| chemosense | an ask of a node for which hyphae's records say a need's words, answered by each node of its own machine's records with a short passage of each; it asks the swarm's own records and watches nothing, where a sense watches a source outside | | the socket's `Chemosense` |
| forage | a cell's own purpose, read from the one hypha the cell works on, with the research, plans and reports it keeps for it, which go with the cell and end with it | | `mycelium forage`, the `forage` kind |
| finder | a float that finds one thing among many as its name is typed, the chosen one shown beside the list: Neovim's over files, the ostiole's over the node's cells | | `finder` |
| ostiole | the one terminal window into the mycelium: one cell's own terminal the full width of the terminal it's opened in, over one line saying how many cells need Joel anywhere and, once he takes the keys from the cell, the mode they are in, with nothing ever beside the cell | portal | `ostiole`, `portal`; `omni mycelium session go` |
| ostioles daemon | the one address a program asks about ostiole windows: which are open, what each shows, and to show a cell in one | | `ostioles`, `daemons/ostioles.sock`, the `window` kind |
| address | a peer's own group on the mesh, six letters | | |
| group | a set of peers a mesh message goes to, such as a hypha's | | `#quest/<id>` |
| question | a mesh message asking peers for an answer | mesh question | `intent: question` |
| unanswered question | a question no peer has answered in five minutes | stuck question | |
| glance | a mesh message given to a peer as one line, since it's another peer's own business | | |
| hold | a peer asking every other to put something off, such as a switch, until it says it's over | | `intent: hold` |
| hold-off | a machine refusing another machine's link for up to thirty minutes, lifted at its time or when ended, so the links left can be shown to carry what that one did; apart from a hold, which is a mesh message | | `omni solum machine hold-off`; `mycelium hold-off` |
| pivot | a mesh message a harness from before pivots were retired sent to change what sessions below its sender were doing; none is sent now, and one received is read as its sender's news, ordering nothing | | `intent: pivot` |
| fyi | a mesh message given as context only, asking nothing | | `intent: fyi` |
| hand | a subagent, seen on the mesh as its parent's hands; no cell, it works inside its parent's purpose and ends with its turn, so it counts as none on its parent's hypha | | `hand.ts` |
| cut | making a tree | scaffold | `work tree` |
| release | giving back a tree one holds | prune, reap | `work release`; `hypha tree-release` |
| tidy | reporting which trees on the machine are spent, removing nothing | | `work tidy` |
| reclaim | taking back the trees nobody owns | | `work reclaim` |
| tree sweep | the harness giving back ended sessions' spent trees, each quarter hour by a timer of its own once 86 to 101 minutes past the last sweep, or past that rest by its second unit, pi-sweep-now, started by hand, once the machine has room, whose run the timer's waits for, or by each pi host on its thread unless that timer's sweep finished in the last two hours and judged every provider the host has, so always on a Mac, which runs no timer | | `pi-sweep`, `pi-sweep-now`, `jitsusama.pi.sweep` |
| scratch folder | a hypha's folder for clones, data and builds, its tmp/ cleared when it concludes | | the quest workspace |
| version | one commit of a pi package installed on the machine, which a pi runs | | `versions/<commit>` |
| crossing | pi-packages moving a package's current version to a commit of a branch that no longer holds the one it left, as after the branch was made again or wound back; said once by the update and kept on file for `pi-packages status` | a step back on a branch that holds what is installed, which is refused | `crossings` |
| package guard | the commands an account says of one pi package, which pi-packages asks before it moves the package's current version: whether the move restarts something the person meets, what it waits on, and how it went once made; not the disk guard | | `jitsusama.pi-packages.guards` |
| host generation | the number a harness version names for the pi host its conversations can run in: a move between two versions that name the same one goes in with the person at the machine, where its hosts wait for them to leave before they restart, and one across two waits for that itself | host epoch, protocol version | `harness/host/generation` |
| turned back | a pi package's current version put back where it was because its guard read the move as bad; the commit, and each that holds it, is taken by no update until one names it | rolled back, reverted | `turned-back/<commit>` |
| sweep | pi-packages removing the versions no pi runs, keeping current and the one before, at each pi's start or end; not the tree sweep | | `pi-packages sweep` |
| background command | a command a session runs without waiting on it | background job | the `jobs` tool |
| background work | a session's background commands, fleets and review rounds together | | `/jobs` |
| fleet | subagents run at once on one piece of work | fan-out, batch | the `subagent` tool |
| subagent | a pi a session starts to do part of its work | helper, sub-agent, worker, lane | the `subagent` tool |
| starts stopped | Joel's stop on every session an agent asks to start, until he lets them start again; sessions he starts himself still start | | `mycelium starts stop` |
| run | one running of subagents, a fleet, a council or a judge's round, as a whole | | `runs` in the launcher |
| council | reviewing models each reading one change on their own | | `review_ask council` |
| judge | the model that consolidates a council's findings | | |
| finding | something a review or a peer found, for whoever owns what it's about | | `intent: finding` |
| AI spend | what agents have cost | cost, usage | spend-watch |
| model | the AI a session or a subagent runs on, such as Claude Opus | | `provider/model` |
| context | what a session's model is sent each turn: its conversation so far and what it read | | |
| cache | the part of a session's context its model's provider kept from the turn before, sent again for less | | the prompt cache |
| rebuild | a session's context summed up and started afresh once it fills, its log kept whole | compaction | pi's compaction |
| tokens | what a model is sent and writes, counted as OpenTelemetry's gen_ai names them, never money | | `gen_ai.usage.*` |
| bill | what a provider charged for AI spend, as its feed reports it, rather than estimated from list prices | | |
| rent | what the machines a cloud lends for the agents' work cost by the hour, priced by a table of rates rather than read from a bill, so every figure of it is about | machine cost | spend-watch's `rent`, `agents:spend:rent` |
| model call | one request sent to a model and its answer, which a budget pays for; spend-watch keeps each as a turn of its session's log, so its `turns` are model calls and not the rounds of work the word turn names elsewhere | | spend-watch's `turns`, AI Spend's Model Calls |
| All Told | a day's model calls and its machines' rent summed, what the agents' work cost that day; a floor where rent's part is one | total cost | `row:spend:all-told` |
| budget | a named source of money a model call draws on: a Claude plan, an API key, the AI proxy, a team's token | | `agents:budgets`, AI spend's Budgets |
| Spec | the bars Joel set for how the agents deliver, read on ten axes; an axis or a reading is in spec or out of spec, or not counted yet where nothing counts it | | `agents:spec`, cadence-spec |
| reading | what cadence read at a moment: of an axis, one figure from one source, in spec or out of spec; of the headline of Spec or of Asked For, when it was read and until when that stands, served beside a headline read so what judges by one can tell it stale | | cadence's `Reading`, cadence-spec's `read:<place>` |
| Asked For | what Joel asked the agents for that is still open, a row for each session answering for it, by its hypha, with how many it has open and whether it is on them, each thing he said inside in his own words and each thing a session owes marked as said by that session; no row says a date to meet but an outside time a session owes by | Your Asks | `agents:asked-for`, `cadence axes --asked`, `mission/misses.jsonl` |
| order | what Joel said matters most, as ranks, highest first, which cadence's day tells the orchestrator its late lines by and Asked For lists its sessions by; no date ranks anything | | `jitsusama.cadence.order` |
| rank | one step of the order: its name, and what it covers; a late line says the rank it is of, and so does a session's drawer in Asked For | | `--rank` |
| piece | one landing, or up to fifteen in a row by one session that gave Joel nothing to see, each merge moving a file the one before did, counted once by the card's line of landings that gave him nothing, so a chain of small changes to one place is one, said with how many landings it is and how long ago it began; the margin's pieces are another thing, in the desktop's context | | `pieces` in `cadence landed` |
| cover | what a rank takes in: the start of a finding's key, or an address, which is the owner his owner lines lay a finding to and the session a row of Asked For is for | | `covers` |
| AI proxy | the service a work machine's model calls go through, whose feed gives spend-watch its bill | model gateway, LLM gateway, LLM proxy | |
| Claude plan | Joel's Claude subscription, whose allowances stop turns when spent | subscription | `claude-plan` |
| allowance | how much of a budget one window allows: a share of a Claude plan's five hours or week, or dollars of the AI proxy's week | limit | `5h`, `wk` |
| window | the stretch of time an allowance counts over, such as five hours or a week | | |
| runs out | of a plan's window: when its allowance is all used at the rate it last rose, said only where that comes before the window resets, "runs out about 14:58" on its row in AI Spend and in Health's Budgets, and Runs Out in its drawer; one read as all used ran out, Ran Out | | budgets.json's `runsOut`, `spend:runs-out`, `spend:ran-out` |
| its machine, its network | the acts on a row of AI Spend's cuts that names a machine or a repository, beside a session's Its Cell: each opens that thing's page in Agents, the repository's being its network's, and a row whose thing Agents doesn't hold has none | | `verb:agent:machine`, `verb:agent:network`, the agents daemon's `doors` |
| By Cell | the row of AI Spend, and of Footprint, that leads to the cells in an order of its own: from AI Spend the one that spent the most today first, from Footprint the heaviest first | | `spend:by-cell`, `lens/costliest`, `lens/heaviest` |
| Joel | the human every session works for | user, human, operator | |
| status line | the line under a session saying how it stands | status bar | |

## Code

Repositories, every copy of each on a machine, and the work put up on them.
The words are git's, with a source for each kind of remote, as Network has
one for each vendor: git (the disk), GitHub and GitLab are core's, and a
machine adds its own. A vendor's own words, such as a pull request's number
or a CI job's name, stay in its source's section of the record. Where a
checkout lives is a machine. Its command is `repos`.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| repository | one history of code, listed once however many checkouts of it a machine holds | repo | `repos`, `repos.repositories/1` |
| key | how a repository is named once: its remote's host and path, or its folder's when it has none | | `github:owner/name`, `local:<folder>` |
| remote | where a repository is kept beyond the machine, by its name and address | | `git remote` |
| source | a kind of remote repos reads, each with its own section of the record | forge | |
| checkout | a repository's whole copy on a machine, which trees are cut from; bare when it holds no files to work in | clone | |
| tree | a folder holding a repository's files to work in, cut from a checkout: a worktree or a snapshot | working tree | the `work` tool |
| worktree | a tree checked out at a branch, one session's alone | | `git worktree` |
| snapshot | a tree pinned at a commit, read only and shareable | | |
| gone | a tree its checkout still lists whose folder isn't there | | `prunable` |
| branch | a named line of commits a tree can be checked out at | | `refs/heads/` |
| commit | one recorded state of a repository's files | | |
| uncommitted | a checkout's tracked files changed since its last commit, staged or not | dirty | `git status` |
| trunk | the branch a repository's changes merge into, as its remote names it | default branch | `origin/HEAD` |
| change | work put up for review, whichever source holds it | PR, pull request, merge request, proposal | |
| stack | changes each built on the one before | | |
| check | what proves a change before it merges, run where its source runs it | CI, pipeline | |
| merge | a change taken into its trunk | | |

## Programs

What Joel runs, and the terminal he types commands into, and the mail,
meetings and calls he has through them. A
program can be opened, opened below, given a new window and quit. A meeting
can be joined or shown in Calendar, and an invitation answered yes, maybe or no; mail can
be read, marked unread and archived.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| program | something Joel runs, with or without a window | app, application | the `applications` provider |
| shell | zsh, which Joel types commands into in a terminal | | zsh |
| prompt | the line the shell writes before each command | | |
| command | a program of ours typed into the shell, by Joel or by an agent, keeping one shape for both | | `docs/commands.md` |
| answer | what a command writes on stdout, and nothing else does: the records, the value asked for, or the JSON | | stdout |
| form | how a command's answer is written: text for a person, json or jsonl for a machine | | `--format`, `terminal_kit::Format` |
| group | of a command, a word that holds other words, as a part or a noun of `omni` is, and that by the commands page's rules answers its help typed bare and does nothing else; the mesh's group is another thing | | |
| leaf | a word of a command that does something, the last word typed to reach what it does, as an action of `omni` is | | |
| Google account | the account Joel's mail and calendar are kept in, which the desktop's own program holds | | the `google` program |
| mail | Joel's messages in his Google account, and the place in Programs holding them | | Gmail |
| wants you | mail waiting on Joel's answer | | |
| unread | mail Joel hasn't opened yet, or a Slack conversation with messages he hasn't read, which Slack's program lists as its Unread | | |
| read | mail Joel has opened | | |
| archive | taking mail out of the inbox, kept where it's found again | | |
| calendar | Joel's meetings in his Google account, and the place in Programs holding them | | Google Calendar |
| meeting | an event on Joel's calendar with a call or with others | | |
| invitation | a meeting someone asks Joel to, answered yes, maybe or no | | |
| going | an invitation Joel answered yes | accepted | `yes` |
| maybe | an invitation Joel answered maybe | tentative | |
| not going | an invitation Joel answered no | declined | `no` |
| not answered | an invitation Joel hasn't answered yet | needs action | `waiting` |
| call | a talk with others over Meet or Tuple, with sound and sometimes pictures | | Meet, Tuple |
| transcript | what was said on a call, Joel's words and the others' in the order they were said, written on the machine as the call goes | | `call-transcripts` |
| summary | a call's transcript summed up once it ends, on the machine: the lines a model picked as worth reading, each quoted word for word with who said it to whom and when, kept under the Summary heading of the call's `transcript.md`, over the transcript | | `## Summary` |
| kept voice | how a person sounded on an earlier call, kept under their name to name their voice on a later one: a sum over the pieces heard of them and how many there were, never a piece of what they said | voiceprint, voice print | `kept::Kept`, `call-transcripts kept` |
| noise cancelled | a microphone's voice with the sounds around it taken out on the machine, offered as a microphone of its own named for it | noise suppression, denoised | `noise-cancelled` |
| noise cancelling | which cleaner the microphones' noise is cancelled by now, an input's part, or none | | the trial daemon's `running` |
| cleaner | one way of cancelling noise, DeepFilterNet full or gentle or RNNoise, or none, the microphone as calls hear it | denoiser | `raw`, `deepfilternet`, `deepfilternet-gentle`, `rnnoise` |
| choose by ear | the blind trial picking an input's cleaner: a few seconds recorded, cleaned by each cleaner as clips A to D, played and one picked | A/B | `trial:now`, `NoiseCancelling.qml` |
| clip | one of a choose by ear's recordings, cleaned by a cleaner it doesn't name until a pick | | `A` to `D` |
| spot | where the machine sits, such as the desk or the couch, told apart by the home network's node it's on or the network away from home, and the screens and docks plugged in, and named in Joel's words once he names it; a microphone keeps a choose by ear pick for each, apart from a launcher's place | | `spot.rs`, the trial daemon's `spot` |
| join | going into a meeting's call, or a call another sends | | |
| cancel | taking a meeting Joel holds off everyone's calendar, Google telling each guest | delete | |
| Slack message | a message in Slack, found by searching Slack and opened in its conversation | | the Slack daemon's `slack-message` |
| Media | the place in Desktop holding every player and what each is playing, apart from Sound in Machine, which holds the devices it plays through | | `program:media` |
| player | a program playing sound or video that the desktop can pause, skip and go to, such as Spotify or a browser's tab | | MPRIS, `Playing.qml` |
| track | what a player is playing: one song, episode or video, with its artist and album | | MPRIS's `xesam` metadata |
| link | the web address a track, a page or a message opens at, which Copy the Link copies | | MPRIS's `xesam:url` |
| pause | a player holding what it plays where it is, until it plays on, apart from a session's pause | | MPRIS's `Pause` |
| resume | a video or song file playing on from where Joel stopped it last | | mpv's `watch_later` |
| podcast | a series of spoken episodes a player plays, such as one on Spotify | | Spotify's `show` |
| episode | one part of a podcast | | Spotify's `episode` |
| speed | how fast a player plays its track against the track's own pace, such as one and a half times | | MPRIS's `Rate` |
| download | a file the browser saved from the web, listed in its Recent while it's still where it was saved | | Chrome's `downloads` table, `chrome-recent-sites downloads` |
| kept here | the copies of Drive's files on this machine, to open, and how much of the room set aside for them they take | | the cache home's `google/drive`, Google's `kept` |
| site | a page or set of pages Joel opens in his browser from the sites' server on this machine, each a row on the sites' home | | `http://sites.localhost:8484/<site>/` |
| live site | a site built by Nix from TypeScript on the kit, drawing a daemon's records as they change | | `localSite`, `jitsusama.local-sites.mounts` |
| document | a site a session writes, kept as state rather than built, carrying a copy of the web kit as its own `kit/` and taking its keys from the kit | | `~/.local/share/jitsusama/sites/` |
| feed | the WebSocket the sites' server bridges to one daemon's socket, with the kinds and fields any page here may read of it | | `/feed/<name>`, `jitsusama.local-sites.feeds` |
| kit | what every live site shares from the sites' server: its feeds, records, keys and theme switch, served once; the web-design skill says the kit for either this or the web kit, and what it names says which | | `modules/local-sites/kit/`, `/local-sites/kit/` |
| web kit | the theme written for the web, its styles and fonts, served once for every live site | | `modules/theme/web/`, `/local-sites/web/` |

## People

The people Joel deals with, whichever program they're in. A person can be
written to, called, met with and made a favourite.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| person | someone Joel deals with, the same one by their email across mail, meetings, calls and chat | | |
| source | a program people are known from, such as Google, Tuple or Slack, each one an option | | the people daemon's sources |
| favourite | a person Joel starred, listed first in People, apart from a password manager's favourite | | `star`, `unstar` |

## Desktop

The screen and everything on it around the windows, the launcher among them.
A window can be gone to, closed, floated or tiled, moved and sized; an item in
a list, such as a notice or a copy, can be opened, copied or forgotten. The
screens themselves are the machine's, in Machine.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| desktop | the screen and everything on it around the windows: the launcher, notices, the margin and niri's workspaces | | niri, Quickshell |
| screen sharing | the screen shown to others, in a call or a cast, which niri tells the desktop of | screencast | niri's casts |
| workspace | one of niri's rows of windows on a screen | | |
| overview | niri's view of every workspace and its windows, on Super+A | | |
| window | a program's rectangle on the screen | | |
| This Window | the launcher's first row in Desktop: the window Joel is in | | |
| wallpaper | the picture behind every window | painting | |
| page | of a terminal, the ground its text is typed on, clear by a little so the wallpaper hints through it | | kitty's `background`, `jitsusama.theme.window.opacity` |
| notice | what a program said, kept in Now's Desktop and told by a letter where it wants Joel, with no card drawn as it comes unless the machine is set to draw one, but Slack's in Slack's row and only while Slack's daemon can't answer, and the shell's own for a to-do or pi in neither | notification | `Notifications.qml`, `org.freedesktop.Notifications` |
| Now's Desktop | Lately's row, which reads "Desktop" on screen, for every notice but Slack's and the shell's own (a to-do's and pi's): those unread inside it and those read in its History; never home's Desktop, the place for the windows and what's made or played on them | | `Lately.js`'s `desktop` |
| arrival line | one line at the top of the screen, where the launcher stands, showing the notice that waits on Joel as it comes, without taking the keys, on a machine set to draw it; Joel's draws none | | `NoticeLine.qml`, `jitsusama.quickshell.notices.reach` |
| notice kind | what a notice is about, as its program files it, said in its drawer's eyebrow: message, mail, device, network, status or transfer, with failed or bounced after it when it went wrong; never which of his four kinds it is | | `notices:kind`, the notification's `category` hint |
| his four kinds | what a notice is one of by what it asks of Joel, as For You's four menus place it: it needs him, it's important, it might interest him, or it only happened; a notice the shell places itself says none of them | | `noticeKind`, `notice.rs`'s `Kind` |
| Do Not Disturb | the setting that holds notices back while it's on, and on by itself while the screen may be shared | dnd, quiet | `session:quiet` |
| Marked Away | the piece lit while this desktop's away mark says Joel is away from it, which holds the want bell and the knock, his safe word's knock apart where the machine sets a knock's sound and sets the word's sender no level under a card | | `on:away` |
| dictation | what Joel says, typed where the focus is, while he holds Super+D or after Return on its row | | `modules/dictation`, `Dictated.qml` |
| question | what the desktop asks Joel: a centred box for a password or a yes, or the file chooser's which file, or where to save | | `Polkit.qml`, `Askpass.qml`, the file chooser's `said` |
| mark | one drawn symbol, such as each one in the launcher's foot | glyph, icon | `glyphs.nix` |
| margin | what the top of the screen says of the state Joel is in: the things standing in its corner, and the count of letters the cat lays beside her with whether somebody waits on one | | `Margin.qml`, `MarginSays.qml`, `margin.pieces`, `Pieces.qml` |
| corner | the top right of the gap above the windows, a step inside their edge, where the margin's things stand | | `Marks.js`'s `laid` |
| corner's thing | a small picture of the thing itself, standing in the corner while it's so: a camera, a microphone, a screen, a moon or a battery | | `things.nix`, `Theme.made` |
| letter | a letter lying in the pile on the cat's ledge, one for each thing that's for Joel, four at most; where the cat is on no screen, one standing in the corner for what needs him now | | `MarginSays.letters`, `things.nix`'s `letter` |
| opened letter | one thing that needs Joel opened by itself in the launcher, as Super+N opens it: what led to it and what it holds up in the card over its rows, what it is on its first row, and what ends it in the rows under, each answer saying what follows it; filed in Needs You; drawn for him as a card before it was built | | `launcher/LetterPile.qml`, `launcher/Letter.qml`, `launcher/Letters.js` |
| Super+N's pile | the things that need Joel now in the order Super+N opens them: what waits on his answer, then what only he can do, then what is only to read | | `Letters.js`'s `pile`, `LetterPile.qml`'s `things` |
| margin's cat | the small cat sitting in the gap above the column Joel is in, which says nothing | | `modules/margin-cat`, `MarginCat.qml`, `MarginCatScreen.qml` |
| margin's puppy | a second small animal in the gap beside the cat, which visits her at play, brings her letters in its mailbag and sits by them | | `MarginCatPuppy.js`, `MarginCatPosts.js`, `animals.nix`'s `puppySitting`, `puppyTrottingA` and `puppyWaiting` |
| puppy on duty | the margin's puppy for as long as a letter lies by the cat: come with its mailbag, sat beside the pile, and gone after her when she leaves, its visit at play waiting | | `MarginSays.letters`, `MarginCatLedge.qml` |
| letter held out | the letter the puppy on duty sits up holding in its jaws while somebody waits on Joel's answer to it, until he answers or sends it off, or on him in a meeting begun that he's in with others, where no card says so | | `MarginSays.waited`, the ledge's report's `offers` |
| mailbag | the puppy's bag, worn as it comes and goes and lying past the pile while it stays, which every letter comes out of and goes back into | | `MarginCatMail.js`, `MarginCatLetters.js`'s `BAG` |
| pile | the letters on the cat's ledge, fanned: the top one whole and nearest her, a sliver of each under it showing away from her | | `MarginCatLetters.js`'s `places` |
| cat's ledge | the stretch of her window's top edge beside the cat's seat where her pile lies, the mailbag past it and the puppy on duty past that | | `MarginCatLedge.qml`, `MarginCatLetters.js`'s `laid` |
| meter | a level shown while it changes, such as the volume | overlay | `Meter.qml` |
| copy sign | one line in a meter's frame, a frame above where a meter stands, shown for four seconds as a session copies to the clipboard through its node: the session's name and how many bytes, never the text; dropped, never held, while Joel is marked away, the screen is locked, a call is heard or the screen is shared | | `CopySign.qml`, `CopySignLine.qml`, `qs ipc call clipboard copied` |
| card | the one frame the launcher and the arrival line's notice are drawn in, all it holds the inset from its edge | | `Card.qml` |
| drawer | the card's continuation out of its right side, a plate about the selected row: what it has beyond its one line | | `Drawer.qml`, a row's `drawer` |
| plate | a small page about one thing: its eyebrow, name, facts, preview and description | | |
| eyebrow | a plate's first line, above its name, saying where the thing is and then its kind, never its state | | a drawer's `eyebrow` |
| fact | one label and its value on a plate, such as a network's signal | | a drawer's `facts` |
| preview | a picture or a file's first lines, right under the name on its plate | | a drawer's `preview`, `FileFacts.js` |
| launcher | the window on Super+Space that finds programs, windows, actions and answers | palette, command palette | `Launcher.qml` |
| place | a list the launcher opens, belonging to one context, such as Agents or Network | category, collection | |
| row | one thing in a place | | |
| home | the launcher's first place: Now, Agents, Programs, People, Passwords, Desktop, Machine, Network and Keyboards | | |
| crumbs | where Joel is in the launcher, from home | | |
| Recent | the group of the last things done with what holds it, as in a program, a person or Capture: newest first, each once, never one open or shown already | | `*:recent` |
| field | the line at the top of every place: the find line, or the command line in its place | | |
| back | going up one place, to the row he was on, with h, - or Backspace | | the `out` act |
| action | what a row can do: the same set for every row of its kind | verb | |
| go to | the action moving to something open on the desktop, a window or a tab such as a session's, and nothing else; a row named Go To with where at its side | | |
| show | the action opening a place or a program on one thing in it, such as Show in Bluetooth or Show in Calendar, and the one word for looking at what a row holds | see | |
| open | the action starting something, such as a program or a file | | |
| turn on | the action starting a setting, a radio or a light | | |
| turn off | the action stopping a setting, a radio or a light | | |
| forget | the action taking an item out of its list, such as a notice, a copy or what's waiting | let it go | |
| foot | the status line at the bottom of the launcher: the mode, the glance and what the keys do | | `foot` |
| Now | the launcher's view of what's on and waiting, on Super+O | What's on | `Now.qml` |
| For You | the one place for what needs Joel, with where each came from: Now's first row, weighed, the most pressing first | | `ForYou.js` |
| to-do | what only Joel can do, raised by the session that needs him and listed in For You | Needs You item, waiting on you | `WaitingOnYou.qml` |
| to-do daemon | what finds a to-do done or ready by itself, running its check and hearing its signal | the desktop's daemon | `modules/to-do`, `verdicts.json` |
| check | the command that settles a to-do, which succeeds once it's done, apart from the checks core.nix holds | | `doneWhen.check` |
| look | something a session points Joel at to see, a pull request, a page, a file, a diff or a terminal, kept in For You until he opens or clears it | | `on:waiting:look`, the looks folder |
| asker | who a look comes from, in plain words: what its session writes, else its hypha's name without its id, said in its row's note and its drawer's eyebrow | the quest's title, its id | a look's `asker` |
| ask | what waits on Joel, any row For You holds, as omni's noun lists them; a look with choices is one, its choices at its row's side and first in its step, each answered by one Return once Joel has stepped in, while Return on the row opens it and never answers | | omni's `ask`, a look's `ask` |
| to propose | to offer an answer to an ask for Joel to confirm with his Return, which leaves the ask open where a plain reply, as omni's message new sends, would close it | answer for Joel | `omni ask answer`, mycelium's `send --proposes` |
| if you do nothing | what happens if Joel leaves a look as it is: what its session writes, else that it expires into History at its time where it has one, or goes quiet into History three days after it came | | a look's `ifNothing` |
| to look at | a look For You holds in its row of them, one that neither blocks a session nor is due | | `for-you:kind:look` |
| to try | a landing whose line asks Joel to try something and whose session didn't say it only happened, kept in For You from when what its merge changed runs on the machine, the system for most and the harness his sessions run for a change to the harness, until he opens or clears it, its session withdraws it, or a day from when it landed | | |
| to read | a look that asks nothing of Joel, only to be seen, kept in For You's last row 24 hours and then put in History as expired | | `for-you:kind:read` |
| Lately | what came for Joel that asks nothing of him, one row for each place it came from, among Now's own rows after the moment's; a row stands in For You while one of its own notices is critical, unread and off the screen, so Mail's never does, and stays there until the launcher next opens unless it comes to hold nothing | | |
| What Moved | Now's row, after the location, for each workstream that moved since Joel last looked, one row each named by its hypha: what landed, else that a date moved, else what it took on, and the next date he set for it; it asks nothing of him, so it's never in For You, and leaving the launcher after stepping in counts what it showed as he stepped in looked at | what's new | `on:moved`, the quests daemon's `moved:quests` |
| clipboard | what was copied last, and what was copied before it | | |
| selected text | what Joel has selected in any window, Wayland's primary selection, read only when asked and never kept | | `selection:primary` |
| On the Selection | the place on Super+X: the selected text at its head, and what an agent can do with it as pi-verbs serves them, Ask last | | `OnSelection.qml`, `pi-verbs` |
| timer | a span Joel sets counting down, which rings as a notice when it ends, kept by its daemon so it rings with the launcher closed; Timers is the place holding them | countdown, alarm | `HeldTimers.qml`, the `timers` program |
| stopwatch | the one count up from when Joel starts it, which keeps its laps; it's listed last in Timers | | `HeldTimers.qml`, the `timers` program |
| lap | one stretch of the stopwatch, from its start or the lap before to when Joel marks it | | `Timers.qml` |
| pause | a timer or the stopwatch held where it is, until Joel resumes it, apart from a session's pause | | the `timers` program's `pause` |
| capture | taking a screenshot or a recording of the screen, or a photo or a video with the camera, and the place holding them | | |
| screenshot | a picture Joel takes of the screen | screen shot | |
| recording | a video Joel takes of the screen, of all of it, a window or a region | | |
| photo | a picture Joel takes with the camera | | |
| screenshot text | the words in a screenshot, read on the machine as it's taken, so it's found by them and they can be copied | OCR | `screen-text` |
| location | where the laptop is, its town and the zone it keeps, Now's row and the one place the weather and everything that depends on it read it from | | `Location.qml`, the `location` daemon's `here:laptop` (built from `whereabouts/`) |
| time server | a clock elsewhere that the machine sets its own time by, over the network, listed in Time's Servers | | chrony's sources, its `server` mode |
| time peer | a time server that sets its time by the machine's too, each keeping the other right | | chrony's `peer` mode |
| reference clock | a clock wired to the machine that it sets its time by, such as a GPS receiver | | chrony's `refclock` |
| here | where the weather is when no town is typed: the location, else the town set, else the clock's time zone's city | | the weather provider's `place` |
| conditions | what the weather is like this moment where it's asked for: its sky and every figure of it | | Open-Meteo's `current` |
| local time | the clock and weekday where the weather is asked for, when that isn't here | | the forecast's `current.time` |

## Machine

The computer and its parts, its screens, its power and its sleep. A screen's
brightness, scale and rotation can be set. A Bluetooth device is
paired, connected, disconnected and forgotten in Bluetooth, and used in its
kind's place, such as a headset's volume in Sound; a setting can be set,
raised and lowered; the machine can sleep, lock, log out, reboot and power
off.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| machine | one computer | host, computer | `nixosConfigurations.laptop`; `hostName`, which NixOS requires |
| firmware | the program in a chip that runs it: the machine's, which starts it and keeps its settings, or a device's, such as a keyboard's or a sound card's | BIOS, UEFI | |
| revive | sending a Mac that won't start Apple's firmware again from another machine over USB-C, keeping its files; a restore does the same and erases it | DFU restore | `idevicerestore`, without and with `--erase` |
| processor | what runs every program | CPU | |
| core | one of the processor's parts that each run a program's work at once, beside the others | | Linux's `cpu{n}` |
| performance core | a core built to run one program's work as fast as it can | P-core | Linux's `cpu_core` |
| efficient core | a core built to do more work for its power than a performance core, at a lower clock speed | E-core | Linux's `cpu_atom` |
| clock speed | how many cycles a second the processor runs at now, which it raises and lowers with its work | | `scaling_cur_freq` |
| cache | memory inside the processor holding what it used last, nearer to it than the machine's memory, in levels one to three | | `L{level}` caches |
| model | a device's maker's name for what it is, such as a processor's, a disk's, a battery's or a keyboard's | | |
| version | which release of Linux or of a device's firmware is in it, or which Bluetooth or TLS a link speaks, as its makers number them | | fwupd's `version` |
| Linux name | the name Linux gives a part of the machine, such as a sensor's chip or a battery | kernel name | hwmon's `name`, power_supply's name |
| graphics | the processor's part that draws what the screens show | | the GPU, Xe |
| NPU | the processor's part that runs models on the machine | | the `intel_vpu` driver |
| media engine | the processor's part that encodes and decodes video | | |
| display engine | the processor's part that sends each screen its picture | | |
| screen | a monitor, built in or plugged in | display, monitor | niri's outputs |
| screen mode | a size and refresh rate a screen can run at: the one it runs at now, and the ones it offers | | niri's `modes` |
| colour depth | how many bits a screen gives each of its red, green and blue | | the EDID's bit depth |
| colours | the range of colour a screen can show, said against sRGB's, apart from the theme's colour | | the EDID's gamut |
| white point | the white a screen's panel gives of itself, in kelvin and where it sits, apart from warmth, the white the desktop sets it to | | the EDID's white |
| primaries | where a screen's red, green and blue sit, the corners of its colours | | the EDID's primaries |
| brightness | how bright a screen is, which follows the room's light, or how bright the desk light shines | | the `backlight` program; Litra's `brightness` |
| warmth | how warm a light's white is, in kelvin: a screen's, which follows the room's light or the night light, or the desk light's, apart from a panel's white point | | the `backlight` program's colour temperature |
| night light | a screen warmed to a set white from sunset to sunrise, wherever the machine is, whatever the room's light | | the `backlight` program's night |
| chipset | the chip beside the processor that reaches the disk, USB and the rest | | the PCH |
| power controller | the processor's part that sets its power and clocks | | |
| held back | the processor kept below the speed it asked for, by a power or heat limit, and for how long, apart from what an update or a sleep is blocked by | | `HeldBack` |
| blocked by | what stops an act now: a device's firmware update, such as low power or the lid shut, or the machine's deepest sleep | | fwupd's `problems`, the sleep's blocking device |
| security level | how fwupd rates the machine's firmware's defences, from 0 to 5, a ! when something running lowers it | | fwupd's HSI |
| read | one figure a sensor gave at a moment, of those a spark draws, as heat's Last Reads are, apart from the disk's Data Read | | `Seen.js`'s samples |
| throttled | the processor slowing itself to cool down, counted each time | | the kernel's `throttle_count` |
| kept from resting | a part keeping the processor out of its deepest rest while the machine idles, and for how long | | the telemetry's `kept` |
| memory | what programs run in while the machine is on | RAM | |
| swap | memory set aside out of the way, compressed first, then in the swap file | swapfile | zswap |
| memory pressure | how long programs are waiting for memory | | PSI |
| memory standstill | how much of the busy processors' time stood still because every program on them was waiting for memory | | PSI's `full` |
| stall | a run of seconds in which Joel's apps waited for memory at all, however briefly, kept with what moved beside it: the kinds of wait the kernel counted in it and in the seconds before, the app that waited, though its run ended or started again inside the stall, and the programs whose memory grew, the machine's told from the account's | | the collector's `memory stalls in app.slice` |
| processor pressure | how long programs are waiting for the processor | | PSI's `cpu` |
| disk pressure | how long programs are waiting for the disk, not how full it is | | PSI's `io` |
| lag | how long the desktop takes to answer a key or a click, and what made it wait | slow, jank, stutter | `lag-watch` |
| trace | one thing a program did, followed through its steps, each a span with a start and an end | | OpenTelemetry's traces |
| collector | the program keeping the machine's traces, to read any moment back | observability backend | `collector` |
| last seconds | what the machine did each second of a boot's last ten minutes, kept on the disk for after a reset | | `last-seconds` |
| recorder | the program writing a boot's last seconds, from its start until it powers off | | `last-seconds-keep` |
| ring | a file of a fixed size whose newest entry is written over its oldest, as each boot's last seconds are kept | | last-seconds' `ring` |
| cargo's builds | the filesystem of cargo's own, an image on the system's disk, where every account's builds keep their intermediates | build scratch | `cargo-builds.service`, `jitsusama.cargo.builds` |
| compile cache | sccache's store of compiled crates, keyed by their inputs, which every worktree's cargo build reads before compiling one | build cache | `sccache`, `~/.cache/sccache` |
| job | work Joel or an agent starts, run below the desktop so it gives way to it | | `jobs.slice` |
| kind of work | what a job is, which says how much the machine favours it: what Joel waits on at a terminal, timed work or agents' work | job class | the slices `jobs-awaited`, `jobs-timed` and `jobs-work` |
| piece of work | one unit held to a page cache of its own: of agents' work, a quest's slice, whole, or a scope or a service in no quest's; of the background slice, each unit | | jobs-sorter's `cache.rs`, `jitsusama.slices.workCache`, `jitsusama.slices.backgroundCache` |
| shared work | a job other sessions wait on, such as a push holding one of a repository's walk slots, run beside jobs and ahead of it on the processor | | `shared.slice`, `SHARED_SLICE` |
| backlog | the requests waiting on a disk at once, on average and at most, apart from the machine's queue | | the disk's queue depth |
| speed | how fast a disk reads and writes now, in data and in requests a second, as the network's speed is for the connection | | the disk's `stat` |
| queue | heavy work, such as builds and VM tests, waiting its turn on the machine | machine queue | |
| warm | of an offload builder for VM tests, holding what they need, having built it as it stood; a fresh one is cold | primed | `there::warm`, `--warm` |
| offload builder | a builder elsewhere lent to the machine while its queue has builds one could take, and given back once idle | remote builder | `nix-offload` |
| gate | a commit's changed checks run on a machine that keeps the pass a merge reads; a Mac, with no way to the builders, asks another machine for one through mycelium | gate run | `nix-offload ask`, `nix-offload answer` |
| key gate | the places whose processes the TPM agent holding Joel's keys refuses, the agents' slices among them, read again at each connection; the agent's config and journal call it its gate, which never means a gate run there | | `modules/ssh-tpm-agent/gate.conf`, `SSH_TPM_AGENT_GATE` |
| slice | a share of the machine's processor, memory and disk that a group of programs runs in | | a systemd `.slice` |
| agents' slice | the slice agents' sessions run in, beside Joel's programs rather than among them | | `agents.slice`; what it takes is a machine record's `agents_slice` |
| power profile | how hard the processor and firmware run: performance, balanced or power saver | thermal mode, platform profile | power-profiles-daemon |
| chosen | of a setting's choices, the one it's at, whoever picked it: Joel, the charger or a profile | | |
| in use | held by a program, as a camera Chrome has open or a microphone in a call | | |
| charger | the power cable, and what it's plugged into | mains | AC |
| rest on battery | of a timed unit that isn't the person's own, starting no run while the machine is off the charger, or none until it has rested the longest it names | | `jitsusama.rests-on-battery.units`, `ConditionACPower` |
| Keep Awake | the setting that keeps the machine from sleeping or locking while it's on | Caffeinate | |
| sleep | the machine paused with its memory kept, until it wakes | suspend | `systemctl suspend`, s2idle |
| wake | coming back from sleep, as the machine does, from a park, as a session does, or from standby, as a television does when net wakes it | | `home devices NAME wake` |
| idle | of the machine, every session left untouched past the screens going off, and nothing holding it awake | inactive | logind's `IdleHint` |
| idle sleep | the sleep a laptop falls into left idle on battery, never on the charger | autosuspend | `idle-sleep`, logind's `IdleAction` |
| hibernate | the machine off with its memory written to the swap file, until it starts again from it | | `systemctl hibernate` |
| log out | ending the desktop, back to the greeter | sign out | `session:` |
| reboot | starting the machine again | restart | |
| power off | turning the machine off | shut down | |
| lid | the laptop's lid, whose closing puts it to sleep away from a desk | | `lid-docked`, `lid-hinge` |
| hinge | the lid's angle from the keyboard, as a sensor in the laptop reads it | | IIO's `hinge` |
| docked | the laptop at a desk with a monitor plugged in, kept awake with its lid shut | on a dock, at a desk | |
| Bluetooth | the radio that reaches headphones, keyboards and mice, and the place listing every device it reaches, to pair and connect | | BlueZ |
| Nearby | the Bluetooth devices heard but not paired | | |
| Sound | the place holding what the machine plays through and hears with, built in or plugged in, and what each program plays and records | | `Sound.qml`, PipeWire |
| volume | how loud a device or a program plays, as a share of its full level | | |
| recording | programs taking sound from a microphone now, apart from the screen's recording | | PipeWire's capture streams |
| microphone | what the machine hears with: built in, a headset's or plugged in, chosen in Sound | | |
| hardware | a device's own chips and what they carry, as the kernel reports them: its card, its USB ID and its resolution | | ALSA's and USB's properties |
| card | the chip a sound device plays through or hears with, as the kernel lists it | | ALSA's card |
| connection | how a device is joined to the machine: USB and how fast it runs, or Bluetooth, apart from the network's connection | | the device's bus |
| profile | what a headset carries now: music one way, or both ways for a call | | Bluetooth's A2DP and HFP |
| level | how loud a sound device plays or hears at this moment, as its meter draws it, apart from its volume | | `sound:level` |
| channel | one of the separate signals a sound device carries at once, such as left and right | | `sound:channels` |
| graph | how the machine's sound joins each device to each program playing or recording, where a device's Graph ID says which it is and its Graph Format the audio it moves | | PipeWire's graph, its node id |
| format | how a device lays out the sound or picture it carries: a stream's rate and sample type, or a camera's encoding, such as MJPEG | | PipeWire's format, V4L2's pixel formats |
| stream | what one program plays through a sound device or records from one, each with a panel of its own in Sound | | a PipeWire stream node |
| role | what a stream is for, as its program says: music, a film, a call and the like | | PipeWire's `media.role` |
| process ID | the number Linux gives a running program, which says whose a stream is | | `application.process.id` |
| client ID | the number the machine's sound gives a program joined to it, one however many streams it plays | | PipeWire's `client.id` |
| camera board | the part in the lid holding the built-in camera, which Dell fits in more than one kind | camera module | `jitsusama.dellXps14.cameraBoard` |
| image processor | the part turning the built-in camera's raw picture into an image | ISP, IPU | |
| IR camera | the infrared camera beside the built-in camera, for signing in by face | | `ir-camera`, Howdy |
| desk light | the light on the screen, lit while a camera is in use | | Litra |
| console | the text screen the machine starts on, and the ones past Ctrl+Alt+F2 | | kmscon |
| splash | the picture shown while the machine starts and stops | boot screen | Plymouth |
| device check | the program that tells Joel a device stopped working | | `device-check`, smartd |
| VM | a computer run as a program on this one | virtual machine | libvirt, QEMU |
| Linux builder | a VM on a Mac that builds what Linux machines run, so the Mac's work builds there | | `darwinModules.linux-builder`, `darwin.linux-builder-vz` |
| container | a program run apart from the machine, with its own files | | Podman |
| update | the machine switched to its repository's main, signed, by root's own choosing when asked | upgrade, self-update | `update-to-main` |
| hypha backup | the agents' hyphae pushed to a repository of their own each hour, by core's quest-backup module where an account names a remote; `system status` says it worth a look once nothing has backed up for over 2 hours, or when its time file gives no time it can count from, and bad from 7 whole hours | quest backup | `quest-backup`, its time file `landed` |

## Network

How the machine reaches out: Wi-Fi, Ethernet, a VPN and tethering, and the
home network it reaches out through at home. A network can be connected,
signed in to and forgotten; Wi-Fi's radio can be turned off.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| connection | the network link out of the machine | line, uplink | |
| speed | how fast the connection, or a device on the home network, carries data now, each way | network speed, connection speed, bandwidth | `traffic` |
| in | of data at this machine's own links, coming to it, as its traffic and a link's speed count it; the internet's speed says down | | `traffic:in`, `wifi:in` |
| out | of data at this machine's own links, leaving it, as its traffic and a link's speed count it; the internet's speed says up | | `traffic:out`, `wifi:out` |
| down | of the internet's speed, what it carries to the home network, as a speed test measures it; this machine's links say in | | `eero:internet:down` |
| up | of the internet's speed, what it carries out of the home network, as a speed test measures it; this machine's links say out | | `eero:internet:up` |
| address | an address on a network: one the machine has, or the one a node, a device, a server or another machine is reached at | network address, IP | `networks` |
| hardware address | the fixed address a network card or radio carries from where it was made, apart from the addresses a network gives it | | MAC addresses, a BSSID |
| lease | an address a network's server lends for a while, to the machine or to the gateway node, with the name servers and domain that come with it | | DHCP, `leases` |
| subnet | the run of addresses one of the home network's networks hands out, the main one or the guest one, as its address and prefix | | `subnets_config`, `Subnet` |
| reserved address | an address the home network keeps for one device, so it has the same one each time it joins | static IP | `reservations`, `Reservation` |
| neighbour | what a cable's other end says it is, such as a switch, and the port of it the machine is plugged into | | LLDP, `neighbours` |
| Wi-Fi | the network without a cable | WLAN, wireless | `wifid`, `wifi` |
| Ethernet | the network through a cable | wired | |
| tethering | reaching out through a phone's connection, over its cable | | |
| sign-in page | the page a network shows before it lets the machine out, as a hotel's does | captive portal, network sign-in page | `wifid-sign-in` |
| VPN | a private link to another network, carried through this one | tunnel | `jitsusama.shaper.vpns` |
| tunnel mode | how WARP carries the machine's traffic, as warp-cli names it: all of it through WARP, DNS alone, or as a proxy | | warp-cli's `mode`, `warp:settings:mode` |
| WARP | the VPN warp-cli runs, which carries the work network | | `warp`, `warp-cli` |
| work network | the place in Network saying how the machine's link to work stands, through WARP | | `warp` |
| firewall | what keeps others' connections out | | nftables |
| shaper | the program that keeps the network's queue on the machine, sorted by slice, so a call stays quick | | `shaper`, CAKE |
| house | of the shaper, another machine on the same connection out, which says each second what it sends up; this machine keeps the most the two may send between them, and holds its own upload under what the other leaves of it | | `jitsusama.shaper.networks.<router>.house`, `house.rs` |
| download line | of the shaper, what a network's connection carries down, as declared, or what one of this machine's links reaches it at, under which a call's download is held | | `jitsusama.shaper.networks.<router>.down`, `links.<link>.down`, `networks::Line`, `networks::line_of` |
| home network | the network at home, the eero's, its nodes and the devices on them, and its place in the launcher | eero network, mesh network | `eero` |
| node | one eero of the home network | satellite, extender | `eeros` |
| gateway node | the node the internet comes in through | base station, primary node | `gateway` |
| backhaul | how a node reaches the node before it, over Ethernet or Wi-Fi | mesh link, backbone | |
| device | one box on the home network, whatever it does, listed once with each role it plays | station | `clients`, net's `devices` |
| role | what a device does on the home network: modem, router, access point, switch, receiver, printer, television, thermostat, game console or client, one box playing several, as one eero is a router and an access point | | net's `roles` |
| modem | the device that turns the internet provider's cable into Ethernet, with its channels and event log | cable modem | net's `modem` |
| router | the device that hands out the home network's addresses and carries its traffic out to the internet | | |
| access point | the device whose radios devices join over Wi-Fi; each node is one | AP | `access-point` |
| switch | the device that joins cables to the home network, port by port | | net's `switch` |
| receiver | a device that plays what's sent to it over the home network into speakers, as an AV receiver does, with its volume and what it's playing | stereo, AV receiver | net's `receiver` |
| printer | a device that prints what's sent to it over the home network, with its ink and what it's doing | | net's `printer` |
| television | a device that shows what it's sent on a screen of its own, with whether it's on or in standby | TV, smart TV | net's `television` |
| thermostat | a device that keeps the house's heat and cooling, paired with this machine, with the temperature, humidity, what it's doing and what it's set to | | net's `thermostat` |
| game console | a device that plays games, as a Switch or a Steam Deck does; when off the home network, how long since it was last on | gaming device | net's `game-console`, `offline` |
| client | a device that only joins the home network, as a laptop or a phone does | | `client` |
| port | a socket on a device that a cable plugs into, with its link and speed | | net's `ports` |
| link | of the home network, a cable or a radio joining two devices, port to port or radio to radio; the home network's map is drawn from them | | net's `links` |
| source | of the home network, a vendor's way of saying what its devices are: eero's record, the modem's status pages, the switch's web page; all it says is kept as its detail | | net's `sources`, `detail` |
| internet | the home network's way out, through its gateway node, with its speed each way as last measured | WAN, ISP connection | net's `internet` |
| internet provider | who carries the internet to the home network, as eero names it | carrier | `isp` |
| path | a device's way to the internet: the devices its traffic crosses, in order, up to the modem | | net's `path` |
| room | how much a link or the internet can still carry: a cable's speed, or a radio link's less the time its radio is busy | | net's `room_mbps` |
| chokepoint | the hop on a path with least room, one each way | bottleneck | net's `down`, `up` |
| concern | something on the home network worth a look, worked out from its figures: a busy radio, a weak signal, a slow cable, a modem channel losing data, a device using most of the internet one way, or the internet as a chokepoint; or, on its reader's word, a switch whose pages it heard unanswered for an hour at home | | net's `concerns` |
| outage | a time the internet was down | downtime | |
| update | the home network's firmware installing itself, at the hour it's set to, apart from the machine's update | | the eero's `update_hour` |
| radio | a Wi-Fi or Bluetooth transmitter on one band: the machine's card's or adapter's, or one of a node's | | `bluetooth:powered` |
| band | the frequencies a radio uses: 2.4, 5 or 6 GHz | frequency band | |
| channel | the slice of a band a radio uses, with its width, such as Wi-Fi's or the ones Bluetooth hops between | | `bluetooth:channels` |
| stream | one of the signals a Wi-Fi link carries side by side at once, each adding to its speed | | `wifi:streams`, MIMO's spatial streams |
| signal | how strongly one radio hears another, in dBm | RSSI, signal strength | |
| rate | how fast a radio link can carry data each way as it's set now, and how it's made: MCS, streams, width and guard interval | link speed, PHY rate, bitrate | `rate_bps` |
| speed test | eero measuring the most the internet carries each way, from the gateway node | speedtest | `speedtest` |
| traffic | how much data the machine's link, the home network, a node, a profile or a device moved | data usage | `usage`, `data_usage`, `wifi:carried` |
| tally | the firewall's count of the machine's traffic by kind, each way: TCP, UDP, ICMP, other and forwarded, adding up to all a link carries, with what went through a VPN beside them | | `tally`, `/run/tally/counters.json` |
| slice tally | the firewall's count of what each slice's programs sent and received, and each scope's or unit's in a slice, by the control group of each packet's socket: on a link that leaves the machine and, apart, here, on one that never does | | `slice-tally`, `/run/slice-tally/counters.json` |
| read | one figure taken of a link at a moment, of those a spark draws, as WARP's Reads count and the internet's Last Read says when, apart from mail read | | `WarpSeen.js`'s samples |
| profile | a group of devices eero lets through or holds off together | | `profiles` |
| light | a node's status light, on or off and how bright | | eero's `led_on`, `led_brightness` |
| mode | how the gateway node gets its address: lent by the internet provider's server, set by hand, or through a sign-in | | eero's `lease.mode` |

## Disk

The disk, its filesystems, and the guard that keeps them from filling, whose
place is inside Machine. A filesystem can say what's filling it, be cleared
now, and keep or stop keeping a folder.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| disk | the machine's storage | drive, SSD, storage | NVMe; `jitsusama.disk`, from disko |
| spare | the share of a disk's reserve blocks left, which it puts in place of worn ones | | SMART's `avail_spare` |
| boot partition | the disk's small first part, which the firmware starts from | ESP | `/boot` |
| filesystem | how a disk's room is kept as files | | Btrfs, a subvolume |
| snapshot | a filesystem's copy kept from a moment, which the guard may clear | | a Btrfs snapshot |
| disk guard | the program that keeps each filesystem from filling: one for the machine, one for the account | | `disk-guard system`, `disk-guard user` |
| freeze | the disk guard stopping a program that fills a filesystem, until there's room | frozen | `SIGSTOP` |
| thaw | letting a frozen program carry on | | `disk-guard thaw` |
| ease | the account's disk guard looking every fifteen seconds where it looks every five, while every filesystem it watches is far from its first band | back off, slow down | `stepping::Eases` |
| filling | the disk guard's first band, under a quarter free, when it starts taking room back | pressure | `filling` |
| nearly full | the disk guard's second band, under a tenth free, when it takes more | urgent | `nearly-full`, a config's `nearly_full` |
| critically full | the disk guard's last band, under 4% free, when it may freeze what fills the disk | critical | `critically-full`, a config's `critically_full` |
| forecast | how long a filesystem has until it's full, at the rate it's filling, or while above Nix's floor until it reaches that | | |
| held rate | the least a filesystem's rate of filling has been at any reading of the last fifteen minutes, by which the disk guard judges whether a profile's generations under a week old go | | `Fill::sustained`, `decide::judged` |
| Nix's floor | the free space Nix keeps on its store's filesystem by collecting its own garbage | | Nix's `min-free`, a status's `nix_floor` and `floor_at` |
| holder | a folder the disk guard names as taking a filesystem's room, with whose it is | | `holders` |
| store's holder | a kind of root that keeps paths in the Nix store from a collection, as a machine declares it, with who makes it and what for; never a holder alone, which is a folder | | `account.store.holders`, an account's `store`, a walk of step `store` |
| disk's account | where a filesystem's room is, as the disk guard says it: its size and free room as read from the disk at the ask, and what each class holds, what keeps the store and what it's held to from what both guards kept; said in full wherever a person's account on a machine could be meant | | `disk-guard account`; a record of kind `disk-account`, keyed `disk-account:<mount>`, which the `disk-account` daemon serves |
| class | a named share of a disk's account, counted by what only it holds and what it shares: a kind of folder a machine declares, with who makes it and what for, or one of the two the disk guard names itself, swap files and what is in no class | | `account.classes`; `classes` in what `disk-guard account` answers |
| part of a disk | which share of a machine's disk a class says it is, by one word its machine declares, so a reader that knows none of the machine's paths sums the classes by it; Omnipotus's part is another thing | | a class's `part`, `account.json` |
| ledger | the disk guard's record of what held each filesystem over two days, so a holder says how much it grew | history | `ledger.json`, a holder's `grew` |
| keep | Joel telling the disk guard never to clear a folder, with his reason | pin, protect, exclude | `disk-guard keeps` |
| clear | the disk guard removing builds, caches and waste it may, as a band allows or at once when Joel asks | purge, wipe | `disk-guard clear` |
| footprint | what files take on a filesystem, which compressed can be far less than their size | | `disk-guard footprint`, `Request::Footprint` |

## Keyboards

The keyboards plugged in, their keys, layers and light. A keyboard can switch
layer, lock a layer on and release it, and set its light; its keys and
shortcuts are listed inside it.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| keyboard | one keyboard, built in or plugged in | | |
| key | one key on a keyboard | | |
| layer | what a keyboard's keys do, one set of several, which a key switches between | Keys and layers | the ErgoDox's layers, `Layer.qml` |
| map | the keyboard's layout, shown on screen | | `KeyboardMap.qml` |
| release | letting go of a layer locked on, back to the one beneath | | |
| light | the keyboard's own light | backlight | |
| chord | the keys pressed to reach something, drawn key by key, such as Super + O or Ctrl + W l | | |
| shortcut | a chord and the one thing it does, as Shortcuts lists them | binding, bind | niri's `binds` |
| key language | the one set of keys every surface of ours speaks, Vim's as Joel's Neovim has it | | `modules/keys/language.toml` |
| act | one thing the key language's keys do, named once, as down or close | | `acts.<name>` |
| surface | a program of ours keys act on, of one or more kinds: field, list, page or player | | `jitsusama.surfaces` |
| mode | what keys do at a moment, each with one purpose: normal, the find line, the command line, insert, visual or an operator waiting | | `modes` |
| normal | the mode standing on a thing and acting on it, where nothing types | | |
| find line | the / line that narrows a list as it's typed | | the `find` mode |
| search | a page's /, moving to a match and hiding nothing | | |
| command line | the : line, where a command is named | | the `command` mode |
| menu | what the command line lists: every command the cursor row, the selection or the surface takes | | |
| insert | the mode writing a prompt's words | | |
| prompt | a line of words written to be handed over: a reply, a new name, a save name | | the `prompt` kind |
| secret | a one-line password, with no modes | | the `secret` kind |
| cursor row | the one row normal stands on | | |
| visual | the mode choosing several things | | |
| selection | what visual has chosen | | |
| gathered | files collected across folders for one answer: Neovim's with :arga, or the file chooser's marked | | the arglist, the file chooser's `marked` |
| done | a notice forgotten, marked read first where its sender offers it | | |
| leader | Space, starting a sequence of keys in normal and visual | | `mapleader` |
| mark | a place kept under a letter, set with m and gone back to with ' | | |

## Security

What proves it's Joel or his agents, keeps his passwords, keeps the disk
sealed, and installs or recovers a machine from a stick. Its one launcher
place is Passwords; each of its other things shows where it's used. An
entry can be copied from, opened at its site and filled in.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| TPM | the chip that keeps the machine's keys and seals its disk | security chip | |
| firmware password | the password that keeps the firmware's settings shut | BIOS password | |
| login key | the SSH key that signs Joel in to other machines, kept in the TPM | everyday SSH key | `id_ecdsa.tpm`, ssh-tpm-agent |
| spare | the login key's copy on the YubiKey, for when the TPM can't be used | | `<account>@yubikey` |
| Joel's key | the key that signs Joel's own commits | Joel's signing key | `joel-signing`, `joelKey` |
| agents' key | the key that signs agents' commits | agents' signing key, agent's key | `agent-signing`, `agentKey` |
| passkey | a key the TPM holds for signing in to websites | FIDO security key | `linux-id` |
| keyring | where passwords programs keep are held, opened at sign-in | | gnome-keyring |
| Passwords | the place holding Joel's entries from every password manager | | |
| password manager | a program keeping Joel's entries, such as 1Password, each one an option | | |
| entry | one thing a password manager keeps, called by its kind: a login, a card, a note, an identity or a key | | 1Password's items |
| favourite | an entry Joel starred in his password manager, apart from People's favourite | | 1Password's favourites |
| detail | one part of an entry, as its username, its password or its one-time code | | 1Password's fields |
| one-time code | the code an entry gives for signing in, new every half-minute | OTP, TOTP | |
| hidden | of a part of an entry, shown only when asked, as a password is | concealed | 1Password's `CONCEALED` |
| audit | every entry's password checked for reuse and breaches, only when Joel asks, as Check Every Password does | | the daemon's `audit` |
| greeter | what asks Joel to sign in when the machine starts | | greetd, tuigreet |
| lock screen | what hides the desktop while Joel is away, until he signs in again | | swayidle |
| at the machine | of Joel, having touched a key or the pointer in the last two minutes, or taken as there because the watcher died; what waits for him to be away waits on it, but a followed switch counts him there until the lock screen has the screens too | | `someone-at-the-machine` |
| hand over | of a unit a switch keeps, to take the new system's files by its own reload afterwards, as the shell does once the launcher is idle, so a switch with someone there counts it as restarted | | `handsOver` |
| away mark | the word, away or here, that a harness writes to a file as Joel says he leaves and is back, which the machine's node reads and carries as the machine's own; not the mark that someone is at the machine, which the watcher keeps by his keys | here mark | `here_mark` |
| mark | the file that says someone is at the machine, which everything that asks reads: the watcher keeps it, its unit puts it up for a watcher that died, and it goes with the session | | `$XDG_RUNTIME_DIR/someone-at-the-machine` |
| watcher | the one program that hears Joel's keys and touches, to keep the mark and to lock the screen as he steps away | | `swayidle-away` |
| stick | the USB stick the guide writes for one machine, to install or reinstall it | reinstall stick | |
| repair stick | a stick written for no machine, to repair any | | |
| writer | the machine writing a stick for another, which the guide shows beside the machine it's for | | `guide host` |

## The Library

The words core.nix is built from. Never a launcher place.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| core | core.nix, the library every machine is built from, and the commit of it a machine runs | | the `core` input |
| machine repository | a repository of machines built on core.nix, adding its own modules | | any flake with core.nix as an input |
| module | one program or subsystem, configured | | `modules/bat/` becomes `homeModules.bat` |
| kernel module | a part of the kernel loaded on its own, always written whole | | `boot.kernelModules` |
| role | what a machine is for | | `roles/workstation/` becomes `nixosModules.workstation` |
| hardware | one machine model, and what it needs | | `nixosModules.dell-xps-14-da14260` |
| identity | who Joel is on a machine | | `jitsusama.identity.email` |
| age key | the file that opens what was sealed to it with age | age identity | |
| theme | the look every program Joel sees shares | | `jitsusama.theme` |
| terminal kit | the library every Rust command builds on for its shared flags, ink, layout, help, errors and exit codes | | `modules/terminal-kit/` |
| subject hubs | the library cadence and pain-points read the mycelium's hubs through, each a subject's cells, and keep each need they put to one | | `modules/subject-hubs/` |
| crate reach | which of core's Rust crates read which, by their manifests' paths, so merge-net and a gate's replay judge alike what main moved beside a change | | `modules/crate-reach/` |
| crate source | the files one of core's Rust crates is built from, cut from `modules/` so each crate it reads by path lies where its manifest says, or from the crate's own folder where it reads none, said once for every crate's package | | `modules/crate-source/` |
| colour | what a colour means in the theme, such as the accent, apart from a screen's colours | colour role | `jitsusama.theme.colours`, a theme file's `[colours]` |
| face | one of the theme's typefaces, named by its kind: mono, sans, serif or script | typeface | `jitsusama.theme.font` |
| serif face | the theme's serif: italic, the desktop's voice, what the launcher says to Joel; upright, the words to read beside a mono name | voice face | `jitsusama.theme.font.serif`, `Theme.serif` |
| serif text | the serif face upright at large, cut into a font of its own, for a program that can't set a variable font's axes | | `jitsusama.theme.font.serif.text`, `modules/fonts/serif-text.nix` |
| sans face | the theme's sans-serif, only for other people's programs that draw their own interface | proportional face | `jitsusama.theme.font.sans` |
| step | one size on the theme's type scale, by its power of the ratio, such as large | | `jitsusama.theme.type` |
| level | one rank of text on the desktop: its face, step, weight, case and colour together, such as Name or Note | style, text style | `jitsusama.theme.type.levels`, `Theme.level` |
| pitch | how far apart two lines of one thing at a level sit, baseline to baseline | | `jitsusama.theme.type.levels.<level>.pitch`, `Theme.level.<level>.pitch` |
| rung | the space one level of structure sits apart by, wider than the rung inside it, such as items or frames | | `jitsusama.theme.space.rung`, `Theme.space.rung` |
| beat | half the large pitch, which every space between blocks down a surface is a whole number of | | `jitsusama.theme.space.beat`, `Theme.space.beat` |
| script face | Noto, script by script, for the letters the other faces lack, with a cut a script beside the serif and mono faces | | `jitsusama.theme.font.script` |
| account | the account on a machine that home-manager configures | | `home-manager.users.<account>` |

## Checks

How core.nix proves what it promises. A check's name is a sentence saying what
it holds, subject first, with no prefix but `vm-`, which marks a VM test and
nothing else; its description in `check-descriptions/` finishes the
sentence. It may name the program its module is named after, since that
says which module broke.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| check | a check that `nix flake check` builds, one promise held | | `checks.x86_64-linux.<name>` |
| VM test | a check that boots machines in VMs | | a `vm-` name |
| subtest | one of a VM test's pytest tests, named by its function, which can run alone; the driver's log heads its part with its docstring's first line | | `test_` functions in a `*-vm-test.py` |
| example machine | a whole machine built only from core's outputs, as a machine repository would | | `example-nixos`, `example-laptop`, `example-apple-laptop`, `example-darwin` |
| bare machine | the least machine of a class that evaluates, which a check adds one module to, for checks only | | `lib.bareNixosModule`, `lib.bareDarwinModule`, `bareNixos` |
| stand-in | something standing in for a real program or device in a check | fake | |
| pace | how many times longer than at idle a test's wait or timed step may take on a machine this busy: its ready tasks per processor, from one up to a most | load factor | `vm_helpers.pace`, `test_pace::Timed` |
| shot | a picture a VM test takes of one state of the screen | photograph | `screendump`, `shots-changed` |
| decision record | a document saying why the design is what it is | ADR | `docs/decisions/` |

## Trials

Comparing models, efforts and standing instructions on real work, so that
which to use is settled by a count rather than a feeling. Never a launcher
place: its command is `trial`, its guide `modules/trial/README.md`, and the
`trial` skill says how to design one that isn't fooled.

| Word | Means | Not | In code |
| ---- | ----- | --- | ------- |
| trial | one comparison, declared in a folder of plain files: what it asks, its arms, its items and its measures | | `trial.toml`, the `trial` command |
| arm | one way of doing the work that a trial compares: a model at an effort, with whatever it is given besides, or made from another arm's piece | | `arms/<arm>.toml` |
| item | one piece of real material every arm is given, such as a session and a line of the person's, saying where it came from | | `items/<item>/item.toml` |
| scenario | the kind of work an item is, by which items are tabled together | | an item's `scenario` |
| rung | one of several asks of one context, from a line to a report, by which one context's answers are read side by side | | an item's `rung` |
| cut | of an item whose piece no model makes: each arm's is taken from its piece of another item, as a reply's first paragraph, and read as a rung of its own | | an item's `cut_from`, `cut` |
| piece | what an arm made of an item on one repeat, or what was really written at the time | | `records/pieces/` |
| group | arms read side by side; a trial that names its groups lets an arm stand in several, so an arm added later is read in one of its own | | `[groups]`, an arm's `group` |
| next turn | of an arm made from another's piece: its instruction put to the call that wrote the piece, which holds everything that call held | | an arm's `next_turn` |
| repeat | one more piece of an item by the same arm, to see how far an arm differs from itself | | `repeats` |
| measure | one thing read of every piece: counts, a quiz, a panel, truth or tests | | `[[measure]]` |
| maker | who made a model, by which a reader is kept from judging its own maker's piece | | a model's `maker` |
| reader | a model, or the person, reading pieces for a measure, given only what a real reader of them would hold | grader, rater | a measure's `readers` |
| reading | one reader's answer about one piece, or one item's pieces side by side, kept with what it was given | | `records/readings/` |
| panel | a measure in which readers mark and rank an item's pieces blind, under letters, in an order and its mirror | | `kind = "panel"` |
| quiz | a measure of what got across: a reader holding one piece alone answers what the person most needed | | `kind = "quiz"` |
| key | what the person most needed of an item, as questions and answers two models agreed on | rubric | `records/keys/` |
| truth | a measure whose reader holds the item's context, to count a piece's wrong claims, tabled apart from those read cold | | `kind = "truth"` |
| cold | of a reading, made holding only what the real reader would: the person's line and the piece | | a measure's `holds` |
| flip | a reader deciding a pair one way in an order and the other way in its mirror, counted as a tie | | a pair's `flipped` |
| own-maker lift | how much more often a reader puts its own maker's piece first than the other readers do | self-preference | `own_maker_lift` |
| set aside | of a call that failed, was cut off or answered what couldn't be read: kept with why, never counted, made again by the next run | | `records/set-aside/` |
| stale | of a record read from a piece or key since made again: left out of every table, made anew by the next run | | a record's `read` |
| way | how an arm makes its piece: by one call to a model, or by a session | | an arm's `way` |
| session | a whole headless run of an agent in a fresh tree, started by a script of the trial's and stopped at its caps | | `way = "session"` |
| cap | the turns, dollars or minutes a session is stopped at; a capped run is kept, tabled apart and isn't a finished one | | an arm's `[caps]` |
| tests | a measure in which an item's own script runs its hidden tests over the tree a session left | | `kind = "tests"` |
| solved | of a session's run whose tree passes every test it had to make pass and breaks none that passed before | | a tests reading's `solved` |
| habit | a pattern counted over the shell commands a session ran, declared by the trial | | `[measure.habits]` |
| heavy | of a session or a scoring, which waits its turn on the machine and is left unmade while it stays loaded | | `[heavy]` |
| blind set | a few pairs of a trial's pieces laid out under letters for the person to pick from, half drawn evenly and half from pairs the readers split on | | `trial export`, `records/person/` |
| pick | the person's choice between the two pieces of a pair, or neither, by which each model reader is checked | | `trial pick`, `picks.json` |
| good enough | of a piece that meets the least a trial says will do, by one of its measures, so that what such a piece costs can be said | | `[good_enough]` |
| publish | to copy out of a trial only its report and its declaration, refusing a run of words copied from its private material | | `trial publish`, `public` |
| settled | of a lead the items bear out: a panel's by a sign test over items that clears a coin, a share's by intervals that don't meet, and never where the result is thin | | the report's `settled` |
| warm turn | what a piece made by one call would cost as an ordinary turn of a session under way: all it was sent read from the cache, its answer as output | | the report's `usd_warm` |
| adopt | to take records another program laid in a trial's folder as the trial's own, each told what it was read from, asking no model | | `trial adopt` |
| kept trial | a trial held whole in the repository to be run again when a model arrives, its private material outside it | | `modules/trial/kept/` |
| argued | of a rule a trial left, with its reason in the file, which every report prints | waived | a measure's `[argued]` |
| thin | of a result resting on too little to act on, said with why: few items, an interval that takes in an even split, readers split | | a table's `thin` |

## Still to Settle

Words that wait on one choice, and move into a table above once it's made.
Joel chose VM and VPN (2026-10-26). The mycelium's new words wait on the
design of what a cell is (Joel, 2026-11-15: "we need to build the correct
mental model of what cells are, what their identity and purpose are"), and
each keeps to fungal biology or plain words. Delegate and split were
settled by what each does to a cell's identity (Joel, 2026-11-15, of the
page that set it out: "i love this page and what it describes"):

- **What a cell lives on**: host already names a machine, which is its word,
  and a pi host is the harness's process; the choice is whether machine
  stays the word.
- **An audit of a forage**: audit already means Security's record of what
  was done, so judging a forage's outcome and a cell's fitness to its
  purpose may need its own word.
- **basin**: the mycelium map's mark for a pool of borrowed cloud
  machines, drawn as one bowl since none of them is drawn alone. Each is a
  machine cells run on, not a cell (the design page's owner, 2026-11-17),
  so the choice sits beside what a cell lives on: whether basin is the
  word for the pool, or stays in the map's legend alone.
- **knot**: the mycelium map's mark for a network nobody leads, shared by
  cells under two networks or more: a ring with spokes, empty in the
  middle, standing among its cells so they're the bridge between their
  networks. Once no network has a leader (the design page's owner,
  2026-11-17), every network may be drawn this way, so the choice is
  whether knot is the word for a network's mark, or stays in the map's
  legend alone.

[design]: design.md
[one-command]: commands.md#one-command
