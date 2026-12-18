## A Link

`link::run` runs one end of a link over any byte stream. Both ends run
the same code, each line a JSON value.

A link's first line is at most 64 KiB, its ending apart, since a hello
is read before any membership has admitted the end that sent it. An end
sent a longer one, ended or not, ends the link, and the link's failure
says the most and how the line began, unless the other end also closed
before it took this end's hello, which is said as that is. A link ended
by its first line never stood, as one whose hello is refused. A hello
can so never grow past 64 KiB: an end built since ends the link at a
longer one before it reads what version it says.

That most bounds only what an end that never ends its first line has
this one keep. A membership checks only what an end says of itself, and
each end says its realm first, so an end that reaches a link can say a
hello that is admitted and then send a line that never ends. Nor does
the reading wait on admission: lines after the first are read as they
come, until an end turned away has its reading dropped.

No line after the first has a most length yet. One frame an end
sends as it should has no largest: a `Holds`, which a look cuts at
4 MiB of keys and states, but which is longer where one file's state
is, where it answers with the deletions an end took, and where a
worker's settled versions are joined into it. A `Have` names no more
than 48 MiB of message ids and 8 MiB of its machine's living
sessions, so its line is under 57 MiB. A `Replies` says no more than
4 MiB of a talk at a look, the rest at the looks after. A `File`
sent whole, to an
end built before files crossed in pieces, carries no more than 32 MiB
of the file, so its line is under 45 MiB but for the file's state,
which is as long as the machines its version names. A most over every
line would end the links that carry those, so each is to be bounded
where it is made, and only then is every line held to a most, an end
failing its own write of a longer one.

The lines are:

1. `{"Hello": {"machine", "realm", "version",
   "arrangements",
   "away",
   "biddings",
   "brakes",
   "carries",
   "carries_starts",
   "chemosense",
   "ended_here",
   "ends",
   "ends_starts",
   "entries",
   "entries_as",
   "facts",
   "feeds",
   "got",
   "hands",
   "homes",
   "hyphae",
   "joins_back",
   "lays_ahead",
   "lends",
   "lists",
   "many",
   "moves",
   "parks",
   "patches",
   "plain_runs",
   "proves_from",
   "regrows",
   "rehearsal",
   "releases",
   "renames",
   "reopens",
   "runs",
   "seats",
   "secrets",
   "senses",
   "sessions",
   "settles",
   "settles_landed",
   "shows",
   "stands",
   "starts",
   "starts_of",
   "stays",
   "steers",
   "steers_on",
   "steers_surface",
   "stood",
   "stops",
   "swears",
   "takes",
   "takes_pi",
   "unattended",
   "unbegun",
   "updates",
   "uses",
   "views",
   "watched",
   "watched_most",
   "ways",
   "weighs"}}`,
   first, from each end. An end writes the words after `version` in
   alphabetical order and reads them by name, in whatever order they
   come. Each end's
   membership admits the other or refuses it, and nothing else crosses
   until it has. `facts` says the end hears and says what a machine is; an end
   older than it says nothing of machines and is sent nothing. `starts`
   says it carries starts, and `steers` steers; an end older than either
   is asked none of it. `releases` says the end's way to the other
   end's machine can release that machine, as a provider's program can;
   only such an end is told the machine has handed over. It is a word
   of the sayer's own dial, so it stands only from the end that
   dialled the link: said by an end this machine's node dialled, which
   has no way in here by that link, it is taken as unsaid by all that
   reads the hello, and the log says so. So is one said over a link
   no key pinned to the sayer's name let in, since that name is its
   own word alone (A Shared Quest). `updates` says
   it carries update asks, `runs` runs and `carries` carry asks; an end
   older than any of them is asked none of it. `shows` says it tells of
   the carries its node ordered and keeps those the other end tells of;
   an end older than it is told none. `ends` says it carries an end of a
   session held there; an end older than it is asked none.
   `ends_starts` says it takes an end asked for a start's starter, as
   below; an end older than it is asked none, since it would read
   that asker as no frame it knows and close the link.
   A hello from before this may say `ends_orphans`, that it takes an
   end passed, once a start's starter has ended, to that starter's
   orchestrator; the word is read past, since no end is asked such
   an end (`End`, below). `lends`
   says it carries lends, as below; an end older than it is asked none.
   `reopens` says its node judges a reopening relayed to it
   (`"Start"`); an end older than it is asked none. `parks` says it
   keeps a session parked on the other machine as parked, its process
   gone and its address there to send to, which wakes it; only such an
   end is told of one, since an end older than it would take it as
   running. `plain_runs` says its node runs the person's run sent to it
   as an agent's (`asked_by`) through a shell that reads no profile of
   its home; an end older than it would drop `asked_by` and run it
   through the login shell, so none is asked of it. `feeds` says it
   carries a fed run's input, a piece a `Feed` against its own
   `FeedTaken`, as below; an end older than it would read no piece, so
   a run that is fed is not asked of it. `hands` says it
   hands a lend it is handed to its node, as below; an end older than
   it is handed none. `patches` says it takes a presence as what moved
   of it (`Patch`, below); an end older than it would skip one and keep
   the presence it had, so it is sent each whole. `takes` says it is
   asked to take a signed build (`Take`, below); an end older than it
   is asked none. `takes_pi` says it is asked to take pi too; an end
   older than it reads a take of pi as a `Take` it can't read, which
   ends its link, so it is asked none. `stood` says it answers how its
   machine's take went (`Stood`, below); an end older than it would
   skip the frame unread, so it is asked none. `stays` says it hands
   its node an ask to lay
   or lift the mark that keeps its machine on the build it runs
   (`Stays`, below), or refuses it saying why; an end older than it
   would skip the frame, as one it can't read, and its asker would
   wait on an answer that never comes, so it is asked none. `hyphae`
   says it answers a quest asked of its node
   (`Hypha`, below), or refuses it saying why; an end older than it
   would skip the frame, as one it can't read, and its asker would
   wait on an answer that never comes, so it is never sent one.
   `senses` says it answers what a worker of its machine's, or a machine
   its machine made, asks to be told of an outside source its machine
   reads (`Senses`, below), or refuses it saying why; an end older than
   it would skip the frame, so it is never
   sent one. `views` says it reads the answer to a view asked of a
   quest ([A Quest's Open View](the-socket/hyphae.md#a-quests-open-view)), of whatever
   kind; an end older than it can't read one and would end the link
   at the frame it rides in, so it is asked none and answered none.
   `ways`
   says it says the ways its machine holds to the other end's and
   keeps those it is said (`Ways`, below); an end older than it would
   skip the frame, so it is sent none. `many` says that, a worker, it
   tells another worker up to 256 of its machine's sessions and keeps
   as many of that one's (Presence, below); an end older than it keeps
   64, so it is told no more. `seats` says that, a made machine, it lets
   a sibling machine's arrival of a session that carries itself (see
   what a worker is asked, below), and opens its refusal of an arrival
   with `nothing started:` to an end that says `seats` too; an end older
   than it lets only a carry its maker told of and refuses in other
   words, so no made machine parks a session toward it. `brakes` says it
   tells its node of every take that names its machine, or says it is
   passed on, as one passed on, whoever asks it but the machine that
   made it (`Take`, below); an end older than it may hand one heard
   ahead of its asker's facts on as a plain take, which no mark holds,
   so it is asked no build by name. A build a node proved is passed on
   to an end that doesn't say it, as before the word, so the mark of a
   made machine whose end is older than it may not hold one heard that
   early; and that is so of each one a take by name names after its
   first, which the first's node passes the build on to. The word is the
   end's: its node is what reads the mark, and a node from before the
   mark behind a newer end holds nothing. `homes` says it hands its
   node the start of a session that a machine its machine made carries
   back to it, while a carry it asked that machine itself for the person
   stands unanswered, and asks no carry back of a worker it would
   start nothing for (`Carry`, below); an end older than it refuses
   that start as each a worker asks, so a made machine carries none back
   to it. `lists` says it keeps, for its node's list alone, a worker's
   word of a session living on a machine that worker links itself
   (Stubs, below): only an end says it whose node keeps such words
   and whose link is one to a worker by its way in, since any other
   would let each word go and never say which machines it reaches;
   an end older than it says in its log each such word it lets go,
   and a worker machine says one again as its session's state moves, so
   one tells neither. `unbegun` says it hands its node an ask
   whether an arrival began no session there (`Unbegun`, below), or
   refuses it saying why; an end older than it would skip the frame,
   and its asker would wait on an answer that never comes, so it is
   asked none.
   `regrows` says it hands its node an ask to regrow a session of
   its machine (`Regrow`, frame 40), or refuses it saying why; an
   end older than it would skip the frame, and its asker would wait
   on an answer that never comes, so it is asked none.
   `secrets` says it hands its node a secret's value the
   other end's machine sends it (`Secret`, below), or refuses it
   saying why; an end older than it would skip the frame, so none is
   sent to it. `stops` says it hands its node an ask that a stop's
   record be kept on its machine or dropped there (`Stops`, below),
   or answers it that its machine takes the asker for no maker of
   its own; an end older than it would skip the frame, and its asker
   would wait on an answer that never comes, so it is asked none.
   `weighs` says it answers whether an arrival would be let before
   its carry (`Weigh`, below); an end older than it would skip the
   frame, so it is asked none, and the carry that would ask it is
   refused. `stands` says it hands its node an ask how sessions
   stand on its machine (`Stands`, below), or refuses it saying why;
   an end older than it would skip the frame, and its asker would
   wait on an answer that never comes, so it is asked none.
   `uses` says it hands its node an ask what sessions use on its
   machine (`Uses`, frame 43), or refuses it saying why; an end
   older than it would skip the frame, so it is asked none.
   `sessions` says it hands its node an ask of its machine's own
   sessions (`Sessions`, frame 46), or refuses it saying why; an
   end older than it would skip the frame, and its asker would
   wait on an answer that never comes, so it is asked none.
   `starts_of` says it hands its node an ask that the starts agents
   ask of its machine be stopped, resumed or listed (`StartsOf`,
   below), or answers it that its machine takes the asker for no
   maker of its own; an end older than it would skip the frame, and
   its asker would wait on an answer that never comes, so it is
   asked none.
   `entries` says it hands its node an ask for a session's entries
   (`Entries`, below), or refuses it saying why; an end older than
   it would skip the frame, and its asker would wait on an answer
   that never comes, so it is asked none.
   `unattended` says its node keeps a start as one nobody attends
   where the start says so (a start's `unattended`, The Socket); a
   node older than it reads such a start without the word and starts
   a session that asks as an attended one does, so an end that
   doesn't say it is asked no start and no reopening that says the
   word, and their asker is told what would mend that.
   `renames` says it reads the word that a hypha it shares was
   renamed (`Renamed`, A Shared Quest); an end from before it can't
   read that word among what the share says, so it is said none,
   and neither id of a hypha renamed. Each end says
   `"renames": true`.
   `watched` says it takes the sessions a worker's viewers show
   (`Watched`, in 4 below) and tells each with its `footer` while it
   is named; an end older than it skips the frame, as one it can't
   read, so none is sent it. `watched_most` is how many names it
   takes in one such frame, 64; an end whose hello says no number is
   sent none either.
   `entries_as` says it reads which session asks a session's entries
   (the `asker` of `Entries`, below) and hands such an ask to its
   node as that session's (`EntriesAs`, The Socket); an end older
   than it passes over the key, and its node answers the ask as the
   person's own, so no ask that names one is sent to an end that
   doesn't say it.
   Each word from here to `machine` has a paragraph of its own, in
   alphabetical order.
   `arrangements` says it takes an arrangement the other end's node
   keeps (`Arrangement`, frame 38) for its own node; an end older
   than it skips the frame, as one it can't read, so none is sent to
   an end that doesn't say it. Each end says `"arrangements": true`,
   and an end its node keeps sends them.
   `away` says it reads that the other end's node answers that end
   no more (`Away`, frame 34) and that it answers again (`Back`,
   frame 35); an end older than it skips both, as frames it can't
   read, so neither is sent to an end that doesn't say it. Each
   end says `"away": true`, and an end that runs apart from its
   node sends both.
   `biddings` says it takes a bidding the other end's node keeps
   (`Bidding`, frame 37) for its own node; an end older than it
   skips the frame, as one it can't read, so none is sent to an end
   that doesn't say it. Each end says `"biddings": true`, and an
   end its node keeps sends them.
   `carries_starts` says it hands its node the carry of a lane
   that the cell that started it asks (`Carry` with `starter`,
   frame 16) as that cell's and no program's; an end from before it
   would drop which cell asks and hand the carry on as a program's,
   so it is sent none. Each end says `"carries_starts": true`.
   `chemosense` says it answers a chemosense asked of its node
   (`Chemosense`, frame 39), or refuses it saying why, and reads
   the answer to one it asked; an end older than it would skip the
   frame and would end its link at an answer, so none is asked of
   it and none it asks is answered.
   `ended_here` says it takes how the holds its machine's relayed
   starts began on the other end's machine ended (`EndedHere`,
   frame 41) for its own node; an end older than it skips the
   frame, as one it can't read, so none is sent to an end that
   doesn't say it. Each end says `"ended_here": true`.
   `glimpses` says it hands its node an ask to read what a daemon on
   its machine serves (`Glimpse`, frame 36), or refuses it saying
   why; an end older than it would skip the frame, and its asker
   would wait on an answer that never comes, so it is asked none. No
   end says it yet.
   `got` says it takes a worker's word of the lines it got by other
   links (`Got`, frame 42) and holds its own copy of one a worker
   sends on itself for that word; an end older than it skips the
   frame, as one it can't read, so none is sent to an end that
   doesn't say it. Each end says `"got": true`.
   `joins_back` says it hands its node an ask to join back a window
   that waits on the other end's machine (`JoinBack`, frame 48), or
   refuses it saying why; an end from before it would skip the
   frame, so it is asked none.
   `lays_ahead` says it hands its node an ask to lay a pass ahead of
   a session's carry on its machine, or to drop that landing
   (`LayAhead`, frame 49), or refuses it saying why; an end from
   before it would skip the frame, and its asker, which waits with
   no bound, would wait until the link fell, so it is asked none.
   `moves` says it hands its node an ask of the moves its machine
   holds (`Moves`, frame 51), or refuses it saying why; an end from
   before it would skip the frame, so it is asked none and its
   asker is told so at once.
   `proves_from` says its node writes `from_proved` only into a
   line whose sender it proved, and strikes the key from every
   other line it hands on; from an end that doesn't say it the key
   is struck, since an end from before it sends a file whole. Each
   end says `"proves_from": true`.
   `rehearsal` says its node keeps a start as a rehearsal where
   the start says so (a start's `rehearsal`, The Socket), and that
   its end says its node's word of a rehearsal beside a held
   session's presence (`rehearsalAs`, in 4 below); a node older
   than it reads such a start without the word and starts a
   session whose asks reach the person, so an end that doesn't say
   it is asked no start and no reopening that says the word, and
   their asker is told what would mend that and where a rehearsal
   is started in the meantime. A start that says both words to an end
   that says neither is refused for `unattended`. Each end says
   `"rehearsal": true`.
   `settles` says it hands its node an ask to let go the trees a
   carry left on its machine (`Settle`, frame 47), or refuses it
   saying why; an end from before it would skip the frame, and its
   asker would wait on an answer that never comes, so it is asked
   none.
   `settles_landed` says it hands its node an ask to take the
   scratch a carry left on its machine, on the arrival file handed
   (`SettleLanded`, frame 50), or refuses it saying why; an end
   from before it would skip the frame, and its asker would wait
   half an hour on an answer that never comes, so it is asked none.
   `steers_on` says it passes on a steer whose frame names another
   machine as the one its session lives on (`Steer`, frame 10); an
   end older than it drops the word unread and writes the steer
   into an inbox of its own machine, where no session reads it, so
   no steer for another machine is sent to an end that doesn't say
   it. An end that says it hands such a steer to its machine's
   node, which alone passes one on.
   `steers_surface` says it reads the `surface` a steer's frame says
   (`Steer`, frame 10) and has its node mark the steer by it; an
   end older than it drops the word unread and delivers the steer
   with no mark, which its session reads as the person's own line,
   so no steer a page asked is sent to an end that doesn't say it.
   `swears` says it keeps the key its carries are sworn by, said it
   by the machine that made its own (`SwearBy`, frame 44), and takes
   the lines of carries a made machine swore to (`Sworn`, frame 45);
   an end older than it skips both frames, as ones it can't read,
   so neither is sent to an end that doesn't say it. Each end says
   `"swears": true`.
   `machine` is the name the end's machine goes by, one name for every
   command there: the node's `--machine`, else the system's name up to
   its first dot, which the node records in its folder's `machine` file
   as it starts, before it records its realm: the realm is what lets a
   link in, so a link that finds the realm its node settled finds the
   name, a name that can't be recorded leaves no realm, and a node of
   another realm than its machine's is refused before it records one.
   The order holds no more than that: a realm one of the machine's
   own commands settled has only the name a node left there before,
   if one did, a realm that can't be recorded leaves the name
   standing, and where the realm stood before, a link dialled before the node
   records its name goes by the one the last node left. Any other
   command takes its own `--machine`, else that
   record, else the system's name, so a link the other end starts with
   no `--machine` goes by the node's name. A name that isn't a mesh name
   (letters, digits, `-`, `_` and `@`), as a guest's `(none)` isn't, is
   refused, saying to pass `--machine`. An end that hears a hello
   under a name that isn't one refuses the link as it hears it,
   before anything says the name, having said its own hello and no
   frame more. What refuses it says how many bytes the name was and
   never the name: an end the node dialled says it in the node's
   log, and a link that came in, a process of its own, says it to
   the far end alone, once that end has gone or said more.
   A way that pinned no name pins none by it, nor by any hello
   refused before its claim is taken, as one of another realm is;
   so wherever this page says a way is held to the first name said
   over it, that is the first said in a hello let past to its
   claim. Where the node's dial was pinned to a name already, the
   refusal is kept as why that name's link was refused, unless that
   is the name the node dials the machine that keeps copies under,
   whatever the case of its letters; of a link that came in and is
   refused so, nothing is kept. Two ways ask the name ahead of its
   shape and say the one given in what refuses it, its controls
   escaped. The dial held to a file of keys, which reaches the
   machine that keeps copies, says it whole and keeps that under
   the name the node was told. A link let in by a key whose line
   says its machine keeps copies, on a node told the name that
   machine comes in under, says its first 200 characters to the far
   end and keeps them as it says them, as said of
   `refused-keys.jsonl` below.
2. `{"Have": {"messages": [ids], "living": [sessions]}}`: the messages
   the end holds within the link's reach, all of them up to a most
   said below, and its machine's living
   sessions, with, to an end saying `parks`, those parked this boot: a
   park whose presence names an earlier boot has no holder left to wake
   it, and one naming no boot is taken as this one's. A hosted session
   its pi host woke this boot is living too while its presence names no
   owner and says neither `parked` nor `ended`, as a host writes it
   until its pi's first publish; its top-level `boot` bounds it as an
   owner's does a park, and one naming no boot stands only if its `at`
   is since this boot began. No other machine's word is kept for it
   meanwhile, nor does a worker take its names. An end older
   than `living` names none, and every session of its machine out of
   reach is let go, to come again as it sends each.
   The reach goes back to ten minutes before the end last heard the
   other, as long as an end notes a line a far end holds, and never
   past the mesh's week, so a link never hands back what the other
   end has let go. So a line an end kept minutes late, by another
   machine, while no link stood is sent over the next link or named
   in the other end's `Have`; one so kept that is stamped more than
   ten minutes before the other end was last heard crosses no link,
   unless the last link held it back. An
   end of a build that reaches back one
   minute is sent again, as each link opens, what it holds of the
   nine before, and keeps each once. A link whose other
   end fell silent
   stands for minutes before it ends, so what was sent into it is
   offered again. A link that drops again before the other end is heard
   a minute after this end sent what it lacked leaves the reach where
   that link began, as does one that fails as it opens, or a node
   stopped or killed in that minute, so a quick second drop loses
   nothing either. A
   first link reaches back to nothing, since a
   session takes every message that arrives as new, and a week of talk
   from before the machines were linked was never its to hear. The
   link after it reaches from where the first was last heard, so up
   to ten minutes of what was said before the machines were first
   linked crosses then. The first link to a machine this end
   reached as a worker reaches back to nothing too, but its first
   catch-up takes, of what was said before it, what a session that
   comes to live there is owed: a line sent to peers alone, each by
   its address or its own group, that is an answer of the two hours
   before, as long as a node counts a question as waiting, or any
   other line of the hour before, as long as a line is held. So a
   session carried to a machine made for it is sent what was said
   to it in that hour and what it answered in those two, and a line
   for any other group or for nobody from before the link is never
   that machine's to hear. That catch-up reads each line of the two
   hours from its file, and each it takes again as it is judged and
   as it goes. A first link that ends before that catch-up, its
   end leaving in order, reads them as it ends and names each it
   would have taken in the record it keeps for the link after,
   which judges them as it does every line the last link held
   back: the machine is linked from its first link, so no link
   after reads those two hours.
   A `Have` names at most 48 MiB of message ids, over a million as
   the mesh writes them: the newest that fit, by the time each id
   says it was sent, an id counted at the most it could take written
   escaped, and one stamped more than ten minutes ahead of the end's
   clock taken as the oldest. The rest go unnamed, and the end's log
   says how many, and how many it took as the oldest for their
   stamps. Below the most nothing changes.

   Past it the cost is this. An end sends each message in its reach
   that the other's `Have` didn't name and that the other can use,
   whole, in the order its store gives them, before it takes the
   other's next frame. So each end sends the other what it holds that
   the other left unnamed, though the other holds it, and each is
   kept no second time. Both send at once, so each holds what the
   other sent in memory until it has written its own. That comes
   again at each opening until the reach moves on, which it does once
   a catch-up has crossed and the link has stood a minute past it; a
   link that drops sooner sends them again. An id stamped far ahead
   is in the reach for as long as its message is held, so past the
   most that message is sent again at every opening. And a `Have` at
   the most has to cross inside the three minutes any line has, some
   270 KiB a second, or 320 where its living sessions are at their
   most too, so a slower link to a machine that holds as much doesn't
   open, as it didn't before there was a most.

   A `Have` names as living at most 8 MiB of its machine's sessions'
   ids, counted as the messages' are: those of the shortest ids that
   fit, each as long as it is counted, and of ids as long the first,
   so an id too long leaves out only itself. The end's log says how
   many it left, the first of them, from which every one as long that
   follows by id and every one longer was left, and the longest, each
   cut short. That is over 200,000 sessions as the mesh names them,
   so it is a ceiling over the line that no machine is meant to
   reach. One left unnamed is, to the other end, one that ended: what
   an earlier link kept of it there is let go with its leases, which
   a session there may then take, and kept among the gone, or has its
   end held 60 seconds where that end is a worker's home node. A
   presence of it has it kept anew, and the presences of those left
   unnamed are the first an end sends of those it tells the other of,
   in the order they would have been named; the other end takes them
   once its own catch-up to the `Have` is written, so each is ended
   there that long at the least. A worker's home node holds back a
   message for a session it counts as gone, as it counts one left
   unnamed until its presence comes: one over an hour old, held back
   across a minute's keep that falls in that wait, is set aside and
   not sent. A worker's end telling another worker few of its
   sessions sends a presence only of those, and says the rest ended;
   one yet to hear what the other end is tells it few too, and those
   left unnamed keep their place until it tells of them.
3. `{"Message": {"id", "body", "path"}}`: a message the other end
   lacks, first for each the Have didn't list, then each new one as
   it lands, and each minute any since the link began, sent no more
   than a week before that minute, that it hasn't yet sent or heard,
   which a watch that missed a write would otherwise leave behind
   for good. A minute's keep reads that week only where the link
   read it at no time in the ten minutes before: one that comes
   sooner reads what was sent from an hour before that reading on,
   by the wall clock, and what was held back. So a line no watch
   told of goes at the next keep where it was sent in that hour or
   since, and within ten minutes and one keep more where it was
   sent before; where the wall clock was set back further than
   that hour since the week was read, a line sent after waits for
   the next reading of the week. Each id
   a link sent, heard or was told the other end
   has is forgotten once its line was sent over a week before, and
   one that says no time, at the next reading of the week, unless the
   line is set aside past its hour or was heard in the last ten
   minutes. The week and the ten minutes are counted on
   the link's own clock: what the wall clock read as the link began
   and how long the link has stood. A line whose id is forgotten
   may come again as its file changes, and an end that let it go by
   its own week takes it as any line new to it: kept and its readers
   woken, or, where it hears a worker and the id says the line was
   sent over 70 minutes before the link's reach, filed in its day's
   folder with nobody woken for it, its log counting it and the name
   it was signed with told where a session the worker holds still
   answers to that name and none elsewhere does; what it refuses of
   any line it refuses of this one (RETRIES.md, the row of a link's
   catch-up). While a node watches its
   folders its links share one listing of the messages it holds,
   which names each the watch tells of and each the node writes,
   and is read from the disk again half a minute on: so one a
   watch missed, where a minute's keep reads it, goes within that
   minute and half of one more, and
   a node's links list the folder as few as twice a minute between
   them, once more for each that asks from before the time the one
   kept was read from. Only a worker's end says `path`,
   and only of a word of its own machine's session that it sends an
   end that is no worker to it, whole or judged: the machines it links
   itself, sixteen at most, that a session answering an address the
   word is sent to, or listing a group it is sent to, lives on, as
   its store knows then, the far end's own aside. It names none for
   a word sent to more than sixteen, and
   writes no `path` where it names none. An end that hears a worker
   notes each machine named as a far end the line was sent to, which
   its node reads (below), and only for a line that frame is the first
   to bring it, which it keeps as said on that worker. A `path` of
   more than sixteen names, or holding one that is no machine's name
   or longer than 64 bytes, or that is no list of names at all, is
   passed over whole and the line kept all the same; the worker's own
   name and the hearing machine's count for nothing. Its log says each
   minute, and as the link ends, left or dropped where it stood, whose
   word it took, of how many lines and for which machines, and of how
   many it passed a `path` over.
   The word is of where the worker sends the line, never that it was
   read there, and a worker that names a path falsely costs its own
   sender the telling and nobody else. The hearing machine's own
   link to a machine so named, a worker it reached whose hello says
   `got`, holds its copy of the line back once its first catch-up
   is over: it sends none where that machine says it got the line
   (`Got`, frame 42) or names it in a `Have`, and sends it at the
   first minute's catch-up 60 seconds or more on where it says
   neither, so the copy is late and never lost. It holds 4,096 so
   at the most and sends one more at once. An end whose hello
   says no `got` is sent each copy at once, and keeps a line it
   holds already no second time. A line that waited for its
   sender's presence, or that this machine held already when the
   worker said it, is kept without its `path`. An older end writes
   none and passes one over. A machine that declares itself a worker,
   or whose node has yet to say what it declares, marks each message
   it hears over a link as it keeps it, with the machine it heard
   it from (`heardFrom`), as a machine that hears a worker keeps
   that one's word as a worker's (`worker`). The mark is the
   keeping machine's own word alone: set by the link's own name for
   the other end, struck from whatever arrives over a link saying
   one, and taken off whatever goes over a link. A session can't
   say it through its node, whose worker socket and `send` write a
   message again with only the fields the mesh reads. A file
   written straight into the messages folder is read as written,
   so one saying it keeps only its own word from crossing. That a
   message's sender was proved (`from_proved`) is its node's word
   too: an end sends the key only on a line its node keeps as
   proved, in the words it was proved in, and takes it, of a line
   its machine holds no copy of, as the word of the node at the
   other end where that end said `proves_from` (The Socket). An end
   of a worker passes no message so marked, nor one kept as a
   worker's word, to the end that made its machine or to one that
   declares itself a worker too: each is its own machine's to send,
   or that machine's home's. A made machine that linked its home and its
   siblings said back to each every word it had heard, 161,907
   times in a day by its home's log, each refused there as one a
   worker can't write over. It passes each on to an end it reached
   as a worker, which may link no other, and to one that didn't
   make it and declares no worker. While its node has yet to say
   what its machine declares, or the other end has, a message
   heard so waits, held back as one the other end can't use is and
   judged again each minute. As both have said, each is judged as
   any other message is, or let go where it is never this end's to
   send. One sent over an hour before is set aside until then,
   read no more each minute, so an end that never says costs an
   hour of reads a word and no more. A machine that has said it
   declares no worker marks none, as an end with no node behind
   it marks none, and each passes on all it holds, marked or not;
   so does a node that tells of other machines' sessions. Three
   costs stand. A word a worker kept before this
   rule carries no mark, so it is still passed on until it is past
   the reach. A word of a machine a worker reached as a worker
   stops at that worker for its home and its siblings, which hold
   no session of that machine's to take it by. And a word a worker
   heard from a lasting machine that didn't make it stops there
   too, so it reaches that worker's home and siblings only over a
   link of that machine's own with each. A message goes only
   where the other end can use
   it: where a peer it is sent to (`@` and an address) or a member of a
   group it is sent to (`#` and a group, a quest's reaching the quests
   under it) lives, as the presences that end sent say; where it
   answers (`re`) a message from a peer there; where it answers a
   line a node said under its own name, as it says one for a program
   that is no session (The Socket), and the other end is that node's
   machine, or is no worker, which may pass it on to that machine,
   and which keeps one that this machine's own node said and passes
   it nowhere;
   where it answers any,
   this end reached the other as a worker, or both are workers and
   the link proved the other, and a message sent to the
   address that signed the answer would go there; or where its
   addressing can't be judged, as when it names no target or a target
   that is neither. An answer
   follows its sender so that a session moved to a worker is not
   counted there as owing an answer it gave before it moved: what was
   said to it is sent where it lives, and that machine's node counts
   each no answer of its stands against. It follows over no other
   link. Over a link that stands it follows only where the session's
   presence comes within two hours after the answer was sent: such a
   link holds an answer it keeps the sender of for as long as a node
   counts a question as waiting, and on to the turn of the ten
   minutes after, and every other line an hour, as below. As a link
   opens it follows from as far back as that link reaches, ten
   minutes before the worker was last heard and a week at the most,
   and from two hours back for a worker never linked, where it
   names peers alone.
   It is noted as held at the far end and not as sent there, so
   its sender is still told where it reached nobody it was sent to.
   It follows no address a session on another machine holds, as a
   name is held against a worker's word: a session that stands, on
   this machine or on one this node has not seen out of reach ten
   minutes, holds each address its presence is judged by. One
   parked here stands, and one whose word says it ended does not.
   A worker's presence is kept with an address no session holds as
   it is heard, as one another gave up or one whose holder's
   machine has been out of reach ten minutes, and lists it still
   once a session comes to hold it; what that session answers is
   its own and stays where it is. While a reading of presence came
   up short no answer follows its sender, as no name is given back
   by one: a session it left out may hold the address. A file read
   as no presence leaves a reading whole, and its session holds
   nothing.
   This leaves four things. A session moved to a machine that no
   machine holding its answers reached as a worker is sent none of
   them. One carried to a worker is sent its answers only once the
   row it left holds its address no longer: as the machine it left
   says it ended there, or ten minutes after this node saw that
   machine go out of reach; and one given over two hours before
   that is set aside by then, judged no more, and is not sent, as is
   one of over an hour that the link kept nothing of, having kept
   all it may or as it names more than a link keeps of one. A
   worker is
   sent the answers signed with an address a presence of its own is
   kept with, or one a session of its own says that no presence
   names, two hours' or a link's reach of them, as it is what was
   said to that address: so one that comes to an address whose
   holder ended, or whose holder's machine has been out of reach
   ten minutes, is sent what that holder answered in that reach.
   And sessions on two machines that sign with one address, as the
   lanes of a quest do, are sent none of each other's answers by
   it: each holds it on a machine other than the other's, or is a
   worker's kept without it, whose word signed with it this end
   does not take.
   One for a peer no presence this end holds names goes over
   every link but a worker's, since that end may pass it on; a worker
   passes no message on, so there it is held back until a session of
   the worker's own says it is reached by that address, as one its
   presence is judged by, 64 at most of those it lists that are
   spelled as an address (the first, and of the rest those said
   last), or as its own id, or as the address it always has
   wherever it lists that one: the last eight characters of its id,
   dashes aside. What the session said counts,
   whatever this end kept of that presence: one kept without a name
   another session holds, held back to be judged, or not taken, is
   heard by its address on its machine all the same. A session the
   worker's Have says still lives counts as saying what its presence
   kept here from before says, so what was sent to it while the
   worker was out of reach goes as the link catches up. A message held
   back so goes only if the session says so within the hour after it
   was sent, as below; until this rule it went to every worker at
   once, of use to none. One for a group no presence names goes over
   every link. A presence of a machine no link has
   reached for ten minutes names none, so a message for its peers goes
   as one for a peer no presence names does; one out of reach for less
   counts where it was, since every machine reads so just after a node
   starts, while its links come back. A group is
   judged only over a link to a worker, which passes no message on;
   over any other link a message for a group goes, since presences
   cross one link and that end may pass it to members this end never
   heard of. A group is matched as the mesh spells it, however a
   presence or a message spells it: each `.` read as a `/`, then in
   lower case as Unicode lower-cases it, which is not case folding.
   That is one rule for every word a presence lists as a group or a
   message is sent to as one, a group to the mesh or not. A peer's
   own group spelled as a group (`#peer/` and its address), or one
   under it, is the one exception: a worker's session may list
   none, so none is ever named there, and a message for one is
   judged over a worker's link as one for that peer's address is.
   It goes where a session of the worker's is that peer, or says it
   is reached by that address while no presence names it, and until
   this rule it went to every worker at once, known nowhere as a
   group. `#peer` alone, every peer's, is judged as any group.
   One more goes whoever it is sent to: a word a session of this
   machine's own said, where this machine declares itself a worker,
   goes to the machine that made it, whatever that says of a person
   and before it says its machine, and to each machine a person
   works at that it links, as that
   machine's node last said of itself over the link (`attended`, in
   its `Machine`), and to none it sends to as a worker: one it
   reached as a worker by its way in, or one that made no machine
   here and declares itself a worker or has yet to say its machine,
   whatever else it says of itself. Which end made this machine is
   as the link takes it: the end's hello saying it `releases` this
   machine, a word unsaid where this machine dialled, where no
   key pinned to that end's name let the link in, where the key
   that did came by a way passed on, and where
   this machine's record names another as its maker, and standing
   where that record names none or can't be read, and where this
   machine shares no quests and so reads no record: the ways of
   line 23 go by the record alone, so there an end is sent each
   line as the maker and passed ways as none. What an end
   declares and whether a person works at
   it are that end's own words, trusted as far as the key that
   let its link in, as its word that it is no worker already is.
   Worker machines that link each other say a word
   for a session of the one beside over their own link, and every
   other end was kept from it as one it can't use, so a question
   one worker machine's session put to another's lay at no machine a
   person reads. And their own link was such a word's only way: a
   worker machine keeps a session of the one beside under that machine's
   own word once it has said it, so the link home held the word back as
   one for a peer known to live elsewhere, and where their link
   flapped it lay at its machine, forty minutes and more, with
   nothing said of it. The machine
   that made them holds every machine's sessions and passes each
   word on, so it is a second way whether or not a person is
   there. The word still reaches its peer by the worker machines' own
   link, with that machine in reach or not; this copy waits for a link
   to it as any message does, and goes at the first after while
   the reach holds. The other end's `Machine` comes after its
   `Have`, so what an opening held back of this machine's own is
   judged again by its file as that word first comes, with what
   the last link kept as held back and what a keep set aside past
   the hour, and again where this machine says later that it is a
   worker. Each judging reads every file held back, and the other
   end chooses how often its word moves, so only the first on a
   link comes with the word: a later one waits for this machine's
   next keep, a minute apart at most. The log says each judging,
   with how many held back it reads and what earned it, having
   made this machine said of an end that did whoever works there,
   and as an end so judged stops being sent each line, with what
   holds no longer, which of the machine that made this one is
   never that no person works there;
   a word that comes back between keeps is said at the keep, each
   line going whole from the word on.
   Where its hello already said it made this machine, that
   judging comes with its `Have`, before the catch-up sends what
   the last link kept, so the log's count is of what it kept that
   the `Have` didn't name.
   What the last link kept reaches back an hour, and a link
   reaches back ten minutes before the last word the last one
   heard, so a line held back longer than the hour before its
   link ended is in neither. So
   a machine that comes to send the one that made it each line
   reads back, once a link, behind its next catch-up, what its
   own sessions said before the link's reach, from the mark an
   earlier link kept and a day at most, and
   sends each that the other end's `Have` didn't name, the
   oldest first and 200 at a time: the first as the reading
   begins and 200 more behind each keep's catch-up, none behind
   a catch-up that a `Have` or a store's watch that overflowed
   started between two keeps. A busy made machine's own
   sessions said twelve thousand lines in a day, so its day goes
   over an hour of keeps and never as one burst at the machine
   every made machine's link ends at. A machine that kept no mark is on
   its first link under a build that reads back, and reads back
   an hour before the link's reach and no further, as long as a
   link holds a line back. It lays its
   mark where that reading starts before a line of it goes, so
   one cut short is read again from where it began and the link
   after is no first one; a mark that can't be kept is said
   once, `couldn't keep where HERE's first reading for MAKER
   starts, so one cut short starts later on the link after:
   WHY`. A reading of
   more than 200 says as
   it begins `HERE reads back N of its own sessions' lines from
   before this link's reach for MAKER, a day back at most, 200 a
   keep`, and as its last line goes the log says `HERE read back
   N of its own sessions' lines from before this link's reach, a
   day back at most, and sent MAKER the M of them it isn't known
   to hold`, each saying `an hour` for `a day` where no mark was
   kept, and how many messages of that time couldn't be read
   and are left out, where any. A line whose sender answers to a
   session held as another machine's, living or ended while its
   presence is held, or to one a `Have` let go as this link
   opened, and to no session of this machine's is left out too,
   as that machine's to send: an end of an older build kept what
   its home's and
   its sibling machines' sessions said with no word of where each
   was heard, and a day's reading said each
   to its home as the worker machine's own. One whose sender a session
   here answers to as well goes, and one no presence held
   answers to. A line this machine's own node said under its
   name (`mycelium@MACHINE`) goes with them and is counted with
   them, since its maker takes that word over a link that held
   this machine to its name, and one said while no link stood is
   said by no other reading; a maker of a build before that
   waits two minutes on each and takes none. A line another
   machine's node said is that machine's to send and is left
   out, counted among none. The log says `; N more of that time were
   said by sessions of other machines, as the presences held here say,
   and are left to those machines`, or, where a reading of the
   presences came up short or left a file out, so that it tells
   of no sender, `; none of that time was left to another
   machine, since the presences held here weren't all read`. This
   reading leaves more than a catch-up does, below, and is kept
   so: it leaves a line under a name whose every holder on
   another machine has said its end, which a catch-up says. It
   reads what was said before the link's reach, a day back at
   most, so the session that said a line it reads has had up to
   a day to end; read as this machine's own, a line such a
   session of another machine said would go to this machine's
   maker up to a day late. What
   that costs: a line a
   session of this machine said under such a name before the
   link's reach, where no presence of that session is held any
   longer, is said by no machine. It
   reads back only for an end it reads as its maker for itself,
   as it weighs a take: by the record laid as this machine was
   made, over a link a pinned key proved, never by that end's
   word, which any end let in can say; of one a pinned key
   proved that said so and isn't read so, and of no other, the
   log says `HERE reads back none of its own
   sessions' lines for MAKER, which says it made this machine:`
   with why. A `Have` names what its end holds within its own
   reach and no older, so most of a first reading is held there
   already, and kept there once. A line written is no line
   arrived, so each slice is marked as sent only once two keeps
   have passed it, at the keep after them at the soonest, and
   at one at which the other end was heard since the keep
   before, a frame of its read whole between the two, whenever
   the link's own work reached it: the mark, kept
   beside what is held back, is where the slice's last line was
   sent. Once the slice that ends the reading is marked so, the
   mark is the last word heard, the log says `HERE marks MAKER
   as sent each line its own sessions said until the last word
   it heard: the link after this reads back no further`, and
   each keep after moves it while this machine sends that one
   each line. The next link's reading starts at the mark, the
   line sent then among it, so a day is read once and
   never at each redial, but for the slices a link ended before
   it marked, which the next sends again. A mark that can't be
   kept is said, once until one is kept again, and the next link
   reads from the last one kept. A machine never linked is
   marked as its first
   link is let in, so no link with it reads back past that one,
   which reaches back to nothing; and one a person works at that
   made nobody here is sent what a link holds and no more. A
   record of what was held back that can't be read is said, as
   `the record of what was held back from MACHINE can't be read,
   so it is taken as empty and none of it is judged again:` with
   why. The record says when it listed the hour's messages and
   which of them aren't held back, or which are where those are
   the fewer, and answers for none sent after that listing; what
   is older lies in a file beside it, written as the tens of
   minutes turn; a build from before this takes such
   a record as one it can't read. A file of what is older that
   can't be read is said by its name, as `what was held back
   from MACHINE from before its hour, kept in MACHINE.heldlong,
   can't be read, so none of that is judged again:` with why,
   and the hour's record is read without it. Where that file
   can't be opened for a cause that may pass, the record
   answers its hour, says so, and stands as one unlisted does
   below, and while it stands no keep writes over the file
   until one has read it, or one finds it shut an hour after
   the first that did, by the times kept beside it in
   `MACHINE.heldshut`: it is
   then
   taken as none, which is said, and written over. A keep more
   than an hour after the last is the first again, since none
   looked between, and a week of keeps that found it shut,
   however far apart, gives it up too. Times there that read
   as none, or whose first is later than the keep's own, are
   taken as none, which is said, and that keep is the first.
   A record
   whose
   hour's messages can't all be listed answers those it names
   and those that were listed, says so with the folder that
   wasn't, and stands: until a keep can list its hour each
   only names beside it what its link holds, and what it held
   is then kept with what the link holds, until a link reads
   the record whole. A record whose file can't be opened, for a
   cause that may pass, is said and stands too, and a keep
   writes nothing over it until one reads it; one that has come
   to read as no record by then is said and written over. A
   messages folder that isn't there is such a fault, a day's
   folder gone is none. A keep that can't list the hour names
   each message it holds, and the log says so with the folder,
   once until a keep lists again. The machine a
   person works at
   keeps each such word as any of that worker's and sends it on
   where it can be used, to the worker machine its peer lives on among
   them where that machine's `Have` didn't name it, since it can't know
   the worker machines' own link carried it: that machine keeps the one
   copy it has, whichever came first, and says nothing of the other. One
   read back so reaches a session it never reached up to a day
   late, and wakes it there as any line does. A
   word this machine keeps marked as heard over a link is never
   sent so, being its sender's; one it kept unmarked, as a machine
   that declares no worker keeps what another such says, is sent
   as its own once it declares one, while the reach holds. An end
   that made no machine here and says no person works at it, or
   has yet to say, or runs a build too old to, is sent as before,
   and a lasting machine sends as before. The machine that made
   this one is sent each line whatever its build, and a line it
   keeps is its node's to tell of: this machine's node, having
   sent it, tells its sender nothing more of it. The
   rest are
   held back, and judged again each minute and
   when a presence there arrives that is a session's first or moves
   its `addresses` or `groups`; one is judged again at once when a
   message from there answers it, since an answer proves that end saw
   it, not that the peer it names is there. A link keeps of each held
   back what it judges it by, so judging it again reads no file: as
   much as 4 MiB of that a link. One held past that, or sent to more
   than 64 or naming over 4 KiB, is judged again by its file, each
   minute and when a message from there answers it, never as a
   presence arrives; and a held reply whose answered message this
   machine lacks has it looked for once a minute. Two workers that
   link each
   other send as to a worker too, whatever the way in: where an end's
   machine declares itself a worker and the other end declared the
   same, or has yet to say its machine, and didn't make it (the count
   of sessions told, below, holds between the same two), a group is
   judged by its members there and one for a peer no presence names
   waits for a session there to say that address. Until this rule a
   worker machine that linked its siblings sent each of them every such
   line it held. An end told few sessions names the rest by no presence,
   so a line for one of those, or for a group only they hear, is held
   from it as well, and reaches it through a machine told every session,
   as the one that made both is. What was held from an end so, and
   what a minute set aside of it past the hour, is judged again at
   once when it says a machine that declares itself no worker, or one
   that declares nothing, which is sent as any other machine is until
   it declares. A Have gets every
   message
   within reach it didn't list that the other end can use, judged the
   same way. A line kept with no word of a link it was heard
   over, said under a name that a session held here as another
   machine's holds, and that no session of this machine's answers
   to, is judged as one heard over a link is: it is its sender's
   machine's to say. Such a session holds its id for as long as
   its presence is kept standing, which a presence held as
   another machine's is until it is let go, and each other name
   it answers to while its presence is kept standing and its own
   word says no end, as the end that refuses a
   worker's line reads one; how long its machine has been out of
   reach is not weighed, which each end reads of its own links.
   So a line under an address is left while one session of
   another machine that answers to it holds it, though another
   that answered to it has said its end.
   An end
   that takes this machine's words as a worker's, the machine
   that made it or a worker machine beside it, is sent none of them, and
   each is noted as that end's by another way; one yet to say
   what it declares has each held back until it has; an end
   passed each word is sent it as before. The log says once a
   sending `HERE said THERE none of N lines kept here with no
   word of a link they were heard over: only sessions of other
   machines answer to the names they were said under, as the
   presences held here say, so each is its sender's machine's to
   say; the first is ID as NAME`. The one it names is the least
   of them by its id, the oldest while each stamp holds as many
   digits, whatever order they were left in. A reading of
   presence that
   came up short judges none, and each goes as its own; so does
   one whose sender a session here answers to as well, and one no
   presence held answers to, and one said under an address whose
   every answerer on another machine has said its end, which
   the end it goes to refuses for no session living elsewhere
   once it has heard each end too: it takes the line as its
   sender's last words where it keeps a session gone from this
   machine that answered to the name, and has it wait for its
   sender's presence where it keeps none. An end yet to hear an
   end this machine has heard refuses the line each time it is
   said, for as long as that session holds the name there.
   What is held
   back is kept for the next link to that machine, written each minute
   and as the link ends, and judged again there, as its Have is
   answered and each minute after, though it was sent before that
   link's reach, while the mark stays at the last word heard. So one
   held back for a peer whose machine then stays out of reach goes,
   over a link not a worker's, within a minute of the ten, if it was
   sent within the hour. One
   sent over an hour ago is held, judged
   and kept no more, since a worker's link holds back nearly every
   message; an answer its link may send after its sender is so
   only once sent over two hours ago, as above, and is counted
   then in the line below, which says an hour of each. What keeps
   set aside so is said in the node's log, in
   one line of all set aside since the last and never one a message:
   by the first keep of a link to set any aside, then once ten
   minutes have passed, and as the link ends, left or dropped where
   it stood by its node, as each is when a newer build is installed
   there. An end another machine's dial started is a program of its
   own, and what it says, this line too, is said in the dialling
   node's log behind the link's name for as long as that dial
   stands: what it says once the dial is gone, nobody reads. It
   says how many, when
   they were sent, the three peers the most of them name, and the
   newest by its id. A keep of a link that holds presences the other
   end said unkept, each refused by the store here or not yet
   judged, says how many, where that moved since it last said so or
   ten minutes have passed. One let
   go stays kept, within the week, until a later
   link's Have lists it, since a link dropping as it was sent may not
   have delivered it. An older end sent every message.

   A sender is told when its line reached nobody. A node looks at
   each line it keeps as a change, not one read as it starts, a
   minute after keeping it, where every target is a peer's address
   or a peer's own group (`#peer/ADDR`, counted as `@ADDR`), the
   sender is no node and the line was stamped within five minutes
   of the node's clock, before or after. A line for a session on a
   machine whose way in still waits its first turn to be dialled
   since the node started, or holds it, or gave it back under a
   minute ago, is looked at again a minute on: the node tells
   nobody that a machine it has yet to dial is out of reach. A
   way knows its machine by the name it was made with or, where it
   names none until its link says hello, by each name the node
   kept as reached over it before.
   Where no link of this node sent it on, no far end is known to
   hold it, and no session standing here, living or parked and its
   own word saying no end, answers to an address it
   names, the node says a `finding` from `mycelium@<machine>` to the
   sender alone, its `re` the line's id, naming each address and
   which it is: no presence anywhere in the realm names it; the
   session known by it here has ended; its session's machine isn't
   in reach; or its session's machine is in reach and no link has
   sent it there. A line is judged by who stands at the minute, and
   on one machine nothing marks it as read. So a node's look, each
   five seconds, notes of every line it watches which addresses a
   session standing here answers to. Where one stood at any look
   and none does at the minute, the finding says the session
   has ended since and may have read the line, and that no session
   is left to answer it, never that it reached nobody. Where the
   node can say neither, it tells nobody: of a line whose first
   look read the presences short or came over ten seconds late,
   for an address a session known here no longer stands for; and
   of a line for an address one stood for here, or may have, that
   a session on a machine in reach now answers to. The line
   stays kept, and a link still sends it on if a session where it
   leads comes to answer within the hour. A sender is told at most
   once a minute by each node, in one finding, and of every line:
   its lines judged at one look are told together, the finding's
   `re` the first of them, and those judged within the minute after
   are held and told together once it is up, whether or not the
   sender says more. A held line is judged again as it is told, so
   one a session came to answer meanwhile is told of to nobody. A
   finding names eight lines, each with its own reasons, and counts
   the rest, of which it says only that they wait as the first does.
   A line that ends at two nodes is told of by each. A node
   watches 1,024 lines at once and paces 256 senders;
   a line past either is told of to nobody, and the node's log says
   how many were. A node that can no longer say what
   the far ends had, having noted more than it keeps, tells nobody
   for fifteen minutes. A line that stays on its machine is never
   told of, nor one a node says itself.

   A node judges only by the links it runs itself. On a machine
   another dialled, its end of that link runs apart from its node,
   which can't read what the link sent. So a node tells nobody of a
   line for a session on a machine in reach by a link it doesn't run,
   nor, where such a machine is in reach, of a line for an address no
   session here ever went by, which a link sends on. Nor does it
   tell of a line whose worker named a machine as its path (`path`
   in its `Message`): the link notes each as a far end the line was
   sent to, whether this node ever saw the session there or not.
   A far end a line was sent to stands for the whole of it: a line
   for two addresses, one down a path its worker named and one
   known nowhere, went on, and is told of for neither. Nor is one
   told of that the node keeps as said on a worker machine for a
   session
   on a machine that worker last said it links itself (`links` in
   its `Machine`), in reach of this node or out of it for less than
   ten minutes as the line was sent: the worker's own link with that
   machine, which this node doesn't run, sends it on where the
   session still is. The log counts those passed over so at each
   look. The worker's word is of the machine, so a session this node
   last saw longer ago is told of as out of reach, carried or not,
   and one that began there since is told of as known nowhere,
   where the worker named no path for the line, as one too old to
   name one. A
   worker that says it links none, as one too old to say, is judged
   as any machine's line is, and so is a line due after the worker
   said it links that machine no longer. The node reads what the
   worker links of the record its link keeps, which gains a machine
   as the worker says it links one more, and loses one only as the
   worker next says more of itself, as each keep does: a line due in
   the minute after the worker said it links a machine no longer may
   be passed over still. Every dialled
   machine tells nothing of a line bound past its own store that
   its end of the link said nothing of (below), each worker machine
   among them; the node that dialled it, whose end of the link is its
   own, tells of one that ends there.

   A link that drops leaves its far machine's sessions reading out
   of reach, so the presences alone don't say a link apart from the
   node ever stood. Such a link writes the time to `.apart`, beside
   the claims, as it begins, each minute while its node takes no
   word of it (below) and as it leaves, and a
   node tells nobody of a line bound past its store that was sent
   since two minutes before that mark. Nor does it tell of a line
   that is due while the presences read short, or of one the far end
   of a link to its session's machine holds, in reach or not. A
   message a worker's link withholds counts as held at that far
   end: the machine that said it, or that machine's home, sends it
   there over a link this node doesn't run. Where it was heard from
   a lasting machine that didn't make the worker, that far end may
   have no other way to it, and its sender is told nothing all the
   same. Not so one the worker keeps as the word of a machine its
   node has reached as a worker since it began, heard from no
   other: it is taken to stop there and counts as held at no far
   end, so its sender is told, though no link sends such a one on
   as the telling says one may. Whether it stops there the node
   sees only by what that machine says it links: where it says it
   links the far end itself, as one given a sibling's line does,
   the word went and its sender is told nothing, as above; where it
   is too old to say, its sender is told all the same. The mark of
   a worker stays until the node starts again, however that machine
   links after. The sender
   of one that waits past the minute on what an end declares is
   told too, though it may yet go.

   The end of a link that runs apart from its node says to it how
   each line fared there, on the node's socket and apart from the
   link's other work: `{"Fared": {"machine", "lines": [[id,
   fare]], "made", "stuck"}}`, where `machine` is the link's far end,
   `fare` is `"sent"`, `"there"` for a line the far end holds already,
   or `"held"` for one the end held back, as one nobody there answers
   to, and `made` is when the end made the word, by the wall clock
   in milliseconds. `stuck` is what the end heard `machine` say
   each of its sessions is stuck on, by the session's id (item 4):
   all of them in each word, so one that names no session says none
   is stuck, and a word without the key says nothing of them, as an
   end from before the key says its lines. It says a word as it
   begins and each minute,
   naming no line
   where none moved, and one with what is new as soon as the last
   is answered, 512 lines a word, or as what it heard of the
   sessions stuck differs from what its node last took; a line it
   still holds back is
   named again every 30 seconds at most, and one whose id says it
   was sent over ten minutes ago is left out, as a catch-up's are.
   The link never waits on its node: one word is out at a time, its
   answer is waited on five seconds, and what moves meanwhile goes
   in the next, of 4,096 lines at most, the oldest dropped. A word
   the node doesn't take is lost, but for what it said was sent or
   there, which the next says again, and the next goes ten seconds
   on. The node answers `"Noted"` only to a process that may speak
   as a link's end at all, as one that relays a start must, which
   no session's or fenced one is, and that holds its claim on
   `machine` as it asks, open and locked whole, where the kernel
   names the claim's own file in the lock it says is held: both as
   the kernel says of the process at the socket's other end, and
   nothing in the word does. Where the kernel's own folder doesn't
   tell a machine's processes, as on a Mac, no claim can be read of
   one. Where a person works there, the node answers
   `"Noted"` to its own process or one judged the person's, no
   session's claim above it, as an end an ssh login runs is. It
   tells that process from the next to take its id by its start, as
   `ps` lists it, and refuses one whose start isn't listed. That
   says less than a claim: the process isn't held to the machine it
   names, though a word naming no mesh name is refused there too.
   Any other is refused, there with the step that judged it no
   person's, which where no person works is that, and the node's
   log says so once an hour at most. It notes a line sent or there
   as a link of its own would, and takes the link as its own for a
   line that end said it held back within two minutes, while the
   process that said so holds the claim still and started when it
   had, or on a Mac is listed still with the start it had, or its
   listing tells nothing just then: so the
   sender of a line the end held back is told as above,
   by what else the node knows. An end that sends a line it said it
   held back, or hears its far end holds it, writes `.apart` before
   that frame goes and until its node takes a word that says so,
   and the node counts no word of a line held back from before the
   time `.apart` holds: so the word that it was sent, come late,
   has no sender told that no link sent it. The node counts a
   line held back from the word's `made`, the clock `.apart` is
   written by, or from when it took the word where that is sooner
   or the word says none, as an end from before this does: so a
   word that the line was held back, still on its way as the line
   goes, counts as from before that time though it is taken after
   it. A node from before this counts each word from when it took
   it, whatever the end says, and a wall clock that steps back
   between a word and its mark leaves the word counting until the
   one that the line was sent is taken: under either, that
   ordering is open still. The end writes `.apart` so for three
   minutes too where a bound made it drop such a word. Nothing is
   read from what an end
   didn't say: a line it named in no word is told of to nobody
   while that end said anything since two minutes before the line
   was sent, as under `.apart`, and a word that comes once a line
   was judged changes nothing told. While its node takes its word
   the end writes `.apart` no more, and puts back the time it found
   there where no other link wrote since; it writes it again at
   once when a word isn't taken, as by a node from before this,
   which answers `not a request`, and always as it leaves, since
   its last word may not be heard. Its standard error says once
   each way its node took no word, and once that it takes them
   again. The node keeps the words of 64 such ends, of 4,096 lines
   each, and takes 1,024 lines of a word; an end past those is
   refused, and a line past them is judged as one no word named.
4. `{"Presence": {"session", "body", "leases", "held", "stuck",
   "started_by", "held_before", "returning", "started_on"}}`:
   a living session of the sending end's machine, or one parked as the
   Have counts it. It goes again at once when its leases, its `held`
   id or its starter change, or the `addresses`, `groups`, `stops` or
   `wake` messages reach and wake it by, or the `fence` or `quest` far
   authorisation reads, or what the person waits on of it, or said in
   it of himself (its `wants`, `wanting`, `looks` or `person`, each
   said by that session alone of its own, never by every session of a
   machine at once as `code` is at an install, which stays paced), or
   the first change a far end reads since its leases changed, since
   they may have gone with the body said before them; when what else
   a far end reads of its body changes, at most
   once every 10 seconds; and when only what none
   reads changes (its `at`, its `owner`, and of its `usage` all but
   what the launcher's lists show), at most once every 60 seconds, so
   a far `at` lags by about a minute at most. So goes, to an end
   that is no worker, what a held session's `step`, `stepDetail`,
   `strip`, `footer`, `code` and `usage` say while its holder counts
   no terminal joined to it (`joinedAs`, below), but for when the
   last turn of one not at work ended, and with them the model
   calls its `load` counts this hour (`now.calls` and
   `now.forOthers`), never what that says it was handed: nobody
   shows it, and a terminal that joins moves its holder's count,
   which goes at once with all that was held back, while a holder
   that says no count slows nothing. Where that end says which
   sessions its viewers show (the `Watched` frame, below), one it
   names goes as one a terminal is joined to does, newly named no
   sooner than its own pace allows; and what so waits of one it
   leaves unnamed goes at most once every 10 minutes, as to a
   worker, until it is named or joined. So does a change of only
   what none reads of it: there its far `at` lags by about ten
   minutes at most, and that end's node reads it older by that,
   as a worker's does. An end that never said
   what it shows, or whose last such frame was refused whole,
   keeps the 60 seconds. To a worker a change of only
   what none reads goes at most once every 10 minutes, so there a
   far `at`
   lags by about ten minutes at most, and a worker's node reads one
   older by that wherever it reads one. By it that node reads which
   names a session out of reach has left, which the lag may make
   wrong, and orders the words of two that ended (The Store, above).
   As any node does, it also tells by it a lane lost from one that
   went on, and how long an end it keeps may be a leaving for the
   machine that says the session; takes it as when a lane went idle
   that says no other mark; dates by it, at its first look, a going
   from before that look, tells of none it dates over a day back,
   and of one it dates ahead of its own clock only once that clock
   is ten minutes past the date, however far ahead, and never where
   the store lets the going go first, a week after this node let
   it go by its own clock; says a session elsewhere runs or is parked
   only where its `at` reads as a time no older than this machine's
   boot, where the machine says when it booted; and keeps it as
   when a session was last heard.
   Each of these takes the far machine's word for the time: nothing
   holds it to this node's clock. So it goes
   from a worker to a sibling it links. To either, none reads what a
   session's `step`, `stepDetail`, `strip`, `footer` or `code` says:
   a `footer` is the status line a session says in parts for a
   viewer to draw, which moves as its step does and no worker draws
   but of a session a viewer there shows, whose `footer` is read
   while its end names it (the `Watched` frame, below),
   and `code` is unread since an install landing moves every
   session's at once; nor of
   its `usage`,
   which a worker by its way in is never told, more than when the
   last turn of a session not at work ended; nor more of its `waits`
   than whether it holds any. A change of those alone goes at most
   once every 10 minutes too, and the latest of them goes with
   whatever else moves sooner, so a lease that moved may stand there
   beside an older step. A change held
   back goes as its body then reads, once its time comes, and before
   the session is said to have ended; one a far end reads goes on its
   own pace though a refresh is held. An older end sent a presence
   again whenever any of it changed. `held` is the id a
   holder there keeps it by, which the other end writes into the carried
   presence as `heldAs`. `started_by` is the cell that machine's node's
   book of starts names as that hold's
   starter, or keeps as asking a start relayed there that began it
   (The Socket), which the other end writes
   into the presence as `startedByAs`, only where it is an address and
   the presence names a `held` id. A worker's node is whoever runs on
   the machine lent, so its word is kept of an address the hearing
   machine's rows show on no machine but that worker: none that a
   living session of the hearing machine's own lists, and none that a
   session any other machine sent lists, however long that machine has
   been out of reach. Of an address a session another machine sent
   lists it is kept only where that machine bears it out, by the
   `started_on` it says, as below; of one a living session of the
   hearing machine's own lists, never. So a worker names its own
   sessions, a cell nothing there has heard of yet, and a cell whose
   own machine's book counted the start, and no other; one not kept
   is said in the log once a link, with the address. It is judged as the
   presence is heard, so one kept stays until the worker says that
   presence again, whatever has come to show the address since; and
   said again it is kept still where the row the hearing machine
   keeps of that session through that worker names the same address
   as its starter, in whatever case. So a cell carried to another
   machine stays the starter of each lane it left, and the worker is
   given no word it lacked. A word not kept is judged again as the
   hearing machine's rows move, 256 such words a link at the most,
   and is kept once the starter's machine lists the worker and the
   hold. A lane whose starter shows on another machine that lists
   no such hold reads as started by
   nobody, and so does one whose row went in between: its end
   carried out, or its worker's node gone longer than the minute a
   session it leaves unnamed is held. Either field a presence
   says of itself is dropped first, by the sender and again by the
   other end, so neither is ever the session's own word. So are
   `heldBeforeAs` and `returningAs`, by which a row of another
   machine's session reads the holds it stood in before and its
   return (A Held Session): the other end lays under them what the
   frame says beside the presence, as below, which an end says of
   each session a hold on its machine keeps. Nor does
   the node's listing read either, or a `joinedAs`, or any word of
   its body but those it reads into a field of its own, from a
   presence that names as its `machine` the machine reading it,
   whoever wrote it: no link's far end goes by that machine's
   name, and a session there says no `machine` of itself, so such
   a presence is no machine's word. The node lists it with no
   hold, starter, count, host or conversation, from its body or
   from the holders of the machine reading it, which hold only a
   presence that names no machine, and with an empty `presence`,
   so a reader of the listed session's `presence` reads every
   word of it as unsaid. What stays is what the listing reads
   into a field of its own, each still that presence's own word
   and taken by whatever reads the field, as who leads whom is:
   `id`, `address`, `machine`, `state`, `title`, `working_on`,
   `groups`, `step`, `since`, `orchestrated_by`, `quest`, `wants`,
   `landings`, `doing`, `mission`, `events` and `at`. A lane listed so
   that is out of reach leads nobody. What reads the store's own
   reading of the body, and not the listing, reads it still: a
   link takes the names it lists from a worker's session that
   says them, and a worker's socket counts them among the names
   other sessions go by, so a worker's `Presence` is refused
   each of them, and that presence's id (The Socket, below),
   for as long as the store keeps it: a presence that names a
   machine reads as living in every reading. A name such a
   presence lists is so in doubt, neither free nor answered.
   The listing shows its session, where its body reads as one,
   under its id and the first address it lists; a worker is
   refused those and each other address it is judged by, 64 at
   most: the address it always has where it lists that one, and
   of the rest those it lists last, since a session lists the
   address it signs with first and its older ones oldest first,
   whether its body reads as a session or not. The
   refusal is made as a worker says its presence, so a worker
   that held a name before such a presence was laid is not put
   out by it: each presence it says under that name after is
   refused, and what it held is left as it was (The Socket,
   below). Only where the presence laid is of the worker's own
   session does its hold of that session end, with the
   refusal. And such a
   presence vouches for no session answering to it, so where a
   node weighs whether the orchestrator a session names is
   answered, it is passed over, its id and its names both. The
   end asks
   its node with `{"StartedBy": [held]}` apart from the link's other
   work. A held session never said on a link is left out of a
   pass of every session while its node's first answer of it is
   out, and said by the pass that answer makes, so its first
   presence names its starter and the other end keeps it once;
   nothing else the link says waits on the ask. One said already
   goes with the starters known so far and again once one more is
   named; a hold named none is asked
   about again after 30 seconds, with the next presence or the next
   minute's keep, and a node that can't say is told of once on the
   end's standard error, and told again once it answers. A node
   that takes the ask and never answers holds such a session back
   the 5 seconds an ask waits and no more; it is then said with
   no starter until the node can say. An end from before this says
   each at once, with none, and again as its node answers. An end
   older than `started_by` says none.
   `held_before` is the holds that machine's node says the session
   stood in before the one it is held by now, their ids alone, newest
   first, and `returning` how bringing it back after a boot stands,
   each as that node's row of the session says it (The Socket), the
   return without that node's own sentence, its `said`, and without
   `begins`, `cause` and `ran`, which are for one that begins
   sessions on that machine: an end that hears one of the three
   keeps none, since no end is believed of them. The other end
   writes them into the presence as `heldBeforeAs` and `returningAs`,
   in place of anything the presence says under those names, which
   it drops first as it drops a `heldAs`. The holds are kept only
   where the frame's `held` is an id a hold could have: each such an
   id, never the `held` one, none twice and eight at most. The return
   is kept only where its `was` is such an id, without a `hold` that
   is none, its `why` as one line: without its control and format
   characters and its line and paragraph separators, without the
   blanks at its head, cut where a character ends to 160 bytes at
   most, which is the most its node says and the most a row reads,
   then without the blanks at its end, and left out where nothing
   of it is left. Either
   word in a shape the end can't read is read as none
   said: it costs neither the presence nor the word beside it. A
   return so kept is drawn and never weighed: no judge, look or
   placement at the end that hears it reads it. A join there of an
   old hold's id is led on by a row of its own machine alone, which
   its node names: a far row that names a near hold's old id is left
   out before any row is counted. Where that node can't say its
   machine no row leads on, and what the join then says of a return
   may be a far row's. Knowing a hold's id
   grants nothing, here as in the row: a join of it meets its own
   machine's judge, so a worker's word of either is kept as any
   end's is, as its `held` is and its `started_by` is not. An end
   says both of each of its machine's sessions a hold there keeps
   that it tells the other end of, as its node says them and
   without that node's own sentence, and of no other. It asks its
   node with
   `{"Returns": [session]}` apart from the link's other work, as it
   asks who started what, sending each presence with what it knows
   so far and again, at once, where an answer moves either word. A
   session is asked about again after 30 seconds, with the next
   presence or the next minute's keep and on no clock of its own,
   and at once where another hold keeps it; one ask names 1024
   sessions at the most, those never asked about first and then
   those asked about longest ago. What a node that can't
   answer last said stands until it answers; it is told of once on
   the end's standard error, and told again once it answers. A link
   opened afresh says neither until its node first answers. A node
   older than the ask refuses it, and its end says neither. A word
   of a session's that an end can't read, as a node newer than the
   end may say one, costs that word alone: the end reads the answer
   past it and says that word as none said, beside what it could
   read; holds that are no list are none and anything among them
   but a string is left out, a return that doesn't read is none,
   and all a node says of a session that is no map of words says
   neither. The end tells of the first such once while its link
   stands, on its standard error, by the word's key and its session
   and never by what the word said.
   `started_on` is the holds on other machines that the session's
   cell started, as that machine's node's book of starts names
   them: each by its machine and its held id, newest first and 64
   at most. The other end writes it into the presence as
   `startedOnAs`. A worker's word of a starter whose address shows
   on another machine is kept where a row that machine sent of the
   address lists the worker and the hold in its `startedOnAs`, and
   is dropped where none does. It goes only when it moved since
   the link last said it of that session, and as an empty list
   where no hold stands, so a frame that says none leaves the list
   last said kept. It goes beside a session told cut as beside
   one told whole, since the judge at the other end reads it by
   the session's addresses, which a cut keeps. The other end lays
   it in place of anything
   the presence says under that name, which it drops first, and
   only beside a presence the sending end says as its own
   machine's, never a stub's: each hold on another machine than
   the sender, by an id a hold could have, none twice. The list
   grants nothing. One judge reads it, the one that weighs a
   worker's word of a starter, and a reader takes no `startedOnAs`
   as leave for anything. Known wrong: where two machines each say
   what is not so, one listing a hold and the other naming its
   starter, that starter is kept. The end asks its node with
   `{"StartedOn": [address]}` apart from the link's other work, by
   the addresses of each living session of its machine that it
   tells the other end of, held or not, at the node's own socket:
   the worker socket, which a session on a worker machine asks,
   takes no such ask. An address is asked about
   again after 30 seconds, with the next presence or the next
   minute's keep, and one ask names 1024 addresses at the most.
   What a node that can't answer last said stands until it
   answers, and a node from before the ask is read as saying none.
   An end from before `started_on` says none and reads past one
   said. A node
   started again says what its rows say then, so a `let-go` it has
   forgotten is said no longer. An end older than the words says
   neither and drops both: between a newer end and an older, neither
   machine's rows of the other's sessions say them. KNOWN WRONG: a
   session a boot ended that is not back has no presence, so of one
   that `waits` or `failed` no end says a word.
   What a holder there counts of the terminals joined to it goes in
   the presence itself as `joinedAs`, an object of `joined` and, while
   that is 0, `unjoined_since`, as the holder's record says them:
   written by the sending end and never sent to an end told as a
   worker is. It is read with the holds at each reading of presence
   and goes ahead of the pace once read, but nothing wakes a link as
   a holder's record alone moves: where nothing else of presence
   does, it crosses with a keep, a minute or two behind. A `joinedAs`
   the presence says of itself is
   dropped first by the sender, and the other end drops one that
   comes with no `held`, so it is a node's word and never the
   session's, though the word of an end older than the field, which
   drops none, is its session's own; it is drawn and nothing is
   weighed by it, though the end that writes it paces by the count
   it read (the frame's pace, above). A patch says a change to it
   as any field's, an end
   older than it keeps the field and reads nothing of it, and a stub
   of a session living elsewhere, which names no `held`, says none;
   a session cut for its reader with its `held` named says it still.
   Whether a session there was started as a rehearsal goes in the
   presence itself too, as `"rehearsalAs": true`: written by the
   sending end from what its node last answered of the session
   (`Returns`, The Socket), only where that answer says
   `"rehearsal": true`, and left out of every other session's. It is
   the node's word off its book of starts and never the session's:
   a `rehearsalAs` the presence says of itself is dropped first by
   the sender, and the other end keeps one only as `true`, only
   beside a `held` that is an id a hold could have, only of a
   session that isn't relayed, and only
   from an end whose `Hello` says `rehearsal`, so an end older than
   the word, which drops none, makes no session a rehearsal. Of a
   session that is relayed, a stub, it keeps the word where the
   stub's `joins` says `"rehearsal": true` beside a `held` that
   is such an id (a stub's `joins`, below), from such an end
   alone, and lays it as `rehearsalAs` in what it keeps. The
   node's listing reads it into a row's `rehearsal` only from a
   presence that names another machine than the one reading it; of
   its own machine's sessions a node reads its own book. A held
   session never said on a link waits for it as its first presence
   waits for its starter: it is left out of a pass of every
   session while its node's first `Returns` answer is out, for five
   seconds at the most, and said by the pass that answer makes, so
   no end shows a rehearsal's want for the moment before the word
   crosses. An ask given up on says the session without the word,
   and a patch lays the word once the node answers. A stub of a
   session living elsewhere says no `rehearsalAs`, which the end
   that sends it takes off as it does a presence's own.
   `leases` are the mesh's `change` leases it and its hands hold on a
   repository's files, named as `core.nix:flake.nix`, so a session in
   another clone there is told it overlaps; one named by an absolute
   path names the sender's disk and stays, as does its `checkout`. The
   other end keeps them as one holding of the session's, marked with
   `machine`, never over a holding of its own machine's, and lets it go
   with the presence. An end older than `leases` sends none. A session
   carried from one machine to the other keeps its id, and its first
   machine keeps its file after it ends there: that file, ended, gives
   way to the presence from where it runs now, and its holding with it,
   while one whose process still lives there never does.
   To a worker, a body goes only as far as the worker reads it, so
   that what a machine says of its sessions doesn't grow as sessions
   times workers. No worker runs the person's launcher, so none is sent
   `trees`, `usage`, `hosted`, `landings`, `shares`, `questInfo`,
   `repo`, `paused`, `strip` or `footer`, and a change of those alone
   sends none of them: a worker reads `hosted` only of its own
   sessions, and none reads the lines another machine's session pins
   above its window or draws the status line it says.
   One thing lifts that, a session at a time. An end says in a
   `Watched` frame the ids of the other machine's sessions that a viewer
   on its own machine shows now, as the programs on its node's socket
   say them (`shows`, The Daemon Interface), on a link its node
   dialled: whole each time, in place of all it said before, as its
   link comes up once any program said what it shows, an empty set
   too, as the set moves, and as the other end first says a session
   shown runs there. The other end takes as many as its hello's
   `watched_most` says, 64, and drops a frame of more whole, what was
   named before standing, with one line in its log; an end with more
   to name names them all, so that the other end drops the frame and
   tells as it would an end that named nothing, rather than leaving a
   session unnamed and unread. An id longer than 128 bytes names no
   session and is left out, the rest of its frame standing, though it
   counts toward the number. No clock says it again: a link that
   stands loses no frame, and the next link is told it whole. It goes
   only to an end whose hello says `watched` and `watched_most`; any
   other is sent none and tells as it did. A node no program said
   `shows` to sends none, and a link the other machine dialled names
   none yet. While a session is so named,
   the end that tells it sends it with
   its `footer` and reads its `footer` as an end told whole does, so a
   change of that alone goes no sooner than 10 seconds after the session
   last went. That holds only for a session that goes whole to that
   worker by the rule below, or to a worker beside this one as it
   reads whole what works with a session of its own; any other goes
   as it did, with no `footer`, and nothing is said of it.
   Named no more, a session goes once without its `footer`, at its next
   pace. A frame naming more than 8 is refused whole, and what the end
   named before it stands: the log of the end that refused says so once
   a link, and
   that a viewer there draws its own bar, with no status line, for each
   session it is told without one. No node says the frame yet: a node of
   this build takes it and says none, so no worker is told a `footer` by
   it until one does. An end that is no worker may say the frame
   too: it is told every `footer` already, and what it names is
   what the pace of a held session no terminal is joined to goes
   by (4, above). A whole-kind watch names no session
   and counts for none.
   Beyond that, a session goes so only where one of the worker's own
   sessions shares its quest (the same `quest`, or a
   `#quest/` group at or under one of the other's, each group read
   by the rule a message's group is matched by, in 3 above) or names
   one of its addresses or its id as its `stewardedBy`. A cell a
   session names as its `orchestratedBy` is told whole for that to
   no worker: only a session started on a harness from before it
   stopped writing that word says it, and the cell it names is told
   as any other.
   Every other goes as a stub of who it is, keeping only `session`,
   `machine`, `addresses`, `groups`, `stops`, `worksOn`, `subjects`,
   `driven`, `wake`, `state`, `busy`, `since`, `at`, `title`,
   `quest`, `owns`, `wants`, `orchestratedBy`, `stewardedBy`,
   `orchestrates`, `joined`, `cwd`, `signsSince`, `ended`, `code`,
   `ownWindow` and `mission`: what mesh and need routing, pivots,
   hubs from use, the node's hubs, carries, wakes and a start
   bringing it back read, who it is, whether it ended, which build
   of its harness it runs, whether it is the person's own window,
   and why it exists and what ends it. Of
   `ownWindow`, only where it is `true`: that the session is the
   person's own window, by which whoever puts a question to it is
   told to send it to the person; any other value under the name
   goes with no stub, and a sending node from before this cuts
   it away, so its asker is told nothing. Of
   `mission`, a stub says what its session said where that is a
   mission of the one shape a node keeps
   ([The Socket](the-socket.md#the-socket)), and nothing of one
   of any other shape: the node it lands on judges it again, as
   it does a whole body's. A sending node from
   before this cuts it away, as a quest kept home does and a stub
   passed on of another machine's session, so a stub that says no
   `mission` says nothing of whether its session states one. Of
   `ended`, a time the node holding a park sets where the
   park ended, which the link's last word of it says in place of
   its `state`, a stub says the instant it names, as of `code`'s
   times below, and nothing where it names none. A sending node
   of an older build cuts it away, and the far end then reads that
   word as a session running; a far end of an older build keeps it
   with the rest and reads the word as running all the same. Of
   `code`, an object,
   a stub says four keys, each where it is of its shape, and no
   other: `runs`, the build, 203 characters at most, each a
   visible ASCII one or a space; `follow`, one of `following`,
   `waiting` and `cannot`; and `since` and `loaded`, each a time,
   said as the instant it names (`2026-12-07T00:00:00Z`) however
   the session spelled it. Its `why` is the session's own words
   and goes with a whole body alone. A `code` whose `runs` is
   not of that shape goes with no stub. What a stub says of a
   build is its session's own claim. A stub that says no `code`
   says nothing of its session's build: a node of an older build
   cuts it away, as a quest kept home does and a stub passed on
   of another machine's session. A session
   a worker's session comes to want goes whole at its
   next pace. Both cuts are the
   sender's alone, so a worker of any build takes them, and they save
   bandwidth rather than keep anything from a worker, which says its
   own sessions' groups. Two things are kept from it. Neither form
   says the session's `fence` to a machine linked as a worker, by
   its way in, since a worker is lent, nothing on one decides by
   another machine's fence, and which sessions here run unfenced
   says where a word of its own would land hardest. A fence that
   moves alone so sends a worker nothing; a lasting machine is told
   it as it moves. And a session on a quest this machine keeps home
   goes to a worker as a stub of `session`, `machine`, `addresses`,
   `groups`, `stops`, `driven`, `wake`, `state`, `busy`, `since`,
   `at`, `quest`, `owns`, `orchestratedBy`, `stewardedBy`,
   `orchestrates`, `joined`, `signsSince` and `ended` alone: who
   it is, where a word reaches it and whether it ended, and nothing
   in its own words, so no
   `title`, `worksOn` or `subjects`, in each of which a session
   says what its quest is called, and no `wants`, `cwd`, `code`,
   `ownWindow` or `mission`. The
   title of such a quest is said to no worker machine, and a session's
   row said it to every one. The quest is the session's `quest`, or
   the first quest among what it `owns` where it says none. It is
   kept home where the README of this machine's own copy says
   `documents: home`, or a realm that is not its node's, read as
   [A Quest's Open View](the-socket/hyphae.md#a-quests-open-view)
   reads it, so a mark
   that can't be read keeps it, and so does a quest this machine
   holds nothing of, whose mark isn't here to read, and words a
   session says for its quest that are no quest's id as a share
   reads one, by which no file is looked for. A need asked
   on a worker finds no such session by what it works on, which is
   the mark's own meaning. Such a session goes whole only to a
   worker the person gave that quest, one of whose sessions wants
   it as above; a seat a carry made opens nothing, and neither
   does a quest this machine holds nothing of that the worker
   began by naming it, which it is given to write by its own word
   and no person's. What a worker
   wants it says itself, and a stub tells it the id to say, so its
   want alone moves nothing kept home. An end that is no worker
   by its way in may be a worker machine all the same, as one that links
   a sibling is, and one that dials a lasting machine. It is told
   its sessions whole, or past 64 as who each is, but for a worker
   machine beside this one, below, and of a session
   on such a quest only the stub above, whatever the person gave
   a machine of its name, since only a worker's way in holds an
   end to its name, wherever this machine would not share every
   quest with it: a session's own words of a quest go whole where
   the quest's own files would, and nowhere else. So a lasting
   machine tells such a session whole to an end that says it is no
   worker or whose node answered that it declares nothing, and a
   worker machine to one that says it is no worker and to the machine
   that made it. An end that declares itself a worker is otherwise told
   as a worker machine is, whichever end dialled. So is one whose hello
   takes no facts, which can say nothing, and one that has yet to
   say what it is, or is told by a machine that has yet to say
   what it is itself: the log says once a link what each end is
   taken to be, and what was kept goes at once when a word that
   was waited on comes, on no pace. Nothing proves what an end
   says of itself over such a link. As with the quests
   themselves, three words are taken as said: an end that says
   falsely that it is no worker is told as the person's own
   machine is; a worker machine whose record names no machine that made
   it takes the word of an end whose hello says it did; and a
   lasting machine takes the word of an end whose node answers
   that it declares nothing, though it withholds from that end
   each quest shared only for those under it. The mark is read
   from this machine's own copy, at
   most each half minute a quest, as presences are told, which
   every link does each minute at the least while it isn't held
   in sharing a quest: the words of a quest newly marked here are
   taken back from each worker machine within two minutes of such a
   link's keep. What is left
   out so moving alone sends a worker machine nothing. A machine that
   shares no quests has no mark to read and keeps none home. The
   leases a session holds go beside its stub as beside any, each
   naming a repository and a path in it.
   A worker machine tells one beside it as a worker is told, once each
   has said it declares itself a worker, where the other did not
   make this one (a machine this one made is a worker by its way
   in): whole only a session that one of the other's own works
   with, as above, or that names one of them, by its id or an
   address, as its `stewardedBy`, or that this
   node's book says one of them started; and every other as a
   stub, with no `fence` of either. Of each session it is told
   of, whole or as a stub, it is told what a worker machine's node acts
   on, which no worker by its way in is sent: `paused`, of `usage`
   only `turns.last.at`, when the session's last turn ended, and
   with a stub its `waits`. A worker machine's node counts a team's
   paused by the first, dates an idle lane by the second and tells none
   idle that waits, each of a lane its own book says one of its
   cells started or owns, which is more than the teller can know
   works with that machine; and a hub on one worker machine starts lanes
   on those beside it, where no home stands between them. A session
   on a quest kept home goes as the stub above, with none of the
   three. No gift opens a session on a quest kept home to
   it, as above. An end that has yet to say it is a worker is
   told whole until it does, since it may be a lasting one, and
   so is any end while this machine has yet to learn what it
   declares itself: so each link's opening pass tells up to 64
   sessions whole, the `fence` of each among them. Once both are
   known for workers each session goes again at once as a worker machine
   beside reads it, which is as a stub until that machine's own
   sessions are heard, a frame or so on, when those it works with
   go whole on the pace. Like the cuts above, this one
   saves what is said and keeps nothing from an end that says
   falsely what it is: one that never says it is a worker is told
   whole.
   A machine that says it always reaches a network, where this end's
   node gave no answer of the networks it guards, is held by that
   reach: a worker it didn't make tells it as it tells a worker
   beside it, few and as far as its own work, until an answer judges
   it. A hold may lift within the minute and the machine may be the
   person's own, so it ends nothing there and holds for it what it
   keeps from it. Each session this link already told it keeps its
   place, past the few, read for as long as the hold stands as a
   worker beside reads one; it is said ended only once an answer makes
   the machine a worker, where it is past what a worker is told then:
   64, or 256 at an end whose hello says `many`, which is told each
   past 64 as who it is. It is sent no line a worker can't use, of
   those said on this machine or, at an end that passes on what it
   hears, of those it heard; and none said on this machine whose
   sayer it has yet to be told of, living or not, which an end that
   hears a worker lets go for want of that presence. One that names
   no sayer, or that a node's name signs, waits on none, and neither
   does a word this end heard. One held for want of its sayer goes
   at the keep after the machine is told of that sayer, the hold
   still standing.
   Each such line is held for it, as many as 4096 a link, the first to
   come. Each is read again once a minute, and at each `Have` the
   machine sends as every line a link holds is, and at no move of a
   presence there, and set aside by no hour: by the week alone, past
   which no record names a line, or, where its id is stamped ahead of
   this machine's clock, a week past that stamp. It is named in the
   record each keep writes, and in one written as a hold begins where
   this end told the machine few before and held any line from it, so
   the link after is handed it where this one ends in order or its end
   is killed past that writing; one said since is within that link's
   reach. That link's opening comes before the machine says its reach
   there. Its first catch-up, whatever starts it and the machine yet
   to say anything of itself, leaves in hand each line it was handed
   that it would hold as from an end yet to say its machine, or send
   to one untold of its sayer, 4096 at the most and the rest judged as
   any are; a presence of the machine's that moves ahead of that
   catch-up, as an answer there that names one, leaves each in hand as
   it does, each leaving counted among them, so the catch-up may leave
   fewer in hand, or none. None in hand is set aside by an hour, so a
   link that ends before the machine says its reach keeps each for the
   link after, and the reach, said a moment on as a rule, holds each
   again. Any judging after that first catch-up, the machine silent
   still (a second catch-up, a presence of the machine's that moves,
   an answer that names the line), judges each as from any end yet to
   say its machine: by its hour again, and one held for want of its
   sayer's presence alone is sent then, and may be let go there. A
   machine whose first word there declares nothing, or carries no word
   of what it declares, is sent each as one of the person's own is;
   one that says itself a worker is held from by the hour, at that
   word or, where it said so ahead of that first catch-up, at the
   catch-up; and an end whose node has yet to say its own machine a
   worker as that link opens sends each handed line, as it sends every
   line. The first word of a machine no reach holds, however late it
   comes, on a link whose opening left any in hand, has every line
   that link holds judged again once, those a keep had set aside among
   them. One that comes while 4096 are held so is held as from a
   worker, an hour and for no link after. The log says, as the first
   hold of a link begins, what the machine is told and sent meanwhile
   and who to ask, and while a hold stands a keep says how many lines
   are held and, where 4096 are, that they are the most and how many
   more are held as from a worker. A line held back from the machine
   before its hold began, one a keep had set aside among them, is held
   for the hold from the moment it begins, within the 4096, where this
   end told the machine few before; where it did not, as an end yet to
   say its own machine a worker, what a keep had set aside waits for
   the lift. A hold lifts as an answer judges the machine, and as the
   machine itself declares what no reach holds: that it reaches none,
   or what makes it a worker with no answer. Each line is judged again
   then: one judged the person's own is told each session whole, on no
   pace, as it next says what it declares after that answer, though
   nothing of them moved, and then sent each line; one judged a worker
   is sent what a worker can use, the rest held from then as from a
   worker. An end whose own machine is so held tells and keeps as one
   yet to learn what its machine declares: every session whole, to a
   worker and of one, for as long as its node gives no answer.
   `stuck` is what the sending end's node says the session is stuck
   on, whole as that node says it in the session's record (`why`,
   `since`, `by`, `of`; The Daemon Interface), and left out where
   it says none. It is a node's word, what that node found or what
   it read its session saying of itself, with `by` saying which, so
   it goes beside the body and is no field of it: a body's own
   `stuck` is the session's key, carried as any field of the body
   and read by no end. An end says it
   beside each presence of a session of its own machine, and beside
   the stub it tells of a session it relays, as the machine that
   runs that session said it. A word that comes, moves or is taken
   back makes its session due though its presence stood still, and
   whole: a `Patch` bears no such key, so a session whose word moved
   goes as a `Presence`, to an end saying `patches` too. It goes on
   the session's pace, once 10 s have passed since the link last
   said that session: at once of one quiet that long, as one stuck
   is, and a word that moves again inside those 10 s as they end,
   as it then reads, so one that flaps sends no presence whole more
   often than once in 10 s. A word that moves beside a change that
   goes at once goes with it. The end that hears
   one keeps it beside the presence it came with, at every put of
   that presence and through each `Patch` after it, and lets it go
   at a `Presence` that says none and as the session ends; one of
   more than 1024 bytes is not kept (The Daemon Interface). It
   weighs nothing by it, a worker's word of a session elsewhere
   standing with it as without, and it grants nothing: it is the far
   node's claim of a session, read and never acted on, a worker's
   of its own sessions kept as any end's is. An end the
   other machine dialled runs apart from its node, whose word is in
   the node's memory alone, so it keeps a watch of the node's
   records of the sessions (`watch`, The Daemon Interface) and tells
   what they say of each that runs on its machine: the watch's first
   answer in place of all it held, and each change after. While no
   such watch stands, as while the node restarts, it tells no
   session stuck, and says so once in its log. An end older than the
   key passes over it, as over any it doesn't know, and says none.
   What an end that runs apart from its node hears is in its own
   memory, where its node reads nothing, so it says to its node all
   it holds of the other machine's sessions that aren't read out of
   reach, in the `stuck` of the word it says of how its lines fared
   (item 3). The node keeps that in its own memory alone, by the
   machine and in place of all that end said before, and its
   records say it of a session whose presence that machine says.
   Where the word names a session this machine runs, the node's own
   word of it is read and the end's is not, since a machine's word
   is read only of a session whose presence that machine says; and
   where an end in the node's own process keeps a word of the
   session, that one is read, since it came by a link the node
   holds itself. The node lets go of what an end said once the end
   has said nothing of the sessions for two minutes, which is as
   long as it counts that end's word of a line held back; and it
   lets go of what was said of a session as that session reads out
   of reach. A `stuck` that is no object, that names more than 1024
   sessions, or that holds an id of more than 96 bytes or one that
   could be no session's, or a word that is no object or is of more
   than 1024 bytes, is read as left out, whole, since a part would
   say the rest are not stuck; the lines beside it are noted all
   the same. A node from before the key reads none of it and
   answers `"Noted"`, so the end takes it as taken. An end of a
   link with the machine that keeps this one's copies says no such
   word, and what an end hears of a session a third machine runs is
   not said. What a node keeps so is said in its records alone: no
   link of its own tells another machine of it.
   To an end saying `patches`, a session this link has sent goes again
   as `{"Patch": {"session", "set", "unset", "leases", "held",
   "started_by", "held_before", "returning", "started_on"}}`: `set`
   holds each
   field at the top of its body that
   is new or changed since the body last sent, as it now reads, and
   `unset` names each field gone. `leases`, `held`, `started_by`,
   `held_before`, `returning` and `started_on` go as in a `Presence`.
   `held`, `started_by`, `held_before` and `returning`
   go whole each time, so a patch that says none of one leaves none
   kept; one that names no `leases` leaves the holding kept standing,
   as a `Presence` that names none does, and one that names no
   `started_on` leaves the list last said. A field that moved goes
   whole, so a tick goes as
   its `at` alone. The end keeps, of each session, the body last heard
   over the link, until it ends, and makes each patch whole against it
   before weighing it as the presence it stands for. A patch of a
   session it holds no body of ends the link, as a line unread does,
   since the two ends no longer agree on it. Both ends begin with no
   bodies at each link, so a session's first presence over a link
   always goes whole, and the redial sends every one whole again.
5. `{"Ended": {"session"}}`: a session of the sending end's machine has
   ended.
6. `{"Share": say}`: talk about shared quests, as below. An end that
   shares nothing sends none, so it still links with an end older than
   sharing.
7. `{"Machine": machine}`: what the sending end's machine is, measured
   as it is sent, as a node answers `"Machine"`: after the Have, before
   its sessions, and again each minute. The links a node keeps in its
   own process share a measure for fifteen seconds
   (`STANDS` in `src/link/asks/measured.rs`), so what one says each
   minute, or as the node says a move, may be the measure another
   took that lately; what a link opens with is measured as it is
   sent. An end that comes to a minute's
   saying late says it once, and next a minute after it began that
   one, not once for each minute it missed, though held in an act of a
   share it still does. The other end keeps it only if
   it names the sending machine, as ready while the link stands and as
   unreachable, with what it last said, once the link drops. Nothing
   an end says is heard ahead of the first `Machine` it says, though
   much goes ahead of the later ones, as below, and of the shares
   before that first one by the same list: what that declares
   decides how all it says after is weighed, and a lasting machine's
   sessions heard ahead of it were weighed as a worker's by a worker
   it never made. Nor is anything heard ahead of a later one while a
   worker refuses what the end that said it asks, having yet to hear
   what it declares, as below: a steer said with the `Machine` that
   declares its end would otherwise pass it and be refused.
   So what an end says of its sessions may be heard before the
   `Machine` it said ahead of them, but for its first, and for a
   later one while a worker refuses its asks as above: a session is
   then weighed by the `Machine` already heard, not the one it was
   said after. One word is weighed otherwise: a worker's of a
   session living on a machine it links itself (Stubs, below),
   said whole or as a `Patch` of what moved.
   Heard ahead of a `Machine`, it is weighed by the `links` of the
   last `Machine` it was said after, kept as they are of one heard:
   a `Machine` that names another machine lends it none, and it is
   then weighed by the one already heard. A worker machine says which
   machines it links and then who lives on them, so weighed by the
   one already heard such a word was let go, and its session in no
   list until said again. No frame is heard sooner or later for
   it, and what the end keeps as the worker's `links` moves only
   as a `Machine` is heard. A `Machine` heard takes off the list
   what the worker told of a machine it names no longer (Stubs,
   below), but for a machine that a `Machine` of the worker's own,
   still waiting to be heard, names: where a `Share` parts two, a
   word said after the second is listed by it and the first is
   heard next, and it took that session off again. The second, or
   a newer heard in its place, takes off what it doesn't name.
   An end
   fallen behind what it hears keeps, of the `Machine` frames waiting
   before the next `Share` or `HandedOver`, only the newest, since each
   says the machine whole. It takes every other frame in the order it
   came, but that one waiting only behind `Share` and `Machine` frames
   goes ahead of them where it reads nothing a share brings. That is a
   `Message`, `Presence`, `Patch`, `Ended`, `Away`, `Back`, `Replies`,
   `Ran`, `Taken`, `FeedTaken`, `Lent` or `Started`, which are what
   the sending end says of its
   sessions and its answers; a `Follow`, a `Carries`, a `Ways`, a
   `Bidding` or an `Arrangement`; and
   what it
   asks, but for a `Start`, a `Carry` and a `Run`: a `Steer`, an
   `Update`, a `Stood`, a `Take`, an `End`, a `Hands`, a `Lend`, a
   `Hypha`, a `Senses`, a `Chemosense`, and
   the `Unrun` or `Unlend` that stops a run or a lend, and the `Feed`
   that carries a piece of a run's input: a steer that kept its place
   would wait behind each share said before it, and each is an act on
   the disk. Shares and `Machine` frames
   keep their order between them, since what a machine declares
   decides which shares are heard. Neither waits for ever: once
   sixteen frames in a row were heard ahead of the `Share` or
   `Machine` waiting first, that one is heard in its turn and the
   count begins again. An ask or an answer waits out fewer shares
   for that, since someone waits for it with a time to give up at:
   the `Share` or `Machine` whose turn came waits while a `Started`,
   the end of a `Ran`, the head or the end of a `Lent`, or one of
   the asks above, a `Hands` apart, is where hearing ahead reaches
   it, past a `Run` kept behind a share too where it passes that
   run. It is heard as soon as that one was, or once 128 frames
   were heard ahead of it in all, since asks come as often as
   sessions steer each other. A piece a `Ran` or a `Lent` brings and
   a `Taken` don't hold it back: they come as many as a command
   prints or a model says, and nobody gives up on a piece, though a
   `Taken` is what lets the far end send its next, so a stream moves
   no faster than its `Taken`s are heard. A link says in its log
   when one waited out all 128, with how many did since it last said
   so and how many were heard sooner and how far past their turns, a
   minute apart at the least.
   An end that takes a `Share` up, or looks at what its machine
   shares, hears nothing else of the link and sends only what its
   machine is until that act on the disk ends. Each minute such an
   act takes is said in the node's log, with what the act is, and so
   is its end, with how long it took, or that the link ended first
   and the act runs on apart from it. An end that keeps a message new
   to it over a minute after its id says it was sent, and within a
   week of that, counts it, and says with its next keep, and as the
   link ends, left or dropped where it stood by its node, how many
   came so, the soonest and the latest of them,
   and the most frames the other end said that waited there unheard
   at once since its last keep. The line says a message came late
   and never why: one the other end held back comes so by design, as
   does each a new link catches an end up with. The time in an id is
   its writer's, by its machine's clock: a clock behind the keeping
   end's reads as lateness, one ahead hides it, and a writer may say
   any time. What keeps its place
   behind both is
   a `Start`, since a carried start must find the shares said before
   it; a `Carry`, which hands a quest on as the end that hears it then
   holds it; a `Run`, naming a quest or none, since it is judged by
   what the shares before it leave heard of its quest and of the
   quests whose sessions hold the tree it runs in (see `Want`), and
   the end that hears pays no pace to wait for them; `HandedOver`,
   since it lets the machine go once those shares are; a `Have`; a
   second `Hello`; and a line that isn't a frame, so a link ends where
   it broke. Only the first frame that is neither a `Share` nor a
   `Machine` is ever taken ahead, so those are heard in the order they
   were said, a `Steer` after the `Start` of the session it is to, and
   one that keeps its place holds those said after it: a `Steer` said
   after a `Start` waits for the shares before that one. A `Run` alone
   is passed. Where it is that first frame and a `Share` is said
   before it, the first after it that is no `Share`, `Machine`, `Run`,
   `Unrun`, `Feed` or `Unlend` goes ahead
   of them all if it is a `Steer`, a
   `Follow`, a `Carries`, a `Hands` or what the sending end says of
   its sessions and its answers: a run begins no session a steer could
   be to, a steer is written for its session to read in its own time
   whoever asks it, a link says its `Follow`, its `Carries` and its
   `Hands` by itself, and a `Started` kept waiting is given up on. A
   `Run` with no `Share` before it is taken in its turn. Every other
   ask follows the `Run`, as the
   `Unrun` that stops it and a `Feed` of its input do though they are
   looked past, and nothing
   passes the first `Machine` an end says, nor a later one while a
   worker refuses what that end asks, as above. Between
   two ends that both say `facts`, an end that has heard nothing at all
   for three minutes by the wall clock ends the link, so one left from
   before its machine slept gives way to its dialler's new one. Any end
   whose write the other end takes none of for three minutes ends too.
   A node asks its kernel every three seconds which address its
   machine would send from, one of each kind and nothing sent, and
   says in its log each time the answer moves, as `this machine's own
   addresses moved: it sends from A now, where it sent from B`, with
   `no address` for a machine that has no way far. It says where it
   stands as it starts to watch, as `this machine's own addresses
   are watched: it sends from A`. A kernel that can't be asked, as
   on a machine out of files, has said nothing: its last answer
   stands, and that is no move. Until a kind's first answer there
   is none to keep: an asking that fails then reads as none of
   that kind, and that kind's first address after as a move, and
   nothing in the log tells it from a network that came up. At
   each move that
   leaves it an address to send from, it asks the machine at the far
   end of each link it keeps for a word, by the `Stood` below and
   only where that may be asked. Where no answer has come ten seconds
   after the link has written the frame of that ask, and nothing
   else has come over the link since the move, the link's next read
   that finds nothing waiting fails as a path that timed out, a write
   that cannot go on fails with it, and the link is dialled again.
   The ten seconds run from that frame, since the ask waits in the
   link's queue while its loop is held behind other work, and until
   it is written the far machine is asked nothing. An ask the link
   lets go unwritten or unanswered is put once more and no third
   time; one its end refuses, or keeps behind an ask said before
   it, is put no second time. A refusal of an ask never said to be
   written leaves the link unjudged whenever it comes: over a link
   the other machine dialled, this end's own refusal comes after
   the ask is handed on. A link whose ask is never said to be
   written is judged by none of this, and ends as above: one held
   in a write as the move comes, and one whose ask waits behind an
   ask said before it. A far node held more than ten seconds behind
   its own work answers too late, and its living link is ended and
   dialled again. The ask goes over the link the node keeps to that
   machine itself, the last still standing where it keeps two, though
   a link that machine dialled carries the node's other asks of it.
   A link it may not ask so, or whose end knows no `Stood`, or
   that is not yet up, stands as it did, as does one the other
   machine dialled; one asked and not judged says so in its node's
   log, once for each reason until it is judged again and for eight
   reasons at most, as `the link to M is not judged at this move of
   this machine's own addresses, and ends only as any link does:
   WHY`.
8. `{"Start": {"ask", "start", "within"}}`: start a session held on
   the other end's machine, as a `"Start"` request says it. `within`,
   left out where the asker says no wait and by an end from before
   this, is how many milliseconds more the start's asker
   waits for its answer as the frame is written; an end that doesn't
   know the word drops it unread. The other end reads it only where
   no node is at its socket to take the start: it holds the start
   until one is, no later than ten seconds before its asker gives up
   (RETRIES.md, section 9). The other end hands the start
   to its own node's socket as `{"Relayed": {"from", "start",
   "proven", "made"}}`, `from` the machine that asked, with a need for
   its own machine added, and `proven` true only once its link is
   proven, or, for a start a worker machine takes of a sibling machine,
   once this node's own dial of a line of its SSH file reached it
   (below), left out otherwise. `made` is true, and left out otherwise,
   only where a key a hand pinned proved the link and this machine's
   record of the machine that made it (`made-by`, A Shared Quest) names
   `from`: what that
   machine relays, its node has judged, counted and booked, its
   person's and its agents' alike, and by this word a node may tell
   it from any other machine's relay, a sibling machine's among them.
   A record that can't be read, or that names none or another, says
   it of none; where none is kept as a link opens, the first end a
   key proved to say it made this machine is kept, as for a carry
   said `proven`. A worker's node that keeps such a record reads
   `made`, whatever it says of who works there: it takes a relay
   as the person's only where it is said `made`, and starts that as
   a machine a person works on starts its link's relay, in the fence
   it declares, booked as relayed from its maker and said in its log.
   In no other fence, but for one start: a sprout that maker relays
   declaring `strict`, as that maker's node declares of an asker no
   session there claims, begins in the agent fence, the log saying
   so, where this machine declares that its strict fence
   `holds_no_agent` (The Socket) and its agent fence opens no forge
   and no secret. Held to strict it would begin nowhere. Any other
   command is held to the fence declared, as is a sprout where the
   agent fence opens either, and each is refused where that fence
   holds no session of the agent's. The node
   believes `made` only of an asker that may
   say it: where a person works, its own process or one it judges
   the person's; where none does, one it can tell speaks for a link
   (below), its sessions running as another account, and never of a
   carry's arrival, whose look before it was judged its asker's.
   Where none works the word buys the person's starts and runs, so
   there the node believes it only on what it reads for itself: its
   own read of the record names `from`; the record bears no mark of
   having been kept on an end's first word (`said-made-by`, A Shared
   Quest); and what its machine declares was read and is a worker's.
   A record or a declaration it can't read still denies every other
   machine's relay, and grants its maker's nothing: such a relay is
   an agent's too, and the log says what the node read, once for
   each thing read while the node runs. What its
   maker relays is taken so whoever asked it there, an agent of the
   maker's as its person: that machine's node judged, counted and
   booked it, so this node holds against it neither the person's
   stop on agents here, nor its count of an agent's starts, nor its
   raising of a start to no looser a fence than its asker runs in.
   Every other relay to such a machine is an agent's, a strictly
   fenced one where its link's end was judged the person's, and is
   taken as a machine no person works on takes one (below), a
   person working there or not: counted, limited, booked and charged
   there, its declared fence kept only as there. A refusal of one
   says the link's end didn't say it came from the machine that made
   this one. A node that keeps no such record, or declares itself no
   worker, reads nothing in `made`: an end may say first that it
   made the person's own machine, and that word turns nothing its
   other machines relay there into an agent's.
   That node takes `"Relayed"` as a linked node's only from its own
   process or one it judges the person's, as a link's end is: none in
   an agent's unit, below a pi or a session's claim, or barred or
   mounted apart as a fence's. A relay from any other process is taken
   as an agent's start, so it gains an agent nothing its own start
   wouldn't: counted, limited and booked here as any agent's is, never
   read for a carry, and logged; it starts there or nowhere, never on
   a machine made for it, and waits for no room, since the asking node
   stops waiting on its answer within 90 seconds. Where no person
   works, an agent's SSH login can't be told from a link's end, so
   every relay but its own process's is taken so, and its own
   process's too where marked `proven`, as a sibling machine's start is
   over a link this node dialled, whose
   end it holds itself. A machine made
   from a basin still takes the starts placed on it, where its strict
   fence declares `runs` (The Socket). An agent's start relayed there
   starts strict, whatever fence it declares, but for one: where the
   node's sessions run as a worker account of their own
   (`--worker-uid` naming another account than the node's), and its
   agent fence declares no forge and no secret, accepts none from
   another machine and has a launcher, a relay marked `proven` takes
   the fence it declares, never looser than the agent fence. Only one
   whose session is told keeps it: the person's pi by a path in the
   system's or the person's profile, opening a new session given only
   first words and `--model`, `--provider` or `--thinking`, each with
   its value, or reopening one by a bare `--session` and its id, which
   comes back no looser than the strictest fence it was seen to run in
   there or the node's book says a start there ran it in, and strict
   where it was never seen. A bare `pi` opening a new session is told
   too, as a sprout's own command word for word or a harness's held
   spawn opens one: `pi` alone or `sh -c pi`, after at most `env` and
   `PI_SANDBOX` set to `fence` or `strict`, `PI_FENCE_DECLARED=1`,
   `PI_SCREEN=none`, a
   `QUEST_WORKFLOW_FIRST_TEXT` reading as a prompt past any space,
   `QUEST_WORKFLOW_AUTOLOAD_ID` and `QUEST_WORKFLOW_FIRST_WORDS` set to
   a plain word, `PI_FENCE_STAGE` set to an id as pi writes one, 32
   lowercase hexadecimal digits in groups of 8, 4, 4, 4 and 12 with a
   dash between, `PI_REALM_CHOSEN_BY` set to a starter's word, a
   lowercase letter and at most 31 more of lowercase letters, digits
   and dashes, and `PI_SESSION_STAYS` set to one JSON object holding
   `why`, a string on one line of 1 to 240 UTF-16 units with a letter
   in it, at most `by` beside it, a string of 6 to 8 letters and
   digits that is neither `person` nor `machine`, and no other key.
   It reopens nothing, so no strict run of a session can
   come back looser through it; any other bare `pi` starts strict,
   since the login finds it on a path a session there may write. A
   carried session's arrival is told too, where it is word for word
   the start a carry asks, names the machine relaying it, letter for
   letter, as the one it left, and names its session in an id's
   letters: that machine's node declared the fence the session ran in
   there, and the arrival keeps it, no looser than the strictest
   fence the session was seen to run in here or the node's book says
   a start here ran it in. One only shaped as an arrival, one naming
   another machine or the same in other letters, one whose session is
   a path, and the arrival of a quest's own trees, which opens no
   session, start strict. First
   words beginning `@`, `/` or `!`, past any space, or only spaces,
   which pi may read as a file, a command or a shell line, any other
   flag, such as `-e`, `--session=`, `-c` or `--continue`, a pi by any
   other path, which an agent may have written, and any other
   program, `sh -c`, `env` or the realm's `agent`, which may run pi
   itself, start strict. A pi a session runs runs within that
   session's fence. So this judges only what a relay opens: a looser
   session there resuming a strict one's id itself, or reading a
   folder a strict one wrote, is a known limit it doesn't close.
   The node logs each it so takes, with the machine
   that relayed it, what it runs, its name, the session it holds, how
   it judged the link's end and the cell it charged, and why it kept
   no looser fence one declared. Only a link's end can mark a relay
   so: the node keeps the mark only from the asker that connected, its
   start read again once it is judged, that no pi, pi host, agent's
   unit or session's claim holds and no fence marks, by privileges it
   can't gain or mounts of its own. So a strict session pi fenced as
   the node's account, which can open its socket, can't, even forked
   away from its pi. Nor can one the account's service manager runs
   outside the node's own unit, as `systemd-run --user` starts it with
   neither mark, nor one whose group can't be read: an end below SSH's
   login session, or within the node's own unit, as the links a node
   run as a user service dials are, can;
   where sessions run as the node's account, nothing is kept. Elsewhere,
   a link's end an agent ran is taken so too, as is one whose owner the
   kernel can't tell, but one marked as the person's carry is refused,
   so the person hears the carry failed rather than finding its
   session standing as a cell nobody knows. The end passes a start's
   `"carries"` mark only once its link is proven, and clears it
   otherwise, so a carry arrives as its cell only where the leaving
   machine dialled the arriving one, whose end its key proves. A
   sibling machine's arrival of a carry its maker told of keeps the
   mark over a line the arriving machine dialled too (see what a
   worker is asked, below). The
   node places a relay from its own process or the person's pinned to
   its own machine, so its facts as they are then still refuse it and
   count it as load, and starts it there or nowhere, never elsewhere
   and never on a machine made for it. One it takes as the person's it
   neither counts nor books, since the asking node did. The end
   doesn't start it itself, since a process SSH started sits outside
   its person's login session.
9. `{"Started": {"ask", "reply"}}`: the other end's reply to the ask
   of that number: its node's, as its socket answered, for a start, and
   its own for a steer.
10. `{"Steer": {"ask", "address", "steer", "checked", "surface",
    "on"}}`:
    put what the
    person says into the inbox of the session going by `address` on the
    other end's machine, as a `"Steer"` request says it. The other end
    writes it there itself, since a steer is only a file. `checked`,
    left out when false, says the sending end's node saw the person's
    own process ask; without it the other end refuses a steer that
    claims the person, saying so. A steer whose own words say
    `"typed": true`, that the person typed them at a surface of
    theirs (The Socket, `Steer`), is written bearing that word only
    where `checked` is said and the sending end is the machine that
    made this one, over a link a key proved, as a here-mark is kept;
    from any other end, or without `checked`, it is refused whole,
    saying so, and nothing of it written. An end from before this
    writes the steer without the word. `surface`, left out where
    there is none, is which of the person's surfaces asked the
    steer, as the sending end's node proved it (The Socket, `Steer`):
    one word of 1 to 32 lowercase letters, so 32 bytes at the most,
    said only of a steer that node checked. The other end believes
    it only as it believes `checked`, and only from the machine that
    made this one, over a link a key proved. There it has its node
    mark each steer said `checked` before any of the steer's file is
    written (The Socket, The Person's Marks), waiting on it 2 s at
    the most, and asking it of no steer for 60 s once it answered
    nothing, and the mark bears this word where the steer is the
    person's own words; its reply says `"surface": WORD` once the
    mark is laid. Said without `checked`, from any other end, of a
    steer that names another writer, or in any other shape, a longer
    word among them, it is dropped as one left out is and refuses
    nothing. It raises nothing: whose words a steer is stays what
    `checked` and the mark say. One surface is held closer, since a
    session reads a steer that claims the person and bears no mark
    as the person's own line, and a page writes in their name. A
    steer whose surface is `page` is sent to no end whose hello
    doesn't say `steers_surface`, checked or not, and its asker is
    answered `this machine's link with M is from before a steer
    could say its surface, so a page's words stay here: say them
    from the launcher`, M the other machine. And the other end
    refuses one that claims the person of which no mark bearing the
    word was laid, whyever none was, and writes nothing of it: `HERE
    laid no mark of a steer a page asked on M, so a page's words
    aren't delivered: say them from the launcher`. So a page's words
    reach no session on a machine the sending one didn't make. Every
    other steer, by another surface or by none, crosses and is
    delivered as before. The word is the sending node's to
    say and nothing here proves it again, so it tells which surface
    a steer came by and guards nothing against a node that lies. An
    end built before the word says none and drops it unread, so its
    reply names no surface and its steer is written as before.
    `on`, left out of a steer for the other end's own machine, is
    the machine the steer's session lives on: one whose session the
    other end's node told the sending end of by a stub, which says
    where it lives as `relayedFrom`. The sending end's node lays it
    from that stub and never from an asker's word, and the steer's
    own words don't bear it. Only a pick goes so, an answer that
    gives a `value` and no `other`, no `text` and no `typed`, or a
    clearing, an answer that says `"cleared": true` and none of
    those four: what
    the person types stays on the machine they typed it on, and any
    other steer its node laid a machine on is answered `HERE passes
    on only a pick of a shown choice or a clearing of an ask, and
    this steer for A on M is neither: say it on that machine`, HERE
    the sending machine, A the address and M the machine, and
    crosses no link. A clearing goes wherever a pick is said to go
    here, and each line below that says a pick says `clearing` of
    one, and `clearing again` where it says `picking again`. An end
    from before this keeps a clearing on its machine, or refuses
    one it hears, as no pick, in the words it had: `HERE passes on
    only a pick, a choice an ask or a look shows, and this steer
    for A on M is none: say it on that machine`.
    A pick goes only to an end whose hello says `steers_on`; of any
    other its asker is answered `T's mycelium is too old to pass a
    steer on`, T the other machine. The end that hears a steer
    naming a machine writes nothing of it into an inbox of its own
    machine. It refuses one that is no pick in the same words,
    HERE its own machine, and one for a session it told the
    sending end no stub of, by that address and living on that
    machine: `HERE told T of no session A living on M, so it passes
    no steer there and writes none here: make the pick on that
    machine`. It reads `on` whatever its shape, a null among them,
    and never as left out, so one that is no name refuses the steer
    in those words, M what was said, and fails no frame. In each
    refusal A and M are cut to their first 40 characters. A pick
    for a session it
    did tell it hands to its machine's node (The Socket, The
    Person's Marks, `SteerPassed`), with what only the end knows of
    it: the machine at its far end, whether that end said `checked`,
    the surface it said, where the word is one a surface is named
    by, and whether this node dialled that machine itself by a line
    of its SSH file that names it. The end judges none of them. Its
    node vouches the pick or doesn't and sends it on to M, and the
    end says the node's answer back as it came, in the node's own
    time: the link carries on meanwhile. A node from before
    `SteerPassed` answers that it is no request, in its own words,
    which the end says back as any refusal. An end with no socket
    of its node answers `HERE passes no steer on over this link, so
    this pick for A is said to no session: answer on M`. One whose
    node wasn't reached, or was written less than the ask's whole
    line, wrote the pick nowhere for sure, which is no refusal of
    the person's answer: it answers in the words a node says a
    pick went nowhere by, `passed nowhere: HERE's node wasn't
    reached, so A can't be told now. It failed: WHY`, and the
    machine the pick was made on keeps it and hands it again. One
    whose node was asked and gave no answer that reads can't know
    that, and refuses: `HERE's node gave no answer that reads of
    this pick, so A may have been told: look at its row before
    picking again, or answer on M. It said: WHY`. WHY is last and
    cut, so each is 240 characters at the most and its way is
    never cut. A
    steer with an `id`
    opens a talk, which the other end follows from then on. Words with
    `"now": true` go into the session's turn under way; without it,
    they wait for that turn to end. Words with `"no_turn": true` ask
    no turn of their session (The Socket): the far end writes them
    with the word as it was said and wakes no session, and a parked
    session's holder there wakes it for none of them. A far end from
    before `no_turn` keeps only the fields it knows, so there the
    words take a turn as any do. Words that claim the person lose the
    field at the socket that takes their steer (The Socket), so a far
    end meets it on such words only where a node from before this
    handed them on, and drops it there, its log counting it. A steer
    may be heard ahead of the
    shares said before it, where nothing said between them keeps its
    place (see `Machine`), and an end pacing what it shares sends one
    ahead of the files it has yet to send (see `Want`). So a steer
    naming a quest's file shared before it can wake its session
    before that file is written there.
11. `{"Follow": {"talks": [{"address", "id", "has"}]}}`: after the
    Have, the talks the sending end follows that no stage has ended and
    that were written within a day, with how many bytes of each it has,
    so the other end carries on with those whose files are on its
    machine, across a dropped link. An end no worker by its way in
    is told them as the link opens only where the word is sure to
    be wanted: it made the sending machine, or that machine is no
    worker by what it declares, or the other end has said it is
    none. A machine that declares itself a worker says none to
    another that does, which would drop them, and the names of a
    worker machine's talks are no sibling's to hear. Where either has
    yet to say what it is the telling waits for that word, and is made
    at the next look once the other end says it is no worker. A
    machine's own end with a node behind it, linked with an end
    that didn't make it, opens waiting on its node, so where that
    machine is no worker its telling too comes at the first look
    after its node answers, not as the link opens. An end
    whose hello takes no facts never says what it is, so it is
    told only by a machine that is no worker or one it made. Two
    limits stand. An end whose node answers that it declares
    nothing is taken as no worker, so a sibling machine whose
    declaration reads as nothing as the link opens is told once,
    before it says it is a worker. And each of these words is the
    other end's own of what it is, which nothing here proves.
12. `{"Replies": {"address", "id", "from", "lines"}}`: what a
    session on the sending end's machine added to a talk's file, from
    byte `from` on to the end of a whole line, looked for at each look:
    at most 4 MiB of a talk at a look, the rest at the looks after. A
    line longer than that crosses in parts, each ending with a
    character, so `lines` may begin within a line and end without a
    newline, and the other end's copy may stand within a line until
    the next part comes. The other end adds only what its copy lacks,
    and only to a talk its own machine opened. A `replied` or `failed`
    stage ends the following once a look finds all the file holds
    carried, as does a day with nothing written. What a file holds
    past such a stage crosses only while the link that carried the
    stage stands: the other end asks for no more of a talk whose copy
    holds one as a link opens. One it asks for again within the
    link, for a reply that left its copy short, is carried on with
    from where it asked; where the file holds such a stage before
    there, only until a look finds all the file holds carried. The
    file is read up to there for the stage by the first look whose
    reads of it work.
13. `"HandedOver"`: the sending end's machine has handed over, sent at
    each minute's Machine to an end that `releases`, once that machine
    declares `leaves_at` before the year 3000, no work runs there, and
    some ran there since the link came or its handover has begun. A
    `leaves_at` from 3000 on says the machine is kept for good, as a
    provider says it with 9999, so it never hands over, and nobody on
    it is told it leaves. Work is a session living
    there or a program held there, such as a build; a start this end
    answered counts as some having run, however soon it ended. The
    sender first says all it holds of the quests it shares, and
    doesn't send this while it holds something of them it can't say:
    a path its look passed over because its node may not read it
    (A Shared Quest, below), which may be a file no other machine
    holds, or all its last look would have said, where that failed,
    or what it holds of a quest its looks pass by, its ledger there
    and unread (A Shared Quest, below).
    The end told it had handed over would let the machine go with
    that. It says why in its log, naming the end not told and each
    quest by one path and how many more, or the first quest passed
    by and how many more, once for as long as the
    same stands, and says once when nothing is held back for that
    any longer; the lines of a machine dialled through a provider's
    program are said in the dialling node's own log, as
    `link to PLACE:`, so whoever would let the machine go reads why
    it isn't. That log carries a line's first 4096 bytes, so the
    line names at most eight quests, and only those whose words fit
    in 3072 bytes together, and counts the rest. The word is sent at
    a later minute's Machine, once each path can be read or is taken
    away. No word lets such a machine go unsaid: with neither, it is
    let go as the node that made it lets any go at its `until`, and
    what it alone held goes with it. The other
    end takes its word only where what it last heard the machine
    declare is such a leaving, saying in its log the leaving it took
    the word on; otherwise it says in its log, the first time and each
    60th time after on that link, that the machine isn't let go. Frames
    cross in order, so if the
    other end then waits on no file from it, it holds all of them: its
    link ends, and its node releases the machine and dials it no more,
    but for a machine made for agents with more than ten minutes left,
    which it dials again and keeps while cells run there.
    An end older than this never hands over, so it is never released.
14. `{"Update": {"ask"}}`: update the other end's machine to its
    configuration's main, as an `"Update"` request says it, answered by
    `Started`. The other end takes it only if its membership proved
    which machine asked, as a pinned link key does, and hands it to its
    own node's socket; otherwise it refuses, saying why. No time limits
    the answer, since an update takes minutes; a switch there restarts
    the link, which then ends the wait.
15. `{"Run": {"ask", "run"}}`: run a command on the other end's machine,
    as a `"Run"` request says it. The other end takes it only where
    its link proved which machine asked: by the key the link came in
    by, or by that end's own node's dial of a line of its SSH file,
    one a hand wrote or one whose name a way that node keeps bears
    out, which no way it keeps speaks against. A hand's line holds
    its far end to the place written, by a host key as far as the
    options SSH dials with say, and to the name first said over it,
    whatever name its file gives the line. The far end is proved too of
    that node's own dial over SSH of a word of its start (`--ssh`), past
    any `user@`, where it says that very word as its name: whoever wrote
    the word wrote the name, and SSH held the far end to a host key
    only as far as the options it dials with say, as it holds a hand's
    line's. Such a dial pins no name: each link over the word
    is judged afresh, and a far end that says another name is let in as
    one nothing proved. A word with a dot or a colon in it, as a
    domain's name and most addresses have, is said by no far end, since
    a hello says a mesh name; and the dial held to a file of keys proves
    nothing by its word, its far end a worker. No key is pinned by that
    proof, so a run over it alone is taken as a fenced agent's at the
    least, whoever the asking machine says asks: the person's own is
    kept as one they asked (`asked_by`), one said as strictly fenced is
    left so, and the asker of the person's own reads so first on the
    run's error output, `mycelium: HERE takes this as a fenced agent's,
    whoever asked it: it knows OTHER only by the name it dialled, and
    takes a run as the person's only over a link a key or a line of its
    SSH file proved the other end of`; an agent's asker reads nothing,
    since the node fences an agent's run over any link. An act that
    names no command is left as it was said: it runs what the machine
    declares, in no fence, whoever asks. A secret's value is taken over
    no such link, since it runs the one command the person approved:
    `HERE takes a secret's value only over a link a key or a line of its
    SSH file proved the other end of, and the name it dialled is all
    that proved this one`. Every other ask this page gives only to a
    link that proved its far end is given over this proof too, with
    nothing weighed for it: an ask for a session's entries, for how
    sessions stand or whether an arrival began, a quest's ask, a lend
    and a build, and between two worker machines a run, a start and
    its ending, a take and a lend. Nothing a key
    or a line proved is taken stricter for it. Of two machines only one
    dials, so either asks the other. A link that came in by no pinned
    key, a dial of such a word whose far end says another name, a
    provider's program, and a
    line of the file written from the ways a node holds whose name
    no way bears out prove nothing, and a run asked over one is
    refused `HERE runs only what is asked over a
    link that proved who asks, by a key pinned to its name or by
    HERE's own dial of a line of its SSH file, which this one didn't:
    ask from a machine linked so`; the far end of such a ways-written
    line is told, in place of those last words, what it waits on. A
    run a worker machine takes of a sibling machine is weighed apart
    (see what a worker is asked, below). It hands it to its own
    node's socket pinned
    to its machine, its `from` the asking machine and, where it says no
    `by`, as a strictly fenced agent's, a sibling machine's so whatever
    it says; otherwise it refuses. Its `quest`, where it says one, is
    the quest of the session the asking node proved asks, handed on as
    said; the node running it takes it only for a quest it shares with
    the asking machine. Its `proven` is dropped as it is heard:
    only the end that hands a run to its node says it, and only of
    a sibling machine's run it let (see what a worker is asked,
    below). Its `made_alike` is dropped as it is heard as well:
    only that end says it, of a sibling machine's run it let on which
    machine made both, and of none it says `proven`. Its
    `asked_on`, where it says one, is handed on as heard: the
    asking machine's word of the worker it hands the run on for,
    which this end proves nothing of and the node keeps beside
    `from` in its record, steering nothing by it; an end from
    before the word drops it, and its node keeps `from` alone. Its
    `cores`, where it says some, is handed on as heard: the cores
    the run said it needs, a whole number above none and read as
    65535 where it is more. The node that asks the run writes it,
    since the need itself goes no further. The node running it
    reads it only to tell the launcher that the run of a worker
    machine beside goes through (The Socket, `runs_beside_cores`),
    and neither places nor refuses by it. An end or a node from
    before the word reads past it, so that run's launcher is told
    nothing and counts it as one that said none.
    Its `commit`, where it says one (The Socket, `mycelium run
    --commit`), is handed on as heard, its command inside it; an
    end from before the word drops it, which leaves its node a run
    that names no command, and that node refuses it. Its
    `made` is dropped as it is heard too: the end that
    hands a run to its node says it only of one the machine kept as
    having made this one asked over a link a key proved, by the
    record and the test a start it relays is said `made` by (frame
    8). A worker's node that keeps that record reads it as it
    reads a start's: a run said `made` runs as that machine's node
    judged it, the person's as theirs and an agent's in its fence,
    where no person works too; a run any other machine asks runs
    strictly fenced where a person works, whoever it says asked,
    and not at all where none does. A run
    saying `asked_by` is asked
    only of an end saying `plain_runs`. Either end asks a run: the
    dialled end, whose link runs outside its node, asks one its node
    hands it over the `Carry` connection (The Socket). The end asked
    answers `{"Ran": {"ask", "ran"}}` a line for
    each `Ran` the run says, the last its `Exited` or `Failed`; a
    `Failed` for what its node refused names its machine first, as
    `"osprey refused the run: "` and the node's why. It sends
    at most eight pieces of output ahead of `{"Taken": {"ask"}}`, which
    the asking end sends as its asker takes each, so a run writing
    faster than its asker reads waits rather than filling the link.
    `{"Unrun": {"ask"}}` says the asker let go, and the run is stopped;
    a link that drops stops every run it carried. A run that says
    `"fed"` (The Socket, `mycelium run --input`) is asked only of an
    end saying `feeds`, and its asker's input follows it over the
    link: the end asked says `{"FeedTaken": {"ask"}}` once its node
    answered the run as running and again as each piece is written
    to that node, and the asking end says
    `{"Feed": {"ask", "feed"}}`, `feed` a `{"Piece": base64}` or
    `"End"` as at the socket, only against that word: one piece for
    each, the first too. So where the end asked says that word only
    as its node takes a piece, a run the far node refused was sent
    none of its input, one piece at most is on its way, and the end
    asked waits on its node for none; a word said sooner is paid as
    any other, since nothing tells the asking end which it is. A
    `Feed` said with no `FeedTaken`
    before it stops the run, its asker told why. A `FeedTaken` said
    again is paid as a `fed` written again is (The Socket, `Carry`):
    nothing more while the asking end waits on its asker for the
    piece the first is owed, and the next piece once that one went.
    An end of this build counts one piece owed however often it said
    the word, so the piece a second word is paid reaches it out of
    turn and stops the run, in words that say a piece was sent before
    the end that runs it said it takes one.
    The asking end waits 180 seconds (`SILENT_AFTER`, the time a
    link may be silent) for each `FeedTaken`, the first from when it
    asks the run and each after from the piece it said, on a link
    that stands; then it stops the run with an `Unrun`,
    and the run's asker reads as its end which machine's end said no
    word, for how long, and whether a piece went before, so whether
    the run may have acted on one. The run's end or the link's ends
    the wait sooner, and
    a link that drops hangs up on the far node with no end said, so
    the command there is stopped having read none. A run a worker
    machine beside the end asked asks is refused where it is fed, before
    anything starts. A run that says `"fed"` and comes with no input
    to feed it, and one that doesn't say it and comes with input, is
    asked of no end: where it is asked it is answered that nothing
    was asked of the machine and nothing started, and who to tell,
    since only the asking node's own code can make either. The log
    there says so once for each machine and each of the two while
    its process runs, the machine by the first 64 bytes of its name,
    of sixteen machines for each at most; the seventeenth is said by
    one line that runs asked of more machines were refused so, and
    those after it by none. One asked of a machine over a link that
    machine dialled is fed as any other: the asking machine's node hands
    its input to that link's process beside it a piece at a time
    (The Socket, `Carry`), which says each as above. Where a run's
    `Failed` opens with the other machine's name and says its node
    knows no such request, as a node older than its link's end
    answers, the asking node keeps it for ten minutes, or until a
    link it keeps to that machine says another hello in the words
    its own build reads, and meanwhile answers each run asked for
    that machine itself, sending none. One answering so again once
    that wait ends is kept ten minutes more. The asking node's log
    says so as it first keeps a machine so, and not again while
    the machine answers so within ten minutes of each wait's end.
16. `{"Carry": {"ask", "quest", "to", "checked", "asked"?}}`: carry
    `quest`'s sessions off the other end's machine to machine `to`,
    for the
    person, answered by `Started` with `Carried`. `checked` says this
    end's node saw the person's own login ask, and is left out when
    false. The other end takes it only if its membership proved which
    machine asked and `checked` is true, then runs the carry's steps
    against its own node's socket, as `mycelium carry` does; otherwise
    it refuses, saying why. An end whose machine declares itself a
    worker, or has yet to say what it declares, refuses one that
    names the asking machine as `to` where that is the machine kept
    as having made its own (`made-by`, A Shared Quest) and its hello
    doesn't say `homes`, before its node is asked anything: that
    machine's end starts nothing a worker asks but a gate, so each
    session would end on the made machine and start nowhere. No session
    is told, and the refusal says each runs on. An end that says `homes`
    hands its node the `Start` a worker asks where the start is
    word for word the arrival of a carry nobody ordered, from that
    worker, needing this machine by name and saying nothing more,
    and a `Carry` of its quest to this machine that this end sent
    that worker `checked`, within the hour, stands unanswered and
    listed the session that arrives, or the quest itself for its
    own trees: a carry's steps ask each start before the carry is
    answered. This machine's node says with such a carry, to its
    own end and never over the link, the sessions its record holds
    of the quest on that worker; the arrival of any other is
    refused, and one listed is let once, and again only under the
    name it was first asked by, which joins the first. The node
    keeps what the carry listed on disk too, beside the mark of
    the quest's handover as taken (`carry`, Daemon Interface),
    from just before it asks until the carry's answer reaches
    it, and on where the link dropped the ask unanswered; where
    it can't keep it for a machine its record holds as a worker,
    the carry isn't asked. A dropped ask, or one a run of the
    node before this one kept, gives a later ask no name it let.
    An end of a
    link made again after the ask holds no such `Carry`, and lets
    an arrival by what is kept, read last: the mark stands, an
    ask kept was made within the hour and no later than now and
    listed the session, and the newest such holds no other name
    for its arrival, nor a name a run of the node before this
    one kept, whose start may have begun with nothing left here
    to join it to. Each name let is kept there first, with each
    ask kept that lists the session, whichever let it; an
    arrival whose name can't be kept is refused, in words that
    name the file where it can't be read or written. So a session
    listed and not yet arrived can be asked by that worker for
    the rest of the hour after its link dropped, once. The
    quest's own trees are handed on under no mark as a session's
    carry. It
    sends a worker such a `Carry` only where a make of its own
    node's booked that worker's name, so its dial held the worker's
    hello to that name before the machine linked; of any other
    worker it asks none, answering its node that it would start
    nothing that came back, so no session is told. Nor does it
    send one where its node says, with the carry, that it would
    refuse a start in the agent fence as it stands. Nor does it
    send one to a machine its node made for the person, no worker
    by its way in, unless this machine has said it declares itself
    no worker: one that declares itself a worker would weigh what
    that machine asks as a worker's whenever it declares itself one
    too, so that arrival would be no carry's this end asked, and
    one that has yet to say is to be asked again in a moment. The
    start must be asked under a name of that
    worker's own, its machine's name, cut to 47 bytes, a dash and
    sixteen hex digits, as a node names each start it asks of
    another machine: this machine's node joins a start to one asked
    before under the same name. Such a dial
    proves no name as a key does, so the start is handed on
    unproven. Its mark as the person's carry goes on as the worker
    said it all the same, since this end's own ask listed the
    session: by reading the node, a machine that keeps no maker
    then notes the session's cell, and it arrives as the cell a
    file in that worker's handover names, unless a session there
    that has not ended goes by that name; the node's log says which
    cell each carried session stands as. One that
    declares no fence is handed on
    declaring the agent fence, so this machine's node starts it in
    that fence or not at all, since an agent on the made machine wrote
    the handover it reads. By reading the node, one that holds its
    fences runs the whole arrival within that fence's launcher, and
    one whose pi fences itself lays none, so there the arrival's
    steps before pi read the handover as the node's own account.
    That machine weighed the arrival as it declared it, before this end
    raised its fence, which is why the carry is sent only where
    this machine's node would start one in the agent fence as it
    stood; one that can't by the time an arrival comes refuses it,
    its session ended on that machine. A
    carry to this machine that another machine's end asks the
    worker is held by neither end: its arrivals are no carry's this
    end asked, and are weighed as any other start of that worker's.
    Every other start of a worker's stays refused
    as it was:
    an agent on a made machine starts nothing on the machine that made
    it, and this lets only what the person asked there. No time limits
    the answer, since a carry waits minutes for its sessions to end.
    Said with `asked`, `{"unit", "why"}`, it is no person's carry:
    a program on this end's machine asks it, by the unit it runs
    in, for the reason it gives, and `checked` is left out. The
    other end takes one only where its membership proved which
    machine asked by a key a hand pinned and its record names
    that machine as the one that made its own (`made-by`), or
    where the machine that asks is one beside its own that
    something held to its name before it said one: the key its
    link came in by, pinned by a hand or from a way its maker
    passed on, or its own node's dial of a machine a make booked
    under that name, at a place that is the name, or by a line of
    its SSH file that names it. A name the far end's hello alone
    chose is taken for none, since the node weighs the name
    against a file of root's (The Socket, `emptied_by`). Any
    other is refused ``HERE carries a session at a program's
    asking only for the machine that made it or one beside it
    held to its name, and reads OTHER as neither over this link:
    ask on one of those``. One
    said with `checked` too is refused whole, since no node both
    saw the person ask and asks for a program. It runs no step of
    such a carry: it hands its own node one `CarryAsked` (The
    Socket), naming this end's machine as `from`, and answers what
    that node answers, `Started` with `Carried` once the session is
    told, or why it wasn't. An end from before the word drops it,
    and so refuses the carry as one nobody saw the person ask.
    A node sends it only for a program on its own machine that asks
    a carry between two machines made for agents, or of a machine
    whose record names that node as its emptier (The Daemon Interface,
    `carry` said with `why`), once, with `checked` false. A dialled
    end of that node's own, started before this build, drops the
    word from what its node says to it and frames the carry with
    neither `asked` nor `checked`, which the other end refuses the
    same way.
    `asked` may say two words more, each handed to the other end's
    node as said: `stands`, the whole seconds from 1 to 3600 that
    the order stands through a refusal, and `withdrawn`, true where
    the program takes that order back, said with an empty `why`
    (The Socket, `"CarryAsked"`). An end from before this drops
    both. Its node then tells an order a refusal spends, and
    refuses a taking back as a carry that says no reason, with no
    session told.
    `asked` may say `starter` in place of those two,
    `{"cell", "held"}`: the cell that started a lane on the other
    end's machine and asks its carry, by its address, 1 to 255
    letters and digits, and the hold that lane stands in there, an
    id of 1 to 64. Said in any other shape, `null` among them, or
    with a key more, the frame is one this end can't read, which
    ends the link as the unread body of any known kind an ask may
    wait on does, and is never read as a program's carry, since
    the word says by whose word the carry is asked. An end takes such a
    carry as it takes that cell's end of the lane (`End`, frame
    18): over a link its key proved, or from a sibling machine a
    pinned key proved, and for no name alone. One said with
    `checked`, `stands` or `withdrawn` is refused before its node
    is asked anything, since a starter saw no person ask and orders
    nothing that stands. The end runs no step of the carry and
    hands its node no `CarryAsked`: it hands it one `CarryStart`
    (The Socket), naming this end's machine as `from`, and answers
    what that node answers. A node from before `CarryStart` answers
    that it knows no such request, so no lane is carried on its
    starter's word as though a program of the machine that made it
    had asked. A node sends it only for a session on its own
    machine that its book names the lane's starter (The Worker
    Socket, `CarryStarted`), and only to an end that said
    `carries_starts`: of one that didn't, the asker is told
    `OTHER's mycelium is too old to carry a lane for its starter`.
    A dialled end of that node's own from before the word is handed
    none either, and the asker is told that link is from before a
    lane's starter could ask its carry, and to ask again once it is
    made afresh.
17. `{"Carries": {"carries": [carry]}}`: the carries the sending end's
    node ordered or settled within the last day, newest first, after
    its Machine and again whenever they change, so the person sees each
    from every machine (see A Node Tells a Session to Carry Itself).
    Each holds
    `at`, `by`, `session`, `address`, `quest`, `from`, `to` and `why` as
    kept, `settle` once it settled, `left` saying whether its session's
    done file was written here since, and `refused` saying why once it
    wrote a refusal since. A machine another made says `timed` too of
    a carry its node carried on that has ended: what the carry took,
    as that node's timings keep it, in at most 768 bytes (Carrying a
    Quest, How Long Each Act Took).
    When a done file was written is the time it
    says, its `at`, where it names the session it is filed as and that
    time is no more than two seconds ahead of this machine's clock;
    one saying no such time, as an older harness writes it, was
    written when its file changed. A link, a pipe or a folder at a done
    file's name is no done file written. Those it asked another
    machine's node to make and kept a line of (see A Node Tells a
    Session to Carry Itself) are
    among them, each `left`, since that node answered that it carried.
    So is each it is asking another machine's node to make, from
    before the ask is sent until that node answers or the link to it
    ends, a day at most: `at` when it asked, `by` `person`, `quest`,
    `from`, `to` and
    `left` false, with no `session`, since which sessions go is that
    node's to answer. It is kept in neither of the node's carry files,
    so a node started again tells it no more, and an end that reads
    carries by their sessions passes it over.
    At
    most 200 cross at once, coming to at most 256 KiB as JSON; a sender
    with more sends its newest that fit, and an end told more refuses
    them and keeps what it held. They cross only where both hellos say
    `shows` and neither says `releases`, or says it to an end whose
    record of which machine made it names another, or over a link no
    key pinned to its name let in, which takes the
    word as unsaid (see A Shared Quest), and never to or from a worker,
    since quest ids and reasons aren't work. So a lent machine's link
    and a worker's carry none either way, and a frame sent otherwise is
    refused, but one way: where both hellos say `shows`, an end whose
    hello says `releases` and whose other end's doesn't tells that end,
    whose machine it made and may reach as a worker, of the
    carries that go to that machine from another than its own
    which its node asks of that other's still, and no more of
    one once that node answered or the ask ended. It tells of
    each only when it was ordered and by whom, its quest,
    the two machines and its reason: all that an arrival there is
    held to. It tells only where those differ from what it last
    told over that link, so it says nothing while none goes there
    and tells of none once those it told have gone; it looks as
    its node's carries change and each minute besides, since a
    change may go unseen, and carries it can't read it says in
    its log and tells as nothing new. The machine told
    keeps them with a `maker` field of true where that end is the
    one it keeps as having made it, the first whose hello said so
    over a link it dialled that a pinned key proved (see A Shared
    Quest), and each is an object
    whose `to` is its own name; one that names another machine is
    refused with all told beside it, and what it kept stays. What
    it kept of an end whose hello says `releases` it lets go as
    a link to it next opens, whichever end it keeps as having
    made it, since that end tells again at once of any that
    still go there; not so over a link no key pinned to that
    end's name let in, nor over one let in by a key pinned to it
    from a way passed on, which is the word of whichever machine
    passed the way on: the word of either is unsaid, and nothing
    such an end says or tells lets go or takes the place of what
    the end that made this machine told under that name, and no
    line says so;
    while no link to it stands, what it was
    told stays kept, and lets an arrival within its hour. Not so
    an end its record names another against: that one's word is
    taken as unsaid, so what it tells is kept as any machine's
    beside it is, with no `maker` field, by which nothing
    arrives. It tells as the end that made a machine does all the
    same, only as what it tells changes, so what was kept of it is
    let go as its link next opens too.
    And one way back: the machine told tells the end it keeps as
    having made it of the carries its own node tells of that left
    its machine, each whole as any is told, and only where they
    differ from what it last told over that link. After them it
    tells of those its node lays apart as owed that end past their
    day (Carrying a Quest), which it reads again at each keep of
    the link, all of them within what crosses at once, the oldest
    left out; and it keeps for its node each it told as left, the
    time its link was let in at and when it first told it over
    that link, by which the node reads a carry as heard. That end keeps
    them under the machine's name, in place of what it kept of it
    before, only where the link's way in is a worker's and its own
    node held the machine to that name before it said one: a make
    of its booked the name, or its own dial by a provider's program
    is at a place that is the name. So no hello chooses whose
    carries they are. Each is an object whose `from` is that
    machine's name; one that names another, or none, is refused
    with all told beside it, as more than cross at once are, and
    what it kept stays. It lets go of all told under a worker's
    name as a link to that worker next opens, since a machine it
    made tells again at once: what stands under the name of a
    worker, while its link does, is only what a made machine told
    over that link. By them its node gives a made machine a quest
    (see Carrying a Quest). What any other worker tells of carries is
    dropped, and a node from before this drops what a machine it
    made tells it, its log saying so once a telling. Each end
    sends only its own node's: one it was told it never passes on, and
    none is taken as an order. A carry told with a `maker` field,
    whatever it is set to, is refused with all told beside it, and
    what that end told before is let go: that mark is the receiving
    machine's own, for what the end that made it told, by which alone
    a sibling machine's arrival starts there (see what a worker is
    asked, below).
18. `{"End": {"ask", "held", "by"}}`: end the session held on the
    other end's machine as `held` for good, answered by `Started` with
    `Ended`. `by` is who this end's node judged asks: `"Person"` for the
    person's own login, `{"Session": address}` for the session asking,
    or `{"Starter": address}` for the cell this end's book of starts
    names as that start's starter, proved to be asking. The other end
    takes it only if its membership proved which machine asked, as for
    an update, and `by` is the person or the starter, since the session
    a hold runs asks its end where it is held; otherwise it refuses,
    saying why: a session's end is refused as `HERE ends a held session
    over a link for the person or the cell that started it, and ADDRESS
    is neither: tell that session to end its own`. A worker machine
    takes of a sibling machine a starter's
    end alone, by the proofs its whole start goes by (see what a worker
    is asked, below). A starter's end is sent only where both hellos say
    `ends_starts`, and the other end's node ends the hold only where its
    own book took that start as relayed from this end's machine, an
    agent's or, over a link its key proved, the person's, refusing one
    asked there or relayed over a link no key proved, as its log says.
    An end from before this may say
    `{"Orphaned": {"starter", "ender", "hypha", "tree"}}` for `by`:
    the orchestrator `ender` of the starter `starter`, once that
    starter has ended. No session answers to one above it, so no end
    sends that and no hello says it is taken. One a node from before
    this still asks its own link for, or one such an end sends, is
    refused whatever proved the link, and the node of the machine
    asked is told nothing:
    `<machine> carries no end of a start for the orchestrator of a
    starter that has ended: the person ends it, or the session
    itself, its starter while it stands, or a worker a provider
    lent, of the lane it sprouted`.
    An end taken ends the hold itself, as `"End"` on the socket does.
    No time limits the answer, since the session has ten seconds to
    save what it holds and what is killed past them two more to go.
19. `{"Lend": {"ask", "lend"}}`: answer a model call through the other
    end's lender, as a `"Lend"` request says it (Borrowing a Lend).
    The other end takes it only where this end is its worker, or a
    machine its node made, such as one made for the person, which its
    way in releases, each known by the link alone, and its node was
    started with `--lend`; otherwise it refuses 403, saying why. Its
    lender names the borrowing machine by the link's other end, never
    by what the lend says. A worker machine takes it as well from one
    beside it that a pinned key or a line of its SSH file proved, and
    lends it of what it was handed alone (A Worker Machine Lends One
    Beside It). It answers
    `{"Lent": {"ask", "lent"}}` a line for each `Lent`, the last its
    `"Done"` or `"Refused"`, at most four ahead of `{"Taken": {"ask"}}`,
    which the asking end sends as its asker takes each, as for a run.
    `{"Unlend": {"ask"}}` says the asker let go, and the lend is let
    go; a link that drops lets go every lend it carried, and the
    asking end hears nothing more of them, which it judges itself.
20. `{"Hands": {"lend", "key", "feeds"}}`: lend the other end's
    sessions from this, in place of all handed before (Borrowing a
    Lend), and feed it the tokens it carries (Tokens Fed Beside a
    Lend). An end
    whose node lends to the other end, its file naming a budget it
    `hands` that machine, sends it to an end saying `hands`, as the
    link comes up and every ten minutes after. The other end hands its
    node the last it was handed alone, and again each time it reaches
    its node anew: as `{"Hands": {"from", "hands"}}` from the node's
    own process, `from` the link's other end, for a link its node
    keeps, or as `{"hands"}` over the `Carry` connection, for one the
    other machine dialled. A worker's end drops one, since only its
    maker hands.
21. `{"Take": {"ask", "from", "kind", "path", "passed"?, "to"?,
    "onward"?, "to_all"?}}`: take the
    signed build at the store path `path` on the other end's machine,
    `kind` `mycelium`, `harness` or `pi`, as
    a `"Take"` request says it, answered by
    `Started`, its reply `{"Taken": taken}`. `from` is the machine whose
    node was asked it by its own client, or which passes on a build it
    proved, which the asking end says as its own. `to`, a list of
    machines' names, is the take's own word of the worker machines its
    build goes onward to once proved (The Socket), and is never sent
    with `onward` beside it, so an end from before they were named,
    which passes over `to`, reads a take of the one machine. `onward`
    with `to_all`, each sent only as `true`, says every one; `onward`
    alone is what an end from before they were named sends. The end that
    hears any of them hands it to its node as it was said, and one older
    than a word passes over it. The other
    end takes it
    only if something proved which machine asked and `from` is that
    machine; then it hands it to its own node's socket. A pinned link
    key proves it. Between two machines, each declaring itself a worker
    and neither the other's maker nor its worker by its way in, this
    node's own dial of a line of its SSH file proves it too, for the
    machine that line's far end first said it is: of the two only one
    dials, and the one that dialled is passed a build over the line it
    dialled, which proves a place and no name, where the key its link
    came in by proved to the one it dialled which machine it is: an end
    passes a build on only to an end something proved. A line proves
    less than a
    key, and the end it proves gains this much: it has the machine that
    takes fetch a path its nix's caches serve before nix is asked who
    signed it, one take at a time, which a take from that one's maker
    waits behind; and a build the taking machine's own key signed, no
    older than its floor, goes on trial there, which holds off every
    other
    take until the trial ends. Nothing that key didn't sign runs. A
    sibling proved either
    way is taken a build of `mycelium` alone, which the node holds to
    its own key and floor whoever asked, and only where the take says
    `passed`, which a node says, as `true`, of a build its own health
    proved as it passes it on and of no other take, or where the take
    names this machine among those it goes onward to (`to`), as one a
    process asked at the other's socket does (below). Any other
    is refused,
    `HERE takes a build of mycelium from OTHER, a room beside it, only
    where OTHER's node says it proved the build and passes it on, or
    where the take names HERE among the rooms it goes onward to, and
    this take does neither: one asked at OTHER's socket of every room,
    or of rooms HERE isn't among, is none, and a node older than both
    words says neither`. One handed on that only names the machine is
    said so in the end's log, `take: OTHER asked it at its own socket
    and named HERE: no room is said to have proved the build, and HERE
    takes it as one passed on, which its mark holds`, and that machine's
    node is told of either that a sibling machine asks, so the mark that
    keeps it on the build it runs holds both. A take that names the
    machine is told so from any other end too, the machine that made it
    alone left out, since a take is heard ahead of the facts said before
    it and the machine may hold its asker as no sibling yet:
    `take: OTHER asked it and named HERE, and HERE doesn't hold OTHER
    as a room beside it: its node is told the take is one passed on,
    which a stay mark laid on HERE holds, as of every end but the
    machine HERE reads as having made it`. So is a take that says
    `passed`, as one passed to every worker machine does and names none:
    `take: OTHER asked it and said its node passes it on, and HERE
    doesn't hold OTHER as a room beside it: its node is told the take is
    one passed on, which a stay mark laid on HERE holds, as of every end
    but the machine HERE reads as having made it`. The machine that
    made this one is the end it reads as such at each take, by the
    record its node reads before it lays or lifts its mark at that
    machine's word: a key a hand pinned proved the end, it said in
    its hello that its way in releases this machine, this machine's
    record of which machine made it
    (`made-by`, A Shared Quest) names that end, and the record bears
    no mark of having been kept on an end's first word
    (`said-made-by`); a record a build older than the mark kept on a
    first word bears none, and reads as laid here too. An end that
    said the word and isn't read so has its take weighed as where it
    never said it, from the first judgement of the take on and for
    the take alone: where this machine declares itself a worker, one
    that declares itself a worker is a sibling machine of this one,
    refused a take that says neither word and a harness and held where
    its take says either, and one yet to say what it declares is refused
    until it does, as a worker's take is while this machine's own
    node has yet to say what it declares; any other is held where
    its take says either. Which frame is judged next still goes by
    the word as said, so such a take may be judged ahead of what the
    end said it declares just before it and be refused until it says
    so, where an end that never said the word has its take wait
    behind that; asked again it is weighed by what the end declared.
    An end whose word was read as unsaid as the link opened, the
    record naming another then (A Shared Quest), stays so weighed
    until the link opens again, whatever the record reads by then;
    and the end ends that link itself once the record names the
    other end and bears no mark, at its next keep: a minute at most,
    but where an act of its share runs longer, behind which a link
    keeps nothing. So a mend is read
    with nothing else dropping the link: `HERE's record of which
    machine made it named another as this link opened, and has come
    to name OTHER with no mark that it was kept on a first word: this
    link ends, for the next to be weighed by it`.
    The end's log says why once, and again whenever the reason
    changes over a link, which a record that comes to name a second
    wrong machine doesn't, the reason naming none: `take:
    OTHER says its way in releases HERE, and HERE doesn't read for
    itself that OTHER made it: WHY; its take is weighed as where it
    never said so, by what the two declare, and held where it says it
    is passed on or names HERE`. WHY is that HERE shares nothing and
    so keeps no record, that the record or its mark couldn't be read,
    that the record names none or names another machine, never
    which, that it was kept on an end's first word, or that it named
    another as the link opened. Where
    it names another or was kept on a first word WHY ends with what
    mends it: a hand that knows its maker writes that machine's name
    to `made-by` in HERE's state where it isn't the name there, and
    then removes the mark `said-made-by` beside it, with the node
    stopped.
    Each refusal of a take so weighed is answered with one sentence
    after why it was refused, the end's own and its node's of a take
    the end told it is one passed on for this alone, as a stay mark's
    hold is: `OTHER says its way in releases HERE, which HERE doesn't
    read for itself, as OTHER's own log says why behind this link's
    name: where HERE's record of which machine made it is wrong, a
    hand that knows its maker writes that machine's name to `made-by`
    in HERE's state where it isn't the name there, and then removes
    the mark `said-made-by` beside it, with its node stopped; a
    record that named another as this link opened is read anew once
    the link opens again, and the link ends for that at its next keep
    after the mend, a minute at most where no act of its share runs
    longer`. So the machine that did make this one reads
    there what to mend and in which order: an end reads the mark at
    each take, so the name is written first, and a name another end
    said first never stands unmarked. The answer names the two
    machines and nothing the record holds. WHY is said by the end
    that was dialled, each line of which the end that dialled says
    on in its own log behind the link's name, and an end so weighed
    always dialled: so OTHER's own log holds why and HERE's log
    holds no such line. WHY says that the record names another
    machine and never which, and neither does what HERE's share
    says as such a link opens, so that neither reads as telling
    an end what to say next. Nor does a way passed on under that
    name, let go with no line of its own (`Ways`, below), nor
    why a told carry lets no arrival, which says `the end that
    made HERE`, nor whose word let one, which says `the end that
    made this machine`, or `the machine that made this one` of a
    session's own, and none a name. The name isn't kept
    from that end
    by this wherever HERE's node says it: one that reads its maker
    for itself, from a record laid as the machine was made on a
    machine that declares itself a worker, says the name as
    `made_by` of its machine to every end that takes facts, an
    end weighed against the record too, so that a machine the same
    maker made can tell a sibling. Where it reads none so,
    the record kept on an end's first word, the machine declaring
    no worker, or its machine only measured while its node is slow
    to answer, no `made_by` is said, and a hand reads the name in
    `made-by` on that machine. Those lines are the dialled end's own,
    so a machine of a build before they named none still says which
    machine to an end that dials it. A
    sibling's `harness` is
    refused, as no worker machine passes one on, and a sibling nothing
    proved is refused every take and told which proof it lacked. Each
    take an end refuses a sibling is said with why in the log of the
    node that dialled their link: the refusing machine's own where it
    dialled, and the asking machine's where that one did, since the end
    a machine dialled says its lines to that machine's dial, which says
    them on in its own log. `passed` proves
    nobody: a sibling, which a key or a line's dial proved, is handed
    on for only with it or this machine's name, of the machine that made
    this one it changes nothing, and of any other end a key proved it
    only has the node told the take is passed on, as above; an
    end older than the word passes over it, and takes a keyed sibling's
    take whether or not it is said. That a sibling is a worker machine
    is its own word, so this narrows what a worker machine's node asks
    and nothing a holder of its key may: an end a key proved that
    declares itself no worker is handed on for either kind, as any
    lasting machine a key proves is, and a
    lasting machine takes nothing over a line it dialled. Any other
    worker is refused as before. No end hands a take on, and `from` is
    there so that one written to later, keeping the first asker's name,
    is refused: what
    proves the asker is never its word. It is sent only to an end saying
    `takes`, by either end of a link: the dialled end, whose link runs
    outside its node, sends one its node
    hands it on the `Carry` connection,
    where it said `takes` as it connected (The Socket), so of two worker
    machines each passes a build to the other. No time limits the
    answer, since a fetch takes minutes. A machine that takes mycelium
    restarts its node, which may end the link before the answer crosses;
    where the other end asked its node and the node went before
    answering, it answers for it that the machine restarts. An end kept
    in the node that restarts goes with it, and the asker of a take
    whose link dropped before its answer hears that no answer came and
    not a refusal (The Socket), as the asker of a carry does (frame 16).
22. `{"Hypha": {"ask", "quest", "document", "by", "held", "below",
    "session"}}`: answer the quest
    `quest` the other end's node holds: its record, and its document
    `document` where one is named, as a `"Hypha"` request says it
    ([One Document of a Quest](the-socket/hyphae.md#one-document-of-a-quest)), answered by
    `Started`, its reply `{"Hypha": {"record", "document"}}`. A quest
    is pulled when asked and never pushed. `by` is who asked the
    asking end's node, in its words, which the answering end's log
    says and nothing weighs; the answering end hands it to its node
    with the asking machine's name, for the node's own log
    ([One Document of a Quest](the-socket/hyphae.md#one-document-of-a-quest)).
    `held`, `below` and `session` say where the session that asked
    runs on the asking end's machine. `held` and `below` are that
    machine's node's own reading and never a word the session says:
    the hold its process runs in, and the hold that one grew below.
    `session` is the id of the one session the node lists as held
    there, of `below` where that is said and else of `held`: the
    node proved the hold that session is listed in, and the id is
    the session's own word, which no node proves. A `session` said
    with no `held` runs in no hold there, as a conversation a pi
    host runs does, and its node proved it is the one that asks:
    by its own pi's process, or by the spawner its pi host said
    for it, and never by the id the asker names or by the nearest
    session that claims it. Each is left out
    where the node says none, and no worker's node says `below` yet:
    the answering end reads it where one is said. An
    end from before them sends none and drops any it is sent, so
    each end reads the other as it did before them, and the
    answering end weighs them only as said below.
    `quest` is a quest's whole id or its tag, the six letters or
    digits that id ends in, which is all a session may know of a
    quest another machine keeps. Every mark a reach is judged by is
    kept under the whole id, so the answering end first asks its
    node which quest a tag names, for a record alone that never
    crosses, and judges and answers by the id that record says as
    it would had the ask named it: the record answered says the
    whole id, and the asking end's node takes only one whose id
    ends in the tag it asked by. A tag its node answers no one
    quest by is judged as an id held nowhere there. A session read
    as here, below, is told that machine has none of it to give, in
    the words its own node asks the machines beside it by; where
    the node said more than one quest it holds ends in the tag, or
    said to `ask again`, that session is told so in the node's
    words; and any other end is refused as for a quest it doesn't
    reach, the same whatever is held there. A view's word is
    answered unjudged, so the node finds its quest by the tag
    itself. An end from before a tag refuses one as an id shaped as
    no quest's, and its node holds none by one, so no hello says
    it. Known wrong: two machines may each hold a different quest
    whose id ends in one tag, and a node that asks several takes
    the first that answers.
    The id of a document, as a plan's, is a word of the same kind:
    the answering end asks its node which hypha's record names a
    document by it, judges and answers by that hypha's id, and the
    asking end's node takes only a record that names the document.
    An end or a node from before this refuses one as an id shaped
    as no hypha's.
    Where `document` is a view's word, `open`, the answer is the
    quest's open view ([A Quest's Open View](the-socket/hyphae.md#a-quests-open-view)),
    which the other end answers of any quest its node holds, asking
    no mark of what this end reaches: one a person stopped sharing
    is answered as a view as one never shared is, and a quest is
    kept from a view by keeping its documents home. An end asks a
    view only of one that said `views`, refusing the ask itself as
    `<machine>'s mycelium is too old to answer a hypha's view`, and
    answers one only to an end that said `views`, refusing any other
    as `<machine>'s link is too old to read a hypha's view`.
    Where `document` is `cell` or `cells`, `quest` names no quest
    but a cell, by its id or an address, or a machine, and the
    answer is how those cells stand ([A Cell's Open
    View](the-socket/hyphae.md#a-cells-open-view)), beside a null record. It is asked
    and answered between ends that said `views` as a quest's view
    is, with no mark asked; and it is answered only to this
    machine's worker or a machine its node made, never to a machine
    beside it, refused as `<here> says how cells stand to its own
    workers and the machines it made, never to a machine beside it,
    as <machine> is`. Only a cell's view beside no record crosses
    for either word, and one past what a link writes in one line
    is refused as `the view of cells is past what a link answers in
    one line`.
    The other end answers where this end is its worker, or a
    machine its node made which its way in releases, as for a lend.
    A machine that declares itself a worker refuses it, as it does
    whatever else is asked, of an end that didn't make it and has
    yet to say what its machine declares.
    Where both machines declare themselves workers and neither made
    the other, as two worker machines that link each other, the other
    end answers this one as a machine beside it. An ask that names
    a hold is read as a worker's is, by the answering machine's own
    book of starts, as said below. First, and where the ask names
    none, this end is answered for a quest the other end
    shares still in its own right which the machine that made it
    said this end was given, or reaches without being given it
    ([A Shared Quest](a-shared-quest.md#a-shared-quest), `given` and `reaches`), by
    that record on its own disk and never by this end's word. Which
    of those machines its maker said write a quest, `writes` beside
    `given` and `reaches` in the same `Shares`, bears on no answer
    here: two workers go by it as they share a quest's record. That
    covers a quest it holds still which its maker serves it no
    longer and said this end was given. An
    end named only as one that reaches the quest is answered none
    whose copy there keeps its documents home, as the machine that
    made both answers none such to an end that only reaches it. The
    record is read
    under this end's name, so the name must be more than its
    hello's: its link came in by a key pinned to it, or the
    answering machine dialled it by a line of its SSH file, which
    on a made machine its maker told it. Between two such machines the
    name that sorts first dials, so the key alone left that one
    answering the other none. Such a dial proves a place and no name:
    the record is
    read under the name that line's far end first said, which the
    line is held to after. So such a machine takes each machine its
    SSH file names at its own word for its name: a sibling that says
    another's name there is answered the quests their maker said
    that other was given and this machine holds, and a hold it
    names is weighed as that other's. A link neither
    proved is refused, and says so.
    The asking end holds itself to the same proof. Where its
    machine declares itself a worker, it sends this frame only over
    a link that came in by the other machine's key or that its node
    dialled by a line of its SSH file, the machine that made it
    included: that an end made this machine is that end's own word
    wherever no record names a maker, so it lets no ask through.
    Over any other link its own node is answered with nothing sent,
    `<machine> is a worker, and neither a key nor a line of
    <machine>'s SSH file proves this link is <other>'s, so no quest
    is asked of it`. Until its node has said whether it is a
    worker the refusal opens
    `<machine> has yet to say whether it is a worker, and` in place
    of its first words, and ends `yet; ask again`. Where its
    machine is held by its reach, its node having given no answer
    of the networks it guards, the refusal opens
    `<machine> is held by its reach until its node says what
    networks it guards, and where none comes ask whoever started
    that node; its end asks that node at each keep of the link,
    and` in place of those first words, and ends the same: in it
    who to ask stands first, since a node says no more than 200
    letters of why a machine answered nothing.
    The node knows each by its last words
    ([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)), so none is
    reworded without it. So a worker whose maker's link came in by
    no key reads no quest from that maker, and a lasting machine
    asks as it did. What an end answers is read as its machine's
    copy under the name it says, and a worker machine asks worker
    machines no record names. An end started by a build older than this
    holds none of it until it ends, which a newer build's install brings
    about within a minute or so where the end can say what it runs. And
    an end holds whether its machine is a worker as its node last
    said it, each keep at the latest: one whose machine's
    declaration couldn't be read, or wasn't yet written, as it was
    said sends as a lasting machine's until the next.
    Nothing under or above such a quest is reached through
    it, a record the answering machine can't look at, or last kept
    with a fault, is no yes, and any other quest asked with no hold
    named is refused in one
    line, the same whether it is held there or not. Until the
    answering machine's own node has said what it declares, it
    refuses a machine beside it as one to `ask again`, as it does
    one a ways line's place alone reached, in the one refusal said
    above to end so. One held by its reach, its node having given
    no answer of the networks it guards, refuses a machine beside
    it for as long as it is held, in words of its own that say
    whose answer is waited on and who to ask, and end `ask again`
    too. So a worker
    machine reads a quest it was given, and one under a quest it
    was given, from a sibling machine that holds it while the machine
    that made them both can't be reached; and a session there whose
    node says the hold it runs in reads any quest that sibling's
    node holds that doesn't keep its documents home.
    Any other end whose link the answering machine proves, by a key
    pinned to that end's name or by its own dial of a line of its
    SSH file, is answered too where its ask names a hold, or a
    session that runs in none: the
    machine that made the answering one, a lasting machine a worker
    links, and any machine a lasting one links. Only machines of one
    realm link, and the realm bounds a read. The answering machine
    gave such an end nothing and keeps nobody's word of what it was
    given, so it asks no mark: its own book of starts is asked of
    the hold, or of the session where the ask names no hold, as
    for a worker's session, and a hold that book
    started strict and a quest that keeps its documents home are
    refused in the words a worker's session is told. Nothing but
    the quest's own README shows such an end that the quest is the
    realm's, so one whose README names no realm, more than one, or
    another than the answering machine records as its own is read
    as keeping its documents home, and is refused in those words;
    the log says which it may be. A machine that records no realm
    reads no quest to such an end. No record is
    read under the end's name, so nothing rests on the name it said
    but what the log calls it: the answer goes back over the link
    that asked, to the place the key or the line holds it to. That
    the end made this machine is its own word, and is weighed for
    nothing here. An id shaped as no quest's is refused `<here>
    answers <machine> no hypha by an id shaped as none's. Ask by a
    hypha's id`, and a hold the answering node gave no word of
    `<here> answers <machine> a hypha by its own book of starts
    alone, and its node gave no word of the hold the ask names`,
    which ends on no way, there being none the asker can take. An
    ask of such an end that names neither a hold nor a session is
    of no session, and
    with any ask of an end nothing proved that is no worker machine
    beside is refused `<here> answers <machine> a hypha only over a
    link it proves, for a session the ask names: ask from a session
    its node holds`. Each is under 240 letters with the longest
    names two machines bear. Known wrongs: the words a refusal
    says of a hold are said of a session that runs in none too;
    the book says yes of a
    hold it holds no start of, so a strict session is kept out by
    its own node, which names no hold it holds strict, and by this
    book only for a hold this machine began; and a quest whose
    README was written before READMEs named a realm is read to no
    such end until its README names one.
    A worker, or a machine made, is answered only for a quest it
    reaches by the answering
    machine's own marks, never by the id it asks with alone: a quest
    it was given that is shared still in its own right, and one under
    such a quest that no worker began, as the READMEs there name each
    one's parent. A quest a person stopped sharing is answered
    nothing, whatever mark stands and whatever is shared under it,
    and nor is what hangs under it; one shared for its README alone,
    as the quest above another, is none shared in its own right. The
    walk up from a quest reads no README the answering machine knows
    may be a worker's word: none of a quest this end was given, none
    of a quest any worker began, and none its quest's ledger says a
    worker wrote, so a quest under this end's that another worker
    writes is answered until that worker writes its README, and not
    after. A mark of a quest a worker began that the answering
    machine can't look at is read as a mark, so nothing is answered
    through a quest it can't say no worker began, and its log says
    which and why. Nothing above a quest is answered yet: a parent is a
    README's word, the store keeps no lasting record of whose word a
    README is, and a worker that once wrote one could name any quest
    above it. What a ledger says a worker wrote ends with the ledger,
    and a quest a worker began through another machine carries no
    mark, so such a README is read as the person's: where it names
    this end's quest above its own, its quest and what hangs under
    that are answered, and nothing more. The quests above come back
    once the store keeps that record.
    A quest that keeps its documents home
    ([One Document of a Quest](the-socket/hyphae.md#one-document-of-a-quest)) is answered
    only where it was itself given to this end and is shared still:
    its record names its documents, and the share already sends that
    end the record. Reached only as under another, it is a quest this
    end doesn't reach, its record and a document alike, and nor is
    anything reached through it: a quest answered under it would say,
    by the parent it names, that the quest between is kept home. The
    answering end reads the mark itself, in the README its own
    machine holds and as its node reads it, before its node is
    asked, so the rule holds whatever its node was built to say, and
    a README it can't read keeps its quest's documents home. The
    mark is read as the ask is answered: a README marked after that
    read and before the node's answer, which may be 25 seconds on,
    is not caught for that one ask, whose record crosses. And the
    mark is a README's word as a parent is: where a worker's README
    is read as the person's, as above, one that worker wrote without
    the mark has its quest answered. A mark the README here holds is
    one no worker's README takes off, though
    ([A Shared Quest](a-shared-quest.md#a-shared-quest)).
    A worker, a machine made or a machine beside the answering one,
    whose ask names a hold, or a session that runs in none, is
    answered
    a quest its machine doesn't reach so, where the answering
    machine would read that quest to the same session at home: its
    own book of starts started the hold, or brought in or back the
    session the ask names, and no such line of the book began
    strict. The answering end asks its own node, once
    and of nothing else (`ReadsAsHere`, The Socket): of the hold
    `below` names where that is said and else of `held`, on the
    asking machine, with `session` where one is said. An ask that
    names a session and no hold is one its node put for a session
    it proved asks and that runs in no hold there, as a
    conversation a pi host runs does: the node is asked of the
    session alone, on a line that bears no `held`, and its book
    judges it by the starts that brought that session in or back.
    A node from before that line refuses it, which this end reads
    as no word, and an end from before reads such an ask as one
    that names no hold: each answers by what the asking machine
    was given alone, or refuses an end proved alone as above. It
    asks only
    over a link whose far end's name was proved ahead of its hello
    as a fence it says is (`Senses`, below): a program of this machine's
    that releases it dialled the name a make booked, or a place
    that is the name, or its way said the name before. Any other
    end's words of a hold are taken for nothing: it is answered by
    what its machine was given alone, and the log says why on the
    line of each quest it is refused so. A machine beside the
    answering one is answered nothing until a key or a line of the
    SSH file proves its name, as above, so its word of a hold is
    weighed over any link it is answered by. A yes is
    answered any quest that machine holds, as its node answers it,
    but one that keeps its documents home and one that machine
    holds no README of that it can read. Each is refused in one
    line, the same for both, which names no share since none would
    mend it: ``<here>'s node answers <machine> no document of <id>:
    it holds none of it, or the hypha keeps its documents home. Its
    open view is answered to any cell: `mycelium hyphae show <id>
    --open` ``. By its words from `it holds` to `home` a worker
    machine's node knows the answering machine has none to give,
    and asks the machines beside it
    ([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)),
    so they aren't reworded without that end's read. A quest that
    machine holds no folder of is judged by the README its node
    kept of it, where the node kept a copy read from a machine it
    hung from (`kept-of`, The Worker Socket): the node answers the
    end of what it kept, and a quest any kept README of it marks to
    keep its documents home is refused in that line. An end proved
    alone is read such a copy only where each kept README of it
    names that machine's realm. The log says
    which on that quest's line, and of
    an ask that names no hold and no session that it named none.
    A no is refused
    in one line, the same whether
    that machine holds the quest or not: ``<here> reads a quest to
    a session of <machine>'s as it would to the same session here,
    by the fence <here>'s own book of starts wrote for its hold,
    and no hold of <machine>'s in that book reads so: <reason>. A
    quest's open view is answered to any cell: `mycelium hyphae
    show <id> --open` ``. `<reason>` is the node's, `that hold
    was started strict`. A hold that book holds no start of reads
    as here: a session started by hand there, a lane grown below
    one, and a session another worker carried there, none of which
    that book can tell apart, unless the ask names a session a
    strict start of the book brought in or back.
    The line is the same where a mark of the quest couldn't be read
    on the way, which the log says in its place. `<id>` is the quest
    as it was asked for: an id not shaped as a quest's is refused
    as any quest this end doesn't reach, its node asked nothing. A
    node from before the ask, which refuses it, one that says a
    word the end doesn't know and one that answers another ask are
    each no yes: the ask is refused as any quest this end doesn't
    reach, the log says on that quest's line what the node said in
    place of a yes, and nothing is asked again. A
    node that gives no answer, as one that isn't there or hangs up,
    is said so as it is of the quest's own ask, `<here>'s node gave
    no answer for the quest; ask again`, and the log says which ask
    it left. No book of the answering machine's started a session
    on a machine beside it, so a hold there reads as here unless
    the ask names a session a strict start of that book brought in
    or back. The asking machine's own node keeps its strict holds:
    it refuses a session in one before any machine is asked
    ([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)).
    Any other quest, asked with no hold named or with one no word
    stood for, is refused in one line that
    names no quest, the same for one held and one not, and says to
    ask for a share of it, and the answering machine's node never
    hears of it. Within one realm the bound on a read is the realm
    and not what a machine was given, and an ask that names a hold
    is read by it. One that names none proves no session, so it
    stays bounded by what its machine was given.
    What its node refuses is answered in the node's words; a node
    that gives no answer, or none in time, is said so in words that
    tell nothing of where it is. The answering end's log says, of
    each ask it judges, which end asked for which quest, for whom and
    how it went, never a document's name or what was answered: a
    quest by its id only where that is shaped as one, `by` as one
    line of at most 64 letters, the same line once a minute, and no
    more than 30 lines a minute a link of the asks its node heard and
    10 of those refused before it, the rest counted and the count
    said with the next line of its kind, or as the link ends. An ask
    refused for who asks before it is judged, as that of an end yet
    to declare is, is answered and not said.
    An answer is one line, sent straight: it waits behind no share
    and no pace holds it. So an end answers two at a time a link,
    each from its ask until its line is written, and refuses a third
    as one to ask again rather than keep it waiting; two such lines
    may cross at the wire's speed whatever the pace says. No reply is
    written past 320 KiB, the frame's own few words over that: a
    document whose reply would be longer is answered
    `{"Kept": "Long"}` with its record, and a record past it alone
    is refused. The answering end waits 25 seconds on its node, and
    an ask the node holds past that keeps its turn until the node
    lets go.
    An end asks it for its own node, and only of an end saying
    `hyphae`: one too old to know that word is never sent the frame,
    and the node's asker is told that machine's mycelium is too old
    to answer a quest asked of it. The asking end waits 90 seconds
    for the answer, from when its node asks: the 25 the answering
    end gives its node, and twice the crossing of the two longest
    lines that end may hold to write, some 13 seconds each over a
    slow link, since it hears no ask while it writes one and so may
    write two before it hears an ask and two before that ask's
    answer has crossed. Then it tells its asker the machine didn't
    answer, and an answer that crosses later is dropped; an ask kept
    behind a start or a carry this end still sends waits on the same
    90 seconds. It takes a refusal, or an answer whose record is the
    quest asked, with a document where one was asked and only there,
    and tells its asker of any other that it is another quest or
    document than was asked, or that no quest is answered so. How
    long the answer is, the answering end bounds, and the asking end
    takes it as bounded. The ask needs no file to be there, so it
    goes ahead of the shares this end has yet to send, as a steer
    does.
23. `{"Ways": {"ways": [{"way", "at"}]}}`: the ways the sending end's
    machine holds, as its node keeps them (Discovery, below): each
    `way` the one line of a machine's way and `at` when that machine
    said it, the sender's own first. An end sends it only to one
    saying `ways`, and only where one of the two machines made the
    other, or both declare themselves workers, as two worker machines
    that link each other do; one heard over any other link is let go,
    which the log says once a link. An end made the other's machine
    where its own way in releases it, and the other's made this one
    where it is the machine `made-by` keeps (A Shared Quest), the first
    that said so and no other; a machine whose node shares nothing keeps
    no such record, and takes none for its maker. Any end can say that
    word, and a machine nobody made keeps the first that does, so a
    maker's ways cross only where the machine it made declares itself a
    worker, as every machine made does: a frame heard while that
    machine's node has yet to say what it declares waits for its
    word, which the log says as the first waits, and is let go where
    it declares none. What waits is each machine's way as last said,
    the other end's own first, 256 machines' at most, the longest
    waiting of the others let go past that; one that is no way, or
    is longer than a way's file is read within, is let go as it is
    said, which the log says. Nor does it cross a
    link the other machine dialled by a key pinned to no
    machine, where the far end is whichever machine its hello says.
    An end sees at each look whether the folder of ways changed, and
    every hour whether or not it did, and says each way it holds that
    it hasn't said over this link, or that its machine said an hour or
    more after what was said; never one naming the other end's
    machine, nor one it heard from it. To a machine it made it says
    only a way held as heard from the way's own machine, its own
    among them: that machine keeps what its maker says as the
    maker's word (below), and a way another end passed on to the
    maker is that end's word and no more, so the maker says it on
    to none it made. It is answered by nothing, and
    goes ahead of the shares this end has yet to send.

    The end that hears one keeps each way by these rules, in the
    order said, the first 256 of a frame. A way naming this machine
    is let go: its own is the one its node is told. A way naming the
    other end's machine is that machine's own word where something
    held the far end to its name before it said one: the key its
    link came in by, pinned to that name by a hand or from a way
    the machine that made this one passed on, or this node's own
    dial of a machine a make of its booked under that name, at a
    place that is the name, or by a line of its SSH file that the
    file names as the far end says itself (Discovery). It then
    replaces what is held for it, and is kept as heard from it
    now. Over any other link the name is the far end's hello's
    and no more, the first said over a line its file names
    nothing for or a program's way, or one a sibling's word
    pinned a key to. Its word of that name's way then writes no
    record
    anew and changes no way held: it is kept, as heard from that
    machine now, only where the very way is already held as heard
    from that machine or from the machine `made-by` keeps by a
    record laid as this machine was made, so no
    two machines that keep each other by their own word lapse
    for their maker's silence. It is let go, which the log says,
    where none is held for the name, where another way is, and
    where the very way is held as heard from any other end. A
    maker kept on an end's own first word (the mark
    `said-made-by`), or whose mark can't be looked for, is such
    another end: a way heard from it stands as it said it and
    lapses as any way heard does. The log says which maker's
    word such a way is kept as, and names neither the machine
    the record holds nor its mark: the end let go may read it.
    A way
    kept as heard from its own machine is one its maker says on to
    every machine it made, so no end takes that standing by being
    first to say a name, nor by saying a way it passed on itself;
    over such a link it may still keep alive the very way last
    said under a name. Where the way
    held is the very one it says, and was heard from the machine
    `made-by` keeps, in the record's own letters, less than three
    hours before by the time kept, the record is left as it is,
    the maker's name and the maker's time: whatever reads whom a
    way was heard from, as what lets its key in does, still reads
    the maker, and only the maker's saying keeps its name there.
    The maker says a way on each hour its machine says it, so
    three hours is three of its sayings; past them its name stands
    on no word it still says, and the machine's own word takes
    the record as its own, as of now, so no way lapses for the
    maker's silence, but over a link nothing held to its name
    where that maker was kept on a first word. Any other is one
    passed on, kept only from the machine that made this one, or from
    a machine whose own way is held as its own word, which is why it
    says that first, a way held as its maker's word counting so only
    once its machine has said the same way over this very link,
    and, for an end let in by a key pinned from a way passed on,
    or reached by this node's own dial of a line that was, as
    the link opened, a line of the file written from the ways
    it holds, that nothing else held to its name, only where
    the record of
    that maker was laid as this machine was made: a way heard
    from a maker kept on an end's first word counts so for no
    such end, so on a machine that keeps its maker so it passes
    a way on only while its own way is held as heard from itself;
    an end let in by a key pinned from a way its line says a
    machine passed on, which nothing else held to its name,
    counts so only while the way held is the very way that key
    was pinned from, whichever machine it is held as heard from
    by then, since a link such a key let in outlives the record
    the key was pinned from. That way is the one kept under the
    end's name as its link begins, or else as it first says
    ways, where it is held as heard from the machine the line
    names, or, where the line names the end's own machine or the
    one `made-by` keeps, from either of those two; where no such
    way is kept then, none counts while that link stands, but
    where the line names one of those two, for which it is looked
    for again each time the end says ways, until one is kept;
    and then only where none is held for that name,
    as heard from the end that said it, at the time its own machine
    said it. One naming the machine `made-by` keeps, in whatever
    case its letters are said, is kept from no
    end but that machine's: a maker that says no way of its own
    leaves its name free, and whatever lets keys in by these ways
    would let in as the maker the key a machine said under it. It is
    let go with no line of its own, past each refusal said of any
    name that is judged before a place is found for a way: for a
    way or a record that can't be read, an end that hasn't said
    its own way, a way that says no time or one more than an hour
    to come, a way held that stands unread, and a way that
    differs from the way held. An end's lines go to the log of
    the machine that dialled it, and a line for that name alone
    told that machine which the record holds, by the names it
    tried. An end other than the maker's that hasn't said its
    own way is refused whatever other machine's name it says,
    before the name is weighed, so it reads nothing of which
    name the record holds, silence or none.
    The silence spares an end that has said its own way that one
    line, and holds no more than that. An end whose own way is
    held reads which name it is by what the name leaves. Where no
    way is held under a name, one under any other name is kept,
    so a second that differs is refused as one that differs, and
    under this name neither is. One kept is said on as any way
    held is, never to the end it names nor to the one it was
    heard from, and whatever lets keys in by these ways lets its
    key in under the name; under this name neither follows. It
    takes no place among the 256
    a node holds, so with those held a way under any other name
    none is held for
    is refused as one too many and under this name is let go
    unsaid. A way too long to keep, under a name none is held
    for, is refused by that name where a place is left, and
    under this name is let go unsaid; one whose own line runs
    past what a way's file is read within, said while an end's
    ways wait, is let go as it is said, in a line that says who
    said it and never which machine it is to, whichever that
    is. The same way said as of
    later moves the time of any
    other name's, where the end that says it is the one it was
    heard from (below), and never this one's, and an end is told a
    way's time at its next link where another end said the way.
    And in letters of another case than the maker says its name
    in, on a volume that tells such names apart, a way that
    differs from the maker's own is let go unsaid where one in
    the maker's letters is refused; on a volume that folds case
    the maker's own file is read under those letters, and any
    way so said, the maker's own among them, is refused as one
    whose way held stands unread, as under any name held in
    other letters. Such an end is any whose own way is
    held as heard from it, or as its maker's word and said by it,
    over a link ways cross: one a pinned
    key let in, a hand's or one pinned from a way passed on, or
    the far end of a line this machine dialled, which is said
    no line, this machine's log being the dialler's, and reads
    the name by what a way leaves and no line: whether one is
    kept, said on and dialled, and a way's time. And where the
    record was laid as the machine was made, on a machine that
    declares itself a worker, its node says the name to every
    end that takes facts (above), so there the silence keeps it
    from none of them. Where
    `made-by` can't be read, or reads and names no machine, every way
    passed on is refused, as the log says; where no
    end has yet said it made this machine, or its node shares
    nothing, the name is unknown and none can be refused for it,
    which the log says once a link as a way is passed on. One kept so
    before the maker was known stands until its day is out or the
    maker says its own. Where the same way is held as heard from
    the end that says it, its time moves to the later of the two.
    Where it is held as heard from another, its machine or an end
    that passed it on, and the end that says it made this machine,
    at a time under three hours old, the record becomes the
    maker's at the time the maker says, though the time held was
    later: the maker is the one end trusted for every name, so
    its word takes the record back. Any other end's word of a way
    held as heard from another leaves the record as it is, its
    name and its time, while the time held is under three hours
    old: no end keeps another's name on a way by saying it as of
    later, so a name stands on its own end's sayings alone, the
    maker's among them. Once the time held is three hours old, a
    later time said takes the record as heard from the end that
    says it, at the time it says, so no way lapses for the
    silence of the end it was first heard from, and no name
    outlives three hours of that silence where another end still
    says the way. Where another is held, the one said is
    refused, whoever said it, so only a machine's own word over its
    own link changes the way kept for its name. A way said from more
    than an
    hour ahead is refused, one a day old is let go unsaid, and one
    more than the 256 a node holds is refused. Each refusal is said
    in the log once a link, the first 64 of them. A machine whose own
    way is held is so taken at its word for a machine none is held
    for: whatever lets keys in by these ways lets in the key it said,
    under the name it said, so a way is as true as the machines that
    pass it on.
24. `{"Senses": {"ask", "source", "units", "after", "fences"?}}`:
    tell the
    sending end's machine, a worker machine, what the units it names
    hold of an outside source the other end's machine reads (Sensing,
    below). `units` is the machine's whole cover of that `source`, the
    units its own cells sense, and nothing of which cell wants one, of a
    term or of a field; `after` is the count it has read up to, none
    where left out. `fences` is the fence the cell that senses each unit
    runs in on the machine, by the unit, `"none"`, `"fence"` or
    `"strict"`, none where left out; an end says it as its node
    hands it, and an end built before the word reads past it. A
    fence of any other word fails the frame whole, which ends the
    link, as any frame does whose kind its end knows and whose body
    it can't read (below), so a fence named later is to come with a
    word of its own that an older end reads past. An end sends it
    only to one saying `senses`, and one heard from an end that
    didn't say it is dropped unanswered, which the log says once a
    link. An end sends it as its own node asks,
    a worker machine's of the machine that made it. Where the other end
    didn't say `senses`, the first ask over the link whose asker still
    waits is answered that its mycelium is too old to tell a worker
    machine what it senses, which the log says, and each ask after it is
    held unanswered until the link ends or its asker gives up: the
    node is told once a link, and asks again of the link that opens
    after. The asking node waits 62 minutes on an answer, the hour
    and a minute the other end may hold it and one for its
    crossing; takes only an answer to it within the counts below;
    and asks a machine of a source no sooner than a minute after
    the ask of it before, however many ask and whatever became of
    that one, or a second after where that one was handed to no
    link, none reaching the other machine, or was answered with
    what moved: a count past the one asked after, or a unit asked
    of shut. One its link refused or answered itself, unwritten,
    holds its minute. So an ask held there longer than a minute
    holds the next
    back no time at all. No node asks one yet. A link the other
    machine dialled carries one as it carries the other asks its
    node hands it (The Socket, below). Its end can't tell that its
    node's asker gave up, so over such a link an ask held as above
    is let go only as the link or its node's connection ends, and
    the one telling goes to the first ask whether or not its asker
    still waits.
    The other end takes it only where the
    asking end is a worker of its machine by its way in, or a machine
    that way in releases, one its node made, as for a lend; where
    that way in pinned the asking end's name, by a key its link came
    in by or by this end's own dial, which holds its far end to the
    name first said over it; where `source` is a source's word,
    `units` are at most 1,024 and each is a unit of that source by
    the grammar; and where the link holds asks of fewer than eight
    other sources. One that misses any of these is refused whole,
    saying which and never a unit back, and the log says each reason
    once a link. One taken is handed to the
    answering end's node as `{"RoomSenses": {"room", "source",
    "units", "after", "ask", "opened", "fences"?}}`: `room` is the
    name the way
    in pinned and never a word of the frame, `ask` the frame's own
    number, and `opened` when this link opened, in milliseconds of
    the answering machine's wall clock. `fences` is the frame's,
    handed on only where the answering end dialled the asking one by
    a way of its node's own program, which releases it, and knew the
    asking end's name before its hello: a make of that node's booked
    that very name; or the place that program was given, as by a
    `--via` or a line of `--vias-file`, is that name letter for
    letter; or a link over that way said that name before this one,
    as the node keeps the names its ways reached, read before this
    hello. A way keeps the names any machine said over it, so the
    last reads "some machine this program reached at that place said
    the name before", and a worker machine's first link at a place that
    isn't its name hands none until it is dialled again. So whoever can
    write that node's start line or links file can have a machine it
    names told what a fence opens there. Every other ask is handed
    on with none: one over a link that came in, by a key, over a
    line of the SSH file or over a hand's own way. Who asked the
    make or wrote the line, an agent or the person, doesn't enter
    it: the machine's node says the fence, and that node is the same
    whoever asked. A machine made before its maker's node last
    started is booked again from that node's book as it starts,
    where its line in that book reads, names a realm and names a
    provider the node still asks. Where an ask said fences and they
    are dropped, the answering end's log says so once a link, and
    why. A link's numbers start over
    as it opens again, so `opened` tells one link's asks from the
    next's, unless that clock was set back between the two or both
    opened within one millisecond; and an
    end that asks is to count its asks upward over one link, so of
    two asks of one machine and source the later is the one whose link
    opened later, or over one link the one numbered higher,
    whichever reaches the node first. Both read nought where left
    out, as an end built before them leaves them, and then tell
    nothing apart. So a node is to order by them only the asks it
    holds at once, and to keep neither word past the ask that said
    it: a mark kept longer would, once a clock was set back, leave
    a machine told nothing of a source until that clock passed it.
    `opened` is the node's own machine's clock, so a node may refuse
    one ahead of it. It is answered by `Started`,
    its reply
    `{"RoomSensed": {"lines", "count", "shut"}}` as that node said
    it: at most 1,024 lines, the count to ask after next, and at
    most 1,024 units shut, in a line of at most 1 MiB, its end
    counted. An answer within the counts can still pass the line's
    bound, so the node is to cut what it answers to fit. Where the
    node answers more, or what is no answer to it, the asking end is
    told so and nothing of what the node said; where the node refuses
    it, the asking end is told that and why; and where the link
    reaches no node, or the node can't be reached or hangs up, the
    asking end is told that. The node holds the ask until
    something moved, its own hour at most, and the end waits on it a
    minute longer, then answers that it gave none. One ask is held a
    source: a later ask of that source
    takes its place, the one held answered that it was let go, and
    as an ask is let go or its link ends the end hangs up on its
    node, which ends that wait. A node reads this
    ask as `MachineSenses` too, its `room` as `machine`, and an end
    reads the answer as `MachineSensed`; each is written in the older
    words, which every node reads, until every node reads the later. A
    node answers `RoomSenses` only to its own process, where the end of
    a link it dialled runs, as its
    link to a machine it made does: the ask proves nothing of who sends
    it, so any other client of the socket is refused, the end of a
    link the other machine dialled among them, which runs in a
    process of its own; the log says the first such ask of each
    process a run, naming it, for sixteen processes at most, the
    sixteenth said as the last. And it
    answers only for a machine a link it keeps in its own process
    reaches as the ask comes, by the name that link took, whoever
    carries the node's asks of that machine meanwhile: `room` is
    the ask's own word, and a link another process carries to the
    node proves at most the end of a link, and never a worker machine,
    which makes no machine a worker machine and unmakes none. So an ask
    naming any other machine is refused, with no name back, and nothing
    is kept for it. A link another process carries still takes the
    node's own asks of its machine while it stands, and as it hangs up
    leaves them unreached until a link next takes them: another that a
    process carries, or one the node keeps that opens then, which
    nothing here brings about while the kept link stands. The node
    tells a worker machine of a unit whose cell `fences` says runs in
    `"fence"` or `"none"` where its table names that unit in any
    list, since a fence reaches on a worker machine what that machine
    lends it, which the machine's own table has judged before it asks,
    and the machine's word of the fence is taken as it comes. It tells
    one of a unit whose cell `fences` says runs in `"strict"`, or says
    nothing of, only where its table opens it to every cell, however
    fenced, so a cell that reads strangers' text is told no more on
    a worker machine than at home. A unit of `cells` or `machines`,
    which the node lists of itself and no list names, is told
    whatever `fences` says of it, as it is open to every cell at
    home; a node from before this names one in `shut` where
    `fences` says `"fence"` or `"none"`, and tells it where
    `fences` says `"strict"` or nothing. A unit whose source says,
    under `stays`, the unit's first part after its source is opened so
    too, and a line of it is told only where the node's judge of
    what leaves its machine shows each session the unit's second
    part names to be the realm's work
    ([Receptors](the-socket/receptors.md#receptors)): what is read of
    the person on the machine they sit at is told of the realm's
    work alone, since a worker machine's own table is that machine's
    sessions' to change and so judges nothing that may leave. A
    line the judge holds back is left out and its unit named in no
    `shut`. And it names each unit asked that isn't open so in
    `shut`, each once, so the answer says nothing of why. A node
    from before that rule names every unit that stays in `shut`,
    whatever `fences` says of it. A node built before `fences`
    reads past it
    and judges every unit at the strictest, and one built after it
    but before this rule judges a unit whose cell runs in `"fence"`
    or `"none"` at that fence, against its own table. A line is `{"unit",
    "fields", "ends"}` of `changes` and `{"unit", "fields"}` of a
    source the table says, each as its source's reader says a
    line: a unit the node holds beneath one asked that
    moved after `after`, as the file at rest says it, lowest count
    first and each once. A unit nothing at the node sensed, as
    narrowly as what now asks of it does, at some time since a
    receptor last said it is told in no line until a receptor says
    it again, since it may have moved with nothing reading it, and
    is then told at the count of that saying, moved or not: a sense
    or an ask of a wider unit kept it read for none that asks of it
    more narrowly, and an ask that stands keeps read what it is of. A change held with a state its ending
    disagrees with is told without `state`: one ended and still
    open, as one its reader ended with no state is, and one merged
    or closed and going on, as only a file at rest can have a node
    hold one. That reader says neither, so the asking end's would
    refuse the line. Every other field is told
    whole, a change's
    failed checks by name among them: which cell of the machine wants
    what isn't asked, so the machine's node cuts what each of its cells
    is told as it takes the line, as it does a line of its own
    reader's. `count` is the last line's where the answer
    was cut, to the lines or the bytes one holds, and the node's own
    where it wasn't; the first line is told however long, the link
    refusing one past its bound. A unit moves at a count no other
    moved at, so asking on after `count` misses none and tells none
    twice; an `after` past the node's own count reads as nought,
    that count having begun again. The node refuses, saying why and
    never a unit back, an ask that comes before it has read its
    table, one of a source it keeps nothing of, one of more than
    1,024 units, one naming what is no unit of the source, one
    that would have its machine ask of more than 1,024 units over all
    its sources, and one that would have its worker machines ask of more
    than 4,096 between them, over every source together; and a
    node whose own tray lanes say into refuses every such ask, a
    line carrying no mark of whose word it is. A machine past a bound
    is told the bound, in words that say no count. That keeps what
    other machines ask of out of the words and not out of a machine's
    reach: whether an ask of so many units fits tells a machine how
    near the others are to the machines' bound, once they hold three
    quarters of it. A refused ask takes no place of what its machine
    asked of before, which lapses as it would have. A machine's share
    is judged by what stands as the ask comes, so an end at its
    share that moves units from one source to another is to ask
    of fewer of the one before it asks of more of the other. The
    log says the lanes' mark once a run, naming the machine and the
    file the mark rests in. It says the machines' bound when an ask
    is refused by it an hour or longer after it last said so,
    naming the machine, how many would be asked of, how many of the
    ask's units the table opens to a worker machine, each once, and in
    place of how many, and what the sixteen machines
    that ask of most ask of, the most first, with how many more
    machines there are. And it says a machine past its own share once an
    hour for each machine, with the same counts of that machine, for
    sixteen machines an hour at most, the sixteenth said as the last.
    What a
    worker machine asks of a source that the table opens to it
    the node keeps for five minutes past the ask, in place of what
    the machine asked of that source before; of two asks of one machine
    and source it keeps the one that reaches it last, whichever
    was sent first, the machine's next ask mending it. A line a
    receptor says of
    a unit so kept is held as one a cell senses is, and tells no
    cell; a tray with no room left lets it go no sooner than what a
    cell senses, and says, where it keeps a unit out for want of
    room, how many it holds for worker machines alone. That is all a
    node keeps of a worker machine: it tells by `after` alone and marks
    nothing as told, so an answer lost on its way costs the machine
    nothing, the end asking again after the count it holds. What that
    count doesn't cover is the asking end's to know: one that comes to
    ask of a unit it didn't ask of before, or whose link opened anew, is
    to ask after nought, and is told all the node holds of what it
    asks of but such a unit, which it is told once a receptor has
    read it for the ask. The five minutes pass as time awake does, so
    an end is to ask more often than that for what it asks of to go on
    being held. Nothing of a worker machine rests. A
    receptor here is asked to read each unit a worker machine asks
    of, as it is each a cell here senses; the five minutes run from
    the ask's arrival, and the node asks an ask it holds again each
    half of them, so what it waits on is read for as long as it is
    held. Nothing
    of a source is sent a worker machine unasked, and nothing queues for
    one: while the machine that reads a source sleeps, or its link is
    down, a worker machine is told nothing of that source, and it is
    told what moved meanwhile only as it next asks. What it asked of
    stays kept its five minutes though its link ends, and no longer: a
    line said after that of a unit no cell and no other machine senses
    is held for no one, so a machine whose asks stopped longer is told
    the unit as it stood, until its reader says it again.
25. `{"Stood": {"ask"}}`: say how the take of the build the other
    end's machine runs went, as a `"Stood"` request says it (The
    Socket), answered by `Started`, its reply `{"Stood": stood}` as
    that machine's node said it. The other end asks its node only
    where its link proved which machine asked, by the pinned key it
    came in by or by that node's own dial of a line of its SSH
    file or of a word of its start that the far end says as its
    name (item 15): of two worker machines only one dials, so the
    key alone would
    have the machine that dialled answer the other nothing. It asks
    too where that node dialled the asker by a provider's program,
    at the place the asker names itself as or at another, though
    such a dial proves no name: a machine so made is reached by
    that program alone, so the machine that made it would answer it
    nothing, and the node chose where its program dialled. It asks
    then whatever that machine is to its own: the machine that made
    it, a machine beside it or any other, since the answer names no
    session, holds nothing the asker chose and changes nothing
    there. Any other end is refused, `HERE says how its take went
    only to a machine its link proved, by its key or by HERE's own
    dial of it, which this one didn't`. An end has two such asks
    with its node at once, and refuses one past them, `2 asks by
    OTHER of how HERE's take went wait on its node already, as many
    as this end hands on at once: ask again once one is answered`.
    Its log says the first refusal over a link with who asked,
    `OTHER asked HERE how its take went, refused: WHY; said once a
    link`, and no refusal after it; an ask handed on is no line in
    a log, since it is asked often. It is sent only to an end
    saying `stood`; of one that doesn't, the asker hears `MACHINE's
    mycelium is too old to say how its take went`.
    And it is sent only to an end something held to its name before
    it said one, since what that end answers is read as its
    machine's own word: the key the link came in by, where a hand
    pinned it to that name; or the
    place the asking machine's node dialled by a provider's program,
    where that place is the name the far end says, as the machine
    that keeps the worker machines reaches each; or a line of that
    node's SSH file, where the file names the machine the line reaches
    and the far end says that name. A line its file names nothing
    for and a program pin the first name said over them, so
    neither dial is enough: a way kept under the name at the
    address a line dialled is none either, since it may be the
    far end's own word, and a
    machine that node made and booked under a name is asked only
    where its place is that name too. That node's own `--ssh` pins
    no name. Nor is a key pinned from a way passed on to the asking
    machine enough: a way is the word of whichever machine passed
    it on, and a machine beside may be the first to say one under a
    name no machine holds, so a link let in by a line that says
    `MYCELIUM_FROM_A_WAY` ([A Link](#a-link)) is asked nothing. Of
    two worker machines, then, the one that dialled asks the other only
    where its file names the line it dialled,
    and the one it dialled asks it where a hand pinned its key; the
    machine that keeps the worker machines asks each.
    Of an end nothing held so the asker hears `HERE takes
    OTHER's word of how its take went only where something held its
    link to OTHER's name before OTHER said it: LACKING`, and nothing
    crosses. LACKING is one of `the key that let OTHER's link in
    was pinned to that name from a way passed on to HERE, which is
    the word of whichever machine passed it on`, `OTHER dialled
    HERE, and no key
    pinned to that name let its link in`, `HERE's node dials it by a
    provider's program, at a place that isn't named OTHER`, `HERE's
    node dials it by a line of its SSH file, which pins the first
    name said over it and nothing before it`, `HERE's node dials it
    by a line of its SSH file, and the ways it keeps speak against
    that name at the address dialled` and `HERE's node dials it by a
    way that pins no name`.
26. `{"Stays": {"ask", "lift"?}}`: lay the mark that keeps the other
    end's machine on the build it runs, `links/mycelium.stays`
    beside its node's link, or lift it where `lift` is `true`, as a
    `"Stays"` request says it, answered by `Started` with what
    stands there after. An end sends it only to one saying `stays`;
    where the other end didn't say it, the ask is answered at the
    asking end that its mycelium is too old to be asked to stay on
    the build it runs, and nothing crosses. The other end hands it
    to its own node's socket only where its membership proved which
    machine asked, as a link key a hand pinned does, and its record
    of the machine that made it names that machine, by the record
    and the
    test a start it relays is said `made` by (frame 8). So a worker
    machine is braked by its maker alone: a machine beside it, whose key
    proves it as well, is refused, and so is any end over a link no key
    proved, each in the answering end's own words, with its node
    asked nothing. The end hands its node the name of the machine
    that asked as `from`, and the node judges for itself who hands
    it that word (The Socket, below). Either end may ask it; a link
    the other machine dialled carries one where it said `stays` as
    it connected. The answer is waited on as a steer's is.
27. `{"Unbegun": {"ask", "session", "held"?}}`: say whether the
    arrival of `session` that a carry of this end's machine asked of
    the other end's began no session there, `held` being the hold
    that start was answered with where the asking machine kept it,
    as an `"Unbegun"` request says it, answered by `Started` with
    what the other end's node answered: `"Noted"` where none began,
    and otherwise an error saying why that can't be said. An end
    sends it only to one saying `unbegun`; where the other end
    didn't say it, the ask is answered at the asking end that its
    mycelium is too old to say whether an arrival began no session
    there, and nothing crosses. The other end hands it to its own
    node's socket only where something proved which machine asks,
    the key its link came in by or its own node's dial of a line of
    its SSH file; any other is refused in the answering end's own
    words, `HERE says whether an arrival began no session only over
    a link something proved the other end of, which this one isn't`,
    with its node asked nothing. Nor does it hand on an ask that
    names a session past 128 bytes or a hold past 64, since the
    other end chooses both and the node says and keeps what it is
    handed: `HERE takes no ask after an arrival that names a
    session past 128 bytes or a hold past 64`. Its log says `OTHER
    asked whether an arrival began no session here, refused: WHY`
    once a reason while the link stands, and says so. A worker machine's
    link may stand for days, so a reason refused once is said once
    in all that time, and the log's silence after it says nothing
    of whether the asks went on. A machine
    beside is handed on as any proved end is, since a session is
    carried between machines beside each other. The end hands its node
    the name of the machine that asks as `from`, and the node judges
    for itself who hands it the ask (The Socket, below). Either end
    may ask it; a link the other machine dialled carries one where
    it said `unbegun` as it connected. The answer is waited on as a
    steer's is, and an ask whose link dropped before it answered is
    asked once more of a link that took over, since it changes
    nothing however often it is asked.
28. `{"Secret": {"ask", "secret": {"session", "want", "given",
    "argv", "minutes", "value"}}}`: hand the other end's node a
    secret's value the person released at this end's machine, with
    the one command he approved for it, as a `"Secret"` request
    says it (The Socket, below), answered by `Started` with what
    the other end's node answered. `session` and `want` name the
    session that asked and its want; `argv` is the command and
    `given` the variable of its environment the value goes in, as
    the machine that showed them to the person says them, never as
    the session does; `minutes` is the most the command may run;
    `value` is the value in base64. No end of this build sends
    one: the frame, and what an end and a node do with one, are
    laid first, and nothing is turned on by them. An end that
    hears one hands it to its own node's socket only where the
    other end is no worker, `HERE takes a secret's value from no
    worker, only from the machine that made it`; only where
    something proved which machine sent it, `HERE takes a secret's
    value only over a link something proved the other end of,
    which this one isn't`, and more than the name its node dialled
    did (item 15 says those words); and only where what it names is
    within
    its bounds, `HERE takes no secret's value sent so: WHY` (The
    Socket, below, says each). Its log says `OTHER sent a secret's
    value, refused: WHY` once a reason while the link stands, and
    nothing of what was sent. The end hands its node the name of
    the machine that sent it as `from`, and the node judges for
    itself who hands it the value and whether that machine made
    this one. A line that names a secret's value in its first 64
    bytes and doesn't read as a frame ends the link in fixed
    words, `a line that named a secret's value didn't read as one,
    and is quoted nowhere`, whatever kind it would have been: what
    a parser says of a line it can't read may quote it. A frame
    that reads is counted by its kind and its bytes as any is, and
    no line an end says holds anything of it.
29. `{"Stops": {"ask", "act"}}`: keep the record of a stop the person
    said in the stops folder of the other end's machine, or drop one
    from it, as a `"Stops"` request says it: `act` is `{"keep":
    record}` or `{"drop": ID}`. It is answered by `Started` with
    `{"Stops": {"machine", "ended"}}`, how it ended there. An end
    sends it only to one saying `stops`; where the other end didn't
    say it, the ask is answered at the asking end that its mycelium
    is too old to keep or drop a stop's record, and nothing crosses.
    The other end hands it to its own node's socket only where a
    brake's three hold (frame 26): its membership proved which
    machine asked, a hand pinned the key that proved it, and its
    record of the machine that made it names that machine. Any other
    end is answered `{"Stops": {"machine", "ended": {"not-its-maker":
    {"why"}}}}` in the answering end's own words, with its node asked
    nothing, and so is an end weighed as a worker: `HERE keeps and
    drops a stop's record only when asked over a link its key proved,
    which this one isn't`, `HERE keeps and drops a stop's record only
    at the word of the machine that made it, which its record
    doesn't name OTHER as`, the same of a key `pinned from a way
    passed on to HERE`, and `HERE keeps and drops no stop's record
    for` a worker. That answer is no `Err`: a machine that takes its
    asker for no maker may be the person's own, where their own
    command keeps a stop, so whatever asked tells it from every
    other refusal and goes on by that road. The end hands its node
    the name of the machine that asked as `from`, and the node
    judges for itself who hands it that word (The Socket, below).
    Its log says `OTHER asked HERE to keep a stop's record, ID`, or
    `to drop`, with `, refused: WHY` where it handed nothing on; the
    id is said only where it is one a file is named by, and
    otherwise as `of an id that names no file`. A node the end
    couldn't reach did nothing, answered `unreached`; one that was
    asked and went before it answered may have acted, answered
    `unknown`. Either end may ask it; a link the other machine
    dialled carries one where it said `stops` as it connected. The
    answer is waited on as a steer's is, and never asked again by
    the link: whatever asked holds the stop, and asks again.
30. `{"Weigh": {"ask", "start"}}`: say whether the arrival of a
    carried session that `start` asks would be let at the other
    end, before this end's machine tells that session anything,
    answered by `Started` with `"Weighed"` where it would and
    otherwise an error saying why, `HERE would start no arrival for
    OTHER: WHY`. `start` is the start the carry asks once its
    session has left (Carrying a Quest). The other end judges it as
    it judges that arrival when it comes (`Start`, above): only for
    a machine beside it, both ends having said they declare themselves
    workers, whose start opens as a carried session's arrival, and
    then by what proved the link, the command word for word and
    whose word lets it, a carry the end that made the machine told
    of or that end's word that the asking machine was given the quest.
    Any other start is refused unweighed: `only the arrival of a
    carried session is weighed, and only for a room beside this one
    once both have said what they declare`. An end that weighs one
    makes no mark of the quest's handover, hands its node nothing
    and starts nothing, so a yes says nothing of the mark being
    made when the arrival comes, of its node placing the start, or
    of the launcher the start runs through; the last a worker machine
    says of itself (`arrives_fenced`, What a Machine Declares). Its log
    says `carry: OTHER, a sibling room, asked whether an arrival
    would be let here before its carry, and it would not: WHY` four
    times while the link stands, the fourth ending `; no more of
    these is said while this link stands`, and says nothing of one
    it would let. An end sends it only to one saying `weighs`;
    where the other end didn't say it, the ask is answered at the
    asking end that its mycelium is too old to weigh an arrival
    before its carry, and nothing crosses. A link the other machine
    dialled carries one where it said `weighs` as it connected. The
    answer is waited on ten seconds, and an ask whose link dropped
    before it answered is not asked again: its asker refuses its
    carry on anything but a yes.
31. `{"Stands": {"ask", "sessions"}}`: say how each of `sessions`
    stands on the other end's machine, by its id, answered by
    `Started` with `{"Stands": {session: stands}}`, what that
    machine's node answers any asker at its socket (`Stands`, The
    Socket), or an error saying why not. It changes nothing there.
    The node of a machine asks it before it tells of a lane held on
    the other that ended with no end asked (The Socket, below),
    since only the node of the machine a session was held on reads
    its holds. An
    end hands the ask to its node only where something proved which
    machine the other end is, the key its link came in by or its own
    dial of a line of its SSH file: `HERE says how sessions stand
    here only over a link something proved the other end of, which
    this one isn't`. Nor does it hand on one that names more than a
    node answers of: `HERE takes no ask how sessions stand that
    names more than 256 of them or one past 128 bytes`. An end with
    no node beside it answers `HERE runs beside no node to ask how
    sessions stand`; one whose node couldn't be asked, or went
    before it answered, says so, which says nothing of how any
    stands. Its log says `OTHER asked how sessions stand here,
    refused: WHY; said once a reason while this link stands`, each
    of the three reasons once a link, and says nothing of an ask it
    handed on. An end sends it only to one saying `stands`; where
    the other end didn't say it, the ask is answered at the asking
    end that its mycelium is too old to say how a session stands
    there, and nothing crosses. A link the other machine dialled
    carries one where it said `stands` as it connected. The answer
    is waited on as a steer's is, thirty seconds, and an ask whose
    link dropped before it answered is not asked again: its asker
    tells a silence as one (RETRIES.md).
32. `{"StartsOf": {"ask", "act", "machine"?}}`: stop the starts
    agents ask of the other end's machine, let them again, or only
    say how they stand, as a `"StartsOf"` request says it: `act` is
    `"stop"`, `"resume"` or `"list"`. It is answered by `Started` with
    `{"StartsOf": {"machine", "ended"}}`, how it ended there. An end
    sends it only to one saying `starts_of`; where the other end
    didn't say it, the ask is answered at the asking end that its
    mycelium is too old to stop, resume or list a worker machine's
    starts, and nothing crosses. The other end hands it to its own
    node's socket only where a brake's three hold (frame 26), as it
    hands on a stop's record (frame 29): its membership proved which
    machine asked, a hand pinned the key that proved it, and its record
    of the machine that made it names that machine. Any other end is
    answered `{"StartsOf": {"machine", "ended": {"not-its-maker":
    {"why"}}}}` in the answering end's own words, with its node
    asked nothing, and so is an end weighed as a worker: `HERE
    stops, resumes and lists agents' starts for another machine only
    when asked over a link its key proved, which this one isn't`,
    `only at the word of the machine that made it, which its record
    doesn't name OTHER as`, the same of a key `pinned from a way
    passed on to HERE`, and `HERE stops, resumes and lists no
    agents' starts for` a worker. What that gives: a resume lifts
    the person's stop and a list names the folders of the sessions
    begun there, so a machine beside, a key proved or not, has neither.
    The end hands its node the name of the machine that asked as
    `from`, and the node judges for itself who hands it that word
    (The Socket, below). Its log says `OTHER asked HERE to stop
    agents' starts`, or `to resume` or `to list`, with `, refused:
    WHY` where it handed nothing on. A node the end couldn't reach
    did nothing, answered `unreached`; one that was asked and went
    before it answered may have acted, answered `unknown`. Either
    end may ask it; a link the other machine dialled carries one
    where it said `starts_of` as it connected. The answer is waited
    on as a steer's is, thirty seconds, and never asked again by the
    link: whatever asked sees how it ended, and asks again.
    `machine`, where it is said, names the machine whose starts they
    are in place of the other end's own: a worker machine's node
    says it to the machine that made it, for a session of its own
    (The Worker Socket), and no end says it otherwise. The other end
    hands such an ask to its node's socket, the worker's name as
    `from`, only for a worker it dialled, and its node takes it as an
    agent's. An end weighed as a worker that it didn't dial is
    answered `not-its-maker` as above, and any other end
    `{"StartsOf": {"machine", "ended": {"refused": {"why"}}}}`,
    `HERE has another machine's starts stopped, resumed or listed
    only for a worker it dialled, which OTHER isn't to it; ask from
    a session on a worker it made`, its node asked nothing. An end
    from before `machine` reads past it, and answers a worker
    `not-its-maker`. Its log says `OTHER, a worker
    this machine dialled, asked HERE to stop agents' starts on
    "MACHINE"`, and of one it refused, `OTHER asked HERE to stop
    agents' starts on "MACHINE", refused: WHY`. A link the other
    machine dialled carries one that names a machine where it said
    `starts_named` as it connected.
33. `{"Entries": {"ask", "asked", "asker", "looser"}}`: say the
    entries of a session's log on the other end's machine, as an
    `"Entries"`
    request says them: `asked` is its `session`, `after` and
    `follow`, and a page's `last`, `before` and `lean`. `asker` is
    the id of the session that asks them, said only where the
    asking end's node handed it one, and left out where the person
    asks or a node for itself. `looser`, said `true` or left out,
    is that node's word that it judged the session that asks to
    run looser than strictly fenced: unfenced or in the agent
    fence, by its own judging of the process at its sockets and
    no word of the session's. It is said only with an `asker`.
    The other end
    answers `{"Entered": {"ask", "entered"}}` a line for each
    `Entered` its node's reader says, how they ended last. It hands
    the ask to its own node's socket as `EntriesFor` (The Socket,
    below) only where the link proved which machine asked: by the
    key it came in by, by this node's own dial of a line of its SSH
    file, as a run is taken (frame 15), or by its own program's
    dial of a machine it held to its name before its hello, the
    place dialled being that name or a make of this node's having
    booked it. Of two machines only one dials, so the key alone
    had the one that dialled say nothing to the other. A way no
    make booked holds its far end to the first name said over it,
    and proves nothing so; and a program's dial proves no sibling
    and no maker, and moves no run. It says that machine as
    `from`, `proven`, and `made` only where
    its record of the machine that made it names that machine and a
    hand pinned the key, as a run is said `made` (frame 15); its
    node judges whom it answers. An ask that names an `asker` it
    hands on as `EntriesAs` (The Socket, below), which says the
    same three and the `asker`, and never as `EntriesFor`: read
    without its asker, a session's ask would be answered as the
    person's own. It hands `looser` on in the `EntriesAs` as it
    came and judges nothing by it: its node weighs the word, and
    reads a session said so a session it keeps, on a quest or on
    none, but one whose quest names another realm or keeps its
    documents home, where the link proved
    the asking machine (The Socket). Of an ask that
    names no `asker` it hands on nothing of the word. An end from
    before the word passes over the key, and its node reads the
    session only what it started, as it did, so the word is sent
    to any end that says `entries_as`. Five kinds of ask are answered a
    `Failed` in the answering end's own words with its node asked
    nothing, by the first of these that holds: an end weighed as a
    worker whose ask names no `asker`, `HERE says no session's
    entries for a worker`; one
    yet to say what it declares whose ask names none, where the
    answering end's machine
    declares itself a worker that end didn't make, `HERE says no
    session's entries for OTHER until it says what it declares`;
    an end its link didn't prove, `HERE says a session's entries
    only over a link that proved who asks: a key pinned to its
    name, or its own dial of a line of its SSH file or of a machine
    it booked or placed; ask from a machine linked so`, 229
    characters where the machine's name is 34;
    any where the answering end was given no socket of its node,
    `HERE says no session's entries over this link`; and an
    `asker` that is no id a session is said by, a `null` among
    them, ``HERE reads no session in who asks: an id is 1 to 64
    lowercase letters, digits and `-` ``. An `asker` that is
    neither words nor `null` is a body this end can't read, and
    ends the link as any is. A worker's ask that names an `asker` is
    handed on as any end's is, since its node is the one that
    judges a session. Its log says
    `OTHER asked HERE for a session's entries, refused: WHY`, where
    the reason isn't the one it last said. What its node refuses
    is a `Failed` that names its machine first, as `osprey refused
    the entries:` and the node's why, and so is a node that
    couldn't be asked, stopped answering before the entries ended,
    or said what is no answer, no entry's or a piece past 87384
    letters, the base64 of the 65536 bytes a node says in one. It
    sends at most eight pieces ahead of `{"Taken": {"ask"}}`, which
    the asking end sends as its asker takes each, and a `Taken` for
    more than were sent widens nothing. An end answers two such
    asks over one link at once and refuses the next at once, as
    `HERE answers 2 asks for a session's entries over one link at
    once, the most: ask again once one has ended`, holding none to
    wait. Those whose `asked` says `follow` take turns of their
    own, eight over one link and apart from the two, and the next
    of them is refused at once as `HERE answers 8 asks to follow a
    session's entries over one link at once, the most: ask without
    following, and follow again once one has ended`. An end from
    before those turns counts a follow among its two. Asks that
    name an `asker` are asks by sessions, and take turns of their
    own, two and eight over one link, so an agent's asks and the
    person's take none of each other's: the next is refused as
    `HERE answers 2 asks by sessions for a session's entries over
    one link at once, the most: ask again once one has ended`, or
    as `HERE answers 8 asks by sessions to follow a session's
    entries over one link at once, the most: ask without following,
    and follow again once one has ended`. An end built before these
    turns counts a session's asks among the person's. It tells its
    asks apart by `ask` alone and refuses none for its number: one
    said again while that number is answered is weighed as a new
    ask, and what the first had yet to send may come under the
    same number, so an asking end says no number again until its
    answer ended. An asking end says no `Entries` for an asker
    it finds gone as its loop takes the ask, and so no `Unentries`
    behind it: that asker's reader is never started. One that
    leaves after, its frame said or still waiting its turn to
    be, is asked and let go.
    `{"Unentries": {"ask"}}` says the asker let go, and the
    end hangs up on its node, which ends the reader; a link that
    drops ends every reader it carried for. The end keeps no clock
    over an answer: its node ends a reader at its own bounds, and
    an ask whose asker takes nothing and lets go of nothing keeps
    its place, of the two or of the eight, while the link stands.
    An end sends this
    frame where its machine's node asks it a session's entries
    that the other machine runs, under
    a number it gives no other ask while the link stands, and only
    to an end whose hello says `entries`: one that doesn't is sent
    nothing, and the node is told
    `OTHER's mycelium is too old to say a session's entries`. An
    ask that names an `asker` is sent only to an end whose hello
    says `entries_as` too, and bears the key only there: one that
    doesn't is sent nothing, and the node is told `OTHER's mycelium
    is too old to say a session's entries to the session that
    asks: no ask of a cell's lifts that, and that isn't the
    person's to do by hand: tell your orchestrator, as a finding,
    naming OTHER; until then ask the hypha of the session they are
    of`. It
    hands its node each `Entered` as it comes, says `Taken` as it
    hands on each but the last, and says `Unentries` once its node
    lets go of an answer that hasn't ended; an `Entered` under a
    number none of its asks holds it drops. Where the link ends
    before the answer's last line, it hands its node
    `{"Failed": "the link to OTHER dropped before the entries ended"}`.
    An end the other machine dialled, which runs apart from its
    node, is handed the ask and hands back each piece on the
    connection that carries that node's asks (`Carry`, The Socket).
34. `{"Away": {"since", "sessions"}}`: the sending end's node
    answers it no more, and the end, which runs apart from that
    node, stands. `since` is when the end first found its node gone,
    by its own clock, in milliseconds since the epoch, and
    `sessions` the ids of those whose presence that node's own
    process kept, which the end can say neither living nor ended
    until its node answers. It is sent only to an end whose hello
    says `away`, and only by an end that runs apart from its node
    and asks it, as the end of a link another machine dialled does:
    an end its node keeps in its own process goes with its node and
    says nothing of its going. Such an end says no `Ended` at once
    of a session whose presence said `byNode`, as one its node's
    own process keeps does, once it lives no more. It waits 5
    seconds for its asking of the node to find the node gone. Where
    the node is gone, or has answered anew since the session was
    read so, the session is named in an `Away`; where the node
    stood all the while the session ended by itself, and its
    `Ended` is said then, that much late. The end lets go of all it
    sent of a session as it names it, so one that says its presence
    to the node that came back is sent whole, as a session new to
    the link is. An `Away` that names none is said where the node
    is found gone and none was said since it last answered, and
    ahead of the end's `Have` where the node is gone as the link
    opens: an end begun so knows none of its node's sessions. Where
    the node refused the end's asking, the end asks again only each
    1 to 30 seconds and may learn of a going past the 5: those ends
    are said. The end
    that hears one marks each session named that its link keeps as
    out of reach since `since`, read no later than its own clock
    says as the word comes and no earlier than the epoch, and
    carries out no end for it. A session named that the link doesn't
    keep is passed over, so the word marks and holds no more than
    the link carries. It does the same for each session whose end it
    holds for its presence, one a `Have` left unnamed or one a
    `Back` gave its 60 seconds, and takes that hold back: such a
    session can say its presence to no node that is gone. One whose
    end the other end said is passed over, and that end is carried
    out at its time. A `Have` that comes while the node is away lets
    go of none of them and holds no end for one, as it can say none
    of them living or ended; one it names living all the same is
    held for the node's going no more, that being the other end's
    word of it since, though it stays marked out of reach until its
    presence comes, which alone clears the mark. Nor does such a
    `Have` end any other session: each one the hearing end keeps
    through that machine that it leaves out, and whose end the
    other end has not said, is held from then as one the `Away`
    named is, marked out of reach since the going, said in the log
    once a minute at the most as `OTHER's Have came while its node
    answers it nothing`, with how many. So an `Away` heard ahead of
    its link's `Have`, which marks nothing, as the link keeps
    nothing yet, has that `Have` end nothing a link before left;
    hello, `Away`, `Have` is the order an end begun with its node
    gone says them in. A `Have` heard ahead of the `Away` settles
    each session it leaves unnamed as any does: its end held 60
    seconds at a home node, which the `Away` takes back, and let go
    at once at any other end. A session so marked that says its
    presence is carried again, which clears the mark, and one whose
    end the other end says is ended by that word, as any is. While
    the node answers nothing and the link stands, nothing more comes
    of it: a node that never answers again ends no session. Where
    the link ends, each stays out of reach until a link with its
    machine says which live, but for one whose end an earlier link
    left to its machine's watch, which that watch carries out where
    no link stands as its time comes. A stub told of one stands 122
    seconds from the mark, as any stub of a session out of reach
    does; the mark is dated by the other end's clock, so where that
    clock runs behind this end's, or the word comes late, the mark
    is that much old as it is laid and a stub may lapse as the word
    is heard; over a link that runs apart from its node, what this
    node counts of a session seen out of reach, the 600 seconds it
    holds its names against a worker's word among them, counts from
    that date too. The log says a node gone once a minute a link at
    the most, and once more where it said the node's answer since,
    as `OTHER says its node answers it no more, N ms since`, with
    how many sessions are out of reach for it. A body that can't be
    read is let go and the link stands, said once a link at the most
    as `"OTHER" sent a frame "Away" whose body this node can't
    read`, where any other known kind's ends the link: nothing waits
    on the word, and a link ended for it would be made again and
    ended again by the same word. Over a link with the machine that
    keeps copies it is let go ahead of all that, as each kind that
    doesn't cross there is, by that link's own line.
35. `{"Back": {"at"}}`: the sending end's node answers it again,
    after an `Away`; `at` is when, by the end's own clock, in
    milliseconds since the epoch. It is sent as an `Away` is. The
    end that hears one holds the end of each session the `Away`
    named that has said neither its presence nor its end since: each
    has 60 seconds from the `Back` to say its presence, or to be
    named living by a `Have`, two whole turns of the 30 a session
    waits between tries at its node's socket, and one of which
    neither comes is let go at the first look after, as one a `Have`
    left unnamed is. One that stayed with its node through the going
    is kept by nothing but one of those two words; a `Have` that
    leaves it out inside the 60 seconds moves nothing of it, and one
    that names it living keeps it from being ended and leaves it
    marked, its presence still owed. An `Away` that comes inside the
    60 seconds takes those ends back, whichever sessions it names,
    since the node is gone again; one whose end the other end said
    in those seconds is ended all the same. At a home node a link
    that ends inside them leaves each to the one watch its machine
    has, as it leaves every end it holds; at any other end the hold
    goes with the link, said once in the log, with which they are,
    as `the link with OTHER ended inside the 60 s its node's answer
    gave N of its sessions`, and each such session stays out of
    reach until a link with its machine says which live. The log
    says, once a minute a link at the most, `OTHER says its node
    answers it again, N ms after it went by OTHER's clock`, with how
    many sessions have the 60 seconds; then, the last of them
    settled, how many said their presence and how many were let go,
    in one line, said as often at the most and counting on until the
    look it is next due at, a session two answers hold inside that
    minute once for each; those an `Away` took back are said in it
    as held on while no `Back` has come since, which holds each anew
    and counts one said of meanwhile no more; and a session that
    says its presence after its end was carried out is said with how
    far past the 60 seconds it came. A `Back` with no `Away` before
    it on its link holds nothing. A body that can't be read is let
    go as an `Away`'s is.
36. `{"Glimpse": {"ask", "asked", "asker"}}`: read what a daemon on
    the other end's machine serves, as a `Glimpse` at the worker
    socket asks it (Glimpses, The Socket). `asked` is that ask's
    `of`, `kinds` and `place`, held to the same bounds by the node
    that answers, and `asker` the id of the session that asks,
    which every such ask names. The other end answers once,
    `{"Glimpsed": {"ask", "lines", "ended"}}` as its node said
    them, or a `Failed` that names its machine first and says its
    node's why. It hands the ask to its own node's socket as
    `GlimpseFor` (The Socket), saying the machine that asked as
    `from`, and `proven` only where its membership proved which
    machine that is; its node judges whom it answers. One where the
    answering end was given no socket of its node is answered a
    `Failed` with that node asked nothing, `HERE reads no daemon
    over this link: ask of a machine linked otherwise`. An end
    answers two such asks over one link at once and refuses the
    next at once, as `HERE answers 2 glimpses over one link at
    once, the most: ask again in a few seconds`, holding none to
    wait; its node counts its own four apart. `{"Unglimpse":
    {"ask"}}` says the asker let go, and the end hangs up on its
    node, which hangs up on the daemon; a link that drops ends
    every reading it carried for. The end keeps no clock over an
    answer: its node ends a reading at its own five seconds. An end
    sends this frame where its machine's node asks it a glimpse of
    the other machine, under a number it gives no other ask while
    the link stands, and only to an end whose hello says
    `glimpses`: one that doesn't is sent nothing, and the node is
    told so, in the line Glimpses gives. Where the link ends before
    the answer, it hands its node `{"Failed": "the link to OTHER
    dropped before the glimpse came"}`. No end says this frame yet.
37. `{"Bidding": {"bidding"}}`: a bidding the sending end's node
    keeps, what the person bid of a post in their name on one
    change (`Bid`, The Socket), told so the other end's node keeps
    it beside its own. `bidding` is the bidding as that node's file
    lays one out, and the end that hears it reads none of it. It is
    owed only an end whose hello says `biddings`; each end's does.
    An end its node keeps in its own process sends them: its node
    hands it every bidding bid at it that stands, as the node starts
    and each time those change, and the end sends each one it hasn't
    sent as it stands now, all of them as the link opens, at once and
    ahead of the shares that wait. It sends them only to an end that
    would take one of it: one it tells its carries with, or a
    machine it made (its way in says `releases` and the other
    end's hello doesn't). One that stands no more is sent to
    nobody, and so is one another machine told its node: a bidding
    goes one link from the node it was bid at. An end the other
    machine dialled sends none. The
    end that hears one gives it to its
    own node as `Bidden` (The Socket), saying the machine that told
    it as `from`, only where a key proved that machine and either
    the two ends tell each other their carries (both hellos say
    `shows`, neither says `releases` and the other end is no
    worker) or that machine made this one; and over a link that
    machine dialled, only where it made this one. So a worker's is
    dropped, and so is one a machine this one made tells: where
    this end's way in says `releases` and the other end's hello
    doesn't, it is dropped by that alone, whatever either hello
    says it shows. One longer than 4096 bytes, written as JSON, is
    dropped unread by its node. It gives the rest at its node's
    socket, one at a time in the order told, 64 waiting at the
    most and one told past them dropped, so 262,144 bytes wait at
    the most: from its node's own process where its node dialled
    the link, and from its own where the other machine did, which
    its node takes only as the end of its link with the machine
    that made it. So an end the other machine dialled gives its
    node what its maker tells and drops any other machine's. The
    log says one
    dropped once a link for each reason: `OTHER told a bidding over
    a link its key didn't prove, which is dropped`, `OTHER told a
    bidding, which is taken from no machine this one made, so it is
    dropped`, `OTHER told a bidding, which is taken only over a
    link whose two ends tell each other their carries or from the
    machine that made this one, so it is dropped`, `OTHER told a
    bidding over a link it dialled, which is taken only from the
    machine that made this one, so it is dropped`, `OTHER told a
    bidding, which no node here takes`, `OTHER told a bidding
    longer than 4096 bytes, which is dropped`, `OTHER told a
    bidding over a link that hands this machine's node nothing, so
    it is dropped` and `OTHER told a bidding
    while 64 wait on this machine's node, so it is dropped`. One
    its node keeps none of is counted a link by why: its node
    refused it (`Bidden`, The Socket), answered otherwise, gave no
    answer, or the giving stopped. The log says each why's first as
    `a bidding OTHER told this machine isn't kept: WHY; the first
    of this link its node refused, and the next is said when there
    are ten`, and its tenth and each ten times as many as `a
    bidding OTHER told this machine isn't kept: WHY; N of this link
    its node refused so far, and the next is said when there are
    TEN-N`, the other three counted as `its node answered
    otherwise`, `its node gave no answer to` and `whose giving
    stopped`. WHY is the newest one's, its first 200 letters on one
    line. Nobody waits on one: it is
    heard ahead of the shares before it, it crosses no link with
    the machine that keeps copies, and a body that can't be read is
    let go as an `Away`'s is.
38. `{"Arrangement": {"arrangement"}}`: an arrangement the sending
    end's node keeps, what the person arranged with an author for a
    repository of a host (`Arrange`, The Socket), told so the other
    end's node keeps it beside its own. `arrangement` is the
    arrangement as that node's file lays one out, and the end that
    hears it reads none of it. It is owed only an end whose hello
    says `arrangements`; each end's does. It goes as a `Bidding`
    does (frame 37), after the biddings sent in the same wake: an
    end its node keeps in its own process sends each arrangement
    made at its node, an ended one as any, all of them as the link
    opens and each made after, once as it stands, only to an end
    that would take one of it; one another machine told its node is
    sent to nobody, so an arrangement goes one link from the node it
    was made at. The end that hears one gives it to its own node as
    `Arranged` (The Socket), saying the machine that told it as
    `from`, from the machines it gives a bidding from and no other.
    One longer than 49,152 bytes, written as JSON, is dropped unread
    by its node: one a node keeps is under 40,000. It gives the rest
    at its node's socket, one at a time in the order told, 64
    waiting at the most and one told past them dropped, so 3,145,728
    bytes wait at the most, beside the biddings that wait. The log
    says one dropped once a link for each reason, in a bidding's
    eight lines with `an arrangement` for `a bidding` and `49152` for
    `4096`, as `OTHER told an arrangement over a link its key didn't
    prove, which is dropped`. One its node keeps none of is counted
    a link by why, apart from the biddings, and said as a bidding's
    is: `an arrangement OTHER told this machine isn't kept: WHY; the
    first of this link its node refused, and the next is said when
    there are ten`. Nobody waits on one: it is heard ahead of the
    shares before it, it crosses no link with the machine that keeps
    copies, and a body that can't be read is let go as an `Away`'s
    is.

    The frame bears the realm's bearing too
    ([A Realm's Bearing](the-socket/a-realms-bearing.md#a-realms-bearing)):
    `arrangement` is then `{"bearing": {"text", "sha256", "at"}}`,
    the one key no arrangement holds. It goes after the arrangements,
    as the link opens and each time the node keeps another, to the
    ends an arrangement goes to, and is handed to the hearing end's
    node as `Arranged` as one is. Unlike an arrangement, the one a
    node sends is the one it keeps, whether laid there or told it
    by the machine that made it, so a bearing goes down every link
    from the machine it was laid at. One is 16,384 bytes of text at
    the most, and a byte of it is two written as JSON at the most,
    so it is under the 49,152 an end drops one past. An end built
    before the bearing hands it on all the same, and its node
    refuses it as what reads as no arrangement.

39. `{"Chemosense": {"ask", "asked": {"words", "most"}, "by", "held",
    "below", "session"}}`: say which of the other end's machine's
    quests say a need's words, as that machine's node answers a
    `Chemosense` at its own socket
    ([Chemosense](the-socket/chemosense.md#chemosense)). `asked` is
    that ask, key for key, and the answering end holds it to that
    ask's bounds; a key in it the end doesn't know makes the frame
    one it can't read, which it skips. An `of_realm` in it weighs
    nothing: which quests an end is answered of is the answering
    end's to say, by how the asking end stands, and no asking node
    says the key. `by` is who asked the asking
    end's node, in its words, for the answering end's log alone.
    `held`, `below` and `session` say where the asking session
    runs, as a `Hypha`'s do (frame 22), each left out where the
    asking node says none. It is sent only to an end whose hello
    says `chemosense`, and one from an end that never said the word
    is dropped unanswered, since that end couldn't read the answer.
    It is answered by `Started`: `{"Ok": {"Chemosense": {"machines":
    [{"machine", "said"}]}}}`, the node's own answer of its own
    machine's records, `machine` the answering end's own name, or
    `{"Err": why}`.

    Who asks is judged before the answering machine's node hears of
    the ask, by what its link knows and what the ask says and never
    by what the machine holds, so no refusal tells of that. In
    order: the asking end is a worker of the answering machine, a
    machine its node made, a worker beside it whose link proved its
    name as for a `Hypha`, or any other machine its link proves,
    else `HERE answers OTHER a chemosense only over a link it
    proves, for a session the ask names: ask from a session its
    node holds`, or, of a machine that would be one beside, the
    words a `Hypha` it asked is refused in; the ask
    names a hold, or a session that runs in none as a `Hypha`'s
    does, else `HERE answers a chemosense for a session of
    OTHER's that its ask names, and this ask names none`; the
    answering end takes the asking node's word of a hold, as it
    takes a fence that node says (`Senses`, frame 24), else `HERE
    takes no word of OTHER's of the hold a session runs in over this
    link, so it answers it no chemosense`, which a worker beside it
    and a machine proved alone are never told, since no fence
    either said is weighed; and the ask
    keeps its bounds, else the bound's own refusal. Then the end
    asks its node whether that hold, or that session where the ask
    names no hold, reads as here, once, as for a
    `Hypha` (`ReadsAsHere`, The Socket), and only on its yes the
    `Chemosense` itself. A no is answered `HERE answers a chemosense
    for a session of OTHER's as it would for the same session here,
    by the fence HERE's own book of starts wrote for its hold, and
    no hold of OTHER's in that book reads so: WHY`, and any other
    word `HERE's node didn't say whether a hold of OTHER's reads as
    here, so it answers it no chemosense`. So a session the book
    started strict is answered none. A worker asks those beside it
    only where the machine that made it said nothing, and a node
    that hangs from no machine asks each machine its links reach.

    A machine its link proves that is no worker of the answering
    machine, no machine it made and no worker beside it was given
    nothing there: the machine that made this one, and any machine
    where either end is a lasting machine. The end asks its node the
    `Chemosense` with `of_realm` for it, and for no other end, so
    the node reads for it only the quests whose README names its
    realm ([Chemosense](the-socket/chemosense.md#of-the-realm-alone)).

    The node matches as it does at its own socket: a quest that
    keeps its documents home is matched for nobody, whoever asks.
    What the node kept of the quests it read from the machine it
    hangs from is matched for a link's end too, in the one entry
    with its own records
    ([Chemosense](the-socket/chemosense.md#chemosense)).
    The end reads none of its machine's marks, ledgers or READMEs
    for it.

    A link answers one chemosense at a time, and it takes one of the
    two turns quests are answered in, so a quest asked meanwhile has
    a turn. One asked while another is with the node waits for its
    turn, ten seconds at the most, so two a session asks together
    are answered one after the other; one whose turn doesn't come
    in that time is refused `HERE answers OTHER one chemosense at a
    time; ask again`, and one that finds both of the quests' turns
    taken as its own comes `HERE answers OTHER 2 quests at a time,
    a chemosense among them; ask again`. A link takes 30 a minute
    for its node, those that wait among them, so no more than 30
    wait, and one more is refused `HERE answers OTHER 30
    chemosenses a minute, and this is one more; ask again in N s`.
    The node is waited on 25 seconds for both asks
    together, then `HERE's node gave no answer for the chemosense in
    time; ask again`; a node that isn't there or hangs up is
    `HERE's node gave no answer for the chemosense; ask again`, an
    answering that stopped `HERE's answer for the chemosense
    stopped; ask again`, and a link that reaches no node `HERE
    answers no chemosense over this link`. The node's own refusal
    crosses as `HERE's node refused it: WHY`. An answer written
    longer than 32,768 bytes is refused whole, `HERE's answer to the
    chemosense is past what a link answers in one line`, and one of
    more than the node's own machine `HERE's node answered the
    chemosense of other than its own records alone`. The turn is
    held until the answer's line is written.

    The answering end's log says `OTHER asked HERE a chemosense of N
    words, for BY,` and how it went, the same line once a minute, 30
    lines a minute of the asks its node heard and 10 of those
    refused ahead of it, each of which ends on why, as its asker
    was told it. One its node answered ends `, naming ID,
    ID`, the quests the answer's rows name by their ids, five at the
    most, or `, naming no quest`, so which of this machine's quests
    another machine's session was told of is read here afterwards.
    It never says a word asked, a title or a passage, and BY is cut
    to 64 letters.

    The asking node asks the machine it hangs from, once, and the
    workers beside it only where that machine said nothing, each
    once; one that hangs from no machine asks each machine its
    links reach, once. It holds what comes back to an answer's
    bounds before a session reads any of it
    ([Chemosense](the-socket/chemosense.md#chemosense)).
40. `{"Regrow": {"ask", "session", "by", "asker"?}}`: regrow
    `session`, a session the other end's machine keeps the line of,
    as that machine's node regrows one asked at its own socket
    (`"Regrow"`, The Socket). `by` is who asked the asking end's
    node, as that node judged them, `"Person"` or `{"Agent":
    FENCE}`, and `asker` the address of the cell it proved asks,
    left out where it proved none. It is answered once by
    `Started`, with what the other end's node answered: `{"Ok":
    {"Regrew": ...}}` once the session is present there, or an
    error saying why none was regrown, in that node's words. It
    goes over the link between the two machines and by no third:
    the node it is handed to carries none on to another machine.

    An end sends it only to one saying `regrows`; where the other
    end didn't say it, the ask is answered at the asking end
    `OTHER's node is from before a regrow could be asked of it over
    a link, so it was asked nothing: ask it there`, and nothing
    crosses. It is asked once and of no second link: an ask whose
    link dropped before it answered may have ended a hold and begun
    another, so its asker is told that it went and that no answer
    came (The Socket), and nothing asks again by itself. The answer
    is waited on 225 seconds, as long as the other machine's own
    regrow may take and half a minute for the link.

    The other end hands it to its own node's socket, as a
    `"RegrowFor"` request naming the machine that asks as `from`,
    only where something proved which machine asks, the key its
    link came in by or its own node's dial of a line of its SSH
    file; any other is refused in the answering end's own words,
    `HERE regrows a session for another machine only over a link
    something proved the other end of, which this one isn't`, with
    its node asked nothing. Nor does it hand on one that names a
    session past 128 bytes or an asker that is no address, 1 to 32
    letters and digits: `HERE takes no regrow that names a session
    past 128 bytes or an asker that is no address`. A worker of the
    answering machine is refused `HERE regrows nothing for a worker
    of its own: ask it there`, so a worker machine regrows no
    session of the machine that made it; a worker machine beside
    the answering one that something proved is handed on as any
    proved end is. Its log says `OTHER asked a regrow of a session
    here, refused: WHY` once a reason while the link stands, and
    says so. The node judges for itself who hands it the ask, and
    weighs it as a cell's whatever `by` says (The Socket).
41. `{"EndedHere": {"ended": [{"held", "after_ms", "exit",
    "signal"}]}}`: how holds ended on the sending end's machine,
    those the other end's machine's relayed starts began there, told
    so the other end's node, which counted the starts, says each
    ended (`RelayedEnded` and `EndedFrom`, The Socket). Each of
    `ended` is one hold as the sending machine's book of starts
    says it: `held` its id on that machine, `after_ms` how long
    after it was held it ended, and `exit` the code its program
    left with or `signal` the signal that ended it, each left out
    where none was read; 64 holds at the most. It is owed only an
    end whose hello says `ended_here`; each end's does.

    An end tells it, and takes it, only where the other end is
    proved the machine it says or is its machine's worker, which a
    start it relays is let in as whatever proved its link: how a
    hold ended is said to the machine that relayed its start, and
    is its machine's alone to say. So a start one worker relays to
    a worker beside it is told back over their own link, through no
    third machine.

    The sending end asks its own node how the holds the other
    machine relayed ended (`RelayedEnded`) as it says its presences
    and at each keep, no oftener than each 45 seconds and one ask
    at a time, so a link at rest asks once a minute. It sends the
    answer's `ended` whole where that holds an end this link hasn't
    sent, and once more at its next ask, since the node that counted
    a start keeps an end only once the start has landed in its
    book; then nothing until its node says another, so a link at
    rest sends none. An answer says the holds of the 64 newest
    starts at the most, so a hold that ends once 64 the same machine
    relayed later have ended is sent to nobody, and the node that
    counted its start says no end of it.

    Where the other machine dialled the link, the end runs apart
    from its node and asks at the node's socket, which answers only
    an asker it proves the end of its link with that machine. On a
    machine whose sessions run as the node's own account it proves
    none, so such an end is refused. An end whose node can't read
    the ask, or answers it with an error, asks no more while the
    link stands; one whose node is away or slow asks again at the
    pace. An end its node keeps in its own process reads the book
    of starts its node handed its links, and asks nothing where it
    handed none. Each way an ask found nothing is said once a link:
    `HERE's node can't say how the holds OTHER relayed to it ended,
    so OTHER is told none: WHY`, ending `; this link asks no more`
    where it asks no more.

    The end that hears one gives it to its own node: as `EndedFrom`
    at the node's socket, saying the machine that told it as
    `from`, where it runs apart from its node, and to the book its
    node handed its links where the node keeps it. It gives the
    last telling it took, one at a time: each is a whole answer, so
    the last says all an earlier one did but those past its 64. One
    from an end it wouldn't tell is dropped, `OTHER told how holds
    ended on it over a link that neither proves its name nor reaches
    a worker of this machine's, so they are dropped`; one past the
    bounds a node holds a telling to is dropped whole, `OTHER told
    how holds ended on it in a telling that is dropped whole: WHY`;
    and so is one heard where the end reaches no node, `OTHER told
    how holds ended on it, which this end has no node to give, so
    they are dropped`; each said once a link. Where its node's book
    keeps less than the whole of a telling, the log says `how holds
    ended on OTHER, as it told, isn't kept whole by this machine's
    book of starts: WHY`, once for each cause that differs from the
    last said. Nobody waits on one: it is heard ahead of the shares
    before it, it crosses no link with the machine that keeps
    copies, and a body that can't be read is let go as an `Away`'s
    is.
42. `{"Got": {"ids"}}`: the ids of lines the sending end's machine,
    a worker, kept that it heard over another link, as a worker
    beside it sends it a line by their own link. It is a worker's
    word of what it holds and proves nothing of what a line says. A
    worker says it to an end that is no worker to it, of each such line
    once as its link passes the line over, 512 ids a frame at the
    most and never none, past its first catch-up, since its `Have`
    named what it held before; and only to an end whose hello says
    `got`. The end that hears it, where it reached the sender as a
    worker, notes each id as a line that machine holds: it sends no
    copy of it and holds none back for it (frame 3). An id longer
    than 255 bytes is passed over, and a frame of more than 512 is
    dropped whole, which its log says once a link. From any other
    end the frame is let go. A worker that names a line it lacks
    keeps that line from itself and from nobody else.
43. `{"Uses": {"ask", "sessions"}}`: say what each of `sessions`
    uses on the other end's machine, by its id, answered by
    `Started` with `{"Uses": {session: uses}}`, each `uses` what
    that machine's node says in its list of the sessions (`uses`,
    The Socket), or an error saying why not. It changes nothing
    there. A figure that moves at each reading rides no presence,
    no patch, no watch and no record, so this frame alone brings
    one across, and it is sent only when an asker at a node's own
    socket asks (`UsesOn`, The Socket): nothing crosses for it
    while nobody asks. The answer crosses only for ids the asked
    end's own node holds as its machine's, in a hold of their own
    that runs in a scope named for it; every other id is left out,
    one of no session there and one of another machine's alike.
    An end hands the ask to its node on the terms of frame 31:
    only where something proved which machine the other end is,
    `HERE says what sessions use here only over a link something
    proved the other end of, which this one isn't`, and only where
    it names no more than a node answers of, `HERE takes no ask
    what sessions use that names more than 256 of them or one past
    128 bytes`. An end with no node beside it answers `HERE runs
    beside no node to ask what sessions use`; one whose node
    couldn't be asked, or went before it answered, says so, which
    says nothing of what any uses. It asks its node of its own
    machine by that machine's name, never by a word of the asker's,
    so its node asks no third machine. Its log says `OTHER asked
    what sessions use here, refused: WHY; said once a reason while
    this link stands`, each of the three reasons once a link, and
    says nothing of an ask it handed on. An end sends it only to
    one saying `uses`; where the other end didn't say it, the ask
    is answered at the asking end that its mycelium is too old to
    say what a session uses there, and nothing crosses. A link the
    other machine dialled carries one where it said `uses` as it
    connected. The asking node dials nothing for it and waits for
    no link, and the answer is waited on thirty seconds; an ask
    whose link dropped before it answered is not asked again.
44. `{"SwearBy": {"key"}}`: the key the receiving end's machine
    swears its carries by (frame 45), 64 hex digits. The machine
    that made a worker says it, over its own dial of a worker it
    held to its name before the worker said one, and only to an
    end whose hello says `swears`, once as the link opens and
    again where the key changed. It holds a worker so where a make
    of its node's booked the name, or where its dial by a
    provider's program is at a place that is the name. A program's
    way at another place, a line of the SSH file, a key and a
    hello hold a worker to no name before it says one, and such a
    worker is said no key. For a name a make booked, the key is
    that machine's one secret hashed with the worker's name and
    the way its dial reached the worker over: the file name of the
    program that made the worker, a space and the place its make
    said. So it keeps nothing of a worker beside its book of makes
    and reads the word of one long gone, and a machine made again
    under a name at another place is said another key. For a name
    no make booked, at a place that is the name, the key is that
    secret hashed with the worker's name alone, derived under
    other words than a make's key is, so no make's key of a name
    is the key of that name alone. A node books none of the
    machines a line of its ways names, so once such a worker is
    gone it keeps no way to read, and that key alone says it held
    a worker to the name. The secret is the file
    `sworn-secret` of its node's state, its account's alone to
    read, drawn from the system's random source as the first key
    is asked for. A machine that lost its secret makes another,
    says each worker a new key at its next dial, and takes no line
    sworn under the old, whichever way the worker that swore it
    was held to its name. The end that hears a key keeps it,
    as the file `sworn-by` of its node's state, its account's alone
    to read, only from the machine kept as having made its own
    (`made-by`, A Shared Quest), over a link a key a hand pinned
    proved; any other end's is let go, which its log says once a
    link. A key is written to no log, told to no watch and relayed
    by no end.
45. `{"Sworn": {"carries"}}`: the lines of carries a made machine
    swore to, each `{"from", "to", "quest", "session", "at",
    "sworn"}`: the machine a session left, the one it went to, its
    quest's id, the session's id, when its node told of the carry,
    and the hash of those five under the key of the machine it
    left (frame 44), as 64 hex digits: each word's length in eight
    bytes, least first, and then the word, in that order. Only to
    an end whose hello says `swears`. A made machine that keeps a
    key swears the made machine beside it, one a pinned key proved,
    a line of each carry its node told of that left it for that
    machine, its session gone and nothing refused, 32 at the most,
    first as there is one and again as they change. The machine
    that hears them, where both are worker machines, neither made
    the other and a pinned key proved the sender, keeps them
    under the sender's name (`sworn/<machine>` of its node's
    state) where each names the sender as `from` and itself as
    `to`. Each takes the place of the line it kept of the same
    quest; it keeps 32 of one machine and 64 of all, for six hours
    and for as long after as it holds some of the quest, and none
    of a quest a person took back from that machine there. Lines
    past either count, or with one among them that is no such line,
    are dropped whole, which its log says once a link. A line kept
    is nobody's word there: it lets no arrival, no run and no read.
    A made machine tells the end kept as having made it the lines
    it keeps so: as each link opens, even where it keeps none, and
    at the catch-up after they change. That end keeps them under
    the made machine's name (`sworn-told/<machine>`) where it held
    that machine to its name before the machine said one, which is
    where it says a key (frame 44), and each line names that
    machine as `to`, 64 at the most, in place of what it told
    before. Any other telling
    is dropped whole, which its log says once a link, and what a
    machine told over one link is let go as the next under its
    name opens. What its node gives by them is in Carrying a
    Quest. From any other end the frame is let go.
    A line a made machine tells the end kept as having made it,
    and no line it swears a made machine beside it, says one key
    more where the record of that carry's arrival on it says how
    the carry landed: `"landed": {"at", "whole"}`, when the
    record was written, as the line's `at` writes a time, and
    whether it came whole, its scratch laid with nothing needed
    left, as `timings --moves` reads a record (Carrying a Quest).
    It says none where the record is absent, says `arriving` or
    no `whole`, or says an `at` before the line's `at`: a record
    names no carry, and that one is an earlier carry's, so a
    clock ahead on the machine a session left costs a carry its
    word and never gives it another's. Once a line has its word
    a record that says another `at` is a later arrival's, and
    changes nothing said of the line. The key is outside
    the hash and sworn by nobody: the made machine's bare claim
    of a file a session of that quest can write. That machine
    looks at the record of each line it tells, so at 64 files a
    telling at the most, and reads one, 1 MiB at the most and
    following no link, only where its size, the time it was
    written or its number in its folder moved since it last
    read it; a record that is absent is looked for at every
    telling, and one it said `false` of is looked at at none. A
    `false` takes the place of a `true` it said and a `true`
    never that of a `false`, since a record that says nothing of
    a scratch reads as laid until the scratch is laid late. The
    end that keeps a telling keeps each such word apart from the
    lines, under the made machine's name (`landed-told/<machine>`
    of its node's state), as the line's five words and the key:
    only of a telling it kept, of a line that names that machine
    as `to`, with an `at` that reads in 64 bytes at the most, at
    the line's `at` or after it, and a `whole` that is `true` or
    `false`. A `landed` that reads
    otherwise costs the key alone, and its line is kept; so does
    a word its node can't write, which its log says once a link.
    The first word it hears of a carry stands, but that `false`
    takes the place of `true`; a telling without the key, or of
    none, takes no word away, and the file is written only where
    a word is new or turned `false`, whole and moved into place
    with no sync, since a word lost in a crash costs one move
    its landing and nothing else. It keeps 200 carries of one
    machine, each name 100 bytes at the most, the oldest ordered
    going first, and as it writes one machine's file it lets go
    of the files last written more than seven days before, 64 at
    a write. Nothing is given, let go, settled, counted or
    stopped by a word kept so: `timings --moves` alone reads it,
    when it is asked. An end from before the key keeps the line
    and reads past the key.
46. `{"Sessions": {"ask"}}`: say the other end's machine's own
    sessions, answered by `Started` with `{"SessionsOn":
    [session]}`, what that machine's node answers of its own
    machine at its socket (`SessionsOn`, The Socket), or an error
    saying why not. It changes nothing there. A node is told
    another machine's sessions cut to what routing reads, so what
    says whether one may be moved off its machine is whole on that
    machine alone, and whatever would move one asks its node. The
    answer says who each session is and how it stands, by kinds and
    instants, and none of a session's words.

    An end hands the ask to its node only where something proved
    which machine the other end is, the key its link came in by or
    its own dial of a line of its SSH file: `HERE says of its own
    sessions only over a link something proved the other end of,
    which this one isn't`. Nor does it hand on the ask of an end
    it hears as a worker unless its own machine declares itself
    one: a worker reads the sessions of a machine that is none by
    what its link tells it already, and nothing a worker runs asks
    such a machine for more, so `HERE says of its own sessions to
    a worker only where it declares itself one; ask on HERE
    itself`. One ask is with its node at a time over a link, since
    each answer is the node's whole listing and the other end
    chooses how often it asks: a second meanwhile is answered `HERE
    answers one ask of its own sessions at a time over a link, and
    one is with its node; ask again`. An end with no node beside it
    answers
    `HERE runs beside no node to ask of its own sessions`; one
    whose node is from before the ask answers `{"SessionsOn":
    "older"}`, which is no refusal and tells whoever asked that
    nothing was asked of that node; one whose node couldn't be
    asked, or went before it answered, says so; one whose node
    took the ask and answered nothing in thirty seconds says `HERE's
    node took an ask of its own sessions and answered nothing in
    30 s, so none is said; ask again`, and the next ask is handed
    on; and one whose
    node's answer is written past 512 KiB sends none of it, `HERE's
    answer of its own sessions is past what a link answers in one
    line, so none of it is said`. Each says nothing of any session.
    Its log says `OTHER asked of this machine's own sessions,
    refused: WHY; said once a reason while this link stands`, each
    of the first four reasons once a link, and says nothing of an
    ask it handed on.

    An end sends it only to one saying `sessions`; where the other
    end didn't say it, the ask is answered at the asking end that
    its mycelium is too old to answer of its own sessions, and
    nothing crosses. A link the other machine dialled carries one
    where it said `sessions` as it connected. The answer is waited
    on as a steer's is, thirty seconds, and an ask whose link
    dropped before it answered is not asked again: its asker reads
    a silence as sessions unread, which stay where they are.
47. `{"Settle": {"ask", "session", "tree"}}`: let go now the trees
    a carry of the other end's machine left there of `session`,
    which runs on the sending end's machine, or the one `tree`
    alone, as its whole path there and left out for every tree. It
    is answered by `Started` with `{"Settled": {"trees", "scratch",
    "let"}}`, what that machine's node says became of each
    (`SettleAsked`, The Socket), or an error saying why none was
    let go. A session asks it through its own machine's node ([A
    Session Asks the Machine It Left to
    Settle](carrying-a-quest.md#a-session-asks-the-machine-it-left-to-settle)).
    An end hands the ask to its node, naming as `from` the machine
    its link proved and never a word of the frame, only where
    something proved which machine the other end is, the key its
    link came in by or its own dial of a line of its SSH file:
    `HERE lets a carry's trees go as asked only over a link
    something proved the other end of, which this one isn't`. Nor
    does it hand on one that names no session, a session past 128
    bytes, or a tree by no whole path or past 4096: `HERE takes no
    ask to settle that names no session or one past 128 bytes, or a
    tree by no whole path or one past 4096`. An end with no node
    beside it answers `HERE runs beside no node to let a carry's
    trees go as asked`; one whose node couldn't be asked, or went
    before it answered, says that some trees may be gone and others
    kept, and to ask again. Its log says `OTHER asked that a carry's
    trees be let go here, refused: WHY; said once a reason while
    this link stands`, each of the three reasons once a link, and
    says nothing of an ask it handed on. An end sends it only to
    one saying `settles`; where the other end didn't say it, the
    ask is answered at the asking end, `OTHER runs a node from
    before this ask, so it was asked nothing and let no tree go; ask
    again once its node starts on a build that holds the ask`, and
    nothing crosses. A link the other machine dialled carries one
    where it said `settles` as it connected. The answer is waited
    on two minutes, since the node asked runs a program that takes
    each tree's lock and removes the tree. The ask is made once: it
    is put to no second link where the first dropped it, and
    nothing asks it again, since a settling begun runs to its end
    there whether or not its answer comes, so its asker is told
    that it may run there yet.
48. `{"JoinBack": {"ask", "machine", "held", "token"}}`: join back
    the window that waits on the sending end's machine by `token`
    (`<token>.back`, A Held Session) to the session held as `held`
    on `machine`. It is answered by `Started` with
    `{"JoiningBack": {"from"}}` once the other end's node has started
    a stream to that window, or an error saying why it starts
    none. No byte of a terminal crosses the link, since a node's
    one thread stalls too long for a keystroke's pace: the node
    asked starts a stream of its own beside the link, by the way
    it dialled the link (`JoinBack`, The Socket). So only the end
    that dialled a link hands the ask to its node: `HERE joins a
    window back only over a link it dialled itself by a way that
    keeps the name of the machine it reaches, which this one
    isn't`. It hands on none for a worker, which is weighed first,
    `HERE joins no window back for a worker, which is lent and
    opens no session's window: open it from a machine of the
    person's own`, and none where nothing proved which machine the
    other end is, `HERE joins a window back only over a link whose
    far end is proved, and this one's isn't`, as a provider's
    program's way proves none. A word of the node's start proves
    the far end that says that name and pins no key, so over it
    alone none is handed on either: ``HERE joins a window back
    only over a link a line of its SSH file proved the other end
    of, and the name it dialled is all that proved this one; join
    it by the words `mycelium sessions` gives``.
    Each word of the frame is a word of a command the stream runs,
    so one shaped as other than a machine's name, a hold's id and
    sixteen digits of lowercase hex is refused: `HERE joins a
    window back only by a machine's name, a hold's id and a
    window's token, and was given words shaped as none of them`.
    The end hands its node the ask with the machine its dial
    reached as the one it comes from, never a word of the frame.
    An end with no node beside it answers `HERE runs beside no
    node to join a window back`; one whose node couldn't be asked,
    or went before it answered, says `HERE's node couldn't be
    asked, or went before it answered, so no window is joined
    back` and why. Its log says `OTHER asked to
    have a window joined back, refused: WHY; said once while this
    link stands`, the first refusal alone, and says nothing of an
    ask it handed on. An end sends it only to one saying
    `joins_back`; where the other end didn't say it, the ask is
    answered at the asking end that its mycelium is too old to join
    a window back, and nothing crosses. A link the other machine
    dialled carries one where it said `joins_back` as it
    connected. The answer is waited on thirty seconds, and the ask
    is made once, of no second link: a window that isn't joined
    falls back to the words `mycelium sessions` gives, or is opened
    again.
49. `{"LayAhead": {"ask", "quest", "session", "fence", "drop"}}`:
    lay the pass ahead of `session`'s scratch of the hypha
    `quest` whose parts lie on the other end's machine, where that
    session will land and which it runs in `fence` on the sending
    end's machine; or with `drop`, left out where it isn't asked,
    take that pass away and lay none. It is answered by `Started`
    with `{"LaidAhead": {"pass", "no_scratch", "whole_next",
    "dropped", "files", "bytes", "why", "trees"}}`, what that
    machine's node says came of it (`LayAheadAsked`, The Socket),
    or an error saying why nothing ran. A node asks it for a
    session that runs on its machine ([A Node Asks the Landing
    Machine to Lay a Pass
    Ahead](carrying-a-quest.md#a-node-asks-the-landing-machine-to-lay-a-pass-ahead)).
    An end hands the ask to its node, naming as `from` the machine
    its link proved and never a word of the frame, only where
    something proved which machine the other end is, the key its
    link came in by or its own dial of a line of its SSH file:
    `HERE lays a pass ahead as asked only over a link something
    proved the other end of, which this one isn't`. Nor does it
    hand on one whose hypha or session isn't a folder's name of 128
    bytes at the most: `HERE takes no ask to lay a pass ahead that
    names no hypha or session, or one past 128 bytes or by a word a
    folder can't be named by: name both, each a folder's name of
    128 bytes at most`. An end with no node beside it answers `HERE
    runs beside no node to lay a pass ahead as asked`; one whose
    node couldn't be asked, or went before it answered, says that
    whether a pass was laid isn't known, and to ask again. Its log
    says `OTHER asked that a pass ahead be laid here, refused: WHY;
    said once a reason while this link stands`, each of the three
    reasons once a link, and says nothing of an ask it handed on.
    An end sends it only to one saying `lays_ahead`; where the
    other end didn't say it, the ask is answered at the asking end,
    `OTHER runs a node from before this ask, so it was asked
    nothing and laid no pass; send nothing ahead and carry without
    a pass`, and nothing crosses. A link the other machine dialled
    carries one where it said `lays_ahead` as it connected. The
    answer is waited on with no bound of its own, since a laying
    takes seconds to minutes: it comes when the run there ends, and
    the link's fall ends the wait. An ask its link dropped is asked
    once more where another link reaches that machine as it drops,
    and by its asker again as a link next takes that machine's asks,
    since asked twice it joins the run the first began and lays
    nothing twice.
50. `{"SettleLanded": {"ask", "session", "arrival"}}`: take the
    scratch a carry of the other end's machine left there of
    `session`, which landed on the sending end's machine, on
    `arrival`, that session's arrival file as the sending end's
    machine wrote it: an object of 262144 bytes at the most as it
    is written. It is answered by `Started` with `{"Settled":
    {"trees", "scratch_left", "let"}}`, what that machine's node
    says became of each entry of that scratch (`SettleLanded`, The
    Socket), or an error saying why nothing was taken. A node asks
    it by itself, of a session whose arrival it holds ([A Node Asks
    the Machine a Session Left to Take Its
    Scratch](carrying-a-quest.md#a-node-asks-the-machine-a-session-left-to-take-its-scratch)).
    An end hands the ask to its node, naming as `from` the machine
    its link proved and never a word of the frame, only where
    something proved which machine the other end is, the key its
    link came in by or its own dial of a line of its SSH file:
    `HERE takes the scratch a carry left only when asked over a link
    whose other end is proved, which this one isn't`. Nor
    does it hand on one that names no session or a session past 128
    bytes, or that hands no arrival, one that is no object or one
    past its bound: `HERE takes no ask to take a scratch that names
    no session or one past 128 bytes, or hands an arrival that is
    no object or is past 262144 bytes`. An end with no node beside
    it answers `HERE runs beside no node to take the scratch a carry
    left`; one whose node reads no such ask, `HERE's node is from
    before this ask, so it took no scratch; it is asked again once
    that node starts on a build that holds the ask`; one whose node
    couldn't be asked, or went before it answered, `HERE's node
    couldn't be asked, or went before it answered, so some of that
    scratch may be gone and the rest kept; it is asked again:
    ERROR`. Its log says `OTHER asked that the scratch a carry left
    here be taken and was refused, said once a reason while this
    link stands: WHY`, each
    of the three reasons once a link, and says nothing of an ask it
    handed on and never an arrival. An end sends it only to one
    saying `settles_landed`; where the other end didn't say it, the
    ask is answered at the asking end, `OTHER runs a node from
    before this ask, so it was asked nothing and took no scratch; it
    is asked again once its node starts on a build that holds the
    ask`, and nothing crosses. A link the other machine dialled
    carries one where it said `settles_landed` as it connected. The
    answer is waited on thirty minutes, since the node asked runs a
    program that removes what may be tens of gigabytes in a great
    many files. The ask is put to no second link where the first
    dropped it, since a taking begun runs to its end there whether
    or not its answer comes; the node that asked asks again by its
    own count.
51. `{"Moves": {"ask", "hours"}}`: say the moves the other end's
    machine holds a line of over the last `hours`, answered by
    `Started` with `{"Moves": {"by", "line", "moves",
    "left_out"}}`, what that machine's node answers (`MovesFor`,
    The Socket), or an error saying why none is said. It changes
    nothing there, and neither end keeps, counts or reads anything
    for it between asks. A worker machine's node sends it to the
    machine that made it when a session there asks for the hour's
    moves ([A Worker Machine Asks for the Hour's
    Moves](carrying-a-quest.md#a-worker-machine-asks-for-the-hours-moves)),
    and at no other time. The lines name each machine of the realm
    and each session moved, so an end hands the ask to its node
    only for a worker machine it dialled, as a worker's run is
    taken: `HERE says the moves it holds only to a machine it
    made, over the link it dialled to it, which this one isn't; ask
    on HERE itself`. It names as `from` the machine its link
    proved and never a word of the frame, so only where something
    proved which machine the other end is: `HERE says the moves it
    holds only over a link something proved the other end of,
    which this one isn't; ask on HERE itself`. `hours` is from 1 to
    336 and any other is refused whole, `HERE says the moves of 1
    to 336 hours, and was asked for N: ask for hours within that`.
    An end with no node beside it answers `HERE runs beside no node
    to ask of the moves it holds`. One ask is with the node at a
    time over a link, since the other end chooses how often it
    asks: `HERE answers one ask of the moves it holds at a time
    over a link, and one is with its node; ask again`. The node has
    thirty seconds, past which `HERE's node took an ask of the moves
    it holds and answered nothing in 30 s, so none is said; ask
    again`; an answer of more than 131,072 bytes as JSON is passed
    on to nobody, `HERE's answer of the moves it holds is past what
    a link answers in one line, so none of it is said; ask of fewer
    hours`; and a node from before the ask is said as an end from
    before it is, below. The log says `OTHER asked of the moves
    this machine holds, refused: WHY; said once a reason while this
    link stands`, each of the five reasons once a link, and says
    nothing of an ask it handed on. An end sends it only to one
    saying `moves`; where the other end didn't say it, the ask is
    answered at the asking end, `OTHER runs a node from before this
    ask, so it was asked nothing of the moves it holds`, and
    nothing crosses. The answer is waited on thirty seconds. The
    ask is made once: it is put to no second link where the first
    dropped it, since its asker reads a silence as nothing read and
    says what its own machine holds. It crosses no link with the
    machine that keeps copies.

Two ends of one `version` link whichever of them is newer, for as
long as each change keeps to three rules. A new field is optional, so
an end older than it reads the frame without it, and an end newer
reads a frame that lacks it. A new frame, or a new kind within one, is
sent only to an end whose hello says it knows of it, as each flag
above says. And after the first frame, an end skips a frame of a kind
it doesn't know, or a `Share` of a kind it doesn't, saying so once a
link for each of its first eight kinds, rather than ending the link.
A frame of a kind it knows whose body it can't read still ends the
link, as a hello it can't read does, a line that isn't JSON or holds
no frame's shape, and a frame naming its kind twice: such a frame may
be the answer an ask waits on, which only the link's drop then
answers. An `Away`, a `Back`, a `Bidding`, an `Arrangement` and an
`EndedHere` are the five known kinds let go so, each said once a
link at the most, since no ask waits on any.
A link that skipped a share may have missed a file it names,
so it never takes the other end's `HandedOver` as holding all it said.
A change that can't keep
to the rules, as one changing what a frame means would be, raises
`version`, and ends of two versions are refused, saying which to
update (Membership, below). An end older than skipping ends the link
at any frame it can't read, so the rules hold fully only between ends
that skip.

Only one link joins two machines, and whichever dialled first holds it,
so each end carries what its own node asks of the other machine: starts,
steers, updates, carries, ends, lends, quests and runs, and takes
from the dialling end only. The
dialling end runs in its node and takes them there. The dialled end runs
in a process SSH started, outside its node, so it holds a `Carry`
connection to its node's socket (see The Socket), asked again half a
second after it ends or while the node can't be reached, and, each
time its node refuses to let it carry, after twice the wait before,
from a second up to thirty. SSH starts it in a
plain login, whose environment needn't be the one its node's unit
named, so before it says hello it asks that socket where its node
keeps its folders (`Keeps`, The Socket) and keeps those: its steers,
parked and held sessions, mesh, state and what it shares, sharing
nothing where its node says no `shares`. A folder it is told itself
(`--mesh`, `--steer`, `--state`) stands. A node from before the ask
leaves it the folders its own environment places, as every link had
then. It asks only a socket in a folder its own account alone can
enter, as a node's is made, since a login naming no runtime folder
looks in the temporary one. Where no node serves there yet it looks
again every quarter second for up to twenty seconds, under the thirty
its dialler waits on a hello, since a worker machine's link can come in
before its node serves and a link ended before its hello is dialled
again up to ten minutes apart; its node's answer is waited on for what
is left of those, and so is its realm (What Is Kept). A node that
answers has recorded its realm and its name, so only a link told a state
folder of its own waits on either. Where no node serves by then, or the
node answers nothing, refuses, or says a folder that isn't whole from
the root, the link ends saying so, having said no hello, and its dialler
dials again. Its node
joins a session there, or one it started, over the way its own dial to
that machine reaches it, or else over SSH by the machine's name.

Three seams shape a link:

- **Dialling** (`link::dial::Dial`): how a machine reaches another's
  end, and how a terminal here runs a command there. SSH (`--ssh`): the
  other end is `mycelium link` run there, over the SSH session's pipes,
  and SSH has proved which machine it is. A machine's link key may be
  pinned in the other's `authorized_keys` to `mycelium --realm REALM
  ssh --from NAME`, which reads what was asked from
  `SSH_ORIGINAL_COMMAND` and runs only `mycelium link --realm REALM`,
  `mycelium --realm REALM attach ID` (or `holds ID attach`, as it is
  spelt now), `mycelium --realm REALM attach --host HOST --session
  ID`, which may end `--by person` or `--by agent`, or
  `mycelium --realm REALM attach --on MACHINE ID`, each in
  plain words; the last joins a session held on another machine
  through this one, for the machine that made this one, or for one
  whose key a hand pinned here where this machine keeps no maker
  and its node joins that session by a provider's program ([A Held
  Session](a-held-session.md#a-held-session)). The `--by` word says
  whose the view asked on the other machine is, and is the word of
  whatever holds that machine's key: said an agent's, the command
  joins the host and tells this machine's node of no join, so that
  view is counted by none; said the person's, or left out, it tells
  the node as it did. The command reads it and nothing of mycelium's
  says it yet, since a command from before this refuses words that
  end so. An attach of a held session, in
  either spelling or with `--on`, may end `--viewers NAMES`, the
  features the asker's viewer draws itself, a comma between them:
  the word of whatever holds that machine's key, so held to the
  shape an attach holds its own viewer's list to (8 names at most,
  none said twice, each 1 to 32 ASCII lowercase letters, digits and
  dashes, and none of `edit`, `suspend` and `direct`) and refused
  whole where it breaks it. The command holds the list to that
  shape and says it to nothing, and nothing of mycelium's says such
  words until every machine's command reads them, since one from
  before refuses words that end so. A word that begins with a dash
  is taken as no hold's id. A line written from a way another
  machine passed on, rather than by a hand, sets
  `MYCELIUM_FROM_A_WAY` in what it runs, to any word or to none, as
  `env MYCELIUM_FROM_A_WAY=1 mycelium --realm REALM ssh --from NAME`
  does: the key is then pinned by that machine's word, and its link
  is asked nothing of how NAME's take went (`Stood`, below), which
  its end says on its error output as it opens, so the node that
  dialled reads it in its own log: `NAME's link here came in by a
  key pinned to that name from a way passed on to HERE, which is the
  word of whichever machine passed it on: NAME is asked nothing of
  how its take went over it`. Nor is NAME taken over it as the
  machine that made this one, whatever this machine's record names:
  the maker's own key a hand pinned. So its hello's `releases` is
  taken as unsaid ([A Shared Quest](a-shared-quest.md#a-shared-quest)), no start or
  run asked over it is said `made`, no carry `proven`, and a brake
  is refused, `HERE
  lays and lifts its mark only at the word of the machine that made
  it, over a key a hand pinned to that machine's name: the key that
  let NAME's link in was pinned from a way passed on to HERE, which
  is the word of whichever machine passed it on`. A build from before
  the variable reads past it, and one that went back to such a build
  holds none of this. Where the word is one a machine may be named
  by, an ASCII letter and then ASCII letters, digits and `-`, as in
  `MYCELIUM_FROM_A_WAY=MAKER`, it names the machine the way was
  heard from, and what writes the line writes that name, or `1`
  where it names none. The name is read for two things. Where it is,
  letter for letter, the machine this one's record of its maker
  names, laid as the machine was made and not kept on an end's
  first word, NAME's node is heard under its machine's name
  (below, where a worker's lines are taken), the maker's word of a
  machine it made being what its own dial of it is. And it says which
  record the key's way is looked for in, which decides whether a way
  NAME passes on is kept (`Ways`, above), where a line that names none
  leaves that to whatever record stands but a maker's kept on an
  end's first word, which bears out nothing the end of such a key
  passes on. All above holds of such a key as of
  any way's. A build from before the name reads any word as set.
  Nor is a session on another machine opened
  through HERE for it ([A Held Session](a-held-session.md#a-held-session)): `attach
  --on` is served to the machine that made this one, and of what a
  provider's program reaches, on a machine none made, to a key a hand
  pinned, neither of which a way's key is, so it is told that this
  machine opens one for its maker alone, and why
  is kept among the keys refused, `this machine opens a session on
  another only for the machine that made it, and NAME's key here was
  pinned from a way passed on to this machine, which is the word of
  whichever machine passed it on: it is read as that one only over a
  key a hand pinned`. An attach by a hold's id, or within a pi host,
  is answered over such a line as over any: a worker machine joins a
  session on the machine beside it by those, under its own link key,
  where its maker asks through it. A line for a machine that keeps
  copies of the quests shared with it, for this one to read a quest's
  open view from where the machine it hangs from is asked nothing or
  says nothing ([The Worker
  Socket](the-socket/the-worker-socket.md#the-worker-socket)), says so
  in the words it runs, as `mycelium --realm REALM ssh --from NAME
  --keeps-copies` does, which its end says on its error output as it
  opens, so in the log of the machine that dialled: `NAME's link here
  was started with the word that NAME keeps copies of the quests shared
  with it: the word of whoever started this end as NAME's, as a line of
  HERE's file of keys does`. It is read in those words alone, and
  nothing in what the end is run with says it; a build from before it
  refuses the words, so such a line lets nothing in there, a link or an
  attach, and whoever dialled reads only how the command is used. A line
  that says a way is a way's whatever else it says, and says so, `NAME's
  line here says both that NAME keeps copies of the quests shared with
  it and that its key came from a way passed on: a way's key is never
  read as that of a machine that keeps copies`. No machine says it in
  its hello or in what it declares. It is the word of whoever starts
  this end as this machine's node's account: whoever writes its file of
  keys; a program that carries the link itself ([A Shared
  Quest](a-shared-quest.md#a-shared-quest)), whose words are as strong
  as whatever let its caller reach that account and no stronger; and any
  command run as that account that reaches its node's socket, which is
  every session no fence keeps from it where sessions run as the node's
  account, and none where they run as an account of their own, as on a
  worker machine. The word is that link's alone, by the key that let it
  in, and never the name's: it stands from when the end starts until
  that link ends, whatever the file of keys says by then, so a word
  taken off a line is gone once the link it let in ends and not before,
  and a link that takes that one's place under the same name says it for
  itself or not at all. The end says it to its node as it asks to carry
  what the node asks of NAME (`copies`, in [The
  Socket](the-socket.md#the-socket)'s `Carry`), and the node says in its
  own log, each time it takes such a link, `mycelium: NAME's link here
  says it was started with the word that NAME keeps copies of the quests
  shared with it, for as long as this link stands: a node that hangs
  from a machine other than NAME asks NAME for a quest's open view where
  the one it hangs from gives no answer, and asks none where the link of
  a second machine, other than the one it hangs from, says the word`,
  ending `; the link of OTHER says the word now too` where one does. The
  line says what a node does with the word whatever this one hangs from,
  since the link's side of a node knows nothing of that. A link the node
  keeps in its own process never says it. One thing reads it: a node
  that hangs from a machine, for a quest's open view and nothing else.
  That link admits only NAME, since the key proved it, and refuses an
  end saying it is another; anything else asked is refused, said to the
  asker, and kept as a JSON line in `refused-keys.jsonl` in mycelium's
  folder: the name its line gives as `from`, to its first 200
  characters; what was asked to its first 512, beside its whole length
  as `asked_chars`; and why, whole where it is no longer than 2048
  characters and else what opens it and what ends it, 2048 in
  all with `[cut]` between, a space on each side of it, beside
  its whole length as `why_chars`, which passes 2048 only
  where why was cut. A refusal says what was asked at one end of why
  and the reason at the other, so both ends are kept. Each of
  the three is so cut and then kept with each control
  character, line or paragraph separator and format character
  in it escaped as a refusal says it, so one may run past its
  most by its escapes, and each length is of the words as
  they came. A line kept by a build that did not yet escape
  them holds such characters as they came, as does any line
  such a build keeps after; no line once kept is written
  again, so the file may hold them whichever build runs now.
  Whoever would be rid of such lines moves the file away or
  removes it: mycelium reads it only to keep a refusal like one
  of the hour before from being kept again, so the next refusal
  kept makes the file anew, and one so paced may be kept once
  more. The
  folder is made where it is not there yet, its account's
  alone to read.
  A node that such a machine dials may be told its name, alone, in
  `--copies-link-in NAME`, given once: the name that machine says
  in its hello, held to the letters and the length that
  `--ssh-keeps-copies` holds its own to, or the start line is
  refused. Then a far end that says NAME, letter for letter, is
  let in only by a link that came in by a key whose line, a
  hand's and not a way's, says NAME keeps copies; over any other
  way, and in other letters, it is refused as a node that dials
  that machine refuses it, and the refusal is kept as there. A
  far end let in by such a line that says another name is refused
  too, so a line that gives the word to another name makes no
  plain link of it; and one let in by such a line for another
  name that says NAME is refused as the name is asked, kept as
  those are, with nothing kept under NAME. On that one link no
  record of NAME is kept:
  what it says of its machine is heard and put nowhere, so
  placement and carries, which go by the records a store holds,
  find no machine of that name, and no word that lists machines
  lists it. Nothing of what it says of its machine is kept at
  this end, as nothing is at the end of a node that dials
  that machine; and each session an earlier link kept here as
  NAME's is let go as the link is let in, said once with how
  many, and one that can't be let go is said too. Nothing
  crosses that link but what is named here.
  This end says its hello, what its machine is, and a quest's
  open view its node asks of NAME; every frame of another kind
  is held back where the link's frames are written, so NAME is
  said nothing of a session, a message or a quest but the id
  of the quest asked and who asked it. No line leaves over
  that link, so its end, which runs apart from its node, says
  to it nothing of how lines fare and marks no link as
  standing apart, and the node tells a sender whose line
  reached nobody as it would with no such link; nor does the
  log say that lines are sent NAME where NAME says a person
  works at it. It takes
  NAME's hello, what NAME says of its machine, and NAME's answer
  to such an ask: an answer to no ask this end has out is let
  go, and one that is neither a quest's record nor a refusal is
  let go with its asker told so. A refusal NAME answers is said
  on to its asker as NAME's own words and no more: their first
  200 characters, each control character escaped, with words of
  this end's before and after them, so they open and end as
  nothing this machine's node reads a refusal for.
  Every other frame NAME says is
  let go unanswered, the first said in the log with its kind
  and the rest counted as the link ends, so what NAME asks
  starts, runs and carries nothing here and waits out its own
  time. NAME's hello makes nobody here: its word that its way
  in releases this machine is taken as unsaid, and said so.
  Whatever else this machine's node asks of NAME is answered at
  this end and never sent, in fixed words but for the name,
  `NAME is the machine this node is told keeps copies of the
  quests shared with this machine, and is asked a quest's open
  view and nothing else`, ending as a refusal written at this
  end does, so a node asking after a quest counts NAME as not
  asked, and that as no failure of NAME or of this machine;
  any other ask comes back as that refusal. A kind of frame added
  later crosses neither way until it is named among these.
  NAME's own end is as any node's end: it goes on saying what a
  node says into a link that lets it go, a known cost, and
  NAME's own to spare. A record
  an earlier link left of NAME is taken away as the node starts
  and as the link is let in, said once each: `the record an
  earlier link left of NAME is taken away`. One that can't be
  taken away is said, with that the link let in tries again
  and that a link standing from before the start is to be
  ended once, and the link let in writes it back as
  ready no more. As the link is let in
  the log says `NAME is linked as the machine this node is told
  keeps copies of the quests shared with this machine, let in by
  a key whose line says so: no record of it is kept`. Both words
  are needed, the node's start line and the key's line. The
  link's word alone is the word of whoever starts that end and
  leaves nothing out: a node given no such name links that
  machine as any other, its record kept as ready, as a build
  before this one does, and as a node started again without the
  word does from then on, for each link let in after that start:
  a link let in under the word goes on leaving the record out
  until it ends, so going back ends that machine's link once
  too. The word is taken off the start line before a build from
  before this one is run, which refuses a start line that holds
  it. So the start line and the file of keys
  are to be the node's account's or root's alone to write:
  whoever writes either says which machine that is. A node given
  `--ssh-keeps-copies` too goes by that word, says once that the
  other is not taken, and starts, saying too, where the two name
  different machines, that NAME, where it is another machine than
  this one, is then linked as any machine, its record kept as
  ready, and that a link of NAME let in under the word before
  that start goes on leaving the record out until it ends, so
  is to be ended once; one given its own name takes no
  such word and says so. The node says the name to a link that
  comes in as `copies_in`, beside `copies`
  ([The Socket](the-socket.md#the-socket)); beside a node of a build
  before this one, which says none, such a link goes by none. A link
  that came in before its node was started with the word is told
  nothing of it, and keeps what that machine says as ready until
  it ends: where a node first takes the word, that machine's link
  to it is ended once, as the node says where it takes a record
  away at its start. Nothing the machine that dials reads rests
  on `copies_in`.
  One of a node's own `--ssh` destinations may be named as the machine
  that keeps copies of the quests this node shares, with the name that
  machine says in its hello and the one file the key it answers SSH
  with is read from, in `--ssh-keeps-copies NAME=DEST=KNOWN_HOSTS`,
  given once. The dial proves a key in that file and no name, so the
  name is the node's to say: a far end of that dial that says hello
  under any other name is refused, having been said this node's hello
  and no more, and why, with the name it said, is kept as why NAME's
  link was refused. Its name is asked ahead of all else its hello is
  held to, so nothing is kept or moved under the name it said. NAME
  is one a machine's record is kept under, of letters, digits,
  `-`, `_` and `@` and no more than 200 of them, or the
  start line is refused. That one dial reads no configuration
  file, the account's or the system's: it says `-F /dev/null` first of
  all, so nothing applies to it but what its own line says, whatever a
  file could say that an SSH knows and the node never heard of. Then
  it says `StrictHostKeyChecking=yes`, `VerifyHostKeyDNS=no`,
  `KnownHostsCommand=none`, `UserKnownHostsFile=KNOWN_HOSTS`,
  `GlobalKnownHostsFile=/dev/null`, `UpdateHostKeys=no`,
  `CheckHostIP=no`, `NoHostAuthenticationForLocalhost=no`,
  `ControlPath=none` and `ControlMaster=no`, ahead of the three words
  every dial of the node's says of itself and of every `--ssh-option`
  the node was given. SSH takes the first it is told of each, so
  whatever the node's other options say, that dial proves the far
  end's key itself, riding no connection opened before it, and takes
  no key but one a line of that file names: a key found in DNS, by a
  command or in the system's file counts for nothing, none is taken
  unproved for a name that is this machine's own, SSH writes none into
  the file, and one a program read from a provider is no key of that
  file's unless whoever writes the file put it there. Which line of
  the file answers stays SSH's to say: a line that names an authority
  takes every key that authority signed, and a `HostKeyAlias` or a
  `HostName` among the node's options chooses the name the lines are
  matched by. What the dial needs to reach the machine, a jump or a
  port, is said among the node's options, since no file says it.
  What a file tightened for every dial goes unread by this one as
  well, a list of revoked keys or a choice of algorithms: a revoked
  key is named by an `@revoked` line of KNOWN_HOSTS, and the rest is
  said among the node's options. An `@revoked` line answers only
  where its names match the name the dial's lines are matched by, or
  say `*`, and a list of revoked keys kept as a file of its own is
  said by `RevokedHostKeys=FILE` among those options. What a unit
  moves out of the account's SSH configuration for this dial, an
  identity or a jump, it says among them too. The
  words the node gives for a window's join of a session there say the
  ten too, where that dial is the one that reached the machine, and
  read the terminal's own configuration, which names the person's way
  in: a join carries no quest. A window opened before the word was
  given joins on as it was started, and a machine reached some other
  way is joined as it always was. KNOWN_HOSTS is named whole from the
  root, and holds no space, `%`, `$`, `=`, quote or backslash, which
  SSH would read as more than a file's name: a start line that says
  otherwise is refused as any wrong word of it is, and so is one whose
  DEST is none of the node's `--ssh` destinations, saying
  `--ssh-keeps-copies names DEST, which is none of this node's --ssh
  destinations (THOSE): the word holds one of this node's own dials
  over SSH to the keys in a file, and there is no such dial to hold`.
  A node doesn't start where, as it starts, the file is not one it
  takes as its own to read, as a links file is taken and holding no
  more than 1048576 bytes, or holds no line that could name a key,
  saying `--ssh-keeps-copies names KNOWN_HOSTS as the one file DEST's
  key is read from, and WHY, so that dial could trust no key`. SSH
  reads the file again at each dial, so whoever may write it, or the
  folders it lies in, afterwards says which key is trusted. A dial
  whose far end proves no key of the file is kept as one that machine
  turned away, as any dial is, and is dialled again only once that is
  withdrawn or lapses: mending the file alone does not bring it back.
  The same DEST named in a file of `--ssh-file` is dialled once, by
  this dial; a destination spelt any other way, there or among
  `--ssh`, is never held so, whatever machine it reaches. An SSH from
  before 8.5 knows no `KnownHostsCommand` and ends on it, so that dial
  never comes up. A build from before the word refuses a start line
  that says it, so a unit's line says it only where every build that
  unit may start knows it. It is the word of whoever writes the node's
  start line. The link that dial makes, and no other, is the link of
  the machine that keeps copies, whatever name its far end says and
  whatever either end declares: no mark is read or written for it.
  Over it the node's end says and serves every quest the node shares
  in its own right, and of each only what an open view of the quest
  reads: its README, its journey in `JOURNEY.md`, and each `.md`
  file standing in its `plans`, `research`, `briefs` or `reports`
  folder, each held to what a view says. Of a quest whose README
  keeps its documents home nothing is sent, its README among them.
  A file past 256 KiB, one that is no text or holds something
  shaped like a token, and a document whose name is no plain id or
  says a secret stay home, judged by the disk at each look and each
  ask and again on the body about to be sent, which goes whole
  however it was asked for; one deleted is said so by its name
  alone. A quest is said anew as its README changes, so what stayed
  home for the README's word is said once it may be. The log says
  the first such file a link: `FILE of QUEST stays home from NAME,
  the machine that keeps copies of the hyphae this machine shares,
  as an open view would keep it: for what it holds, its length
  among that, or for its hypha's README keeping its documents home;
  so its copy there lacks it or holds it as it last crossed, as
  with any other such file, of which no more is said on this
  link`. A look says a file by what the ledger holds of it, so
  one deleted or written again since the ledger entered it stays
  home until a look has entered what the disk holds: no hash is
  said of a text no look judged. The next look of its quest on
  that link enters it, hashing the file whatever its size and
  time say, and judges it again, so it is said then where a
  view would say it. One that can't be read, then or at the
  look that would say it, is owed until it can be: that link
  tries it again less and less often, to once a minute, and
  its log names the first such file once. The ledger keeps
  what it held of the file, its size and time among it, so
  owing it makes no other link of this machine read it or
  pass it over. One whose size or time moved since the ledger
  entered it is passed over by every link, as any file this
  machine may not read is.
  Where the link ends first, the next link's first
  look finds it parted or unread and owes it again.
  An ask for one gone is answered that it is gone.
  Nothing else of a quest is sent or named: no attachment,
  the daily files of a journey among them, no file in a folder under
  those four, nothing of its scratch, no folder of scratch and no
  clone, not for a name asked, a gate's result or a gift a person
  made that machine beside. A quest shared only for those under it
  is withheld as from any worker, and it is named no machine a
  quest was given or that reaches one. A quest ended here is not
  stopped for what that end says of it or leaves unsaid: only
  another end stops it, by saying it ended there or by naming
  it no longer.
  Nothing that end says of a quest
  is taken or kept, a file, a deletion or a quest it names, and the
  log says so once a link: `NAME, the machine that keeps copies of
  the quests this machine shares, spoke of QUEST, and nothing it says
  of a quest is taken: no file, no deletion and no quest it names, of
  which no more is said on this link`. A file it asks for that no
  open view reads is said once a link too: `FILE of QUEST, asked for
  by NAME, the machine that keeps copies of the quests this machine
  shares, is not sent it, nor is any other file no open view of a
  quest reads, of which no more is said on this link`, a gate's
  file among those, and each line here that says a QUEST or a
  FILE says it by its first 64 letters.
  That end is a
  worker in all a worker is refused: it starts, steers and updates
  nothing here. It is given nothing a worker a provider lent is
  given beside: no gate is answered, no message kept from an
  earlier link is taken up for it, no gift a person made a machine
  of the name it says opens a session to it,
  and the node's store keeps it as no worker, whatever it says of
  its machine.
  What it says of its machine is heard and kept in no record,
  and a record an earlier link left of the name this node was
  told for it is taken away as its link is let in, said once in
  the log where one went; one that can't be taken away is said
  and stands as it was left. So no work is placed on it and no
  session is carried to it where no record stands, there being
  no machine of its name to judge, and what this machine says of
  itself names it in no `stands`. The node holds the name from
  its start line for as long as it runs, and no file tells a
  link of it. A
  link by any other way, dialled or come in, whose far end says
  that name, whatever the case of its letters, is refused,
  having been said this node's hello and no more, and nothing
  is kept or moved under the name: a machine can't both keep
  copies and link plainly under one name. Nor is anything as
  the node dials such a way again: where a way in whose machine
  said that name, or is kept under it, says that machine is
  stopped, or says anything else of it, no record under the
  name is moved and no claim of it is tried, said in the log
  where it is said stopped; and a way pinned to that name
  whose far end says another has why it is refused kept
  under no name. Nor is a machine this node made under
  that name, or finds made in its book under it, linked,
  started again or named a made machine, and one the book
  holds that was one before is one no longer as the node
  starts, or the log says it stays one: a start whose make
  a provider names so is refused and the provider asked to
  release the machine, and one it doesn't release, which
  the log alone says, or the book holds from before, ends
  at its time; each is let go in the book alone, which the
  log says, of one that ends at its time only once the
  book does, whatever the realm lists under the name, with
  no leaving said, no way's name moved under the name and
  no ledger letting go of the name as the node was told it.
  The node's own dials
  go by its start line. A link that comes in is a process of
  its own, told the name by its node as it asks where the node
  keeps its folders, before it says hello; its refusal is said
  to the far end and, as it is refused, kept as a JSON line in
  `refused-keys.jsonl` in mycelium's folder: the name said as
  `said`, and of the key that let the link in the machine its
  line names as `from`, each to its first 200 characters and
  then with each control character, line or paragraph
  separator and format character among them escaped as
  the refusal says it, and
  how the line came by that name as
  `pinned` (`hand`, `way` for a way passed on, or `copies`),
  none of either where no key did. No more than one line is
  kept in an hour for a name and a key so pinned, while the
  earlier line lies in the file's last 64 kilobytes and is not
  dated ahead of now; two links that refuse at one moment may
  each keep one, and a line kept by a build that did not yet
  escape both may hold either name as it came, so a name with
  such a character
  in it may be kept once more in that line's hour. Beside a
  node of
  a build before this one, which says no name there, such a
  link goes by none, so the word is given only where the node
  is of this build or later. A link that came in under that
  name while its node ran without the word is not ended as the
  node is started again with it, and what it says of its
  machine is kept while it stands.
  Nothing crosses that link, either way, but each end's hello,
  what each says of its machine and what each says of a quest.
  No message, no presence and no ask is sent that end, and none
  it says is taken or answered, so an ask it sends waits out its
  own time. The log says the first frame of another kind it
  says, with its kind, and as the link ends how many more of
  each kind were let go. What it says of another kind is let
  go before anything is made of it: no presence's body is
  kept, a patch is counted as a patch and ends no link, and
  nothing it says of a session is weighed. An ask this
  machine's node would put to it is answered here, that it
  is asked nothing, whatever its hello says it carries, in
  words that end `so no quest is asked of it`: a node
  asking after a quest counts it as not asked.
  No line is judged for it or noted
  as sent it, and no session is kept as told it, so the
  `talked` this end says of its machine names no cell, and
  its `links` name no machine. Its `Have` being let
  go, nothing an earlier link kept of it is settled by this
  one, but that each session an earlier link kept as its own
  is let go as the link is let in, said once with how many;
  one that can't be let go is said too.
  As the link is taken
  the log says once `NAME is linked as the machine that keeps copies
  of the quests this machine shares, reached at HOST by a dial that
  reads no SSH configuration file and takes no key but one named in
  KNOWN_HOSTS, which holds N lines that could name a key (PRINTS)
  and which this node's account can write: it is sent what an open
  view of each quest reads and no more, nothing it says of a quest is
  taken, and it is refused all a worker is`. HOST is the machine
  DEST names, its user left out. PRINTS names the first
  four of those lines, each by the kind of its key and the key's
  fingerprint as `ssh-keygen -l` prints it, `ssh-ed25519 SHA256:...`,
  behind `@cert-authority` or `@revoked` where the line opens so, or
  as `a line no key reads from`, then `K more` where the file holds
  more; the line says `can't write` where the account can't, and
  `KNOWN_HOSTS, which isn't taken as it stands now (WHY)` where the
  file is no longer one the node takes.
  More machines over SSH may be named in `--ssh-file PATH`, a
  destination a line as `--ssh` takes it, each dialled with the node's
  `--ssh-option`s and `--remote-command`, so machines beside each other
  link to each other without the node starting again. The flag may be
  given more than once, so each file may have a writer of its own. The
  files are read in the order given, and a destination two of them
  name is dialled once, for the one given first: give first the file
  whose word is to stand, as a worker machine gives the one written from
  its maker's list before the one written from the ways it holds. A
  destination a later file was dialled for stays that file's until it
  names it no longer. Once the file a destination was dialled for
  names it no longer, it is the first other file's that names it at
  that read, its link going on, and the log says whose. A file that
  can't be read then takes none. Where no file takes it its link
  ends, and should a file come to name it, the next read dials it
  afresh. A file that isn't there, or can't be
  read, is said once in the node's log and passed over until a read
  finds it, and holds up no other file's links. Each is read,
  refused and taken out of as a `--vias-file` is (below), and a line
  starting `-` or holding a space is said once and never dialled, since
  SSH could read it as a flag of its own. A line's machine is held to
  the name its link first says, as a vias line's is, so it leaves the
  realm when its line is taken out, and an end saying another name
  over that line is refused. A file may say which machine a line of
  it reaches, on a line of its own, `# DESTINATION is named NAME`:
  `#`, then those four words and no more, the destination letter
  for letter as its own line has it. A node that reads no such line
  passes it over as a comment. It is read as the destination's line
  is first dialled, in the file that line is dialled for, so one
  added beside a line already dialled holds from the node's next
  start, or once its line is dialled afresh (below). A line that
  passes to another file is named from then as that file names
  it (below).
  Whoever wrote the line so held its far end to that name
  before it said one: a far end that says it is heard as that
  machine's own node, as one at a place that is its name is
  ([A Link](#a-link)). One that says another name is held to
  neither, which the log says as its link opens, and links on as
  the far end of a line its file names nothing for. Two such lines
  that give one destination different names give it none, said
  once in the log. One that says the name is said in the log too,
  as its link opens where no way kept speaks against it, or once
  none does. A naming line no newline ends names nothing, and the
  line a file's last line would so name, or may go on to name
  were more of it written, is held to no name as it is first
  dialled, whatever else names it, said once in the log: the file
  may be a write caught part-way. Neither is said of a line
  dialled already for as long as it is that file's, and it
  stays held as it was dialled; each is said, by the same
  rules, of a line as another file takes it.
  A name once read stands for as long as its line stays that
  file's, whatever the file says after: a naming line taken out
  or changed moves no name. A line passed on to another file,
  its link going on, is named from then as that file names its
  machine at the read that takes the line, by the same rules, or
  by no name where it gives none; one the file written from the
  ways gives waits to be borne out, as below. The link that
  stands is held as it opened and is neither ended nor held
  anew by the passing: to the name it held, or to none, or
  waiting still on the name it opened waiting on, which the
  ways kept may yet bear out for it though the file that gave
  it has let the line go. One a way kept spoke against as it
  opened is held, once none does, as it would have been had
  none spoken, whatever file has the line by then: to the name
  its file gave as it opened where the far end said that name
  and, for a name the file written from the ways gave, a way
  kept has borne it out by then; and else to none, or waiting
  still on that name. The next link
  over the
  line is the first held as the new file has it, which the log
  says once as that link opens: the file, what it gives, and
  what the file the line passed from gave. Where the file that
  takes a line gives what the one before gave, by the same
  word, the line is named as it was and the next link says
  nothing of that passing, though the line is the new file's
  and the log says whose: where a passing before it gave
  another name or word and no link has opened since, what
  that link says of it names the file that has the line by
  then. No name from the file written from
  the ways is not no name from another. A
  line taken out of every file and put back, once two reads have
  missed it, is dialled afresh and named as its file then says,
  as every line is when the node starts. A name holds its far
  end only as far as the options that file's dial gives SSH hold
  that end to a host key, which the node neither sets nor checks.
  Any file of links a node is given may name. One written from
  the ways a node keeps names a line only where its way was heard
  from the machine that made this one, since a way another
  machine passed on is no word of which machine a line reaches.
  A node holds such a file to that. A file of SSH links lying in
  the folder of the file the node writes its ways to (`--ways`)
  is the one written from them, which the log says once as the
  node starts, or that none lies there. A name it gives a line
  holds only once a way is kept under that name, at the address
  the line dials, as heard from
  the named machine itself, or from the machine kept as having
  made this one by a record laid as it was made, not one kept
  on an end's first word. Where none is as the line is first
  dialled, the line is dialled held to no name, as an unended
  one is, and the log says so each time such a line is dialled,
  with why. Such a name waits: each link over the line weighs
  it again as it opens, as the ways kept change and each minute
  after, and holds its far end to the name from the moment a
  way kept bears it out and is at the address the line reached,
  said in the log as a name that holds as a link opens is. A
  way kept under the name at another address bears nothing out
  for the machine at this one, whoever it was heard from, and
  the log says why a name waits still as that changes. A name
  that held as its line was first dialled is weighed again, by
  the same rule, as each link over the line opens, and waits
  from then where no way kept bears it out: the way may have
  moved or lapsed since. Over one link it is only ever weighed
  upward: a name a link holds its far end to holds while that
  link stands. A file lying
  elsewhere names as its writer says. Or a
  provider's program
  (`--via PROGRAM:PLACE`, or a line of `--vias-file PATH`, which the
  node reads again every 30 seconds and 200 ms after a change to it,
  the reads a change woke a second apart at the least, and dials each
  line it hasn't dialled yet, so a machine added there links without
  the node starting again; a line that differs from one the file had
  dialled
  only in the path to its program, the program's file name and its
  place the same, as an update moves a program, is that way still:
  no link ends, nothing is dialled, and once no line names the path
  the way ran its next dial runs the program by the path named now;
  a line taken out ends its link once
  two reads
  running don't name it, whatever else changed, since one may catch
  a write part-way, and is dialled afresh if put back, while a file that
  can't be read takes nothing out; a read a change woke dials and
  names afresh as any read does, but takes no line out and dials no
  last line with no newline: each waits on two of the reads 30
  seconds apart, since two reads a change woke may both catch one
  write part-way; where the file's folder can't be watched, the
  reads 30 seconds apart alone find a change; a link so ended counts
  as one that
  dropped, and its machine leaves the realm's machines, the sessions it
  carried with it, since nothing names it to come back, until a line
  put back links it again; blank
  lines and lines starting `#` are passed over, all but a line's
  note: a line starting `#` straight under a line is that line's
  note where the second word after its `#` is `started` or
  `stopped`, as `# NAME started WHEN`. A line with a note is named
  afresh as its note changes, is laid or is taken away, and by no
  other change to its file, so a file may keep a stopped machine's
  line, its note saying so, and no change to another line dials it;
  a line with no note is named afresh at any change to the file. A
  comment under a line that says neither word is no note, as the
  one a node's own file lays above the next machine's way. A line
  the file says twice under two notes has none, and a note a read
  caught part-way reads as a note changed. A note whose word is
  `stopped`, as `# NAME stopped` and whatever its writer likes
  after, says its line's machine is stopped, and a line found under
  one isn't dialled: no `the links file FILE names WAY, dialled
  now` is said of it, and the read that found it says once, for all
  it found so, `the links file FILE notes N of the ways it names as
  stopped, so each is left undialled until the note under its line
  changes, a take names its machine or that machine's start is
  said`; a note that comes to say `stopped`, or that says it with
  other words after, does not name its line afresh, so nothing is
  dialled at a stop. A last line with no
  newline is dialled once two reads find it the same, and a file
  owned by a user other than the node's or root, or that its group
  or anyone may write, or that isn't a plain file, is refused, since
  each line names a program
  the node runs; root may own it, as Nix's store does; a node that
  keeps its looks at what it would stop or start follows beside it
  the file `started` of that folder, which it writes itself as its
  provider starts a machine for it, the two read as one, so a line
  both name is dialled once and its link ends once neither names
  it), for a machine
  SSH can't reach: run as
  `PROGRAM link --realm REALM PLACE`, it carries the link over its own
  input and output to `mycelium link` on that machine, let in there by
  a key pinned to this machine's name, as `ssh --from NAME` pins it,
  where that machine is to keep this one as the machine that made it
  ([A Shared Quest](a-shared-quest.md#a-shared-quest)), and run as
  `PROGRAM bulk --realm REALM PLACE`, it carries a bulk stream the
  same way to `mycelium bulk` there, let in by the same key
  ([The Bulk Road](the-bulk-road.md#the-ask)), and run as
  `PROGRAM run PLACE -- WORDS` from a terminal, it runs `WORDS` there,
  and run as `PROGRAM release PLACE` once that machine has handed over,
  a word it says only to an end so let in,
  it lets the machine go, as its provider destroys a machine it lent;
  a release that fails leaves the machine dialled again, so the
  program keeps its own pace. An end over SSH has 30 seconds to say
  hello, but a program's has 15 minutes while nothing has come from
  its program's output over that way in this run of the node, since
  it may first read the key a machine just made is proved by, and is
  dialled afresh if it says none: on a node just started no way is
  heard over yet, and a way waited on without end was never dialled
  again where its program wedged. What is heard is the first byte
  that output brings, hello or not, since a program's output carries
  the link alone: what comes on its error output marks nothing, and
  what this end writes to it marks nothing. The way a node dials a
  machine it made by is
  named from its book before any link, and has the 15 minutes until
  its program is first heard all the same. A
  `--via` or a vias line to that same machine is a way of its own,
  heard over or not by itself, and so is the way a node makes anew
  for a machine it made that was stopped and is started again, which
  is unheard again. A dial begun once a way is heard over gives its
  end there 5 minutes to say hello, and the way is dialled afresh if
  it doesn't; the bound is read as a dial begins, so the dial a way
  is first heard over in keeps its 15. A node
  keeps one budget of dials (RETRIES.md): no more than four are in
  flight at a time, no two start within half a second of each other,
  and no two of one machine within a second, since each costs its
  machine and the far one a login, and a node that starts again, or
  whose waits run out together, would dial every way it is given at
  once. Every way takes a turn before each dial, a provider's program
  and SSH alike, its first and each after a drop, and gives it back
  as its link says hello, as it ends, or 3 seconds on where it has
  said nothing, whichever is first, so a dial that hangs holds one
  turn that long and no longer, and goes on waiting for its hello.
  No more than 32 dials are out at once that the node began and has
  neither heard say hello nor seen end, those in flight among them,
  since each is a program alive on its machine: past 32 none starts
  until one is heard or ends. A way that keeps its machine's name
  counts until its hello or its end, 5 minutes at the most, whether
  or not a link has said the name yet; one that keeps none, whose
  link the node can't see stand, for 30 seconds.
  No more than seven dials of one machine start in any fifteen
  seconds, of those not known to have reached their login: a dial
  counts from its start until its link says hello, and for fifteen
  seconds where it ended before that, since a worker machine's sshd sums
  the connections from one address that ended before their login and
  refuses the address for minutes once fifteen are summed.
  The ways that wait are dialled in the order they asked, those to a
  machine a window watches first (`"DialTurn"`, The Socket), and the
  node's log says once, while any waits for one of the four or
  behind the 32, that the first of them does, and no oftener than
  every ten minutes. A
  program's error
  output is passed on, escaped, and a
  line saying the other end "turned this machine away" is taken as a
  refused SSH key is, only where no link came up: SSH refuses a key,
  naming in brackets the ways in it would take, before any link. A
  line starting `Your account has expired`, where no link came up,
  says the account this machine logs in by has run out there, which
  nothing here can mend or see mended: its way is dialled again an
  hour on and not ten minutes, or where what names its machine names
  it afresh, at once the first time and then no sooner than ten
  minutes after the last dial made so, since a file is written
  afresh as any machine it names comes or goes. The log says so once
  for as long as the way goes on saying it, with what would dial it
  sooner. Beside a hold the line says nothing: the far end's own
  program says a hold, so the login went through. A line
  starting `mycelium-gone:`, from a program whose
  far end closed without saying hello, whether or not it had taken
  ours, says the machine no longer exists, as one its provider took
  back: a machine the node made leaves the realm's machines at once
  and is released, asked again up to three times if that fails, all
  within nine minutes, then booked as let go, released or not, so
  what a release that failed left is its provider's to clear, rather
  than being dialled until its time; one a `--vias-file` line names
  isn't dialled again until it is named afresh, as a stopped one
  isn't (below), since it was dialled every ten minutes for as long
  as the file named it; and one given by `--via` is dialled again
  as any link that dropped, since the node can't let it go and
  nothing names it afresh. Once a link came up, the line may be the far
  machine's own, so it counts for nothing. A provider writes it only
  when it knows, never for a machine merely out of reach. A refusal
  said too is taken over it. A line starting `mycelium-stopped:`,
  read the same way, says the machine exists but is stopped, as a
  cloud machine someone stopped keeps its disks: it is never
  released, since what lanes left there is kept, and isn't dialled
  again until it is named afresh, or a take names one the node was
  given (below), since a dial before only fails again. One the node
  made reads stopped among the realm's machines,
  since when and on what words, and takes no start, but stays in the
  book, so a node started again before its time dials it again, and a
  start it alone would take has it started again, as a start says. One a
  `--vias-file` line names is dialled again at the first read that
  finds the note under its line changed, or, where its line has no
  note, the file changed in any way, and one given by `--via` once the
  node starts again, so a provider that starts such a machine again
  rewrites its note or its line, or says the start at the node's
  own socket (a maker's word, The Socket), or the machine reads
  stopped until the node starts again or a take names it.
  Until then it too reads stopped, the sessions it carried let go, so a
  machine stopped on purpose that declared what it is never reads as
  one out of reach. Either is dialled once more as a take asked of
  this node names its machine while no link reaches it, where a link
  over the way has named that machine and it isn't the one that
  keeps copies: a machine started again with its line left as it was
  is named afresh by nothing, and one stopped and started between two
  writes of the file, its line the same, would read stopped though it
  runs. One take has each such way dialled
  once, and
  however many takes name the machine its ways are dialled so no more
  than once a minute. The take waits for the link until the way in
  says the machine is stopped again, 25 seconds at most, and is then
  answered as of any machine no link reaches; where the machine's
  link was dialled out of a rest as well, within the minute, the
  take waits for that link as any ask of such a machine does, 25
  seconds at most and only while a way kept to the machine is not
  standing aside: once each is, no dial is on its way. A take the
  node passes on by itself is no such take, and dials none. While
  its way in goes on saying stopped, such a machine is dialled by no
  ask but a take of it, by no word but a start its provider's
  program says of it at the node's own socket (a maker's word, The
  Socket), and by no clock but the one wait after a
  node's start, below, which a way waits again where a rest of its
  machine's link ends with the way's word of it kept; a way whose
  word was not kept, as one given by `--via`, is dialled at once as
  such a rest ends. A way whose dial for a take ends any other way
  stands aside no longer, and is from then what any way given is
  whose dial ended so, its machine reading stopped no more. One
  whose way in said
  nothing the node heeds, as where its provider erred or the machine
  is starting, is dialled as any way whose link dropped, 2 seconds
  doubling to 60, or to 600 where no link over it has come up, which
  is what links a machine just started; so is one given by `--via`
  whose way in then says gone, since nothing names it afresh. A way
  dialled so with no link standing over it says it once in the log,
  at the first dial to fail 300 seconds or more after its last link
  stood or, where none has, after the node began dialling it: `the
  link over WAY has stayed down N minutes while another link of
  this node's stood: it stood before, and this node goes on
  dialling it`, or `it hasn't stood since this node started` in the
  place of `it stood before`. Those seconds are counted only while
  another link this node dialled stands: a dial that fails with
  none standing starts the count again and says nothing of it, so a
  machine with no network says the line of no way. Nor are they
  counted while a way is left undialled, where it stands aside for
  another way that carries its machine, rests on a link that
  machine dialled, or waits on what its way in said. The count
  starts again at its next dial, and the time it stays down from
  there is said once, as a stretch of its own. No line says when a
  dial begins, so a dial says how long it took: one that never
  stood says, after the line that says it failed, `the link over
  WAY was dialled N.N s before it failed`, and a link the node
  dialled says as its hello is let in `MACHINE said hello N.N s
  after its link was dialled`. Each is said only where those
  seconds are 1 or more, so a line unsaid reads as under a second;
  a dial says one of the two and never both, and a link that came
  in says neither. One a
  `--vias-file` line names, said gone, waits to be named afresh; one
  that turned this machine away waits for that to be withdrawn, or
  to lapse, after an hour or what `--refused-again-after` names; and one
  whose account ran out is dialled each hour, or sooner once named
  afresh. No take dials these three. A take within the minute of a
  take's dial has nothing dialled, and waits for the link only where
  no way in has said stopped since: until one does or that minute
  ends, 25 seconds at most, whether or not a way dials still; or,
  where the machine's link was dialled out of a rest within the
  minute, for that link as said above.
  The log says `MACHINE, which its way in said is stopped, is
  dialled once more: a take names it`, and the line that says such a
  way isn't dialled again names the take too; of a way whose machine
  no link has named, and of the machine that keeps copies, the line
  after it ends `and no take has it dialled`.
  A node reads a machine stopped, in health, the
  machines and placement alike, only on what its own way in said: since
  it began, or before, where the node keeps that word. It keeps, beside
  the refusals it remembers, what the way in of a machine a file names
  last said that keeps it undialled, stopped or gone, for as long as
  that way rests and no longer: the word is dropped as the machine is
  named afresh or named no more, or as the wait below runs out, so a
  machine whose link came up since is never read by it. Of one given
  by `--via` none is kept, since the node's start is what names it
  afresh. A node that starts again and finds one kept doesn't dial
  that way as it starts, ahead of worker machines that are up. Its
  log says `WAY said earlier that its machine
  is stopped (WORDS), which is kept, so it isn't dialled until the note
  under its line changes, or its file's text where the line has none,
  a take names its machine or N seconds on, whichever is first`, `gone`
  for one gone, with no word of
  a take, and says it so too of a way that waits this wait again as a
  rest of its machine's link ends, with the node never stopped;
  one said stopped reads stopped from then on the words kept. It is
  dialled once it is named afresh, as a take names it where it was
  said stopped, or N seconds on, 300 to 600 by its way so that such
  ways are dialled one after another, except that a way whose
  line's note says its machine is stopped (above) waits no N
  seconds and has no such log line: a node that starts leaves it
  undialled, whatever its way said earlier, until its note says
  something else, a take names its machine or that machine's start
  is said at the node's own socket (a maker's word, The Socket). It
  reads stopped meanwhile where a link over its way named its
  machine before, on the words `the note under its line in the
  links file says its machine is stopped`. What that gives up is
  the dial below for such a line: a machine a hand starts while its
  note says stopped is not dialled as a node starts, so that hand
  says the start (`mycelium made --by WORDS -- PLACE started`) or
  waits for whoever writes the file to change its note. Of the N
  seconds:
  it may have been started again by a hand that left what names it
  as it was, and until that dial such a machine reads stopped though
  it runs. A stop nothing kept reads out of reach. A stop is ended by
  the name it was laid by, the one kept over its way where no link
  has said one since the node started. Anything else its
  way in says of it, a dial turned away or a hello refused, ends the
  stop, so its refusal is said. One that
  declared nothing has no time of leaving
  to say it by, so it reads out of reach, its sessions let go; one
  another link holds, as one that dialled in, stays as that link says;
  and one whose name no link has said since the node started reads as
  it last did. Either way its next link's word of it stands. A machine
  gone is said over one stopped.
  A machine's record outlives the node, and its way in may be taken
  out while no node runs to say it left, so it would read out of
  reach on every run after. A node a minute into its run, by when it
  has read the ways files it can read, leaves such a machine out of
  the realm's machines, in health, the machines and placement alike:
  one a way in once kept the name of, that no way the node keeps now
  names, that no link has reached since the node began, that its
  book holds no make of and names no made machine, and that no session
  is kept on. The log says so once, and once more should it be listed
  again. Its record and the name its way kept stay as they lay, so a
  line put back, or a link let in, lists it at the next read. A way
  names the machines whose names it kept and the one that said its
  name over it this run. None is left out while a file's line, or a
  way that keeps names, has yet to reach a machine; while a ways
  file the node was given can't be read, which names nothing without
  its lines being taken out; or while the names a way keeps can't be
  read. Nor is one its book may have lost a make of. One no way in
  ever kept the name of, as a machine `--ssh` alone ever reached or
  one that dialled in, is never left out so. One a provider's way
  once named that only the node's own `--ssh` reaches now is left
  out until a link reaches it, since that way keeps no name to tell
  its machine by.
  A machine reached so is a worker, but for one the node made for
  the person, whose make was told `person` (`MYCELIUM_ASKER`), which
  is theirs and links as any machine of the realm does. A worker is
  asked and asks nothing back, but for a run, said below, and for
  the lane a session on it sprouts on this
  machine: a start whose command is a sprout's own
  word for word, that declares the strict fence and begins in a
  sprout's own folder, naming no zone and marking no carry. It is
  handed to this machine's node as relayed from the worker and said
  proven, since this node's own dial reached that worker under the
  name held to the dial; the node books it so, and takes that
  worker's end of it for its starter (frame 18,
  `{"Starter": address}`). A node where a person works begins such
  a lane only while fewer than four of that worker's lanes go on
  its machine: the holds that still run whose newest start the
  worker relayed, and its starts still beginning, an arrival and
  a parked hold counted as neither. The bound is each worker's
  own, with none for all workers together, and one past it is
  refused as
  `<machine> begins no more lanes for <worker>, which it dialled: 4
  of them run there now, the most at once, so sprout again once one
  ends, or on another machine`. The machine that keeps copies, a worker
  by its way in too, is let neither. Each other of a worker's
  starts, and its steers, updates, carries, ends and takes are
  refused (what it asks: a carry to a worker is Carrying a Quest's
  to judge), a start in words that name the one taken, and so is a
  run an end
  asks that is weighed as a worker by what the two machines declare
  and not by its way in, where it is no machine beside, as
  `<machine> runs nothing for a worker`. What the machine that keeps
  copies of the quests this machine shares asks is let go unanswered,
  a run with the rest. A run a worker by its way in asks
  of the machine that dialled it is handed to that machine's node as
  a strictly fenced agent's, whatever it says of who asks: asked by
  no person, declaring no fence, its `from` the worker, and marked
  by none of `proven`, `made` and `made_alike`. What it needs,
  prefers and tolerates of a machine, its quest, whether it
  `may_wait` and how long it `lasts` go on as said. One that names a
  machine isn't pinned to this one, so that node places it as it
  places a run asked there, on its own machine or on another it
  reaches; one that names none is pinned to this machine, as every
  other run asked over a link is. One that names an act goes by the
  act's road there, held to no system, below. One fed its asker's
  input is refused as `<machine> feeds no
  run that a worker it dialled asks yet, so nothing was started: ask
  it again with no input, its command reading what it needs itself`,
  one naming a folder as `<machine> runs what a worker it dialled
  asks only where its own node puts it, and this names a folder: ask
  it again naming none, and it begins in a scratch <machine> keeps
  for its quest or for <worker>`, and one whose link reaches no node
  as `<machine> runs nothing over this link`. The log says each: `run:
  let <worker>, a worker this machine dialled, run as a strictly
  fenced agent's: "<how its command begins>"`, with `ask an act` in
  place of `run` and the act's name where it names one, or `run:
  refused a run <worker>, a worker this machine dialled, asked:
  <why>`. The
  node says strict again of a run that comes from a machine it keeps
  as its worker by an asker it judges the person's, as a link's end
  is where a person works, so nothing the end left out makes one
  looser, and counts it with the runs it takes for machines beside
  (a sibling's run, below): four at once for one worker and eight
  for all, one past either refused as `a run "<worker>" asked of
  <machine>, which dialled it, isn't taken: <machine> runs 4 for it
  already, the most it runs at once for one machine it dialled: ask
  it again once one of them ends`, or `<machine> runs 8 already for
  other machines, the most it runs at once for them all`. It keeps
  its place until it ends or its asker lets go. A worker's run is
  placed on no machine but one that says it runs Linux, by a need of
  the system `linux` that the link's end adds as it hands the run
  on, whatever the node keeps of that worker, and that the node adds
  to one it takes so where none is there, which the run carries
  wherever it is sent on: a strictly fenced command on a Mac has
  written a session's files that the session's unfenced holder then
  ran, and a session on a worker reads strangers' text, so until a
  Mac's fence is read to close those files a worker's run reaches no
  Mac, and none that hasn't said its system. One naming a machine
  known to say another
  system, the one that dialled it among them, is refused as `a run
  "<worker>" asked of <machine>, which dialled it, isn't taken: it
  would run on <named>, which runs <system>, and <machine> runs what
  a machine it dialled asks on linux machines alone: ask it of a
  machine that runs linux`; any other is placed nowhere for the need,
  as `<named> hasn't said system linux`. One the node hands on to
  another machine says `asked_on`, the worker, as this machine's
  link proved it and never as the worker said, so the record of the
  machine that runs it keeps which worker asked beside `from`, this
  machine. An act a worker asks is
  held to no system, since it runs its machine's own words and none
  of its asker's: the link's end adds no such need to it, and the
  node takes it as a strictly fenced agent's and counts it among
  that worker's four and the eight, as a run, until it ends. One
  that names this machine, or none, runs the words this machine
  declares. One that names one other machine is handed on over this
  node's link to that machine, as its name, its machine, the
  address the worker's node proved of its asker and `asked_on`, the
  worker, and runs there as
  that machine declares it or is refused in that machine's words;
  the record of runs here keeps it `from` the worker, `on` the
  machine named. This is the road through the machine that made a
  worker, taken where the worker's node can name the machine no
  other way, and no more: an act from any machine this one didn't
  dial runs here or nowhere. A node where no person works runs
  nothing asked from another machine but its maker's and a machine
  beside's, a worker's among what it refuses. Its follows are ignored,
  and a presence of its
  naming another machine isn't kept, nor one whose own id a session
  living or parked here or through another link answers to. Any other
  is kept listing only the addresses judged of it (64 at most of
  those spelled as addresses, ASCII alone: the first, its own and of
  the rest those listed last), less each such a session answers to, so
  a second lane of one quest on another worker machine is kept and
  reached by its id. A session on another machine holds its names so
  only until this node has seen that machine out of reach for ten
  minutes, and its id for as long as it stands: a machine stopped or
  retired may never leave the realm's records, and a session there says
  and hears nothing here, so a worker's session that says the name then
  is kept with it, its messages are taken, and other workers are
  told of it with the name. One kept without the name meanwhile is
  judged again as those minutes end, or, where this end was told
  nothing of the mark, as where a watch lost it, no later than the
  second minute's keep after they end whose reading of presence
  settles: a keep that reads presence still moving, or can't read
  what it carries, leaves it to the next. They are of time the node saw
  the machine gone, so a node started after hours down gives a
  machine that was linked as it stopped ten minutes to link again;
  one out of reach before a node was killed, or one this run never
  marked, is counted by the clock. Should the machine link again,
  its session holds its names again where its presence is taken as
  said: a worker's session kept with one meanwhile lists it until
  its presence is next said, and a message it signs with it is
  refused and the session told at its own address, as one kept
  without it is. A worker's session that comes back is judged as
  any worker's is, so a name another worker's session was kept with
  meanwhile stays that one's. A session kept without a name is
  judged again as presence here changes, by a reading nothing
  moved presence through, so no session parking as it is read
  loses its name. Where presence moves through each of three
  readings, or a reading fails or comes up short of a file it
  couldn't read, no name is given back and it is judged again at
  a look: after two, then four, then each eight, until a whole
  reading is made, since what moved presence need tell this node
  nothing more; the log says so as that begins, and again about
  hourly while it lasts. A holder out of reach whose ten minutes
  end meanwhile is judged at the same looks, no sooner. A reading
  is whole again once the store gives a file up, as it does one
  unread alone for half a minute, and that file's session then
  reads as none. It is kept listing only
  the groups a worker's
  session may
  list, too, as the worker's own node counts them of what its
  session says (the worker socket, below): the first 64 of the
  mesh's shape, each of at most 128 bytes and none a peer's own or
  one under it, each as the mesh writes it and once; groups that
  are neither a list nor nothing are kept as none. That node cuts
  them so already for a session that speaks through its worker
  socket, and this end cuts them again, since a worker's node may
  be older than the rule or not what it says it is, and a session
  may write its presence past that socket. A worker's reply is kept
  only in a talk of a name that a session kept through its machine
  answers to, by its id or an address it is kept listing, and that
  no session living, parked or woken elsewhere does: judged as each
  reply comes, as a word it signs is. Of the talks this node follows
  a worker is told, as its link opens, only such, so a talk a
  dropped link left open is carried on with; one of a session the
  node keeps no presence of by then is not, until a steer in it
  comes. A reply dropped so leaves the worker's end past it, so
  once the talk's name is the worker's own this end tells it of
  that talk again, from where its own copy ends, at its next look
  after presence moved. It keeps 64 such talks a link, each one
  this machine has open, and a 65th takes the place of the one kept
  longest, which then waits for the next link. A reading of
  presence that came up short judges no talk a worker's own: a
  reply is dropped by it, and what it would have told of as the
  link opens is told at the first look a whole one is read by,
  however many talks are open. A reading that fails outright is
  judged by no more: a reply is dropped by it, the telling and the
  asking wait for one that is made, the log says so once, and no
  look at talks ends the link by it; a reading made to say presence,
  as a change, a keep and a link's opening make, ends it still. A
  reply that leaves this end's copy short of what it
  carried, as one that began past the copy's end or one this end
  couldn't write, has its talk asked for again the same way,
  whatever the other end is, so the talk doesn't go silent while
  the link stands; while the writing in a talk fails the next ask
  for that talk waits a look, then two, doubling to eight, counted
  for 64 talks a link: one more takes the place of the one whose
  wait is up soonest, which is asked for at the next look, so
  while the writing fails in more than 64 talks a look still asks
  for one or two. It is asked for so though the copy holds a
  `replied` or `failed` stage, and the other end, whose file holds
  that stage, then carries what the copy lacks and follows the talk
  no further. A link
  judges a message to a group by the presences kept, so a worker is
  carried one that a session within reach lists only where a
  session of its own is kept listing it; a group no presence names
  still goes over every link, a worker's too, so the cut closes no
  more than that. A peer's own group is no such group: with none
  kept listing it, a message for one goes to a worker only as one
  for that peer's address would, as the link's messages say above.
  A presence is cut as it is said from then on: a record an
  earlier build kept stands as it was until its session is said
  again, as each is when a link begins, and one never said again
  stays out of reach and counts nowhere ten minutes on. The log
  says how many groups it read a presence without, how many of
  them a peer's own, and the first three, a peer's own first, each
  cut to 40 characters and with why, and the session cut likewise
  where its id is none the mesh writes; the machine's own names and
  a group listed twice are left out unsaid. It says what that means
  of the worker's node, which let them through: older than the
  rule, to be updated, or its session writes its presence past the
  worker socket, or it is not what it says it is. It says so when
  either count is more than this link ever said of the session and
  it said nothing of it in the last minute, or said none of that
  count of it before, so a peer's own first listed after more of
  other words is said at once. It remembers the counts, not which
  were listed, so as many of other words later are said no more,
  and a rise inside the minute is said at the session's next
  presence past it. It remembers the latest 64 sessions it said so
  of, each by the first 128 bytes of its id, from when the link
  began, and says no more than 64 such lines in a minute, counted
  from the first said in it, as the worker's own node does. So
  where more than 64 sessions list such groups, the one said of
  longest ago is forgotten for each new one and said again at its
  next presence, within those 64 a minute.
  Nor is a reply to an ask it wasn't
  sent, nor what it tells of carries, but those that left a machine
  this node made, as the frame says above. It is said and served only the
  quests it was given, each by a `mycelium share --to` naming it,
  which gives that quest alone and none above it, but to one given
  it to write or as a seat the README of each quest above it, as the
  sharing of quests says below, and nothing it says
  of a quest is taken unless that quest was given to it to write, as
  one it began is once taken up: what it writes to one it was given
  to read stays on it, but its own journal of a day, taken as the
  sharing of quests says below. Its `Ended` for a session this node
  keeps through its machine's link is held 20 seconds by a node that
  is nobody's worker, counted from the first said, before it is
  carried out, and dropped where the session returns first: a
  worker's node can say a session ended and say it again a moment
  later, and every machine told would see it go and return. Its
  `Have` is taken much the same way there: each session kept through its
  machine that the `Have` doesn't name is held 60 seconds, counted from
  the `Have`, rather than let go at once, since a worker's node replaced
  as it runs opens its link naming none, and each of its sessions says
  its presence again at its next try at the node's socket: 1, 3, 7, 15
  and 31 seconds after the node went and every 30 seconds from then, so
  no more than 30 seconds after a node listens, and 60 is two whole
  turns of that wait. What is kept so is this node's record of the
  session: from the drop of its machine's link until the session says
  its presence again the record reads out of reach, as any does, and a
  stub of it told to other machines stands 122
  seconds from the link's drop, as said of stubs below, then goes, and
  comes back with the session's presence. A session returns by a
  presence
  of it that this node keeps, whole or without a name another session
  holds, said since its end, or, while the link that heard its end
  stands, by a `Have` naming it as living. A
  presence refused is no return; one held back to judge again is
  none until it is kept, and while it waits its session's end isn't
  carried out. Until then the session's record stands, so its id, names,
  leases and holds free that much late, 20 seconds for an end it said
  and 60 for a session its `Have` left out. A message sent in that time
  to one whose end was said goes to its machine as before any end was
  known, where a session that truly ended takes none of it; one a
  `Have` left out reads as it did before that `Have`: living where the
  link before was taken over by a newer one, and out of reach, a steer
  to it refused, where that link dropped. The end
  is carried out at the first look after, up to a second on. One
  that can't be carried out stays held and is tried again 2, 4 and
  then every 8 looks on, which this node's log says as it first
  fails and as it clears; one the link left is tried so for ten
  minutes. Ends held as the link ends outlive it:
  each is carried out at its time, counted as before, unless its
  session has said its presence again by then or a link with the
  machine stands then, which holds each session its `Have` doesn't
  name, an end said to the link before among them, 60 seconds from
  that `Have`; so one is carried out at the first moment past its
  time that
  no link with its machine stands, where no link held it its whole
  time. One a later link held again from its `Have` and left in
  turn is the same end, due as it first was. A machine has one
  watch for what its links left, these ends and the messages that
  waited (below), however many of its links ended, so its record is
  read once a look for them all, whenever each fell due: an end is
  carried out within a look of its time, or of its link's end where
  that came later. A home node stopped inside
  a hold leaves them as any session of a machine out of reach, for
  the worker's next `Have`. A session
  that returns after its end was carried out at its time went and
  came back, and this node's log says how long that took and how far
  past the hold it was, for ten minutes after, where the link that
  carried the end out hears the return. An end carried out with no
  link standing is named in the log as it goes, and its session's
  return is a new presence to the next link. A node that said an end
  of a session no `Have` had left out has it carried out 20 seconds
  after that word where the link that heard it stands still, or
  dropped and no link with the machine stands then, and its
  session's next try is a new presence; a word that a session a
  `Have` had left out ended moves nothing of the hold that `Have`
  began. A node whose link dropped and is made anew inside those 20
  seconds, or dropped having said no end, has each session the new
  link's `Have` leaves out held 60 seconds from that `Have` while
  that link stands, and their next try is no more than 30 seconds
  after it listens, however long it was gone. The
  sessions a `Have` left out are said in one line once the last is
  settled, or as the link ends, with how many were still held then.
  While an end is
  held its session stands, so another worker's presence of that
  session, as one carried from the one to the other says, waits and
  is kept once the first one's goes, rather than dropped for the id
  it shares. It waits for no end where the newest carry of the
  session the first worker's node told of is its carry to the
  second, and the second's node told of none of it since: the first
  worker's word of the session is let go as the second's is kept,
  and an end the first says afterwards ends nothing. Any other waits
  106 seconds at most from when it is first said:
  the 24 seconds the first worker's end may come after it, the 20
  that end is held, the 60 it is held again where the first worker's
  link is made anew inside those and its `Have` leaves the session
  out, and two looks. A first worker's record held longer than that
  from the word outlasts the wait, as one whose link's `Have` comes
  more than 44 seconds after the word or whose link is made anew a
  second time: the word is let go, said once, and the session is kept
  through the second worker only by a presence it says once that
  record has gone. Said
  again past that it is let go as it comes, unsaid, while the
  session stands so, whatever ends the worker says of it between. A
  presence of a session standing through a
  machine that is no worker never waits. A message of its is kept
  only when it
  names as its sender a session it holds a presence for now, by an
  address that presence lists or by its id, and no session living or
  parked here or through another link answers to that name. One that
  names so a session this machine keeps as gone from that worker, as
  it keeps each for a week from when it let its presence go, is kept
  too: what a session said last may reach this end after its end
  was carried out, as a stopped machine's do, and only the worker that
  ran it says them. The log names the first such line of each
  sender, of at most 64 senders a link. The sessions gone are read at
  a link's first need, and that reading stands a minute or until the
  link lets one of that worker's go, so one let go by another hand
  is known within the minute. One a worker beside this one signs
  with a name a session living here answers to is kept where it
  answers a message (`re`), the link proved that worker, and each
  session that holds the name lives here in a hold this machine's
  node started as an arrival from that worker, no earlier than the
  word's id says it was sent: an answer a session gave before it
  was carried here with no machine between that kept its lines.
  The record is this node's own, made as it let the arrival in,
  so a worker signs so only for a session it carried here itself.
  The log names the first such line of each sender.
  Still refused: one signed so that answers nothing, one over a
  link that proved no worker beside, one for a name held by a
  session that arrived from another machine or by no carry, one
  stamped after the hold of the arrival started, which the
  session never gave on that worker, and each after the session's
  hold is started again, which says no arrival. The stamp is the
  worker's to write, so that holds a late word and not a node
  that lies of one. One that names as its sender the
  worker's own node, letter for letter as a node writes its name,
  `mycelium@` and the worker's machine with each `-` an `_`, is
  kept too where something held the worker to that name before it
  said one: a key a hand pinned to the name, which its link came
  in by, or one pinned from a way that the machine that made this
  one passed on, as the key's line says (above); or
  this node's own dial by a provider's program of a
  machine a make of its booked under that name, as the machine
  that made a worker machine reaches it, or at a place that is the name.
  A node holds no presence, and says under that name what it tells
  a session elsewhere, as how a carry it took on ended. It is held
  to all else a worker's line is, and the log names the first such
  line of a link. A key pinned from a way any other machine passed
  on, or whose line names none, a line of the
  SSH file and a program's way no make booked hold a far end to no
  more than its own hello, so from such a worker, under another
  machine's node's name, or under another spelling of its own, it
  is judged by its presences as any other. Any other whose
  sender holds no presence through it waits, up to two minutes, and
  is judged again, whole, as each of its presences comes and at each
  look: a worker's node can say a session ended and say it again a
  moment later, and a worker says a message once to a link, but for
  one case. A line of its own sessions that went while the
  worker's link stood by the presence of no session answering to
  its sender, having said none or said it ended, is said again by
  that link, once, behind a presence it says of such a session:
  one that went while none lived on the worker, as lines do where
  a link opens ahead of the sessions after a start, and one whose
  sayer lived, where its link was told of the line before the
  presence. One is not said again where, of the worker's living sessions
  as it last read them, only ones it leaves this end untold of answer to
  its sender's name: those past the most it tells another worker. That
  holds once the worker has heard this end a worker. One said while
  this end had yet to say its machine, or was held by its reach, is
  not left out so, whoever answers to its name: the end's next word
  says which of them it is told. Lines said again go at most 200
  between two keeps, and the
  worker's log says how many went so. Each goes as it did the first
  time, and the worker judges it no more. This end judges it
  afresh, so one let go here at its two minutes is taken then. One
  still owed as its sayer is said ended goes not, and waits for a
  presence of such a session said anew. The worker's link remembers
  at most 4096 such lines, each
  for an hour from when the link sent it, as long as a line is
  held back, so none reaches this end as live hours on, and none
  its id says was sent over a day back. Its log says once when it
  remembers no more, once when lines owed wait for its node to
  say what its machine declares, and, as the link ends, how many
  it forgets, those it was saying again as a write failed among
  them; how many went again is said though the link ends so.
  At most
  64 wait for one link, the oldest let go for the next, and one
  whose body is more than 65536 bytes as this node would write it,
  or names another id than the one it came under, doesn't wait: it
  is let go, and this node's log says so, which only that log does.
  One that waits is in no list of what this end has. As the link
  ends, by dropping or by a newer link taking over, what waits is
  kept in this node's memory for the worker's next link, which takes
  it up unsaid and judges each by the time it first came. Links
  take turns, each taking up all that is kept as it begins, so what
  is kept is one link's; should a link ever end with some kept
  still, what it leaves is kept beside that, never over it, and the
  link that finds more than it holds takes the newest 64 while
  this node's log names the rest. One no link of the worker's
  comes for in its own time is let go then, and this
  node's log names it. A home node that ends the link itself, as
  when its line leaves the links file, keeps what waits as a link
  that drops does, for a line put back. As it lets go a machine it
  made, no link comes for what waited, so that goes with the
  machine, named in this node's log, and a machine made under that
  name after takes none of it up. Where one was made under that
  name already and stands, what waited through the link the node
  ends as it lets the old one go still goes with it, and what its
  links left before stays for its time, kept by the name alone, so
  the newer machine's link may take that up. What is kept is in the
  node's
  memory, as the line
  that names it says: a home node that stops keeps none of it, so
  the worker says again over the next link what it sent in the
  ten minutes before it was last heard, and each waits afresh, its
  time begun again. So does one let go in those minutes for want of
  a presence, which may be taken then; one refused in them is
  refused and logged again, and its sender is told again where the
  new link has written no telling for that name yet. A link that
  drops again before it has stood a minute leaves the reach where it
  was, so the next brings all of that again. Those said again count
  toward the 64 that may wait, and past it the one that came first
  is let go: one kept from the link before, where any was. One whose
  name
  a session elsewhere has taken since it
  came
  waits on, within its time, until a session of the worker's is kept
  without that name, so whichever judges it first, a look or that
  presence, its refusal is then told. Where none is so kept within
  its time it is let go untold, and this node's log names a session
  that holds the name if one still does; where the name comes free
  first, it is judged as its sender's once a session of the worker's
  lists the name within that time. When one is
  refused for a name another session answers to, each session there
  kept without it is told: a finding from
  `mycelium@<machine>`, naming the
  message but not who sent it, which a message doesn't say, so its
  sender can say it again as itself. It goes to the session's own
  address, the last eight characters of its id, dashes aside, where
  its presence still lists that, since a harness gives up a name only
  on a word sent to that address alone; else to the first address the
  session still lists, or its id. Sessions heard by one address are
  told there once. Each such message sent since the link opened, by
  the time its id opens with, is told by its id, since a send on the
  worker reads as sent whatever became of it here, and one said again
  within a minute is told once. A link writes no more than 64 such
  tellings a minute, since a worker says what it likes and each is
  written here, and only one that was written counts. What was sent
  before comes all at once as the link catches up, and is told once
  for each such name while the link stands, as is what comes past the
  64 and a message whose id isn't as the mesh writes ids. A message is
  never kept when it is a pivot, which turns this machine's sessions,
  or anything to the machine-wide group or answering what was, which
  is its own machine's alone. A hold and the end of one are kept as a
  session's here are; an end from before this kept neither. Nor is
  one kept unless its `intent` is one of the mesh's five, exactly, and
  any `to` is a list of words, `endsHold` true or false, and `re` and
  `supersedes` words, so no reader can take it for a steer where the
  node didn't. One kept opens its `text` with
  `[said on <worker>, a worker machine]` and a space, and gains
  `"worker"`, the
  machine's name, both from the link's own name for it, never from
  what the worker says, so each session reads it as the worker's word.
  One whose id says it was sent over 70 minutes before this link's
  reach is kept so too, but straight in its day's folder, never at
  the top of `messages/`, and gains `"filed"`, true, this end's
  own word, struck from whatever another end says and no part of
  the words weighed where the line is said again: nobody is told
  of it, no link sends on a line that says so, and a node that
  reads its store whole holds it, unless it names another realm,
  and wakes nobody for it and sends it across to none, nor does
  one told of a file laid under its id, so no
  session wakes for it here or by this end's doing, and a put of it
  after answers that it is held. A worker passes on no word but its
  own sessions', so its link brings what they said since its reach,
  what it held back, an hour at most by when it was sent, and what a
  first reading reads back, as far; the ten minutes more are for two
  clocks and the two ends' marks. One older comes of a reading from
  a mark kept long before, or from a build that read a day back,
  and on one home a day of each machine's lines came so and sessions
  woke to answer talk a day old. The log counts what was filed, once a
  minute and as the link ends. And each name those lines were
  signed with is told of them at its own address, in a finding
  this end's node writes at the keep or as the link ends: how many
  were filed, when the oldest and the newest were sent, and the
  newest by its id where the mesh could have written it. A name is
  told only where a session the worker holds a presence for answers
  to it then and none living elsewhere does, judged by a reading
  of presence that is whole: a keep whose reading came up short
  judges none, and each name waits for the next. A name not yet
  told is told at the next keep. One told before is told again, of
  all filed under it since and saying they are more, once a keep
  finds no more filed under it since the keep before, or as the
  link ends. A link writes 64 such findings in all and its log
  says once that it has; a name nobody can be told for takes none
  of them, and is judged afresh when another line signed with it
  is filed. A name is one an address could be, and what a link
  files past its 64 findings is counted in the log alone, as is
  what a link dropped where it stood, or ended on a short reading,
  had yet to tell. Nothing an end that is no worker
  sends is judged so, since it passes on other machines' lines as
  old as their own links brought them, nor is an id that says no
  time: one not of the mesh's whole shape, or stamped in fewer
  digits than milliseconds have.
  One this node holds already is never written over: other words
  under its id are let go and named in the log, and the words it
  holds under that id as the worker's, said again, are let go unsaid,
  as when its next link says again one that waited here and was taken
  meanwhile, or when another machine passed the worker's word on
  before the worker said it here itself: where this node heard what
  it holds is no part of its words. One said back as this node tells
  what it holds, the label it keeps it by and all, where either end
  heard it and a null `omni` apart, or a word said on this machine
  that comes back under the label a machine beside it keeps it by, as an
  older machine says a sibling's word back to it, is let go as any
  other words under its id are, and the log names the first, with
  whose word it is kept as, and counts those that follow within ten
  minutes. The count is said with the next such line; or by itself
  at the first keep of the link's, one each minute, once ten minutes
  are up with no such line, so a burst that stops is dated within
  eleven minutes of its first line where the link's keeps run on
  time; or as the link ends. An end of a
  worker older than the rule that it passes on no word it heard says
  back each word it is told, and a line for each was 1,038 in six
  minutes on one home. Other words under an id held as another's
  word, said on another worker or by no worker, are a try at writing
  over that word, and its line in the log is its only trace: each is
  named in the log as it comes, with whose word it is kept as, and
  none is counted but a worker's word said as it is kept with only
  its label gone, which aims at nothing. Three worker machines older
  than that rule read a sibling's day back so, 427 lines on one home: of
  those the first sixteen a link hears in ten minutes, counted from the
  first, are each named, and those past them are counted. That count
  is said with the next such line named, at a keep of the link's
  once the ten minutes are up, or as the link ends. A word that
  comes back to a lasting machine labelled as said on it is named
  each time too: no end keeps a
  lasting machine's word as a worker's, and such a machine marks
  nothing it hears, so it can't tell a word it heard from one said
  on it. A worker a label names is
  shown there no longer than any word another end chose is. One
  still waiting here whose
  words this node came to hold is let go too once its sender's
  presence stands, and the log
  says it waits no more; before that it ends as any that waits does.
  Its sessions' presence crosses as any machine's does. Since each
  link carries only its own machine's sessions, a node that is
  nobody's worker tells each link it keeps of the sessions living
  through its other links where either end is a worker: a worker's to
  a machine that isn't one, and that machine's and every other
  worker's to a worker, each as a stub (`link::stubs`). Two workers
  seldom link each other, so what a session on one says to a session
  on another crosses this node, which judges it as it judges any word
  of a worker's. Never one machine's that is no worker to another such,
  which link each other themselves. An end of a link another machine
  dialled is a process of its own, and tells them where its node
  answers that it relays (`Keeps`, The Socket): none where its node
  is another's worker, or from before that word. A stub is built
  field by field:
  `session`, of the `addresses` its session is judged by, 64 at most
  as a worker's refusal reads them, those no other session living,
  parked or woken goes by, which may be none, in upper case, each once
  and in the order its session said them, so the node told judges the
  session by no address its own node doesn't, and names it by the one
  it signs with unless another session goes by that one.
  Then `relayedFrom` naming the machine it lives
  on, and `state` and `title` shown as a log line shows them, cut
  to 120 characters, with `fence` where it is `none`, `fence` or
  `strict` and the machine told isn't linked as a worker, so a
  machine that lasts can read what ground a worker machine's lane runs
  on. To such a machine a stub says two fields of its session's
  presence more, each where the presence says it. `wants` is what
  the session asks of the person, as the presence says it but for
  `answer`, which is taken off, and for a `rehearsal` that is not
  `true`, and it is left
  out where the want is an answer to a line of the person's. A
  rehearsal's want is said with its mark and never left out for
  it: a machine leaves such a want out of what it shows only
  where its session's row says the word too (a session row's
  `rehearsal`, The Socket), which a stub says in `joins`, below,
  so the machine told hides and counts the want as the machine
  that told it does, and shows one whose mark stands alone. An
  end from before the mark shows a rehearsal's want it hears by a
  stub, as it shows one it hears by a presence. `looks` is the looks it
  laid for them. Each is told whole or left out: `wants` is left
  out past 262,144 bytes as JSON, and `looks` where it is no list,
  lists none, lists more than 16 or holds one past 8,192 bytes.
  The `since` a stub's `wants` says is its session's own, so the
  machine told dates the want as the session's own machine does.
  To such a machine a stub says the hold that joins its session
  too, as `joins`: an object whose `held` is the id the session's
  holder keeps it by on the machine it lives on, 1 to 64 letters
  and digits, so the machine told can give the words that open the
  session's window. It is left out of a session no holder keeps,
  and where the id is no such word. It is no `heldAs`, which says
  a hold of the machine at the link's far end and which an end
  takes off whatever it hears. Beside `held` it says
  `"rehearsal": true` where the presence the stub is made of
  bears `rehearsalAs` as a link laid it (`Presence` above), and
  nothing of it otherwise: the session's node's word, passed on
  by each machine that kept it from an end that keeps the word,
  and never the session's.
  A machine linked as a worker, by its way in, is told no `fence`,
  `wants`, `looks` or `joins` of a session living through another
  link: it is lent, `fence` told it only which lanes of other
  machines run unfenced, and what a session asks of the person and
  lays for them is theirs to read and no worker's, as the opening
  of the session's window is theirs to do. This
  node's own sessions go to it without theirs too, whole or cut
  to who they are. Nor is it told the `title` of a session living
  through another link on a quest this node keeps home, as it is
  told none of this node's own on such a quest (`Presence`
  above): a session of the person's other machine says the
  quest's title in its own. Of a session living on a machine that
  is no worker, a quest this node holds nothing of is kept so
  too; a worker machine's session on one, as on a quest the machine
  began, keeps its title, unless this node knows the quest: one shared
  here, given that machine or taken up from it is none the machine
  began, and nor is one said in words that can be no quest's id.
  An end that is no worker by its way in, and with which
  this node wouldn't share every quest (`Presence` above), is
  told each stub as a worker is. Stubs of a
  reading that stands are made again a quarter minute on, so a
  mark newly laid shows in them within two minutes. It
  says no `at`, and one told with it is kept without: a stub that
  said the time it was written would read, at the node it lands on,
  as a session of the machine that relayed it, under its address or
  its id, and each
  would be told again as that time moved, up to 4096 a link, where a
  stub is read by what else it says. It
  is in no group, and says so as `groups`, a list of none: the mesh
  reads a presence only where it lists its `addresses` and its
  `groups`, so a stub that listed none at all read as nobody where it
  landed, and a send to its address was refused there. It holds no
  lease and has no
  holder, so no group send and no hold's count reaches it. A stub left
  with no address is still told, reached by its id. Any past 64 of one
  machine or 4096 in all is left unsaid, and counted once in the
  node's log for as long as its link stands: one line says how many a
  link left out and for which cap, at its first keep after any is,
  then at a keep no sooner than ten minutes after the last line, and
  as the link ends, since a line each was over a third of a home
  node's log with fifty worker machines linked. Each line after a link's
  first says how many more, so a link's lines add up to the sessions it
  ever left out, not to those the other end lacks now, and a node
  killed outright loses what its links counted since their last
  lines. None is told of a machine the
  end told says it
  links itself (`links`, Facts), which tells it of each session by
  its own word, the nearer of the two: two worker machines that link
  each other heard of each other's sessions twice, from the machine and
  from this node. One told ends there as its machine is said, and is
  told again once the end says it links that machine no longer. A
  machine with more sessions here than the end keeps of another
  worker's, 256 where the end's hello says `many` and else 64,
  keeps its stubs all the same,
  since over their own link the end may be told fewer of them than this
  node tells it, and other ones; each counts while its stub stands, so a
  machine this node reaches no longer keeps them through the hold
  as any other does. A machine spared so is told of again only once
  this node has found it no such machine for 20 seconds running, by
  what the end says it links or by that count: two worker machines that
  dial each other lost their link and made it again every few seconds,
  each saying the other gone and back, and each turn told a worker
  machine all that machine's sessions and ended them again. One found
  such again inside that costs neither, and nothing else bounds it while
  the link stands: one found such again inside every 20 seconds is told
  of by no stub while that lasts, with no line in the log, which by
  the count leaves the end with what that machine tells it of its
  sessions itself. The hold is kept with the link, so a link made
  again starts with none. A link just opened tells a worker whose
  hello says `facts` no stub until the first frame that worker says
  behind its `Have`: its `Machine`, which says what it links, so
  that no stub it would refuse is told it and ended again. Any
  other frame said there ends the wait as well, and the stubs are
  told at once, as they are to an end that says no `facts`: a
  worker whose build says another frame first behind its `Have` is
  told each stub it refuses. One that says nothing behind its
  `Have` is told its stubs five looks on.
  An end that truly links a machine no
  longer is told its sessions those 20 seconds later, and knows them
  until then by that machine's own word, out of reach, which a stub
  told sooner would have waited behind. What an end says it links
  only ever
  lessens what that end itself is told: no other link's stubs are
  chosen by it, and nothing is told for it. Those of machines that
  are no worker go first, so
  many worker machines never crowd a laptop's lanes out of what a worker
  machine is told: a laptop's new lane at a cap takes the place of
  another worker's, which the far end then sees end. Among each kind,
  those the link was told already keep their place first, so a new one
  of that kind never ends a living one at the far end. Every link to a
  worker hears who lives on the machines that aren't and on the other
  workers, up to those caps, whatever its sessions read. Two workers
  that do link each other are held to a count too, with no node
  between them: an end whose machine declares itself a worker tells
  an end that declared the same no more than 256 of its own machine's
  sessions, those it told already first and the rest by their ids,
  and names each left out once in its log. The first 64 of them it
  tells whole. Each past them it tells as who it is, cut to the
  fields a worker is sent of a session it doesn't want (Presence,
  above), `groups` among them, and with no lease: a worker machine's
  sessions past its first 64 were otherwise told to no sibling, and the
  harness writes to no address its store holds no presence of, so with
  home out of reach nothing on another worker machine could write to
  one. A worker machine tells a sibling its own machine's sessions and
  no other machine's, so a session on a worker machine this one holds no
  link with stands here only as home's stub of it: with home out of
  reach, no worker machine that doesn't link its machine writes to it.
  Those told whole keep their place, and the rest go by their ids, so
  one told as who it is goes whole only once one told whole ends, for as
  long as the link stands: a link made again tells by ids. One told
  so that only ticks is told again each ten minutes, as to a worker,
  which reads a far `at` older by that lag wherever it reads one
  (Presence, above). An end whose hello doesn't say `many`
  keeps 64, and is told 64, each whole. One left out that this
  link never told is said ended to that end once as well: a link
  before it may have told it, and the Have that opens a link names
  the sessions living, up to its most, so that end would keep it,
  out of reach, until a later link opened. That end is said only
  once the other
  end says a machine that declares itself a worker: one that turns
  out lasting is told the session instead, and an end said ahead of
  its word had it let go a living session and its leases each time
  a link was made again. One that ends here as it waits is said
  ended at once, whatever the other end is, since its end is true.
  It holds to 64, each whole,
  while the other end has yet to say its machine, so no link between
  two workers opens with more told, and none is told as who it is
  alone to an end that turns out lasting, which would let go its
  leases and what it kept of it: it tells the rest once that end
  says its machine, as who they are to a worker and whole to one
  that declares itself none.
  The end that made a worker is told every session, whatever it
  declares. The end that hears holds to the count too, whatever it
  is told: a worker keeps no more than 256 of another worker's
  sessions, or 64 of one whose hello doesn't say `many`, whole or
  not as each is told, the first by their ids, those an earlier link
  left
  among them, and leaves out each past them, saying so once in its
  log. One told whose id comes before the last kept takes its
  place, as the teller's own count has it when it links again and
  tells by ids ahead of the end of what it now leaves out. What was
  kept before both ends were heard to be workers, as what an end
  told ahead of its machine, is let go past that count once they
  are.
  A machine its way in makes its worker, or releases, is no
  such other: its maker keeps every session it tells. One left out
  is kept when it is told again after another has ended, and what
  it says it is reached by counts all the same.
  One told and left out since ends at the far end, as one that ended
  does. Each of two such ends is a worker to the other too, whatever
  its way in: where a machine declares itself a worker, or its node
  has yet to say what it declares, an end that declared itself one
  and didn't make it is asked and asks nothing back, and what it
  says is refused, judged and labelled as a worker's is above. So
  is one that has yet to say its machine, by a machine that declares
  itself a worker. An end that takes facts says its machine as the
  link opens, ahead of anything it asks, so the machine a worker
  works for is refused nothing by this, and a lasting machine weighs
  a worker by its way in alone. So no worker machine steers or updates
  anything on another worker machine, follows its talks, holds its
  sessions, or speaks as a session it holds no presence for there.
  A start, the end of one for its starter, a run and a
  quest it was given (frame 22) are all a worker machine is asked by a
  sibling. Two
  starts are taken. One, once each machine has said it declares itself a
  worker, is the arrival of a
  session carried from it, or of that quest's own trees, where all
  of this holds. Its command is word for word what a carry gives
  an arrival's start (see Carrying a Quest) in this machine's own
  build, so two worker machines whose builds word it otherwise start
  none, its quest and its session each an id's letters, 64 at most. It
  names the machine that asks as the
  machine left, and a pinned key proved that machine: the key its
  link came in by or, where this machine dialled it, the host key SSH
  held the far end to over a line of this machine's SSH file, the
  two proofs any other start of a sibling's goes by (below), so
  either machine of a pair can ask the other an arrival; an end that
  answers gates lets one all the same. It needs this
  machine by name and nothing else, and says no more of its start
  than a carry does but the fence it declares, whether it starts
  strict and its mark as the person's carry, which go on as they
  were said, whichever key proved the machine, for this machine's
  node to judge as it does any start relayed to it: the word that
  lets it is its maker's. Whether it may cost isn't held either: the
  person's carry says so as it names a machine, and this end takes
  that back from each start it hands on. It is asked under a name,
  so one asked again under it joins its start. And the end that
  made this machine told of a carry of that quest from that machine
  to this machine, ordered no more than an hour before and no more
  than five minutes ahead of this machine's clock, and ordered as
  the arrival says: by the person where it names nobody, else by
  the cell it names for the reason it gives. That is read from the
  carries kept here with the mark `maker` (see `Carries` above)
  that the machine kept as the one that made this told (see A
  Shared Quest), so a line so marked of any other end lets
  nothing; where no machine is kept as that, or the link shares
  no quests and so reads none, the start is refused. They are
  records in this machine's state, so whatever can write there as
  its node's account can write such a line. A told carry is
  matched by its quest and machines, not by its session: which
  sessions arrive is the leaving machine's word, as their files are,
  so how many start on one told carry is the two nodes' to bound,
  not this rule's. Such a start is handed to this machine's node
  as one relayed from that machine, and the log names the machine that
  asked and says on whose word it was let, as the end or the
  machine that made this one and never by name. Before it is,
  this end
  marks that quest as taken from that
  machine for a carry (see A Shared Quest), so that machine's handover
  of it crosses their own link. The mark is made
  again at each such start let, and it stands though the start
  then fails. A quest taken back from that machine on this machine
  by a person (`mycelium unshare --from`) keeps when that was,
  in `siblings/<machine>/<quest>/taken-back`, whether or not the
  mark stood: written before the marks go, and put in place
  whole. A carry's own taking back of a seat it gave keeps none.
  Every machine keeps it, one no other made too, though it
  starts no such arrival, so none is missing on a machine that
  first keeps which end made it after. A carry ordered no later
  than that time is passed
  over as told no more, since the word that took the quest back
  is the newer: it lets no arrival, and no mark is made on its
  word. Where nothing else lets the arrival, the refusal says
  when that carry was ordered, when the quest was taken back
  and what any other told carry missed. The two times are read
  off two clocks, the
  ordering machine's and this one's, with no allowance between
  them, so clocks apart can pass over a carry ordered just
  after, or let one ordered just before. A carry ordered after
  it lets its arrival and makes the mark as before; a time kept
  there that can't be read refuses each, until the quest is
  taken back again, which writes it anew and passes over each
  carry ordered before then, as the refusal says.
  Where the time can't be kept the quest is taken back all the
  same, and the command fails saying so and where the time is
  kept. The mark is made
  holding the lock a person's taking back holds (`given.lock`,
  see A Node Tells a Session to Carry Itself), and only where
  the time
  kept is still the one the arrival was judged against, so a
  taking back that comes between refuses that arrival. The
  mark is made away from the link's own work, since an end a
  node dials answers where that node serves every link and
  client: it waits for that lock the five seconds a person's
  word waits, the link answering its other asks meanwhile, and
  the start is handed on once the mark is made. Where another
  holds the lock still, as a command stopped does, the arrival
  is refused. An end makes the marks of four arrivals of one
  machine's at once; one asked meanwhile waits its turn, taking
  no thread, and each is tried in its turn, however many wait:
  no count of them refuses one, so a machine that carries tens
  of sessions in one breath has each let. One is refused untried
  only where 13 marks made since it was asked each waited those
  five seconds and found the lock another's, which is a lock
  that is stuck: sixteen marks are tried against it, whichever
  waited behind them is answered inside twenty seconds, and
  a worker machine that repeats itself while the lock is stuck takes no
  more threads than four. A worker machine
  asks an arrival once, so one refused either way is judged
  anew only when it is carried again, as each refusal says.
  Nothing removes the time;
  it goes with the machine. One that
  misses any of these, or whose mark can't be made, is refused
  saying which, and none is started narrower.
  Where the asking machine's end said `seats` in its hello, an arrival
  no such carry was told for is let on another word of that maker,
  as a session's own: one a cell on that machine ordered carried, or
  one that machine's node carried, to ease its machine or at the
  asking of a program on the machine that made it. It names who
  ordered it: either a cell, by a cell's address, letters and
  digits, 32 at most, and never as `person`; or that machine's own
  node, by `node@` and that machine's name, letter for letter as
  this end knows it, and the node of no other machine. And it
  says a reason of at
  most 1024 bytes that holds no control character, no line or
  paragraph separator and no format character, so it shows whole
  on one line. Both are the asking machine's words alone: nothing
  here proves which cell ordered it, or that the machine's node
  carried it.
  It bears no mark as the person's carry, so this machine's node
  starts it as an agent's, in its agent fence or stricter, and it
  stands here as a new cell. And the machine kept as having made
  this one said that machine was given its quest: the record
  `siblings/<machine>/<quest>/given` that a run goes by (below),
  its maker's word and never the asking machine's. A maker says so
  of at most 32 worker machines a quest, the first by name (see A Shared
  Quest), so a worker machine past those is refused as one given
  nothing. And this machine shares the quest still in its own right, as
  it must to answer a machine beside it of one (see A Shared Quest):
  that word is kept for a quest it only reaches too, holding none
  of it, and there, or where a person stopped sharing the quest
  here, or it is kept only as the quest above another, or its
  ledger can't be read, no session of it starts.
  Where its maker said nothing of that machine and quest, a
  session's own is let on the asking machine's own word instead,
  and only of a quest this machine holds nothing of: no ledger of
  it nor a person's stop of it, no record, no scratch, and no
  folder of it under `siblings` for any machine, so no word of its
  maker's or a person's and no carry taken before. A quest it holds
  any of goes by its maker's word alone, as above. It keeps that it
  took the quest so, a file
  `siblings/<machine>/<quest>/on-its-word` beside the handover's
  mark that says when it was made, made before that mark and
  holding this machine's gifts, where what let the arrival is
  looked at again. While that file
  stands, that machine's next session of the quest is let by it and
  counted no more. A machine holds 32 quests on one machine's word
  and 64 on the words of all, and a quest past either is refused.
  Taking the quest back from that machine here (`mycelium unshare
  <quest> --from <machine>`) takes the file away with the
  handover's mark, and that machine's own word is taken for that
  quest no more. Three things take the file away with no person's
  word, so a count never waits on a command. The machine that made
  this one takes it by saying that machine was given the quest, as
  that word is kept: the quest goes by that word from then. And a
  file made more than six hours ago, alone in its folder but for
  the handover's mark, of a quest this machine holds no ledger,
  stop, record or scratch of, is a word left behind: it counts no
  more, it holds the quest to no machine's word, and the next file
  made takes it and the handover's mark away, so that quest comes
  again as any other does. And a quest held so for a pass ahead
  alone is let go by this machine's node once it drops the pass's
  parts (A Shared Quest). Six hours are past the longest a carry
  runs, so the file of an arrival whose handover is still crossing
  is never read so, and neither is a file that says no time. The
  file is read as the maker's word by nothing: no run, no read by a
  machine beside and no session's own that goes by the maker's
  word is let by it. An arrival weighed (`Weigh`) is answered as
  it would be let, and marks and counts nothing. So any session on
  a worker machine a pinned key proved has a session started here
  as an agent's, in this machine's agent fence or stricter and
  inside its counts of starts, with a handover of its choosing,
  for each quest id this machine holds nothing of, 32 at a time.
  While the file stands this machine takes the quest's record from
  that machine too, its README as a first copy, and from no other
  (A Shared Quest). For six hours from the time the file says,
  this machine stops its share of that quest neither as one that
  ended nor on its maker's word that it knows the quest, so what
  the carry hands over meanwhile crosses to it (A Shared Quest).
  While the file stands and the quest hasn't ended here, its
  maker's `known` never ends this machine's share of the quest,
  however old the file, so what that machine hands over later
  crosses too. The share standing so sends what is written here to
  no machine: the record crosses from that machine to this one, and
  nothing of it back.
  What that session writes of the quest here is taken by the
  machine that made this one once it gives this machine the quest,
  as it does on hearing of the carry from the machine the session
  left, or from this machine by the line that one swore to it
  (`Sworn`; Carrying a Quest), and not before: it takes nothing of
  a quest it never gave this machine. KNOWN WRONG: where it hears
  of the carry neither way, as where the machine the session left
  kept no key to swear by, what was written stays here.
  An arrival that names who ordered it or its reason wrongly is
  refused saying how, since those are its asker's words. One refused by
  what this machine keeps, its maker's word, its own share of
  the quest, what it holds of the quest or on machines' own words,
  or a taking back, is told only why no told carry let it, as a
  worker machine
  given nothing is, whichever of them failed and whether or not
  it could be read: the rest goes to this machine's log alone, so
  the answer says to no worker machine which quests this machine holds
  or which its maker gave that machine.
  That word is read whatever a carry told of the quest missed, an
  hour gone by or another cell's order, and the log says what it
  missed beside the word that let the arrival. The handover's
  mark is made for a session's own as for a told carry, before this
  machine's node is asked, and no hour bounds it: the mark
  outlives the word, until the quest is taken back from that machine
  by hand. A quest so taken back, whose time is kept as above,
  starts no session's own arrival from that machine, and that machine's
  next ask puts no mark back, until a person gives that machine the
  quest on this machine again (`mycelium share <quest> --to
  <machine>`), to read, to write or as a seat. That command
  keeps that it did, as `given-since` beside the time, once its
  gift is made, and says on stderr that the taking back holds
  against that machine's seats no longer, and in its answer, as
  `lifted_taking_back`, when that taking back was made (A Shared
  Quest, below). The file holds the time
  it answers, and lifts that taking back alone: it is kept only
  where the time is still the one the command read before it
  made its gift, the next taking back takes it away before the
  gift, and one left behind all the same answers an older time
  and lifts nothing. Nor does a gift by hand that a build before
  this one made after a taking back, which kept no such time:
  share the quest with that machine again. Where the time can't be
  read the gift stands and nothing is lifted, and stderr names
  what writes the time anew (`mycelium unshare <quest> --from
  <machine>`); the gift
  is one in its own right, so that machine is served the quest from
  then as any machine given it is. The maker's word stands
  through a taking back here and lifts nothing, being the older
  of the two. Nor does a seat a carry gave that machine, nor the
  quest as a carry out of this machine gives it to that machine to
  write, by the mark a person's `--write` makes: neither is a
  person's gift, whoever ordered the carry, and a carry out to a
  worker machine the quest was taken back from says on stderr that it
  gives that machine the quest to write again and lifts nothing for
  its seats. Where all else would
  have let the arrival, its machine is told that the quest was taken
  back from it, when, and the command that gives it again, as a
  carry told before then is told the first two. The gift is
  looked for again as the mark is made, holding this machine's
  gifts, so a taking back half made as the arrival was judged
  starts nothing. So a maker that
  gives a worker machine a quest lets that machine, whenever it asks,
  start sessions of the quest as agents' on each machine given it that
  no person has taken the quest back from it on, in that machine's
  agent fence or stricter, and have its own handover folder of
  the quest taken there.
  An end that said no `seats` is answered as before, word for
  word. To one that said it, each refusal this end makes of an
  arrival it weighed as that of a machine beside it, as above, opens
  with `nothing started:` and a space, then why: this end refused that
  ask before it handed anything to its machine's node, so that
  ask started nothing and never will. The words speak for the one
  ask they answer. A start asked before under the same name, with
  no answer heard, may have been handed on then, so the asking
  machine starts its session again where it was only where every ask
  it made of that start was answered in these words. What this
  machine's node answers of a start handed on never goes back in
  them, to any end: one that opens so is sent after
  `its node answered:` and a space. On every other failure, and
  where no answer comes, the start may have begun here, so the
  asking machine starts its session nowhere again: the session stays
  parked there until what became of it is read. Some refusals
  that hand nothing on are among those all the same, worded as
  they were: of an arrival asked before both ends have said what
  they declare, of one asked by a worker of this machine's by its
  way in, and where this machine's node can't be reached.
  A carry is told only by
  a node that runs, so with
  the machine that made two worker machines asleep no new carry of the
  person's between them starts, while one told before it slept
  still arrives within its hour, and a session's own goes by the
  word its maker last said, or, of a quest the landing machine
  holds nothing of, by the asking machine's own. Any other start
  is taken of a sibling only where a pinned
  key proved it: the key its link came in by, or, where
  this machine dialled it, the host key SSH held the far end to over a
  line of this machine's SSH file, since of two worker machines one
  dials and the other has no key that came in to go by. Such a start
  goes whole to the machine's node as one relayed from a proven machine,
  so the fence it declares is weighed there as that machine's word, and
  never as the person's carry; it is pinned to that machine, which makes
  no machine for it. That node takes it as an agent's start whichever
  machine dialled: stopped where the person stopped agents' starts,
  counted and limited, and strict but where the machine keeps a proven
  relay's agent fence (above). Such a start may say in its `asked`
  the quest the asking machine's node gave this machine to write on
  its own word, for the lane it starts: `"gives": ID` (The Socket,
  `"Start"`). A node gives so where the lane's sprout asks it to
  (The Worker Socket, a sprout's `give`), and this end reads the key
  wherever it is said. It
  weighs that quest before its node is handed anything. One this
  machine shares in its own right is weighed no
  further: the lane starts as one that said nothing, and no mark is
  made. Any other is taken on the asking machine's own word as a
  session's own arrival is, above, and on its terms: this machine
  keeps a machine as having made it, no person took the quest back
  from the asking machine here, and it holds nothing of the quest or
  holds it on that machine's word already, within the same 32 and
  64. It keeps `siblings/<machine>/<quest>/on-its-word`, and no
  handover's mark beside it, since a lane brings no handover: made
  holding the same lock and in the same turns, four at once and 16
  in hand, before the start is handed on. A quest held on that
  machine's word already is let by the file as it stands and counted
  no more. So the quest's record crosses from that machine as a
  carried session's does (A Shared Quest), and a session started
  here can load the quest once it has. One that can't be taken so
  is refused with nothing handed to this machine's node, as
  `<here> starts no lane of <quest> for <machine>, since it keeps no
  word of the machine that made it that <machine> was given it`,
  whichever of them failed: the rest goes to this machine's log
  alone, as an arrival's does. Where the asking end said `seats` in
  its hello the refusal opens `nothing started: `, as an arrival's
  does. The key is the asking machine's word alone: nothing here
  proves that its node gave anything, or that a session there works
  the quest. It is read of a sibling a pinned key proved and of no
  other end, and the node the start is handed to keeps none of it.
  KNOWN WRONG: the record crosses at the two machines' next look,
  and nothing holds the lane until it has, so a lane that extends
  its quest first is refused by the quest's own tool and says so to
  its asker. KNOWN WRONG: the mark stands though this machine's node
  then refuses the start, as an arrival's does, and the record crosses
  all the same, so it is no word left behind: it goes as a person
  takes the quest back from that machine here, or as the machine that
  made this one says that machine was given the quest. KNOWN WRONG:
  what the lane writes of the quest here reaches the machine that made
  this one by no road, as above. The dialled half proves a place and
  not a name: the name is the one that line's far end first said,
  held to its line after, and SSH holds a far end to a told host key
  only as the options the node dials with say, which it neither sets
  nor checks. A line may be the word of whoever made the machine, its
  host key told by the same hand, or be written from a way another
  machine passed on, with the address and host key of the one machine
  that way names. So the name a line's far end says is held, as its
  link opens, to the ways the node keeps (Discovery): the dialled
  half holds where the way kept under that name is at the address
  dialled, whatever other name's way is there too, and where no way
  is kept under that name or at that address, the line being then
  its writer's word alone. Where a way kept says otherwise, the
  name's at another address or, the name having none, another
  name's at that one, or the name's way can't be taken, the far end
  is a sibling nothing proved, and the node's log says which, and
  again where that changes, four times a link and once more to say
  it is said no more. It is linked on under the name it said,
  but no way it says over that link is kept while it is so, since
  its own word of its way would prove it at its next dial. So
  nothing it says can mend the ways, and it is judged again over the
  same link: at each look where the folder of ways has changed, or
  had within two seconds of the last judging or reads changed ahead
  of the clock, and once a minute where it hasn't, as a way lapses
  by its time alone. Once the ways
  kept say nothing against it, it is the machine its line reaches
  from then, as the log says, and ways cross, those it said while
  unheld, each machine's way as it last said it, its own first,
  heard then as if said then: a worker machine given an address
  a worker machine gone within the day held is a sibling proven once its
  own way is kept. A far end held is never judged again, so a way passed
  on since proves nothing against it. A sibling that says a wrong
  way first under a name none is kept for so holds unproven here,
  from its link's next opening until a day after that way was last
  said, that name's machine, and any machine no way is kept for that
  a line reaches at the address it said. Being judged again gives it
  no more than a way kept does (Discovery). A way a day unsaid is
  none kept. So is a file of no bytes, as a machine stopped as a
  way was written may leave, and so, a day after it was written,
  is one whose bytes are no way: no text, more than a way's file
  holds, or text that reads as none. Within that day such bytes
  hold their name as a way that can't be taken does. A word heard
  is kept over a file that is none kept. Only a node removes one,
  as it reads its ways, saying so, or saying that it couldn't; a
  link's read leaves it and says nothing. Another name's way
  that can't be taken is passed over as at no address. An address is
  held by its numbers, so a line that names a host by name is at no
  way's address: one to a machine that says a way of its own names
  that machine by its numbers, or its far end reads unproven from
  the dial after that way is kept. Only a line of that file is held
  so. A dial by a provider's program, as a home's of a worker machine it
  made, and one by the node's own `--ssh` are held to no way, and ways
  cross them as they did. An end that answers gates for
  its workers, as only one its node dialled does, answers a sibling
  by them alone but for the arrival of a carry its maker told of
  (above), so a link that came in to a worker machine takes a sibling's
  start whole whatever gates that machine answers. A sibling no
  pinned key proved is refused its start, told that, and a start
  that opens as an arrival is weighed as an arrival alone. A run
  is weighed as a sibling's once each machine has said it declares
  itself a worker, and taken where all of this holds. A pinned key
  proved the sibling, as for its start: the key its link came in
  by proves its name, and this node's dial of a line of its SSH
  file proves the place reached and no name, so there the name
  the record below is read under is the far end's own first
  word. The run is an agent's, or
  says nobody: never the person's, nor one they asked. It needs
  nothing of a machine, or this one by name, prefers nothing, and
  names no folder; the `cores` it says, what it tolerates, whether
  it `may_wait` and how long it `lasts` go on as said. One that
  prefers anything is refused as `it prefers something of a
  machine: ask it again preferring nothing`.
  And it names a quest that the
  machine kept as having made this one said that sibling was
  given, the record `siblings/<machine>/<quest>/given` (see A
  Shared Quest): its maker's word, never the asking machine's, and
  not the wider word that the sibling reaches the quest. Where
  the link shares no quests, none is taken. Such a run is handed
  to this machine's node as a strictly
  fenced agent's whatever fence it said, declaring none, pinned to
  this machine, its `from` the sibling and its quest as said, and
  marked `proven`, by which a node can tell it from any other run
  asked from another machine; the log names the machine, the quest
  and how the command begins as the run is handed on, whatever
  the node then answers. The machine that makes worker machines gives a
  session's quest to that session's machine alone, so by that word a
  worker machine ran nothing for the machine beside it. So a run is
  taken on a second word as well, the sibling's own: where its maker
  gave the sibling no part in the quest it names, or gave it one in a
  quest this machine doesn't share itself, as its node reads that
  (below), the run is taken all the same where one machine made
  both worker machines. This machine keeps a record of the machine that
  made it, laid as it was made and not kept on the first word of an end
  that said it did; that machine isn't the sibling, whose run
  would be its maker's; and the sibling's node last said over this
  link, as `made_by` of its machine, the very name that record
  reads. Which machine made it is the sibling's own word, where
  what it was given is its maker's, so it buys less: a run taken
  on it is handed on as the other is but marked `made_alike` and
  never `proven`, and runs for no quest (below). A node from
  before the second mark reads such a run as one no end marked.
  The log says which word let a run, and of one let on the second
  names no quest. A sibling given a quest this machine doesn't
  share, which the second word doesn't let, is handed on as given,
  as before there was a second. One that misses any of these is
  refused saying which, a record that can't be read said only as
  that with the fault in the log, and none is run narrower; a
  sibling given no part in the quest is told that alone, and why
  the second word didn't let it is in the log alone, since said
  to that machine it would tell which machine this one keeps as its
  maker. Each refusal ends by what works, one of three, or by the
  second and then the third where the run is the person's and
  nothing proved the machine: how the
  same run is asked so that it is weighed past what refused it;
  or, of the person's run, one that says so or that says who
  asked it, as their node sends it to a worker machine, that it is asked
  from the machine that made this one, if one did; or, where no
  ask of a worker machine's is,
  that this isn't the person's to do by hand and what a session
  that meets it does, `a session that meets this tells its
  orchestrator, as a finding`, and what it tells: what this
  machine holds or was asked. That last is said of a session and
  not to the reader, since a run doesn't say that a cell asked
  it: a node says an agent asks one wherever it can't tell who
  does. A worker machine nothing proved is told that last whoever its
  run says asked it, since what proves a worker machine is weighed
  first, and ahead of it, where the run is the person's, their road, in
  the same words whether or not this machine keeps a maker, of which
  such a worker machine is told nothing. A
  node that keeps which machine made it takes either mark only of
  a link's end. Where a person works that is an asker it judges the
  person's. Where none does, as a node started `--unattended`
  says, it runs nothing asked from another machine but the one
  that made it (frame 15) and a run so marked, and believes
  either mark only of an asker that speaks for a link, where sessions
  run as an account of their own, as it believes that its maker
  asked, and on no looser reading of which machine made it,
  saying which of these held where one did. Either holds the
  run to more. One that names a folder or no quest, is said
  asked by the person, needs other of a machine than that it is
  this one, prefers anything of one, or declares a fence runs
  nothing, and none is mended to fit. The `cores` it says are told
  its launcher where this machine declares the word for them
  ([The Socket](the-socket.md#the-socket), `runs_beside_cores`).
  Its quest
  counts on the word of the end that let it, which held the machine
  to its maker's word, where this machine shares that quest
  itself, not aside and not only as one above another: no
  exchange writes a machine beside into a quest's ledger. It begins
  in the scratch of that quest, `<scratch>/<quest>/tmp`, which it
  is told as its temporary folder, and nowhere where the quest
  doesn't count, keeps no scratch there, or the folder the run
  entered proves another than that one. The node makes that folder
  where it isn't yet, as for any agent's run, and keeps it as the
  folder above it is shared (see what an agent's run is told as
  its `TMPDIR`, under The Socket), so on a machine whose launcher
  runs a command as another account, which keeps its scratch for
  the two, that account enters it. A run marked `made_alike`
  runs for no quest, this machine's or another's: the quest it
  names is its asking session's own word, kept in the run's
  record as `names` and counted for nothing. It begins in a
  scratch this machine keeps for the asking machine alone,
  `<scratch>/beside.<room>/tmp`, a name no quest's id is, made
  and told as a quest's is, and nowhere where this machine keeps
  no scratch or the folder the run entered proves another than
  that one. A node takes that mark only where it reads for
  itself which machine made it, by the reading it says `made_by`
  by, where a person works too, and a run marked both ways is no
  link's end's and runs nothing. It is a machine beside's run in
  all else, held to every bound here and counted with those let
  as given. A machine beside's run starts no
  session: a session on a worker machine
  starts by a start or an arrival alone, and a launcher that would
  make one of a run's command is that machine's to mend. It asks
  no cores of that machine, since it may need nothing of a machine
  but that it is that one: what such a run takes there is that
  machine's own to bound, as its door bounds a build.
  Four go at once for one
  machine and eight for all the machines beside, counted apart from
  what is asked on that machine, and one past either is refused;
  a run keeps its place until nothing of the process group its
  node started is left. And one that says more than 16 MiB on
  its two outputs together, or goes two hours, is stopped and
  its asker told which as its end, as it is stopped once its link
  drops. What it started and left going in that group is killed
  as the process the node started ends, whether or not it holds
  the run's outputs still; what left the group is its fence's to
  end. What of the group the node's account may not signal, as
  another account's, is not killed: it is waited out, its place
  kept. The dead no parent reaps keep a place ten seconds past
  the kill at most, twenty past the word to stop.
  Either end asks a run (frame 15), so each of
  two worker machines asks the other, whichever dialled. One end is
  taken of a sibling: of a start, for the
  cell the asking node's book names its starter (frame 18,
  `{"Starter": address}`), where a pinned key proved the sibling by
  either proof its whole start goes by and this end answers no
  gates. It is handed to this machine's node as a starter's end
  from that machine, and that node ends the hold only where its own
  book let the start go ahead as relayed from that machine, so a worker
  machine ends on its sibling only what it began there. Each steer and
  update is refused as before, and so is an end for the person, or
  for an ended starter's orchestrator, and any end of a sibling
  nothing proved or of one an end answering gates hears. A worker
  by its way in is taken that one end too, of the lane it sprouted
  on the machine that dialled it, and refused each other.
  What such an end
  tells the other still goes by
  the way in. All of it goes by what each end says of itself, so it
  holds between two machines that keep to it and binds none that
  says otherwise, as a way in does. An end that says its machine
  with nothing declared yet, as one whose node is slow to answer
  does, has its words taken as a peer's until it says what it
  declares, a hold, a pivot and a word to the whole machine among
  them: it may be the machine a hold must come from, and a word
  dropped is lost where an ask refused is asked again. What it asks
  meanwhile, a start, a steer, an update, a build to take, a carry,
  an end or a run, is refused by a machine that declares itself a
  worker and that it didn't make, as a worker's ask is, naming it
  and saying it has yet to say what it declares, whether or not it
  has spoken of a quest since: it may be a worker, and a worker machine
  is asked nothing by one that may be a sibling and has yet to say so.
  A start is refused whole, the gates that machine answers its
  workers among it. The talks it asks to
  follow, said once as a link opens, wait: they are followed once it
  declares itself no worker, and let go where it declares itself
  one. The end that made a worker is refused nothing by this, nor is
  any end by a machine whose own node has yet to say what it
  declares, which doesn't know itself a worker. An end
  whose own node has yet to answer hears a declared worker as one, a
  lasting machine's end too, and what it refused or let go by then
  isn't asked for again on that link. Two of the person's own
  machines that each declare themselves workers are held to it as
  two worker machines are. And a session left out of the count above is
  told to no worker, so its word to one waits there and is let go,
  though through a home linked to both it still crosses. A session a
  link ends, a stub
  or not, has its presence file removed and is kept for a week in the
  node's claims folder as `<machine>.gone`, one JSON object
  keyed by session id: `{"<session>": {"at": MILLIS, "presence":
  BODY}}`, its presence as its machine last wrote it. A session let
  go is laid at the file's end in one write, over the closing
  brace: a comma, a line's end, the session under its id and the
  brace again. So what a let-go writes is that session's own words,
  however many the file keeps. Nothing is taken out of the file in
  place: a session let go twice stands twice, and a reader takes
  the later, as a reader of a JSON object does; one past its week
  stands until the file is written whole, and a reader passes it
  over by its `at`; and one whose presence stands again is kept its
  week all the same. The file is written whole, staged and renamed
  into place, with each session once and none past its week, while
  it is under 4096 bytes, where over half of it would be of
  sessions past their week or said again later, and where it
  doesn't end as it was written. A write at the file's end is no
  rename, so a reader may find the file torn: cut short, in the
  instant of a write and after a writer that died in one, or as
  long as it was to be and ending in bytes that are no words,
  after a machine that reset in one. It stays so until that
  machine's next session is let go, which writes the file whole.
  Each session laid in place begins a line of its own, so the
  tear is in the last line. The node's own readers take each
  session whole before the first fault in the object's words,
  whatever the fault, and none of a file that opens no object; a
  harness takes a file that doesn't parse as saying none. The
  writers of one file, the node and a
  link that runs apart from it, take turns by a lock on the file
  (`flock`), and one that waited opens the file again where a whole
  write took its name. A harness reads it
  to tell a session gone from one never told, and its shape changes
  only as this protocol does. Where the claims folder holds
  `.gone-told`, a link to a folder, each such file is written
  there too as a session of that machine is let go, for
  its group to read (mode 0640), by the node and by a link that
  runs apart from it alike: the same words at the copy's end where
  the copy is as long as the claims' file was, and the file whole
  where it isn't, so a copy ends torn only where the claims'
  file does. Where the claims are the node's
  account's alone, as on a worker machine, a session reads them from
  that folder. Whoever makes the machine makes the folder and the
  link, since who may read there is theirs to say: on Linux a
  file takes its folder's group only where the folder is setgid,
  so the folder is made so (mode 2750) with the group that reads.
  The node writes there only while the folder is its own
  account's and no other may write in it, and one it can't write
  to, or a file it can't, is said in its log and is in the way of
  nothing. Each machine's file the folder lacks, or holds a copy
  of that is behind the claims' (another size, or written before
  it), is written with the next. So a folder made anew holds them
  all once one more session is let go, and none until then, and
  a copy a failed write left short is mended by the next session
  let go, whichever machine's. A stub ends when its session does, or
  once the link that carried its session has been down 122 seconds: 60
  for a link with that machine to come back, the 60 this node then holds
  each session that link's `Have` leaves unnamed, as said above, and two
  looks, or once its machine's word that its node is away (`Away`)
  has marked it so for as long. So a stub told stands through a
  worker's node replaced as it
  runs, its session neither ending nor beginning again at the machines
  told of it, and where the link is back inside its 60 seconds and
  stands, one whose session never says its presence again ends there
  as its record goes here and never before it. It is counted from the
  drop alone,
  however often its machine links again without saying its sessions. A
  session whose node never answers, or whose link never returns, reads
  as living those 122 seconds wherever its stub was told, and what is
  sent to it there waits that much longer for its refusal. A link let in
  once the stub has ended
  still has its sessions end and begin again where their stubs were
  told, and so has a session this node holds past its hold, a word
  of it waiting to be judged. A mark of being out of reach dated
  more than a second
  ahead of this node's clock stands for nothing, and where two
  machines carry one session, one of them out of reach, the stub
  told is of the one a link carries. A machine linked while the
  link is down is told no stub of the session until its presence
  comes again, and a session that went with its machine reads as
  living that much longer where its stub was told. A node says in
  its log how many sessions a link is told ended so. What is said to
  a stub
  crosses this node, judged as ever, and waits here for the link
  where none carries its session. Stubs come from what the link's
  own store holds, so only sessions of this realm cross, and no flow
  between realms widens. A link's far end that is a worker telling of
  a session as `relayedFrom` anywhere is a word it can't say, dropped,
  and no node tells a stub again, so a stub is one hop. A node that
  tells stubs keeps one kind of that word, for its list alone: a
  worker's, of a session on a machine the worker said it links
  itself (`links`), which is neither end of the link, which the node
  made or let in, and which no link of the node's own reaches
  now. Heard ahead of a `Machine` the worker said before it, the
  word is weighed by that one's `links` (`Machine`, above). The
  word may say the session's id, the
  addresses it goes by, no groups, `relayedFrom`, a
  state and a title, an id or an address 128 bytes at most, and
  nothing beside. Eight addresses are kept: of more, the first, the
  session's own and those said last, as a worker of this build
  lists them, each judged as an address before any is let go; and
  the log says once a link that the worker tells more than a row
  keeps, with how many it said and how many are kept. One that
  lists more than 64, as many as a presence is judged by, is
  dropped whole, none of its names judged. One that says a fence,
  a lease, a holder, a
  starter, a hold stood in before, a return or any field else is
  dropped whole, a list of no leases
  being none, as a hold before or a return said in a shape the node
  can't read is, and so is one of a session the node holds a presence
  of, or holds as gone. A session held is weighed by every name it
  goes by, its id and each address, in either case, against the
  word's id and each address kept of it, since a session that says
  no address is listed by its id: a name let go of a longer row is
  weighed against none, as it is where its worker tells eight. What
  is kept is those fields built
  again, with `toldBy` naming the worker and `at` the time the node
  heard it, in the node's memory and
  in no store, so nothing that judges a session reads it: no carry
  is judged arrived or never left by it, no hold, start, wake, count
  or purge sees it, no end is noted as it goes and none is taken
  back as it comes, and no link is told it. Only the reply to
  `"Shown"` holds it, a request of its own, since a carry, a count
  and a balance read the reply to `"Sessions"`; one is left out
  there whose id or address a session held goes by, weighed the
  same way, or whose machine the node has come to link itself. It
  goes as the worker says the session ended, says `links` without
  its machine while no `Machine` of its own still waiting names it
  (`Machine`, above), says a word of it that is dropped, or ends
  its link.
  One worker is kept 64 of one machine and 1,024 in all, and every
  worker 4,096, counted apart from the presences and stubs held, so
  none takes a place of theirs; one dropped is said in the log with
  why, once a session until that session ends or a word of it is
  kept, and unsaid past 1,024 sessions said so, which the last of
  them says. Of those dropped as of a session the node holds or
  held, by its id or by an address, a link says whole the first
  four in ten minutes and counts the rest, with the first and the
  last session of them, in one line by the clock once that time is
  up, at a keep or ahead of the next such line, or as the link
  ends. It says so too of the presences its store refuses as not
  the other end's to say, each said once a session as well. Where
  a link runs beside a node, a line of a session the node holds or
  held, whole or a count, is said only where no other link of that
  node said one in the ten minutes before: one that comes sooner
  is counted, and the next such line said ends with how many were
  kept from the log so, what they counted in all and the machine
  whose link the first was; a line of a presence refused is said
  whatever the node's other links said. One
  of a machine the node's own link says the sessions
  of is dropped with nothing said: a worker machine tells of each
  machine it links until it hears which the node reaches, as at each
  opening of its link. The
  reply to `"Shown"` is made apart from the node's one thread, as
  the reply to `"Sessions"` is, and `mycelium shown` prints it. A
  worker tells such a word to the end that made its machine, where
  that end's hello said `lists`: a stub with no fence of each
  session living in reach, by its own machine's word, on a machine
  the worker links itself that the maker's `links` doesn't name, 64
  of one machine at most, the first by their ids, the rest counted
  in its log. Such a stub lists eight addresses at most, as the
  word may say, of those its session is judged by that no other
  session standing goes by: of more than eight such, the first of
  them, its session's own and those said last, so a session that
  has taken a ninth name is told still. Where another session goes
  by the address it signs with, the first is the next it lists. A
  worker from before that lists all of them. A maker from before
  that drops such a word whole where they are more than eight, so a
  worker cuts its list; a maker since keeps eight of it, so a
  session shows there whichever end is the older. It ends one as any
  session it told, at once as the maker's `links` come to name its
  machine. Those of a machine the maker's `links` name no longer it
  tells anew only 122 seconds after: the maker may hold that
  machine's sessions itself, out of reach, for as long as a stub
  told of one stands (Stubs, above), and drops a worker's word of a
  session it holds. Of a machine the maker names again meanwhile it
  tells none.
  Where a
  machine is told a stub of a session and links that session's own
  machine too, that machine's own word is the one kept, whichever
  came first. It takes the place of a stub that names it, and the
  leases held with the stub are let go first. A stub that names the
  machine whose word is held waits behind it, in reach or out of it:
  the link that told it holds it and puts it again as the store's
  presences move, so it lands once that word is let go, and the log
  is told nothing of its wait. One refused outright after it waited,
  its session come to be held under a third machine, is said once.
  One word held gives way to a stub: where the end that tells the
  stub made this machine, by a record laid as the machine was
  made, this node has seen the machine whose word is held out of
  reach for ten minutes, counted as a name's ten are, and no link
  of this machine's with it stands or was let in within those
  minutes, that word is let go, which the log says, and the stub
  put again. A session that moved is said ended by the machine it
  left, and one released since says nothing more, so its word
  would stand for good. The ten minutes are of time this machine's
  node saw the other gone; while the node is stopped a link that
  outlives it counts them from the drop, by the clock. They are
  counted for each session, and end as its machine's link says
  that session again and no sooner. A link that dropped before it
  said the session leaves them as they were where the mark bears
  a time seen; where it bears none and this node keeps that link,
  they run from that drop, beside what earlier runs saw. The maker's
  stub leaves the word of a machine in reach, linked again, let in
  within the ten minutes though its link dropped since, bearing no
  mark here of when it was last linked, or seen out of reach a
  shorter while, as a link that drops and is made again leaves
  one. It is refused, which is said once a link, and waits, to be
  put again as presences move and at each minute's keep. A letting
  go that ends in an error is said once while the stub waits,
  whether or not the word went before the error; where it went,
  the session's leases may stand under the old machine's name. A
  stub whose put fails once the word has gone, otherwise than as
  another's word refuses it, waits for the next put, which the
  word's going brings, and is let go where that fails so too. No
  other end's stub takes any word, nor that of an end kept
  as the maker on its own first word, which a record kept so
  before that was marked does not show, or that the record, read
  as the stub is put, names no more. A machine's own word of a
  session come to live on it is not helped by this, and is refused
  as before while the old word stands.
  A worker that speaks for a session a stub names as living on its
  machine takes no other session's name by it, the stub being a
  node's word of that very session; nor does a word of the worker's
  signed with that session's name, which waits for the worker's own
  word of the session as one between its presences does. A session
  of this machine's own that says `relayedFrom` is no stub. A stub
  that gave way isn't held, even among those that wait, so where its
  machine's word is let go before the stub is told again, as it is
  when it changes or its link opens again, nothing stands for the
  session until it is. While the machine's word is held, in reach or
  out of it, the session is reached by that machine's own link
  alone: one whose link dropped reads as out of reach here though
  the node that told the stub still reaches it. Most often that word
  is let go by the session ending, and the stub that waited then
  stands for it until its teller says the end too. A machine that
  dials this node, rather than being dialled by it, runs its own end
  and is told none. Over a way that pins the first name said,
  the name a machine first says in a hello let past to its claim
  is the one it is held to: a redial of the same place saying
  another is refused.
  A first name the node's store already knows, as a machine that
  said what it is, as one a session held there runs on or as one a
  stub says a session lives on, is refused with nothing kept where
  another way in keeps that name, since a machine new to its way in
  would else be let in as that one, to speak for its sessions and,
  as a worker, to take the place of stubs of them; so is a known
  name said over a way that keeps others and not it. Only a way in
  that reached that machine before says its name again, by its
  program's file name and its place, which a way named ahead keeps
  as well: two of a node's ways by one program and place so reach
  one machine, and the second gives way as above. A way keeps each
  name first said over it, the eight said last: two programs of one
  file name at one place, or a place given out again, so say each
  of their machines' names again once the node has started again.
  The names are kept by the way's words, so any of a node's ways by
  that file name and place may say any of them, and of two such
  programs each far end may say the other's machine's name.
  A kept name goes as the ninth said longest ago, though its link
  may have stood since, and with a machine this node made as that
  leaves the realm's machines, let go: the way it was dialled by
  forgets its name and keeps what else it reached, and a way that
  keeps none after keeps no file. The name is kept on, as one this
  node let go, under words that are no way in's, in a file as a
  way's names are: a known name no way keeps would be the first
  way's that keeps none, the old place among them. So it is another
  way's to each way in that says it but a line of `--ssh-file`,
  past the node's starting again and under a build from before
  this, until the node next books a make of that name. A name no
  machine said it is, as that of a make that never linked, is
  refused so too where another way is read to keep it, as let go
  or from its booking; where a way can't be read it is let in, as
  a new name is. That
  make is kept by the way it is dialled by from its booking, ahead
  of its first hello, and the name is then let go no more. A newer
  make of the name standing as the old one ends is dialled at
  another place, so its own way keeps it and the old place, given
  out again, is refused that name; the name is kept as let go
  beside it all the same, since that a make is booked doesn't say
  its way keeps the name, and its own dial is let in by the name it
  was made under. A name let go under a build from before this
  stays its way's, until eight said after take it away. A way that
  said the name since the node started, as a links file's line for
  a machine its provider made, is let in by it still until the
  node starts again, and keeps it no more: a name a way keeps no
  more that another way keeps, or may where one can't be read,
  isn't written back under it, whether that is the name's keeping
  as let go or the way of a machine made since under it. A make's
  own dial is held to the same, so one whose name couldn't be kept
  as it was booked, while another way kept it as one let go is
  kept, is kept by its way only once the node starts again. One
  dialled
  again, as by a node
  started again while its book keeps it standing, is kept anew by
  the name its provider said. Where the name can't be kept as let
  go, or the way's file can't be read, as its machine is let go,
  its way keeps it still and the log says so. Nothing else takes a
  kept name away, so
  what a place reaches later may say a name kept under it. A build that
  kept one name reads a way's two or more as none. A way's names
  are a file of the node's `claims` folder, named by a hash of the
  way's words and ending `.way`, that holds one name or a list of
  them, the one said last coming last. Where that file can't be
  opened or read, a known name is refused over its way, the node's
  log naming the file, and it is left for a hand to mend rather
  than written over. While any way's file stands unread, a known
  name no way is read to keep is refused over every way that
  doesn't keep it, the log naming the file, since the unread one
  may keep it. Where the `claims` folder itself can't be listed, a
  name known by a session or a stub is refused so too, and so is
  a machine known only by its own word there: its record is asked
  for by its name, not found in a listing, so one that doesn't
  read is a machine's all the same, and where even that can't be
  told the name is held known. A name no presence read names,
  while a reading of presence came up short or read a file still
  there as none, as one shut to the node's account or cut short
  is, may be one a session or a stub names: it is refused over a
  way where another way keeps it or a way's file stands unread,
  which one cause, as a want of descriptors, may bring with the
  short reading, and is else let in as a name new to the node is,
  whatever else its way keeps, since a reading may stay short for
  as long as its folder fails and a name no way keeps is nobody's
  to lose. So a name a session left unread does name, which no
  way keeps, is let in over a way that keeps another, where read
  known it is refused. A file cut short is left out until it is
  written anew or taken away. The node never takes it away, and
  writes it anew only as the machine its session runs on says
  that presence again, so a new name is refused past an unread
  way for as long as both stand. No machine's word brings that
  about: a presence said of more than a mebibyte as this node
  would write it, by a link or by a worker's socket, isn't
  written, which keeps each far under the 8 MiB a file of the
  mesh's is read to whatever marks the node writes into it, and
  one whose body reads and says no session's facts leaves nothing
  out. Taken away, a way's
  file leaves the way keeping none, so the first
  known name said over it is taken and each other it reached is
  refused until the list is written back. One that reads and holds
  neither a name nor a list is a way that keeps none, and is
  written over. A known name no way
  keeps is pinned over a way that keeps none, and kept, which the
  node's log says the once: its machine may have linked last with a
  build that kept no names, so the first way to say it is taken for
  that machine's, and it is no other way's from then on. A machine
  whose way in changes either, or a second way to it by another
  program or place, is refused at each dial, as the node's log
  says, for as long as the store knows its name and a way keeps it;
  the far end of a second way has by then heard this node's hello,
  and takes the standing link over each time. A line of
  `--ssh-file` is held to none of this: its far end is proven by
  its host key.
  Either way, the far `mycelium link` looks each minute at
  the `mycelium` its search path names, and once that is another build
  than the one it runs, as after its machine's configuration changes,
  it ends, so its dialler starts the new one. What a search path
  names may be a program that starts another build, as a worker
  machine's starts the one its node took once that take has proved
  itself: read alone, such a path names another build than any end there
  runs, and each end would end a minute in, each time it was dialled. So
  before it ends, the end asks that program which build an end started
  now would run as, `mycelium ssh --runs`, which prints the path of the
  build it is and does nothing else, and it stands for as long as the
  answer is the build it runs. It asks at each look where its path
  names another build, and at none where it names its own, giving the
  program its search path, home, user, login name and shell and
  nothing else of its environment, and ten seconds at most, reading
  no more of its answer than a path is long. Where the program says
  another build, or says nothing, as a build from before the word
  does, the end ends as it did before the word, its log saying where
  it wasn't told and why: a program that couldn't be started, was
  still running when its time ended, wrote too much or no whole path,
  ended in failure with its code, which is 64 from a build from before
  the word, was ended by a signal, or whose answer couldn't be read.
  As it ends for a build, the end keeps, in its machine's state
  folder under `ended-for/`, the build it ran as, the build it ended
  for and how many ends in a row ended so, as the `ran`, `for` and
  `times` of one JSON object: in the file `from.MACHINE` where the
  key that let its link in names MACHINE, and in `by-no-key` where
  no key did. The end started next reads that file as it starts.
  Where it runs as that same build and comes to end for that same
  build, ending changed nothing: what starts an end of that link
  names a build by a path of its own, whatever the search path
  names. Its log says so once, naming both builds, how long it stays and
  what mends it, that the link key's command, or the program that starts
  the end, name the build installed. It then stays: two minutes from its
  start after one such end, twice that after each more in a row, an hour
  at the most, ending for that build at the first look past that, and at
  once at a look that hears any other build installed. So a link whose
  key names another build than its machine's search path ends at 2, 4,
  8, 16 and 32 minutes and then once an hour, until the key's command is
  mended, which the end started after the next ending runs.
  An end that can't write the file says that in its log and ends
  all the same, and a file that isn't there, can't be read or holds
  anything else is read as none.
  An end whose search path names its own build's folder first,
  however that build came to be started, sees none installed after
  it and asks nothing, as before the word: what a
  machine starts its ends with is what lets them follow a take. A
  refused link isn't dialled again until its record in the node's
  `refused/` folder is removed, which the node's log names, or has
  stood an hour, so a retry of ours shows the other machine one
  failed login an hour at most. It is dialled once more when the
  record has stood that long, timed from when it was written, and
  again after each try refused, the node saying so in its log; the
  record stays until a try is let in. A node given
  `--refused-again-after SECS`, as a worker machine's is, since its
  links go only to worker machines whose keys are let in as each is
  made, waits that long instead.
- **Discovery** (`link::discovery::Discovery`): which machines to link
  with, as they are found. Today, a list given to the node.
  A node told its machine's own way (`--way FILE`: one line, `NAME
  ADDRESS KIND KEY KIND KEY`, its name, the address it is dialled at
  in numbers, then the key its links are let in by and the key its
  host answers with, each as SSH writes a key's kind and the key)
  reads it every 30 seconds, refused as a vias file is and where it
  names another machine than its own. It keeps a way for each other
  machine as a file under that machine's name in `ways/` in
  mycelium's folder: a line `# heard from NAME at TIME`, the machine
  it heard it from and when the way's own machine said it, over the
  way's line. A way stands a day from that time, and then its file is
  removed. One said from more than an hour ahead of this node's
  clock, one that isn't six words of those shapes with one space
  between each, and one naming another machine than its file does are
  passed over, as the node's log says the once. A way's file is read
  within 4,096 bytes, so no way longer than that with its line of who
  it was heard from is written: a link that hears one says in its log
  that it can't be kept. Told `--ways FILE`,
  the node writes there every way it holds, its own and at most 255
  more, the first by name where more are kept, each under its line of
  who it was heard from: whole, and again only where the ways or who
  they were heard from changed, so a time there may be older than the
  one kept. The node dials none of them and lets none in: what keeps
  the machine's links and its let-in keys reads the file and judges
  each way itself. The node goes by them only to hold what a line of
  its SSH file reached to the name it says (A Link). The node keeps
  its own way there too, under its own name and written again every
  ten minutes, and each of its
  links says the ways held there to the machine it reaches and keeps
  those that machine says, by the rules of a `Ways` frame, above. So
  a machine that can't reach the one that made it still hears of a
  machine made since, from any other that heard of it, and that one
  hears of it. A new machine's first word is still its maker's,
  which alone links it as it is made: nothing here has one machine make
  another. What the rules don't hold: a machine that passes ways on
  can keep one alive whose machine is gone, by saying a later time
  for it, the maker's name on it too where the maker hears that
  time and says the way on, until the maker lets the way go; and
  it can be the first to say a way under a name no machine
  holds, or one that lapsed, which is then kept as heard from it
  until it lapses; and the key a way lets in is bound to no address
  by this, so what reads the file binds it.
- **Membership** (`link::membership::Membership`):
  which machines to admit,
  and whether the far end is proven to be the machine it says. Today, a
  realm: any machine of the same realm speaking the same version, never
  the machine itself, proven only when a pinned key let the link in. A
  machine refused says why, naming both versions and which machine to
  update when they differ, and the node keeps it until a link is
  admitted, so `health` gives it as the link's why.

  A machine can be held off for a while as well, so two worker machines
  can show they carry a line with their home out of the path without
  anyone stopping a node. `mycelium hold-off MACHINE --minutes N`
  writes the time the hold ends, to the second as RFC 3339 says it
  and N at most 30, to the file `held-off/MACHINE` in the folder its
  machine's node says it keeps as its own (`Keeps`, The Socket), and
  says it: `osprey is held off until 2026-12-05T20:25:03Z`. Until
  then every membership on that machine, its node's and each dialled
  end's, refuses that machine's hello as `osprey is held off until
  TIME by a word said on kestrel (mycelium hold-off)`, kept and given
  by `health` as any refusal's why. A link that stands as its other
  end's machine is held off, whichever end dialled it, looks every
  two seconds and ends with the same words, leaving as any link that
  ends does: the machine held off reads out of reach from then, and
  its sessions with it. A dialled end that ends so, or that refused
  the hello so, says nothing more to its other end, which reads that
  as the link's end and hangs up; what the end was asked before then
  is finished before its process ends, as at any end of a link.
  Said again while a hold stands, the word names the time
  that stood and sets the new one from now, so none reaches further
  than 30 minutes from the last word; `--end` or `--minutes 0` takes
  the file away and names the time that stood. A time that has passed,
  that doesn't read, or that is further off than 30 minutes holds
  nothing, so a hold ends by itself through any restart and no file
  written there by hand holds longer than a word could. Nothing else
  changes: the machine's sessions run on, its links with every other
  machine stand, and the machine held off dials again as after any
  refusal, from 2 seconds doubling to a minute, and is admitted at
  the first dial past the time. Four limits.
  The far machine isn't told why over the link: an end that hangs up
  so says its words only once its other end has let go. A dialled
  end says them on its error output, though, which the way in that
  reached it carries back, so the node that dialled reads there, in
  a line that opens `mycelium:` and ends `(mycelium hold-off)`, that
  it is held off, by which machine and until when. It notes those
  words while it runs, apart from any refusal it keeps, where a
  link over that way named its machine this run, the words name
  this machine, that machine and a time ahead of this machine's
  clock by no more than 30 minutes, and it didn't refuse that link
  itself; a dial of the machine that ends any other way forgets
  them, and one said and not taken is said in the log once. While
  the time they name stands it says the machine stopped on those
  words where it would say it out of reach, in its `"Machines"`
  answer and in its `health`, since it first noted them, so a
  hold of minutes isn't read as a machine lost; one said again at
  each dial reads so for as long as it is said. Each reader of
  that answer reads it stopped, but what counts the machines that
  cost money counts it out of reach still, telling it by the
  words. The node's own judgement is unchanged: the machine's
  record and its sessions read out of reach as before, and work
  is placed as with any machine out of reach. Where the way in
  carries no error output back, names no machine, as the node's
  own `--ssh` way names none, or the machine that holds is the
  one that dialled, the machine held off reads the link down. An
  end
  says its own hello before it hears
  the other's, so the machine held off hears a hello at each dial and
  takes each for a link that stood and dropped at once. The word
  asks nothing of who says it: whoever may write the node's own
  folder holds a machine off, which on a worker machine is the node's
  account alone and on a person's machine is every unfenced process of
  theirs. And no record but the refusals kept
  says a hold was set or lifted.

  A node says where it reads its holds, as `holds` in the answer
  that says its folders, and the word says a line in error after
  its own, ending well all the same, when that isn't the folder it
  kept the hold in; two folders are one where they resolve to one,
  every link followed. A node that says none may still read them, as
  one started by a build from before it said so does, so the line
  claims no more: `this machine's node doesn't say it reads holds,
  as one started by an older build doesn't: if it is from before
  holds were read, the links it runs itself stand and are admitted
  until it is started again`. A node that says another folder, as
  when the word is told a `--state` that isn't its node's, leaves
  the hold to an end told that folder, since each dialled end keeps
  its node's: `this machine's node reads its holds in X, not in Y
  where this one is kept: no link reads it but an end told that
  folder`. Lifting a hold, the word says only of the second: `this
  machine's node reads its holds in X, not in Y: a hold kept there
  stands`.
