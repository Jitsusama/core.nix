# Retries Toward a Worker Machine: One Page

On Joel's words of about 18:01Z Wed 9 Dec: «we need to protect aggainst
thundering herds, make sure reetries are carefully thought through.»
Read from source at mycelium main 4c8972bb and core main 6051b2e3 by the
cell named. Where the code holds a number or a name, it is named beside
it.

## 1. Every Loop That Retries, and What a Try Costs

| Loop | Owner | Dials | Waits before this page | Jitter | Budget | A try costs the far end |
|---|---|---|---|---|---|---|
| Node's link, home to a worker machine | 20JEF4 | a provider's program, one task a way | 2 s doubling to 60 s (600 s if never up); back to 2 s after standing 60 s | none | 4 programs at once, one per node (`Bringing`) | a login, a `mycelium link`, hello, then both ends say all they hold |
| Node's link over SSH (the Mac) | 20JEF4 | ssh | the same | none | NONE | the same |
| A take naming a machine its way in said is stopped (`src/link/aside.rs`) | 20JEF4 | each way the node was given to that machine, once, as its link's own loop above does | no retry while the way in goes on saying stopped: one take dials once, and takes of one machine dial it no more than once in 60 s; the take waits until the way in says stopped again, 25 s at most (where the machine's link was dialled out of a rest within the minute, for that link, 25 s at most and only while a way kept to the machine is not standing aside). A dial that ends any other way is handled as any given way's is: said gone, a way a file names waits to be named afresh; turned away, it waits for the refusal to be withdrawn, or to lapse where the node was given `--refused-again-after`; out of account, an hour or until named afresh; otherwise, and said gone where given by `--via`, it is back on its link's own loop above, 2 s doubling to 60 s (600 s if never up), so a provider that errs for good is dialled at that pace by the node itself. A take inside the 60 s waits for the link only until that minute ends or a way in says stopped again, 25 s at most, or for a link dialled out of a rest as above | none | the 4 above; while it says stopped no clock but the one wait after a node's start (waited again where a rest of its machine's link ends with its word kept; where none was kept, as of a `--via` way, it is dialled at once as that rest ends), and no ask but a take, dials one, and a take the node passes on dials none | a provider's program, which says stopped before it logs in where the machine is; a login and a link where it runs |
| A worker machine's link to a worker machine beside | 20JEF4 (EBA482F1 read it) | plain ssh, the first-sorting name dials | 2 s doubling to 60 s | none | NONE | an sshd child through a public-key login, then a `mycelium link` standing up to 20 s where no node serves yet |
| «My address moved» hurry | 20JEF4 | wakes EVERY waiting way together | at once or 2 s | none | the 4 above | all of the above, together |
| A worker machine's link home | 20JEF4 | nothing: it ends with its connection | none | n/a | n/a | nothing |
| A newer link taking an older one's place (`claimed_as`, `Owed`) | 20JEF4 | nothing: a mark in this machine's own store asks the link that holds the far machine's claim to let it go | no retry: the newer link looks for the claim each 250 ms for 10 s, then is refused as held; the older looks for the ask each 1 s and lets go. A newer link a machine dialled holds the claim with its end unmade for the 5 s at most that it waits for its node to take the machine's asks (`ASKS_TAKEN_WITHIN`), and where it fails there its debt marks the drop. From 12 December 2026 the older lays no mark of a drop where that ask is 5 s old or less as it leaves, half of what the newer waits, so the newer waits yet, and a link holds the claim 1 s after the older let it go, four of the newer's looks; an ask older than that, or a claim no link holds by then, is taken as one whose link is gone, and the older marks its own drop, that 1 s late | none | one claim a machine; one look for a taker a link taken over; the marks of one drop, laid once, by the older link or by a newer one that fails before its end is made | nothing: no frame crosses for it |
| A link the node dials, handed on to a newer one before its way grows old (`src/link/successor.rs`) | 20JEF4 | the link's own way, a second time, while the first link stands | from 12 December 2026, first when the link is 10 h old and a part of 40 min more (`SUCCEEDED_AT`, `SPREAD`), then once no ask of its end is unanswered and no run, lend or session's entries cross it, or 20 min after it fell due whichever is first (`IDLE_WITHIN`). A newer link that can't be dialled, that fails, or that hasn't taken the older over within 6 min of its dial's answer (`STANDS_WITHIN`, a minute past a provider's program's 5 to say hello) is let go, as is a turn something began to cross the older link in the wait for; the older stands unmarked, unless the newer asked for the claim before it failed, which ends the older as a drop marked a second late; the next is dialled after 1 min, each wait twice the last, 10 min at most (`AGAIN_FIRST`, `AGAIN_MOST`), the wait after a turn let go cut short where those 20 min end sooner and the one after it as long as if it had not been; a link that ends meanwhile is back on its link's own loop above | by the way's name alone (`spread`): 0 to 40 min in whole seconds, the same at each link of a way and each start of its node, so links begun in one second move apart | the 4 above: the second dial waits its turn of the node's dials and holds it until the newer link stands or its making ends another way (it is let go, it ends, or the older ends other than as one taken over), or for the 3 s a dial that says nothing holds one (`SILENT_WITHIN`), whichever is first; past those 3 s it stays counted among the 32 dials out (`ALIVE_MOST`) until then, its hello heard or not, which once the older is over as one taken over only a link's own bounds bring; fifty worker machines due together are dialled a second time no faster than the node dials anything, 4 in flight at once | a login, a `mycelium link`, hello, then both ends say all they hold, once a link each ten hours or so; its older link ends as one taken over, with no mark of a drop |
| A link's catch-up saying the lines its machine keeps as its own sessions' (`End::send_messages`), a machine to a machine beside it or to the machine that made it | 20JEF4 (3FF1KI wrote what it leaves) | nothing: frames over a link that stands | none of its own: a line goes once a link, so again each time the link is made again (between two machines about once a minute on 11 December 2026, each machine's new link taking over the other's); and again on a link that stands where its id was forgotten (`FarHas::forget` in `src/link/messages/sent/far_has.rs`): a line sent over a week before, or whose id says no time, at each change a catch-up apart; one so old heard from the far end, back at each change that comes over ten minutes after it was heard, a catch-up apart; the week and the ten minutes are counted on the link's own clock, what the wall clock read as the link began and how long the link has stood, so a wall clock that jumps or is set back while the link stands sends nothing again | none | each line within the link's reach, ten minutes before the far end was last heard and a week at most, and none sent over a week before the catch-up that reads it, by the link's own clock, but one held back; from 11 December 2026 none said under a name that a session of another machine holds and no session here answers to, as the presences held here say (its id while its presence is kept standing, an address while it is and its own word says no end), which one line in the log counts a sending | a frame read, and where it refuses the line as one a session living elsewhere answers to, a line in its log and nothing written back: about 110 in one burst that day, one line nine times in ten minutes; a line that goes again once its id was forgotten is taken as any line new to the far end where that end let it go by its own week: kept, and its readers woken; or, where that end hears a worker and the id says the line was sent over 70 minutes before its link's reach, filed in its day's folder with none of its readers woken, counted in that end's log at its next keep and, where a session the worker holds still answers to the name it was signed with and none elsewhere does, that name told in a finding (`say_filed` and `tell_filed` in `src/link/mod.rs`); or refused, with a line in that end's log, where it refuses any line so said, as one under its own node's name |
| A link sending an answer where its own sender lives, to a machine its end reached as a worker (`Lives::following` in `src/link/usable.rs`, sent by `End::send_messages` in `src/link/messages/sent/catching_up.rs`; from December 2026) | 20JEF4 | nothing: a frame over a link that stands | none of its own: an answer goes once a link, at the first judging that finds a message to the address that signed it would go there, which is as a session there says that name or at the minute's catch-up. One the link held back first and then sent is named in the record it keeps for the link after (`HeldBack::release`), as every line held and then sent is: that link sends it once more, at its first catch-up, where the far end's `Have` doesn't name it, and so each link after, until a `Have` names it or a week from when it was sent. A worker's `Have` names only what is stamped within its own reach, ten minutes before it last heard this machine, so an answer older than that as a link ends crosses again as each link after opens, for that week: a frame read there and kept no second time | none | only an answer (`re`), only by the address that signed it, 64 bytes of it at the most (`MOST_FROM`), and only one a link judges at all: held back within the two hours after it was sent that a node counts a question as waiting (`unanswered::WITHIN_MS`, read by `HeldBack::age` in `src/link/messages/sent/held_back.rs`, where every other line is held an hour, `HELD_FOR`) and on to the turn of the ten minutes after (`ANSWERS_TURN`), so the file the folders keep of what is held from before the hour is written at each ten minutes' turn as it was and not each minute, or within the link's reach as it opens, ten minutes before the far end was last heard and, for a worker never linked, the two hours before its first link, of which that link's first catch-up takes what is sent to peers alone, each by its address or its own group, with any other such line of the hour before and nothing for another group or for nobody (`Aim::owed_from_before` in `src/link/usable.rs`), though the link reaches back to nothing (`HeldBack::kept_for`), reading each line of the two hours from its file, and each it takes again as it is judged and as it goes. No count of its own: as many as the sessions that sign with that address answered in those two hours, each a line the link already held for one of them and weighed among the 4 MiB it keeps of what held lines name (`MOST_KEPT_OF_HELD`); one that comes once the link keeps that much, or that names more than a link keeps of one, is kept with nothing of it (`HeldBy::Whole`), read from its file with each minute and set aside by the hour as any line, so it follows only within that hour; one whose question this machine doesn't hold is looked for once a minute for as long as it is held, a file opened and not found; and as a link opens, as many as they answered since its reach, a week of them at the most for a worker long unheard, each read from its file as every line a catch-up judges is. Over all the machines a node reached as workers an answer goes only to those where its signer's address lives: one for a session's own, and for a quest's each whose lane is kept with it, which a second lane's is not while the first holds it, or, while no presence names it, each whose session says it; and to none of them while a session on a machine other than the worker's holds that address as a name is held against a worker's word (`Known::held_elsewhere`), one that stands on this machine or on one this node hasn't seen out of reach ten minutes, the row a carried session left among them, nor while a reading of presence came up short | a frame read and a line kept, where it is new there, with no reader woken unless one there is sent it; nothing is written back |
| A home node's hold of a session a worker's `Have` left unnamed (`PRESENTS_WITHIN` in `src/link/presence/heard/ended.rs`) | 20JEF4 | nothing: the home node's own store | no retry: one wait of 60 s from the `Have`, two whole turns of the 30 s a session waits between tries at its node's socket, then its end is carried out at the first look after, a second on (`LOOK_EVERY`); an end that can't be carried out is tried again 2, 4 and then every 8 looks on; a worker's own word that a session ended is held 20 s (`ENDS_AFTER`), and one its link left as it dropped inside those is held as a `Have`'s unnamed where the next link stands at its time | none | one hold a session the store keeps through that machine's link, so no more than the machine has sessions | nothing: no frame is written. What it costs is at home: a session that ended with its node stands for 60 s past the `Have`, its names, leases and holds free that much late; it reads out of reach all that while where its link dropped, a steer to it refused, and living where the link before was taken over by a newer one, so what is sent to it is written under its address on its machine, where the session that ended reads none of it and one that next goes by that address may; a link taken over hands on no hold of a session that reads living, so the newer link's `Have` begins its 60 s again, and it is never let go where a newer link takes over inside every 60 s |
| An end's hold of a session the other end's node kept present as it went away (`hear_away` and `hear_back` in `src/link/presence/heard/away.rs`; `PRESENTS_WITHIN` in `src/link/presence/heard/ended.rs`) | 20JEF4 | nothing: the hearing end's own store | no retry: from the other end's `Away` the session is out of reach and no wait runs, so no end of it is carried out while that node answers nothing, nor of one whose end the link then held for its presence, and a `Have` lets go of neither; from its `Back` one wait of 60 s, two whole turns of the 30 s a session waits between tries at its node's socket, then its end is carried out at the first look after, a second on (`LOOK_EVERY`), unless its presence or a `Have` that names it living came first, the `Have` leaving the mark for its presence to clear; an `Away` inside the 60 s takes each such hold back, whichever sessions it names; an end that can't be carried out is tried again 2, 4 and then every 8 looks on; a link that ends inside the 60 s leaves the hold to its machine's one watch at a home node, and lets it go with the link at any other end | none | one hold a session the link keeps, of those the other end named or had yet to say again, so no more than the link carries | nothing: no frame is written. What it costs is at the hearing end: a session that ended with its node reads out of reach, a steer to it refused, for as long as that node answers nothing, with no bound where the node never answers and its link stands, and for 60 s past the answer, its names, leases and holds free that much late; a stub told of it lapses 122 s from the mark (the row below), so past that other machines read it gone while this end still holds it; the mark is dated by the other end's clock, no later than this end's and no earlier than 1970, so behind a clock that runs slow, or a word that comes late, the 122 s may be over as the mark is laid, and over a link that runs apart from its node so may the 600 s the session holds its names against a worker's word. No end sends `Away` or `Back` yet, so the wait runs on no machine |
| A node telling its log of a line its link's process wrote that the node reads as none of a link's lines (`Unread` in `src/link/carried/unread.rs`, from 15 December 2026) | 20JEF4 | nothing: no dial and no ask; a line in this node's own log | no retry and no timer: such a line is said at a link's 1st, its 10th, its 100th and each ten times as many, each time with how many there were, so twenty lines at the most while one connection stands; a line not said is counted and read no further | none | one number a connection of a link's process to its node, kept in the node's memory and begun again with the connection, so a first line is said once a connection: a link's process connects as it starts and again once its node starts again or hung up, asking each 500 ms while the node is away (`ASKED_AGAIN_AFTER`, section 9) and each 1 s to 30 s where the node refused it (`REFUSED_AGAIN_WITHIN`). A line names eight keys at the most, each with the one key it holds alone after it, two deep, so twenty-four names at the most, each in 32 characters and only where it is ASCII letters, figures, `_` and `-`; and never a value but the number of an ask of this node's own that waits | nothing: no frame is written, and the line told of is let go. The cost is the asker's: an ask such a line answered still hears no answer by it and waits out its own bound |
| A node laying its own word of each link on the machines it serves (`machines_served` in `src/node/link_fared.rs`, from 15 December 2026) | 20JEF4 | nothing: no dial and no ask; files of this node's own store | no retry and no timer: read each time the `machine` kind is served, which is each reader's get or list of it, and each build for the kind's watches: on this node's own socket one build for them all, one a second at the most while the machines change (`BETWEEN_SENDS`) and one a minute by this node's own measure where nothing else changes them; through a worker's socket one for each watch, which shares no build (`Listed` in `src/node/worker/reads.rs`), at each telling and each time its ask is said again; never for the making of the networks or the cells, which read none of it | none | NONE for a get or list, nor for a watch through a worker's socket: each ask is its own serving, at the asker's pace, and each such watch its own at each telling, until each machine's word is kept from one telling to the next; the road of the watches on this node's own socket is one build a second. A serving costs, for each machine but this one: one read of the file of its links' drops (the last day's: about 1,440 numbers where a link drops each minute, more where one drops oftener) and one open of the file of its refusal, as a rule to find none; one that stands is read and opened once more for its time. With twenty machines beside this one, forty opens a serving. Each machine's files are its own, so no one read answers for all; none is kept between servings; none is made while the node's lock on what it holds is taken, and a build for the watches on this node's own socket is made under the daemon interface's lock on what it built, as every kind's is, so a watch of another kind there waits those opens out | nothing: no frame is written and nothing is asked of any machine |
| A stub told of a session whose machine is out of reach (`STANDS` in `src/link/stubs.rs`) | 20JEF4 | nothing: the telling node's own reading of its store | no retry: the stub stands 122 s flat from the mark, read from the mark alone: 60 s for a link with the machine to come back, 60 s for the session to say its presence, and two looks | none | one look more by each link told, at the first such stub's lapse | an `Ended` of the stub once it lapses. What it costs: a stub of a session whose node never answers, or whose link never returns, stands 122 s; meanwhile another machine reads a session that is gone as still there, and what it sends to it waits that much longer for its refusal |
| A worker's word of a session that stands through another worker, as one carried from the one to the other says (`MOVES_WITHIN` in `src/link/presence/heard/moving.rs`) | 20JEF4 | nothing: the home node's own store | no retry: one wait of 106 s from the word's first saying for the first worker's end of the session: the 24 s that end may come after the word, the 20 s it is held (`ENDS_AFTER`), the 60 s it is held again where the first worker's link is made anew inside those and its `Have` leaves the session out (`PRESENTS_WITHIN`), and two looks; kept as the first one's record goes; past the wait it is let go, said once, and let go as it comes while the session stands so | none | 64 such words a link at once (`MOST_MOVING`); one past them never waits | nothing: no frame is written. What it costs is at home: a first worker's record held longer than the wait from the word, as one whose link's `Have` comes more than 44 s after the word or whose link is made anew a second time, outlasts it, and the carried session is kept through its new machine only by a presence it says once that record has gone; the same span is how long a far machine's living word of a session held here is refused before the session is said held twice (`say_twice` in `src/link/presence/heard/kept.rs`) |
| A maker's stub of a session that the machine it made holds as the word of a machine out of reach (`left_behind` in `src/link/presence/heard/kept.rs`) | 20JEF4 | nothing: the made machine's own store | the stub waits among the words not kept and is put again as the store tells of presence moving, of this machine's own carries changing or of a watch that lost changes, and once in 60 s (`KEEP_EVERY`), later where the link is behind an act of a share, for as long as the maker's link stands; the word in its way goes only once this node has seen its machine out of reach for 600 s (`HOLDS_NAMES_OUT_OF_REACH`), counted as a name's holder is: what earlier runs of the node saw and the time since a run last marked the session seen out of reach, a killed run's time down within it; where the mark bears no time seen, as one a link apart from the node laid or one a stopped node put away, from the drop by the wall clock, so through a stop until the node's next start counts from then; the count is a session's own and ends as its machine's link says that session again, so a link that came and went without saying it leaves the count as it was where the mark bears a time seen, and where it bears none and this node keeps that link the count runs from that link's drop, beside what earlier runs saw; and only where no link holds that machine's claim and 600 s or more have passed since a link with it last stood or was let in (`store::last_linked`), a machine that bears no mark being left | none | one put for each session, and for a maker's stub refused outright a read of the record of its maker and the reading every link shares, made anew once presence moved; where the word is that long out of reach and its machine that long unlinked, one claim asked and held until the word has gone, the word judged again under it, one removal and one put more; an error of the claim or the removal is said once for as long as the stub waits; a put more that fails otherwise than as another's word refuses it is said, tried at the next put, and said again and let go where it fails there, and one refused as another's waits as any refused | nothing: no frame is written |
| A start asked of a worker machine whose node is away (section 9) | 20JEF4 | nothing: the worker machine's own node's socket | no retry: a start is held once until a node answers the link's asking anew, no later than 10 s before its asker gives up as its frame says and 25 s at the most, then handed on once; from an end that says no wait, one that names itself is held 25 s and one that names nothing is refused at once; so is any where the node has been away a minute | none; handed on 250 ms apart | 8 held at once a link; a ninth is refused at once | nothing far; one ask of the worker machine's own node a start |
| A link's ask of its own node whether a hold on the machine at its other end reads as one this machine's book of starts started, and not strict (`reads_as_here` in `src/link/hyphae/reach.rs`; from December 2026) | 20JEF4 (G2E0EI wrote the node's answer) | nothing: its own node's socket | no retry: asked once for each ask for a quest that names a hold and that what the machine was given doesn't reach, ahead of that quest's own ask of the node and inside the one 25 s the link waits on its node for both (`NODE_WITHIN` in `src/link/hyphae.rs`); past it the asking end is told the node gave no answer in time and to ask again, and so it is, without the words «in time», where the node isn't there or hangs up. A node that refuses the ask as one from before it does, or says a word this build doesn't know, is no yes: the quest is refused as one the machine doesn't reach and the log says why. Nothing is tried again and no answer is kept, so the next ask for a quest asks anew | none | the two quests a link answers at once (`AT_ONCE`), each holding its turn until its node lets go of it, so two asks a link at the most; an ask that names no hold, a view, a machine beside and a far end whose name was only said ask nothing | nothing: no far end. The asking end waits the 90 s it waits for any quest |
| A dialled end's ask of the networks its node guards (`src/link/node_away.rs`, `src/guarded.rs`) | FCF1K1 | nothing: its own node's socket | no wait of its own: once as the end starts; once each time a node answers the link's asking, which is once a start of the node as a rule, at the link's own waits where the node refuses that asking, which double from 1 s to 30 s, and each 500 ms where it answers and hangs up; and once a keep (60 s apart, later where the link is behind an act of a share) while its last ask read no answer | none | one ask at a time an end: one put as a node answers waits for the one on its way, and a keep that finds one on its way puts none; none at a keep once an ask reads an answer; an ask put to a node that stands and takes no connection holds each later one until it gives up, 4 s at the most | nothing far; a connection and a judging of the account at the end's own node each ask, its connect and its write waited on 4 s at the most together and its answer's read as long again at the most, put apart from the keep |
| A link ended to begin again because an answer of the networks its node guards moved what its end takes a machine for (`Homed::settle` in `src/link/mod.rs`; `Carrying::AsHeld`, and an end that is itself held; from December 2026) | 20JEF4 (FCF1K1 wrote this cause) | nothing: the end leaves its link, and the machine that dialled it dials again by its own loop above | no wait of its own. It ends so once for each time its end comes to hold an answer where it held none, and only where a machine at either end says a reach and was held by it. An end made anew asks afresh as it starts, so a node too slow for each new end's first ask and answering by its next keep costs such a link one ending a keep, 60 s, for as long as it is so slow. It ends: where the other end's machine is held and the answer makes it a worker or one of the person's own, at that machine's next saying of what it declares; where the end's own is, and something the other end said of a quest was let go meanwhile, at its next keep | a part of 10 s by the other machine's name, as the budget says | one ending a link an answer, so at the most the links other machines dialled into this one, each once, inside one keep (60 s) of a node coming to answer. The keeps of links begun together fall together, so each such ending waits first a part of 10 s read from the other machine's name, whole seconds (`LEAVES_WITHIN` in `src/link/node_away.rs`, by `successor::spread`): of the links one answer ends, those dialled again inside one second are those whose machines' names fall in the same second of the ten. Only an ending made by the judging in which an answer took a machine out of its hold waits so: a link that left its hold and went on leaves at once whenever it ends after. The dials back are on the diallers' loops above (2 s doubling to 60 s; a provider's programs 4 at once a node, plain ssh on no budget) | what its dialler's row above costs, once a link |
| A link's reading again of the words that wait on what a machine at either end is known for (`Passing::Unsettled`; `HeldBack::wait` in `src/link/messages/sent/held_back.rs`, the catch-up in `catching_up.rs`; the count from December 2026) | 20JEF4 (FCF1K1 wrote the count) | nothing: files of its own node's store | each keep's catch-up, 60 s apart, for as long as the wait stands: a minute as a rule, the link's life where a machine is held by its reach and its node gives no answer | none | at most 4096 words a link (`MOST_WAITING`), each read once a minute for an hour from when it was sent and then set aside; a word that comes while 4096 wait is read once and set aside. All set aside are read once more, in one pass, as the wait ends on that link, and at each other judging again of what a link set aside (`HeldBack::judge_aged_again`), as before the count: where the other end comes to be told this machine's own lines whole, and where its sessions are told anew. Where the link ends first it keeps for the next link no more than 4096 words that waited, those that still wait and then those set aside last, and lets the others go, saying how many it let go in one line of its log (`HeldBack::held_again_at_its_end`), which only an end that leaves in order does, one killed outright keeping none set aside, as before: the next link reads each word so kept once, as its opening catch-up reaches it, and where the wait still stands leaves as many to the link after it, so each link its dialler's loop above makes opens on at most 4096 such reads. A word so kept, as any the last link's record names, is set aside by no keep of the next link until a catch-up of that link has judged it (`HeldBy::Handed`): a link that ends in order before one keeps each in hand and lets none go, and writes its record only where something it holds moved, each such word named in it, however many the record it opened on named, which is at the most a week's words (`REACH`), so a link that follows one ended so may open on more such reads than 4096. Once a catch-up has judged it, a word is set aside past its hour as any a link holds is, but for one a link's first catch-up leaves in hand for a machine yet to say itself (the row below): one that still waits as this row says above, any other named in no record written after, and each counted in the line of what keeps set aside as any is | nothing far: a file read each |
| A link's holding of the lines it would send a machine held by its reach (`HeldBack::hold_for_a_hold` in `src/link/messages/sent/held_back/for_a_hold.rs`, the catch-up in `catching_up.rs`; from December 2026) | 20JEF4 (FCF1K1 wrote it) | nothing: files of its own node's store | each keep's catch-up, 60 s apart, for as long as the hold stands, which is until this end's node says what networks it guards or the machine declares what no reach holds: a minute as a rule, the link's life where neither comes | none | at most 4096 lines a link (`MOST_FOR_A_HOLD`), the first to come, whoever said them: those a worker can't use, said on this machine or, at an end that passes on each word it hears, heard by it, and those said on this machine whose sayer the held machine is left untold of, but for one that names no sayer or that a node's name signs (one so held goes at the keep after the machine is told of its sayer); counted apart from the 4096 words that wait in the row above, so neither takes a place of the other's. Each is read once a minute and at each `Have` the machine sends, as every line a link holds is, at no move of a presence, and set aside by no hour but by the week a record reaches back, a week past its stamp where its id is stamped ahead of this machine's clock; each keep's record names it, and one is written as a hold begins where this end told the machine few before and held any line from it, so a link that ends in order, or an end killed past that writing, leaves it for the link after (one said since the last writing is within that link's reach, ten minutes back from when the machine was last heard), which holds it again once the machine says its reach there, the hold still standing: a link so opens on at most the 4096 the last held, each read once as it first catches up, and beside them each other line the last link's record names. That link's first catch-up, whatever starts it and the machine yet to say anything of itself, leaves in hand each it would hold by its hour or send to a machine untold of its sayer, at most 4096 a link (`HeldBack::leave_in_hand`) and the rest judged as any are, set aside by no hour while in hand, so a link that ends before the machine says its reach keeps each for the link after, and links that keep ending so keep no more than 4096 past their hour beside what the row above says a link keeps: one handed whose file doesn't read is counted by none and stays in hand until a later catch-up of that link, and a link that moved nothing it holds writes no record, so the one it opened on stands; a presence of the machine's that moves ahead of that catch-up, as an answer there that names one, reads each and leaves it in hand as the catch-up does, each leaving counted among the 4096 whether or not its line was counted before, so a link reads no more than 4096 files to leave lines in hand, and the catch-up leaves as many fewer, none where they are spent. Each left in hand is read once more then: as the machine says itself, or, the machine silent still, at the first judging after that catch-up (a second catch-up, a presence of its that moves, an answer that names the line), which judges it as from any end yet to say its machine, by its hour, and sends one held for want of its sayer's presence alone; an end whose node has yet to say its own machine a worker as that link opens sends each, as it sends every line. A line that comes while 4096 are held is held as a worker's is, set aside an hour from when it was sent and kept for no link after, so the first 4096 stay and the last to come are the first let go: one a worker can't use is read at no minute where the link kept what it names, and one the link kept nothing of is read once a minute for that hour, as any such line is, with no count on how many: one whose sayer is untold, one that names more than 64 or more than 4096 bytes of names, and one that comes once the link has kept 4 MiB of what its held lines name. While the hold stands the log says how many are held and, where 4096 are, that they are the most and how many more are held as from a worker, by the first keep that finds any, the one run at once as a hold begins among them, and then once in ten minutes; once it has lifted none does. That a hold began is said once a link, of the first, however often the other end says a reach and none in turn. All held are read once more in one pass as the hold lifts on that link, those an hour set aside among them, as a hold begins where this end told the machine few before, and once a link at the most as the machine first says itself, held by no reach, where that link's opening left any line in hand, a judging since having taken each out of hand or not (`End::retell`) | nothing far: a file read each |
| The watch of the file that says whether the person is here (§11) | 20JEF4 | nothing: it wakes the ends of the links the node keeps in its own process, and a link at rest has none | no retry: a change of the file wakes them at once, and again no sooner than 1 s on however often the file changes; a change inside that second is said at its end. The keep, 60 s apart, stays beneath | none: every such link says it in the same instant, one frame each | one wake a second a node | one frame, the machine, and none where the word is the one that end said last; where it is heard, one record written |
| A window's join | 3FF1KI | one ssh child a window | 1 s doubling to 30 s; back to 1 s after a 10 s try | none | NONE | TCP, sshd fork, key exchange, login shell, attach |
| A join waiting for a window | EBA482F1 | home's own node only | fixed 30 s | none | none | nothing far; N asks of home's node in one instant |
| A join with a window on its hold that knows no session (since the 1010th by one `Sessions` ask a try; by a watch since the 1040th, #2187; made again from #2195; the spread mixed, and a seat that can't be written written again, from 10 December 2026) | EBA482F1 | home's own node only | one `Watch` as a try of the window's join begins, while it knows no session and none is kept, held until the node lists one in its hold and then let go; never two at once. One that ENDED with none listed, the node or the watch gone, is made again after a fixed 30 s plus the spread, so the watch's task asks once in 30 to 59 s while the node stays away; for a node that serves no watch, not again before the join's next try. A session whose seat can't be written is written again after the same wait and spread while a window stays, of the id in hand: a write on this machine, the node asked nothing for it. A session kept ends it, as does the join's end or its coming to wait for a window, which watches by itself; the writing-again of one session is ended too as the watch of a try, or of a wait on a carry, hears another in the hold, which is written as it is heard and, where that write fails, by the try after where one follows (none follows a wait on a carry), and as a try begins knowing another, which makes it again for that one after the same wait and spread; no bound of time. Nothing is said of it: what shows it is the window opened next joining the machine its session has left. (The waiting join above has its fixed 30 s and no spread: a row for its next touch, not cured here.) | 0 to 29 s, set by the join's process number, mixed (the last step of MurmurHash3), so a like stride between numbers does not fold them onto a few instants: they fall as chance would have them, some still sharing one | none | nothing far; one watch of home's node, held while no session is known, which for a hold with no session is the window's whole life, what the node says to a watch that names no group sent to it; a connect refused costs the node nothing |
| A join with a window open, as its words run (from 10 December 2026) | EBA482F1 | home's own node only; at a move, one new ssh to where the session went | one `Watch` for each try, begun as its words start where a session is known or kept, and otherwise once the watch above has kept one and ended: never two at once. One that ENDED is made again after a fixed 30 s plus the spread. At a move said by a watch the node's `carry` records are asked once, and only carries on record that take the session away and lead it from the machine joined to where it is listed, answered as the join's own account, have the hold named its next program, once, and the join end: no retry of its own, the join started in its place owns its tries. A watch that ended in a move not followed, or in the node saying the session left, is made again after 30 s plus the spread, then after twice as long each time, ten minutes at most. After a drop (255), where the `Sessions` ask the join already makes lists the session elsewhere and none running in its hold, the next try asks the `carry` records once before it starts, at the join's own back-off (1 s doubling to 30 s) and its spread over the join's first wait more, and follows where the carries on record lead there, or at the second such ask in a row where none do. A try that ended otherwise than 255 or 130 asks the node's `carry` records once; while they say a carry takes its session it watches the same way, making that watch anew at each ask, and asks them again after 30 s plus the spread, then after twice as long each time, ten minutes at most, and last at twenty minutes plus the spread, where it stops asking; a window that then says its session is still listed nowhere keeps its one watch as it stays, made again as any is | 0 to 29 s on a watch made again, on the first ask again and on the last, set by the join's process number, mixed; none on the dial at a move a watch says; on the ask and the dial after a drop, spread over the join's first wait (1 s), in thirtieths; two windows may still share an instant, 1 pair in 30 | none of its own: sessions move one at a time by the carry rule of 10 December 2026, and the dial turn (rule 4) is to pace the dial once the join asks it | nothing far while nothing moves; N watches of home's node, each sent every change it says; one ask of home's node as a try ends, and at most six more over twenty minutes while a carry is waited on; one ask of home's node at each move a watch says, so one at each watch made again while a session stands listed elsewhere and the move is not followed, ten minutes apart at the least once the doubling is done; one ask a try after a drop while the session is listed elsewhere; one handshake a window at a move, and the windows of one machine turned down follow across a second (the spread), a handful of one person's. What would make that wrong: windows in the hundreds on one machine, and then rule 4's turn asked of the node, not a longer spread |
| A join telling its node its window (since the 1027th) | J181AW | home's own node only, one kept connection a join | 1 s doubling to 30 s; back to 1 s only after a word the node kept 45 s (a join's `held`), so a node that keeps each word and lets it go at once is told again ever more slowly, not every second (from 10 December 2026); a refusal ends it | 0 to 999 ms, set by the join's process number | none | nothing far; one ask of home's node a try |
| A join through a pi host here telling its node of itself (`src/viewed.rs`, from 12 December 2026) | the cell that keeps the node and its holds | this machine's own node only: one ask of its machine's name on a connection of its own, then the one kept connection of the row above | the name's ask 1 s doubling to 30 s where the node can't be reached or doesn't answer within 5 s, and never again once it answers anything, a refusal among them; the word itself as the row above. A join that is a hold's own program lets its word go as its hold counts no terminal and says it again, at once, as it counts one: once for each time that hold comes to count a terminal from none, a word the node refused among them, never by a timer | 0 to 999 ms, set by the join's process number, on the name's ask and on the word | none | nothing far; one ask of this machine's node a try |
| A window opening (since the 968th) | EBA482F1 | one new ssh | no retry | n/a | NONE | one handshake |
| A program's carry of a worker machine's session (home's `carry` said with `why`) | G2E0EI | the worker machine it goes to, where its link was let rest, as any carry that names it; the worker machine it leaves over a link already up | no retry: asked once, and a program that wants it again asks again | n/a | one a quest and four quests' a pair of worker machines (`TURNS_A_PAIR` in `src/node/asks_carry.rs`), each held until its session is seen where it went or again where it left, or says it refused its carry, an hour at most (`TURN_HELD` there, and the same hour held a second time as `turn_held` in `modules/mycelium/empties/a-machine.sh`, which sums it to say about when to ask again: one never moves without the other); a quest's second ask and a pair's fifth refused at once, no frame sent, and said in the log: at most one line for each ask refused, fewer where the words repeat inside the 256 lines the node keeps | one frame, one ask of its node, and where it carries: one steer, one kept line |
| The program that empties a machine, asking a session's carry again (`asks_carry` in `modules/mycelium/empties/carries.sh`; from 15 December 2026 and taken out by Mon 21 December 2026, once every machine made for agents runs a node that takes its maker's asking as its word of the gift, `src/node/asked_carry.rs`) | VTE40Q | the machine the session leaves, over home's link to it already up: home's `carry` said with `why`, once more | each 2 s, 16 s at the most, so 8 askings past the first, and only where that machine refuses the carry as one that hasn't heard its landing machine was given the quest, naming that machine and that quest; any other refusal ends the session's asking at once | none | four sessions at once at the most (`--at-once`), no more than the row above says a pair of worker machines holds turns for, and one such program a pair: 9 frames in 16 s for one session's asking at the most | 16 s more on one session's asking at the most; one frame and one ask of its node, refused before its session is told: no turn of the session's, no steer, no kept line, one line of its log. Four asked at once land four sessions' handovers on the landing machine's work disk, and send them over its link to the machine left, at one time where one at a time landed one: the program counts neither bytes nor the link's rate, so what a carry's own rows bound stands four times over at the most, and before each asking it reads only how many of the landing machine's cores are at work |
| The program that empties a machine, going round its sessions again (the loop about its asking in `modules/mycelium/empties/a-machine.sh`, `--again`; from 15 December 2026) | VTE40Q | the machine each session leaves, over home's link to it already up: home's `carry` said with `why`, as the two rows above say, once a session a time round | a time round begins 60 s after the last began, and only where that one left a session a minute may free: one in a turn or with a command out, passed over or refusing its carry itself, one the node refused for the turn it keeps or as one it hadn't heard was given, and one passed over because the landing machine was at work on over half its cores. For `--again` seconds from the run's start, 1,800 unless said and at the most, so 30 times round at the most; under 60, each session is asked once. Inside a time round, a carry the node refused a turn while carries of this run are out is asked again once one of them came in, with no second row in `asked.tsv`, and a landing machine at work on over half its cores is read again then too: no oftener than a carry of the run comes in, so as often as it has carries out at the most | none | four sessions at once at the most (`--at-once`), fewer from where the node refused one more a turn, and one such program a pair of worker machines; a session is asked once a time round, so once in 60 s, and 30 times in 1,800 s at the most by every run of one state folder (`asked_lately` in `judges.sh`, read from `asked.tsv`) | a time round: one list of sessions by the node beside it, and for each session it then asks, what the rows above and the row below say. A session passed over is asked nothing, and the wait between two times round asks nothing of any machine |
| The program that empties a machine, looking for each session whose carry it asked (`looks` in `modules/mycelium/empties/carries.sh`, `arriving_within`; from December 2026) | VTE40Q | no worker machine: the list of sessions of the node of the machine it runs on (`mycelium sessions -o json`), and, where a folder of arrivals is named, that session's arrival's file there | every carry out at one look: each 1 s while one of them has been looked at for under 120 s and each 5 s else, each carry for `--within` seconds of looking, 600 unless said; 3,600 s from the asking where that is longer and the arrival's file says it is under way. Ended at the look that reads the session on the landing machine alone, the session's own word that it refused, or a file that says it didn't come whole. Then, the session standing there, the file each 5 s for 60 s more, ended by one that says whether it came whole | none | four sessions at once at the most, and one such program a pair of worker machines: a carry out alone is looked at 816 times at the most, 818 under a bound named past the hour, and 12 more for the file; one out beside others asked after it, a look a second at the most, so 3,600 under the hour's bound | nothing of any worker machine: one listing by the node beside it and one file read a look of each carry out, so four of each a second at the most. A wait that reaches its bound stops the run at 1, asks no other and keeps the session's scratch as one that may be needed |
| The program that empties a machine, keeping what stayed that may be needed (`keeps` in `modules/mycelium/empties/reads-back.sh`, `kept_most` in `a-machine.sh`; from December 2026) | VTE40Q | nothing: rows appended to `stayed-needed.tsv` under its state folder | no retry: a row a path, written once, and no row written again | n/a | 4,096 rows in the file, a session adding 65 at the most: before each asking a file with no place for 65 rows of that session and 65 of each carry out ends the run at 69 with that session and those after it not asked. A row ends by a later row of the same machine, address and path whose why begins «laid: » or «not needed: », which whoever lays the path or holds the session appends; rows that ended are cut from the file by hand | nothing |
| A session asking its own node to share a quest made on its worker machine (`src/node/worker/share.rs`) | G2E0EI | nothing: one ask of the node's own worker socket, answered once | no retry: none by the node, none by the command; a session that asks again is answered that the quest is shared already and nothing changes | none | one share a quest, and no more once the worker machine shares 1,024 quests | nothing of itself: the machine that made it hears of the quest in the link's next look, as of any quest shared there, and takes it up among the first 1,024 a worker machine began and the first 1,024 a link names |
| A worker machine's node sharing each quest kept there that was never shared, as its link to the machine that made it looks (`src/share/exchange/made_here.rs`) | G2E0EI | nothing: one listing of the machine's own quests' folder, three names looked for of each quest found there and the mark beside its record of its maker; of each never shared that the walk comes to, its README read to 1 MiB, that of each quest above it, 16 at most, and its README's front once more; of each it judges, its handover walked as a session's ask walks one, to 10,000 files | on each link made, once what the maker shares was heard on it, or 600 s after the link's first look where it says none; then each 600 s while that link stands (`WALK_AGAIN`), so a link remade sooner walks sooner where its maker says what it shares, and one that hears none and stands under 600 s never walks; a quest refused keeps no ledger and is judged again when a walk comes to it; a walk that can't list the folder, look for what is kept of a quest or read its maker's record as laid shares nothing and looks again at the next | none: each link counts from its own first look | 8 quests shared and 16 judged a walk, the newest id first (`MOST_A_WALK`, `MOST_JUDGED_A_WALK`); a walk that judged 16 has the next begin past the last it came to, and one that shared 8 begins the next at the newest, so R refused that are newer than a backlog cost R/16 walks, rounded up, between each 8 shared; none shared once the worker machine shares 1,024 quests; each line of those unshared or left, and of a walk that shared nothing, is said once in 6 walks of one link (`SAID_AGAIN`), 8 quests by name, and again by each link made; NOTHING bounds how many a walk lists, or reads the READMEs of | nothing of itself: the machine that made it hears of each quest in the link's next look, as of any quest shared there. One whose id it holds no quest of it takes up, among the 1,024 a worker machine began that stand there at once and the first 1,024 a link names. One it knows already and didn't give that worker (`Places::knows`) it takes nothing of and asks no file of: it looks at its own marks, ledgers and records to tell whose the quest is and says one log line a link for each way the worker spoke of it, by naming it or by sending a file of it (`Spoke`); the worker hears nothing of that, keeps its ledger and names the quest again at each link made; a worker machine first taking this build with many never shared reads 8 quests' files a walk |
| A node keeping a shared quest's ledger as lines of what moved beside its whole, and writing the whole again (`kept_as_line`, `written_whole` and `LINES_AT_LEAST` in `src/share/ledger/since.rs`) | G2E0EI | nothing: two files of this machine's own state, under the quest's lock | no retry and no clock: a keep adds one line, or writes the whole where a line can't hold the change or is in doubt, as the page of a shared quest names each | none: nothing is dialled | a keep writes the bytes that moved. The whole is written for the size of its lines only once they would pass the larger of two numbers, half the whole's bytes and 65,536 bytes: so a whole of 15 MB is written once for each 7.5 MB of lines, and one of 100 KB once for each 65,536 bytes of them; and once for each change of the shared folders of the scratch, the journey or another part no line holds, and for each machine first named. A process reading the ledger anew parses the whole and its lines, at most half its size again, and one that read it before reads the lines added since. Lost where a mycelium from before lines writes the whole: every line kept since the whole before, at most the larger of half that whole's bytes and 65,536 bytes, said once a whole | nothing asked of the other end |
| A read of a shared quest's ledger that has lines beside it, or names the file its journey and forgotten deletions stand in, the ledger's whole written again under the read (`READ_AGAIN` in `src/share/ledger/apart.rs`; `joined` in `src/share/ledger/since.rs`) | G2E0EI | nothing: the ledger and the file it names, both of this machine's own state | no wait: where the ledger's file no longer stands as the read opened it once the file it names was read, the read is made again from the open, at once | none | 4 again, 5 reads in all; a ledger written under each fails that read alone, saying so, nothing is kept as read of it, and the next read is made as any is. It takes a ledger's whole written five times inside five reads, of a ledger that has lines or names a file: a whole is written only as the row above says, so only another process of the account writing one in a loop brings it about | nothing: each read parses the ledger and the file it names, on this machine |
| The hyphae command reading a document too long for one answer, a piece an ask (`read` in `src/hyphae/whole.rs`; from December 2026) | G2E0EI | nothing: a connection an ask, to its machine's node's socket or to the worker socket its session was told | none between pieces: each is asked once the one before came, never two at once. An ask told to ask again, by a refusal that ends `ask again`, waits 2 s at the least, then 4 s, then 8 s (`AGAIN_FIRST`). A text written under the read, said by a refusal that ends ``ask again with `begins` 0 and no `hash` ``, is read again from its start at once | each wait runs from its least to twice it, drawn by hashing the process's id and how long the read has run, so commands told together to ask again come back apart | 3 asks again a piece and 12 a read (`AGAIN_A_PIECE`, `AGAIN_A_READ`); 2 beginnings again, a text written under the third ending the read (`BEGUN_AGAIN`); 300 s a read, looked at before each ask, so a read ends within one ask's wait past it, 30 s of a node and 110 s of a worker socket (`READ_WITHIN`); 256 pieces a beginning (`PIECES_MOST`). Past any of them nothing of the document is printed, and the refusal ends on the call that reads it again or says who is told | for each piece one of the node's four turns to read a document, a read of the text whole, 4 MiB at the most, a hash of it and a walk of it for a token's shape; the node keeps nothing between pieces. A text of 4 MiB is 17 pieces in plain letters and 96 where every letter is written as six, and at the most twice that, under 200, where each second piece ends at a line's end a letter in |
| A node making the list of a quest's attachments, anew at each ask that names it (`listed` in `src/node/document/attached.rs`; from December 2026) | G2E0EI | nothing: the folder `attachments` of the quest and each folder in it, one below, on the node's own machine | no retry and no wait of its own: no ask keeps the list, so each ask for it walks the folder again, and a list past 262,144 bytes, read a piece an ask, is walked once a piece; the command's waits between asks are those of its read of any long document | none of its own | 4,096 entries looked at an ask, each by one `statat`, and 8,192 read in all, those past the first 4,096 counted and not looked at (`LOOKED_MOST`, `COUNTED_MOST`); 1,000 bytes a line, a file whose line would be longer counted and not said (`LINE_MOST`); a list at its longest is 4,096,064 bytes, within the 4 MiB a text is sent in pieces to, and is read in 16 asks where its lines are plain letters and in 32 at the most; each ask holds one of the 4 turns the node reads documents in (`READING_AT_ONCE`); NOTHING bounds how often a session asks for the list, and nothing paces one that asks again | nothing far: the walk is the node's own, of a folder on its machine |
| A node asked which of its quests say a need's words (`chemosensed` in `src/node/document/chemosense.rs`, the socket's `Chemosense`; from December 2026) | RL8N2B | nothing: its own machine's quest store | no retry by the node. One ask is answered at a time; an ask that finds no turn in 10 s is refused `this node answers one chemosense at a time; ask again`, and one whose reading hasn't ended 10 s after its turn came is refused as a store slow to answer, to ask again, the reading going on to its end holding its turn. Whoever asks again does so on its own clock | none | one ask a node at a time, whoever asks (`matching`); 64 MiB of documents read into the map an ask, each only where its length or time changed (`READ_A_LOOK`); 16 documents opened an ask for their passages, 4 MiB each at the most (`OPENED_MOST`). Through the worker socket a hold is answered 12 asks in any minute (`ASKS_A_MINUTE` in `src/node/document/paced.rs`), one more refused saying in how many seconds to ask again, 256 holds counted at once; NOTHING bounds how often a client of the node's own socket asks | nothing: no far end. No link carries the ask yet, and the wait and the bytes of one that does are said with its frame |
| A run fed its asker's input (`mycelium run --input`, `src/run/fed.rs`) | 3FF1KI | nothing: one ask of this machine's node's socket, then its input in pieces on that connection | no retry: asked once by the command and by the node; a run a machine's queue turned away ends 75 and is asked of no other machine | none | 16777216 bytes a run, read whole by `mycelium run` before it asks and kept by the node until the command takes them: a node holds at most that for each fed run standing at once, and nothing of mycelium's bounds how many stand beyond what admits a run | where it is placed on another machine, what the row below says, whichever of the two dialled their link; where that machine dialled it and the link's process on this one is from before a run's input, nothing: the run is refused and none of its input sent |
| A fed run's input across a link (`Feed`, `FeedTaken`, `src/link/asks/feeding.rs`; to the process of a link the other machine dialled, `feed` and `fed`, `src/link/carried/feeds.rs`) | 3FF1KI | nothing: it rides the link that carries the run | no retry: a piece is said once, only against the far end's word that it takes one, the first too; each wait for that word, the first from when the run is asked and each after from the piece said, ends in 180 seconds (`SILENT_AFTER`, the time a link may be silent), the run stopped and its asker told which end said no word and whether a piece went; it ends sooner as the run ends, its asker lets go or the link drops, and the asker reads then what any run's asker reads | none | of an end that says its word only as it takes a piece, one piece of 65536 bytes at most on its way and one more at the far end waiting on its node; over a link the other machine dialled, one more waiting in that link's process on the asking machine; the asking node holds what the link has yet to take, the whole input at most; a run refused where it is asked, for saying it is fed with no input or for not saying so with input, is said in the log once a machine and a kind while the process runs: 16 machines a kind by name (`MACHINES_SAID`), each by 64 bytes of its name at most (`NAME_SAID`), then one closing line a kind, so 34 lines and 34 names kept at most (`src/run/fed.rs`); a `fed` the process of a link says before it answered its run is said in the log once a run | a frame a piece and one back; a link that drops has the far end hang up on its node with no end said, so the command is stopped having read none |
| The portal | U30BT9 | nothing: one join child a window | none | n/a | n/a | nothing |
| Launcher Go To, Talk, Start | Y2YBTS | nothing itself: one join's words in a window; asks go to local sockets | none; nothing rejoins by itself, he presses | n/a | n/a | one join a press |
| Launcher «Reopen Them All» | Y2YBTS, 0AC8C136 | every session held on another machine joined AT ONCE | no pace (its own machine's are 2 s apart) | none | NONE | N joins in one instant |
| Receptors' reader, changes | J181AW | GitHub, never a worker machine | fixed 60 s after a round ends | none | one timer a machine | one query a batch |
| Receptors' reader, Slack | J181AW | Slack, never a worker machine | fixed 30 s | none | one daemon a machine | one round of counts |
| Receptors' reader, branch heads (`modules/mycelium/readers/refs-git.sh`) | J181AW | the repository's git host, never a worker machine: one `git ls-remote --heads` a repository a round, naming every branch the machine's cells sense, 45 s at most | a round each 60 s; after a read that fails, that repository is asked nothing for twice the last wait, 120 s the first, then 240 and 480, and 600 s at most, kept in the reader's state folder under the URL's hash, so a reader started again keeps it; a round inside the wait asks nothing and says the host unread; the first read that answers ends the wait | 0 to 59 s a machine (systemd's `RandomizedOffsetSec`, set by the machine's identity, the same second each round and each start) | one ask a repository a machine a round: 50 machines sensing one repository ask its host 50 times a minute, spread over the minute; while it fails, one ask each two minutes a machine, and one each ten minutes after four failures; the waits draw no spread of their own and need none, since a machine asks again only at its own round's second, so machines that failed together stay spread over the minute | one listing of the branches named, by the host's git service |
| A worker machine asking home's node what it senses (`Asks::senses`; home's hold from 10 December 2026) | J181AW | nothing: one ask over the link home, held by home's node | a source asked again no sooner than 60 s after the ask before (`SENSES_AGAIN_AFTER`), 1 s where that one told something or reached no link; home holds an ask that would tell nothing until something it asks of moves, an hour at most, so a quiet worker machine asks once a source an hour; on a home restart every worker machine asks once as its link opens again and is then held, one ask a source: thirty worker machines ask thirty times a source in that minute, 240 at most over the eight sources a link holds, then nothing until something moves. MIXED BUILDS: a worker machine against a home built before the hold is answered at once with nothing and asks again each 60 s, thirty a minute a source at thirty worker machines, until home takes the head. THE ASKER (`src/node/maker_reads.rs`, from 11 December 2026): a worker machine that reads its maker asks one task a source its cells sense, of every unit of it no receptor of its own reads at once, 1,024 at most; of a source a receptor here says it reads, that is each unit no line said on this machine told, or told beneath, within three of that receptor's rounds before it last said it read (`src/node/maker_reads/unread.rs`, from 16 December 2026), so a unit its reader refuses stays asked and one its reader tells is asked no more; made again from the count 0 as what its cells sense moves, a receptor here comes or goes, or the units one reads come to differ, judged each time its record is written, which is once a round of its reader, and made again only where the units asked differ from those the standing ask names: a unit its reader tells less often than each three of its rounds is asked between its tellings, two asks made again a telling; the ask before let go, so a move held by home's hold leaves its minute standing; an ask that fails (no link, a refusal, an answer of no such kind) waits 60 s doubling to 30 min before the next, drawn from half to the whole (rule 2), so a maker away for a day is asked about sixty-four times a source, ninety-six at the most; an ask made again while its source's asks fail waits what is left of the wait, the count of failures and the instant the next is due kept across, so a cover that moves often asks neither faster nor slower; lines an answer brought that weren't taken are asked of again after the same waits as an ask that fails, the take counted as one; an answer taken starts the waits over; a source no cell here senses any more, or one asked of a machine that no longer made this one, is let go with one ask of nothing to the machine it was asked of (`let_go`, from 14 December 2026), with no retry and a failure let be, which that machine answers at once and which ends its held ask there, so its reader stops reading the source within a minute rather than an hour: one ask a source let go, outside the pacing above, eight a link at most where every source goes at once; a maker from before that answer holds the ask of nothing as any quiet one, up to the hour, and a fresh ask of the same source that reaches the maker first is ended by it and asked again on the link's pace, up to a minute late; a unit home answers as shut at the fence asked (`shut_by_maker`, from 11 December 2026) is kept, 1,024 at most, and refused to each cell here held as strictly, and its source asked again at the next cell's fence 1 s on (`SENSES_SOONEST`, the answer having moved), so three asks a unit at most, one a fence, before it is shut to every cell or told; a kept unit is let go of, and its source asked again on the link's pace (60 s after the ask before, 1 s after one that moved), where a cell senses it that didn't at the gathering before, as after a gathering that found no cell sensing, so a cell whose sense comes and goes between gatherings has home asked once each return (the table is read once as the node starts, so within a run what it opens never moves): where each return follows a shut answer, which moved, that is one ask a source every two gatherings, each a second at least after the one before (`GATHERED_EVERY`), so one each two seconds at most, bounded by the gatherings' pace alone; and every kept unit of a maker as that maker answers again after asks of it failed, once a return; and every kept unit of a maker as a new link reaches that maker (a link number not the one last read reaching it, heard at `Asks::taken_moved`, from 11 December 2026), once a link, since where every unit of a source is shut no ask of it stands to fail. EVERY take of the maker's asks counts as a new link, since `Asks::taken` numbers each alike and no end says whether it is the maker's node's own leg: a link that flaps, and each link a program of the maker's opens into the worker machine whose end asks to carry (a steer, a round's read), has each source with a kept unit asked again, on the link's pace above (60 s after the ask before, 1 s after one that moved), so at most one ask a source a take, eight sources, its kept units shut again by home's answer: where home's programs reach a worker machine each minute, a worker machine with a source shut asks home once a minute for it, thirty worker machines 240 a minute at the most over eight sources each, each answered from home's table, and together where one round of home's reaches every worker machine at once; a worker machine with nothing shut asks nothing more. Nothing else lets them go. A CLOCK ASKS AGAIN (`SHUT_ASKED_AGAIN`, `shut_due`, from 11 December 2026): each kept unit a cell here was refused at the last gathering is asked of its maker again ten to fifteen minutes after the maker's LAST word of it, drawn evenly once a word, so a word said again draws anew, at the strictest fence of the cells refused it, by starting its source's task again from the count 0 on the link's pace above: one ask over the link a source, its due units among its 1,024. Where the maker says it is shut again, a second start of that task, without the unit, follows at the word, 1 s on (the answer having moved): two asks a source each ten to fifteen minutes while a unit stays shut (VTE40Q's known wrong (2), kept: one start would do). It ends where the maker answers the unit at that fence or stricter without saying it is shut (`opened_by_maker`), the unit let go and told to every cell here once more; where it is let go as above (a cell comes to sense it anew, the maker answers again after asks failed, a new link reaches the maker); where no cell is refused it at a gathering, since only a refused unit is asked of again; and at the node's start, what is kept being held in memory alone. Where a source's units sensed and due pass 1,024 (`SENSES_MOST`), those that sort last are left out of its ask, a due unit among them (HBZALA's row). THE HERD: a maker that starts again is asked by every worker machine on the new link and refuses each within a second, so where each of N worker machines holds S sources with a unit shut, its units come due in N worker machines together: 2 x N x S asks, which the draw spreads over five minutes, about 2 x N x S / 300 a second, and does not gather again at the next due, each word drawing anew; with a plain ten minutes, as from the 1636th until this, all 2 x N x S came in one second, every ten minutes while the units stayed shut | on a failure, half to the whole of its wait, drawn from the clock's nanoseconds and the process's number, mixed; on a shut unit's ask again, ten to fifteen minutes drawn evenly once a word, from the same and a count of draws, mixed; none on an answer: the link's open and home's hold pace it | one held ask a source a worker machine, a later ask taking its place; 4,096 units kept over every worker machine, a worker machine's share of them | one judging of who asks and one read of the tray a wake; a held ask wakes at each unit that moves and each 150 s |
| The node saying its own cells and machines to its tray (`Shared::say_kept` in `src/node/sensed/kept_said.rs`) | J181AW | nothing: the node's own lists and its own tray, in its process | no retry: each line is said again once a minute (`SAID_AGAIN`) and at each move of the node's sessions or machines, so a unit never lapses while the node lists it and a move is told at once; a saying the tray refuses is said in the log once, by its first reason, and the next minute says every line again | none: one node, one task | the lines go in pieces of 64 (`MOST_AT_ONCE`), off the node's own threads; the units kept of `cells` and `machines` are 2,048 at most together (`MOST_KEPT`), counted apart from changes and said sources, so past it a new unit is refused and a busy network takes no change's place | nothing far: a worker machine asks its maker of the maker's units as the row of `Asks::senses` says, and of no other node's |
| A place that is no cell sensing the node's own cells and machines (`Shared::keep_sensing` in `src/node/sensed/asked.rs`, the socket's `Sense`; a worker machine's session through the worker socket's, `src/node/worker/sensed.rs`) | J181AW | nothing: the node's own tray, in its process, on a connection the place holds open | no retry by the node: a place asks once and is told a line at each move of what it senses; one that hangs up and asks again names the count it read up to (`after`) and is told only what moved after it, or everything where that count is past the node's, as after the node began again | none: the place's own | 16 places at once through each socket (`MOST_ASKING`), so 32 in all, the worker socket's open to every session held on the machine; 64 senses each (`sense::MOST`); each ask has the node say its lists to its tray once (`say_kept_for_one_asking`), unless a saying for any place, itself among them, ended within the second stands for it (`SAID_STANDS`), one asking while a saying is under way waiting for it to end, with no bound of its own, so places asking at once, or one that hangs up and asks again in a loop, have them said once in a second past each saying at the most, whatever their number; the log's line of who sensed is bounded only to once a minute a hold; each move the tray is told of wakes each place for one look at the tray; a place that takes no line within 10 s (`WATCH_PATIENCE`) is let go | nothing far: only this node's own units, `cells/NODE` and `machines/NODE`, the maker's refused through the worker socket as any other node's |
| A session's senses kept for the session whose log rolled over from it (`Gone` in `src/node/sensed/rolled.rs`, the presence's `rolled_from`; from December 2026) | J181AW | nothing: the node's own tray, in its process | no retry: the records of a session no cell is kept by wait one minute (`GONE_FOR`), read by nobody, and are taken at the first stand that finds a session naming it by the same cell's address, want's id and sense, or let go at the first stand past the minute, at one a cell is kept by again, or once another session took any of them; none rests, so a node started meanwhile takes each newly | none: one node, one task | at most 256 sessions' records wait so (`MOST_GONE`), and past it those that went first are let go and their senses taken newly; each session's records are at most the 64 senses a cell takes (`sense::MOST`), so 16,384 records at the most, moved out of the tray and never copied, so they hold no more bytes than those sessions' records held in the tray as they went; the log says one line a session handed on, its two ids cut to 64 bytes each (`LONGEST_SAID`), so a stand says at most one line a cell it holds and 256 in all | nothing far: no frame is written and nothing is asked |
| A stop's record asked of a worker machine (§12) | the tool that hears the person's stops, which is no part of mycelium | nothing: one ask over a link that stands | that tool's own: a minute apart a worker machine, for as long as the stop stands | none | none of the node's: one ask a worker machine a try | one judging of who asks, then one file written and two syncs, or one file read and removed and one sync |
| A worker machine's starts asked stopped, resumed or listed (`src/node/starts_of.rs`) | the cell that keeps placement and the door | nothing: one ask over a link that stands | none of the node's or the link's: asked once, 30 s for its answer, and whatever asked sees how it ended and asks again | n/a | none of the node's: one ask a worker machine a try, and only the person's | one judging of who asks, then one mark written or taken away in the worker machine's state folder, or nothing for a list, and one read of its newest starts |
| The person's stop of agents' starts, and its resume, reaching the worker machines (`src/node/machines_stopped.rs`) | the cell that keeps placement and the door | nothing: one ask over a link that stands, two for a stop (a list, then the stop) | no retry by time: a link is asked once for each stop or resume; one that went unanswered (30 s) or was gone is asked again only as the worker machine next links or at the person's next word there | n/a | one ask at a time a worker machine; every worker machine a link reaches is asked at once at the person's word, each worker machine once | as the row above, once or twice |
| The person's carry looking at the process of the session it carries (`owned_at_hand` in `src/node/unattended.rs`) | the cell that keeps placement and the door | nothing: this machine's own processes, as its kernel or its tools tell them, read once, and of the files a process holds only the carried session's own | no retry: one look a carry the person asks, waited for five seconds (`OWNED_WITHIN`) and no longer; past them the carry goes on with its proof failed, its line keeping no starter, which the log says, naming the session, and the word that nobody attends the session only as the hold its presence names is kept so, and nothing is tried again | none | one look a carry, counted among the node's looks (the row below): a look that never answers keeps its thread and one place of their eight until it does, a session whose look is so kept is looked at by no second, and none is begun once all eight are so kept; the carry goes on then too, its proof failed, the log saying why | nothing: no far end |
| The looks a node takes at its sessions' processes (`Looks` in `src/node/looks.rs`): for an ask of which session asks, of the session whose work trees a run may stand in and of the fence and the hold of a session to be carried, the person's carry's look at the process of the session it carries (the row above), a pi host's ask at the worker socket of who is joined to a conversation it holds (`joined` in `src/node/worker/own/joined.rs`, from 15 December 2026), and the node's own look at the fences its sessions show | the cell that keeps the node and its holds | nothing: this machine's own processes, as its kernel or its tools tell them, and the folder of its sessions' logs, read on a thread of the node's own for work that blocks | no retry: an ask waits ten seconds (`ANSWERS_WITHIN`) for its look, a place for it and its answer both, and is refused then, saying which machine's look gave no answer, for how long, and that asking again works once such a look answers; nothing is tried again. The look at fences is taken as presences change, two seconds apart at the least (`FENCES_SEEN_EVERY`), and begins no second while its last was given up on and has not answered: the fences seen before stand | none | eight looks out at once (`AT_ONCE`); a look given up on, by an ask that waited its ten seconds or by one let go sooner, keeps its place and its thread until it answers, and once all eight are so kept an ask is refused at once. A pi host that asks of many conversations at once takes a look for each, so it can keep a session's ask, as one for a session's entries, out of a look for the ten seconds that ask waits, which is then refused; each look of a host's ask proves only the sessions whose presence names the conversation asked of, each by itself, and reads no other session's files. The log says the first look given up on, that all eight are, and, at the first look begun once none is out, that all have answered | nothing: no far end |
| A carry waiting to see the sessions it started run where it went (`answered` in `src/carry/mod.rs`; the numbers in `src/carry/through.rs`) | the cell that keeps the carry | nothing: one `Sessions` ask of this machine's own node a look, answered from what that node already lists, and one read of the quest's ledger as last kept | a look each 2 s (`LOOK_EVERY`) for five minutes (`ANSWERED_WITHIN`), begun once the sessions here have ended, whatever the waits before it spent; begun again, five minutes more, at each look that finds the quest moved toward that machine, while a start not yet seen to run may still come up, and never past four hours from the first (`ANSWERED_AT_MOST`); in a carry the node carries on, begun again too as it runs out with a start unseen whose arrival the node of that machine says still runs in the hold its start made (§10, 6); once every start not seen to run has a pi that ended there under the hold its start made, nothing begins it again and what is left of it runs out; a look that fails is one more wait. NO RETRY: the start is asked once, and a wait that ends with a start unseen fails the carry at its `answer` step, which the row below asks after. A START THAT ENDED AS IT BEGAN IS WAITED OUT: the machine it went to answers a start begun as its holder says it is held, and an end just after is written to that machine's node log and told to no one, so the carry learns of it by this wait running out, the five minutes whole | none: nothing is dialled | one wait a carry; 150 looks in the five minutes, 7,200 in the four hours, each of this machine's own node; of the other machine's node, one ask a start unseen each time the five minutes run out, 48 a start in the four hours at the most | nothing for a look: no frame is sent; an ask after an arrival is one `Unbegun` frame on the link that stands |
| A node asking after an arrival (§10) | Q6MSGA | nothing: one ask over a link that stands | 60 s doubling to 15 min, a carry | none | one ask a machine a look, four carries a look, a day a carry | one listing of its holds, a look at its presences and records |
| A worker machine asking the worker machine beside before it carries a session there (an arrival weighed) | VTE40Q | nothing: one ask over the link between the two worker machines, dialled first where it was let rest | none: asked once a carry, 10 s from the first of it to its answer, the dial of a link let rest among them (`ASKED_WITHIN`); a no, a silence, no link or a link too old refuses the carry with its session still running | n/a | one ask a carry, and a carry is a session's own ask, a program's on its maker (its own row) or the worker machine's look; asked with no carry's lock held, so the asks of several carries may wait at once, one each, and none holds another carry back; a session's own ask is one a hold at a time, counted across the ask, so a session that asks again while its worker machine is asked is refused and costs that machine no second ask; NOTHING PACES A SESSION'S REFUSAL, so a session that asks one carry after another, each once the last was refused, asks its worker machine once for each, as fast as that machine says no, for as long as it keeps asking; the worker machine's look paces its own: refused before it kept the carry, it asks none for five minutes (`COOLDOWN`) and that session none for thirty (`REASK`), by the node's own lines of its looks, read again at its start, and it remembers the session, not the worker machine, so its next session may be weighed for the same worker machine five minutes on | a read of what its maker told and gave; no mark made, its node asked nothing; its log says four refusals a link |
| A node asking a lane's machine how its session stands before it tells of the lane (`src/node/ended/confirmed.rs`) | the cell that keeps placement and the door | nothing: one ask over a link that stands, or that rests and is dialled for it | none: asked once a lane while the node runs and the lane is due, 30 s for its answer; a silence, a refusal, an answer naming no word for it or a link too old tells the lane at the next look, saying which, and it is asked no second time; a lane whose session's id a presence naming this machine goes by is told on `ended` alone, so it waits unasked while no link reaches its machine or rests, is asked once at the first look one does unless its machine would refuse the whole ask for its session's name, which tells it to nobody unasked, and any other answer, none, or an ask that couldn't be put once out tells it to nobody while that presence stands; the look that finds the presence gone knows its going anew where a look of this node since it started saw the presence stand, so it is asked once more past the settle, but one a cell was already told of, which keeps its clock: told on `ended` under the presence it is asked no more, and told on anything else before the presence stood it is asked nothing while the presence stands and once more at the first look ten minutes or more past the one that found it gone at which a cell is yet to be told of it and a link reaches its machine or rests, so once for each time such a presence goes and stays gone ten minutes, which nothing but the presence and that settle pace, and where that ask couldn't be put it is asked again only over a link to its machine other than the one it was to go over, never over the same again and never by dialling a machine at rest, so nothing but a link's coming paces that; both are kept in the node's memory alone, so a node started again while the presence stands knows a lane told before it started anew when the presence goes, and may ask of it and tell it once more | n/a | one ask a machine a look, 256 sessions an ask, and only of a lane a cell here is yet to be told of | one read by that machine's node of what it holds of each session named; nothing is changed there; its link's end says a refusal once a reason a link |
| A node bringing a session back after its carry failed (since the 1091st, #2233) | Q6MSGA | nothing: one start of its own, on this machine, tolerating the marks the machine declares to keep new work off itself (`back_start`, by `begins_again::marks`), as a boot's return does, so such a mark refuses none and nothing is asked again for one; booked as that session's own resume whether or not a row of it stands (`counted` in `src/node/mod.rs`), so no session's hour counts it and only the node's 768 uncounted an hour hold it (`RESUMED_AN_HOUR`, `once_an_hour` in `src/node/starts.rs`), where until 11 December 2026 it was new work on a machine whose node keeps the presences, and from its second in the hour everywhere, which the limits paced and left closed; past the 768 it counts as new work, and one the limits then pace is asked again as the row «A node bringing back a session the limits pacing agents held closed» says, below | once more, at once, naming no folder, and only where the first start was refused because the folder its carry's line keeps is gone (`back_here` in `src/node/mod.rs`, by the start's own `lacks_folder`), which is said before anything starts; any other refusal is asked nothing again, and the second ask's answer stands whatever it is | none: nothing is dialled | one more start a bringing back | nothing far; one more start judged by this machine's own node, and one line in its log |
| An agent's carry of a session that failed carries closed and ran again here: the session's own, an orchestrator's order of it, or the one a program on a worker machine's maker asks of its session (`came_back_its_most` in `src/node/carried/on.rs`; the count in `src/node/carried/paced.rs`) | the cell that keeps the mover | nothing: refused by this machine's own node before the session is told | no retry by the node: refused once the session ran here again after 3 (`MOST`) failed carries of an agent's begun within the hour (`WITHIN`), until an hour after the earliest of the last three began, said to the asker as a minute in UTC with its `Z`; a carry is counted by when it began, so one that took the hour to fail counts for nothing, and a noted one dated ahead of the node's clock, as a clock set back leaves one, is counted until an hour past its date, for as long as it is one of the last 3 the node keeps noted of the session by when each began, put behind those 3 by no carry begun before it however many are noted after, so for that long two more the node keeps noted, begun within the hour, hold an agent's carry; a clock set back makes every note kept younger at once by as far as it went back, so the last 3 of a session then hold an agent's carry wherever the earliest is within the hour by the clock as it then reads, ones gone out of the hour among them, until an hour past that earliest, and where that is more than a day on, the minute said, naming no day, comes round before the wait ends and an agent asking at it is held and told the same minute again; a note taken back aside, such a wait ends as the clock comes to it or as the node is started again; where the hour past the earliest, or the whole minute at or after it, is past the last time the node can hold, late in the year 9999, the count holds nothing and the carry goes ahead; a return is noted for each session that left for the failed carry, ahead of the word the node leaves in the handover, so a carry asked once the session's own holder ran it again on that word finds it counted; the note is taken back, and that carry counted for nothing, where the node said no word of the session as the carry failed, where it later takes its word back or finds it gone and the session's done file still stands, and where it asks the session's start and is refused, though the word of that start stands, and a start so refused that the node makes later is noted as it is made; else the note stays: where the done file is gone once the node's wait is over, which a harness leaves as it opens the session's log, though the node may take the word back there; where the word couldn't be taken back; and where the word is left standing and the node starts nothing, since the session still ran here or a hold still named it once the node had looked for it 60 s (`BACK_WITHIN` in `src/node/mod.rs`), the sessions weren't judged anew within 60 s (`JUDGED_WITHIN` there), or the session's harness opens no log on the word of a start that never left, that carry counts toward the 3 for the hour from when it began though no return may follow, which is one carry fewer of that session for an agent in that hour, and a session its person starts by hand in that hour is counted as one that word brought; the person's carries are counted for nothing and asked nothing; the node's own carry to ease its machine is counted, and paces an agent's next carry of that session; an orchestrator's order, of the one session it names, and the carry a program on a worker machine's maker asks of its session are refused as the session's own is, each in words of its own, from 12 December 2026; the look a command asks before it tells any session is asked the count of every session an ordered carry would bring, where an agent asks it (`none_came_back_its_most`), so the command's order of several with one at its count tells none; each order is still asked as it is made and the node holds nothing between the two, so a third failed carry whose return is noted between the look and an order, or a clock set back across the minute a wait ends, leaves those ordered before it told and carried without it, as does a client that orders with no look; the look the command then asks again of those it told says `told` and is asked no count, each an agent ordered having been asked it as it was ordered, and is judged by all else as a look not said so; the count is the session's and not the machine's a carry went to, so three failed carries to one machine also hold a carry of that session to any other for the hour, and a program that moves sessions off a worker machine waits that hour out with the worker machine left standing over its session | none: each asker of a session is told the one minute, and those are the session, the agents that orchestrate its quest and its worker machine's maker's program, each answered by this machine's own node | no ceiling on how often a session is closed and run here again: the count holds an agent's carry by the returns noted before it is judged, and some roads back are noted by nothing, these two among them: a session its person starts by hand on the word of a start the node was refused, before the node makes that start or where it asks it no more, and a session of another failed carry of the quest, given its word as this one fails where nothing has started from its done file, which may run again on that word uncounted; the note and each take-back are judged from what the handover holds and what the sessions' presence says, which the sessions counted may write too, so the count holds for an agent that leaves both as its harness wrote them, and a done file that stands is read as a word nothing ran the session on, which rests on the harness: one that sets it aside after the node looks, or never, has its return uncounted; a carry the node carries on `with` sessions told before it, less than ten minutes before (`TOLD_KEPT_FOR`), is counted from when the earliest of those was told where the task that carried it on is the one that notes its return; what is held is at most four times for each session a return was noted of, in the node's memory alone, a time let go as a fifth of its session is noted or as its note is taken back, and every one at the node's next start, so a node started again, as a switch of its machine's system starts it, has counted nothing, and one stopped between a note and its word notes that return anew where its record keeps the failure as told to nobody | nothing far by the node that refuses, beyond a worker machine it asked before its second judging, which the row of a worker machine asking the worker machine beside says; it asks a worker machine only once its first judging found the session it then named below its count; a program's ask reaches it by its maker's node, which has dialled the worker machine the carry names by then, as the row of a program's carry says |
| A node's look reading its record of carries whole (`carries.jsonl`; `settle_due` in `src/node/mod.rs`, by `read` and `untold` in `src/carry/kept.rs`) | Q6MSGA | nothing: one file read on this machine | no retry: one look a minute reads the record whole, and one more as a session of a carry not yet settled moves (`settle_moved`) | none: nothing is dialled | none by a number: `carries.jsonl` is never trimmed; a minute's look reads it whole; measured 0.16 ms at 99 lines, 4.95 ms at 4,000, 70.8 ms at 40,000 (release build, the read alone); carries grow it and time doesn't: one line a failed carry under a stop, the person's stop of agents' starts, and one more only where a look after the stop is let go asks that carry's start and a stop made since refuses it; a trim is owed when any machine's record passes 10,000 lines; its node says the count in its log once at each start (`say` in `src/node/carried/counted.rs`), so whoever reads a start's log reads it; for that count a start reads at most 16,777,216 bytes of the record, once, and of a longer record says that it is longer and the lines those bytes hold; no trim is written | nothing far |
| A node bringing back a session the person's stop held closed (`keep_held` and `tell_failed_untold` in `src/node/carried/kept.rs`) | the cell that keeps the mover | nothing: one start of its own, on this machine | begun by the stop being let go, which the node reads at its look and nowhere else: none is asked while the stop stands, and a stop that can't be read reads as standing; then once for each time it is let go, at the first look after | none: nothing is dialled | 16 failed carries a look (`TOLD_STOPPED_EACH`), for as long as the start is owed, with no end by a clock (from 13 December 2026; until then for the week a failed carry is looked for from when it was ordered, `settle::LOOKED_FOR`, after which the session rested closed with nobody told); the record holds at once one owed start at the most for each session a failed carry left closed on this machine, and no other number bounds them; while the stop stands each costs its part of the look's one read of the record and nothing more, and once it is let go they are asked 16 a look, each judged by the limits as any start; ended by the start, or by the line that it was told of again, so a refusal other than the stop's or the limits' is asked nothing again; one the stop refuses again as it is asked is kept as owed again and told to nobody, and one the limits refuse then is kept as the row below says | nothing far; one start judged by this machine's own node, one question to the session and one telling of whoever answers for the carry |
| A node bringing back a session the limits pacing agents held closed (`keep_held` and `failed_untold_at` in `src/node/carried/kept.rs`, from 12 December 2026) | Q6MSGA | nothing: one start of its own, on this machine | begun by the limits having room, at a time they said themselves: where they refuse the start that brings a session back after its carry failed, the node keeps beside the carry's line the whole minute at or after when they said there is room (`paced_back` in `src/carry/kept.rs`), and asks that start again at its first look at or after that minute and at none before; one the limits refuse again is told to nobody and owed from the minute they say then, which the node holds in memory and in no line (`OwnFailed` in `src/node/carried/own_failed.rs`, from 13 December 2026; until then a line each time, one a minute at the closest, in a record every look reads whole), so a node started since reads the minute the record keeps, asks once at its first look and is paced again where the limits still stand; the refusal and its minute are one reading of the book (`admit_or_when` in `src/node/starts.rs`, from 13 December 2026), and a refusal of theirs that reaches the node with no minute, or one that is no time, is owed from the whole minute at or after it was refused, 60 seconds on at the most, and asked at the first look from then, one ask in a minute at the most as any, so nothing is left closed by it; while the person's stop stands, or whether it does can't be told, it is passed over, and one the stop refuses as it is asked is kept as owed until the stop is let go and told to nobody | none: the minute is the limits' own, so those paced together fall due together, and the look's 16 and the limits themselves bound what is asked | 16 failed carries a look (`TOLD_STOPPED_EACH`), shared with the row above; one ask in a minute for a carry at the most, since each refusal's minute is past the look that asked, and one more at the first look of each run of the node; for as long as the start is owed, with no end by a clock (from 13 December 2026; until then for the week a failed carry is looked for from when it was ordered, `settle::LOOKED_FOR`, after which it rested closed with nobody told); in memory the node holds a name and a minute for each carry paced again, one for each such carry at the most, lets go of each at the first look that reads it at or after its minute, and holds none across its own start; ended by the start, or by the line that it was told of again, so a refusal other than the limits' or the stop's is asked nothing again | nothing far; one start judged by this machine's own node, and where it comes to anything but the limits' refusal, one question to the session and one telling of whoever answers for the carry |
| A node's look at a told session whose done file is dated before its carry was ordered, as that carry fails before any start (`Shared::dated_before` in `src/node/carried/dated_before.rs`) | the cell that keeps the mover | nothing: one judging of the sessions on this machine, by its own node | no retry: one look for each told session whose done file the handover listed as unstarted ahead of the looks, dated before the carry was ordered as read at its turn, each time the node does of a carry that failed before any start was asked what follows that (`back_failed`), which a node started again does once more, a kept line at a time, of a carry a stopped one kept as failed, where it can stand on whom that line names (`stopped_here`); in one such doing it is made after each session that left for the carry is brought back or held as owed its start, so no bring-back waits on it, though one held as owed is kept so only once the look and the telling are done, and on the started-again road a later line's session waits on an earlier line's look; it waits on no session to end, where a session that left for the carry is waited on 60 s to end (`BACK_WITHIN` in `src/node/mod.rs`), so a session still closing at that look, or one whose done file first stands in the handover after that listing, is said nothing of and rests closed with nobody told where it rests, as each did before this row | none: nothing is dialled | one judging for each such session, and a second where the first isn't made in its 60 s (`JUDGED_WITHIN` in `src/node/mod.rs`), so 120 s a session at the most, one session after another on the task that carried the carry on, which holds what is told of the failure that long; one not judged by the second is told to nobody, and the node's log says so | nothing far and nothing started: one reading of the handover's unstarted done files ahead of the looks and, for each told session listed there, one of its done file at its turn, before its own judging, and for one at rest both once more after it; for each told of, three sentences more to each cell told of the failure, some 500 characters where a person works and some 600 on a worker machine, and the names, and one line in the node's log |
| A node's look to ease its machine, choosing the next carry for a machine its last one failed at (`History::not_failed_lately` in `src/carry/ease.rs`) | the cell that keeps the mover | nothing itself: the carry it chooses is the try, a session closed here and started there | thirty minutes (`REASK`) from when the node last kept the failure, where a carry it made failed at its `start` or its `answer`, a start the worker machine refused outright or answered began nothing (kept as `start-unsent`) among them, or at a `share` whose line says the failure arose `there`, the worker machine never having come to hold the handover though this machine read each done file and its ledger holds each as read (one that ran out on this machine's own read or look says `here` and holds nothing); a `start-unsent` whose line says `unplaced`, this node's placement having answered nowhere for that machine, holds it the same; flat, with no backoff, so a worker machine dead all day draws two carries an hour, and each worker machine held so draws its own two; two bounds end that draw, whichever is reached first: the day's pin (`PIN`), since a session a carry took is chosen by no look again within the day though its carry failed and it runs here again, so the draw ends once each session the looks may choose has been carried; and the day's count (`DAILY`, or what the node is told), which counts every carry the node makes, wherever it goes: one dead worker machine's carries alone do not pass 48 in a day, and the count ends them sooner where a second worker machine is held so (four an hour), where carries go elsewhere meanwhile, or where the node is told fewer; the pin comes first on a machine with fewer such sessions than the count leaves it, and the count first elsewhere; before this row none, so five minutes after the failed one (`COOLDOWN`) the look chose the next session for the same machine; a `start-unsent` whose line says it arose `here` holds no machine by name and every carry instead, by the row below; a failure at `push` or `close`, a `share` that says nothing of where, an `unsaid` step, and a carry refused before it was kept, hold no machine | none: one node's looks alone choose, a minute apart | one carry on its way at a time, twelve an hour and the day's count (`DAILY`, or what the node is told); read at each look from the record of carries, so a node started again holds the same from its first look; other machines are still carried to; it holds its half hour though the session be seen running there after | a session closed here that goes dark there, or is never seen to run, until it is brought back; or one closed here, refused there and started here again |
| A node's look to ease its machine, choosing the next carry after a start this node refused itself (`History::not_failed_lately` in `src/carry/ease.rs`) | the cell that keeps the mover | nothing itself: the carry it chooses is the try, a session closed here whose start this node refuses, so it is begun here again | thirty minutes (`REASK_HERE`, a clock of its own) from when the node last kept a `start-unsent` whose line says it arose `here`: this node refused the start before asking any machine (the person's stop, the limits pacing agents' starts), a carry a worker machine's maker asked of it and the node kept by its own name among them; every carry of the look is held, wherever the next would go, since the stop or the limit refuses the next as it refused this one while it stands; flat, with no backoff, so a node that refuses every start draws two carries an hour, which the day's pin ends once each session the looks may choose has been carried (the row above), and the day's count ends where the node's carries inside the day, these and every other it made, reach it; before this row none, so five minutes after the refused one (`COOLDOWN`) the look chose the next session, twelve an hour | none: one node's looks alone choose, a minute apart | one carry on its way at a time, two an hour and the day's count (`DAILY`, or what the node is told); read at each look from the record of carries, so a node started again holds the same from its first look; a line dated ahead of the look's clock holds until its own time and the half hour | nothing at the far end, which is asked nothing: a session closed here and begun here again |
| The share laying a file another machine sent (`staged_write` in `src/share/disk.rs`) | G2E0EI | nothing: the folder the file lands in, on this machine | no retry: asked once a file laid | none: nothing is dialled | one stat of that folder a file laid, beside the file's own write, flush and rename | nothing asked of the other end |
| A node giving the files an older build laid to their folder's group, as a link first says their quest (`Quest::give_group` in `src/share/disk/for_group.rs`) | G2E0EI | nothing: the quest's folders, on this machine | no retry by a clock: a file left as it was is tried again, and said again, the next time a link first says its quest | none: nothing is dialled | once a quest a link, in the link's look, which waits for it: one stat a named folder of its scratch, one a folder of the quest and one more for each folder between it and the quest's own, and one a file in a folder its group works in, with one open, one stat more and one change of mode where the file lacks the bits. At the largest record home held as this was written, 6,333 files, that is 6,333 stats, and as many opens as files lack the bits, on a machine whose folders their group works in, and one stat a folder on home, whose folders it doesn't. The log's line is one a quest a link at most, and none where no file was given or left: a second link finds none to give, and says only the files left. A named folder of the scratch that is a link is said in a line of its own, once a folder while the program that walks it runs; past 1,024 such folders they are forgotten, and one may be said again | nothing asked of the other end |
| A node telling a quest's sessions that a worker given the quest only to read changed its record there | G2E0EI | nothing: one finding kept as a message on this machine, which reaches its sessions and, as any message does, the other end's; and one line in its log | no retry: the log's line once on a link while the worker stays given the quest only to read, at the first `Holds` on it that names such a file; the finding once for a worker and a quest, kept in this machine's state past the node's life, again only where a link's first such `Holds` names at least twice the files last told, or the mark of a quest given to the worker itself shows another time than as they were told, or after the link found the worker given the quest to write, by a `Holds` or at a look, or given it no longer, at a look, and it was given the quest only to read again | none: nothing is dialled | one finding a worker and a quest, however often the node is started from its second start on a build that keeps it (the first finds nothing kept and tells each once more), one more each time the count told doubles, one more each time the mark of a quest given to that worker itself is written again, and one more each time that worker is found given the quest to write or given it no longer and is then given it only to read again, which this machine's own marks alone do; only of quests this machine itself gave that worker to read; what was told is kept on disk for 16,384 workers and quests, one more letting all go, and where it can't be read or kept nobody is told. Gifts that can't be held are tried once a look on a link and said once a link | nothing asked of the worker; the finding crosses to it as any message does |
| A node taking a quest's lock, the file `.quest.lock` in the quest's folder, to look at a file of its record and write it (`QuestLock::take` in `src/share/lock.rs`) | G2E0EI | nothing: a file made on this machine | tried again each 25 ms while another holds it, for 5 s (`LOCK_RETRY`, `LOCK_WITHIN`), and once more at once where the name came free as the 5 s ended; then the take is refused and what was to be looked at is not written. One met that is left (no plain file, a record dated 30 s back or more than 1 s ahead, its holder gone from this node's own pid namespace; of a record up to 4,096 bytes) is moved aside and the name tried again with no wait. After a refusal: a file that was asked for is waited on and asked again as the other machine next says it holds it; a `Holds` whose deletion was refused has its quest let be and heard again after 60 s doubling to 30 min (`TAKE_UP_AGAIN`, `TAKE_UP_AT_MOST`), a line in the log each time | none | one take a file of a record that a link takes whole, puts beside or takes away, held across the look and the write and by no second link meanwhile, the quest's ledger being held first; the thread that holds it takes it again with no try. A refusal ends the word it came in: 5 s a file sent whole, 5 s a `Holds` however many deletions it names, the ledger held all the while. No count ends it: a lock is refused each time while it reads as held, and whoever holds it, it is taken once its date is 30 s old | nothing far; about 200 looks at the lock's file a refusal; a session of that quest on this machine waits on the node's lock as the harness says, 5 s by 25 ms |
| A node asking a worker for a README it refused where this machine holds none of the quest (`Exchange::passes_over_readme` and `Exchange::keeping_front` in `src/share/exchange.rs`; what was refused is kept by `src/share/readme/refused.rs`) | G2E0EI | nothing: an ask over a link that is up | no wait: a README the worker says is asked for as any file it says is, unless it is the one this machine refused of that quest and worker while this machine holds no README of the quest and its ledger of the quest keeps no state of one, which is passed over, on that link or one made again | none | one ask for each README the worker writes of the quest, and one more of the same README after this node starts again or after `KEPT_MOST`, 1,024, newer refusals, what was refused being kept in memory alone and the oldest let go first; the 1,024 are one list for every worker, so one worker's refusals can push another's out, each of which then costs one ask more. A worker that writes another README is asked as often as it writes one. Where its ledger of the quest keeps a state of a README, as of one held here since or one another machine said it holds deleted, or this machine can't tell whether it holds one, nothing is passed over and the worker's README is asked for as it was before any was kept. It ends as the seat that wrote it mends it, as this machine comes to hold a README of the quest, beside which the worker's is then put and asked for no more, as the quest is the worker's to write no longer, or as it is shared here no longer | each ask has the worker read and send its README whole, no more than 16 MiB (`WORKER_LARGEST`), which this machine hashes, weighs as it would land and refuses, one line in its log a link for each reason; one passed over costs one line in the log a link for each reason |
| A node keeping, in its book of starts, the sessions that name a hold (`Starts::names` in `src/node/starts/lives/names.rs`) | G2E0EI | nothing: the node's own book, told at each judgement of its sessions | no retry: a naming the file couldn't be told is kept in memory, said once in the log, and written when the file is next written whole | none: nothing is dialled | a start keeps 8 sessions at the most (`SESSIONS_MOST`), each an id of 128 bytes at the most, each naming one line of its own appended once, all of one judgement in one write, counted toward the 8 MiB the file grows by before it is written whole, so a start has 8 such lines at the most and one more for each place taken; a ninth session of a hold takes the place of the one of its 8 named longest ago whose presence the node holds no more, by its one line; where the node holds the presence of all 8, or the start began strict, it is kept nowhere and said in the log once of each hold while the node runs; a start that keeps a session whose presence the node holds, on any machine and naming any hold or none, stands past the 2,048 for as long and a day after (`UNNAMED`), among the 40,960 held so at the most (`PAST_MOST`), which go down to 35,840 where they are over, those started or named longest ago first; each judgement looks over every start the book holds, in one hold of the book | nothing far |
| A node told where its sessions' harness keeps its state reading that harness's records as it judges a run another machine's agent asks (`Theirs::listed` in `src/node/spares/theirs.rs`) | G2E0EI | nothing: files on this machine, which the sessions' account writes | no retry: each record is opened once a run, from the folder opened, without waiting and without following a link at its name, asked its length as opened and read no further than 1 MiB (`MOST`); one that says it holds more, or opens as no plain file, is not read, one that fails any of these names nothing, and the next run reads it again | none: nothing is dialled | a run lists 16384 names at most (`NAMES_MOST`), reads 8192 records (`RECORDS_MOST`) and 16 MiB of them together (`HELD_MOST`), every byte read counting; past any of the three it believes none, having read 16 MiB and a byte at most by then, and refuses a run in a tree under the root where the root is believed; each record that reads has the tree it names opened once by the path it names, 8192 at most; a record names 64 sessions at most (`HOLDERS_MOST`), each once, in an id of 128 bytes at most; pi's records are read of the sessions holding one tree, 64 at most (`SESSIONS_MOST`), each once and to 1 MiB at most, so 64 MiB a run that the 16 MiB don't count; the log is told each reason, and each of eight records' names, once an hour at most while it holds (`AGAIN_AFTER`); a node lists and reads the records once more as it is made, opening no tree one names; NOTHING bounds how many runs are judged at once | nothing far: the asking machine waits for its answer as long as the reads take, with no limit of time, the log told once an hour of a listing past half of a bound, and the judging holds one of the node's threads for reads meanwhile |
| The end that made a worker machine reading who was given each quest it serves that machine (`Looks` in `src/share/exchange/gifts_moved.rs`) | G2E0EI | nothing: this machine's own folders of marks under `given`, and the time of the one file its gifts are held by | no retry: the marks are read as the link opens, on a look that first says a quest, on the first look after a quest is given or taken back on this machine, and every tenth look after | none: nothing is dialled | the marks are read at most once a look, a look a second, however fast gifts come; one stat a look a link; a hold of the gifts that wrote nothing, as a gift said again, costs one reading | nothing asked of the worker: a set that changed crosses with what the end shares |
| A node keeping the lines of a shared quest's ledger that a read passed over because one of them doesn't read (`set_aside` and `kept_aside` in `src/share/ledger/since/passed.rs`) | G2E0EI | nothing: one file of this machine's own state, moved under the quest's lock | no retry and no clock: the keep that writes the whole after such a read moves the file of lines to `<QUEST>.passed`, once, and says so once | none: nothing is dialled | one file a quest, at most the size a file of lines may reach, the larger of half the whole's bytes and 65,536 bytes; a file passed over later takes its place, and the ledger's end takes it away; a file that can't be moved is taken away and nothing is kept | nothing asked of the other end |
| A store keeping what the claims folder's files read by their path last held (`Files::bytes` in `src/store/folders/plain.rs`) | G2E0EI | nothing: files of this machine's own store, each ask one stat of its path | no retry: a file read within a tenth of a second of its last change, two seconds where its time shows no part of a second, is opened again at the next ask (`FRESH_FINE` and `FRESH` in `src/store/folders/rows.rs`), and else only where its stamp moved | none: nothing is dialled | 4,096 files (`KEPT_MOST`), each of 32 KiB at the most (`KEPT_LARGEST`): the file past that many empties the keeping and is kept itself, and a longer file is opened at each ask | nothing asked of the other end |
| A store, and a share, keeping the names a folder held as it was last listed: the claims folder's for its ways, and the folders of marks of who was given what (`Files::names` in `src/store/folders/plain.rs`, and `src/share/exchange/given_kept.rs`, which keeps each mark's bytes by `Files::bytes` too) | G2E0EI | nothing: folders of this machine's own state, each ask one stat of its path | no retry: a folder listed within a tenth of a second of its last change, two seconds where its time shows no part of a second, is listed again at the next ask (`FRESH_FINE` and `FRESH` in `src/store/folders/rows.rs`), and else only where its stamp moved | none: nothing is dialled | 4,096 folders' names a keeping (`KEPT_MOST`), the one past that many emptying it and being kept itself; a listing that met a fault at an entry is never kept; the share holds one keeping for each state folder the process was handed, one for a node | nothing asked of the other end |
| A node beginning again the sessions a boot ended (§14) | VTE40Q | nothing: starts of its own, on this machine | one that began, or was refused for its line or because the machine has no folder it names, is asked once a boot; one refused for anything else (no machine takes it now, the hour's limits on agents' starts hold it, a start of it is still going, the node couldn't start what holds it) is asked again while the boot lasts, at the first look that finds what this machine declares or what its own record says a session there would lack changed, else after 1 min doubling to 16 min, with no count that ends it (the line begun or let go, or the boot's end, stops it), paced from the node's memory where the line can't be written; a session that ran in a fence is asked nothing and its line marked in nothing while the person's stop of agents' starts stands or can't be read; while the machine could run no session (a feed it lacks), or its own record doesn't say whether it could (absent, unreadable, or kept by nobody within two minutes), none is asked and no line is marked | none: nothing is dialled, and every ask is at a minute's look | every due line a look, one after another: within one look of one run of the node, the line next after one that began is asked only once a presence of that session on this machine says it runs or 8 seconds have passed, and each other line with no wait of its own; a look a minute, one look at a time, none while under a fifth of the machine's memory is free or its own record says a session would lack a thing or doesn't say | nothing far; the kept lines read whole as a look begins, after each wait on a session it began, for each due line whose session a hold here already resumes, and as the look ends; one start judged and held by this machine's own node for each line asked, which the book of starts keeps a line of where it refuses it; a reading of this machine's declaration and its own record for each line the look comes to start, and one more a look where a line keeps a wait, whichever boot marked it |
| A node keeping, in its book of starts, how a hold a start began ended (`Starts::ended` in `src/node/starts/lives/ended.rs`) | G2E0EI (WT3NC4 wrote it) | nothing: the node's own book, told once of each hold this node began by the thread that waited on its holder | no retry: an end the file couldn't be told is kept on its start in memory and written when the file is next written whole; the log is told of the first such, and once the file takes one again, of how many more it didn't say | none: nothing is dialled | one line of its own appended once for each hold that ended with no session naming it, counted toward the 8 MiB the file grows by before it is written whole, and none for a hold a session named; an end told of a hold the book holds no start of is held only while a start is still landing, 64 at the most (`EARLY_MOST`), each this machine's name, a held id of 8 characters and three numbers; past 64 the oldest goes first, and all are let go once no start is landing; one that goes first is said nowhere, and its start reads as if its hold still stood | nothing far |
| The `start` kind of the daemon interface, listing from the node's book the starts that began a hold (`Starts::records` and `Starts::told` in `src/node/starts/lives/listed.rs`) | G2E0EI (WT3NC4 wrote it) | nothing: the node's own book, read once under its lock | no retry and no clock: the kind's watchers are told once for each start kept that began a hold, once for each end the book keeps, and once for each judgement that lets the newest start of a hold go; a start that failed or was refused, an end the book doesn't keep and a judgement that lets nothing go tell them nothing | none: nothing is dialled | one listing makes a record for the newest start of each hold the book holds, 2,048 within its bound and 40,960 past it at the most (`KEPT_MOST`, `PAST_MOST`), each a held id, a machine's name, a time and, where the start said one, the session it reopens, and how its hold ended once the book keeps that; none is made while nobody asks or watches the kind, and a reader watching its own key `when` its `ended` moves is sent one record | nothing far |
| A node asking what its machine declares of a file that doesn't answer (`Keeper` in `src/declared/keeper.rs`, from 12 December 2026) | VTE40Q | nothing: a walk of the way to this machine's declared file, a read of it and of the file beside it, the walk again, and a look at where each fence's launcher leads, on a thread of its own | no retry and no clock: a reading is asked when one of the node's readers wants it and waited 5 s (`ANSWERS_WITHIN`); one not answered by then is given up on and read as what the file last gave, or as a file that declares nothing where it gave nothing yet. Until that reading answers no second one is begun and no ask by the keeper waits; the first ask after it answers keeps what answered and reads the file anew, waited the same, so a file that answers past 5 s each time holds one ask 5 s at each reading begun of it. A fence's launcher and an act's words go by the keeper too, judging its reading's walks for the accounts they trust and taking a launcher's program where that reading found it to lead: of what the file last gave while it is silent, and refused where it gave nothing yet. A sprout asked at the node's own socket goes by the keeper too and takes a file that gave nothing yet as not known: an agent's is refused and told to sprout again, which begins no second reading and waits on none while the file is silent, and the person's begins and is said in the node's log as moved by no rule. A take's judging doesn't go by the keeper: it reads on the thread that asks and waits for as long as the file is silent. A test build waits 120 s by the same const, so that a slow machine fails no case, and no case holds the 5 s | none | one thread for the one file a node keeps, for as long as that file stays silent, however many ask; the one ask that meets each silence holds the keeper's lock for those 5 s, so an ask on another thread, the node's serving thread behind a blocking one among them, then waits up to 5 s behind it, once a silence and once more at each reading begun after an answer; a line in the node's log as it gives up, one at the first ask an hour or more after the last while the silence lasts, and one as the file answers. A machine that can start no thread reads on the thread that asks, waited by nothing, and says so | nothing far: no machine but this one is asked |
| A served kind's folder that isn't there, awaited (`made_or_after` in `src/served/mod.rs`; one watch kept from 11 December 2026) | VTE40Q | nothing: a watch of the nearest folder there above it, on this machine | ONE watch of the folder above is kept until the folder is there: a look 20 ms after each change it hears (`SETTLED_AFTER`), and a look each 60 s with none heard (`AGAIN_AFTER`), since a folder mounted over the one watched or left behind by a rename says nothing to its watch. A look makes no watch anew unless the nearest folder there is another or no longer the same folder; before, each change above and each 60 s with none made a watch anew, for as long as the node ran. Where the folder is there and can't be watched, no folder above it can be, the watch ended by itself, or the wait made its watch anew eight times with no 60 s of quiet between (`ANEW_MOST`), as where a program swaps the folder above for another over and over, 60 s and a new try | none | one watch a served kind whose folder isn't there | nothing far: a few stats a minute and, on a Mac, one stream of file events for the whole wait, where it was a new one each minute. Where the folder above is written all day it looks up to fifty times a second for as long as the folder isn't there, each look a few stats, where before each was a watch made anew |
| A parked cell woken by what it senses (`src/node/sensing/rousing.rs`, from 11 December 2026) | J181AW | nothing far: one question in the node's own store, then the park's own wake file | no retry: a wake whose file can't be written is said once in the log and not tried again, the question standing for the cell's next start; a later move wakes it again. A cell is woken at most once in 120 s (`WOKEN_APART`), whether or not it ran and parked again between, and that wake names every unit that moved since the last. Only a cell the gathering holds as parked, its park standing and its holder or host running, is woken, and only by a move the node's own reader, the person's own login or, on a worker machine, the machine that made it said, never one a worker machine's lane said until one of those says the change holds what the lane said. The question goes to one address the park's own marker says it answers to, or for a park the node kept the presence of the one that presence goes by, the cell's own among them or else the first, and none is asked where that one is not letters and digits alone | 0 to 30 s a wake (`DRAWN_WITHIN`), drawn afresh from a fresh hash seed | one wake a parked cell each 120 s: a move thirty parked cells sense (a main's) wakes them over 30 s, about one a second; the draw doesn't widen with the count, so three hundred are about ten a second, each a pi begun again, and nothing here holds how many begin at once beyond it | nothing far; here, one question kept and one file written a wake, and the pi a host starts again for the cell |
| A session's glimpse of what a daemon on a machine serves (`Glimpse` at the worker socket and frame 36 of a link; Glimpses, The Socket; written 15 December 2026 and said by no node yet) | J181AW (KP0L6A wrote the word) | nothing of its own: the link that stands with the machine named, and there one connection to the daemon's socket, which is given 1 s to take it | no retry by any node: one ask, one watch read for 5 s at the most and three lines; the asking node gives up 15 s from the ask and lets go, which hangs the far node up on its daemon; a glimpse refused or late is the session's to ask anew | none | a session has one out at a time and begins one no sooner than 2 s after its last began, so one session costs a daemon no more than one connection in 2 s; a node reads 4 at once in all and an end answers 2 over one link, each refusing the next at once and holding none to wait; nothing read is kept by either node, and its log says one line for each of eight kinds of refusal and each daemon given, again an hour on, so at most 8 × (daemons given + 1) lines an hour | one connection to a daemon and one watch paced at 2000 ms, for 5 s at the most, and 262144 bytes of lines at the most back over the link; at 4 at once a daemon holds at most 4 watches more than its own readers'; the node keeps a map of refusals said of at most 8 × (daemons given + 1) entries, each dropped an hour on, and for each hold whether it has one out, dropped as it ends, and when it last began one, dropped 2 s on |
| The table of senses read again as its file is rewritten (`src/node/sensing/table.rs`, from 15 December 2026) | J181AW | nothing: one file on the node's own machine | no retry and no clock: a watch of the folder the file lies in tells as a change there names the file, or names nothing, and the file is read once then, before the gathering waits again; a read that can't take the table shuts every unit, as one at the start does, says why once, and the next change reads it again. A file of the Nix store, which nothing rewrites, is not watched, nor is one whose folder can't be watched, which is said once as the node starts | none | one read of the file, 16 MiB at most, for each gathering a change comes before: changes many times a second read it once a second at most (`GATHERED_EVERY`), since the watch's tellings fold into one | nothing far; where the table moved, one judging of the node's receptors, as at its start |
| A worker machine's reader saying how it stands as a receptor (`ReceptorSays` at the worker socket, `src/node/worker/receptor_said.rs`, from 16 December 2026) | J181AW (KP0L6A wrote the word) | nothing far: one connection to its own machine's node, which writes one file in its own receptors' folder | no retry: the reader says once a round, and a say refused or late is said anew at its next round, a refusal noted once by the reader as news; a node from before the ask refuses it whole | none | a source is said at most 12 times within a minute from its first say (`MOST_A_MINUTE`), and at most 32 sources within one (`MOST_SOURCES`), the next refused at once and held to wait by nothing; the node's log says the say once a minute a source | nothing far; here, one record of 1 KiB at most written a say, and a map of at most 32 sources, each let go a minute after its first say |
| A link's look for the end of the hold a park naming no wake parked in (`parks::ended` and `Ended::moved` in `src/link/presence/told/parks.rs`, from 13 December 2026) | 20JEF4 | nothing: this machine's own folder of holds | no retry. The ends are read only where a park of this machine's own that no pi host keeps names no wake, its process gone and its word saying no end, so where none stands no file is read. Where one does, they are read once for each reading of presence and each change of that folder, however many links ask (`FOUND`, shared by every link): one listing of the folder, and each `*.ended` in it read, 64 KiB at most each (`READ_MOST`) and 512 at most (`KEPT_MOST`), each kept 7 days (`KEPT_FOR`). While such a park is not yet found ended, each link looks at when that folder last changed once a look, 1 s apart (`LOOK_EVERY`), and a change says its presence again, which reads the ends again | none: nothing is dialled | one reading of the ends for each reading of presence and each change of the folder, shared by every link; one look at the folder's time a link each second while such a park waits, ended once its hold's end is found | nothing far; here, one listing of a folder and at most 512 small files read, 32 MiB at the most |
| A sprout asked of a node from before a sprout said what was typed or that the person is behind it (`before_word` and `below_before_word` in `src/main/sprouting.rs`, and `sprout_asked` in `src/main.rs`, from 11 December 2026) | VTE40Q | nothing: the worker socket of its own machine's node, or that node's own socket, on a connection of its own | at most two asks more, one for each of `typed` and `behind` the ask said, each at once and with no wait, only where that node refused the ask as one it can't read, naming one of those keys, and the ask said that key: such a node began nothing by it, so the next ask, the same without that key, is one it takes or refuses for the other key alone. Each pass takes one key out of the ask, so the loop ends by itself. Never on any other refusal, on no answer or on one that isn't JSON, and never a fourth ask: the last ask's answer is the command's | none: one command asks at most twice more, of its own machine | two asks more a command | nothing far; at most two lines that node read and refused before it counted any start |
| The taints one sprout says its work tolerates (`keys_refused` in `src/sprout/left_out.rs`: 32 keys, `KEYS_NAMED_MOST`, each in 64 characters, `KEY_NAMED_MOST`) | WT3NC4 | nothing: the command judges it before it asks either socket, and a node at its own socket and at a worker socket before it reads who asks | no retry: a sprout past either figure is refused once, the count judged first, in words that end on the call that names a key | none | 32 keys a sprout and 64 characters a key, whoever asks | nothing: no start is asked of any machine; a socket that refuses one says one line of it in its node's log, `a sprout is refused at a worker socket: WHY` or `at the node's socket`, under 500 bytes in a realm named in 200 bytes or fewer and naming no key, as it does of a sprout refused there for its words, its cell or its quest; the node's own socket says that line of every sprout it refuses before any start is asked, all counted as that socket's one kind with those early ones: one refused by a code or for its quest says the clause that stands for the refusal, one of seven fixed strings each under 100 bytes (the six of `RefusedAt::coded` a sprout is refused by, and `RefusedAt::NO_QUEST`), and one that failed says the failure's own words, of no bound in length, a fallen task's among them; of each of four kinds of line, those two, `sprouted nothing` and `a run is refused`, 60 are said in the hour from its first, each kind counted apart by its process (`RefusalLine::MOST_AN_HOUR` in `src/lines/refusal.rs`), then one line under 200 bytes that at most one a minute is said until that hour ends: past sixty, a line of the kind is still said whole once sixty seconds have passed since the last one said (`RefusalLine::THEN_ONE_EVERY`), and the others go unsaid, so at most 59 more in the hour, 121 with the bound's own two; and, with the first said once it has ended, one under 200 bytes of how many went unsaid; a node started anew says 60 more; a start another node hands on is not judged |
| A session's end, said in a hold that starts that session again, held by the node and not written (`src/node/worker/restarts.rs`, from 12 December 2026) | VTE40Q | nothing: no dial and no ask; a read of this machine's folder of holds, and of the command named for the hold beside its record where one stands (`<id>.next`, `<id>.again`, `<id>.resume`, each through no link and 8 MiB at the most, and each before the record; from 13 December 2026), as the end is said, and at the looks the node already makes as what is held changes and each minute | no retry and no clock of its own: the end is held on its connection and written as it was said at the look that finds its hold ended, parked, asked to end or its holder gone, or starting with a command that names that session no more (a holder keeps the command it chose in its record before it takes a naming away, so a look between the two finds one), or 5 min gone since the end was FIRST said (`END_HELD`, five minutes of its own from 16 December 2026: the judgement at 45 s that a session is not presenting, the row below, says and ends nothing), and as its connection closes with its presence standing for no hold, or another session presents in the hold; an end said again keeps the first's time, so a program that keeps saying it is waited on no longer; a look that can't read the folder of holds settles none, so the 5 min do not bound it for as long as that lasts; the end of a session that left for a carry is not held at all: one whose done file, in this machine's handover of the quest its presence names, says it left within 15 min (`LEFT_WITHIN`, a carry's own `PATIENCE`), read as the end is said, so a carry's close waits on nothing here | none | one end held a connection, in the node's memory alone, so a node started again holds none; of a carry it keeps nothing, the done file being the session's own | nothing: no machine but this one is asked; for as long as the end is held on a connection that still holds the session this machine's link says the session as living: until the first look after the 5 min, and looks come as what is held changes and each minute, so 6 min at the most where the folder of holds can be read |
| A node's judge of a hold's program in which nothing presents (`src/node/worker/unsaid/judge.rs`, with `unsaid.rs` and `stands.rs` beside it; the bound, its look and the record's word from 16 December 2026) | WFWFK9; VTE40Q, who keeps the folder, takes the row by 23 December 2026 or WFWFK9 keeps it | nothing: no dial and no ask; a read of this machine's folder of holds and of the presences its store holds, a word in the session's record and in its store, and findings said to cells through its own store | no retry. ONE COUNT of 45 s (`NOT_PRESENTING_AFTER`), of a session whose connection closed with its presence standing: from the close where its hold then runs a program, else from the look that first finds the hold woken; and of a session the node before this one left in a hold that still runs a program, its close seen by that node or by none (`unsaid/before.rs`, from 16 December 2026), from this node's first look, which notes it once a run of the node and writes nothing: the presence is taken up as one whose connection closed at that look only where nothing presents by the judgement; a parked hold counts nothing, as a holder waiting its turn reads, and a park ends the count. THE LOOK IS A TIMER OF THE WAIT'S OWN and no pace: one task at the most a node, armed as a count begins (at a close, and at the look made as what is held changes) for the earliest judgement that waits, and put down when none does; it makes the look the node makes as what is held changes, so from the close or the wake to the judgement is 45 s and the time of that look, under 60 s; before this row the look came each minute and the bound was five (`UNSAID_AFTER`). A count already over waits on the node's other looks, so a look that judges nothing is not made again at once. At the judgement the session's record says `not-presenting` (to the store as `gone` is) and its own web is told, once a close; the word is taken back on no timer, as a connection from that hold presents, and at the look that finds the hold parked or ended, which comes as what is held changes. The telling waits as it did: on a reading that holds the session's presence, five minutes more and no longer, and on its hold's pace, one finding a hold in five minutes (`PACE`, both), what the store refused of it told again once that pace is over. A hold this node started in a fence since the node began, in which nothing ever presented, is counted the same 45 s from the look that first sees its program run, and its start's asker by the book of starts is told once; one older than this run of the node, or said of no fence, is not counted. The judgement ends nothing and begins nothing: an end a session said is still held five minutes (`END_HELD`, the row above) | none | one task a node; one word a session's record; one finding a close to each of the hold's starter and owner by the book, the orchestrator the session named, and 32 cells of its own web at the most (`TOLD_MOST` in `unsaid/web.rs`: the living sessions the book says it started, then those that name it as orchestrator, then those of its quest), the rest counted in the log; one finding a hold in five minutes; a notice of 239 characters at the most as written (`MOST` in `unsaid/notice.rs`; one told again carries the node's line that it is beside it); all kept in the node's memory, so a node started again counts anew, from its own first look, what the node before left in a hold that runs, and tells again what that node told; of a close it never saw it tells the judgement alone, and nothing of one let go as another session presents or its hold parks | nothing far: no machine is asked; each cell told reads one finding, and each machine linked hears the record's word as presence moves, twice a judgement at the most, as it is said and as it is taken back |
| A held program begun again by its own holder (`src/hold/holder.rs`): one that quit though nobody asked it to (code `UNASKED`, 79, or `UNASKED_BELOW`, or killed by `UNASKED_SIGNAL`, USR2), one that parked with its own wake file standing, and one whose pi host is gone (code `GONE`, 69) | VTE40Q | nothing far: one start of the program on this machine; a parked one a word woke waits its node's turn first, so a word to every session starts a few at a time, and one begun again at once waits none | an unasked quit at once, up to 3 within 60 s of the newest (`UNASKED_MOST`, `UNASKED_WITHIN`), whatever ran between; one more parks it, saying why in its window and its journal, and a key or a wake gives it as many again, so one that runs 20 s or more each time is begun again for as long as it lasts; a host gone, 15 s doubling to 120 s (`GONE_AGAIN`, `GONE_AGAIN_MOST`), back to 15 s after a run that lasted 120 s, or at once at a key, a focus or a wake; a park with its wake file standing as it ends, at once, and one whose wake file is written after it parked, at the holder's next look, one a second (`WAKE_LOOK`), the file taken as it is read either way, so one wake begins one run. NOT BOUNDED: a program that writes its own wake file and parks again is begun again at once each time, since only an unasked quit is counted, so a program that does so in a loop starts with no end | none | NONE across holders: each counts its own program alone, and none counts the others on its machine | nothing far; here, one process begun a try, and for a host gone one join of that host a try |
| A node keeping the joins told it of the conversations a pi host on its machine holds (`Uncounted` in `src/node/uncounted.rs`, from 13 December 2026) | VTE40Q | nothing: no dial and no ask; one file of its own, `joins-<realm>.json` beside `carries.jsonl` | no retry and no clock: the file is written whole once as such a join is taken, before its answer, once as one leaves, and once as what the node can't count of a conversation is let go, which it looks for only as it reads a hosted session's sprout while it holds any such. It is written once more as the node refuses a join, other than an agent's, that names a conversation hosted on its machine and not yet kept as untold, and once as one so kept before any presence said a host holds it is first held: at most 256 such conversations are kept, each by a key and an id of 512 bytes at the most, and a join refused past either is one write that marks every conversation hosted there, after which a refused join writes nothing more until the machine starts again. A write that fails takes the file away and is tried again only at the next of those. A join owed to the process that told the node before is waited for by nothing: its process tells it after its own wait (the two rows of a join telling its node), or never, and then its conversation is said no count of until it ends | none | one write a join taken, one a join left, of a file naming at most the 256 joins of its machine's own a node keeps and, from 13 December 2026, the 256 views from other machines it counts beside them (a join that says `afar`: 64 from one machine at the most, one past either bound refused at once in words, and asked again by nothing), 256 more it owes, and each conversation it reads as untold, which hosts held as a node found no file or more than 256 were owed, or which a join it refused named: 256 of those at the most, each by a key and an id of 512 bytes at the most | nothing far: no machine but this one is asked; the write is made under the node's lock, so an ask of the node waits behind it for as long as the folder it keeps its own files in takes to answer |
| A store keeping what a node said a session is stuck on (`Kept` in `src/store/stuck.rs`, by `Store::say_stuck` and `Store::put_presence_stuck`; from 14 December 2026) | VTE40Q | nothing: no dial and no ask; kept in the store's own memory beside the presences it reads | no retry and no clock: this node's own word is said to its store at each look and each judgement of its sessions while it finds one stuck, and the store tells its readers only where the word moved; another machine's word is taken with a put of that session's presence and stands until a put of it says none or its presence is let go | none | one word a session whose presence the store holds, another machine's of 1024 bytes as JSON at the most (`MOST`): one past that is not kept, its presence standing without it, and the log says so once while it stays past. A word whose presence this machine's own is written over, or whose file a hand takes from the folder, stays in memory, read by nobody, until its machine puts the session again. Nothing of it is written to a disk, so a node started again holds none until each is said again | nothing far: no machine but this one is asked; a link carries the word, as the two rows below say |
| A link saying what a node says a session is stuck on, beside that session's presence (`Said::after` in `src/link/paced.rs`, `End::stuck_moved` in `src/link/presence/told/stuck.rs`; from 16 December 2026) | VTE40Q (EVB1B5 wrote it) | nothing: a frame over a link that stands | no retry and no clock of its own: a word that comes, moves or is taken back sends its session's presence once, whole, when 10 s have passed since the link last said that session (`PACE`), so at once of one quiet that long; a word that moves again inside those 10 s goes as it reads when they end | none | one whole presence a session in 10 s at the most for its word, however often the word moves; the end that hears it keeps one word a session in memory until a presence says none or the session ends, and its store keeps one of 1024 bytes at the most, as the row above says | a whole presence where a patch would have gone, some kilobytes a session, and one put of that presence into the hearing machine's store |
| A dialled end's watch of its own node's records of the sessions, for what the node says each is stuck on (`mirror` in `src/link/presence/told/stuck.rs`; from 16 December 2026) | VTE40Q (EVB1B5 wrote it) | nothing far: its own node's socket, in the daemon interface, one connection an end | one watch asked as the end starts; where no node answers, the node refuses the watch or the watch ends, it is asked again after 2 s, doubling to 60 s (`FIRST_WAIT`, `LONGEST_WAIT`), and after 2 s again once a watch gave its first answer. While none stands the end tells no session stuck, said once in its log | none: a machine holds one such end for each link dialled to it, a few, and each asks only its own node | one connection and one watch an end, a line of 64 MiB at the most (`LONGEST_LINE`), a longer one ending the watch; one word a session of the machine kept in the end's memory | nothing far. Its own node says every session's record whole once as a watch begins, some kilobytes a session, then only the records whose `stuck` or `here` moved, once a second at the most |
| A node reading the messages its store holds that it lacks, by sixteen readers at once (`src/node/abreast.rs`, from 13 December 2026) | VTE40Q | nothing: no dial and no ask; small files of this machine's own store, one a message | no retry and no wait: a message that can't be read is left out, as it was, and that read doesn't ask for it again. Only a read that lacks 512 messages or more (`ALONE_UNDER`) is made by 16 readers at once (`READERS`), the read's own thread among them, each taking the next message none has taken; fewer are read one after another, as every read was. Such a read is made as the node starts, of the 50,000 newest at the most (`KEPT_MESSAGES`), and at a rescan, which has no clock of its own: one comes as the store's watch overflows or fails, rescans told together are one, one read runs at a time and any asked while it runs are one more after it, and a rescan opens only what the node doesn't hold, so it makes readers only where 512 or more of those newest are not held. The 15 threads beside the read's own end before it answers, so a node that stops waits on no more than it did; where the machine gives no thread for one more, the read goes on with those it has, said once in the log | none | 16 reads at once of one read, and one read at a time a node | nothing far: this machine's disk is asked 16 small reads at once where it was asked one |
| A sprout asked again under its asker's own name for it, at the node's own socket (`once` on a `"Sprout"`, laid on its start in `src/node/sprouted.rs` and held by `src/node/once.rs` as a start's is; from 13 December 2026) | VTE40Q | nothing more than the first ask reached: an ask again under a name whose start is landing or landed asks no machine and starts no holder, and one whose start was sent to another machine that answered nothing asks that machine alone | no retry by the node: its asker asks again, and each ask under a held name is answered the start that name began, waiting on that start while it lands and then, as any sprout does, 120 s for a session of it to be present (`SPROUT_PRESENT_WITHIN`; 180 s more where it carries a zone). A name is held 3,600,000 ms from its start (`LANDED_FOR`), the hour a start counts; one whose start failed or was refused is let go, so the next ask tries afresh, but for one sent to another machine that answered nothing, which is asked there again as a start's is; one that started and showed no session keeps its name for that hour, and its refusal says so. A node started again holds no name and refuses, within the hour, one its book says landed | none | 4,096 names held at the most (`HELD_MOST`), the oldest ended let go first; a name is 1 to 64 bytes (`NAME_MOST`) | nothing far: an ask again under a held name is one read of the node's memory, and its wait for a session to be present is the node's own watch |
| A bidding kept at the node's own socket (`"Bid"`, taken by `src/node/bidding.rs` and held by `src/node/bidding/kept.rs`; from 14 December 2026) | EBA482F1 | nothing: one write of the node's own file, `biddings-<realm>.json` | no retry by the node, and nothing asks again: a bid refused is answered why and kept nowhere, and its surface asks again only as the person presses again. A bidding stands 30 days from its `at` (`STANDS`); one gone is a review held for the person, never one posted | none | 4,096 kept at the most (`MOST`), the one bid longest ago let go first | nothing far by this ask: what stands is handed to the node's links, which tell it (the last of these rows) |
| A bidding a link heard, handed to its node (`"Bidden"`, taken by `src/node/bidding/heard.rs`; from 15 December 2026) | EBA482F1 | nothing: one write of the node's own file | no retry by the node: one refused is answered why and kept nowhere. One that says it was bid more than 300 seconds past the node's clock (`AHEAD`) is not kept, since it would stand over every bid made after it where the clock is right; what is lost is that bidding until a clock is set and it is told again, the review held for the person meanwhile | none | the 4,096 of the row above | nothing far: the node asks no machine, and tells no machine one it was handed: it is kept with the machine that told it and handed to no link. A link's end asks it (the row below), in the node's own process or as the end of its link with the machine that made it |
| A link's end giving its node each bidding it heard (`to_node` in `src/link/asks/biddings.rs`; bounded from 15 December 2026) | EBA482F1 | nothing far: one ask of this machine's own node a bidding, over its socket, from the node's own process for a link the node keeps and from the end's own for one the machine that made this one dialled | no retry: each is asked once, in the order told, and one the node keeps none of is counted by why (`Unkept`) and said in the log at its why's first, its tenth and each ten times as many, so N the node keeps none of write 4 × (1 + ⌊log₁₀ N⌋) lines at the most | none | 64 waiting (`WAITING_MOST`), each 4,096 bytes as JSON at the most (`LONGEST`), so 262,144 bytes a link; one told past either is dropped, said once a link | nothing: the other end is asked nothing and answered nothing |
| A link's end telling the other end each bidding its node keeps (`woken` in `src/link/asks/biddings/told.rs`, handed them by `kept_beside` in `src/node/bidding.rs`; from 15 December 2026) | EBA482F1 | the other end of each link the node keeps in its own process: one frame a bidding, read there by that end's node alone | no retry: each is sent once as it stands, every one bid at this node that stands as the link opens and each bid after. The node hands its links that list only as what was bid at it changes: twice for each bid at its socket at the most, as it is kept and where one a link brought takes its place or the 4,096 push it out, so no machine's telling sets how often the list is handed. A link that drops sends them all again as the next opens; the node that hears one keeps it only where it was bid later than the one it holds, so one sent twice changes nothing | none | 4,096 frames as a link opens at the most (`MOST` in `src/node/bidding/kept.rs`), each a bidding as the node's file lays one out, the end holding the one list its node handed last | one line read and, at an end the other machine dialled, dropped, said once a link: such an end gives its node none yet |
| An arrangement kept at the node's own socket (`"Arrange"`, taken by `src/node/arrangements.rs` and held by `src/node/arrangements/kept.rs`; from 15 December 2026) | EBA482F1 | nothing: one write of the node's own file, `arrangements-<realm>.json` | no retry by the node, and nothing asks again: an ask refused is answered why and kept nowhere, and its surface asks again only as the person presses again. One that stands never lapses; an ended one holds off an older one only while it is kept | none | 1,024 kept at the most (`MOST`), standing and ended together: past that the one ended longest ago is let go, and where none is ended the new one is refused and said; 32 paths an arrangement at the most (`PATHS_MOST`) | nothing far by this ask: what was made here is handed to the node's links, which tell it (the last of these rows) |
| An arrangement a link heard, handed to its node (`"Arranged"`, taken by `src/node/arrangements/heard.rs`; from 16 December 2026) | EBA482F1 | nothing: one write of the node's own file | no retry by the node: one refused is answered why and kept nowhere. One that says it was made more than 300 seconds past the node's clock (`AHEAD`) is not kept, since it would stand over every ending made after it where the clock is right; what is lost is that arrangement until a clock is set and it is told again, each request held for the person meanwhile | none | the 1,024 of the row above | nothing far: the node asks no machine, and tells no machine one it was handed: it is kept with the machine that told it and handed to no link. A link's end asks it (the row below), in the node's own process or as the end of its link with the machine that made it |
| A link's end giving its node each arrangement it heard (`to_node` in `src/link/asks/arrangements.rs`; from 16 December 2026) | EBA482F1 | nothing far: one ask of this machine's own node an arrangement, over its socket, from the node's own process for a link the node keeps and from the end's own for one the machine that made this one dialled | no retry: each is asked once, in the order told, and one the node keeps none of is counted by why (`Unkept`), apart from the biddings', and said in the log at its why's first, its tenth and each ten times as many, so N the node keeps none of write 4 × (1 + ⌊log₁₀ N⌋) lines at the most | none | 64 waiting (`WAITING_MOST`), each 49,152 bytes as JSON at the most (`LONGEST`), so 3,145,728 bytes a link; one told past either is dropped, said once a link | nothing: the other end is asked nothing and answered nothing |
| A link's end telling the other end each arrangement its node keeps (`woken` in `src/link/asks/biddings/told.rs`, handed them by `kept_beside` in `src/node/arrangements.rs`; from 16 December 2026) | EBA482F1 | the other end of each link the node keeps in its own process, where its hello says `arrangements`: one frame an arrangement, read there by that end's node alone | no retry: each is sent once as it stands, every one made at this node that it keeps as the link opens, ended ones among them, and each made after. The node hands its links that list only as what was made at it changes, so no machine's telling sets how often the list is handed. A link that drops sends them all again as the next opens; the node that hears one keeps it only where it stands over the one it holds, so one sent twice changes nothing | none | 1,024 frames as a link opens at the most, or the more the node's file listed as it started (`MOST` in `src/node/arrangements/kept.rs`), each an arrangement as the node's file lays one out, the end holding the one list its node handed last | one line read and, at an end the other machine dialled, dropped, said once a link: such an end gives its node none yet |
| A node telling its log why a session's mission is not kept (`Told` in `src/node/missions.rs`) | VTE40Q | nothing: no dial and no ask; lines in this node's own log, said at the judgements of its sessions that the node already makes as presence moves | no retry and no timer of its own: a line is said, held back or let go only at a judgement. A session and a way are said once while the node holds that session's presence; a session whose presence went and came back failing is said anew no sooner than ten minutes (`ANEW_AFTER`) from the last line said of it, and the line that says the table is full no sooner than ten minutes from when it was last said. What was said of a session is let go at once by a whole reading that lacks it and left no presence's file out, by none that came up short, and where whole readings leave a file out, once they have lacked it for those ten minutes, so a file that never reads holds a session's place ten minutes past its presence. All of it is counted on the clock the judgements read and kept in the node's memory alone, so a node started again says each once more | none | 1,024 sessions held as told of at once (`TOLD_MOST`), one past them neither kept nor said and the log told that it is full; 1,024 more that left, each for ten minutes from its last line, those told longest ago forgotten first; and 512 lines of why in any ten minutes over every session (`WHYS_MOST`), since a session's id and how many it writes under are its writer's: one past them is held back with its session's place kept, said at the first judgement at which it may be where its session's presence still fails that way, the one held back longest first and of two held back at once the one whose session's id sorts first (a way stays owed from when it was held back for as long as its session is kept, so a why held back after each of the 1,023 other sessions held was turned through the 37 ways a mission fails in waits for 37,851 whys, 74 times ten minutes or some twelve hours), and that holding counted once in a line that says how many were held back, itself said once in ten minutes. The count is of holdings, not of sessions and ways: within one run a session forgotten and back whose why is held back again is held anew and counted again; a node started again counts anew each why it holds back; and a holding no line had counted as its node stopped is counted in none, so across a restart the lines can count too many or too few. So in any ten minutes the log is told at the most 512 lines of why, one of that count and one of the table being full, whatever is written under however many ids (`src/node/tests/missions_told.rs` and the folder beside it, where each number is written by hand) | nothing far: no machine but this one is asked; while a line held back may be said, or a session went unsaid for want of a place, each judgement reads again the mission of every presence listed with none |
| An ask at a node's socket while the node reads the messages its store held as it started (`src/node/before_read.rs`, from 11 December 2026) | Q6MSGA | nothing: the node's own socket and a worker's | no retry and no clock of the node's: an ask that reads the kept messages, or names a word the node doesn't know, waits for that read's end, however it ends, and is answered once, in its turn on its connection; the asker's own bound stands, and one that gives up is let go at once, its ask not done, as the socket says its end is closed whole (on Linux; elsewhere as the read ends). Six words are answered at once: `Present` on the node's socket, `Presence` on a worker's, a link end's `Keeps` and `Guarded`, asked before its hello, and its `StartedBy` and `Returns`, each of those two asked for 5 s at most. The end asks `Keeps` once, connecting within the 20 s it waits for its node, a look each 250 ms (`REALM_AWAITED` in `src/main.rs`), each read and write of the ask bounded by what was left of those as it connected and by no less than one look; it asks `Guarded` once as it starts, the ask whole within half of what is then left of the 20 s, half a look at the least and 4 s at most (`HEALTH_WITHIN`), its answer as long again and 64 KiB at most, and each time after the same with 4 s for the ask. An ask of either that fails is not tried again | none | none: each ask that waits is one task holding its connection and no lock, as it held a place in the socket's backlog before, and an asker that tries again through a long read leaves nothing held behind a try it gave up | nothing: no machine but this one is asked |
| A node reading how a sprout's program ended before a session of it was present, to tell its asker the last line it drew (`kept_whole` in `src/node/proved.rs`) | WT3NC4 | nothing: one file in this machine's own folder of held sessions | no retry of any ask: the file is read again each 250 ms (`LOOKED_EACH`) while it says `unread` or was written under 500 ms ago (the holder's `LAST_WORDS`), for 2 s at the most (`LOOKED_FOR`), nine reads; a file that reads whole ends it at once, and one that won't read again or is never whole is told as no line. Once for each such sprout, inside its own answer | none | nine reads of one file for a sprout that failed, each on a thread of the node's blocking pool; the sprout's asker waits half a second to 2 s longer for its refusal | nothing: no machine but this one is read |
| A lender minting a token it feeds (`due` in `src/lend/lender/feeds.rs`; a feed's `every_s` bounding a token that says an `exp` too from 12 December 2026) | 3FF1KI | the feed's own command, a program of the lender's machine named whole; what that program dials is its own | no clock of its own: a mint is looked at as a hand is made (`EVERY`, 600 s, a worker). One is made when none is held, the token held runs out within 2 h (half its life where that is less), or its feed's `every_s` (600 s at least, `EVERY_AT_LEAST`) has passed since its mint; one that failed is tried no sooner than 300 s on (`TRIED_AGAIN_AFTER`), the token held fed while it stands | none | one mint at a time a node (`minting`), each 30 s at most | whatever its program asks of the token's maker: one mint a feed each `every_s` where it says one, and about one in 22 hours for a token of a day whose feed says none |
| A session's presence going over a link (`Said::after` in `src/link/paced.rs`; what the person waits on, or said of himself, let off the pace from 12 December 2026) | 20JEF4 | nothing: frames over a link that stands | no retry: a presence goes again at once where its leases, holder, starter or return moved, or what a far end routes it, wakes it or authorises it by (`ROUTED`, `ACTED_ON`), or what the person waits on of it, or said in it of himself: its `wants`, `wanting`, `looks` or `person` (`WAITED_ON`); else, where what a far end reads moved, no sooner than 10 s after it last went (`PACE`); else on the 60 s refresh (`REFRESH`), 10 min to a worker (`WORKER_REFRESH`) | none | one presence a session a link in flight; a field goes off the pace only where one session says it of its own, never every session of a machine at once: `code`, which an install moves for all of them, stays paced. A session's `footer`, the status line it says in parts for a viewer to draw, has no pace of its own: a far end told whole reads it, so it goes on `PACE` as the `step` of a session at work does, and a worker is told none of it, as none of `strip` (`LAUNCHER` in `src/link/presence/told/interest.rs`), so a change of it alone sends a worker nothing, but of a session a viewer on that worker shows (the row below). A worker's link to an end that has yet to say its machine tells it whole, and there it is unread as `strip` is (`WORKER_UNREAD`, from 12 December 2026), so a change of it alone waits `WORKER_REFRESH`; nothing in the node bounds how often a session writes one, and the harness's main 004c9bbd says its parts no oftener than once in 5 s (`SAY_EVERY_MS` in `extensions/status-line-widget/parts.ts`). Nothing in the node bounds how often one session moves the four: in the harness at b721332d (`lib/mesh/peer.ts`), `wants` and `wanting` move as a want of that session is raised or settles, one a kind, and `wanting` also as a sense of it is said or lowered, never at a step; by XL4N3E's read (1c9ed4f2), `looks` moves as the session lays a look or one leaves, and `person` at the person's own word | one frame, read into the far end's rows of the session |
| The sessions a worker's viewers show, said over a link (`Frame::Watched`) | 20JEF4 | nothing: a frame over a link that stands | no retry and no clock: whole as the link comes up where any is shown, whole again at each change of the set; a link that ends is told it whole by the next | none | 8 ids a frame, one of more refused whole, and an id past 128 bytes counted and left out; a named session's `footer` goes on `PACE`, 10 s, as the row above says of an end told whole | one set an end, in memory, gone with the link; a frame that moves the set has the end judge each session it tells once more |
| A named act asked again of the machine that runs it (`src/acts.rs`; held apart by `src/acts/apart.rs`, from 12 December 2026) | the cell that keeps the node's acts (CGFUHT wrote the hold) | nothing far: the words the machine declares for the name, run as its node's own account; what those words reach is the machine's configuration's | no retry and nothing queued, by the node or on the way: an ask while one of its name runs is refused at once, and so is an ask made fewer than the `apart_s` whole seconds its machine declares for the act after the last run of it this node began ended, or after this node started where it has run none, its refusal saying the second to ask it again at, at which an ask runs, and, where it counts from a run, to look again first, since that run may have mended what the ask met. What is kept is in the node's memory alone, one time an act, the end of its last run, and is let go at the node's next start, which is why a node started again counts each act from its own start | none: every asker refused in one wait is told the same second, so however many ask then, one begins and the rest are refused for the act running; a cell that looked again first, as its refusal said, and found the fault mended asks nothing | one run of a name at a time a machine; for an act that declares `apart_s`, no run begun sooner than that many seconds, one to 4294967295, after the last ended, a start of the node counted as an end, so one run begun by a node in any `apart_s` seconds whatever asks or restarts there are. Three things it doesn't bound: a machine in two realms runs a node for each, and each holds its own; a run its asker let go of is ended for the node then, though what its command started as another account runs on; and a run still going when its node stopped is unknown to the node after it. A clock set forward shortens one wait by as much, and one set back lengthens none past `apart_s` from the first ask after it. An act that declares none is bounded by the one at a time alone | the act's words run once, on the machine that declares them |
| A link's far end looking at whether the build it runs is still the one installed (`replaced` in `src/install.rs`) | the cell that keeps the crate's top-level files | nothing far: at each look one read of the folders its search path names, on its own machine; and, only at a look where that path names another build than the end's own, one start there of the `mycelium` the path names, asked which build an end started now would run as (`mycelium ssh --runs`) and given what a login sets and nothing else of the end's environment; and of its machine's state folder one file, in `ended-for/`, named for the name its link key bears: read once as the end starts, as any plain file is read here (16 MiB at most, `MOST` in `src/plain_file.rs`), and written once as it ends for a build, well under a block, holding the build it ran as, the build it ended for and a count | no retry: a look each 60 s (`LOOK_EVERY`), the first 60 s after the end began, and a look missed while the process was held is not made up; the program asked is given 10 s to say (`SAID_WITHIN`) and 8192 bytes to say it in (`MOST_SAID`), and is ended past either. It is asked again at every look for as long as the path names another build and it says the end's own, as a worker machine's does once its node has taken a build: one start a minute an end, for as long as that link stands. An end that can't say which build it runs looks at nothing. One started as the build the end before it ran as, which ended for the build this one comes to end for, says so once in its log, with what mends it, and stays before it ends for that build again: 2 minutes from its start after one such end, twice that after each more in a row, 60 minutes at the most (`stays_after` and `STAYS_MOST` in `src/install.rs`), a look that hears any other build ending it at once; what starts an end may name a build by a path of its own whatever the search path names, so such a link ends at 2, 4, 8, 16 and 32 minutes and then once an hour for as long as both stand so, and a mended key's command is run by the end started after the next ending | none: each end counts from its own start | one program asked at a time an end. Nothing bounds how many ends on one machine look in one minute, one for each link dialled to it: a build installed there ends each of them at its next look, 60 s on at the most where none was missed, and 10 s more where the program is that long in saying | nothing while it stands; where it ends, as it does where the program says another build or says nothing, its dialler dials again by its link's own loop above, at that row's cost, once for each link that ended |
| A node writing the list of the machines made for agents again, waiting for the list's lock (`rewrite_at` in `src/made/agent_machines.rs`) | the cell that keeps the book of the machines made | nothing far: a lock on a file of its own machine, `agent-rooms.lock` beside the book, and `agent-machines.lock` where the list of that name stands | tried again each 50 ms (`LOCK_EVERY`) while something else holds it, 20 times more (`LOCK_TRIES`), so 1 s; then the write is refused in words that name the lock and end «ask again», and the node asks nothing again itself | none | 1 s a write: a machine named waits 1 s at the most; one taken out 2 s, a write for each list that stands; and a naming judged again once written and then refused takes its name back out, so 3 s. The wait of an ask at the socket is off the threads its node answers asks by | nothing far: the lock is held by whatever else on the machine writes the list, or by another write of the node's own |
| A maker's program saying what it did to a machine it made (`mycelium made`, `src/main/made_said.rs`; the node's side in `src/node/made_said.rs`; from December 2026) | FCF1K1 | this machine's own node's socket, never another machine: one connect and one line | none: said once after each stop, start and release that succeeded, and once more, at once, where the command ends 75, the node having answered nothing, so twice at the most for an act; nothing in mycelium asks for it | none | one ask a saying: the command gives the connect 2 s, then what is left of them to the word and the same again to its answer, 4 s at the most, inside the 5 s its maker's program gives each saying; neither the command nor the node asks again; the maker's program may say a word the node didn't answer once more, at once, so twice at the most, one line each to this machine's own node; a word lost is said by the way in as the node next dials the make, which is its next start where no link to the make is kept | nothing far: a read of the node's book of makes, two where a release is said of a place no make stands at, and for every word one listing of this machine's processes to judge who asks |
| A make dialled on its maker's word that it started (`Shared::started_said` and `Shared::linked_once_more` in `src/node/made_said.rs`; from December 2026) | FCF1K1 | the make's provider's program, as any dial of a machine this node made | none: at once, as the word is taken where nothing keeps the make linked, or as what keeps it linked ends on a dial that says the machine stopped | none | ONE dial a word where nothing keeps the make linked and no dial of it is on its way; none for a word said while a dial is on its way, a starting node's own of a make its book holds standing among them, or while this node's own asking of the provider to start the make is unanswered, which dials it once; where what keeps the make linked runs still the word dials nothing, that loop dialling as its wait ends, 60 s at the most where the machine linked ever and 600 s where it never has, and ONE dial more where a dial of that loop says the machine stopped within 60 s of the word, sent as that loop ends. Either dial ends as any does: one that says «stopped» again is dialled no more until the node starts again, a start is asked of its provider or its maker says «started» again | a login and a `mycelium link`, once |
| A make dialled once this node's own asking had its provider start it again (`Shared::started_again` in `src/node/placed/stopped.rs` and `Shared::dial_started` in `src/node/made_said.rs`; from December 2026) | FCF1K1 | the make's provider's program: once to start the machine (`PROGRAM start PLACE`, given five minutes), then as any dial of a machine this node made | none of its own: one asking a machine at a time, which each start that would take the machine rides while it is unanswered, and after it ended well until the machine links; the dial comes at once as the asking ends well where nothing keeps the make linked, and where what keeps it linked runs still, as that loop's wait ends, 60 s at the most where the machine linked ever and 600 s where it never has, against the 300 s a start waits for a link (`LINKED_WITHIN`), so a start of a make that never linked, left to such a loop, goes on to a make | none | ONE dial an asking where nothing keeps the make linked and no dial of it is on its way; none where a dial of it is on its way, where what kept the make linked is letting it go, or where a later make of its name is booked at another place; where what keeps it linked runs still the asking dials nothing, and ONE dial more comes where a dial of that loop says the machine stopped within 60 s of the asking's end, sent as that loop ends | one run of the provider's program, then a login and a `mycelium link`, once |
| A machine's measure reading the disk its node shares with another account (`WorkDisk::read` in `src/facts/work_disk.rs`, held to its bound by `Reads::within` in `src/facts/work_disk/in_time.rs`; from 15 December 2026) | DU4LUY (FCF1K1 keeps the facts) | nothing: this machine's own folders | no retry: read once each time the machine is measured, on a thread of its own, and waited for 1 s (`WITHIN`); past that the measure says no `work_disk`, and each measure after says none at once and begins no read, until one finds that read ended and reads the disk anew | none | four system calls a read where one disk holds both, its home's facts read and its node's data home opened, read and closed, and one more, the disk's size, only where it is another disk than its home's; no read begun for a data home while one of it is known to be out, and the list of them held to look, to note and to tell alone, never while a read is waited for: measures made at once in one process each begin a read and wait for their own, side by side, and where more than one isn't done in time each is known as out from when it is late, and none is begun while one known so is out. So a disk holds as many threads as measures were made of it at once and never more: the node's own, one for each link end, and one for each asking of its machines answered apart, which is four at once from the sessions' account (`READS_AT_ONCE` in `src/node/worker/reads.rs`) and from the node's own socket as many as its runtime's blocking threads, 512, the node setting no number of its own. A read still waited for is known to nobody, so one late only after a read made beside it was found ended is an outage of its own, and the log can say a read has ended while that one is out still; kept between measures is where the answer of a read that is out comes and, for each data home a read of which wasn't done in time, when the log was last told so and how many went untold since | nothing far: a disk of this machine's that doesn't answer holds each measure made of it at once 1 s, side by side, and no measure after them; the log is told as a read isn't done in time and as that read is found ended, and of one data home no more than that in 600 s (`BETWEEN`): a read that isn't done in time sooner after one told, or beside one that is out, is counted for the next line and its end goes untold, so a disk that answers late every time costs the log two lines in ten minutes and one that never answers costs it one. Its home's disk, read beside it, has no bound of its own |
| A machine told to empty saying that a session that stays has ended (`SETTLED_AFTER` and `History::read_ended` in `src/carry/ease/empties.rs`) | DU4LUY | nothing: this node's own looks at its own machine | no retry: a row says `ended` once the node's looks have read the session as ended for 600 s on end; a look that reads it otherwise between begins them again | none | one map in the node's memory (`ended_since`), keyed by session id, holding at most the sessions a look sets apart on that one machine, and rewritten whole each look | nothing far: a machine reads empty ten minutes later than its last session is first read ended, and a node started again counts anew |
| A node judging whether it is the one to stop and start machines (`Looks` and `acts` in `src/facts/stops_and_starts.rs`; from 15 December 2026) | Q6MSGA (FCF1K1 keeps the facts) | nothing: the machines' records its own store holds, read at each look of the loop that calls it | no retry and no clock of its own: a machine's `looked` is silent once this node has seen it stand unchanged 180 s (`HEARD_WITHIN`), by this node's steady clock and never by the instant said; one met and not yet seen to change holds this node from acting until it changes or the 180 s pass; a record that leaves the store is forgotten 180 s from the last look that held it; the node listens, the one to act on nothing, 180 s from its first look | none | a name, four instants and whether it says the word still, a machine that has said it and whose record the store holds or held at a look inside the last 180 s, and the instant of the node's first look, in memory, gone with the node; 180 s more costs three minutes longer that a node gone silent is waited on with nothing stopped or started by the next by name, and three minutes longer that a node just started acts on nothing while its store holds the record of a node long gone; one that hears no other acts once it has looked 180 s | nothing far. Two nodes that don't hear each other both act, each first by its own store: a machine stops only on its own word, so they are kept from one machine, and at worst four machines come at once and twelve start in an hour |
| A follower's watch saying what it would stop, empty or start by the pack's held verdict (`Unbroken::take` in `src/balance/would.rs`; from 15 December 2026) | GEC99M | nothing: no dial and no ask; a part of the line the follower already keeps each minute, and nothing is stopped, emptied or started by it | no retry and no timer of its own: counted only as a line is kept. One fewer is said of a machine once it has been held of that machine in every line for 1,200 s (`QUIET_SECONDS`), by the lines' own `at`; a line that holds nothing, holds that they stay, names another machine, says no time, is dated before the one it follows or more than 150 s after it (`MISSED_SECONDS`, one line missed) begins the count again, and so does one in which that machine holds sessions where it held none, or none where it held some, or holds none with a core or more taken (`IN_HAND`). One more is said in the line that holds it | none | none: one machine's name and one time held | nothing far |
| The end of a link telling its log which keys of a machine's record it read as none said (`told` in `src/facts/misread.rs`; from 16 December 2026) | FCF1K1 | nothing: no dial and no ask; a line in its process's log, which for the end of a link that came in is carried to the log of the machine that dialled it | no retry and no timer: one line of a machine in 600 s (`BETWEEN`), by this process's steady clock, told as a record of that machine is heard; each key noted meanwhile waits and is named once in the next | none | 64 machines at once (`MOST`), each by the name its link knows it by, kept in the process's memory and begun again with it. In a node, whose dialled ends share one list: 384 lines an hour at the most whatever a realm's machines say, six an hour of one machine, and one more machine is told nothing of until one of the 64 has had no line for 600 s. The end of a link that came in is a process of its own, so its list is that link's: one line as the link is made and one in 600 s after, and over all the pace of the dialler's own redial (2 s doubling to 60 s, the rows of a node's link and of a worker's link beside: 60 an hour of a link that never stands), into the dialler's own log; no peer dials faster than that. A line names the two machines and keys alone, this build's own words, twenty at the most, and never a word a machine said | nothing: no frame is written, no file is, and the record is kept as it was read |
| A node keeping what a machine says it reaches, and telling its log of a word by its shape (`src/facts/reached.rs`, `said_shape` in `src/facts/known_here.rs`; the bound from 15 December 2026, the list from 16 December 2026) | FCF1K1 | nothing: a record its link heard | no retry: read once as the record is | none | 64 networks a record (`MOST`), the first by name, each named in 64 bytes at the most (`LONGEST`) with `true` or `false`; the rest is left out and reads as unknown. The log is told once an hour of each shape a word came in and of each thing left out, each line this build's own words, on a list of 64 lines an hour of its own (`SHAPES_SAID`) that spends none of the eight a state unknown here is told by (`UNKNOWN_STATES_SAID`); the key is named in the machine's own line (the row above) | nothing: the record is kept without what was left out |
| A machine's measure telling its log why a file it reads a commit from is not read: the commit file of its sessions' harness (`says_harness_fault` in `src/facts/built_from.rs`; the list its own from 16 December 2026) and the system's two files (`says_fault` there) | FCF1K1 | nothing: files on this machine, read once each time the machine is measured | no retry and no timer of its own: a line is told once in the hour that begins at its list's first line, by this process's steady clock | none | two lists that share nothing, each of eight lines an hour (`HARNESS_FAULTS_SAID`, `FAULTS_SAID`), so sixteen lines an hour of the three files at the most in one process, which keeps both in its memory and begins them again with itself. A node is one such process; the end of a link that measures the machine itself, where its node is silent, is another and keeps lists of its own, so sixteen an hour for each of them. The end of a link that came in is a process a link, begun again with its lists at each redial, at the dialler's own pace of redial, and its lines land in the log of the machine that dialled it (the row of `told` in `src/facts/misread.rs`, above). Of the harness's file each line is a kind of fault; where a way out of its build ends is said in the line, escaped and as long as a path may be, the word of whoever writes where a link of the build leads, and is no part of what a line is counted by, so a way moved to another end is no new line. A ninth kind within the hour is told at the first measure after the hour turns where it stands still, so up to an hour late and never lost while it stands. Whoever writes where a link of the build leads chooses the kind of fault among more than eight, and spends none of the lines the system's two files are told by | nothing: no machine is asked |
| A node's look, as it starts, at the link it was told its sessions' harness stands at (`Stood::within` in `src/facts/built_from/at_start.rs`; from 16 December 2026) | FCF1K1 | nothing: one reading of a link on this machine and one look where it leads | no retry: one look a start, waited for a second (`WITHIN`); past it the node says in one line that no answer came and starts all the same; a look that ends with no answer is said as that at once | none | one look and one thread a start: a place that never answers holds that thread for as long as it doesn't and the start a second for its look and as long again for its first measure (the row below), and no other look is begun until the node starts again. The one line it says holds, of a link that leads to nothing, the link's first hop: the word of whoever may write the link, in quotes, escaped, and as long as a path may be or, escaped, up to six times that. A measure's own reading of the link is held to a bound of its own (the row below) | nothing: no machine is asked |
| A machine's measure reading the link its sessions' harness stands at and the commit file of its build (`BuiltFrom::starts_under` in `src/facts/built_from.rs`, through `Reads::within` in `src/facts/work_disk/in_time.rs`; the bound from 16 December 2026) | FCF1K1 | nothing: a link and a file on this machine | no retry: one reading a measure, on a thread begun for it, a link there or not, and waited for a second (`WITHIN` in `src/facts/built_from/at_start.rs`); past it the measure says nothing of what its sessions start under and goes on. A reading done late is let go and the next measure begins another, at no pace, so a place that answers past the second each time says nothing for as long as it does and holds each measure that begins a reading a second | none | no reading of a link begun in a process while one is known to be out, and a measure made then waits for nothing. Measures made at once in one process each begin a reading and wait for their own, side by side, the list held to look, to note and to tell and never while a reading is waited for; where more than one isn't done in time each is known as out from when it is late, and none is begun while one known so is out. So a place that stops answering holds the measures made of it at once a second each, as many threads as they were and never more, who makes them and how many at once being as the work disk's row says. The log is told as a reading isn't done in time and as it is found ended, and of one link no more than that in 600 s (`BETWEEN`), the readings between counted in the next line; a reading no thread could be begun for, or that ended with no answer, says nothing, and the measure tells the log nothing of it. Each of these is of one process, with a list of its own that begins again with it: a node is one, the end of a link that measures the machine where its node is silent another, and the end of a link that came in a process a link, whose lines land in the dialler's log. The list is this file's own, so a work disk not read in time holds no reading of the link | nothing: no machine is asked |
| A machine's measure reading its power supplies and its accelerators' drivers under /sys/class (`supplies` and `accelerators` in `src/facts/sys_class.rs`, through `KeptFor::or_read` in `src/facts/kept_for.rs`; Linux alone) | FCF1K1 | nothing: folders and files of this machine's kernel | no retry: a whole listing is kept and said again to each measure made less than 30 s (`KEPT`) after its reading ended, by the kernel's clock that goes on through sleep (`CLOCK_BOOTTIME`), and read anew by the first measure past that. A listing that isn't whole is said as it was found and not kept, so the next measure reads again, at no pace, as every measure read before but one measure at a time: supplies that couldn't be listed, an entry or a file past reading of a supply other than a peripheral's own, a supply that says no kind (one caught as it came or went), a card that says no driver, and a machine that lists no accelerator | none | one reading of each in 30 s in a process where the listing is whole, however many measures are made and by whom: the place is held while a reading is made, so measures made at once as a span ends wait for one reading and take what it found, however long it took. A listing that isn't whole is read by each measure in line, one behind another, so the last waits for as many readings as measures were ahead of it. A reading that never ends therefore holds every measure made after it in that process, where before each measure read for itself and one that hung held only itself. The cost is a word that old: `power` and `accelerators` up to 30 s and their reading's length behind what the kernel says. Each is of one process, as the rows above say of theirs | nothing: no machine is asked |
| A node's dry look at what it would stop or start among the machines that cost money (`Shared::looks_to_stop_and_start` in `src/node/stops_starts.rs`; from 15 December 2026) | GEC99M | nothing: no machine and no provider is asked; it reads its own store's machines and sessions and one file of its state folder | no retry: a look each 60 s (`LOOKS_EVERY`) on every node, which reads the word's file and nothing more where the word is off. Where it is on, the node is the one to act on nothing for 180 s from its first look (`HEARD_WITHIN`, begun anew each time the word comes), a machine met and not yet seen to change keeps the node from being the one to act, 180 s at the most from meeting it (the same, the row above), and its log is told of the looks it stood back at once in 600 s at the most (`STOOD_BACK_SAID_EVERY`), whatever machines they were | none | off: one open of a file that isn't there, a minute. On: one measure of this machine, one reading of the realm's balance and one line of some 170 bytes appended, with eight names of 64 bytes at the most where machines are unknown, a minute; a megabyte a day at the most (`DAY_HOLDS`), a line past it let go, and a fortnight of days kept; in memory a name and a count for each machine unknown since its last line of standing back; a line of the log names eight machines at the most and counts the rest, and one says a line isn't kept as keeping fails or mends, and one that its word isn't taken or wasn't read as that changes, each one a look at the most | nothing far |
| A node telling its log that a look's line wasn't kept (`Unkept::told` in `src/carry/easing/unkept.rs`) | DU4LUY | nothing: no dial and no ask; a line in this node's own log | no retry and no timer: the first line that isn't kept is told, and no other for 600 s (`BETWEEN`), by this process's steady clock; each that isn't kept meanwhile is counted, and the next told after says its own reason and that count | none | one time and one count in the node's memory, begun again with it: six lines an hour at the most, whatever the pace of its looks; the keeping itself is tried again at no pace of its own, each look keeping its own line | nothing far: why a line between wasn't kept is said nowhere, so a reason that changes inside the 600 s is learned with the next told; a count that stands when the keeping mends is told only by the next line that isn't kept, and by none where none follows before the node ends |
| A test of a machine's measure holding a read of the work disk, or of the link its sessions' harness stands at, until its case frees it (`until_freed` in `src/facts/tests/says_its_work_disk/gives_up.rs`; in tests alone) | DU4LUY | nothing: a thread of the test's own | no retry: the read waits to be freed by no clock, as its case ends; one not freed within 30 s (`GIVES_UP`), by the real clock, gives up aloud and fails its case by name | none | one wait of at most 30 s for each held read, on a thread that ends with it | nothing far: a measure that waits for its read without end costs its case 30 s and a failure, where it hung the run; a machine a test measures from nowhere waits 30 s for its work disk where its own waits 1 s (`Sources::reads_within`), so a busy builder's second decides no case |
| A follower counting its realm's health each minute, for its node to serve (`VITA_EVERY` in `src/main/vita.rs`, `follow` in `src/vita/followed.rs`; from 16 December 2026) | 8DVZ25 | nothing far: its own machine's node at its own socket, on one connection the ten lists a count is made of, each narrowed to the fields counted, then on one more a list of the count the node serves | no retry: a count each 60 s (`VITA_EVERY`) from when the last began, the next at once after one that took 60 s or longer; each answer is waited for 4 s (`SWARM_WITHIN`), and a minute the node gives no count is kept as a count of no numbers that says why, never asked for again within its minute. A follower that ends is begun again after 30 s by its unit (`RestartSec`, and `ThrottleInterval` on a Mac, in `modules/mycelium/home.nix`) | none: one follower a machine, of its home realm alone, on a machine that takes the home module (`mycelium-vita`), so two machines of one realm each count their own node and nothing puts them out of step; a worker machine a provider makes runs none | eleven asks a minute. Kept of each count: one line of some 2 KB in its day's file and the latest whole, a few megabytes a day; 14 days' files stay (`DAYS_KEPT`) and an older one goes as the first count of a day is kept | nothing far: no frame and nothing asked of another machine. What it costs is here, on the node's one thread, which answers nothing else meanwhile: a count took 0.19 to 0.57 s of a worker's node holding 194 cells on 16 December 2026 and, on the bench's node, 0.58 to 2.16 s at 2,000 cells and 5.9 to 49.3 s at 15,000, once a minute; each line says what its count took (`followed.took_ms`) and `mycelium vita --day` the day's slowest, so a node that grows slow by it is seen in its own record |
| A session writing its quest's run table, which a worker's node then takes home (`createBeside` in `harness/extensions/observability-workflow/beside.ts`; the pace from 16 December 2026) | XL4N3E | nothing: a file on its own disk beside the quest's record and, on a worker, a copy laid in the quest's outbox there, which home's node takes | no ask of a far end. On its own disk one write starts over three times at the most where another session wrote the table meanwhile (`WRITE_TRIES`), under a lock of this machine's own asked for again each 20 ms (`RETRY_MS`), taken once more on a worker to lay the copy; a write that leaves the table as it found it lays no copy. Before the pace, a write at every run recorded: one worker's table was taken home 71 times in ten minutes on 16 December 2026. Now a write goes at once only where the loaded extension asked for none in the last 60 s (`KEEP_EVERY_MS`): the runs recorded meanwhile go in the one write a timer makes as the 60 s end, no later than 60 s whatever the clock says, or as the session ends | none: each count of 60 s runs from its own last write, so sessions write in step where their runs end together, and where they end together, as when a host stops every conversation it holds | one write in 60 s for each loaded copy of the extension and each quest its waiting runs were recorded on, and one more as its session ends; a session reloaded or begun again starts a copy whose first write goes at once. Each lays the table whole, 2000 rows at the most (`SHARED_RUNS_MOST`) | one table whole for home's node to take for each write on a worker |
| A refusal made because its asker is a worker, counted in this machine's own folder under a lock (`locked` in `src/unlike.rs`, from 16 December 2026) | SNA2A6 | nothing: a lock on a file of this machine's own, its realm's `unlike.lock` in mycelium's folder | the lock is tried 20 times, 1 ms apart (`LOCK_TRIES`, `LOCK_EVERY`), on the thread that refuses, so 20 ms at the most; past them the count is let go, said in the log once a process, and the refusal is answered as it was. No clock: nothing is written but as a refusal is made | none | one count a refusal, by the node at its worker socket and by each link's end, a process of its own where another machine dialled it; the lock is held for one read and one write of a file of a few kilobytes, with no sync | nothing: no frame is written and nothing is asked of any machine. What it costs is here: an answer that refuses is up to 20 ms later where another process holds the lock, on the node's one thread where the node refuses; a count let go is one the day's figure lacks, and a machine that loses power may read the day as nothing counted |
| A session's harness saying a refusal it made itself, for its node to count (`Says` in `src/node/worker/unlike.rs`, from 16 December 2026) | SNA2A6 | nothing: one line on the connection the session's presence already holds at its own node's worker socket | no retry and no timer: the harness says a refusal once, as it makes it. One hold has a kind counted twice a UTC day at the most (`SAID_MOST`, one under the bar of 3), by the node's own memory; the next is dropped and answered so | none | two counts a kind a hold a day, each the row above's one read and one write; a node from before the ask answers that it is none, and the harness says no more to it | nothing: no frame is written and nothing is asked of any machine. What it costs is here: a kind one hold alone meets never passes its bar by the harness's word, so the need it would raise waits for a second hold or for the node's own count; a node that starts again lets each hold be counted twice more that day |
| A node counting what it itself takes of its machine (`keep` in `src/itself.rs`, read by `read` in `src/facts/own_node.rs`; from 16 December 2026) | MRQ8Q7 | nothing: its kernel's clock of its own process, two files of its kernel's folder, the tallies and presences of its own store, and its own state folder | no retry: one count as it starts and each 60 s on (`COUNT_EVERY`), whatever the count before read, one that ran late moving those after it and never bunching them; its state folder sized after its first count is kept and after each 60th on (`SIZED_EVERY`), and no more once it held more than a sizing looks at, said in its log once; a count that can't be kept is said in its log once, and again only once one was kept since | none: nothing is dialled | 61 counts kept (`COUNTS_KEPT`), written whole each minute, and once more after a sizing, to one file beside its socket, under 20 KB however large the counts have grown; a sizing looks at 2,000,000 entries at the most and says no size past them (`MOST_SIZED`); each measure of the machine for its realm reads that file whole, 64 KiB of it at the most, and a file whose newest count is over 180 s from the reader's clock, behind or ahead, says nothing; a link whose tally counts none received is taken as up where its mark says it stood within 600 s (`STOOD_WITHIN`), and of the links with one machine the two that began last are held as read (`LINKS_HELD`) | nothing far of its own: no frame and no ask; a machine's record is longer by its `node`, under 300 bytes, each time it is said. On its own machine a count is one read of a clock, two reads of `/proc`, the store's kept reading of its machines' rows and one read of a tally's file for each machine it links with or keeps a row of and, for a tally that counts none received alone, one of that link's mark, the store's shared reading of presences, of which only this machine's own are read for what they say, and one write; a sizing is one look at each entry under its state folder, once an hour, and what it takes is counted with the node's own |
| A node that looks reading the file that arms it (`armed` and `Arming::take` in `src/node/stops_starts/armed.rs`; from 16 December 2026) | IYHOH0 | nothing: one file root laid on this machine, `/etc/mycelium/stops-and-starts` | no retry and no timer of its own: read whole at each look of the row of the dry look above, each 60 s (`LOOKS_EVERY`), and only while the word in the node's state folder has it look; kept by no look, so the file taken away, a name taken out of it, or that word taken away ends the node's acts at the next look, 60 s at the most, with no restart | none | one open of a folder and one of a file a look, 65,536 bytes read at the most (`ARMED_HOLDS`) and 512 names taken (`NAMED_MOST`), a file past either not taken; the log is told once as the arming changes, never at a look that reads the same, and a line names eight machines at the most and counts the rest | nothing far |
| An armed node asking a provider to stop a machine its look says to stop (`due`, `Acting` and `Shared::asks_stop` in `src/node/stops_starts/acts.rs`; `stop` in `src/made/stop.rs`; from 16 December 2026) | IYHOH0 | the provider's program of a make this node's own book holds standing, or the one provider the node asks for a machine the arming file says the place and asker of: `PROGRAM stop PLACE`, told whom the machine was made for; no machine is asked anything | no retry: an asking begins at a look, each 60 s, whose line says to stop a machine the arming file names, which its watch says only once one fewer has been held of that machine 1,200 s on end with no session on it and under a core taken (`QUIET_SECONDS`, the row of the watch above), and only where the node is the one to act. As it is made it is judged anew: the machine's own record must be said within 90 s (`SAID_WITHIN`), 60 s ahead of this node's clock at the most, and with what this node holds of it say nothing is there, or the machine is left up and no program is run. The program is given 300 s (`STOPPED_WITHIN`) and ended with its asking past them. A machine is asked of again no sooner than 1,200 s after its last asking ended, however it ended (`ASKED_AGAIN_AFTER`): stopped, left up, not this node's, refused by its provider or given up on. Nothing is tried again inside that | none | one asking at a time a node, so one provider's program at the most; its watch names one machine and holds it 1,200 s first, so three machines an hour at the most are stopped by one node, and a machine left up costs one judging in 1,200 s. In memory: the name asked and, of each machine asked in the last 1,200 s, when its asking ended, gone with the node, which then asks of nothing until its watch has held one fewer anew, 180 s of listening and 1,200 s at the least. A line of some 150 bytes an asking in the day's file of the looks, let go where the day's file is full, and two lines of the log an asking | one stop of the machine by its provider, which keeps its disks: its link ends and the home node reads it stopped. What it costs: the machine is judged by the record it last said, 90 s old at the most, and by no ask it answers in the act, so a start, a run or a carry another machine lands on it between that record and the stop, 390 s at the most and two minutes as a rule, is cut by the stop and its work kept on the machine's disk until it is started again; a machine stopped stays down for no set time, and is started again by the first start that only it would take (`start_on_stopped` in `src/node/placed/stopped.rs`), which waits the two to four minutes its node takes to answer; two nodes armed that don't hear each other may both ask one machine stopped, the second a stop of a machine stopped already; and an armed node stands back for a node that only looks dry and is before it by name, so then nothing is stopped |
| An armed node reading the file that says how it empties a machine (`emptying` and `Hands::with` in `src/node/stops_starts/empties.rs`; from 16 December 2026) | IYHOH0 | nothing: one file root laid on this machine, `/etc/mycelium/empties` | no retry and no timer of its own: read whole at a look of the row of the dry look above, each 60 s (`LOOKS_EVERY`), and only at one whose line would empty a machine the arming file names; kept by no look, so the file taken away has the node empty nothing from the next look, 60 s at the most, with no restart, an emptying then under way running to its end | none | one open of a folder and one of a file at such a look, 65,536 bytes read at the most (`ARMED_HOLDS`), and the path it names 1,024 bytes at the most (`PATH_LONGEST`); the log is told once as why the node empties nothing changes, never at a look that reads the same | nothing far |
| An armed node emptying a machine its look says to empty, and stopping it once it is empty (`landings`, `Emptied`, `Shared::asks_empty` and `Shared::stops_emptied` in `src/node/stops_starts/empties.rs`; from 16 December 2026) | IYHOH0 | the program root's file names, run on this machine as the node's user, which asks this node to give each quest of the machine's sessions to the landing machine and to carry each session there; then the provider's program of the row of the asking to stop above | no retry: an emptying begins at a look, each 60 s, whose line says to empty a machine the arming file names, which its watch says only once it held that verdict 1,200 s on end (`QUIET_SECONDS`, the row of the watch above), only where the node is the one to act, root's file says how and the machine is this node's to stop. The program is given 7,200 s (`EMPTIED_WITHIN`) and ended with its emptying past them; how often it asks a session again is its own (thirty times round, a minute apart, at the most). A machine is emptied again no sooner than 1,200 s after its last emptying ended, however it ended (`ASKED_AGAIN_AFTER`). A machine the program emptied is first asked stopped at the look 120 s after its emptying ended or later (`SETTLED_AFTER`), before any other asking, and again no sooner than 1,200 s after its last asking ended, judged as any asking is; it waits so 5,400 s at the most from its emptying's end (`STOPPED_WITHIN`), and for no longer than the arming file names it, the node is armed and nothing stays on it but what passes of itself (a carry on its way, a session handed on, a machine not heard, a record gone old) | none | one emptying at a time a node, beside one asking to stop, so one program and its four carries at the most (the program's own bound); a machine cordoned for 7,200 s and 5,400 s more at the most, and then given work again. In memory: the name being emptied, when each machine's last emptying ended, each machine cordoned and each emptied with when, all gone with the node, which ends the program with itself. On disk: the program's state under `empties/` of the folder of the looks, its file of what stayed 4,096 rows at the most by the program's own bound and read whole, 4,194,304 bytes at the most (`STAYED_HOLDS`), at each asking to stop; a line of some 200 bytes an emptying in the day's file, 1,000 bytes of the program's last words at the most where it ended badly (`SAID_MOST`), and three lines of the log | for each session on the machine, one gift of its quest and one carry to the landing machine, which costs the session no turn and is refused by one in a turn; new work kept off the machine left, by a cordon this node alone holds, until it is stopped or left up. What it costs: all its sessions are sent to one landing chosen by one reading, so a landing that fills leaves the rest where they are; the machine is left up, with its cordon lifted, wherever a session stayed, the program ended badly or a path that may be needed stayed, so a machine half emptied costs as before and holds fewer sessions; and a node started again in an emptying ends the program where it stood and forgets the cordon |
| An armed node starting a machine it stopped where its look says to start one (`stopped`, `due_start`, `Started`, `Shared::starts_by` and `Shared::asks_start` in `src/node/stops_starts/starts.rs`; `start_again` in `src/made/stop.rs`; from 16 December 2026) | IYHOH0 | the provider's program of a make this node's own book holds standing, by the asking every start of it shares (the row of a make dialled once started again, above), or the one provider the node asks for a machine the arming file says the place and asker of: `PROGRAM start PLACE`, told whom the machine was made for; no machine is asked anything | no retry: a start begins at a look, each 60 s, whose line says to start a machine, only where the node is the one to act, and of the last machine it stopped by a look that the arming file names still and that doesn't say itself now. The program is given 300 s (`STARTED_WITHIN`). A start is an asking of the row of the asking to stop above: one at a time with those to stop, and a machine asked of again no sooner than 1,200 s after its last asking ended, however it ended (`ASKED_AGAIN_AFTER`), so none is started inside 1,200 s of its stop nor stopped inside 1,200 s of its start. After a start that ended well no other begins for 600 s (`SETTLES_WITHIN`). Nothing is tried again inside those | none | one asking at a time a node, so one provider's program at the most, and six machines an hour at the most started by one node. In memory: when its last start ended well, gone with the node, which may then start one more at its first look that acts, 180 s of listening on. On disk: the file `stopped` of the folder of the looks, a name a line, 512 names at the most (`STOPPED_MOST`), the first stopped let go past them, read whole at each look that would start one, 65,536 bytes at the most (`STOPPED_HOLDS`), and laid anew by a rename as a machine is stopped, started or seen up; a line of some 150 bytes an asking in the day's file, and two lines of the log an asking, one more once as the file stops reading | one start of the machine by its provider, which bills it from then. What it costs: its watch names no machine to start, so the last stopped is started whatever its size; a machine made beside the book is asked started and not waited for, so one that never links is found only by the watch saying start again 600 s on, when the next stopped is asked after it if it may not be asked again yet; a machine its provider doesn't start stays in the file and is asked again each 1,200 s while the watch would start one; and a node that stopped nothing starts nothing |
| A node keeping its record of runs to a bound (`keep_to_bound` and `RECORD_KEPT` in `src/run.rs`; from 16 December 2026) | KP0L6A (SKSS47 wrote it) | nothing: one file of this machine's own state, measured and renamed beside itself | no retry and no clock: each line kept measures the record once, and one that finds it past 67,108,864 bytes (64 MiB) renames it whole to `runs.jsonl.1`, in place of any set aside before, then begins a new file; a rename that fails is said in the log and the record is kept on in, measured again at the next line | none: nothing is dialled | 134,217,728 bytes (128 MiB) a machine at the most, and a line more a file: the record and the one set aside before it; what is set aside twice is gone; before the bound the person's machine held 940,542,583 bytes in 57,816 lines, 27 days of runs (16 December 2026) | nothing far |

9 Dec 17:49Z, guessed from the code and two times: the tunnel returning
moved home's address; the hurry woke all 55 waiting links in one 3 s
look; they went through four at a time (28 s); four windows on the same
fixed waits dialled inside 12 s of each other in the same half minute. A
worker machine's sshd drops unauthenticated connections at random past
ten at once.

The biggest herd was not home's. Of two worker machines the name that
sorts first dials the other over plain ssh, on the same waits and under
no budget, and a way whose machine no link has said yet rests on
nothing: a node that started dialled every worker machine beside it at
once, and every worker machine that had dialled it, home and the Mac
came back at it 2 s on, in step, then 4, 8 and 16. One worker machine's
restart, as every take of a build is, drew every worker machine beside
it to its sshd inside about two seconds.

## 2. The Rule

1. ONE BUDGET, IN HOME'S NODE. `Bringing` widens from «four programs»
   to every new connection toward a far end, whoever asks: program
   links, SSH links, a window's join, a window opening, a join following
   its session. Starting numbers, each a named constant with its reason
   in `src/link/budget.rs`, tuned by the red case: 4 in flight
   (`IN_FLIGHT`), 2 starts a second in all (`STARTS_APART`, half a
   second), 1 a second to any one machine (`STARTS_APART_TO_ONE`), 32
   out unheard at the most (`ALIVE_MOST`, §8 item 9).
2. BACK-OFF WITH JITTER FROM HALF. Every wait is drawn evenly from half of
   the doubled wait up to the whole of it, under a cap (links 60 s,
   `REDIAL_MOST`; joins 30 s). A link draws from 2 s (`REDIAL_FIRST`) where
   that is more than half, since what its last dial started is always
   given that long to end. Drawn so, a machine that stays down is dialled
   a third oftener than its waits say, as a mean. The window a node of
   many ways draws across (rule 10) is laid on the 2 s and never on the
   half: for one change it lay on the half, and a node of 55 ways drew a
   wait of 8 s up to 15.2 s and one of 16 s up to 19.2 s (council
   000001). Laid on the 2 s it reaches 13.2 s, so a wait under that is
   still drawn past its whole, and one of 16 s or more is not. Head 2 drew
   every wait up to a minute from 2 s, so a way at the cap was dialled
   every 31 s as a mean, about twice as often as its waits said (council
   000041). The
   wait after is doubled from the whole and never from the part drawn. No
   two loops share a fixed tick.
3. «THE NETWORK IS BACK» SPREADS, IT DOES NOT FIRE. The hurry marks the way
   as maybe back and each waiter is given a slot across a window sized by
   how many wait (count over the rate): each takes its turn from the
   budget, so the window is half a second a waiter. Machines a window
   watches go first, their link then their window: a machine is watched
   for ten minutes (`WATCHED_FOR`) after a window last asked its turn
   there. An ask at a machine has its waiting way dialled 2 s after
   its wait began, once in ten minutes (§8), whatever was drawn, the
   stretch after a drop too (rule 10): head 2 left that stretch to run,
   up to 13.2 s for a node of 55 ways, with the person's window waiting
   on it.
4. A WINDOW ASKS THE NODE FOR ITS TURN. One read, `{"DialTurn":
   {"machine", "within"}}`, at the ask a join already makes after each
   drop (`Turn` was a session's turn to resume already): the node answers
   how long to wait, `{"DialTurn": {"In": {"millis"}}}`, counted against
   the budget no further than 30 s ahead (`COUNTED_AHEAD_MOST`). While the
   node's own link to that machine is down it answers «not yet»,
   `{"DialTurn": "NotYet"}`, and the join waits on the node's word that the
   link stands, not on a tick: the same read with `within` over nothing is
   held that many seconds, a minute at the most, and answered as the link
   stands. Where no node answers, the join falls back to rule 2 alone.
5. A FAR END THAT REFUSES OR IS SLOW WIDENS THE WAIT, never narrows it. A
   connection that stood ten seconds starts the waits over; a link's waits
   start over once it stood a minute (`REDIAL_MOST`), as before.
6. ONE LOOP A WINDOW. The join owns the retry while it lives. The portal
   and the launcher start a join again only after their child ended, and
   ask a turn first.
7. WHAT THE PERSON SEES: one line that stays and counts, redrawn no faster
   than once a second.
8. FLAPS. A way comes back in pieces. A second «address moved» or «back»
   inside a spread fires no waiter again and resets no wait to its least:
   the return is declared only once the address has stood still a short
   stated time, 4 s (`STOOD_STILL`: a look and a second over), and a
   waiter keeps its slot. An address that leaves again before it has
   stood is no return: no way is dialled for it, and the next to come is
   waited on afresh. Head 2 acted four seconds after the count whatever
   the address had done since, dialled every way into no network, and
   the address back for good found those dials running and woke none.
9. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires every
   timer in one instant, and a node starting brings every link at once:
   both get rule 3's spread, since every dial takes its turn from the
   budget whatever woke it.
10. THE FAR END'S SUM. The budget is per home; a worker machine hears
    every home and the worker machines beside it. The worker machine's
    own bound is stated (its sshd's ten unauthenticated at once, and a
    sum of connects that ended before login, kept for each source) and
    the per-machine rates of every home together stay well under it:
    about 5 new connections a second at any one worker machine from all
    diallers together, as the mean of what each draws alone and not a
    most (`FAR_STARTS_A_SECOND`). No node speaks to another for it. A
    node that dials a machine other nodes dial too draws its wait after
    a drop across a window sized by how many nodes hold that machine,
    which the ways it holds count: a node of 55 ways takes each machine
    to be dialled by 56, and draws across 11.2 s. A node of one way
    draws no window, and neither does a link to a machine a window
    watches, the person's own session going ahead of the sum.
11. THE BUDGET AND THE JITTER LIVE IN EVERY NODE, a worker machine's as
    home's. SSH ways take their turn from it like programs, and a node's
    own start is a return (rule 9): its outward dials go through its
    budget, not all at once.

## 3. How It Is Proved

Red first: N windows (4 and 20) and M links (55) dropped together for three
minutes, then the way returns, once whole and once in three pieces; and a
resume from suspend; and a node's start. A stand-in for ssh and for the
provider's program writes the second it was started. To be shown, the
windows' part once the join's change is in: starts a second
at the far end never pass the budget; every watched window is back within
10 s of the return for eight windows or fewer, and within count over rate
plus 10 s beyond; a far end that refuses sees fewer tries each round. Waits
run on a paused clock with the random part handed in.

The links' half is `src/node/tests/one_budget.rs`: 55 ways of a node that
starts, of one whose network returns whole and in pieces, and of one whose
clock jumps three minutes are dialled two a second and each once; four are
in flight; a wait is the part handed in; a node of 55 ways draws its wait
after a drop across 11.2 s; and a turn asked at the node's socket is paced
with the rest and waits on its machine's link. The windows' half comes with
the join's.

## 4. A New Loop

A loop that dials a far end takes its turn from the budget and its waits
from rule 2, or says in its change why it need not, and adds its row to the
table after the last row its owner has there, or at the table's end where it
has none: a row every head lays at the end is a line each lays again when
another lands.

## 5. Four Additions, Each With a Red Case

WCJQSG be9946b2, 18:11Z. Rules 8 to 10 of §2 are these, with what the code
holds.

1. FLAPS. A way comes back in pieces (9 Dec: wire 17:49:45Z, Wi-Fi three
   times to 17:51:10Z, the tunnel 17:52:48Z). A second «address moved» or
   «back» inside a spread fires no waiter again and resets no wait to its
   least: the return is declared only once the address has stood still a
   short stated time, and a waiter keeps its slot.
2. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires every
   timer in one instant, and a node starting brings every link at once:
   both get rule 3's spread.
3. THE FAR END'S SUM. The budget is per home; a worker machine hears
   home, the Mac and the worker machines beside it. State the worker
   machine's own bound (its sshd drops unauthenticated connections past
   ten) and show the per-machine rates from every home together stay
   well under it. The loop of the worker machines beside is read BEFORE
   head 2 merges.
4. THE PAGE LIVES in mycelium's tree, laid with head 2, the constants named
   where the code holds them.

For head 1: the counting line ticks the terminal no faster than once a
second.

## 6. The Worker Machines Beside

EBA482F1 1e5088d5, READ at f50dc0b4. Rule 11 of §2 is this.

No loop of its own: `linking` over plain ssh, 2 s doubling to 60 s, no
jitter, NO budget (an SSH way takes no turn). Of two worker machines the
name that sorts first dials; the other looks every 1 s and dials once
the claim is free. A node that STARTS dials every sibling at once; every
sibling that dialled it, home and the Mac redial it 2 s on IN STEP, then
4, 8, 16. So one worker machine's restart (every take of a build) draws
every worker machine beside it to its sshd inside about two seconds: up
to 55 + home + the Mac + his windows against ten unauthenticated at
once. A node holds up to 256 ways.

So: THE BUDGET AND THE JITTER LIVE IN EVERY NODE, not home's alone
(`Bringing` is in every node already). And a node that dials a machine
other nodes dial too draws its first wait after a drop across a window
sized by how many nodes hold that machine (the ways it holds count
them), so the far end's sum stays under its bound with no node speaking
to another: about 5 new connections a second at any one worker machine
from all of them together, as a mean.

## 7. The Far End's Penalty

K205V7 17557db9, RAW, 18:57Z; WCJQSG 042bdb04.

RAW: from home, by the join's own words and road (the provider's
tunnel), a worker machine's banner comes at 1.04 to 1.36 s and key
exchange ends by 1.45 s, so the 5 s connect bound has about 3.5 s to
spare. After about twenty connects to one worker machine that ended
before login, that machine's sshd refused the next two: «Not allowed at
this time» at about 1.1 s. Under the bound each refusal cost the whole
five seconds and read as «Connection timed out during banner
exchange». READ (9R6RA6 db2f25f8): the worker machines run an OpenSSH
that sums a source's penalties, at its defaults: a connect that ends
before auth earns 1 s; a source is refused once its sum reaches 15 s,
for up to ten minutes; the source is one IPv4 address; a tunnelled
connect shows an address in the tunnel's range, shared by whoever leaves
the tunnel there. So fifteen dead dials from ANY program at home can
shut one worker machine to his window for minutes. READ in sshd's source
(3FF1KI d8c58508: sshd.c, srclimit.c, servconf.c): a REFUSED try adds
nothing (the listener drops it before any child is made); what adds is
each connect sshd LET IN that ended before login (noauth 1 s, authfail
5 s, grace 10 s, crash 90 s) onto one expiry for the source, refused
while more than 15 s is left, capped at 600 s. So a loop inside a
penalty does get out when it expires; what must be bounded is the SUM of
let-in connects that die before login, from every window and every
link's dial together. A join's try cut by its connect bound after sshd
let it in is one of those. The join reads nothing ssh says (ssh writes
to the window; the refusal line shows only at debug level).

Rule 12, beside the ten-unauthenticated bound:

1. THE BUDGET COUNTS DIALS THAT END BEFORE LOGIN, per worker machine, as
   well as dials in flight, and holds them under the penalty's
   threshold. If the tunnel is one source for every dial from home, the
   count is of home's node, his windows and every program together: one
   more reason the count lives in the node and a join asks `DialTurn`.
2. NO READING OF SSH'S WORDS IS NEEDED. A try that ends short of a held
   join widens the wait whatever the reason, and a try is judged held by
   more than its length. Joins stop pacing themselves alone and ask the
   node (`DialTurn`), so a worker machine's joins and its link's dials
   are counted under the one budget; where a worker machine's count is
   spent the node answers `NotYet` for that machine until its 15 s
   window clears. Until that head is main the join's own doubling to
   30 s is what stands.
3. A PROGRAM THAT ONLY MEASURES OR PROVES FINISHES ITS LOGIN, so it leaves
   no penalty behind for his window (the measure above earned one).
4. THE FAR END'S OWN CURE (WCJQSG 35b3c1b3, ruled): the worker machine's
   sshd exempts the tunnel's range, `PerSourcePenaltyExemptList` with
   the range the worker machine's image holds, 9R6RA6's, on the next
   image. It is the far end's half and no reason to dial harder: worker
   machines on images older than the one that holds the exemption keep
   the default until their sessions are carried, so rules 12.1 to 12.3
   stand in the code whatever the image does.
5. THE NUMBERS, from the read: per worker machine, from all of home
   together, at most 7 dials ending before login in any 15 s (half the
   threshold): `UNHEARD_MOST` in any `UNHEARD_WITHIN`. The node counts a
   dial from its start until its link says hello, and a window's turn as
   one that died, since it can't see a window's dial end. Turns asked
   fill five of the seven and no more (`ASKED_MOST`, §8): of six or
   more windows on one worker machine the sixth waits out fifteen
   seconds from the first. A join that held saying so, to be uncounted,
   comes with the join's change: nothing lets one say it yet.

Red cases: twenty joins and a link to one worker machine, all dying
before login, make no more than 7 connects there in any 15 s; a try that
died short of a held join never puts the wait back to its least.

## 8. What Asks at the Socket May Cost

Any process that reaches a node's socket may ask `DialTurn`, and head 2
gave each ask a start of its own under whatever name it said: two asks a
second, by made-up names or real ones, kept every dial of the node's own
from starting for as long as they came; seven naming one worker machine
held that worker machine's own link off; each name was kept ten minutes;
each ask spent one of a way's three hurries (VTE40Q, HBZALA and KP0L6A,
read on 9 December at ec54b126). Nothing on main asked it then. The
cure, each with its red case, and none of it by knowing who asks:

1. EVERY OTHER START IS THE NODE'S. Where a dial of the node's own waits
   on the pace, the start before each turn asked is kept for it
   (`Paced::keeps_a_start`), so a loop halves the node's pace and never
   stops it. A dial that starts to wait behind turns given already waits
   them out, 30 s at the most (`COUNTED_AHEAD_MOST`).
2. ASKS FILL FIVE OF A WORKER MACHINE'S SEVEN (`ASKED_MOST`). The last
   two are the link's own; an ask past five is told `NotYet`, or held
   until the oldest clears. It costs an honest burst: the sixth and
   seventh window on one worker machine inside fifteen seconds wait
   where they went before.
3. A NAME THE NODE KEEPS NO WAY TO is counted with every other such as
   one machine (`NO_WAY`) and watched nowhere, so the budget keeps no
   name but those of the node's own ways, however long and however many
   are asked.
4. ONE HURRY IN TEN MINUTES FOR A MACHINE. An ask at a machine has its
   waiting way dialled early; one in the `WATCHED_FOR` after that keeps
   the machine watched and hurries nothing. An ask that found no way
   waiting, as one that comes while the link stands, hurried none and
   leaves the next its early dial.
5. THE LOG SAYS IT. A way that waited while ten starts or more went to
   turns asked (`ASKED_SAID_FROM`) says so as it is dialled, once in ten
   minutes for the node, so a stuck asker shows.
6. `NotYet` is documented as both: the link down, or the count spent.
7. A DIAL THAT HAS SAID NOTHING GIVES ITS TURN ON AFTER 3 S
   (`SILENT_WITHIN`), where it held it 30 s. The dial itself goes on
   waiting for its hello as it did; it only stops being one of the four.
   RAW (K205V7 7b875f91): on 9 December a home's path moved, 56 links
   failed, 29 were up again inside 39 s of the first to fail, and 27 hung
   four minutes each. Held 30 s each, those 27 would have kept the 29
   waiting minutes behind them. The number: a living dial at home said
   hello 1.5 s after it started, and a connect is given 5 s; 3 s is twice
   the first and under the second. Its cost: where every dial hangs, four
   start each 3 s and each runs until it ends by itself, so what bounds
   the dials out at once is no count in flight but item 9's.
8. LOOKED AT AND COUNTED IN ONE TAKE. An ask's look at a machine's count
   and its own count are one take of the budget's lock
   (`Budget::counted`), so asks that come together are never each told
   there is room and all counted, past five. The cure took the lock
   twice (HBZALA, read on 9 December).
9. NO MORE THAN 32 DIALS ARE OUT UNHEARD AT ONCE (`ALIVE_MOST`). The node
   counts each dial it began and has neither heard say hello nor seen
   end, whether or not it still holds a turn, and starts none past 32
   until one is heard or ends. A way's second dial, made while its
   link stands (the row of `src/link/successor.rs` above), is counted
   otherwise, as are those under «Its limits» below: until the link
   it makes stands as the way's or its making ends another way, as
   that row lists. So it is
   counted past its hello where the way is handed on to it, and no
   longer, though unheard yet, where the older link ends of itself
   first. RAW
   (K205V7 9f1f840b): a tunnel's program
   weighed 62 MiB at home on 9 December; with every dial silent, two
   starts a second for a dial's 30 s were sixty programs, 3.7 GiB. The
   number (KP0L6A f00e2740): the 27 that hung that day and 4 in flight
   fit, so the living ways are never made to wait behind the hung, and
   the worst is 2 GiB. A dozen, reasoned from memory alone, would have
   held 17 of the 29 that answered four minutes. WHERE THAT SHAPE STOPS
   (KP0L6A 6b0f76c7): once more ways hang at once than 32 less the 4 in
   flight, 28, fewer than four of the living are dialled at a time, and
   at 32 hung every way not yet dialled waits until one ends or is
   counted no longer, a living one among them, and a machine a window
   watches only goes first of those that wait. A home of sixty ways
   whose every dial hangs has 32 out and 28 waiting the four minutes a
   hung tunnel ran that day, and five minutes at the most (a dial is
   counted no longer). That day's 27 and the 4 in flight leave one to
   spare. WHAT THE COUNT DOES NOT BOUND: a dial that hangs past its five
   minutes is counted no longer and its program lives on, that of a
   way heard over in this run until its link gives it up at those same
   five minutes, but that of one not yet heard over until fifteen,
   whatever name the way holds (`UNHEARD_HELLO_WITHIN`;
   9R6RA6 34ab0aa0: past every honest run of its program, reasoned and
   not measured). So where every tunnel wedges for good on a node just
   started, the 28 that waited start as the fifth minute ends and all
   sixty are alive from the sixth minute on. That is a standing state
   and no window: each is ended at its fifteenth minute and dialled
   afresh 2 to 14 s later, so about sixty stay alive until the wedge
   itself ends. Until 9 December 2026 such a program had no bound and
   its machine was never dialled again. A redial rides the ssh master
   its tunnel already keeps only where that master carries one word
   through to the place within 6 s; one that does not is ended and
   dialled afresh, so a wedged master is not ridden again (9R6RA6
   911d974f: the provider's program's own bound, live at home since 9
   December 2026). The way this node dials a machine it made by is named
   ahead, and has the fifteen all the same until its program is first
   heard over it in this run, and through the dial that first hears it,
   since a dial's bound is read as it begins: its program waits for the
   machine's key
   first, about eight minutes at the most on a slow boot, and until the
   change after 11 December 2026 that way had the five from its first
   dial, which was so ended once and dialled again. A `--via` or a vias
   line to the same machine is a way of its own, with the fifteen until
   it is heard over itself. The
   2 GiB is the worst
   where a hung dial ends inside five minutes. WHAT ENDS IT is a
   bound on the dial itself: a provider's program that gives up a tunnel
   bringing no greeting within 13 s (9R6RA6 9f73010b: twice the slowest
   of 59 dials measured with sixty redialling at once, 6.11 s) has a
   hung dial end in 13 s, so a way waits behind the hung for seconds. It
   bounds the wait for the greeting alone: a tunnel that greeted and
   then stalled ran 25 s. The number is WEIGHED AGAIN once that bound is
   live at home, down toward a dozen on a count read at home. Its
   limits: a way is counted until its hello or its end whether or not a
   link has said its machine's name yet, five minutes at the most; for
   one change it was counted so only once named, which on a node just
   started no way is but the one this node dials a machine it made by,
   so there the
   32 held no other (council 000001). A
   way that keeps no name, as a destination a node is started with, is
   counted 30 s, since the node can't see its link stand, and one of its
   links that stands is still counted those 30 s. A line of a file is
   counted until its link ends, which is 30 s on where it says no hello,
   so the five minutes bite for a provider's program alone.
   A turn asked at the socket is not counted, since the node can't see a
   window's program; ending a dial early is a rule of its own, not made.

An end of a link asks at its own machine's node's socket too, and on no
clock: who started the holds it says
(`src/link/presence/told/started.rs`) and, from the change after 11
December 2026, how its held sessions return after a boot and the holds
they stood in before (`src/link/presence/told/returns.rs`). Each
asks inside a pass something else woke, as a store's change, an answer
to the other ask, the pace's own due time or the minute's keep, with
one ask of each kind out at a time for a link, its answer given 5 s.
A hold named no starter
is due again no sooner than 30 s on; a held session is due again no
sooner than that whatever was said of it, and at once where another
hold keeps it; a node that can't answer is asked of the same ones no
sooner than that. The 30 s is a floor under passes other things wake
and never a timer, so a link with nothing to say and no keep due asks
nothing. An ask of returns names 1024 sessions at the most, those never
asked about first and then those asked about longest ago, and none the
link leaves untold, as a worker that tells another few does. It costs
the node one read of its rows; the far end then hears, at once, the
presence of each session a word of which moved, and nothing where none
did.

## 9. A Start Asked While a Worker Machine's Node Restarts

A take of a build restarts a worker machine's node, and for those
seconds no node is at its socket. The worker machine's end of a link
another machine dialled runs apart from its node and outlives the
restart. Until this rule a start that reached it then was refused at
once, though nothing of it had left the link, and its asker lost the
session to a restart it could not see (KP0L6A 82e4f99f, ruled ce94ba22;
PUR3W9 d9338c43 read it on a worker machine).

1. WHAT WAITS. A start the other end asks, where connecting to the
   node's socket finds no node: the socket is gone, or nothing listens
   at it (`NoNode`), and its asker waits long enough for a hold (item
   2). A start the node was asked is never held, whatever came of it,
   since it may have begun. Nothing else waits: an end, a steer, a
   carry and a take are answered as before.
2. HOW LONG. The end that asks a start says on its frame how many
   milliseconds more its asker waits for the answer (`within`), as
   the frame is written; an end another machine dialled is told it
   by its own node, with the ask. The start is held no later than 10 s before
   that (`BEFORE_ASKER`: what a node gives a holder to say it holds,
   `HOLDS_WITHIN`) and 25 s at the most (`NAMED_HELD`), to the
   handing: whatever is not handed to the node by then is refused,
   and a start whose asker waits 10 s or less is refused at once. So
   a start is handed on or refused while its asker still waits,
   whether it names itself or not, and its asker is not told of the
   hold. AN END BUILT BEFORE 10 DECEMBER 2026 SAYS NO WAIT. Of its
   starts, one that names itself (`once`) is held 25 s: most askers
   wait 30 s at the least (`RELAYED_ANSWERED_LEAST`), but one that
   asks past every machine's room waits what is left of its start's
   time, down to a moment (`past_room_within`), so such a start CAN
   BEGIN AFTER ITS ASKER WAS TOLD IT FAILED, and is found by its
   name: the same start asked of that machine again joins it. One
   that names nothing and says no wait is not held (KP0L6A bfa76e77,
   on council 000007): nothing would find it again.
3. HOW MANY. Eight a link (`HELD_MOST`); a ninth is refused at once, in
   the words a start with no node always was. The eight are handed on
   250 ms apart (`HANDED_APART`), the last 2 s after the node came back,
   so a node seconds old is not handed all at once. The count is a
   link's: a worker machine of several links may be handed one from each
   in the same instant.
4. WHAT ENDS IT. A node answering this link's asking anew, whether it
   takes the link's asks or refuses them, since a start goes to the
   node over a connection of its own; the bound; or the link's end. The
   link asks every 500 ms while its node is away (`ASKED_AGAIN_AFTER`),
   but a link its node last refused asks only every 1 s to 30 s
   (`REFUSED_AGAIN_WITHIN`), so a start held for a node that refused
   the link and then went may run out its bound with the node back.
   HELD ONCE: a start handed on that finds no node again is refused in
   those same words. The hold dials nothing and asks the node nothing
   by itself.
5. WHERE IT DOES NOT HOLD. A link a node keeps in its own process holds
   nothing, since it ends with its node. An end built before this rule
   answers at once, as before. A node this link has found away for a
   minute (`AWAY_MOST`, 60 s) has nothing held for it: a node that
   restarts is back in seconds, one away a minute has stopped, and the
   refusal at once is what lets an asker pass the machine over rather
   than wait out each start's bound. A node away longer than the bound
   loses a start held for it, in the same words.
6. WHAT THE LOG SAYS. Each start that was held says one line as its
   hold ends: handed on, refused with the node away, or refused with
   the node back and its turn too late. Of starts refused with no hold
   (one that names nothing whose asker said no wait, one whose asker
   waits too little, a node away a minute, a ninth) the first
   says one line, and no more is said until a node answers the link
   again, since the far end sets how many of those there are.

Proved in `src/link/tests/node_away.rs`: a start asked with the node
three seconds away is started once it is back; it is refused at its
bound in the old words; of nine asked at once, one is refused and
eight are handed on, no two in the same quarter second; a node back a
second before the bound is handed only the starts whose turn comes by
it; a start that names nothing is refused at once and never handed
on; a node back that refuses the link's asks is handed a held start;
a node away a minute has none held; a start whose asker says it
waits 15 s is held 5 s; one whose asker waits 10 s or less is not
held; one that names nothing is held where its asker says its wait;
the asking end's frame says what is left of its asker's wait; a node
hands a dialled end that wait with the start, and the end says it on
the frame; and
the pins of what was already so (never held once asked, held once, a
socket left with nothing listening, a link that ends, a link begun
with no node, a place given back, 25 s at the most however long an
asker waits).

## 10. Asking After an Arrival

A node that carried a session on, and kept the carry as failed at its
answer step, asks the node of the machine the carry went to whether the
arrival began no session there (`Unbegun`), at its own look at its
carries: each minute, and as a session is seen to move. It dials nothing,
so it takes no turn of the budget (§4): the ask rides the link that
stands, under that link's own wait for an answer, and where no link
stands nothing is asked and nothing is dialled for it. The numbers are in
`src/node/unbegun.rs`.

1. ONE ASK A MACHINE A LOOK, AND FOUR CARRIES A LOOK (`ASKED_EACH`), of the
   newest carry of each session alone. A look whose asks are out still
   asks none beside them. An ask its link dropped unanswered is asked
   once more of a link that took over, as a read is (PROTOCOL.md, frame
   27): one more at the most, under the same wait for an answer.
2. A CARRY NOT ANSWERED YES WAITS: 60 s (`AGAIN_AFTER`), doubled each time
   to 15 min (`AGAIN_MOST`), whatever came back: a no, a refusal, a node
   too old for the ask, no link, no answer. So one carry costs its far end
   seven asks in its first hour and four an hour after. No jitter: no
   connection is opened, and each node asks at its own look's phase.
3. IT ENDS. A carry is asked after for a day from when it was ordered
   (`ASKED_FOR`), about a hundred asks at the most, and then rests closed
   until a person opens it. One answered yes is asked after no more, nor
   one whose session stands or is held here again, or is seen held where
   it went. A machine that refuses every ask, as one whose sessions run
   as its node's own account does, having no end it can prove, is asked
   those hundred for a carry and no more.
4. WHAT AN ASK COSTS THE FAR END: one listing of its holds and a look at
   its presences and its records of sessions, off its loop. It answers
   only the end of its link with the machine that asks, so no session
   there or here can make it read. An ask that names more than 128
   bytes of session or 64 of hold is refused at the link's end, and
   what either says in its log of the asks is paced: the end once a
   reason while its link stands, the node once in ten minutes for an
   arrival and an answer.
5. THE WAITS ARE KEPT WHILE THE NODE RUNS. A node started again asks at
   its first look as at any other: up to four such carries, one a
   machine, and the rest at the looks after. So a take of every worker
   machine at once has each worker machine ask after what it left, four
   asks at the most.
6. A CARRY STILL WAITING ASKS TOO, ONCE AS ITS WAIT RUNS OUT. A carry the
   node carries on, whose five minutes to see its starts run end with a
   start unseen, asks the same node the same thing of each such start
   whose pi hasn't ended there, by the session and the hold its start
   was answered with. Where that node answers no because a hold of its
   own that runs is that arrival's or names the session, the arrival
   still runs, and the five minutes begin again; any other answer, a
   yes, a parked hold, a refusal, a node too old for the ask, no link or
   no answer, leaves the carry to fail as it did. It asks at no other
   time, so a start costs its far end one ask in five minutes and 48 in
   the four hours the wait may last (§1, the row of a carry waiting to
   see its sessions run); a node that has stopped asks none, and a
   command's own carry, which has no link to ask by, asks none.
7. A CARRY THAT ENDS AN ARRIVAL ASKS ONE END A RUN-OUT. Where the
   machine it went to is asked each start first and has not said it
   holds a start's done file, the carry of item 6 asks that machine,
   as its wait runs out with that start's arrival still running, to
   end the hold (`End`, as the start's relayer), after one more
   `Sessions` ask of its own node: one end for each such start, under
   an end's own wait for an answer (10 s of grace and the link's
   wait). An end that machine refuses, or that no link carries, is
   asked again only as the next wait runs out, five minutes on, so 48
   in the four hours at the most; one that ends its hold is the
   carry's last ask. No jitter: nothing is dialled.

Red cases, in `src/node/tests/unbegun.rs`: a carry answered no is asked
after by no look right after, nor short of its minute, nor then short of
its two; a carry failed at another step, one whose session a hold here
names and an end that doesn't say it carries the ask are each asked
nothing; three asks answered alike are said in the log once. In
`src/carry/tests/arrival_runs.rs`: a start whose arrival still runs is
waited for afresh each time its wait runs out, and asked after by the
hold its start was answered with; one that runs past four hours fails
its carry; a start whose pi ended there, and a carry whose node
stopped, ask after none. In `src/carry/tests/arrival_ended.rs`: an
arrival with no done file to begin from is ended once as its wait runs
out, and its carry fails saying so; one that wasn't ended is waited
for afresh; one whose done file is held, of which what is held can't
be told, or that the last look sees run or can't read, is ended by
none.

## 11. The Watch of the Here Mark

A node told the file that says whether the person is at its machine
(`mycelium node --here-mark FILE`) watches that file's folder, and a
change that names the file wakes the end of each link the node keeps in
its own process, which says its machine anew. Until then a link said the
word as it began and at each keep, so a worker machine learnt it up to a
minute late. It dials nothing and asks nothing far. The numbers are in
`src/link/here_watch.rs` and `src/facts.rs`.

1. ONE WAKE A SECOND (`WAKES_APART`), however often the file changes. A
   change heard inside that second is kept, one at the most, and wakes
   the links at its end, so the word the file comes to hold is always
   said. No jitter: nothing is dialled, and each link writes one frame
   on a connection that stands.
2. ONE FRAME A LINK A WAKE, AND OFTEN NONE. The node reads the file
   once a wake, away from its own loop, and wakes each end with the
   word it holds. An end that said that word last, or would have to
   a far end that takes no facts, measures nothing;
   another measures its machine and says it only where its node
   answered and the word is another than that end said last. A file
   written again with the word it held costs no measure and says
   nothing, so nothing of the machine is rewritten where it is heard;
   the next keep says when it was last heard.
3. IT WAKES NO LINK THAT ISN'T THERE. A link at rest has no end, and
   hears the word as it is dialled again for another reason. The end
   of a link another machine dialled runs apart from the node and
   isn't woken: it says the word at its next keep, as before.
4. THE KEEP IS THE FLOOR. Where the folder can't be watched the node
   says so once and each link says the word a minute apart, as before.
5. NO MARK IS SAID ONLY WHERE THERE IS NONE. A file met empty within
   100 ms of its writing is read once more that long after
   (`EMPTY_AGAIN`), on the thread that reads it, never the node's own
   loop for the watch's read, before it is said to hold no word. An
   end whose node did not answer it says its machine
   with no mark, and the end that hears that keeps the mark it held,
   with when it heard it: only a word the node answered takes a mark
   back. A worker machine that kept none would read the person as there.

Red cases: in `src/node/tests/here_mark.rs`, a change of the file is
said on a link inside ten seconds, either way, and five writes inside a
quarter of a second are said in three words of the machine at the most,
the last of them the word the file came to hold; in
`src/link/tests/here_mark.rs`, a word its maker's node did not answer
takes back no mark, a mark said again unchanged moves only when it
was heard, and a file written again with the word it held costs a link
no measure, one whose far end takes no facts too; in `src/facts.rs`,
a file met empty as it is written is read once more. Pinned: a file
written again with the word it held says nothing on a link, and a
pipe laid at the file is no mark and holds nobody.

## 12. A Stop's Record Asked of a Worker Machine

A stop the person said is kept on a worker machine by one ask of home's
node for each worker machine (`Stops`, `mycelium stops`). MYCELIUM
RETRIES NONE OF IT: no node and no link asks a stop again, holds one to
ask later, or dials for one. The tool that hears the person's stops
holds each stop and asks again, and this section is what that tool may
count on and what a try of its costs.

1. WHAT A TRY COSTS. Home's node: one judging of who asks, and one line
   handed to the link that is up. The link: one line of at most 32 KiB
   (`Record::MOST_BYTES`), and no dial. The worker machine: its end's
   three checks, one ask of its own node, one judging there, and then
   one file written with two syncs, or one file read and removed with
   one sync, off its loop. A try that reaches no link costs home's node
   the judging alone, and is answered at once.
2. IT DIALS NOTHING. A worker machine whose link the node lets rest
   stays at rest, and is answered `unreached` as a worker machine no
   link reaches is. A stop said for sixty worker machines is sixty asks
   of home's node and no dial, where every other ask that names a
   machine dials it first (§2).
3. HOW LONG A TRY WAITS. 30 s for the worker machine's answer
   (`ANSWERED_WITHIN`), then `unknown`. A link that dropped with the ask
   on it is `unknown` at once. Nothing is asked of a link that took
   over.
4. WHAT THE ASKER DOES WITH EACH ENDING. `unreached` and `unknown`: ask
   again, a minute apart a worker machine, for as long as the stop
   stands, since a worker machine that links later holds nothing until
   it is asked. `unknown` is safe asked again: a record kept twice is
   the same bytes, and one dropped twice is as gone. `refused`: the
   worker machine answered, so it is in reach; say why and ask no more
   of that machine for that copy; a keep refused for a record there sent
   later is one the asker has overtaken, and the newest copy is what it
   asks. `unasked`, status 64: refused on the asker's own machine with
   no link tried, so it says nothing of the worker machine's reach and
   no wait is cut by it; asked again the same way it ends the same.
   `not-its-maker`, `no-folder`, `too-old`, and status 64 with no word
   from a client before the act: nothing on this road will keep it
   however often it is asked. On each of those, `unasked` among them, go
   on by the road from before it, a command run on the worker machine as
   the person's. Status 1 with no word is the command's own failure, as
   where this machine's node couldn't be asked: ask again at the next
   look, with no backing off, since that node is back in seconds.
5. WHAT BOUNDS IT. From 256 records a worker machine (`MAKES_ROOM_AT`) a
   keep of an id not there takes the place of the resumed record sent
   longest ago, so an asker that resumes by keeping and never drops
   leaves no worker machine's disk or sessions paying for the resumed. A
   stop that stands is never taken away, and is kept however many stand,
   up to 4096 (`MOST_RECORDS`), the one guard of the worker machine's
   disk; past 256 standing, each keep of a new id reads every record
   there once. The node keeps no count of asks and paces none: an asker
   is the person's own tool, judged the person at home's node, and any
   other is ended `unasked` there with nothing handed on.

Red cases, in `src/node/tests/stops.rs`, `src/link/tests/stops_kept.rs`
and `tests/stops.rs`: a stop asked of a machine at rest dials it not and
waits no time; one asked where no link reaches is `unreached` and says
no line of a dial; one put to a link that drops is `unknown`; an end
that doesn't say `stops` is asked none and a steer after it is the next
frame it hears; and each ending has a word and a status of its own.

## 13. A Hold's End a Machine Outlives

A node keeps a line for each hold a session stands in, where a boot
can't take it (`src/node/comes_back.rs`; PROTOCOL.md, A Held Session).
It dials nothing, asks nothing far and tries nothing again: this
section is here for its one wait.

1. TWO MINUTES (`OUTLIVED`). A line whose hold ended with no end asked
   and no carry is kept, the end's time beside it, and taken away at
   the first look two minutes or more after that end. A shutdown ends
   every program on the machine, and a node still looking would read
   each as a session that ended by itself; two minutes is longer than
   a machine takes to go down once it has begun. An end asked, and a
   session carried from here, take the line away at once.
2. WHAT IT COSTS. A look reads the folder of lines and the folder of
   holds, each a listing and a small file a hold, once a minute, and
   writes a line only where it changed. A judgement that finds a
   session standing where the one before didn't, in a hold or in
   none, or a hold lying here that lay at none before, reads them
   once more and writes a line only of a session no other line
   names, as the store's change brings it and on no clock
   (`src/node/line_kept.rs`); one that finds nothing anew reads
   neither. No timer is kept: the wait is
   judged by the times the lines hold, so a node started again inside
   the two minutes judges it the same. The look that begins sessions
   again lays the line of a hold that resumes a kept session before
   it lets the old line go. Where that line can't be written the old
   one stands and the next look tries again, once a minute as the
   look itself comes and on no timer of its own, for as long as the
   hold has no line; the log says it once.
3. WHERE IT ERRS. A session that ended by itself inside the two
   minutes before its machine went down is kept, and is one of those
   the machine is said to have held. One that ended and was outlived
   is never kept.

Red cases, in `src/node/tests/comes_back.rs`: a hold ended a minute
ago by a signal nobody asked keeps its line with the end's time; one
ended three minutes ago is taken away; one gone with nothing kept of
how is counted from the look that found it gone; an asked end and a
carried session go at once. And in `src/node/tests/line_kept.rs`: a
session first found in a hold, and a hold first found naming a
session no hold seats, each have a line with no look run; a session
an older line names, found in another hold, keeps that line alone
until the look; a session that ends writes none; a line let go as a
hold resumes its session is laid as that hold's line first; and two
lines of one session where one took the other over begin it once.

## 14. Sessions Begun Again After a Boot

A node begins again the sessions the boot before this one ended, from
the lines it kept of their holds (`src/node/begins_again.rs`;
PROTOCOL.md, A Held Session). It dials nothing and asks nothing far:
each start is one ask of this machine's own node. This section is
here for its pace, since a machine that held eighteen sessions comes
up owing eighteen starts at once.

A NODE STARTED TO BEGIN NONE ASKS NOTHING HERE. With
`--boot-begins-none` (or `MYCELIUM_BOOT_BEGINS_NONE` in its unit) no
look of this section begins, marks or reads anything: the lines are kept
and told, each row waits saying so, and a hand begins each session, at
whatever pace that hand keeps, which nothing here bounds. It is for a
person's machine whose shell brings his sessions back itself, and comes
off when that shell's press reaches a session the node began; no worker
machine takes it. WHEN IT COMES OFF, THE HERD IS EVERY BOOT'S: under the
word no line an earlier boot left is let go but one whose session stands
in a newer hold, so the first look of a node started without it owes a
start for each line of every earlier boot that still waits, one after
another under items 1 and 2, and nothing bounds how many boots' lines
those are. They are read by `mycelium holds kept` and judged by a hand
before the word comes off. The items below are of a node started without
it.

1. EVERY ONE AT A LOOK, ONE AFTER ANOTHER, EACH ONCE THE ONE BEFORE IS
   HERE, and a look a minute, the first as the node starts: a machine
   that held twenty-eight is asked for twenty-eight starts at its first
   look. Each is answered once its holder holds. The look then waits,
   before it asks for the next, until the session it just began says it
   is here (a presence of it on this machine saying it runs) or 8
   seconds have passed (`HERE_WITHIN`, `src/node/begun_paced.rs`),
   whichever comes first. THE EVENT LEADS: the node is told as its
   sessions move and reads them then, on no clock; the seconds only cap
   the wait, so a pi that never says a presence holds no other back for
   longer. THE WAIT FALLS AFTER the holder's answer and after the line
   is marked as asked, so it lengthens no start's own going: a second
   start of that session is refused as being reopened only until its
   hold is listed, as before. A line refused or let go costs no wait,
   and the look waits on nothing after the last one it begins. THE
   NUMBERS: on 11 December 2026 a pi a worker machine's node began after
   a boot said its first presence 24 seconds after its begin. At that
   cost three are starting at once at the most, and twenty-six are all
   asked for some 200 seconds after the first (25 waits of 8), the last
   of them here 24 seconds on; where each is here inside the 8 seconds
   one starts at a time, and the look takes as long as they take. No two
   looks begin at once: a look that finds the one before still beginning
   begins nothing, so a look that waits holds the minute's looks back
   until it ends, and a line that comes due meanwhile is asked at the
   first look after it. The minute's keeping of the lines goes on beside
   such a look, so each line is read again from its folder once the wait
   before it is over and asked only where it is still kept and still
   due. WHAT BOUNDS IT: the one at a time; that wait; item 2's read of
   memory before each; and the most sessions the machine says it holds,
   past which a start is refused and waits (item 5). NOTHING ELSE: no
   count a look. WHAT IT DOESN'T BOUND: a node started again while a
   look waits asks for its next line at its own first look, whatever was
   begun a moment before, so one more is starting at once for each such
   start of the node; a session that says it is here may still be
   reading a long log; and nothing here counts what a starting pi asks
   of anything but this machine. Until 11 December 2026 the next was
   asked the moment the holder of the one before answered. A pi takes
   its memory after its holder answers, so the read before the next
   start doesn't yet see it, and item 2 allows for it: a machine with
   room for what it held before the boot begins every one, and one whose
   sessions were parked to make room begins what it has room for. Until
   10 December 2026 a look began three (`BEGUN_EACH`) and a line refused
   for good spent a turn: a laptop that held twenty-eight, whose every
   line was refused, spent four looks refusing twelve, the sixteenth
   session was due nine minutes in, and its person reopened each by hand
   first.
2. MEMORY IS READ BEFORE EACH START, WITH WHAT THE LOOK BEGAN
   ALLOWED FOR. Where under a fifth of the machine's memory is free
   (`MemAvailable` against `MemTotal`) no more is begun at that
   look, which the log says once until a look finds enough, and the
   rest wait for a look that finds more free. A session begun takes
   its memory only as its pi reads its log, so each one the look
   began that isn't here yet (no presence of it on this machine
   says it runs) is allowed 512 MiB off what the kernel says is
   free (`ALLOWED_KIB`, `src/node/begun_memory.rs`), and the look
   stops where what it began would leave under a fifth. NO COUNT,
   AND NO WAIT BUT ITEM 1'S: a machine with memory for every session
   begins every one at one look; one that parked sessions to make room
   begins what it has room for and the rest at the next look, a
   minute on, when those begun have taken theirs where the kernel
   reads it. THE NUMBER: on 11 December 2026 the twenty-six
   sessions a laptop held, an hour after they began and at rest,
   took 357 MiB each at the median and 478 at the most, a pi with
   its children; a worker machine's pi six hours into its work took 623.
   WHAT IT DOESN'T BOUND: a session that says it is here is allowed
   nothing more, though it may still be reading a long log; a look
   allows nothing for what the look before it began; a session at
   work grows past the number. Where memory can't be read, as on a
   Mac, nothing is read or allowed, it never holds a start back,
   and a look is paced by each start's answer alone. Until 11
   December 2026 nothing was allowed for.
3. ONCE A BOOT, ONLY FOR WHAT ANOTHER ASK WOULDN'T MEND. What a
   start came to is kept on its line with the boot it was asked in.
   One that began, or was refused for its line (one that names no
   fence the node can tell) or because the machine has no folder its
   line names, is asked nothing more until the machine next boots,
   and is said in the log once with why. Every other refusal is
   item 5's. The folder is judged by the one refusal: a folder on a
   disk that comes later in the boot is still given up on.
4. HELD BACK, NOT ASKED, WHILE THE MACHINE COULD RUN NONE. A return is
   no new session, so its start tolerates the marks this machine
   declares to keep new work off itself. Before each start the node
   reads the machine as placement does, and where the machine's own
   record says a session there would lack a thing, or a condition of the
   machine refuses every start, it asks for none at that look and marks
   no line; the log says so once for a cause. A record that doesn't say
   holds them back the same way: where the node is told of a record
   and it isn't there (a boot empties its folder, and nothing orders its
   first write ahead of the node's first look), can't be read, or wasn't
   kept within two minutes of now, none is asked, and the log says which
   of the three once. The cost is a machine whose record's keeper never
   writes: it begins no return until the record says, and the log's line
   is where that is read. THE EVENT that ends it is the record saying
   nothing is lacked. The node watches no file for it: it reads that
   record at each minute's look, so the returns begin at the first look
   after the record clears, a minute after at the most, every one at
   that look. On 10 December 2026 a worker machine's node asked both its
   sessions to begin 36 seconds before its machine was handed what they
   need, was refused, and by item 3 as it then stood asked neither
   again.
5. ASKED AGAIN WHILE THE BOOT LASTS, FOR ALL ELSE. A start refused
   for anything but its line or its folder keeps on its line how
   many times it was so refused, and one word made of what the
   machine declares and what its own record says a session there
   would lack: no machine takes it now
   (placement's `nowhere`, as on a machine that holds as many
   sessions as it may), the hour's limits on agents' starts hold it,
   a start of it is still going, the node couldn't start what holds
   it, and any cause this page doesn't name. It is asked
   again at the first look that finds that word changed, and else
   after a wait of 1 minute that doubles with each refusal to 16
   minutes (`WAITS_MOST`) and stays there. Sixteen, since room
   freed is then taken within a quarter of an hour, and a line
   refused a whole day costs ninety asks of this machine's own node
   and nothing far. WHAT STOPS IT: the line begun; the line let go,
   as one whose session runs, left or is resumed by a hold here; a
   refusal for its line or its folder (item 3); and the boot's end,
   after which the next boot asks it afresh. No count ends it while
   the boot lasts: a count would make a cause that passes late a
   lasting one. Asks go the fewest times refused first, every line
   that is due at a look, one after another, so thirty such lines
   cost thirty asks at one look and, from their fifth refusal,
   thirty asks in sixteen minutes.
   There is no jitter, since nothing is dialled and no two machines
   share a look. The log says it once for a session and a cause, and
   the line keeps the refusal's first 240 characters and a count of
   the rest. A node started again in the same boot reads the pace
   from the line; where the line can't be written the pace is kept
   in the node's memory, and a node started again asks it afresh.
   A REFUSAL THAT NEVER PASSES, other than a folder that is gone, is
   so asked each 16 minutes for the whole boot: the node can't tell
   it from one that passes late. WHAT BOUNDS IT is the boot alone.
   WHAT IT COSTS is one start judged by this machine's own node and
   one refused line in the book of starts an ask, ninety a day a
   line, and none of the hour's limits on agents' starts, which a
   refused start spends nothing of. IT ASKS NOTHING FAR, from
   main's 1235th: a return this machine doesn't take is answered by
   this node's own placement alone. Until then each such ask also
   ran every provider's program for what it offers, up to 30
   seconds each, and made nothing. A SESSION THAT RAN IN A FENCE is
   begun as an agent's start, so while the person's stop of agents'
   starts stands, or can't be read, its line is passed over: asked
   nothing and marked in nothing, which the log says once until a
   look finds the stop lifted. The look after the person resumes
   them asks every such line, however long it waited.
6. WHAT A TRY COSTS. The folder of lines is read whole as a look
   begins, after each wait of item 1, for each due line whose
   session a hold here already resumes, and as the look ends; for
   each line asked, one reading of this machine's sessions, one
   start judged and held by this node, the line written once, and
   where the start is refused one line in the book of starts. For
   each line the look comes to start, a reading of the machine's
   declaration and its own record, and one more a look where a line
   keeps a wait, whichever boot marked it; for a line whose session
   ran in a fence, one read of the person's stop a look.
7. A TREE THAT WASN'T ENTERED IS ASKED AGAIN, ON ITEM 5's WAIT. A
   session that ran in a tree its machine cut is begun again within
   that cut, and its start is answered once its holder holds: where
   the cut then fails nothing runs, and the line reads as begun
   (`src/node/tree_again.rs`). The first look ten minutes or more
   after that start marks the line as item 5 marks a refusal, with
   one wait more than it was so marked before, only on word that
   the session never ran: this machine's presence of it was last
   written before the start, it doesn't run here, and no hold here
   resumes it. NO NEW CLOCK: the mark is made by the minute's look
   that keeps the lines and the ask by item 1's look, so ONE SESSION
   COSTS ONE ASK each 11, 12, 14, 18 and then 26 minutes or more:
   the ten minutes, then item 5's wait. WHAT ONE MORE ASK COSTS: one
   start judged and held by this node, one run of the machine's cut
   program by the kept name, and ten minutes on one reading of the
   holds. THE HERD: such lines are begun by item 1's look with every
   other, one after another, none while memory is short or the
   person's stop holds; a line is marked only once no hold resumes
   its session, so it has one cut in flight at the most, and the
   lines whose cut keeps failing come round again each 26 minutes
   or more. NOTHING OF THE NODE'S BOUNDS HOW LONG ONE CUT RUNS: that
   is the declared program's own, as is what a failed cut leaves
   behind; the node's words write nothing. WHAT ENDS IT: the
   session running here; a presence of it written since a begin,
   which says it ran; a hold here that resumes it, while it lies; a
   refusal for its line or its folder (item 3); and the boot's end.
   No count ends it. Where no presence of the session is here the
   look can't tell, says so once and asks nothing.
8. A HOLD THAT ENDED BEFORE ITS SESSION WAS HERE IS ASKED AGAIN, ON
   ITEM 5's WAIT. A start is answered once its holder holds, so a
   session begun again whose program then exits reads as begun
   (`src/node/begun_died.rs`). The minute's look that keeps the
   lines marks such a line as item 5 marks a refusal, with one wait
   more than it was so marked before, only on word that the session
   never said it was here: the hold kept how it ended and that is a
   failure, the session doesn't run here, no hold here resumes it,
   and no presence of it here was written since the begin. Where
   the hold kept no end, a line with no tree is marked ten minutes
   after the begin, on the word item 7 takes. NO NEW CLOCK: the
   mark is the minute's look's and the ask item 1's look's. WHAT
   BOUNDS IT: ONE SESSION COSTS ONE START each time item 5's wait
   is over after a mark: 1, 2, 4, 8 and then 16 minutes after each
   mark, and a mark comes at the first minute's look after the
   hold's end, so never two starts of one session inside a minute
   and, once doubled out, one each 17 minutes or so. WHAT ONE MORE
   ASK COSTS: one start judged and held by this node, one login
   shell, and whatever the program does before it ends; and at each
   minute's look, for each line begun and not here, one listing of
   the ends kept on this machine, 512 read at the most. THE HERD:
   such lines are begun by item 1's look with every other, one
   after another, none while memory is short or the person's stop
   holds. NOTHING ENDS IT FOR GOOD while the boot lasts but the
   session running here, a presence of it written since a begin, a
   hold here that resumes it while it lies, its line let go, or a
   refusal for its line or its folder (item 3). No count ends it: a
   program that fails at every start is begun again each 17 minutes
   or so until the machine boots, and the log says why once each
   time. A HOLD ENDED AS ASKED, or whose program ended well, is
   asked nothing.
9. THE FIRST LOOK'S END WAITS ON ONE JUDGEMENT, ASKED AGAIN A
   MINUTE ON. Once a boot's first look ends, or at once on a node
   started to begin none, the node asks one judgement of its own
   sessions and waits for it, 60 seconds at the most
   (`JUDGED_WITHIN`), before its machine's record says
   `first_look_over` (`src/node/first_look.rs`; PROTOCOL.md, The
   Daemon Interface). Where none ends in that time nothing is said,
   and the look after, a minute on, asks again: ONE JUDGEMENT A
   MINUTE, of this machine's own sessions, asked of nothing far, and
   one such wait at a time. WHAT IT COSTS: that judgement, which
   reads this machine's presences and holds once; and until the word
   is said, on a node that begins sessions, one read at each look of
   a file of 256 bytes at the most beside the kept lines. WHAT ENDS
   IT: the first judgement that ends inside its 60 seconds, after
   which nothing more is asked for as long as the node runs. NO
   COUNT ENDS IT: a node whose judgements never end asks one a
   minute until it is stopped, its record says `false` for as long,
   and a reader that waits on the word waits with it.

Red cases, in `src/node/tests/begins_again.rs`: three lines make
three starts, in order, and none at the next look; a start that
fails is
kept on its line and not asked at the next look; and a machine short
of memory begins none at two looks, says so once, and begins them
when it is not. In `src/node/tests/begun_later.rs`: a return is
begun on a machine marked to take no new session; one held back for
what its machine's own record says a session there would lack marks
no line and is begun at the look after that record names no lack;
thirty held back are all begun at that look;
and one
no machine takes now is asked again at the pace its line keeps, and
at once when what the machine declares changes. In
`src/node/tests/begun_whole.rs`: five lines are all begun at one
look; four refused for good cost a fifth no turn; a machine that
declares its agent by a path in the store, or by another name than
`pi`, has each session begun by that program with the words a
machine declaring `pi` gives its holder; a model that is no plain
name is refused for its model; a line not asked yet is told
with what it waits on; five on a machine with memory for three are
begun three at one look, which says why it stops, and two at a
later one; and five that each say they are here before the next is
asked are all begun at one look. In
`src/node/tests/tree_again.rs`: a session whose tree wasn't entered
is left as begun while a hold here resumes it, marked once none
does, told as waiting and asked again at the look that finds its
wait over; and one whose presence was written since its begin is
neither marked nor said. In `src/node/tests/begun_died.rs`: a
session begun again whose hold kept a failing end is marked at the
next look with the hold, the program it was begun as and how it
ended, told as waiting, its last line said once, and asked again at
the look that finds its wait over; and one with no tree whose hold
kept no end is left as begun for ten minutes and marked after. A
pin there: one whose hold was ended as asked, and one whose
presence was written since its begin, are not marked.

## 15. A Session's Entries Asked of Another Machine

The person's own login asks a node for a session's entries, and a
session the record shows on another machine is asked of that machine
over the link that reaches it, whichever of the two dialled it
(`src/node/entries.rs`; `Asks::entries` in `src/link/starts.rs`;
PROTOCOL.md, where a session's entries are said as data). Nothing
here loops and nothing is asked again. This section is here for
what one ask may hold, and for how long.

1. ONE ASK, NEVER AGAIN. The node puts the ask to the link once. An
   ask the link's end doesn't take within 30 s (`ANSWERED_WITHIN`),
   one whose link dropped first, and one that an end or a link too
   old for it can't be handed are each refused to the asker, saying
   which. The node asks no machine again: the person's program asks
   again by its own hand.
2. ONE OF FOUR TURNS, 385 SECONDS AT THE MOST. The ask takes one
   of the 4 turns the person's login has for sessions here
   (`HERE_AT_ONCE`) before it is put, and keeps it until its answer
   is let go: up to 25 s for a link let rest to be dialled again
   first (`DIALLED_WITHIN`), up to 30 s to be taken, then 330 s
   (`LONGEST` and `LAST_WITHIN`) until the node hangs up on an
   answer that hasn't ended. An ask past the four, far or near, is
   refused at once in the busy words and never waits. ITS COST:
   four far asks that are taken and never answered refuse the
   entries of a session HERE for that long. While the link is
   awaited and the ask is being put, neither its asker's hang-up
   nor that clock is watched.
3. TWO OVER ONE LINK, AND EIGHT THAT FOLLOW. The other machine's
   end answers 2 at once over one link (`AT_ONCE` in
   `src/link/entries.rs`) and, apart from them, 8 that follow
   (`FOLLOWS_AT_ONCE`, which is its node's 8); its node answers 4
   made over links in all (`AFAR_AT_ONCE`) and 8 that follow
   (`FOLLOWS_AFAR_AT_ONCE`); one past any of them is refused
   there, which the asker hears as the answer's end, after it was
   told which machine is asked. Asks by sessions are counted apart
   at both: 2 and 8 over one link, and at the node 4 and 8
   (`AS_SESSIONS_AT_ONCE`, `FOLLOWS_AS_SESSIONS_AT_ONCE` in
   `src/node/entries/turns.rs`), so agents that all ask at once
   refuse one another and never the person, and the person's asks
   refuse no agent's.
4. NO MORE THAN EIGHT AHEAD. The other end says no more than eight
   pieces ahead of those this end handed its asker (`RUN_WINDOW`;
   over a link that machine dialled, `RUN_AHEAD` between this node
   and the link's process too), so a reader that writes faster than
   the asker reads waits there. This machine's end of the link
   counts none of them: an end over there that keeps to no window
   is held by nothing here but the answer's clock. The node does
   count what a link that machine dialled writes it, and lets go
   the ask of one that writes more than eight ahead.
5. THE FAR READER ENDS WITH ITS ASKER. An asker that hangs up, and
   the node's own hang-up at its clock, let the ask go over the
   link, which ends that machine's reader, as the link's own end
   does; that machine's node ends it at bounds of its own besides.
6. A FOLLOW IS ASKED AGAIN BY ITS ASKER, NEVER BY A NODE. An ask
   that says `follow`, of a session here or on another machine, is
   answered as entries are written, under the bounds any ask has:
   300 s (`LONGEST`), but where it is asked on the session's own
   machine (item 8), and the most bytes (`SAID_MOST`), at either of
   which the node that runs the reader ends it with a `Cut`. That
   node says `Quiet` each 15 s (`QUIET_EVERY`) in which it sent
   nothing, so an asker need not guess by a clock of its own
   whether a quiet answer has died. WHO ASKS AGAIN, AND ON WHAT:
   the asker alone, on a `Cut` (after the entry it names, the
   whole where it names none) and on a link lost or a node that
   hung up (after the last entry it read whole). No node asks
   again, here or over a link, and no node keeps a follow across
   its own restart. WHAT AN ASK AGAIN COSTS: one reader run on the
   session's machine, handed `after`, and one turn; over a link,
   one of the 8 follows its far end answers at once besides (item
   3). A
   session followed for an hour has a reader run for it twelve
   times at the least, but one followed on its own machine, which
   has the one (item 8). WHAT BOUNDS THE HERD: follows take turns of
   their own, 8 here (`FOLLOWS_HERE_AT_ONCE`) and 8 made over
   links (`FOLLOWS_AFAR_AT_ONCE`), beside the 4 and 4 of the rest;
   a ninth is refused at once, never held, in words that tell its
   asker to ask without following and to follow again only once
   one has ended. A node that starts again under any count of open
   pages so runs 8 followed readers for the person's login at the
   most and 8 for links, and 4 and 4 more for askers that fall
   back to a read. ITS COST: the node paces no asker, so one that
   asks to follow again at once after each refusal is refused as
   often as it asks, each a line written and no reader run; and 8
   pages that follow refuse a ninth its follow for as long as they
   stay open, though never a read for want of a turn a follow
   holds, of a session here or on another machine: over a link a
   follow takes none of the 2 turns a read has (item 3). An end
   from before that count answers 2 of both kinds together, so of
   a machine on such a build two pages that follow have every
   further ask for its entries fail for as long as they stay open.
7. THE COMMAND THAT FOLLOWS ASKS AGAIN AT A `Cut` AND NOWHERE
   ELSE. `mycelium entries --follow` is such an asker. WHAT ASKS
   AGAIN, AND ON WHAT: the command, at once, on a connection of
   its own, each time by something the node said. (a) After the
   entry a `Cut` names, where
   that isn't the one the command asked after and that answer
   held a whole line, which the command printed: a node names an
   entry having sent it whole, so each such ask has read
   something new, and a log of any size is read in asks that each
   end; such an ask says no `last`, whatever the first said
   (`--last`), so all that follows the entry is said and a count
   of the last leaves out nothing written since. (b) The same
   again (its `last` with it, whether that answer held a whole
   line or none: a reader only slower than the node's quiet is
   asked for its page again and never for the whole log, and the
   count leaves out only what the log gained past it while no
   answer read it; the command as first made for a page, on 11
   December 2026, asked again without it after an answer that
   held no whole line),
   where the node said `Quiet` in that
   answer, no line was cut short, and the answer ended no sooner
   than 15 s after its ask: a node says `Quiet` only having sent
   a follow nothing for 15 s (`QUIET_EVERY`), and the command
   holds the answer to that time by the one clock it reads, so
   each such ask cost a wait of the node's own, whatever the node
   said, and where the session wrote nothing it is one ask each
   300 s (`LONGEST`) over a link and none on the session's own
   machine (item 8), but the one a session carried to another
   machine costs: a node cuts the follow of such a session only
   after a `Quiet` said in the same answer (item 8), so the
   command asks again there whatever that answer held, and its
   ask is put over the link. Until the change after 11 December
   2026 it
   took the node's `Quiet` for the wait, and one saying `Quiet`
   and `Cut` at once was asked again at once, without end. WHAT IS
   NEVER ASKED AGAIN: a `Cut` that is neither, which says nothing
   of what asking again would read or cost, ends the command 75;
   a refusal, a reader that failed, a node that hung up and a
   link lost each fail it. So a node that starts again, a node
   answering its 8, and a node or reader that cuts at once,
   having sent no whole line, whether or not it said `Quiet`, are
   asked by no command left running. WHO OWNS ASKING AGAIN THEN:
   whoever ran the command, at a pace of its own; at 75 after the
   last entry it read whole, giving up where 75 comes again with
   no entry between. The command ends, asking nothing again, once
   what it prints to has closed, which it learns as it prints,
   and by a look each time the node says `Quiet` where the system
   says a closed pipe to a look, as Linux does: so a follower
   whose reader has gone leaves a quiet session's turn at the
   node's next `Quiet`, where it held it for as long as the
   session wrote nothing.
   ITS COST: a node frees an answer's turn once it has written
   the `Cut`, a moment after the command can read it, so where
   the node's other turns are taken the ask again may come before
   that turn is free, or after another asker took it, and the
   command then ends refused; each ask again prints again what
   its reader says
   before its first entry; an answer that ran its 300 s sending
   lines that are no entry, never 15 s apart, ends the command 75
   though asking again might have read on.
8. A FOLLOW ASKED ON THE SESSION'S OWN MACHINE STANDS: NO CLOCK
   ENDS IT, AND ITS ASKER TAKES EACH LINE WITHIN 30 SECONDS. From
   the change after 12 December 2026 a follow that the person's
   login asks of the node whose own reader reads the session
   (`Begun::stands` in `src/node/entries.rs`) is not cut at 300 s.
   Its reader, the one it began with, stands until it has said the
   most bytes (`SAID_MOST`, a `Cut`), it ends, its session is
   carried to another machine (below), or its asker hangs
   up or is hung up on. Every ask made over a link, a follow among
   them, keeps its 300 s and its 330 s as they were (items 2 and
   6). THE NEW BOUND: a line the node has written such an asker
   that is not taken within 30 s (`LAST_WITHIN`) has the node hang
   up on it, within that line and with no last line, and say so
   once in its log, naming the asker by the session's id and the
   entry it asked after and by nothing else. WHO ASKS AGAIN, AND ON
   WHAT: the asker alone, after the last entry it took whole, as
   after any hang-up (item 6); no node asks again. WHAT ENDS IT
   ONCE ITS SESSION IS CARRIED: the node that answers it. Whether
   a follow stands is judged once, as its ask begins, by the
   record showing the session on no other machine, and a session
   carried since writes its log where it went, so this machine's
   reader has no more to say of it. Each time the node has said
   `Quiet` (each 15 s it sent nothing) it asks its record again
   (`Carried` in `src/node/entries/carried.rs`), and where the
   record shows the session on another machine it ends the
   reader and ends the follow with a `Cut`
   after the last entry it said whole, or the entry the ask
   named, as
   `that session runs on MACHINE now: ask again after this entry`,
   and with no entry where neither was, as
   `that session runs on MACHINE now: ask again`.
   Its asker asks again as the `Cut` says, and that ask is put to
   MACHINE over the link that reaches it, under the bounds any
   ask made so has (items 1 to 6). The `Quiet` is said first and
   the `Cut` after it, in the one answer, so the command that
   follows asks again at that `Cut` by its own rule (item 7),
   whatever the answer held: until the change after 13 December
   2026 the `Cut` was said in the `Quiet`'s place, and a follow
   that had passed no entry, its session carried before the
   answer's first beat, ended that command 75. A READER THAT
   ENDED BADLY FAILS ITS ASK WITHIN 1 SECOND: its `Failed` ends
   with the last line that holds anything of what the reader
   wrote on its error stream, that line's last 256 bytes, after
   `...` where the line was longer, and the node's log says how
   the reader ended and none of those words, which may name a
   session or quote an entry and are its asker's alone. What the
   reader started may hold that stream open for good, or write on
   it for good, so the node waits for the stream's end 1 s past
   the reader's own at the most (`WHY_WITHIN` in
   `src/node/entries/last_word.rs`), looking at the time before
   it looks at the stream, and then says the `Failed` with what
   the stream held, of any ask for entries, here or over a link.
   The reader has ended, so what it wrote is in the stream
   already, and at that time the node still takes what the stream
   holds, 65536 bytes at the most (`LEFT_MOST`) and waiting for
   none: the second loses none of the reader's own words, however
   loaded the machine, and a stream written on without end holds
   a turn no longer than the second. WHAT STANDS IN
   THE CLOCK'S PLACE: the follows' own turns. 8 follows asked of a
   node by its own machine's login are answered at once
   (`FOLLOWS_HERE_AT_ONCE`), those of sessions on another machine
   among them, which run no reader here: so 8 readers stand on one
   machine at the most, each for as long as its asker stays and
   takes its lines. Beside them run the readers of the 8 follows
   made over links (`FOLLOWS_AFAR_AT_ONCE`), each cut at 300 s,
   which one link may carry all of (item 3): 16 readers follow on
   one machine at the most. A ninth of either is refused at once
   and never held: here as
   `8 asks to follow a session's entries are being answered here
   already, the most at once: ask without following, and follow
   again once one has ended`,
   and over a link the same with `made over links` after
   `entries` and before `are`. A ninth over a link that already
   carries 8 is refused by that link's end before the node is
   asked, in the end's own words (`protocol/a-link.md`, frame
   33). An asker whose own node keeps to its 8 is so refused only
   where it asks a follow as it lets another go and the ask
   crosses the link ahead of the word that lets go, which nothing
   orders. ITS COST: 8 pages left open on
   sessions of their own machine hold its 8 turns for as long as
   they stay open, with no moment each 300 s in which another
   could take one, and a ninth follow there is refused for that
   long, though never a read. A node knows a line untaken only by
   its own write waiting, and a write waits only once the
   connection holds no more: of a session at rest the node writes
   8 bytes each 15 s (`Quiet`), so an asker that stays and reads
   nothing keeps its turn until its connection holds no more. The
   node asks its end of a connection a follow stands on, and of
   no other, to hold 256 bytes unsent at the most (`SO_SNDBUF`,
   `HOLDS_MOST` in `src/node/entries/untaken.rs`). Linux gives
   such an ask its least, 4608 bytes, which takes 6 such lines:
   the 7th waits, 105 s after the asker read last, and the asker
   is hung up on 30 s after that, 135 s in all (measured 13
   December 2026), where the connection as it comes took 278
   lines, about 70 minutes (measured 12 December 2026), and the
   clock freed that turn at 330 s. Each line of a follow that
   stands is so written 4608 bytes at a time at the most, as its
   asker takes them. A Mac gives the 256 bytes asked, and a
   connection there takes 28 lines of an asker that reads nothing,
   the answer's first among them (measured 13 December 2026). By
   those 28 lines and a `Quiet` each 15 s, the 28th `Quiet` is the
   line that waits there, 420 s after the answer's first, and the
   asker is hung up on 30 s after that, about 450 s in all: a time
   reckoned, not measured, since none was measured there. A
   reader that has ended while something it
   started holds its output open is waited on as one that stands,
   for as long as its asker stays, where the clock ended that wait
   at 300 s. A reader that hangs under a follow that stands is run
   anew by nothing, where the clock ran one anew each 300 s. The
   record is asked where a session runs only as the node says
   `Quiet`: a follow whose reader says something each 15 s is
   not cut for a session carried while it does.
9. SESSIONS ASK ONCE, AND FEW AT ONCE. A session's ask is put
   once: the first wait is none, the tries are one, and the node
   asks nothing again, here or over a link. One session has 2
   answered at once and 4 that follow (`ONES_AT_ONCE`,
   `ONES_FOLLOWS_AT_ONCE` in `src/node/entries/turns.rs`), here
   and over links together; all sessions have 4 and 8 answered by
   this machine's reader (`SESSIONS_HERE_AT_ONCE`,
   `FOLLOWS_SESSIONS_HERE_AT_ONCE`), apart from the person's 4 and
   8. An ask past any of them is refused at once in words that
   name the count and never waits, so agents that all ask at once
   refuse one another and take no turn of the person's. An ask
   over a link holds its session's turn up to 385 s as item 2
   says, and none of the node's. A session that asks at the worker
   socket (`src/node/worker/entries.rs`) is counted as the session
   its hold is proved for and takes these same turns; the node's
   log says a line of each ask begun there about once a minute
   (`TOLD_AGAIN` in `src/node/worker/reads.rs`). Of the asks
   refused there it says one line of a hold and then none of that
   hold for 60 s (`SAID_AGAIN` in `src/node/entries/refused.rs`),
   and 16 lines within any 60 s over all holds (`LINES_MOST`); the
   asks past either are counted and said beside a later line. It
   remembers 64 holds (`REMEMBERED_MOST`), each by an id of 64
   bytes at the most, which `hold::is_an_id` bounds: an ask in a
   hold of any other id is counted by nothing. That is 8,192 bytes
   at the most in all. It keeps no clock: a count stands unsaid
   until the next ask is refused. An ask made as a session over a
   link that the book of starts refuses as another's has the
   node's record of carries
   read once, whole, on the node's thread, to judge whether the
   node carried the asker to the machine that asks (`carried_to`
   in `src/node/entries/as_session.rs`): as often as such an ask
   comes, from its maker or not, which nothing bounds but the
   asker, since the start is judged before the ask is held to
   its maker. What one read costs is measured in the row of a
   node's look reading that record, where its trim is owed, and
   nothing is asked again. `mycelium entries` asks there for
   a session that has no node socket, once, and with `--follow`
   again as item 7 says and nowhere else. ITS COST: four asks by
   sessions that a machine's reader took and never answered refuse every
   other session's read of that machine for up to 330 s, and never
   the person's. NOTHING ASKS AGAIN BUT `mycelium entries --follow`,
   as item 7 says: no harness tool asks a node for a session's
   entries as a session today. The head that brings one brings its
   first wait, its spread, its most tries and what ends them to
   this item, in numbers, before its gate.
